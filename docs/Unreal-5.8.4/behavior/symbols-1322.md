# Записи 1321001–1322000

[По модулям](README.md) · [Предыдущий том](symbols-1321.md) · [Следующий том](symbols-1323.md)

<a id="sym-1321001"></a>

## UInstancedSkinnedMeshComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 956 · function

```
void UInstancedSkinnedMeshComponent::DestroyRenderState_Concurrent()
```

Передаёт управление Super::DestroyRenderState_Concurrent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 956–959

```
958 Вызывает Super::DestroyRenderState_Concurrent()
```

<a id="sym-1321002"></a>

## UInstancedSkinnedMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 961 · function

```
FPrimitiveSceneProxy * UInstancedSkinnedMeshComponent::CreateSceneProxy()
```

AST · строки 961–1027

```
963 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
965 Объявляет — ERHIFeatureLevel::Type SceneFeatureLevel = GetWorld()->GetFeatureLevel();
966 Объявляет — FPrimitiveSceneProxy* Result = nullptr;
967 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
969 Ветка препроцессора — #if WITH_EDITOR
970   Если (!bIsInstanceDataApplyCompleted)
972     Возвращает nullptr
976 Объявляет — const USkinnedAsset* SkinnedAssetPtr = GetSkinnedAsset();
977 Если (GetInstanceCount() == 0 || SkinnedAssetPtr == nullptr || SkinnedAssetPtr->IsCompiling())
979   Возвращает nullptr
982 Если (TransformProvider != nullptr && TransformProvider->IsEnabled())
984   Если (TransformProvider->IsCompiling())
986     Возвращает nullptr
989   Вызывает TransformProvider->SubmitChanges()
992 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
994   Вызывает UE_LOGF(LogInstancedSkinnedMesh, Verbose, "Skipping CreateSceneProxy for UInstancedSkinnedMeshComponent %ls (UInstancedSkinnedMeshComponent PSOs are still compiling)", *GetFullName())
995   Возвращает nullptr
998 Вызывает GetOrCreateInstanceDataSceneProxy()
1000 Записывает в Result значение FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy(FInstancedSkinnedMeshSceneProxyDesc(this), bHideSkin, ShouldNaniteSkin(), IsEnabled())
1004 Если (Result && !bIsInstanceDataGPUOnly)
1006   Вызывает InstanceDataManager.FlushChanges(GetComponentDesc(Result->GetScene().GetShaderPlatform()))
1010 Если (Result && BoneAttachmentSockets.Num() > 0)
1012   Объявляет — FSkinningSceneExtensionProxy* SkinProxy = Result->GetSkinningSceneExtensionProxy();
1014   Если (SkinProxy && SkinProxy->UseInstancing())
1016     Объявляет — FInstancedSkinningSceneExtensionProxy* InstancedProxy = static_cast<FInstancedSkinningSceneExtensionProxy*>(SkinProxy);
1017     Вызывает InstancedProxy->SetBoneAttachmentSockets(GetBoneAttachmentSockets())
1018     Вызывает InstancedProxy->SetBoneAttachmentBindings(TArray<FBoneAttachmentBinding>(BoneAttachmentBindings))
1022 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1023   Вызывает SendRenderDebugPhysics(Result)
1026 Возвращает Result
```

<a id="sym-1321003"></a>

## UInstancedSkinnedMeshComponent::OnUpdateTransform

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1029 · function

```
void UInstancedSkinnedMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 1029–1045

```
1031 Вызывает Super::OnUpdateTransform(UpdateTransformFlags | EUpdateTransformFlags::SkipPhysicsUpdate, Teleport)
1032 Вызывает InstanceDataManager.PrimitiveTransformChanged()
1034 Объявляет — const bool bTeleport = TeleportEnumToFlag(Teleport);
1035 Объявляет — const bool bUpdateBodies = bPhysicsStateCreated && !(EUpdateTransformFlags::SkipPhysicsUpdate & UpdateTransformFlags);
1037 Если (bUpdateBodies)
1039   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceData.Num(); InstanceIndex++)
1041     Объявляет — const FTransform NewInstanceTransform(FTransform(InstanceData[InstanceIndex].Transform) * GetComponentTransform());
1042     Вызывает UpdateInstanceBodyTransform(InstanceIndex, NewInstanceTransform, bTeleport)
```

<a id="sym-1321004"></a>

## UInstancedSkinnedMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1049 · function

```
void UInstancedSkinnedMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1049–1110

```
1052 Вызывает InstanceDataManager.ClearChangeTracking()
1053 Если (PropertyChangedEvent.Property != nullptr)
1055   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UInstancedSkinnedMeshComponent, InstanceData))
1057     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd || PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
1060       Объявляет — int32 AddedAtIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
1061       Вызывает check(AddedAtIndex != INDEX_NONE)
1063       Вызывает AddInstanceInternal( AddedAtIndex, PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd ? FTransform::Identity : FTransform(InstanceData[AddedAtIndex].Transform), PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd ? 0 : InstanceData[AddedAtIndex].AnimationIndex, /*bWorldSpace*/false )
1070     Иначе
1070       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
1072         Объявляет — int32 RemovedAtIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
1073         Вызывает check(RemovedAtIndex != INDEX_NONE)
1075         Вызывает RemoveInstanceInternal(RemovedAtIndex, true)
1077       Иначе
1077         Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
1079           Вызывает ClearInstances()
1081         Иначе
1081           Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
1084     Вызывает MarkRenderStateDirty()
1086   Иначе
1086     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSkinnedMeshInstanceData, Transform) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSkinnedMeshInstanceData, AnimationIndex))
1089       Вызывает MarkRenderStateDirty()
1091     Иначе
1091       Если (PropertyChangedEvent.Property->GetFName() == "NumCustomDataFloats")
1093         Вызывает SetNumCustomDataFloats(NumCustomDataFloats)
1095       Иначе
1095         Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName() == "InstanceCustomData")
1097           Объявляет — int32 ChangedCustomValueIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
1098           Если (ensure(NumCustomDataFloats > 0))
1100             Объявляет — int32 InstanceIndex = ChangedCustomValueIndex / NumCustomDataFloats;
1102           Вызывает MarkRenderStateDirty()
1104         Иначе
1104           Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UInstancedSkinnedMeshComponent, TransformProvider))
1106             Вызывает MarkRenderStateDirty()
1109 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1321005"></a>

## UInstancedSkinnedMeshComponent::PostEditUndo

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1112 · function

```
void UInstancedSkinnedMeshComponent::PostEditUndo()
```

AST · строки 1112–1131

```
1114 Вызывает Super::PostEditUndo()
1118 Перебор — for (const FBoneAttachmentBinding& Binding : BoneAttachmentBindings)
1120   Если (Binding.IsAttached())
1122     Вызывает ReleaseBoneAttachmentSocket(Binding.GetSocketIndex())
1125 Вызывает BoneAttachmentBindings.Reset()
1126 Вызывает BoneAttachmentBindings.SetNum(InstanceData.Num())
1127 Вызывает DirtyBoneAttachmentBindings.Init(false, InstanceData.Num())
1128 Записывает в NumDirtyBoneAttachmentBindings значение 0
1130 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321006"></a>

## UInstancedSkinnedMeshComponent::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1133 · function

```
void UInstancedSkinnedMeshComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1133–1139

```
1135 Если (TransformProvider != nullptr && TransformProvider->IsEnabled())
1137   Вызывает TransformProvider->BeginCacheForCookedPlatformData(TargetPlatform)
```

<a id="sym-1321007"></a>

## UInstancedSkinnedMeshComponent::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1141 · function

```
bool UInstancedSkinnedMeshComponent::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 1141–1152

```
1143 Если (TransformProvider != nullptr)
1145   Если (!TransformProvider->IsCachedCookedPlatformDataLoaded(TargetPlatform))
1147     Возвращает false
1151 Возвращает Super::IsCachedCookedPlatformDataLoaded(TargetPlatform)
```

<a id="sym-1321008"></a>

## UInstancedSkinnedMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1156 · function

```
TStructOnScope<FActorComponentInstanceData> UInstancedSkinnedMeshComponent::GetComponentInstanceData() const
```

AST · строки 1156–1174

```
1158 Объявляет — TStructOnScope<FActorComponentInstanceData> ComponentInstanceData;
1159 Ветка препроцессора — #if WITH_EDITOR
1160   Вызывает ComponentInstanceData.InitializeAs<FInstancedSkinnedMeshComponentInstanceData>(this)
1161   Объявляет — FInstancedSkinnedMeshComponentInstanceData* SkinnedMeshInstanceData = ComponentInstanceData.Cast<FInstancedSkinnedMeshComponentInstanceData>();
1165   Записывает в SkinnedMeshInstanceData->InstanceData значение InstanceData
1168   Записывает в SkinnedMeshInstanceData->SelectedInstances значение SelectedInstances
1171   Записывает в SkinnedMeshInstanceData->bHasPerInstanceHitProxies значение bHasPerInstanceHitProxies
1173 Возвращает ComponentInstanceData
```

<a id="sym-1321009"></a>

## UInstancedSkinnedMeshComponent::SetCullDistances

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1176 · function

```
void UInstancedSkinnedMeshComponent::SetCullDistances(int32 StartCullDistance,int32 EndCullDistance)
```

AST · строки 1176–1188

```
1178 Если (InstanceStartCullDistance != StartCullDistance || InstanceEndCullDistance != EndCullDistance)
1180   Записывает в InstanceStartCullDistance значение StartCullDistance
1181   Записывает в InstanceEndCullDistance значение EndCullDistance
1183   Если (GetScene() && SceneProxy)
1185     Вызывает GetScene()->UpdateInstanceCullDistance(this, StartCullDistance, EndCullDistance)
```

<a id="sym-1321010"></a>

## UInstancedSkinnedMeshComponent::SetAnimationMinScreenSize

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1190 · function

```
void UInstancedSkinnedMeshComponent::SetAnimationMinScreenSize(float InAnimationMinScreenSize)
```

AST · строки 1190–1198

```
1192 Если (AnimationMinScreenSize != InAnimationMinScreenSize)
1194   Записывает в AnimationMinScreenSize значение InAnimationMinScreenSize
1196   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321011"></a>

## UInstancedSkinnedMeshComponent::PreApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1200 · function

```
void UInstancedSkinnedMeshComponent::PreApplyComponentInstanceData(struct FInstancedSkinnedMeshComponentInstanceData * InstancedMeshData)
```

AST · строки 1200–1206

```
1202 Ветка препроцессора — #if WITH_EDITOR
1204   Записывает в bIsInstanceDataApplyCompleted значение false
```

<a id="sym-1321012"></a>

## UInstancedSkinnedMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1208 · function

```
void UInstancedSkinnedMeshComponent::ApplyComponentInstanceData(struct FInstancedSkinnedMeshComponentInstanceData * InstancedMeshData)
```

AST с фрагментами · строки 1208–1247

```
1210 Ветка препроцессора — #if WITH_EDITOR
1211   Вызывает check(InstancedMeshData)
1213   Операция — ON_SCOPE_EXIT { bIsInstanceDataApplyCompleted = true; }
1218   Если (GetSkinnedAsset() != InstancedMeshData->SkinnedAsset)
1220     Завершает вызов без значения
1224   Объявляет — const UInstancedSkinnedMeshComponent* Archetype = Cast<UInstancedSkinnedMeshComponent>(GetArchetype());
1225   Если (ShouldInheritPerInstanceData(Archetype))
1227     Вызывает ApplyInheritedPerInstanceData(Archetype)
1230   Записывает в SelectedInstances значение InstancedMeshData->SelectedInstances
1231   Записывает в bHasPerInstanceHitProxies значение InstancedMeshData->bHasPerInstanceHitProxies
1232   Записывает в PrimitiveBoundsOverride значение InstancedMeshData->PrimitiveBoundsOverride
1233   Записывает в bIsInstanceDataGPUOnly значение InstancedMeshData->bIsInstanceDataGPUOnly
1234   Записывает в NumInstancesGPUOnly значение InstancedMeshData->NumInstancesGPUOnly
1240   Если (!bIsInstanceDataGPUOnly)
1242     Вызывает InstanceDataManager.Reset(InstanceData.Num())
1243     Вызывает InstanceDataManager.ClearChangeTracking()
1245   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321013"></a>

## UInstancedSkinnedMeshComponent::CalcBounds

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1249 · function

```
FBoxSphereBounds UInstancedSkinnedMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 1249–1259

```
1251 Если (PrimitiveBoundsOverride.IsValid)
1253   Возвращает PrimitiveBoundsOverride.InverseTransformBy(GetComponentTransform().Inverse() * LocalToWorld)
1255 Иначе
1257   Возвращает FInstancedSkinnedMeshComponentHelper::CalcBounds(*this, LocalToWorld)
```

<a id="sym-1321014"></a>

## UInstancedSkinnedMeshComponent::SetSkinnedAssetCallback

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1261 · function

```
void UInstancedSkinnedMeshComponent::SetSkinnedAssetCallback()
```

AST · строки 1261–1265

```
1263 Записывает в MergedBodySetup значение nullptr
1264 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321015"></a>

## UInstancedSkinnedMeshComponent::RefreshBoneTransforms

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1267 · function

```
void UInstancedSkinnedMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction)
```

AST · строки 1267–1284

```
1270 Если (!GetSkinnedAsset())
1272   Завершает вызов без значения
1276 Если (GetNumComponentSpaceTransforms() == 0)
1278   Завершает вызов без значения
1281 Вызывает UpdateBounds()
1282 Вызывает MarkRenderTransformDirty()
1283 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1321016"></a>

## UInstancedSkinnedMeshComponent::SetNumGPUInstances

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1286 · function

```
void UInstancedSkinnedMeshComponent::SetNumGPUInstances(int32 InCount)
```

AST · строки 1286–1317

```
1288 Если (!bIsInstanceDataGPUOnly)
1290   Вызывает UE_LOGF(LogInstancedSkinnedMesh, Error, "SetNumGPUInstances: Component '%ls' is not in GPU-only mode. Call SetInstanceDataGPUOnly(true) first.", *GetPathName())
1291   Завершает вызов без значения
1294 Записывает в NumInstancesGPUOnly значение InCount
1297 Объявляет — const int32 OldNum = BoneAttachmentBindings.Num();
1298 Цикл — for (int32 i = InCount; i < OldNum; ++i)
1300   Объявляет — const FBoneAttachmentBinding& Binding = BoneAttachmentBindings[i];
1301   Если (Binding.IsAttached())
1303     Вызывает ReleaseBoneAttachmentSocket(Binding.GetSocketIndex())
1308 Вызывает BoneAttachmentBindings.SetNum(InCount)
1309 Вызывает DirtyBoneAttachmentBindings.Init(true, InCount)
1310 Записывает в NumDirtyBoneAttachmentBindings значение InCount
1313 Если (BoneAttachmentSockets.Num() > 0)
1315   Вызывает MarkRenderInstancesDirty()
```

<a id="sym-1321017"></a>

## UInstancedSkinnedMeshComponent::AddInstance

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1319 · function

```
FPrimitiveInstanceId UInstancedSkinnedMeshComponent::AddInstance(const FTransform & InstanceTransform,int32 AnimationIndex,bool bWorldSpace)
```

AST · строки 1319–1322

```
1321 Возвращает AddInstanceInternal(InstanceData.Num(), InstanceTransform, AnimationIndex, bWorldSpace)
```

<a id="sym-1321018"></a>

## UInstancedSkinnedMeshComponent::AddInstances

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1324 · function

```
TArray<FPrimitiveInstanceId> UInstancedSkinnedMeshComponent::AddInstances(const TArray<FTransform> & Transforms,const TArray<int32> & AnimationIndices,bool bShouldReturnIds,bool bWorldSpace)
```

AST · строки 1324–1361

```
1326 Объявляет — TArray<FPrimitiveInstanceId> NewInstanceIds;
1327 Если (Transforms.IsEmpty() || (Transforms.Num() != AnimationIndices.Num()))
1329   Возвращает NewInstanceIds
1332 Вызывает Modify()
1334 Объявляет — const int32 NumToAdd = Transforms.Num();
1336 Если (bShouldReturnIds)
1338   Вызывает NewInstanceIds.SetNumUninitialized(NumToAdd)
1342 Объявляет — const int32 NewNumInstances = InstanceData.Num() + NumToAdd;
1343 Вызывает InstanceData.Reserve(NewNumInstances)
1344 Вызывает InstanceCustomData.Reserve(NumCustomDataFloats * NewNumInstances)
1345 Ветка препроцессора — #if WITH_EDITOR
1346   Вызывает SelectedInstances.Reserve(NewNumInstances)
1349 Цикл — for (int32 AddIndex = 0; AddIndex < NumToAdd; ++AddIndex)
1351   Объявляет — const FTransform& Transform = Transforms[AddIndex];
1352   Объявляет — const int32 AnimationIndex = AnimationIndices[AddIndex];
1353   Объявляет — FPrimitiveInstanceId InstanceId = AddInstanceInternal(InstanceData.Num(), Transform, AnimationIndex, bWorldSpace);
1354   Если (bShouldReturnIds)
1356     Записывает в NewInstanceIds[AddIndex] значение InstanceId
1360 Возвращает NewInstanceIds
```

<a id="sym-1321019"></a>

## UInstancedSkinnedMeshComponent::SetCustomDataValue

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1363 · function

```
bool UInstancedSkinnedMeshComponent::SetCustomDataValue(FPrimitiveInstanceId InstanceId,int32 CustomDataIndex,float CustomDataValue)
```

AST · строки 1363–1377

```
1365 Если (!InstanceDataManager.IsValidId(InstanceId) || CustomDataIndex < 0 || CustomDataIndex >= NumCustomDataFloats)
1367   Возвращает false
1370 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1371 Вызывает Modify()
1373 Вызывает InstanceDataManager.CustomDataChanged(InstanceIndex)
1374 Записывает в InstanceCustomData[InstanceIndex * NumCustomDataFloats + CustomDataIndex] значение CustomDataValue
1376 Возвращает true
```

<a id="sym-1321020"></a>

## UInstancedSkinnedMeshComponent::SetCustomData

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1379 · function

```
bool UInstancedSkinnedMeshComponent::SetCustomData(FPrimitiveInstanceId InstanceId,TArrayView<const float> CustomDataFloats)
```

AST · строки 1379–1393

```
1381 Если (!InstanceDataManager.IsValidId(InstanceId) || CustomDataFloats.Num() == 0)
1383   Возвращает false
1386 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1387 Вызывает Modify()
1389 Объявляет — const int32 NumToCopy = FMath::Min(CustomDataFloats.Num(), NumCustomDataFloats);
1390 Вызывает InstanceDataManager.CustomDataChanged(InstanceIndex)
1391 Вызывает FMemory::Memcpy(&InstanceCustomData[InstanceIndex * NumCustomDataFloats], CustomDataFloats.GetData(), NumToCopy * CustomDataFloats.GetTypeSize())
1392 Возвращает true
```

<a id="sym-1321021"></a>

## UInstancedSkinnedMeshComponent::SetNumCustomDataFloats

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1395 · function

```
void UInstancedSkinnedMeshComponent::SetNumCustomDataFloats(int32 InNumCustomDataFloats)
```

AST · строки 1395–1410

```
1397 Если (FMath::Max(InNumCustomDataFloats, 0) != NumCustomDataFloats)
1399   Записывает в NumCustomDataFloats значение FMath::Max(InNumCustomDataFloats, 0)
1402 Если (InstanceData.Num() * NumCustomDataFloats != InstanceCustomData.Num())
1404   Вызывает InstanceDataManager.NumCustomDataChanged()
1407   Вызывает InstanceCustomData.Empty(InstanceData.Num() * NumCustomDataFloats)
1408   Вызывает InstanceCustomData.SetNumZeroed(InstanceData.Num() * NumCustomDataFloats)
```

<a id="sym-1321022"></a>

## UInstancedSkinnedMeshComponent::GetCustomData

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1412 · function

```
bool UInstancedSkinnedMeshComponent::GetCustomData(FPrimitiveInstanceId InstanceId,TArrayView<float> CustomDataFloats) const
```

AST · строки 1412–1423

```
1414 Если (!InstanceDataManager.IsValidId(InstanceId))
1416   Возвращает false
1419 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1420 Объявляет — const int32 NumToCopy = FMath::Min(CustomDataFloats.Num(), NumCustomDataFloats);
1421 Вызывает FMemory::Memcpy(CustomDataFloats.GetData(), &InstanceCustomData[InstanceIndex * NumCustomDataFloats], NumToCopy * CustomDataFloats.GetTypeSize())
1422 Возвращает true
```

<a id="sym-1321023"></a>

## UInstancedSkinnedMeshComponent::GetInstanceTransform

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1425 · function

```
bool UInstancedSkinnedMeshComponent::GetInstanceTransform(FPrimitiveInstanceId InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 1425–1442

```
1427 Если (!InstanceDataManager.IsValidId(InstanceId))
1429   Возвращает false
1432 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1433 Объявляет — const FSkinnedMeshInstanceData& Instance = InstanceData[InstanceIndex];
1435 Записывает в OutInstanceTransform значение FTransform(Instance.Transform)
1436 Если (bWorldSpace)
1438   Записывает в OutInstanceTransform значение OutInstanceTransform * GetComponentTransform()
1441 Возвращает true
```

<a id="sym-1321024"></a>

## UInstancedSkinnedMeshComponent::GetInstancePrevTransform

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1444 · function

```
bool UInstancedSkinnedMeshComponent::GetInstancePrevTransform(FPrimitiveInstanceId InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 1444–1463

```
1446 Если (!InstanceDataManager.IsValidId(InstanceId) || !bHasPreviousTransforms || PerInstancePrevTransform.Num() != InstanceData.Num())
1448   Возвращает false
1451 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1453 Если (bWorldSpace)
1455   Записывает в OutInstanceTransform значение FTransform(PerInstancePrevTransform[InstanceIndex]) * GetComponentTransform()
1457 Иначе
1459   Записывает в OutInstanceTransform значение FTransform(PerInstancePrevTransform[InstanceIndex])
1462 Возвращает true
```

<a id="sym-1321025"></a>

## UInstancedSkinnedMeshComponent::SetInstanceTransform

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1465 · function

```
bool UInstancedSkinnedMeshComponent::SetInstanceTransform(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,bool bWorldSpace)
```

AST · строки 1465–1476

```
1467 Если (!InstanceDataManager.IsValidId(InstanceId))
1469   Возвращает false
1472 Объявляет — const int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1473 Записывает в InstanceData[InstanceIndex].Transform значение FTransform3f(bWorldSpace ? InstanceTransform.GetRelativeTransform(GetComponentTransform()) : InstanceTransform)
1474 Вызывает InstanceDataManager.TransformChanged(InstanceIndex)
1475 Возвращает true
```

<a id="sym-1321026"></a>

## UInstancedSkinnedMeshComponent::SetHasPerInstancePrevTransforms

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1478 · function

```
void UInstancedSkinnedMeshComponent::SetHasPerInstancePrevTransforms(bool bInHasPreviousTransforms)
```

AST · строки 1478–1502

```
1480 Если (bHasPreviousTransforms == bInHasPreviousTransforms)
1482   Завершает вызов без значения
1485 Записывает в bHasPreviousTransforms значение bInHasPreviousTransforms
1487 Если (bHasPreviousTransforms)
1489   Вызывает PerInstancePrevTransform.SetNum(InstanceData.Num())
1491   Цикл — for (int32 Index = 0; Index < InstanceData.Num(); Index++)
1493     Записывает в PerInstancePrevTransform[Index] значение InstanceData[Index].Transform
1496 Иначе
1498   Вызывает PerInstancePrevTransform.Empty()
1501 Вызывает MarkRenderInstancesDirty()
```

<a id="sym-1321027"></a>

## UInstancedSkinnedMeshComponent::SetInstancePrevTransform

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1504 · function

```
bool UInstancedSkinnedMeshComponent::SetInstancePrevTransform(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,bool bWorldSpace)
```

AST · строки 1504–1515

```
1506 Если (!InstanceDataManager.IsValidId(InstanceId) || !bHasPreviousTransforms || PerInstancePrevTransform.Num() != InstanceData.Num())
1508   Возвращает false
1511 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1512 Записывает в PerInstancePrevTransform[InstanceIndex] значение FTransform3f(bWorldSpace ? InstanceTransform.GetRelativeTransform(GetComponentTransform()) : InstanceTransform)
1513 Вызывает InstanceDataManager.TransformChanged(InstanceIndex)
1514 Возвращает true
```

<a id="sym-1321028"></a>

## UInstancedSkinnedMeshComponent::SetInstanceTransforms

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1517 · function

```
bool UInstancedSkinnedMeshComponent::SetInstanceTransforms(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,const FTransform & InstancePrevTransform,bool bWorldSpace)
```

AST · строки 1517–1532

```
1519 Если (!InstanceDataManager.IsValidId(InstanceId))
1521   Возвращает false
1524 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1525 Записывает в InstanceData[InstanceIndex].Transform значение FTransform3f(bWorldSpace ? InstanceTransform.GetRelativeTransform(GetComponentTransform()) : InstanceTransform)
1526 Если (bHasPreviousTransforms && PerInstancePrevTransform.Num() == InstanceData.Num())
1528   Записывает в PerInstancePrevTransform[InstanceIndex] значение FTransform3f(bWorldSpace ? InstancePrevTransform.GetRelativeTransform(GetComponentTransform()) : InstancePrevTransform)
1530 Вызывает InstanceDataManager.TransformChanged(InstanceIndex)
1531 Возвращает true
```

<a id="sym-1321029"></a>

## UInstancedSkinnedMeshComponent::GetInstanceAnimationIndex

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1534 · function

```
bool UInstancedSkinnedMeshComponent::GetInstanceAnimationIndex(FPrimitiveInstanceId InstanceId,int32 & OutAnimationIndex) const
```

AST · строки 1534–1544

```
1536 Если (!InstanceDataManager.IsValidId(InstanceId))
1538   Возвращает false
1541 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1542 Записывает в OutAnimationIndex значение InstanceData[InstanceIndex].AnimationIndex
1543 Возвращает true
```

<a id="sym-1321030"></a>

## UInstancedSkinnedMeshComponent::SetInstanceAnimationIndex

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1546 · function

```
bool UInstancedSkinnedMeshComponent::SetInstanceAnimationIndex(FPrimitiveInstanceId InstanceId,int32 AnimationIndex)
```

AST · строки 1546–1557

```
1548 Если (!InstanceDataManager.IsValidId(InstanceId))
1550   Возвращает false
1553 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1554 Записывает в InstanceData[InstanceIndex].AnimationIndex значение AnimationIndex
1555 Вызывает InstanceDataManager.SkinningDataChanged(InstanceIndex)
1556 Возвращает true
```

<a id="sym-1321031"></a>

## UInstancedSkinnedMeshComponent::UpdateInstance

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1559 · function

```
bool UInstancedSkinnedMeshComponent::UpdateInstance(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,int32 AnimationIndex,bool bWorldSpace)
```

AST · строки 1559–1573

```
1561 Если (!InstanceDataManager.IsValidId(InstanceId))
1563   Возвращает false
1566 Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1567 Объявляет — FSkinnedMeshInstanceData& InstanceDataItem = InstanceData[InstanceIndex];
1568 Записывает в InstanceDataItem.AnimationIndex значение AnimationIndex
1569 Записывает в InstanceDataItem.Transform значение FTransform3f(bWorldSpace ? InstanceTransform.GetRelativeTransform(GetComponentTransform()) : InstanceTransform)
1570 Вызывает InstanceDataManager.SkinningDataChanged(InstanceIndex)
1571 Вызывает InstanceDataManager.TransformChanged(InstanceIndex)
1572 Возвращает true
```

<a id="sym-1321032"></a>

## UInstancedSkinnedMeshComponent::RemoveInstance

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1575 · function

```
bool UInstancedSkinnedMeshComponent::RemoveInstance(FPrimitiveInstanceId InstanceId)
```

AST · строки 1575–1584

```
1577 Если (InstanceDataManager.IsValidId(InstanceId))
1579   Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1580   Вызывает Modify()
1581   Возвращает RemoveInstanceInternal(InstanceIndex, false)
1583 Возвращает false
```

<a id="sym-1321033"></a>

## UInstancedSkinnedMeshComponent::RemoveInstances

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1586 · function

```
void UInstancedSkinnedMeshComponent::RemoveInstances(const TArray<FPrimitiveInstanceId> & InstancesToRemove)
```

AST · строки 1586–1599

```
1588 Вызывает Modify()
1590 Перебор — for (FPrimitiveInstanceId InstanceId : InstancesToRemove)
1592   Если (!InstanceDataManager.IsValidId(InstanceId))
1594     Переходит к следующей итерации — continue;
1596   Объявляет — int32 InstanceIndex = InstanceDataManager.IdToIndex(InstanceId);
1597   Вызывает RemoveInstanceInternal(InstanceIndex, false)
```

<a id="sym-1321034"></a>

## UInstancedSkinnedMeshComponent::ClearInstances

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1601 · function

```
void UInstancedSkinnedMeshComponent::ClearInstances()
```

AST · строки 1601–1624

```
1603 Вызывает Modify()
1606 Вызывает InstanceData.Empty()
1607 Вызывает InstanceCustomData.Empty()
1608 Вызывает PerInstancePrevTransform.Empty()
1610 Вызывает BoneAttachmentBindings.Empty()
1611 Вызывает BoneAttachmentSockets.Empty()
1612 Вызывает DirtyBoneAttachmentBindings.Empty()
1613 Записывает в NumDirtyBoneAttachmentBindings значение 0
1615 Ветка препроцессора — #if WITH_EDITOR
1616   Вызывает SelectedInstances.Empty()
1618 Вызывает InstanceDataManager.ClearInstances()
1620 Если (bPhysicsStateCreated)
1622   Вызывает ClearAllInstanceBodies()
```

<a id="sym-1321035"></a>

## HSkinnedMeshInstance::DECLARE_HIT_PROXY

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1631 · prototype

```
HSkinnedMeshInstance::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1321036"></a>

## HSkinnedMeshInstance::HSkinnedMeshInstance

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1632 · function

```
HSkinnedMeshInstance::HSkinnedMeshInstance(UInstancedSkinnedMeshComponent * InComponent,int32 InInstanceIndex)
```

AST · строки 1632–1637

```
1633 Инициализирует — : HHitProxy(HPP_World) , Component(InComponent) , InstanceIndex(InInstanceIndex)
1636 Пустое тело функции.
```

<a id="sym-1321037"></a>

## HSkinnedMeshInstance::AddReferencedObjects

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1639 · function

```
void HSkinnedMeshInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 1639–1642

```
1641 Вызывает Collector.AddReferencedObject(Component)
```

<a id="sym-1321038"></a>

## HSkinnedMeshInstance::GetElementHandle

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1644 · function

```
FTypedElementHandle HSkinnedMeshInstance::GetElementHandle() const
```

AST · строки 1644–1666

```
1646 Ветка препроцессора — #if WITH_EDITOR
1647   Если (Component)
1649     Ветка препроцессора — #if 0
1650       Если (true)
1654         Если (FTypedElementHandle ElementHandle = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(Component, InstanceIndex))
1656           Возвращает ElementHandle
1662     Возвращает UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component)
1665 Возвращает FTypedElementHandle()
```

<a id="sym-1321039"></a>

## HSkinnedMeshInstance::GetMouseCursor

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1668 · function

```
EMouseCursor::Type HSkinnedMeshInstance::GetMouseCursor()
```

AST · строки 1668–1671

```
1670 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1321040"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1674 · prototype

```
IMPLEMENT_HIT_PROXY(HSkinnedMeshInstance,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1321041"></a>

## UInstancedSkinnedMeshComponent::CreateHitProxyData

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1676 · function

```
void UInstancedSkinnedMeshComponent::CreateHitProxyData(TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

AST · строки 1676–1692

```
1678 Если (GIsEditor && bHasPerInstanceHitProxies)
1680   Объявляет — int32 NumProxies = InstanceData.Num();
1681   Вызывает HitProxies.Empty(NumProxies)
1683   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < NumProxies; ++InstanceIdx)
1685     Вызывает HitProxies.Add(new HSkinnedMeshInstance(this, InstanceIdx))
1688 Иначе
1690   Вызывает HitProxies.Empty()
```

<a id="sym-1321042"></a>

## UInstancedSkinnedMeshComponent::AddInstanceInternal

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1694 · function

```
FPrimitiveInstanceId UInstancedSkinnedMeshComponent::AddInstanceInternal(int32 InstanceIndex,const FTransform & InstanceTransform,int32 AnimationIndex,bool bWorldSpace)
```

AST · строки 1694–1724

```
1697 Если (!InstanceData.IsValidIndex(InstanceIndex))
1699   Вызывает check(InstanceIndex == InstanceData.Num())
1700   Вызывает InstanceData.AddDefaulted()
1703 Объявляет — FPrimitiveInstanceId InstanceId = InstanceDataManager.Add(InstanceIndex);
1705 Объявляет — const FTransform3f LocalTransform = FTransform3f(bWorldSpace ? InstanceTransform.GetRelativeTransform(GetComponentTransform()) : InstanceTransform);
1706 Вызывает SetupNewInstanceData(InstanceData[InstanceIndex], InstanceIndex, LocalTransform, AnimationIndex)
1709 Вызывает InstanceCustomData.AddZeroed(NumCustomDataFloats)
1711 Если (bHasPreviousTransforms)
1713   Вызывает PerInstancePrevTransform.Add(LocalTransform)
1716 Вызывает BoneAttachmentBindings.Add(FBoneAttachmentBinding())
1717 Вызывает DirtyBoneAttachmentBindings.Add(false)
1719 Ветка препроцессора — #if WITH_EDITOR
1720   Вызывает SelectedInstances.Add(false)
1723 Возвращает InstanceId
```

<a id="sym-1321043"></a>

## UInstancedSkinnedMeshComponent::RemoveInstanceInternal

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1726 · function

```
bool UInstancedSkinnedMeshComponent::RemoveInstanceInternal(int32 InstanceIndex,bool bInstanceAlreadyRemoved)
```

AST · строки 1726–1790

```
1728 Если (!ensure(bInstanceAlreadyRemoved || InstanceData.IsValidIndex(InstanceIndex)))
1730   Возвращает false
1732 Вызывает InstanceDataManager.RemoveAtSwap(InstanceIndex)
1735 Если (!bInstanceAlreadyRemoved)
1737   Вызывает InstanceData.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
1740 Если (InstanceCustomData.IsValidIndex(InstanceIndex * NumCustomDataFloats))
1742   Вызывает InstanceCustomData.RemoveAtSwap(InstanceIndex * NumCustomDataFloats, NumCustomDataFloats, EAllowShrinking::No)
1745 Если (bHasPreviousTransforms)
1747   Вызывает PerInstancePrevTransform.RemoveAtSwap(InstanceIndex)
1750 Ветка препроцессора — #if WITH_EDITOR
1752   Если (SelectedInstances.IsValidIndex(InstanceIndex))
1754     Вызывает SelectedInstances.RemoveAtSwap(InstanceIndex)
1758 Если (BoneAttachmentBindings.IsValidIndex(InstanceIndex))
1760   Объявляет — const FBoneAttachmentBinding OldBinding = BoneAttachmentBindings[InstanceIndex];
1761   Если (OldBinding.IsAttached())
1763     Вызывает ReleaseBoneAttachmentSocket(OldBinding.GetSocketIndex())
1766   Вызывает BoneAttachmentBindings.RemoveAtSwap(InstanceIndex)
1768   Если (DirtyBoneAttachmentBindings[InstanceIndex])
1770     Операция — --NumDirtyBoneAttachmentBindings
1772   Вызывает DirtyBoneAttachmentBindings.RemoveAtSwap(InstanceIndex)
1777   Если (InstanceIndex < BoneAttachmentBindings.Num())
1779     Вызывает MarkBoneAttachmentBindingDirty(InstanceIndex)
1784 Если (bPhysicsStateCreated && InstancePhysicsBodies->IsValidIndex(InstanceIndex))
1786   Вызывает InstancePhysicsBodies->RemoveAtSwap(InstanceIndex)
1789 Возвращает true
```

<a id="sym-1321044"></a>

## UInstancedSkinnedMeshComponent::GetOrCreateInstanceDataSceneProxy

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1792 · function

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedSkinnedMeshComponent::GetOrCreateInstanceDataSceneProxy()
```

AST · строки 1792–1802

```
1794 Если (bIsInstanceDataGPUOnly)
1796   Возвращает CreateInstanceDataProxyGPUOnly()
1798 Иначе
1800   Возвращает InstanceDataManager.GetOrCreateProxy()
```

<a id="sym-1321045"></a>

## UInstancedSkinnedMeshComponent::GetInstanceDataSceneProxy

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1804 · function

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedSkinnedMeshComponent::GetInstanceDataSceneProxy() const
```

AST · строки 1804–1814

```
1806 Если (bIsInstanceDataGPUOnly)
1808   Возвращает CreateInstanceDataProxyGPUOnly()
1810 Иначе
1812   Возвращает const_cast<UInstancedSkinnedMeshComponent*>(this)->InstanceDataManager.GetProxy()
```

<a id="sym-1321046"></a>

## UInstancedSkinnedMeshComponent::CreateInstanceDataProxyGPUOnly

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1816 · function

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedSkinnedMeshComponent::CreateInstanceDataProxyGPUOnly() const
```

AST · строки 1816–1837

```
1818 Объявляет — FInstanceSceneDataBuffers InstanceSceneDataBuffers(/*InbInstanceDataIsGPUOnly=*/true);
1820 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
1821 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
1823 Вызывает InstanceSceneDataBuffers.SetPrimitiveLocalToWorld(GetRenderMatrix(), AccessTag)
1825 Записывает в ProxyData.NumInstancesGPUOnly значение GetInstanceCountGPUOnly()
1826 Записывает в ProxyData.NumCustomDataFloats значение NumCustomDataFloats
1827 Вызывает ProxyData.InstanceLocalBounds.SetNum(1)
1828 Записывает в ProxyData.InstanceLocalBounds[0] значение ensure(GetSkinnedAsset()) ? GetSkinnedAsset()->GetBounds() : FBox()
1830 Записывает в ProxyData.Flags.bHasPerInstanceCustomData значение ProxyData.NumCustomDataFloats > 0
1832 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
1833 Вызывает InstanceSceneDataBuffers.ValidateData()
1836 Возвращает MakeShared<FInstanceDataSceneProxy, ESPMode::ThreadSafe>(MoveTemp(InstanceSceneDataBuffers))
```

<a id="sym-1321047"></a>

## UInstancedSkinnedMeshComponent::GetBodySetup

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1841 · function

```
UBodySetup * UInstancedSkinnedMeshComponent::GetBodySetup()
```

AST · строки 1841–1848

```
1843 Если (!MergedBodySetup)
1845   Вызывает BuildMergedBodySetup()
1847 Возвращает MergedBodySetup
```

<a id="sym-1321048"></a>

## UInstancedSkinnedMeshComponent::BuildMergedBodySetup

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1850 · function

```
void UInstancedSkinnedMeshComponent::BuildMergedBodySetup()
```

AST · строки 1850–1930

```
1852 Записывает в MergedBodySetup значение nullptr
1854 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
1855 Объявляет — USkinnedAsset* const Asset = GetSkinnedAsset();
1856 Если (!Asset || !PhysicsAsset || PhysicsAsset->SkeletalBodySetups.IsEmpty())
1858   Завершает вызов без значения
1861 Объявляет — const FReferenceSkeleton& RefSkeleton = Asset->GetRefSkeleton();
1862 Объявляет — const TArray<FTransform>& BoneSpaceTransforms = RefSkeleton.GetRawRefBonePose();
1863 Объявляет — const int32 NumBones = BoneSpaceTransforms.Num();
1866 Объявляет — TArray<FTransform> CachedComponentSpaceTransforms;
1867 Объявляет — TArray<bool> CachedTransformReady;
1868 Вызывает CachedComponentSpaceTransforms.SetNumUninitialized(NumBones)
1869 Вызывает CachedTransformReady.SetNumZeroed(NumBones)
1871 Записывает в MergedBodySetup значение NewObject<UBodySetup>(this)
1874 Перебор — for (USkeletalBodySetup* SkelBodySetup : PhysicsAsset->SkeletalBodySetups)
1876   Если (SkelBodySetup)
1878     Вызывает MergedBodySetup->CopyBodyPropertiesFrom(SkelBodySetup)
1879     Выходит из ближайшего цикла или switch — break;
1884 Вызывает MergedBodySetup->AggGeom.EmptyElements()
1886 Перебор — for (USkeletalBodySetup* SkelBodySetup : PhysicsAsset->SkeletalBodySetups)
1888   Если (!SkelBodySetup)
1890     Переходит к следующей итерации — continue;
1893   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(SkelBodySetup->BoneName);
1894   Если (BoneIndex == INDEX_NONE)
1896     Переходит к следующей итерации — continue;
1899   Объявляет — const FTransform& BoneTransform = FAnimationRuntime::GetComponentSpaceTransformWithCache( RefSkeleton, BoneSpaceTransforms, BoneIndex, CachedComponentSpaceTransforms, CachedTransformReady);
1903   Вызывает MergedBodySetup->AddCollisionFrom(SkelBodySetup->AggGeom)
1906   Цикл — for (int32 ShapeType = 0; ShapeType < EAggCollisionShape::Unknown; ++ShapeType)
1908     Объявляет — const EAggCollisionShape::Type Type = static_cast<EAggCollisionShape::Type>(ShapeType);
1909     Объявляет — const int32 PrevCount = SkelBodySetup->AggGeom.GetElementCount(Type);
1910     Объявляет — const int32 TotalCount = MergedBodySetup->AggGeom.GetElementCount(Type);
1911     Цикл — for (int32 ElemIndex = TotalCount - PrevCount; ElemIndex < TotalCount; ++ElemIndex)
1913       Объявляет — FKShapeElem* Elem = MergedBodySetup->AggGeom.GetElement(Type, ElemIndex);
1914       Если (Elem)
1916         Вызывает MergedBodySetup->AggGeom.VisitShapeAndContainer(*Elem, [&BoneTransform](auto& TypedElem, auto&) { if constexpr (requires { TypedElem.SetTransform(FTransform::Identity); }) { TypedElem.SetTransform(TypedElem.GetTransform() * BoneTransform); } })
1928 Записывает в MergedBodySetup->bNeverNeedsCookedCollisionData значение true
1929 Вызывает MergedBodySetup->CreatePhysicsMeshes()
```

<a id="sym-1321049"></a>

## UInstancedSkinnedMeshComponent::BuildMergedBodySetup::__anon935effb20402

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1917 · function

```
UInstancedSkinnedMeshComponent::BuildMergedBodySetup::__anon935effb20402(auto& TypedElem, auto&)
```

Лямбда AST · строки 1917–1922

```
1916 Захват лямбды — [&BoneTransform]
1918 Если (requires { TypedElem.SetTransform(FTransform::Identity); })
1920   Вызывает TypedElem.SetTransform(TypedElem.GetTransform() * BoneTransform)
```

<a id="sym-1321050"></a>

## UInstancedSkinnedMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1932 · function

```
bool UInstancedSkinnedMeshComponent::ShouldCreatePhysicsState() const
```

AST · строки 1932–1935

```
1934 Возвращает !bDisableCollision && (IsRegistered() || (IsPreRegistering() && AllowsAsyncPhysicsStateCreation())) && !IsBeingDestroyed() && GetSkinnedAsset() && IsCollisionEnabled()
```

<a id="sym-1321051"></a>

## UInstancedSkinnedMeshComponent::CreateAllInstanceBodies

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1937 · function

```
void UInstancedSkinnedMeshComponent::CreateAllInstanceBodies()
```

AST · строки 1937–1954

```
1939 Объявляет — const int32 NumInstances = InstanceData.Num();
1940 Если (GetBodySetup() == nullptr)
1942   Вызывает UE_LOGF(LogInstancedSkinnedMesh, Warning, "Instance Skinned Mesh Component unable to create InstanceBodies!")
1943   Завершает вызов без значения
1946 Объявляет — TArray<FTransform> WorldTransforms;
1947 Вызывает WorldTransforms.SetNumUninitialized(NumInstances)
1948 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
1950   Записывает в WorldTransforms[InstanceIndex] значение FTransform(InstanceData[InstanceIndex].Transform) * GetComponentTransform()
1953 Вызывает InstancePhysicsBodies->CreateAll(WorldTransforms)
```

<a id="sym-1321052"></a>

## UInstancedSkinnedMeshComponent::ClearAllInstanceBodies

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1956 · function

```
void UInstancedSkinnedMeshComponent::ClearAllInstanceBodies()
```

Передаёт управление InstancePhysicsBodies->ClearAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1956–1959

```
1958 Вызывает InstancePhysicsBodies->ClearAll()
```

<a id="sym-1321053"></a>

## UInstancedSkinnedMeshComponent::UpdateInstanceBodyTransform

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1961 · function

```
void UInstancedSkinnedMeshComponent::UpdateInstanceBodyTransform(int32 InstanceIndex,const FTransform & WorldSpaceInstanceTransform,bool bTeleport)
```

AST · строки 1961–1966

```
1963 Вызывает check(bPhysicsStateCreated)
1965 Вызывает InstancePhysicsBodies->UpdateTransform(InstanceIndex, WorldSpaceInstanceTransform, bTeleport)
```

<a id="sym-1321054"></a>

## UInstancedSkinnedMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1968 · function

```
void UInstancedSkinnedMeshComponent::OnCreatePhysicsState()
```

AST · строки 1968–1980

```
1970 Вызывает check(InstancePhysicsBodies->Num() == 0)
1972 Объявляет — FPhysScene* PhysScene = GetWorld()->GetPhysicsScene();
1973 Если (!PhysScene)
1975   Завершает вызов без значения
1978 Вызывает CreateAllInstanceBodies()
1979 Вызывает USceneComponent::OnCreatePhysicsState()
```

<a id="sym-1321055"></a>

## UInstancedSkinnedMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1982 · function

```
void UInstancedSkinnedMeshComponent::OnDestroyPhysicsState()
```

AST · строки 1982–1986

```
1984 Вызывает USceneComponent::OnDestroyPhysicsState()
1985 Вызывает ClearAllInstanceBodies()
```

<a id="sym-1321056"></a>

## UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 1988 · function

```
void UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 1988–2001

```
1990 Вызывает USceneComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(OutRootedObjects)
1992 Если (BodyInstance.bNotifyRigidBodyCollision)
1994   Если (FPhysScene* PhysScene = GetWorld()->GetPhysicsScene())
1996     Вызывает PhysScene->UnRegisterForCollisionEvents(this)
2000 Вызывает InstancePhysicsBodies->BeginAsyncDestroy()
```

<a id="sym-1321057"></a>

## UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2003 · function

```
bool UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

AST · строки 2003–2009

```
2005 Вызывает USceneComponent::OnAsyncDestroyPhysicsState(Timeout)
2007 Вызывает InstancePhysicsBodies->AsyncDestroy()
2008 Возвращает true
```

<a id="sym-1321058"></a>

## UInstancedSkinnedMeshComponent::GetBodyInstance

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2011 · function

```
FBodyInstance * UInstancedSkinnedMeshComponent::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

Возвращает результат InstancePhysicsBodies->GetBodyInstance с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2011–2014

```
2013 Возвращает InstancePhysicsBodies->GetBodyInstance(Index)
```

<a id="sym-1321059"></a>

## UInstancedSkinnedMeshComponent::RecreateInstanceBody

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2016 · function

```
void UInstancedSkinnedMeshComponent::RecreateInstanceBody(int32 InstanceBodyIndex)
```

AST · строки 2016–2023

```
2018 Если (InstanceData.IsValidIndex(InstanceBodyIndex))
2020   Объявляет — const FTransform InstanceTM = FTransform(InstanceData[InstanceBodyIndex].Transform) * GetComponentTransform();
2021   Вызывает InstancePhysicsBodies->Recreate(InstanceBodyIndex, InstanceTM)
```

<a id="sym-1321060"></a>

## UInstancedSkinnedMeshComponent::GetPhysicsObjectById

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2025 · function

```
Chaos::FPhysicsObject * UInstancedSkinnedMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

Возвращает результат InstancePhysicsBodies->GetPhysicsObjectById с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2025–2028

```
2027 Возвращает InstancePhysicsBodies->GetPhysicsObjectById(Id)
```

<a id="sym-1321061"></a>

## UInstancedSkinnedMeshComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2030 · function

```
TArray<Chaos::FPhysicsObject * > UInstancedSkinnedMeshComponent::GetAllPhysicsObjects() const
```

Возвращает результат InstancePhysicsBodies->GetAllPhysicsObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2030–2033

```
2032 Возвращает InstancePhysicsBodies->GetAllPhysicsObjects()
```

<a id="sym-1321062"></a>

## UInstancedSkinnedMeshComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2035 · function

```
bool UInstancedSkinnedMeshComponent::CanEditSimulatePhysics()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2035–2038

```
2037 Возвращает false
```

<a id="sym-1321063"></a>

## UInstancedSkinnedMeshComponent::LineTraceComponent

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2040 · function

```
bool UInstancedSkinnedMeshComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

Возвращает результат InstancePhysicsBodies->LineTrace с аргументами OutHit, Start, End, Params.bTraceComplex, Params.bReturnPhysicalMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2040–2043

```
2042 Возвращает InstancePhysicsBodies->LineTrace(OutHit, Start, End, Params.bTraceComplex, Params.bReturnPhysicalMaterial)
```

<a id="sym-1321064"></a>

## UInstancedSkinnedMeshComponent::SweepComponent

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2045 · function

```
bool UInstancedSkinnedMeshComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex)
```

Возвращает результат InstancePhysicsBodies->Sweep с аргументами OutHit, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2045–2048

```
2047 Возвращает InstancePhysicsBodies->Sweep(OutHit, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex)
```

<a id="sym-1321065"></a>

## UInstancedSkinnedMeshComponent::OverlapComponent

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2050 · function

```
bool UInstancedSkinnedMeshComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape) const
```

Возвращает результат InstancePhysicsBodies->Overlap с аргументами Pos, Rot, CollisionShape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2050–2053

```
2052 Возвращает InstancePhysicsBodies->Overlap(Pos, Rot, CollisionShape)
```

<a id="sym-1321066"></a>

## UInstancedSkinnedMeshComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2055 · function

```
bool UInstancedSkinnedMeshComponent::ComponentOverlapComponentImpl(UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Quat,const FCollisionQueryParams & Params)
```

AST · строки 2055–2064

```
2057 Если (PrimComp->IsA<UInstancedSkinnedMeshComponent>())
2059   Вызывает UE_LOGF(LogCollision, Warning, "ComponentOverlapComponent : (%ls) Does not support InstancedSkinnedMesh vs InstancedSkinnedMesh overlap", *PrimComp->GetPathName())
2060   Возвращает false
2063 Возвращает InstancePhysicsBodies->OverlapComponent(PrimComp->GetBodyInstance(), Pos, Quat)
```

<a id="sym-1321067"></a>

## UInstancedSkinnedMeshComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2066 · function

```
bool UInstancedSkinnedMeshComponent::ComponentOverlapMultiImpl(TArray<FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 2066–2071

```
2068 Вызывает OutOverlaps.Reset()
2070 Возвращает InstancePhysicsBodies->OverlapMulti(OutOverlaps, Pos, Rot, TestChannel, Params, ObjectQueryParams)
```

<a id="sym-1321068"></a>

## UInstancedSkinnedMeshComponent::OnActorEnableCollisionChanged

Source/Runtime/Engine/Private/Components/InstancedSkinnedMeshComponent.cpp, строка 2073 · function

```
void UInstancedSkinnedMeshComponent::OnActorEnableCollisionChanged()
```

AST · строки 2073–2079

```
2075 Если (IsRegistered() && GetSkinnedAsset())
2077   Вызывает RecreatePhysicsState()
```

<a id="sym-1321069"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInterpToMovementComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321070"></a>

## UInterpToMovementComponent::UInterpToMovementComponent

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 14 · function

```
UInterpToMovementComponent::UInterpToMovementComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–34

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bUpdateOnlyIfRendered значение false
18 Записывает в bForceSubStepping значение false
20 Записывает в bWantsInitializeComponent значение true
21 Записывает в bAutoRegisterPhysicsVolumeUpdates значение false
22 Записывает в bComponentShouldUpdatePhysicsVolume значение false
24 Записывает в MaxSimulationTimeStep значение 0.05f
25 Записывает в MaxSimulationIterations значение 8
27 Записывает в bIsWaiting значение false
28 Записывает в TimeMultiplier значение 1.0f
29 Записывает в Duration значение 1.0f
30 Записывает в CurrentDirection значение 1.0f
31 Записывает в CurrentTime значение 0.0f
32 Записывает в bStopped значение false
33 Записывает в bPointsFinalized значение false
```

<a id="sym-1321071"></a>

## UInterpToMovementComponent::StopMovementImmediately

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 36 · function

```
void UInterpToMovementComponent::StopMovementImmediately()
```

AST · строки 36–44

```
38 Записывает в bStopped значение true
39 Объявляет — FHitResult FakeHit;
40 Вызывает OnInterpToStop.Broadcast(FakeHit, CurrentTime)
43 Вызывает Super::StopMovementImmediately()
```

<a id="sym-1321072"></a>

## UInterpToMovementComponent::TickComponent

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 47 · function

```
void UInterpToMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 47–188

```
49 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_InterpToMovementComponent_TickComponent)
50 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
53 Если (!UpdatedComponent || ShouldSkipUpdate(DeltaTime))
55   Завершает вызов без значения
57 Объявляет — AActor* ActorOwner = UpdatedComponent->GetOwner();
58 Если (!ActorOwner || !CheckStillInWorld())
60   Завершает вызов без значения
63 Если (UpdatedComponent->IsSimulatingPhysics())
65   Завершает вызов без значения
67 Если ((bStopped == true ) || ( !IsValid(ActorOwner) ) )
69   Завершает вызов без значения
71 Если ( ControlPoints.Num()== 0 )
73   Завершает вызов без значения
77 Вызывает UpdateControlPoints(false)
79 Объявляет — float RemainingTime = DeltaTime;
80 Если (SpeedMultiplier > 0.f)
82   Обновляет RemainingTime операцией *= с SpeedMultiplier
84 Объявляет — int32 NumBounces = 0;
85 Объявляет — int32 Iterations = 0;
86 Объявляет — FHitResult Hit(1.f);
88 Объявляет — FVector WaitPos = FVector::ZeroVector;
89 Если (bIsWaiting == true)
91   Записывает в WaitPos значение UpdatedComponent->GetComponentLocation()
93 Цикл с условием — while (RemainingTime >= MIN_TICK_TIME && (Iterations < MaxSimulationIterations) && IsValid(ActorOwner) && UpdatedComponent && IsActive())
95   Операция — Iterations++
97   Объявляет — const float TimeTick = ShouldUseSubStepping() ? GetSimulationTimeStep(RemainingTime, Iterations) : RemainingTime;
98   Обновляет RemainingTime операцией -= с TimeTick
101   Объявляет — const float TargetTime = FMath::Clamp(CurrentTime + ((TimeTick*TimeMultiplier)*CurrentDirection), 0.0f, 1.0f);
102   Объявляет — FVector MoveDelta = ComputeMoveDelta(TargetTime);
105   Записывает в Velocity значение MoveDelta / TimeTick
108   Объявляет — FRotator CurrentRotation = UpdatedComponent->GetComponentRotation();
111   Если ((bPauseOnImpact == false ) && (BehaviourType != EInterpToBehaviourType::OneShot))
114     Вызывает SafeMoveUpdatedComponent(MoveDelta, CurrentRotation, bSweep, Hit, TeleportType)
116   Иначе
119     Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, MoveComponentFlags | MOVECOMP_NeverIgnoreBlockingOverlaps);
120     Вызывает MoveUpdatedComponent(MoveDelta, CurrentRotation, bSweep, &Hit, TeleportType)
124   Если (!IsValid(ActorOwner) || !UpdatedComponent || !IsActive())
126     Завершает вызов без значения
130   Объявляет — float AlphaRemainder = 0.0f;
131   Если (bIsWaiting == false)
134     Объявляет — const float TimeDeltaAtHit = TimeTick * Hit.Time;
136     Записывает в CurrentTime значение CalculateNewTime(CurrentTime, TimeDeltaAtHit, Hit, true, bStopped, AlphaRemainder)
140   Если (Hit.Time != 0.f)
143     Если (bIsWaiting == true)
145       Вызывает OnWaitEndDelegate.Broadcast(Hit, CurrentTime)
146       Записывает в bIsWaiting значение false
151   Объявляет — float SubTickTimeRemaining = 0.0f;
152   Если (!Hit.bBlockingHit)
154     Если (bStopped == true)
156       Записывает в Velocity значение FVector::ZeroVector
157       Выходит из ближайшего цикла или switch — break;
162     Если (AlphaRemainder != 0.0f)
164       Операция — NumBounces++
165       Записывает в SubTickTimeRemaining значение (AlphaRemainder * Duration)
168   Иначе
170     Если (HandleHitWall(Hit, TimeTick, MoveDelta))
172       Выходит из ближайшего цикла или switch — break;
175     Операция — NumBounces++
176     Записывает в SubTickTimeRemaining значение TimeTick * (1.f - Hit.Time)
180   Если (NumBounces <= 2 && SubTickTimeRemaining >= MIN_TICK_TIME)
182     Обновляет RemainingTime операцией += с SubTickTimeRemaining
183     Операция — Iterations--
187 Вызывает UpdateComponentVelocity()
```

<a id="sym-1321073"></a>

## UInterpToMovementComponent::CalculateNewTime

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 190 · function

```
float UInterpToMovementComponent::CalculateNewTime(float TimeNow,float Delta,FHitResult & HitResult,bool InBroadcastEvent,bool & OutStopped,float & OutTimeRemainder)
```

AST · строки 190–246

```
192 Записывает в OutTimeRemainder значение 0.0f
193 Объявляет — float NewTime = TimeNow;
194 Записывает в OutStopped значение false
195 Если (bIsWaiting == false)
197   Обновляет NewTime операцией += с ((Delta*TimeMultiplier)*CurrentDirection)
198   Если (NewTime >= 1.0f)
200     Записывает в OutTimeRemainder значение NewTime - 1.0f
201     Если (BehaviourType == EInterpToBehaviourType::OneShot)
203       Записывает в NewTime значение 1.0f
204       Записывает в OutStopped значение true
205       Если (InBroadcastEvent == true )
207         Вызывает OnInterpToStop.Broadcast(HitResult, NewTime)
210     Иначе
210       Если (BehaviourType == EInterpToBehaviourType::Loop_Reset)
212         Записывает в NewTime значение 0.0f
213         Если (InBroadcastEvent == true)
215           Вызывает OnResetDelegate.Broadcast(HitResult, NewTime)
218       Иначе
220         Объявляет — FHitResult DummyHit;
221         Записывает в NewTime значение 1.0f
222         Вызывает ReverseDirection(DummyHit, NewTime, InBroadcastEvent)
225   Иначе
225     Если (NewTime < 0.0f)
227       Записывает в OutTimeRemainder значение -NewTime
228       Если (BehaviourType == EInterpToBehaviourType::OneShot_Reverse)
230         Записывает в NewTime значение 0.0f
231         Записывает в OutStopped значение true
232         Если (InBroadcastEvent == true)
234           Вызывает OnInterpToStop.Broadcast(HitResult, NewTime)
237       Иначе
237         Если (BehaviourType == EInterpToBehaviourType::PingPong)
239           Объявляет — FHitResult DummyHit;
240           Записывает в NewTime значение 0.0f
241           Вызывает ReverseDirection(DummyHit, NewTime, InBroadcastEvent)
245 Возвращает NewTime
```

<a id="sym-1321074"></a>

## UInterpToMovementComponent::ComputeMoveDelta

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 248 · function

```
FVector UInterpToMovementComponent::ComputeMoveDelta(float InTime) const
```

AST · строки 248–295

```
250 Объявляет — FVector MoveDelta = FVector::ZeroVector;
251 Объявляет — FVector NewPosition = FVector::ZeroVector;
253 Объявляет — float Time = 0.0f;
254 Объявляет — int32 CurrentControlPoint = INDEX_NONE;
256 Если (InTime >= 1.0f)
258   Записывает в CurrentControlPoint значение ControlPoints.Num() - 1
260 Иначе
262   Цикл — for (int32 iSpline = 0; iSpline < ControlPoints.Num(); iSpline++)
264     Объявляет — float NextTime = Time + ControlPoints[iSpline].Percentage;
265     Если (InTime < NextTime)
267       Записывает в CurrentControlPoint значение iSpline
268       Выходит из ближайшего цикла или switch — break;
270     Записывает в Time значение NextTime
274 Если (CurrentControlPoint != INDEX_NONE)
276   Объявляет — FRotator CurrentRotation = UpdatedComponent->GetComponentRotation();
277   Объявляет — float Base = InTime - ControlPoints[CurrentControlPoint].StartTime;
278   Объявляет — float ThisAlpha = Base / ControlPoints[CurrentControlPoint].Percentage;
279   Объявляет — FVector BeginControlPoint = ControlPoints[CurrentControlPoint].PositionControlPoint;
280   Записывает в BeginControlPoint значение CurrentRotation.RotateVector(BeginControlPoint) + ( ControlPoints[CurrentControlPoint].bPositionIsRelative == true ? StartLocation : FVector::ZeroVector)
282   Объявляет — int32 NextControlPoint = FMath::Clamp(CurrentControlPoint + 1, 0, ControlPoints.Num() - 1);
283   Объявляет — FVector EndControlPoint = ControlPoints[NextControlPoint].PositionControlPoint;
284   Записывает в EndControlPoint значение CurrentRotation.RotateVector(EndControlPoint) + ( ControlPoints[NextControlPoint].bPositionIsRelative == true ? StartLocation : FVector::ZeroVector)
286   Записывает в NewPosition значение FMath::Lerp(BeginControlPoint, EndControlPoint, ThisAlpha)
289 Объявляет — FVector CurrentPosition = UpdatedComponent->GetComponentLocation();
290 Если (CurrentPosition != NewPosition)
292   Записывает в MoveDelta значение NewPosition - CurrentPosition
294 Возвращает MoveDelta
```

<a id="sym-1321075"></a>

## UInterpToMovementComponent::StopSimulating

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 297 · function

```
void UInterpToMovementComponent::StopSimulating(const FHitResult & HitResult)
```

AST · строки 297–302

```
299 Вызывает SetUpdatedComponent(nullptr)
300 Записывает в Velocity значение FVector::ZeroVector
301 Вызывает OnInterpToStop.Broadcast(HitResult, CurrentTime)
```

<a id="sym-1321076"></a>

## UInterpToMovementComponent::HandleHitWall

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 304 · function

```
bool UInterpToMovementComponent::HandleHitWall(const FHitResult & Hit,float Time,const FVector & MoveDelta)
```

AST · строки 304–319

```
306 Объявляет — AActor* ActorOwner = UpdatedComponent ? UpdatedComponent->GetOwner() : NULL;
307 Если (!CheckStillInWorld() || !IsValid(ActorOwner))
309   Возвращает true
311 Вызывает HandleImpact(Hit, Time, MoveDelta)
313 Если (!IsValid(ActorOwner) || !UpdatedComponent)
315   Возвращает true
318 Возвращает false
```

<a id="sym-1321077"></a>

## UInterpToMovementComponent::HandleImpact

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 321 · function

```
void UInterpToMovementComponent::HandleImpact(const FHitResult & Hit,float Time,const FVector & MoveDelta)
```

AST · строки 321–364

```
323 Если ( bPauseOnImpact == false )
325   Выбор ветви — switch(BehaviourType )
327     Ветка EInterpToBehaviourType::OneShot
328       Вызывает OnInterpToStop.Broadcast(Hit, Time)
329       Записывает в bStopped значение true
330       Вызывает StopSimulating(Hit)
331       Завершает вызов без значения
332     Ветка EInterpToBehaviourType::OneShot_Reverse
333       Если ( CurrentDirection == -1.0f)
335         Вызывает OnInterpToStop.Broadcast(Hit, Time)
336         Записывает в bStopped значение true
337         Вызывает StopSimulating(Hit)
338         Завершает вызов без значения
340       Иначе
342         Вызывает ReverseDirection(Hit, Time, true)
344       Выходит из ближайшего цикла или switch — break;
345     Ветка EInterpToBehaviourType::Loop_Reset
347       Записывает в CurrentTime значение 0.0f
348       Вызывает OnResetDelegate.Broadcast(Hit, CurrentTime)
350       Выходит из ближайшего цикла или switch — break;
351     Ветка default
352       Вызывает ReverseDirection(Hit, Time, true)
353       Выходит из ближайшего цикла или switch — break;
356 Иначе
358   Если ( bIsWaiting == false )
360     Вызывает OnWaitBeginDelegate.Broadcast(Hit, Time)
361     Записывает в bIsWaiting значение true
```

<a id="sym-1321078"></a>

## UInterpToMovementComponent::CheckStillInWorld

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 366 · function

```
bool UInterpToMovementComponent::CheckStillInWorld()
```

AST · строки 366–416

```
368 Если (!UpdatedComponent)
370   Возвращает false
372 Объявляет — const UWorld* MyWorld = GetWorld();
373 Если (!MyWorld)
375   Возвращает false
378 Объявляет — AWorldSettings* WorldSettings = MyWorld->GetWorldSettings(true);
379 Если (!WorldSettings->AreWorldBoundsChecksEnabled())
381   Возвращает true
383 Объявляет — AActor* ActorOwner = UpdatedComponent->GetOwner();
384 Если (!IsValid(ActorOwner))
386   Возвращает false
388 Если (!bCheckIfStillInWorld)
390   Возвращает true
392 Если (ActorOwner->GetActorLocation().Z < WorldSettings->KillZ)
394   Объявляет — UDamageType const* DmgType = WorldSettings->KillZDamageType ? WorldSettings->KillZDamageType->GetDefaultObject<UDamageType>() : GetDefault<UDamageType>();
395   Вызывает ActorOwner->FellOutOfWorld(*DmgType)
396   Возвращает false
399 Иначе
399   Если (UpdatedComponent && UpdatedComponent->IsRegistered())
401     Объявляет — const FBox& Box = UpdatedComponent->Bounds.GetBox();
402     Если (Box.Min.X < -HALF_WORLD_MAX || Box.Max.X > HALF_WORLD_MAX || Box.Min.Y < -HALF_WORLD_MAX || Box.Max.Y > HALF_WORLD_MAX || Box.Min.Z < -HALF_WORLD_MAX || Box.Max.Z > HALF_WORLD_MAX)
406       Вызывает UE_LOGF(LogInterpToMovementComponent, Warning, "%ls is outside the world bounds!", *ActorOwner->GetName())
407       Вызывает ActorOwner->OutsideWorldBounds()
409       Вызывает ActorOwner->SetActorEnableCollision(false)
410       Объявляет — FHitResult Hit(1.f);
411       Вызывает StopSimulating(Hit)
412       Возвращает false
415 Возвращает true
```

<a id="sym-1321079"></a>

## UInterpToMovementComponent::ShouldUseSubStepping

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 418 · function

```
bool UInterpToMovementComponent::ShouldUseSubStepping() const
```

AST · строки 418–421

```
420 Возвращает bForceSubStepping
```

<a id="sym-1321080"></a>

## UInterpToMovementComponent::GetSimulationTimeStep

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 423 · function

```
float UInterpToMovementComponent::GetSimulationTimeStep(float RemainingTime,int32 Iterations) const
```

AST · строки 423–448

```
425 Если (RemainingTime > MaxSimulationTimeStep)
427   Если (Iterations < MaxSimulationIterations)
430     Записывает в RemainingTime значение FMath::Min(MaxSimulationTimeStep, RemainingTime * 0.5f)
432   Иначе
436     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
437       Объявляет — static uint32 s_WarningCount = 0;
438       Если ((s_WarningCount++ < 100) || (GFrameCounter & 15) == 0)
440         Вызывает UE_LOGF(LogInterpToMovementComponent, Warning, "GetSimulationTimeStep() - Max iterations %d hit while remaining time %.6f > MaxSimulationTimeStep (%.3f) for '%ls'", MaxSimulationIterations, RemainingTime, MaxSimulationTimeStep, *GetPathNameSafe(UpdatedComponent))
447 Возвращает FMath::Max(MIN_TICK_TIME, RemainingTime)
```

<a id="sym-1321081"></a>

## UInterpToMovementComponent::BeginPlay

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 451 · function

```
void UInterpToMovementComponent::BeginPlay()
```

AST · строки 451–456

```
453 Вызывает Super::BeginPlay()
455 Вызывает FinaliseControlPoints()
```

<a id="sym-1321082"></a>

## UInterpToMovementComponent::ApplyWorldOffset

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 458 · function

```
void UInterpToMovementComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 458–473

```
460 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
463 Обновляет StartLocation операцией += с InOffset
466 Перебор — for (auto& CtrlPoint : ControlPoints)
468   Если (!CtrlPoint.bPositionIsRelative)
470     Обновляет CtrlPoint.PositionControlPoint операцией += с InOffset
```

<a id="sym-1321083"></a>

## UInterpToMovementComponent::UpdateControlPoints

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 475 · function

```
void UInterpToMovementComponent::UpdateControlPoints(bool InForceUpdate)
```

AST · строки 475–523

```
477 Если (UpdatedComponent != nullptr)
479   Если (InForceUpdate == true)
481     Объявляет — FVector BasePosition = UpdatedComponent->GetComponentLocation();
482     Записывает в TotalDistance значение 0.0f
483     Объявляет — FVector CurrentPos = ControlPoints[0].PositionControlPoint;
484     Если (ControlPoints[0].bPositionIsRelative == true)
486       Обновляет CurrentPos операцией += с BasePosition
489     Цикл — for (int32 ControlPoint = 0; ControlPoint < ControlPoints.Num(); ControlPoint++)
491       Если (ControlPoint + 1 < ControlPoints.Num())
493         Объявляет — FVector NextPosition = ControlPoints[ControlPoint + 1].PositionControlPoint;
494         Если ( ControlPoints[ControlPoint+1].bPositionIsRelative == true )
496           Обновляет NextPosition операцией += с BasePosition
498         Записывает в ControlPoints[ControlPoint].DistanceToNext значение (NextPosition - CurrentPos).Size()
500         Обновляет TotalDistance операцией += с ControlPoints[ControlPoint].DistanceToNext
501         Записывает в CurrentPos значение NextPosition
503       Иначе
505         Записывает в ControlPoints[ControlPoint].DistanceToNext значение 0.0f
506         Записывает в ControlPoints[ControlPoint].Percentage значение 1.0f
507         Записывает в ControlPoints[ControlPoint].StartTime значение 1.0f
510     Объявляет — float Percent = 0.0f;
512     Цикл — for (int32 ControlPoint = 0; ControlPoint < ControlPoints.Num(); ControlPoint++)
514       Записывает в ControlPoints[ControlPoint].StartTime значение Percent
515       Если (ControlPoints[ControlPoint].DistanceToNext != 0.0f)
517         Записывает в ControlPoints[ControlPoint].Percentage значение ControlPoints[ControlPoint].DistanceToNext / TotalDistance
518         Обновляет Percent операцией += с ControlPoints[ControlPoint].Percentage
```

<a id="sym-1321084"></a>

## UInterpToMovementComponent::ReverseDirection

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 525 · function

```
void UInterpToMovementComponent::ReverseDirection(const FHitResult & Hit,float Time,bool InBroadcastEvent)
```

AST · строки 525–534

```
528 Если (InBroadcastEvent == true)
530   Вызывает OnInterpToReverse.Broadcast(Hit, Time)
533 Записывает в CurrentDirection значение -CurrentDirection
```

<a id="sym-1321085"></a>

## UInterpToMovementComponent::AddControlPointPosition

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 537 · function

```
void UInterpToMovementComponent::AddControlPointPosition(FVector Pos,bool bPositionIsRelative)
```

AST · строки 537–541

```
539 Вызывает UE_LOGF(LogInterpToMovementComponent, Verbose, "Pos:%ls",*Pos.ToString())
540 Вызывает ControlPoints.Add( FInterpControlPoint(Pos,bPositionIsRelative))
```

<a id="sym-1321086"></a>

## UInterpToMovementComponent::ResetControlPoints

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 543 · function

```
void UInterpToMovementComponent::ResetControlPoints()
```

AST · строки 543–548

```
545 Записывает в bStopped значение true
546 Вызывает ControlPoints.Empty()
547 Записывает в bPointsFinalized значение false
```

<a id="sym-1321087"></a>

## UInterpToMovementComponent::FinaliseControlPoints

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 550 · function

```
void UInterpToMovementComponent::FinaliseControlPoints()
```

AST · строки 550–573

```
552 Если (UpdatedComponent == nullptr)
554   Завершает вызов без значения
556 Если (bPointsFinalized == true)
558   Завершает вызов без значения
560 Записывает в StartLocation значение UpdatedComponent->GetComponentLocation()
561 Записывает в TimeMultiplier значение 1.0f / Duration
562 Если (ControlPoints.Num() != 0)
564   Вызывает UpdateControlPoints(true)
566   Объявляет — FVector MoveDelta = ComputeMoveDelta(0.0f);
567   Объявляет — FRotator CurrentRotation = UpdatedComponent->GetComponentRotation();
568   Объявляет — FHitResult Hit(1.f);
569   Вызывает UpdatedComponent->MoveComponent(MoveDelta, CurrentRotation, false, &Hit)
570   Записывает в bPointsFinalized значение true
```

<a id="sym-1321088"></a>

## UInterpToMovementComponent::RestartMovement

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 575 · function

```
void UInterpToMovementComponent::RestartMovement(float InitialDirection)
```

AST · строки 575–581

```
577 Записывает в CurrentDirection значение InitialDirection
578 Записывает в CurrentTime значение 0.0f
579 Записывает в bIsWaiting значение false
580 Записывает в bStopped значение false
```

<a id="sym-1321089"></a>

## UInterpToMovementComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/InterpToMovementComponent.cpp, строка 584 · function

```
void UInterpToMovementComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 584–592

```
586 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
588 Если (ControlPoints.Num() != 0)
590   Вызывает UpdateControlPoints(true)
```

<a id="sym-1321090"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLODSync,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321091"></a>

## ULODSyncComponent::ULODSyncComponent

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 15 · function

```
ULODSyncComponent::ULODSyncComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–22

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bTickInEditor значение true
20 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
21 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-1321092"></a>

## ULODSyncComponent::OnRegister

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 24 · function

```
void ULODSyncComponent::OnRegister()
```

AST · строки 24–34

```
26 Вызывает Super::OnRegister()
28 Вызывает InitializeSyncComponents()
30 Вызывает UE_LOGF(LogLODSync, Verbose, "Initialized Sync Component")
33 Записывает в CurrentLOD значение FMath::Clamp(CurrentLOD, 0, CurrentNumLODs - 1)
```

<a id="sym-1321093"></a>

## ULODSyncComponent::OnUnregister

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 36 · function

```
void ULODSyncComponent::OnUnregister()
```

AST · строки 36–42

```
38 Вызывает UninitializeSyncComponents()
40 Вызывает UE_LOGF(LogLODSync, Verbose, "Uninitialized Sync Component")
41 Вызывает Super::OnUnregister()
```

<a id="sym-1321094"></a>

## ULODSyncComponent::GetComponentSync

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 44 · function

```
const FComponentSync * ULODSyncComponent::GetComponentSync(const FName & InName) const
```

AST · строки 44–58

```
46 Если (InName != NAME_None)
48   Перебор — for (const FComponentSync& Comp : ComponentsToSync)
50     Если (Comp.Name == InName)
52       Возвращает &Comp
57 Возвращает nullptr
```

<a id="sym-1321095"></a>

## ULODSyncComponent::InitializeSyncComponents

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 60 · function

```
void ULODSyncComponent::InitializeSyncComponents()
```

AST · строки 60–158

```
62 Вызывает DriveComponents.Reset()
63 Вызывает SubComponents.Reset()
65 Объявляет — AActor* Owner = GetOwner();
68 Объявляет — TInlineComponentArray<UPrimitiveComponent*, 16> PrimitiveComponents(Owner);
69 Объявляет — TMap<FName, int32, TInlineSetAllocator<16>> ComponentNameToIndexMap;
71 Объявляет — const int32 NumPrimitiveComponents = PrimitiveComponents.Num();
72 Цикл — for (int32 Index = 0; Index < NumPrimitiveComponents; ++Index)
74   Объявляет — FName ComponentName = PrimitiveComponents[Index]->GetFName();
75   Вызывает ComponentNameToIndexMap.Add(ComponentName, Index)
80 Записывает в CurrentNumLODs значение NumLODs
82 Объявляет — const bool bFindTheMaxLOD = (NumLODs == -1);
84 Перебор — for (const FComponentSync& CompSync : ComponentsToSync)
86   Если (const int32* ComponentIndex = ComponentNameToIndexMap.Find(CompSync.Name))
88     Объявляет — UPrimitiveComponent* PrimComponent = PrimitiveComponents[*ComponentIndex];
89     Если (PrimComponent)
92       Объявляет — ILODSyncInterface* LODInterface = Cast<ILODSyncInterface>(PrimComponent);
93       Если (LODInterface && CompSync.SyncOption != ESyncOption::Disabled)
95         Вызывает PrimComponent->PrimaryComponentTick.AddPrerequisite(this, PrimaryComponentTick)
96         Вызывает SubComponents.Add(PrimComponent)
98         Если (CompSync.SyncOption == ESyncOption::Drive)
100           Вызывает DriveComponents.Add(PrimComponent)
102           Объявляет — const int LODCount = LODInterface->GetNumSyncLODs();
103           Вызывает UE_LOGF(LogLODSync, Verbose, "Adding new component (%ls - LODCount : %d ) to sync.", *CompSync.Name.ToString(), LODCount)
104           Если (bFindTheMaxLOD)
107             Записывает в CurrentNumLODs значение FMath::Max(CurrentNumLODs, LODCount)
108             Вызывает UE_LOGF(LogLODSync, Verbose, "MaxLOD now is set to (%d ).", CurrentNumLODs)
120 Цикл — for (auto Iter = CustomLODMapping.CreateIterator(); Iter; ++Iter)
122   Объявляет — FLODMappingData& Data = Iter.Value();
124   Вызывает Data.InverseMapping.Reset()
126   Объявляет — TMap<int32, int32> InverseMappingIndices;
127   Объявляет — int32 MaxLOD = 0;
128   Цикл — for (int32 Index = 0; Index < Data.Mapping.Num();++Index)
132     Записывает в InverseMappingIndices.FindOrAdd(Data.Mapping[Index]) значение Index
133     Записывает в MaxLOD значение FMath::Max(MaxLOD, Data.Mapping[Index])
137   Вызывает Data.InverseMapping.AddUninitialized(MaxLOD + 1)
138   Объявляет — int32 LastLOD = 0;
139   Цикл — for (int32 Index = 0; Index <= MaxLOD; ++Index)
141     Объявляет — int32* Found = InverseMappingIndices.Find(Index);
142     Если (Found)
144       Записывает в Data.InverseMapping[Index] значение *Found
145       Записывает в LastLOD значение *Found
147     Иначе
150       Записывает в Data.InverseMapping[Index] значение LastLOD
157 Вызывает UpdateLOD()
```

<a id="sym-1321096"></a>

## ULODSyncComponent::RefreshSyncComponents

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 160 · function

```
void ULODSyncComponent::RefreshSyncComponents()
```

AST · строки 160–164

```
162 Вызывает UninitializeSyncComponents()
163 Вызывает InitializeSyncComponents()
```

<a id="sym-1321097"></a>

## ULODSyncComponent::UninitializeSyncComponents

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 166 · function

```
void ULODSyncComponent::UninitializeSyncComponents()
```

AST · строки 166–178

```
168 Перебор — for (UPrimitiveComponent* Component : SubComponents)
170   Если (Component)
172     Вызывает Component->PrimaryComponentTick.RemovePrerequisite(this, PrimaryComponentTick)
176 Вызывает SubComponents.Reset()
177 Вызывает DriveComponents.Reset()
```

<a id="sym-1321098"></a>

## ULODSyncComponent::UpdateLOD

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 180 · function

```
void ULODSyncComponent::UpdateLOD()
```

AST · строки 180–332

```
185 Объявляет — int32 HighestPriLOD = 0xff;
187 Если (DriveComponents.Num() > 0)
191   Объявляет — bool bHaveValidSetting = false;
194   Объявляет — static IConsoleVariable* ForceLODCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForceLOD"));
195   Если (ForceLODCvar && ForceLODCvar->GetInt() >= 0)
197     Записывает в HighestPriLOD значение ForceLODCvar->GetInt()
198     Записывает в bHaveValidSetting значение true
199     Вызывает UE_LOGF(LogLODSync, Verbose, "LOD Sync : Using Cvar r.ForceLod Value to set lodsync [%d]", HighestPriLOD)
201   Иначе
201     Если (ForcedLOD >= 0 && ForcedLOD < CurrentNumLODs)
203       Записывает в HighestPriLOD значение ForcedLOD
204       Записывает в bHaveValidSetting значение true
205       Вызывает UE_LOGF(LogLODSync, Verbose, "LOD Sync : Using ForcedLOD [%d]", ForcedLOD)
207     Иначе
210       Цикл — for (int32 DriveComponentIndex = DriveComponents.Num() - 1; DriveComponentIndex >= 0; DriveComponentIndex--)
212         Объявляет — const UPrimitiveComponent* Component = DriveComponents[DriveComponentIndex];
213         Если (!Component)
215           Переходит к следующей итерации — continue;
218         Объявляет — const ILODSyncInterface* LODInterface = CastChecked<ILODSyncInterface>(Component);
219         Объявляет — const int32 DesiredSyncLOD = LODInterface->GetDesiredSyncLOD();
221         Если (DesiredSyncLOD < 0 || LODInterface->GetBestAvailableLOD() < 0)
225           Переходит к следующей итерации — continue;
228         Объявляет — const int32 DesiredLOD = GetSyncMappingLOD(Component->GetFName(), DesiredSyncLOD);
230         Если (Component->WasRecentlyRendered())
232           Записывает в HighestPriLOD значение DesiredLOD
233           Записывает в bHaveValidSetting значение true
235           Вызывает UE_LOGF(LogLODSync, Verbose, "LOD Sync Drivers : %ls (VISIBLE) - Source LOD [%d] RemappedLOD[%d]", *GetNameSafe(Component), DesiredSyncLOD, DesiredLOD)
238           Выходит из ближайшего цикла или switch — break;
241         Если (!bHaveValidSetting)
244           Записывает в HighestPriLOD значение DesiredLOD
245           Записывает в bHaveValidSetting значение true
248         Вызывает UE_LOGF(LogLODSync, Verbose, "LOD Sync Drivers : %ls - Source LOD [%d] RemappedLOD[%d]", *GetNameSafe(Component), DesiredSyncLOD, DesiredLOD)
252   Если (bHaveValidSetting)
255     Записывает в HighestPriLOD значение FMath::Clamp(HighestPriLOD, MinLOD, CurrentNumLODs - 1)
256     Вызывает UE_LOGF(LogLODSync, Verbose, "LOD Sync : Current LOD (%d)", HighestPriLOD)
258     Объявляет — TArray<int32, TInlineAllocator<16>> SubComponentLODs;
261     Вызывает SubComponentLODs.SetNumUninitialized(SubComponents.Num())
263     Объявляет — bool bFirstIteration = true;
264     Цикл с условием — while (HighestPriLOD < CurrentNumLODs)
271       Объявляет — bool bAllLODsAvailable = true;
272       Цикл — for (int32 SubComponentIndex = 0; SubComponentIndex < SubComponents.Num(); SubComponentIndex++)
274         Объявляет — UPrimitiveComponent* Component = SubComponents[SubComponentIndex];
275         Если (Component)
277           Объявляет — ILODSyncInterface* LODInterface = CastChecked<ILODSyncInterface>(Component);
278           Объявляет — const int32 NewLOD = GetCustomMappingLOD(Component->GetFName(), HighestPriLOD);
283           Если (bFirstIteration)
285             Вызывает LODInterface->SetForceStreamedLOD(NewLOD)
293           Если (NewLOD < LODInterface->GetBestAvailableLOD())
295             Записывает в bAllLODsAvailable значение false
299             Если (!bFirstIteration)
301               Выходит из ближайшего цикла или switch — break;
305           Записывает в SubComponentLODs[SubComponentIndex] значение NewLOD
309       Записывает в bFirstIteration значение false
311       Если (!bAllLODsAvailable)
313         Операция — HighestPriLOD++
314         Переходит к следующей итерации — continue;
318       Цикл — for (int32 SubComponentIndex = 0; SubComponentIndex < SubComponents.Num(); SubComponentIndex++)
320         Объявляет — UPrimitiveComponent* Component = SubComponents[SubComponentIndex];
321         Если (Component)
323           Объявляет — ILODSyncInterface* LODInterface = CastChecked<ILODSyncInterface>(Component);
324           Вызывает LODInterface->SetForceRenderedLOD(SubComponentLODs[SubComponentIndex])
328       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1321099"></a>

## ULODSyncComponent::TickComponent

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 334 · function

```
void ULODSyncComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 334–339

```
336 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
338 Вызывает UpdateLOD()
```

<a id="sym-1321100"></a>

## ULODSyncComponent::GetCustomMappingLOD

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 341 · function

```
int32 ULODSyncComponent::GetCustomMappingLOD(const FName & ComponentName,int32 CurrentWorkingLOD) const
```

AST · строки 341–350

```
343 Объявляет — const FLODMappingData* Found = CustomLODMapping.Find(ComponentName);
344 Если (Found && Found->Mapping.IsValidIndex(CurrentWorkingLOD))
346   Возвращает Found->Mapping[CurrentWorkingLOD]
349 Возвращает CurrentWorkingLOD
```

<a id="sym-1321101"></a>

## ULODSyncComponent::GetSyncMappingLOD

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 352 · function

```
int32 ULODSyncComponent::GetSyncMappingLOD(const FName & ComponentName,int32 CurrentSourceLOD) const
```

AST · строки 352–361

```
354 Объявляет — const FLODMappingData* Found = CustomLODMapping.Find(ComponentName);
355 Если (Found && Found->InverseMapping.IsValidIndex(CurrentSourceLOD))
357   Возвращает Found->InverseMapping[CurrentSourceLOD]
360 Возвращает CurrentSourceLOD
```

<a id="sym-1321102"></a>

## ULODSyncComponent::GetLODSyncDebugText

Source/Runtime/Engine/Private/Components/LODSyncComponent.cpp, строка 363 · function

```
FString ULODSyncComponent::GetLODSyncDebugText() const
```

AST · строки 363–393

```
365 Объявляет — FString OutString;
367 Перебор — for (UPrimitiveComponent* Component : SubComponents)
369   Если (Component)
371     Объявляет — ILODSyncInterface* LODInterface = CastChecked<ILODSyncInterface>(Component);
372     Объявляет — const int32 StreamedLOD = LODInterface->GetForceStreamedLOD();
373     Объявляет — const int32 RenderedLOD = LODInterface->GetForceRenderedLOD();
374     Объявляет — const int32 DesiredSyncLOD = LODInterface->GetDesiredSyncLOD();
376     Если (StreamedLOD >= 0 && StreamedLOD < LODInterface->GetBestAvailableLOD())
379       Обновляет OutString операцией += с FString::Printf(TEXT("%s : %d (%d, %d)\n"), *(Component->GetFName().ToString()), RenderedLOD, DesiredSyncLOD, StreamedLOD)
381     Иначе
381       Если (DesiredSyncLOD >= 0)
383         Обновляет OutString операцией += с FString::Printf(TEXT("%s : %d (%d)\n"), *(Component->GetFName().ToString()), RenderedLOD, DesiredSyncLOD)
385       Иначе
387         Обновляет OutString операцией += с FString::Printf(TEXT("%s : %d\n"), *(Component->GetFName().ToString()), RenderedLOD)
392 Возвращает OutString
```

<a id="sym-1321103"></a>

## FStaticShadowDepthMap::InitRHI

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 55 · function

```
void FStaticShadowDepthMap::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 55–77

```
57 Если (FApp::CanEverRender() && Data && Data->ShadowMapSizeX > 0 && Data->ShadowMapSizeY > 0 && GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
59   Объявляет — const static FLazyName ClassName(TEXT("FStaticShadowDepthMap"));
60   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FStaticShadowDepthMap"), Data->ShadowMapSizeX, Data->ShadowMapSizeY, PF_R16F) .SetClassName(ClassName);
64   Записывает в TextureRHI значение RHICmdList.CreateTexture(Desc)
66   Объявляет — uint32 DestStride = 0;
67   Объявляет — uint8* TextureData = (uint8*)RHICmdList.GetAsImmediate().LockTexture2D(TextureRHI, 0, RLM_WriteOnly, DestStride, false);
68   Объявляет — uint32 RowSize = Data->ShadowMapSizeX * GPixelFormats[PF_R16F].BlockBytes;
70   Цикл — for (int32 Y = 0; Y < Data->ShadowMapSizeY; Y++)
72     Вызывает FMemory::Memcpy(TextureData + DestStride * Y, ((uint8*)Data->DepthSamples.GetData()) + RowSize * Y, RowSize)
75   Вызывает RHICmdList.GetAsImmediate().UnlockTexture2D(TextureRHI, 0, false)
```

<a id="sym-1321104"></a>

## ULightComponentBase::SetCastShadows

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 79 · function

```
void ULightComponentBase::SetCastShadows(bool bNewValue)
```

AST · строки 79–87

```
81 Если (AreDynamicDataChangesAllowed() && CastShadows != bNewValue)
84   Записывает в CastShadows значение bNewValue
85   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321105"></a>

## ULightComponentBase::GetLightColor

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 89 · function

```
FLinearColor ULightComponentBase::GetLightColor() const
```

Возвращает результат FLinearColor с аргументами LightColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FLinearColor(LightColor)
```

<a id="sym-1321106"></a>

## ULightComponentBase::SetCastVolumetricShadow

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 94 · function

```
void ULightComponentBase::SetCastVolumetricShadow(bool bNewValue)
```

AST · строки 94–102

```
96 Если (AreDynamicDataChangesAllowed() && bCastVolumetricShadow != bNewValue)
99   Записывает в bCastVolumetricShadow значение bNewValue
100   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321107"></a>

## ULightComponentBase::SetCastDeepShadow

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 104 · function

```
void ULightComponentBase::SetCastDeepShadow(bool bNewValue)
```

AST · строки 104–112

```
106 Если (AreDynamicDataChangesAllowed() && bCastDeepShadow != bNewValue)
109   Записывает в bCastDeepShadow значение bNewValue
110   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321108"></a>

## ULightComponentBase::SetAffectReflection

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 114 · function

```
void ULightComponentBase::SetAffectReflection(bool bNewValue)
```

AST · строки 114–122

```
116 Если (AreDynamicDataChangesAllowed() && bAffectReflection != bNewValue)
119   Записывает в bAffectReflection значение bNewValue
120   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321109"></a>

## ULightComponentBase::SetAffectGlobalIllumination

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 124 · function

```
void ULightComponentBase::SetAffectGlobalIllumination(bool bNewValue)
```

AST · строки 124–132

```
126 Если (AreDynamicDataChangesAllowed() && bAffectGlobalIllumination != bNewValue)
129   Записывает в bAffectGlobalIllumination значение bNewValue
130   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321110"></a>

## ULightComponentBase::SetCastRaytracedShadow

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 135 · function

```
void ULightComponentBase::SetCastRaytracedShadow(bool bNewValue)
```

AST · строки 135–150

```
137 Если (AreDynamicDataChangesAllowed())
139   Если (bNewValue && CastRaytracedShadow == ECastRayTracedShadow::Disabled)
141     Записывает в CastRaytracedShadow значение ECastRayTracedShadow::UseProjectSetting
142     Вызывает MarkRenderStateDirty()
144   Иначе
144     Если (!bNewValue && CastRaytracedShadow > ECastRayTracedShadow::Disabled)
146       Записывает в CastRaytracedShadow значение ECastRayTracedShadow::Disabled
147       Вызывает MarkRenderStateDirty()
```

<a id="sym-1321111"></a>

## ULightComponentBase::SetCastRaytracedShadows

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 152 · function

```
void ULightComponentBase::SetCastRaytracedShadows(ECastRayTracedShadow::Type bNewValue)
```

AST · строки 152–160

```
154 Если (AreDynamicDataChangesAllowed() && CastRaytracedShadow != bNewValue)
157   Записывает в CastRaytracedShadow значение bNewValue
158   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321112"></a>

## ULightComponentBase::SetSamplesPerPixel

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 162 · function

```
void ULightComponentBase::SetSamplesPerPixel(int NewValue)
```

AST · строки 162–170

```
164 Если (AreDynamicDataChangesAllowed() && SamplesPerPixel != NewValue)
167   Записывает в SamplesPerPixel значение NewValue
168   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321113"></a>

## ULightComponentBase::Serialize

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 172 · function

```
void ULightComponentBase::Serialize(FArchive & Ar)
```

AST · строки 172–205

```
174 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
176 Вызывает Super::Serialize(Ar)
178 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LevelInstanceStaticLightingSupport)
181   Записывает в OriginalLightGuid значение LightGuid
182   Вызывает LightGuid.Invalidate()
185 Если (Ar.UEVer() < VER_UE4_INVERSE_SQUARED_LIGHTS_DEFAULT)
187   Записывает в Intensity значение Brightness_DEPRECATED
190 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
192 Если (Ar.IsLoading() && (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RayTracedShadowsType))
194   Записывает в CastRaytracedShadow значение bCastRaytracedShadow_DEPRECATED == 0? ECastRayTracedShadow::Disabled : ECastRayTracedShadow::UseProjectSetting
197 Ветка препроцессора — #if WITH_EDITOR
198   Если (Ar.IsSaving() && Ar.IsObjectReferenceCollector() && !Ar.IsCooking())
200     Объявляет — FSoftObjectPathSerializationScope EditorOnlyScope(ESoftObjectPathCollectType::EditorOnlyCollect);
201     Объявляет — FSoftObjectPath SpritePath(GLightSpriteAssetName);
202     Операция — Ar << SpritePath
```

<a id="sym-1321114"></a>

## ULightComponentBase::PostDuplicate

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 210 · function

```
void ULightComponentBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 210–219

```
212 Вызывает Super::PostDuplicate(DuplicateMode)
214 Если (DuplicateMode == EDuplicateMode::Normal)
217   Вызывает UpdateLightGUIDs()
```

<a id="sym-1321115"></a>

## ULightComponentBase::PostEditImport

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 228 · function

```
void ULightComponentBase::PostEditImport()
```

AST · строки 228–233

```
230 Вызывает Super::PostEditImport()
232 Вызывает UpdateLightGUIDs()
```

<a id="sym-1321116"></a>

## ULightComponentBase::UpdateLightSpriteTexture

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 235 · function

```
void ULightComponentBase::UpdateLightSpriteTexture()
```

AST · строки 235–244

```
237 Если (SpriteComponent != NULL)
239   Вызывает SpriteComponent->SetSprite(GetEditorSprite())
241   Объявляет — float SpriteScale = GetEditorSpriteScale();
242   Вызывает SpriteComponent->SetRelativeScale3D(FVector(SpriteScale))
```

<a id="sym-1321117"></a>

## ULightComponentBase::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 246 · function

```
void ULightComponentBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 246–252

```
248 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
251 Вызывает UpdateLightSpriteTexture()
```

<a id="sym-1321118"></a>

## ULightComponentBase::ValidateLightGUIDs

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 259 · function

```
void ULightComponentBase::ValidateLightGUIDs()
```

AST · строки 259–269

```
262 Если (!OriginalLightGuid.IsValid())
264   Вызывает UpdateLightGUIDs()
268 Записывает в LightGuid значение (OriginalLightGuid.IsValid() && GetOwner() )? FGuid::Combine( OriginalLightGuid , FActorInstanceGuid::GetActorInstanceGuid(*GetOwner())) : FGuid()
```

<a id="sym-1321119"></a>

## ULightComponentBase::UpdateLightGUIDs

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 271 · function

```
void ULightComponentBase::UpdateLightGUIDs()
```

AST с фрагментами · строки 271–291

```
273 Если (HasStaticShadowing())
275   Ветка препроцессора — #if WITH_EDITOR
276     Если (IsRunningCookCommandlet())
278       Записывает в OriginalLightGuid значение FGuid::NewDeterministicGuid(GetFullName())
280     Фрагмент с неоднозначным синтаксисом — else
283   Записывает в OriginalLightGuid значение FGuid::NewGuid()
286 Иначе
288   Записывает в OriginalLightGuid значение FGuid()
290 Записывает в LightGuid значение (OriginalLightGuid.IsValid() && GetOwner() )? FGuid::Combine( OriginalLightGuid , FActorInstanceGuid::GetActorInstanceGuid(*GetOwner())) : FGuid()
```

<a id="sym-1321120"></a>

## ULightComponentBase::HasStaticLighting

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 293 · function

```
bool ULightComponentBase::HasStaticLighting() const
```

AST · строки 293–296

```
295 Возвращает (Mobility == EComponentMobility::Static) && GetOwner()
```

<a id="sym-1321121"></a>

## ULightComponentBase::HasStaticShadowing

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 298 · function

```
bool ULightComponentBase::HasStaticShadowing() const
```

AST · строки 298–301

```
300 Возвращает (Mobility != EComponentMobility::Movable) && GetOwner()
```

<a id="sym-1321122"></a>

## ULightComponentBase::PostLoad

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 304 · function

```
void ULightComponentBase::PostLoad()
```

AST · строки 304–313

```
306 Вызывает Super::PostLoad()
308 Если (!HasStaticShadowing())
310   Вызывает OriginalLightGuid.Invalidate()
311   Вызывает LightGuid.Invalidate()
```

<a id="sym-1321123"></a>

## ULightComponentBase::OnRegister

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 315 · function

```
void ULightComponentBase::OnRegister()
```

AST · строки 315–337

```
317 Вызывает Super::OnRegister()
319 Вызывает ValidateLightGUIDs()
321 Если (SpriteComponent)
323   Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("Lighting")
324   Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Lighting", "Lighting")
326   Вызывает UpdateLightSpriteTexture()
329 Ветка препроцессора — #if WITH_EDITOR
330   Если (bAffectsWorld && HasStaticShadowing())
332     Вызывает FStaticLightingSystemInterface::OnLightComponentRegistered.Broadcast(this)
336 Вызывает PrecachePSOs()
```

<a id="sym-1321124"></a>

## ULightComponentBase::OnUnregister

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 339 · function

```
void ULightComponentBase::OnUnregister()
```

AST · строки 339–347

```
341 Ветка препроцессора — #if WITH_EDITOR
343   Вызывает FStaticLightingSystemInterface::OnLightComponentUnregistered.Broadcast(this)
346 Вызывает Super::OnUnregister()
```

<a id="sym-1321125"></a>

## ULightComponentBase::CanEditChange

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 349 · function

```
bool ULightComponentBase::CanEditChange(const FProperty * InProperty) const
```

AST · строки 349–362

```
351 Если (InProperty)
353   Объявляет — FString PropertyName = InProperty->GetName();
355   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponentBase, VolumetricScatteringIntensity))
357     Возвращает Mobility != EComponentMobility::Static
361 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1321126"></a>

## ULightComponentBase::ShouldCollideWhenPlacing

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 365 · function

```
bool ULightComponentBase::ShouldCollideWhenPlacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 365–368

```
367 Возвращает true
```

<a id="sym-1321127"></a>

## ULightComponentBase::GetPlacementExtent

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 370 · function

```
FBoxSphereBounds ULightComponentBase::GetPlacementExtent() const
```

AST · строки 370–377

```
372 Объявляет — FBoxSphereBounds NewBounds;
373 Записывает в NewBounds.Origin значение FVector::ZeroVector
374 Записывает в NewBounds.BoxExtent значение FVector(25.0f, 25.0f, 25.0f)
375 Записывает в NewBounds.SphereRadius значение 12.5f
376 Возвращает NewBounds
```

<a id="sym-1321128"></a>

## FLightRenderParameters::MakeShaderParameters

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 379 · function

```
void FLightRenderParameters::MakeShaderParameters(const FViewMatrices & ViewMatrices,float Exposure,FLightShaderParameters & OutShaderParameters) const
```

AST · строки 379–401

```
381 Записывает в OutShaderParameters.TranslatedWorldPosition значение FVector3f(ViewMatrices.GetPreViewTranslation() + WorldPosition)
382 Записывает в OutShaderParameters.InvRadius значение InvRadius
383 Записывает в OutShaderParameters.Color значение FVector3f(Color) * GetLightExposureScale(Exposure)
384 Записывает в OutShaderParameters.FalloffExponent значение FalloffExponent
385 Записывает в OutShaderParameters.Direction значение Direction
386 Записывает в OutShaderParameters.SpecularScale значение FMath::Clamp(SpecularScale, 0.f, 1.f)
387 Записывает в OutShaderParameters.DiffuseScale значение FMath::Clamp(DiffuseScale, 0.f, 1.f)
388 Записывает в OutShaderParameters.Tangent значение Tangent
389 Записывает в OutShaderParameters.SourceRadius значение SourceRadius
390 Записывает в OutShaderParameters.SpotAngles значение SpotAngles
391 Записывает в OutShaderParameters.SoftSourceRadius значение SoftSourceRadius
392 Записывает в OutShaderParameters.SourceLength значение SourceLength
393 Записывает в OutShaderParameters.RectLightBarnCosAngle значение RectLightBarnCosAngle
394 Записывает в OutShaderParameters.RectLightBarnLength значение RectLightBarnLength
395 Записывает в OutShaderParameters.RectLightAtlasUVOffset значение RectLightAtlasUVOffset
396 Записывает в OutShaderParameters.RectLightAtlasUVScale значение RectLightAtlasUVScale
397 Записывает в OutShaderParameters.RectLightAtlasMaxLevel значение RectLightAtlasMaxLevel
398 Записывает в OutShaderParameters.IESAtlasIndex значение IESAtlasIndex
399 Записывает в OutShaderParameters.LightFunctionAtlasLightIndex значение LightFunctionAtlasLightIndex
400 Записывает в OutShaderParameters.bAffectsTranslucentLighting значение bAffectsTranslucentLighting
```

<a id="sym-1321129"></a>

## FLightRenderParameters::GetLightExposureScale

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 404 · function

```
float FLightRenderParameters::GetLightExposureScale(float Exposure,float InverseExposureBlend)
```

AST · строки 404–425

```
406 Если (Exposure <= 0.0f)
408   Возвращает 1.0f
411 Объявляет — const float Adaptation = Exposure;
412 Объявляет — const float Alpha = InverseExposureBlend;
421 Объявляет — const float LerpLogScale = -Alpha * log(Adaptation);
422 Объявляет — const float Scale = exp(LerpLogScale);
424 Возвращает Scale
```

<a id="sym-1321130"></a>

## FLightRenderParameters::GetLightExposureScale

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 427 · function

```
float FLightRenderParameters::GetLightExposureScale(float Exposure) const
```

Возвращает результат GetLightExposureScale с аргументами Exposure, InverseExposureBlend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает GetLightExposureScale(Exposure, InverseExposureBlend)
```

<a id="sym-1321131"></a>

## ULightComponentBase::ULightComponentBase

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 432 · function

```
ULightComponentBase::ULightComponentBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 432–452

```
433 Инициализирует — : Super(ObjectInitializer)
435 Записывает в Brightness_DEPRECATED значение 3.1415926535897932f
436 Записывает в Intensity значение 3.1415926535897932f
437 Записывает в LightColor значение FColor::White
438 Записывает в VolumetricScatteringIntensity значение 1.0f
439 Записывает в bAffectsWorld значение true
440 Записывает в CastShadows значение true
441 Записывает в CastStaticShadows значение true
442 Записывает в CastDynamicShadows значение true
443 Записывает в CastRaytracedShadow значение ECastRayTracedShadow::UseProjectSetting
444 Записывает в bCastRaytracedShadow_DEPRECATED значение true
445 Записывает в bAffectReflection значение true
446 Записывает в bAffectGlobalIllumination значение true
447 Ветка препроцессора — #if WITH_EDITORONLY_DATA
448   Записывает в bVisualizeComponent значение true
450 Записывает в DeepShadowLayerDistribution значение 0.5f
451 Записывает в LightComponentId значение FLightComponentId::GetNextId()
```

<a id="sym-1321132"></a>

## ULightComponent::ULightComponent

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 459 · function

```
ULightComponent::ULightComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 459–505

```
460 Инициализирует — : Super(ObjectInitializer)
462 Записывает в Temperature значение 6500.0f
463 Записывает в bUseTemperature значение false
464 Записывает в PreviewShadowMapChannel значение INDEX_NONE
465 Записывает в IndirectLightingIntensity значение 1.0f
466 Записывает в ShadowResolutionScale значение 1.0f
467 Записывает в ShadowBias значение 0.5f
468 Записывает в ShadowSlopeBias значение 0.5f
469 Записывает в ShadowSharpen значение 0.0f
470 Записывает в ContactShadowLength значение 0.0f
471 Записывает в ContactShadowLengthInWS значение false
472 Записывает в ContactShadowCastingIntensity значение 1.0f
473 Записывает в ContactShadowNonCastingIntensity значение 0.0f
474 Записывает в bAllowMegaLights значение true
475 Записывает в MegaLightsShadowMethod значение EMegaLightsShadowMethod::Default
476 Записывает в bOverrideRayEndBias значение false
477 Записывает в RayEndBias значение 0.0f
478 Записывает в bUseIESBrightness значение false
479 Записывает в IESBrightnessScale значение 1.0f
480 Записывает в IESTexture значение NULL
482 Записывает в bAffectTranslucentLighting значение true
483 Записывает в bTransmission значение false
484 Записывает в LightFunctionScale значение FVector(1024.0f, 1024.0f, 1024.0f)
486 Записывает в LightFunctionFadeDistance значение 100000.0f
487 Записывает в DisabledBrightness значение 0.5f
488 Записывает в SpecularScale значение 1.0f
489 Записывает в DiffuseScale значение 1.0f
491 Записывает в bEnableLightShaftBloom значение false
492 Записывает в BloomScale значение .2f
493 Записывает в BloomThreshold значение 0
494 Записывает в BloomMaxBrightness значение 100.0f
495 Записывает в BloomTint значение FColor::White
497 Записывает в RayStartOffsetDepthScale значение .003f
499 Записывает в MaxDrawDistance значение 0.0f
500 Записывает в MaxDistanceFadeRange значение 0.0f
501 Записывает в bAddedToSceneVisible значение false
502 Записывает в bForceCachedShadowsForMovablePrimitives значение false
504 Записывает в SamplesPerPixel значение 1
```

<a id="sym-1321133"></a>

## ULightComponent::AffectsPrimitive

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 507 · function

```
bool ULightComponent::AffectsPrimitive(const UPrimitiveComponent * Primitive) const
```

Возвращает результат AffectsBounds с аргументами Primitive->Bounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–511

```
510 Возвращает AffectsBounds(Primitive->Bounds)
```

<a id="sym-1321134"></a>

## ULightComponent::AffectsBounds

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 513 · function

```
bool ULightComponent::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 513–516

```
515 Возвращает true
```

<a id="sym-1321135"></a>

## ULightComponent::IsShadowCast

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 518 · function

```
bool ULightComponent::IsShadowCast(UPrimitiveComponent * Primitive) const
```

AST · строки 518–528

```
520 Если (Primitive->HasStaticLighting())
522   Возвращает CastShadows && CastStaticShadows
524 Иначе
526   Возвращает CastShadows && CastDynamicShadows
```

<a id="sym-1321136"></a>

## ULightComponent::CastsStaticShadow

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 530 · function

```
bool ULightComponent::CastsStaticShadow() const
```

AST · строки 530–533

```
532 Возвращает CastShadows && CastStaticShadows
```

<a id="sym-1321137"></a>

## ULightComponent::CastsDynamicShadow

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 535 · function

```
bool ULightComponent::CastsDynamicShadow() const
```

AST · строки 535–538

```
537 Возвращает CastShadows && CastDynamicShadows
```

<a id="sym-1321138"></a>

## ULightComponent::TransmitsThroughSurfaces

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 540 · function

```
bool ULightComponent::TransmitsThroughSurfaces() const
```

AST · строки 540–543

```
542 Возвращает bTransmission && CastsDynamicShadow() && !HasStaticShadowing()
```

<a id="sym-1321139"></a>

## ULightComponent::GetContactShadowLengthInWS

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 545 · function

```
bool ULightComponent::GetContactShadowLengthInWS() const
```

Выбирает возвращаемое выражение по условию ContactShadowLengthInWS. При истинном условии вычисляется true, при ложном — false.

AST · строки 545–548

```
547 Возвращает ContactShadowLengthInWS ? true : false
```

<a id="sym-1321140"></a>

## ULightComponent::GetRayEndBias

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 550 · function

```
float ULightComponent::GetRayEndBias() const
```

AST · строки 550–553

```
552 Возвращает bOverrideRayEndBias ? FMath::Max(RayEndBias, 0.0f) : -1.0f
```

<a id="sym-1321141"></a>

## ULightComponent::GetStaticShadowDepthMap

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 555 · function

```
const FStaticShadowDepthMap * ULightComponent::GetStaticShadowDepthMap() const
```

Применяет унарный оператор & к StaticShadowDepthMap и возвращает результат.

AST · строки 555–558

```
557 Возвращает &StaticShadowDepthMap
```

<a id="sym-1321142"></a>

## ULightComponent::ComputeLightBrightness

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 560 · function

```
float ULightComponent::ComputeLightBrightness() const
```

AST · строки 560–579

```
562 Объявляет — float LightBrightness = Intensity;
563 Если (IESTexture)
566   Объявляет — const bool bEVUnit = GetLightUnits() == ELightUnits::EV;
567   Если (bEVUnit)
567     Записывает в LightBrightness значение EV100ToLuminance(Intensity)
569   Если (bUseIESBrightness)
571     Записывает в LightBrightness значение IESTexture->Brightness * IESBrightnessScale
573   Обновляет LightBrightness операцией *= с IESTexture->TextureMultiplier
575   Если (bEVUnit)
575     Записывает в LightBrightness значение LuminanceToEV100(LightBrightness)
578 Возвращает LightBrightness
```

<a id="sym-1321143"></a>

## ULightComponent::SetLightBrightness

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 582 · function

```
void ULightComponent::SetLightBrightness(float InBrightness)
```

AST · строки 582–605

```
584 Если (IESTexture && IESTexture->TextureMultiplier > 0)
587   Объявляет — const bool bEVUnit = GetLightUnits() == ELightUnits::EV;
588   Если (bEVUnit)
588     Записывает в InBrightness значение EV100ToLuminance(InBrightness)
590   Если (bUseIESBrightness && IESBrightnessScale > 0)
592     Записывает в IESTexture->Brightness значение InBrightness / IESBrightnessScale / IESTexture->TextureMultiplier
594   Иначе
596     Записывает в Intensity значение InBrightness / IESTexture->TextureMultiplier
599   Если (bEVUnit)
599     Записывает в Intensity значение LuminanceToEV100(Intensity)
601 Иначе
603   Записывает в Intensity значение InBrightness
```

<a id="sym-1321144"></a>

## ULightComponent::Serialize

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 608 · function

```
void ULightComponent::Serialize(FArchive & Ar)
```

AST · строки 608–634

```
610 Вызывает Super::Serialize(Ar)
612 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
614 Если (Ar.UEVer() >= VER_UE4_STATIC_SHADOW_DEPTH_MAPS)
616   Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MapBuildDataSeparatePackage)
618     Объявляет — FLightComponentMapBuildData* LegacyData = new FLightComponentMapBuildData();
619     Операция — Ar << LegacyData->DepthMap
620     Записывает в LegacyData->ShadowMapChannel значение ShadowMapChannel_DEPRECATED
622     Объявляет — FLightComponentLegacyMapBuildData LegacyLightData;
623     Записывает в LegacyLightData.Id значение OriginalLightGuid
624     Записывает в LegacyLightData.Data значение LegacyData
625     Вызывает GLightComponentsWithLegacyBuildData.AddAnnotation(this, MoveTemp(LegacyLightData))
629 Если ( MinRoughness_DEPRECATED == 1.0f )
631   Записывает в MinRoughness_DEPRECATED значение 0.0f
632   Записывает в SpecularScale значение 0.0f
```

<a id="sym-1321145"></a>

## ULightComponent::PostLoad

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 639 · function

```
void ULightComponent::PostLoad()
```

AST · строки 639–672

```
641 Вызывает Super::PostLoad()
643 Если (LightFunctionMaterial && HasStaticLighting())
646   Вызывает ClearLightFunctionMaterial()
650 Если (!GIsEditor || !GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
652   Записывает в PreviewShadowMapChannel значение INDEX_NONE
656 Если (GetLightUnits() != ELightUnits::EV)
658   Записывает в Intensity значение FMath::Max(0.0f, Intensity)
661 Если (GetLinkerUEVersion() < VER_UE4_LIGHTCOMPONENT_USE_IES_TEXTURE_MULTIPLIER_ON_NON_IES_BRIGHTNESS)
663   Если (IESTexture)
665     Обновляет Intensity операцией /= с IESTexture->TextureMultiplier
666     Записывает в IESBrightnessScale значение FMath::Pow(IESBrightnessScale, 2.2f)
667     Обновляет IESBrightnessScale операцией /= с IESTexture->TextureMultiplier
671 Вызывает PrecachePSOs()
```

<a id="sym-1321146"></a>

## ULightComponent::CanTraceDistanceFieldShadows

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 674 · function

```
bool ULightComponent::CanTraceDistanceFieldShadows() const
```

AST · строки 674–677

```
676 Возвращает CastShadows && CastDynamicShadows && Mobility != EComponentMobility::Static && DoesProjectSupportDistanceFields()
```

<a id="sym-1321147"></a>

## ULightComponent::PreSave

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 680 · function

```
void ULightComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 680–688

```
682 Вызывает Super::PreSave(ObjectSaveContext)
684 Если (!ObjectSaveContext.IsCooking() && !IsTemplate())
686   Вызывает ValidateLightGUIDs()
```

<a id="sym-1321148"></a>

## ULightComponent::CanEditChange

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 690 · function

```
bool ULightComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 690–773

```
692 Если (InProperty)
694   Объявляет — FString PropertyName = InProperty->GetName();
696   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bCastShadowsFromCinematicObjectsOnly))
698     Возвращает Mobility == EComponentMobility::Movable
701   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightingChannels))
703     Возвращает Mobility != EComponentMobility::Static
706   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionMaterial) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionFadeDistance) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, DisabledBrightness))
711     Если (Mobility == EComponentMobility::Static)
713       Возвращает false
717   Если (!CastDynamicShadows && (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowLength) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowLengthInWS) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowCastingIntensity) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowNonCastingIntensity)))
723     Возвращает false
726   Объявляет — const bool bIsRayStartOffset = PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, RayStartOffsetDepthScale);
728   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bUseRayTracedDistanceFieldShadows) || bIsRayStartOffset)
731     Объявляет — bool bCanEdit = CanTraceDistanceFieldShadows();
733     Если (bIsRayStartOffset)
735       Записывает в bCanEdit значение bCanEdit && bUseRayTracedDistanceFieldShadows
738     Возвращает bCanEdit
741   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, CastRaytracedShadow))
743     Возвращает IsRayTracingEnabled()
746   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionFadeDistance) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, DisabledBrightness))
750     Возвращает LightFunctionMaterial != NULL
753   Если (PropertyName == TEXT("LightmassSettings"))
755     Возвращает Mobility != EComponentMobility::Movable
758   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomThreshold) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomMaxBrightness) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomTint))
763     Возвращает bEnableLightShaftBloom
766   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, Temperature))
768     Возвращает bUseTemperature
772 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1321149"></a>

## ULightComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 775 · function

```
void ULightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 775–875

```
777 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
778 Объявляет — const FString PropertyName = PropertyThatChanged ? PropertyThatChanged->GetName() : TEXT("");
781 Если (GetLightUnits() != ELightUnits::EV)
783   Записывает в Intensity значение FMath::Max(0.0f, Intensity)
785 Записывает в SpecularScale значение FMath::Clamp( SpecularScale, 0.0f, 1.0f )
786 Записывает в DiffuseScale значение FMath::Clamp( DiffuseScale, 0.0f, 1.0f )
788 Если (HasStaticLighting())
791   Вызывает ClearLightFunctionMaterial()
793 Ветка препроцессора — #if WITH_EDITOR
794   Объявляет — else if (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionMaterial))
796   Записывает в StashedLightFunctionMaterial значение nullptr
798   Объявляет — else if (StashedLightFunctionMaterial != nullptr)
801   Записывает в LightFunctionMaterial значение StashedLightFunctionMaterial
808 Если ( PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, CastTranslucentShadows) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bCastShadowsFromCinematicObjectsOnly) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, CastDynamicShadows) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bAffectTranslucentLighting) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bTransmission) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, SpecularScale) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, DiffuseScale) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionMaterial) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionScale) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionFadeDistance) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, DisabledBrightness) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ShadowResolutionScale) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ShadowBias) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ShadowSlopeBias) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ShadowSharpen) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowLength) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowCastingIntensity) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowNonCastingIntensity) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, ContactShadowLengthInWS) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bEnableLightShaftBloom) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomScale) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomThreshold) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomMaxBrightness) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, BloomTint) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bUseRayTracedDistanceFieldShadows) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, RayStartOffsetDepthScale) && PropertyName != USceneComponent::GetVisiblePropertyName().ToString() && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightingChannels) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, VolumetricScatteringIntensity) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bCastVolumetricShadow) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bCastDeepShadow) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, CastRaytracedShadow) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bAffectReflection) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bAffectGlobalIllumination) && // Point light properties that shouldn't unbuild lighting
		PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UPointLightComponent, SourceRadius) &&
		PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UPointLightComponent, SoftSourceRadius) &&
		PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UPointLightComponent, SourceLength) &&
		PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UPointLightComponent, InverseExposureBlend) &&
		// Directional light properties that shouldn't unbuild lighting PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, DynamicShadowDistanceMovableLight) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, DynamicShadowDistanceStationaryLight) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, DynamicShadowCascades) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, FarShadowDistance) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, FarShadowCascadeCount) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, CascadeDistributionExponent) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, CascadeTransitionFraction) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, ShadowDistanceFadeoutFraction) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, bUseInsetShadowsForMovableObjects) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, DistanceFieldShadowDistance) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, LightSourceAngle) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, bEnableLightShaftOcclusion) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, OcclusionMaskDarkness) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, OcclusionDepthRange) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, LightShaftOverrideDirection) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, bCastModulatedShadows) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, ModulatedShadowColor) && PropertyName != GET_MEMBER_NAME_STRING_CHECKED(UDirectionalLightComponent, ShadowAmount) && // Properties that should only unbuild lighting for a Static light (can be changed dynamically on a Stationary light) (PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, Intensity) || Mobility == EComponentMobility::Static) && (PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightColor) || Mobility == EComponentMobility::Static) && (PropertyName != GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, Temperature) || Mobility == EComponentMobility::Static) )
871   Вызывает InvalidateLightingCache()
874 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1321150"></a>

## ULightComponent::UpdateLightSpriteTexture

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 877 · function

```
void ULightComponent::UpdateLightSpriteTexture()
```

AST · строки 877–900

```
879 Если ( SpriteComponent != NULL )
881   Если (HasStaticShadowing() && !HasStaticLighting() && bAffectsWorld && CastShadows && CastStaticShadows && PreviewShadowMapChannel == INDEX_NONE && (GetWorld() && !GetWorld()->IsPreviewWorld()))
889     Объявляет — UTexture2D* SpriteTexture = NULL;
890     Объявляет — FCookLoadScope EditorOnlyScope(ECookLoadType::EditorOnly);
891     Записывает в SpriteTexture значение LoadObject<UTexture2D>(NULL, GLightSpriteAssetName)
892     Вызывает SpriteComponent->SetSprite(SpriteTexture)
893     Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f))
895   Иначе
897     Вызывает Super::UpdateLightSpriteTexture()
```

<a id="sym-1321151"></a>

## ULightComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 902 · function

```
void ULightComponent::CheckForErrors()
```

AST · строки 902–925

```
904 Вызывает Super::CheckForErrors()
906 Объявляет — const bool bUsingStaticLighting = HasStaticLighting() && !GetWorld()->GetWorldSettings()->bForceNoPrecomputedLighting && IsStaticLightingAllowed();
910 Объявляет — static const auto CVarDynamicGIMethod = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DynamicGlobalIlluminationMethod"));
911 Объявляет — static const auto CVarLumenAllowed = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Lumen.DiffuseIndirect.Allow"));
913 Объявляет — const bool bLumenEnabled = CVarDynamicGIMethod->GetValueOnGameThread() == 1 && CVarLumenAllowed->GetValueOnGameThread() && DoesPlatformSupportLumenGI(GetScene()->GetShaderPlatform()) && DoesProjectSupportLumenGI(GetScene()->GetShaderPlatform());
918 Если (bUsingStaticLighting && bLumenEnabled)
920   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_StaticLightWithLumen", "is using static lighting while Lumen is enabled. Static lights will fail to render." ))) ->AddToken(FMapErrorToken::Create(FMapErrors::StaticLightWithLumen_Warning))
```

<a id="sym-1321152"></a>

## ULightComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 928 · function

```
void ULightComponent::BeginDestroy()
```

AST · строки 928–936

```
930 Вызывает Super::BeginDestroy()
932 Вызывает BeginReleaseResource(&StaticShadowDepthMap)
935 Вызывает DestroyFence.BeginFence()
```

<a id="sym-1321153"></a>

## ULightComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 938 · function

```
bool ULightComponent::IsReadyForFinishDestroy()
```

AST · строки 938–942

```
941 Возвращает Super::IsReadyForFinishDestroy() && DestroyFence.IsFenceComplete()
```

<a id="sym-1321154"></a>

## ULightComponent::OnRegister

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 944 · function

```
void ULightComponent::OnRegister()
```

AST · строки 944–962

```
947 Вызывает ValidateLightGUIDs()
949 Если (OriginalLightGuid.IsValid() && !HasStaticLighting() && HasStaticShadowing())
952   Если (UMapBuildDataRegistry* DataRegistry = UMapBuildDataRegistry::Get(this))
954     Если (FLightComponentMapBuildData* LightBuildData = DataRegistry->GetLightBuildData(LightGuid))
956       Записывает в PreviewShadowMapChannel значение LightBuildData->ShadowMapChannel
961 Вызывает Super::OnRegister()
```

<a id="sym-1321155"></a>

## ULightComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 964 · function

```
void ULightComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 964–995

```
966 Вызывает Super::CreateRenderState_Concurrent(Context)
968 Если (bAffectsWorld)
970   Объявляет — UWorld* World = GetWorld();
971   Объявляет — const bool bValidIntensity = Intensity > 0.f || GetLightUnits() == ELightUnits::EV;
972   Объявляет — const bool bHidden = !ShouldComponentAddToScene() || !ShouldRender() || !bValidIntensity;
973   Если (!bHidden)
975     Вызывает InitializeStaticShadowDepthMap()
978     Вызывает World->Scene->AddLight(this)
979     Записывает в bAddedToSceneVisible значение true
983   Иначе
983     Если (GIsEditor && !World->IsGameWorld() && CastShadows && CastStaticShadows && HasStaticShadowing() && !HasStaticLighting())
990       Вызывает InitializeStaticShadowDepthMap()
992       Вызывает World->Scene->AddInvisibleLight(this)
```

<a id="sym-1321156"></a>

## ULightComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 997 · function

```
void ULightComponent::SendRenderTransform_Concurrent()
```

AST · строки 997–1002

```
1000 Вызывает GetWorld()->Scene->UpdateLightTransform(this)
1001 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1321157"></a>

## ULightComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1004 · function

```
void ULightComponent::DestroyRenderState_Concurrent()
```

AST · строки 1004–1014

```
1006 Вызывает Super::DestroyRenderState_Concurrent()
1007 Объявляет — UWorld* MyWorld = GetWorld();
1008 Вызывает check(MyWorld != nullptr)
1009 Если (ensure(MyWorld->Scene != nullptr))
1011   Вызывает MyWorld->Scene->RemoveLight(this)
1013 Записывает в bAddedToSceneVisible значение false
```

<a id="sym-1321158"></a>

## ULightComponent::PrecachePSOs

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1016 · function

```
void ULightComponent::PrecachePSOs()
```

AST · строки 1016–1044

```
1018 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
1019   Если (!FApp::CanEverRender() || !IsComponentPSOPrecachingEnabled())
1021     Завершает вызов без значения
1023   Если (LightFunctionMaterial)
1025     Вызывает LightFunctionMaterial->ConditionalPostLoad()
1027     Объявляет — FMaterialInterfacePSOPrecacheParams Params;
1028     Записывает в Params.Priority значение EPSOPrecachePriority::High
1029     Записывает в Params.MaterialInterface значение LightFunctionMaterial
1030     Вызывает Params.VertexFactoryDataList.Add(&FLocalVertexFactory::StaticType)
1032     Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
1033     Объявляет — FGraphEventArray PSOPrecacheCompileEvents;
1034     Вызывает PrecacheMaterialPSOs( { Params }, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents)
1037     Объявляет — auto Callback = [this]() { MarkRenderStateDirty(); };
1041     Вызывает PSOPrecacheComponentData.SetMaterialPSOPrecacheData(this, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents, Callback)
```

<a id="sym-1321159"></a>

## ULightComponent::PrecachePSOs::__anonff0b64180102

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1038 · function

```
ULightComponent::PrecachePSOs::__anonff0b64180102()
```

Лямбда AST · строки 1038–1040

```
1037 Захват лямбды — [this]
1039 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321160"></a>

## ULightComponent::UpdateProxy

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1046 · function

```
void ULightComponent::UpdateProxy(FUpdateLightProxyCallback && Func)
```

AST · строки 1046–1056

```
1048 Если (SceneProxy)
1050   Объявляет — UWorld* World = GetWorld();
1051   Если (World && World->Scene)
1053     Вызывает World->Scene->UpdateLightProxy(this, MoveTemp(Func))
```

<a id="sym-1321161"></a>

## ULightComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1059 · function

```
bool ULightComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

AST · строки 1059–1070

```
1061 Если (ElementIndex == 0)
1063   Записывает в OutOwner значение this
1064   Записывает в OutPropertyPath значение GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightFunctionMaterial)
1065   Записывает в OutProperty значение ULightComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULightComponent, LightFunctionMaterial))
1066   Возвращает true
1069 Возвращает false
```

<a id="sym-1321162"></a>

## ULightComponent::GetLightUnits

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1073 · function

```
ELightUnits ULightComponent::GetLightUnits() const
```

AST · строки 1073–1073

```
1073 Возвращает ELightUnits::Unitless
```

<a id="sym-1321163"></a>

## ULightComponent::SetIntensity

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1076 · function

```
void ULightComponent::SetIntensity(float NewIntensity)
```

AST · строки 1076–1087

```
1079 Если (AreDynamicDataChangesAllowed() && Intensity != NewIntensity)
1082   Записывает в Intensity значение NewIntensity
1085   Вызывает UpdateColorAndBrightness()
```

<a id="sym-1321164"></a>

## ULightComponent::SetIndirectLightingIntensity

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1089 · function

```
void ULightComponent::SetIndirectLightingIntensity(float NewIntensity)
```

AST · строки 1089–1107

```
1092 Если (AreDynamicDataChangesAllowed() && IndirectLightingIntensity != NewIntensity)
1095   Записывает в IndirectLightingIntensity значение NewIntensity
1098   Объявляет — UWorld* World = GetWorld();
1099   Если ( World && World->Scene )
1102     Вызывает World->Scene->UpdateLightColorAndBrightness( this )
1105   Вызывает UpdateColorAndBrightnessEvent.Broadcast(*this)
```

<a id="sym-1321165"></a>

## ULightComponent::SetVolumetricScatteringIntensity

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1109 · function

```
void ULightComponent::SetVolumetricScatteringIntensity(float NewIntensity)
```

AST · строки 1109–1127

```
1112 Если (AreDynamicDataChangesAllowed() && VolumetricScatteringIntensity != NewIntensity)
1115   Записывает в VolumetricScatteringIntensity значение NewIntensity
1118   Объявляет — UWorld* World = GetWorld();
1119   Если ( World && World->Scene )
1122     Вызывает World->Scene->UpdateLightColorAndBrightness( this )
1125   Вызывает UpdateColorAndBrightnessEvent.Broadcast(*this)
```

<a id="sym-1321166"></a>

## ULightComponent::SetLightColor

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1130 · function

```
void ULightComponent::SetLightColor(FLinearColor NewLightColor,bool bSRGB)
```

AST · строки 1130–1134

```
1132 Объявляет — const FColor NewColor(NewLightColor.ToFColor(bSRGB));
1133 Вызывает SetLightFColor(NewColor)
```

<a id="sym-1321167"></a>

## ULightComponent::SetLightFColor

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1136 · function

```
void ULightComponent::SetLightFColor(FColor NewLightColor)
```

AST · строки 1136–1154

```
1139 Если (AreDynamicDataChangesAllowed() && LightColor != NewLightColor)
1142   Записывает в LightColor значение NewLightColor
1145   Объявляет — UWorld* World = GetWorld();
1146   Если ( World && World->Scene )
1149     Вызывает World->Scene->UpdateLightColorAndBrightness( this )
1152   Вызывает UpdateColorAndBrightnessEvent.Broadcast(*this)
```

<a id="sym-1321168"></a>

## ULightComponent::SetTemperature

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1157 · function

```
void ULightComponent::SetTemperature(float NewTemperature)
```

AST · строки 1157–1175

```
1160 Если (AreDynamicDataChangesAllowed() && Temperature != NewTemperature)
1163   Записывает в Temperature значение NewTemperature
1166   Объявляет — UWorld* World = GetWorld();
1167   Если ( World && World->Scene )
1170     Вызывает World->Scene->UpdateLightColorAndBrightness( this )
1173   Вызывает UpdateColorAndBrightnessEvent.Broadcast(*this)
```

<a id="sym-1321169"></a>

## ULightComponent::SetUseTemperature

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1177 · function

```
void ULightComponent::SetUseTemperature(bool bNewValue)
```

AST · строки 1177–1185

```
1179 Если (AreDynamicDataChangesAllowed() && bUseTemperature != bNewValue)
1182   Записывает в bUseTemperature значение bNewValue
1183   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321170"></a>

## ULightComponent::SetLightFunctionMaterial

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1187 · function

```
void ULightComponent::SetLightFunctionMaterial(UMaterialInterface * NewLightFunctionMaterial)
```

AST · строки 1187–1205

```
1190 Если (AreDynamicDataChangesAllowed() && NewLightFunctionMaterial != LightFunctionMaterial)
1193   Ветка препроцессора — #if WITH_EDITOR
1194     Записывает в StashedLightFunctionMaterial значение nullptr
1196   Записывает в LightFunctionMaterial значение NewLightFunctionMaterial
1198   Вызывает PrecachePSOs()
1200   Если (SceneProxy)
1202     Вызывает SceneProxy->SetLightFunctionMaterial_GameThread(this)
```

<a id="sym-1321171"></a>

## ULightComponent::ClearLightFunctionMaterial

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1207 · function

```
void ULightComponent::ClearLightFunctionMaterial()
```

AST · строки 1207–1213

```
1209 Ветка препроцессора — #if WITH_EDITOR
1210   Записывает в StashedLightFunctionMaterial значение LightFunctionMaterial
1212 Записывает в LightFunctionMaterial значение nullptr
```

<a id="sym-1321172"></a>

## ULightComponent::SetLightFunctionScale

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1215 · function

```
void ULightComponent::SetLightFunctionScale(FVector NewLightFunctionScale)
```

AST · строки 1215–1223

```
1217 Если (AreDynamicDataChangesAllowed() && NewLightFunctionScale != LightFunctionScale)
1220   Записывает в LightFunctionScale значение NewLightFunctionScale
1221   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321173"></a>

## ULightComponent::SetLightFunctionFadeDistance

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1225 · function

```
void ULightComponent::SetLightFunctionFadeDistance(float NewLightFunctionFadeDistance)
```

AST · строки 1225–1233

```
1227 Если (AreDynamicDataChangesAllowed() && NewLightFunctionFadeDistance != LightFunctionFadeDistance)
1230   Записывает в LightFunctionFadeDistance значение NewLightFunctionFadeDistance
1231   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321174"></a>

## ULightComponent::SetLightFunctionDisabledBrightness

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1235 · function

```
void ULightComponent::SetLightFunctionDisabledBrightness(float NewValue)
```

AST · строки 1235–1243

```
1237 Если (AreDynamicDataChangesAllowed() && NewValue != DisabledBrightness)
1240   Записывает в DisabledBrightness значение NewValue
1241   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321175"></a>

## ULightComponent::SetAffectTranslucentLighting

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1245 · function

```
void ULightComponent::SetAffectTranslucentLighting(bool bNewValue)
```

AST · строки 1245–1253

```
1247 Если (AreDynamicDataChangesAllowed() && bAffectTranslucentLighting != bNewValue)
1250   Записывает в bAffectTranslucentLighting значение bNewValue
1251   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321176"></a>

## ULightComponent::SetTransmission

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1255 · function

```
void ULightComponent::SetTransmission(bool bNewValue)
```

AST · строки 1255–1266

```
1257 Если (AreDynamicDataChangesAllowed() && bTransmission != bNewValue)
1260   Записывает в bTransmission значение bNewValue
1261   Если (SceneProxy)
1263     Вызывает SceneProxy->SetTransmission_GameThread(this)
```

<a id="sym-1321177"></a>

## ULightComponent::SetEnableLightShaftBloom

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1268 · function

```
void ULightComponent::SetEnableLightShaftBloom(bool bNewValue)
```

AST · строки 1268–1276

```
1270 Если (AreDynamicDataChangesAllowed() && bEnableLightShaftBloom != bNewValue)
1273   Записывает в bEnableLightShaftBloom значение bNewValue
1274   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321178"></a>

## ULightComponent::SetBloomScale

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1278 · function

```
void ULightComponent::SetBloomScale(float NewValue)
```

AST · строки 1278–1286

```
1280 Если (AreDynamicDataChangesAllowed() && BloomScale != NewValue)
1283   Записывает в BloomScale значение NewValue
1284   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321179"></a>

## ULightComponent::SetBloomThreshold

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1288 · function

```
void ULightComponent::SetBloomThreshold(float NewValue)
```

AST · строки 1288–1296

```
1290 Если (AreDynamicDataChangesAllowed() && BloomThreshold != NewValue)
1293   Записывает в BloomThreshold значение NewValue
1294   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321180"></a>

## ULightComponent::SetBloomMaxBrightness

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1298 · function

```
void ULightComponent::SetBloomMaxBrightness(float NewValue)
```

AST · строки 1298–1306

```
1300 Если (AreDynamicDataChangesAllowed() && BloomMaxBrightness != NewValue)
1303   Записывает в BloomMaxBrightness значение NewValue
1304   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321181"></a>

## ULightComponent::SetBloomTint

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1308 · function

```
void ULightComponent::SetBloomTint(FColor NewValue)
```

AST · строки 1308–1316

```
1310 Если (AreDynamicDataChangesAllowed() && BloomTint != NewValue)
1313   Записывает в BloomTint значение NewValue
1314   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321182"></a>

## ULightComponent::SetIESTexture

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1318 · function

```
void ULightComponent::SetIESTexture(UTextureLightProfile * NewValue)
```

AST · строки 1318–1326

```
1320 Если (AreDynamicDataChangesAllowed() && IESTexture != NewValue)
1323   Записывает в IESTexture значение NewValue
1324   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321183"></a>

## ULightComponent::SetUseIESBrightness

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1328 · function

```
void ULightComponent::SetUseIESBrightness(bool bNewValue)
```

AST · строки 1328–1336

```
1330 Если (AreDynamicDataChangesAllowed() && bUseIESBrightness != bNewValue)
1333   Записывает в bUseIESBrightness значение bNewValue
1334   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321184"></a>

## ULightComponent::SetIESBrightnessScale

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1338 · function

```
void ULightComponent::SetIESBrightnessScale(float NewValue)
```

AST · строки 1338–1346

```
1340 Если (AreDynamicDataChangesAllowed() && IESBrightnessScale != NewValue)
1343   Записывает в IESBrightnessScale значение NewValue
1344   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321185"></a>

## ULightComponent::SetShadowBias

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1348 · function

```
void ULightComponent::SetShadowBias(float NewValue)
```

AST · строки 1348–1356

```
1350 Если (AreDynamicDataChangesAllowed() && ShadowBias != NewValue)
1353   Записывает в ShadowBias значение NewValue
1354   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321186"></a>

## ULightComponent::SetShadowSlopeBias

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1358 · function

```
void ULightComponent::SetShadowSlopeBias(float NewValue)
```

AST · строки 1358–1366

```
1360 Если (AreDynamicDataChangesAllowed() && ShadowSlopeBias != NewValue)
1363   Записывает в ShadowSlopeBias значение NewValue
1364   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321187"></a>

## ULightComponent::SetSpecularScale

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1368 · function

```
void ULightComponent::SetSpecularScale(float NewValue)
```

AST · строки 1368–1377

```
1370 Записывает в NewValue значение FMath::Clamp(NewValue, 0.f, 1.f)
1371 Если (AreDynamicDataChangesAllowed() && SpecularScale != NewValue)
1374   Записывает в SpecularScale значение NewValue
1375   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321188"></a>

## ULightComponent::SetDiffuseScale

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1379 · function

```
void ULightComponent::SetDiffuseScale(float NewValue)
```

AST · строки 1379–1388

```
1381 Записывает в NewValue значение FMath::Clamp(NewValue, 0.f, 1.f)
1382 Если (AreDynamicDataChangesAllowed() && DiffuseScale != NewValue)
1385   Записывает в DiffuseScale значение NewValue
1386   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321189"></a>

## ULightComponent::SetForceCachedShadowsForMovablePrimitives

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1390 · function

```
void ULightComponent::SetForceCachedShadowsForMovablePrimitives(bool bNewValue)
```

AST · строки 1390–1398

```
1392 Если (AreDynamicDataChangesAllowed() && bForceCachedShadowsForMovablePrimitives != bNewValue)
1395   Записывает в bForceCachedShadowsForMovablePrimitives значение bNewValue
1396   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321190"></a>

## ULightComponent::SetLightingChannels

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1400 · function

```
void ULightComponent::SetLightingChannels(bool bChannel0,bool bChannel1,bool bChannel2)
```

AST · строки 1400–1411

```
1402 Если (bChannel0 != LightingChannels.bChannel0 || bChannel1 != LightingChannels.bChannel1 || bChannel2 != LightingChannels.bChannel2)
1406   Записывает в LightingChannels.bChannel0 значение bChannel0
1407   Записывает в LightingChannels.bChannel1 значение bChannel1
1408   Записывает в LightingChannels.bChannel2 значение bChannel2
1409   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321191"></a>

## ULightComponent::SetUseRayTracedDistanceFieldShadows

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1413 · function

```
void ULightComponent::SetUseRayTracedDistanceFieldShadows(bool bNewValue)
```

AST · строки 1413–1424

```
1416 Записывает в bNewValue значение bNewValue && CanTraceDistanceFieldShadows()
1418 Если (AreDynamicDataChangesAllowed() && bNewValue != bUseRayTracedDistanceFieldShadows)
1421   Записывает в bUseRayTracedDistanceFieldShadows значение bNewValue
1422   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321192"></a>

## ULightComponent::SetMaxDrawDistance

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1426 · function

```
void ULightComponent::SetMaxDrawDistance(float NewValue)
```

AST · строки 1426–1437

```
1429 Объявляет — const float ClampedNewValue = FMath::Max(NewValue, 0.0f);
1431 Если (AreDynamicDataChangesAllowed() && ClampedNewValue != MaxDrawDistance)
1434   Записывает в MaxDrawDistance значение ClampedNewValue
1435   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321193"></a>

## ULightComponent::SetMaxDistanceFadeRange

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1439 · function

```
void ULightComponent::SetMaxDistanceFadeRange(float NewValue)
```

AST · строки 1439–1447

```
1441 Если (AreDynamicDataChangesAllowed() && NewValue != MaxDistanceFadeRange)
1444   Записывает в MaxDistanceFadeRange значение NewValue
1445   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321194"></a>

## ULightComponent::GetDirection

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1450 · function

```
FVector ULightComponent::GetDirection() const
```

AST · строки 1450–1453

```
1452 Возвращает GetComponentTransform().GetUnitAxis( EAxis::X )
```

<a id="sym-1321195"></a>

## ULightComponent::UpdateColorAndBrightness

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1455 · function

```
void ULightComponent::UpdateColorAndBrightness()
```

AST · строки 1455–1477

```
1457 Объявляет — UWorld* World = GetWorld();
1458 Если ( World && World->Scene )
1460   Объявляет — const bool bValidIntensity = Intensity > 0.f || GetLightUnits() == ELightUnits::EV;
1461   Объявляет — const bool bNeedsToBeAddedToScene = (!bAddedToSceneVisible && bValidIntensity);
1462   Объявляет — const bool bNeedsToBeRemovedFromScene = (bAddedToSceneVisible && !bValidIntensity);
1463   Если (bNeedsToBeAddedToScene || bNeedsToBeRemovedFromScene)
1467     Вызывает MarkRenderStateDirty()
1469   Иначе
1469     Если (bAddedToSceneVisible && bValidIntensity)
1472       Вызывает World->Scene->UpdateLightColorAndBrightness(this)
1476 Вызывает UpdateColorAndBrightnessEvent.Broadcast(*this)
```

<a id="sym-1321196"></a>

## ULightComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1483 · function

```
void ULightComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

AST · строки 1483–1526

```
1485 Если (HasStaticShadowing())
1487   Ветка препроцессора — #if WITH_EDITOR
1488     Вызывает FStaticLightingSystemInterface::OnLightComponentUnregistered.Broadcast(this)
1492   Вызывает Modify()
1494   Вызывает BeginReleaseResource(&StaticShadowDepthMap)
1497   Вызывает UpdateLightGUIDs()
1499   Ветка препроцессора — #if WITH_EDITOR
1500     Если (GIsEditor)
1502       Объявляет — UWorld* World = GetWorld();
1503       Объявляет — bool bStationary = HasStaticShadowing() && !HasStaticLighting();
1504       Если (World != NULL && bStationary)
1506         Вызывает ReassignStationaryLightChannels(World, false, NULL)
1511   Вызывает MarkRenderStateDirty()
1513   Ветка препроцессора — #if WITH_EDITOR
1514     Если (bAffectsWorld)
1516       Вызывает FStaticLightingSystemInterface::OnLightComponentRegistered.Broadcast(this)
1520 Иначе
1523   Вызывает OriginalLightGuid.Invalidate()
1524   Вызывает LightGuid.Invalidate()
```

<a id="sym-1321197"></a>

## ULightComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1528 · function

```
TStructOnScope<FActorComponentInstanceData> ULightComponent::GetComponentInstanceData() const
```

AST · строки 1528–1532

```
1531 Возвращает MakeStructOnScope<FActorComponentInstanceData, FPrecomputedLightInstanceData>(this)
```

<a id="sym-1321198"></a>

## ULightComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1534 · function

```
void ULightComponent::ApplyComponentInstanceData(FPrecomputedLightInstanceData * LightMapData)
```

AST · строки 1534–1553

```
1536 Вызывает check(LightMapData)
1538 Если (!LightMapData->Transform.Equals(GetComponentTransform()))
1540   Завершает вызов без значения
1543 Записывает в OriginalLightGuid значение (HasStaticShadowing() ? LightMapData->OriginalLightGuid : FGuid())
1544 Записывает в LightGuid значение (HasStaticShadowing() ? LightMapData->LightGuid : FGuid())
1545 Записывает в PreviewShadowMapChannel значение LightMapData->PreviewShadowMapChannel
1547 Вызывает MarkRenderStateDirty()
1549 Ветка препроцессора — #if WITH_EDITOR
1551   Вызывает UpdateLightSpriteTexture()
```

<a id="sym-1321199"></a>

## ULightComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1555 · function

```
void ULightComponent::PropagateLightingScenarioChange()
```

AST · строки 1555–1559

```
1557 Объявляет — FComponentRecreateRenderStateContext Context(this);
1558 Вызывает BeginReleaseResource(&StaticShadowDepthMap)
```

<a id="sym-1321200"></a>

## ULightComponent::IsPrecomputedLightingValid

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1561 · function

```
bool ULightComponent::IsPrecomputedLightingValid() const
```

AST · строки 1561–1564

```
1563 Возвращает GetLightComponentMapBuildData() != NULL && HasStaticShadowing()
```

<a id="sym-1321201"></a>

## ULightComponent::GetNumMaterials

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1566 · function

```
int32 ULightComponent::GetNumMaterials() const
```

AST · строки 1566–1569

```
1568 Возвращает 1
```

<a id="sym-1321202"></a>

## ULightComponent::GetLightComponentMapBuildData

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1571 · function

```
const FLightComponentMapBuildData * ULightComponent::GetLightComponentMapBuildData() const
```

AST · строки 1571–1598

```
1573 Объявляет — AActor* Owner = GetOwner();
1575 Если (Owner)
1577   Объявляет — ULevel* OwnerLevel = Owner->GetLevel();
1579   Если (OwnerLevel && OwnerLevel->OwningWorld)
1581     Ветка препроцессора — #if WITH_EDITOR
1582       Если (FStaticLightingSystemInterface::GetLightComponentMapBuildData(this))
1584         Возвращает FStaticLightingSystemInterface::GetLightComponentMapBuildData(this)
1588     Объявляет — UMapBuildDataRegistry* MapBuildData = UMapBuildDataRegistry::Get(this);
1590     Если (MapBuildData)
1592       Возвращает MapBuildData->GetLightBuildData(LightGuid)
1597 Возвращает NULL
```

<a id="sym-1321203"></a>

## ULightComponent::InitializeStaticShadowDepthMap

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1600 · function

```
void ULightComponent::InitializeStaticShadowDepthMap()
```

AST · строки 1600–1621

```
1602 Если (HasStaticShadowing() && !HasStaticLighting())
1604   Объявляет — const FStaticShadowDepthMapData* DepthMapData = NULL;
1605   Объявляет — const FLightComponentMapBuildData* MapBuildData = GetLightComponentMapBuildData();
1607   Если (MapBuildData)
1609     Записывает в DepthMapData значение &MapBuildData->DepthMap
1612   Объявляет — FStaticShadowDepthMap* DepthMap = &StaticShadowDepthMap;
1613   Вызывает ENQUEUE_RENDER_COMMAND(SetDepthMapData)( [DepthMap, DepthMapData](FRHICommandList& RHICmdList) { DepthMap->Data = DepthMapData; })
1619   Вызывает BeginInitResource(&StaticShadowDepthMap)
```

<a id="sym-1321204"></a>

## ULightComponent::InitializeStaticShadowDepthMap::__anonff0b64180202

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1615 · function

```
ULightComponent::InitializeStaticShadowDepthMap::__anonff0b64180202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1615–1617

```
1614 Захват лямбды — [DepthMap, DepthMapData]
1616 Записывает в DepthMap->Data значение DepthMapData
```

<a id="sym-1321205"></a>

## ULightComponent::GetColoredLightBrightness

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1623 · function

```
FLinearColor ULightComponent::GetColoredLightBrightness() const
```

AST · строки 1623–1634

```
1626 Объявляет — float LightBrightness = ComputeLightBrightness();
1627 Объявляет — FLinearColor Energy = FLinearColor(LightColor) * LightBrightness;
1628 Если (bUseTemperature)
1630   Обновляет Energy операцией *= с GetColorTemperature()
1633 Возвращает Energy
```

<a id="sym-1321206"></a>

## ULightComponent::GetColorTemperature

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1636 · function

```
FLinearColor ULightComponent::GetColorTemperature() const
```

AST · строки 1636–1639

```
1638 Возвращает UE::Color::FColorSpace::GetWorking().MakeFromColorTemperature(Temperature)
```

<a id="sym-1321207"></a>

## ULightComponent::GetMaterial

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1641 · function

```
UMaterialInterface * ULightComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 1641–1651

```
1643 Если (ElementIndex == 0)
1645   Возвращает LightFunctionMaterial
1647 Иначе
1649   Возвращает NULL
```

<a id="sym-1321208"></a>

## ULightComponent::SetMaterial

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1653 · function

```
void ULightComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * InMaterial)
```

AST · строки 1653–1663

```
1655 Если (ElementIndex == 0)
1657   Ветка препроцессора — #if WITH_EDITOR
1658     Записывает в StashedLightFunctionMaterial значение nullptr
1660   Записывает в LightFunctionMaterial значение InMaterial
1661   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321209"></a>

## ULightComponent::PushSelectionToProxy

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1665 · function

```
void ULightComponent::PushSelectionToProxy()
```

AST · строки 1665–1679

```
1667 Если (SceneProxy)
1669   Объявляет — const bool bIsSelected = IsSelected() || IsOwnerSelected();
1670   Объявляет — FLightSceneProxy* LocalSceneProxy = SceneProxy;
1671   Вызывает ENQUEUE_RENDER_COMMAND(SetLightSelection)( [LocalSceneProxy, bIsSelected](FRHICommandListImmediate& RHICmdList) { // NOTE: The selection flag is currently used on the C++ side for debug features, so simply updating this flag is enough. LocalSceneProxy->SetSelected(bIsSelected); })
```

<a id="sym-1321210"></a>

## ULightComponent::PushSelectionToProxy::__anonff0b64180302

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1673 · function

```
ULightComponent::PushSelectionToProxy::__anonff0b64180302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1673–1676

```
1672 Захват лямбды — [LocalSceneProxy, bIsSelected]
1675 Вызывает LocalSceneProxy->SetSelected(bIsSelected)
```

<a id="sym-1321211"></a>

## ULightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1681 · function

```
void ULightComponent::BuildSceneProxyDesc(const ULightComponent & InLightComponent,FLightSceneProxyDesc & OutProxyDesc)
```

AST · строки 1681–1749

```
1683 Объявляет — const FLightComponentMapBuildData* MapBuildData = InLightComponent.GetLightComponentMapBuildData();
1685 Записывает в OutProxyDesc.LightComponent значение &InLightComponent
1686 Записывает в OutProxyDesc.LightComponentId значение InLightComponent.GetLightComponentId()
1687 Записывает в OutProxyDesc.SceneInterface значение InLightComponent.GetScene()
1688 Ветка препроцессора — #if ACTOR_HAS_LABELS
1689   Записывает в OutProxyDesc.OwnerNameOrLabel значение InLightComponent.GetOwner() ? InLightComponent.GetOwner()->GetActorNameOrLabel() : InLightComponent.GetName()
1691 Записывает в OutProxyDesc.bSelected значение InLightComponent.IsSelected() || InLightComponent.IsOwnerSelected()
1692 Записывает в OutProxyDesc.bContactShadowLengthInWS значение InLightComponent.GetContactShadowLengthInWS()
1693 Записывает в OutProxyDesc.bMovable значение InLightComponent.IsMovable()
1694 Записывает в OutProxyDesc.bStaticLighting значение InLightComponent.HasStaticLighting()
1695 Записывает в OutProxyDesc.bStaticShadowing значение InLightComponent.HasStaticShadowing()
1696 Записывает в OutProxyDesc.bCastDynamicShadow значение InLightComponent.CastsDynamicShadow()
1697 Записывает в OutProxyDesc.bCastStaticShadow значение InLightComponent.CastsStaticShadow()
1698 Записывает в OutProxyDesc.bCastTranslucentShadows значение InLightComponent.CastTranslucentShadows
1699 Записывает в OutProxyDesc.bTransmission значение InLightComponent.TransmitsThroughSurfaces()
1700 Записывает в OutProxyDesc.bCastVolumetricShadow значение InLightComponent.bCastVolumetricShadow
1701 Записывает в OutProxyDesc.bCastHairStrandsDeepShadow значение InLightComponent.bCastDeepShadow
1702 Записывает в OutProxyDesc.bCastShadowsFromCinematicObjectsOnly значение InLightComponent.bCastShadowsFromCinematicObjectsOnly
1703 Записывает в OutProxyDesc.bForceCachedShadowsForMovablePrimitives значение InLightComponent.bForceCachedShadowsForMovablePrimitives
1704 Записывает в OutProxyDesc.bAffectReflection значение InLightComponent.bAffectReflection
1705 Записывает в OutProxyDesc.bAffectGlobalIllumination значение InLightComponent.bAffectGlobalIllumination
1706 Записывает в OutProxyDesc.bAffectTranslucentLighting значение InLightComponent.bAffectTranslucentLighting
1707 Записывает в OutProxyDesc.bUsedAsAtmosphereSunLight значение InLightComponent.IsUsedAsAtmosphereSunLight()
1708 Записывает в OutProxyDesc.bUseRayTracedDistanceFieldShadows значение InLightComponent.bUseRayTracedDistanceFieldShadows
1709 Записывает в OutProxyDesc.bAllowMegaLights значение InLightComponent.bAllowMegaLights
1710 Записывает в OutProxyDesc.bIsPrecomputedLightingValid значение InLightComponent.IsPrecomputedLightingValid()
1711 Записывает в OutProxyDesc.bEnableLightShaftBloom значение InLightComponent.bEnableLightShaftBloom
1712 Записывает в OutProxyDesc.Color значение InLightComponent.GetColoredLightBrightness()
1713 Записывает в OutProxyDesc.IndirectLightingScale значение InLightComponent.IndirectLightingIntensity
1714 Записывает в OutProxyDesc.VolumetricScatteringIntensity значение FMath::Max(InLightComponent.VolumetricScatteringIntensity, 0.0f)
1715 Записывает в OutProxyDesc.RayEndBias значение InLightComponent.GetRayEndBias()
1716 Записывает в OutProxyDesc.ShadowResolutionScale значение InLightComponent.ShadowResolutionScale
1717 Записывает в OutProxyDesc.ShadowBias значение InLightComponent.ShadowBias
1718 Записывает в OutProxyDesc.ShadowSlopeBias значение InLightComponent.ShadowSlopeBias
1719 Записывает в OutProxyDesc.ShadowSharpen значение InLightComponent.ShadowSharpen
1720 Записывает в OutProxyDesc.ContactShadowLength значение InLightComponent.ContactShadowLength
1721 Записывает в OutProxyDesc.ContactShadowCastingIntensity значение InLightComponent.ContactShadowCastingIntensity
1722 Записывает в OutProxyDesc.ContactShadowNonCastingIntensity значение InLightComponent.ContactShadowNonCastingIntensity
1723 Записывает в OutProxyDesc.SpecularScale значение InLightComponent.SpecularScale
1724 Записывает в OutProxyDesc.DiffuseScale значение InLightComponent.DiffuseScale
1725 Записывает в OutProxyDesc.LightGuid значение InLightComponent.LightGuid
1726 Записывает в OutProxyDesc.MapBuildDataShadowMapChannel значение MapBuildData ? MapBuildData->ShadowMapChannel : INDEX_NONE
1727 Записывает в OutProxyDesc.PreviewShadowMapChannel значение InLightComponent.PreviewShadowMapChannel
1728 Записывает в OutProxyDesc.RayStartOffsetDepthScale значение InLightComponent.RayStartOffsetDepthScale
1729 Записывает в OutProxyDesc.LightFunctionScale значение InLightComponent.LightFunctionScale
1730 Записывает в OutProxyDesc.LightFunctionFadeDistance значение InLightComponent.LightFunctionFadeDistance
1731 Записывает в OutProxyDesc.LightFunctionDisabledBrightness значение InLightComponent.DisabledBrightness
1732 Записывает в OutProxyDesc.LightFunctionMaterial значение InLightComponent.LightFunctionMaterial
1733 Записывает в OutProxyDesc.IESTexture значение InLightComponent.IESTexture
1734 Записывает в OutProxyDesc.CastRaytracedShadow значение InLightComponent.GetCastRaytracedShadow()
1735 Записывает в OutProxyDesc.BloomScale значение InLightComponent.BloomScale
1736 Записывает в OutProxyDesc.BloomThreshold значение InLightComponent.BloomThreshold
1737 Записывает в OutProxyDesc.BloomMaxBrightness значение InLightComponent.BloomMaxBrightness
1738 Записывает в OutProxyDesc.BloomTint значение InLightComponent.BloomTint
1739 Записывает в OutProxyDesc.MegaLightsShadowMethod значение InLightComponent.MegaLightsShadowMethod
1740 Записывает в OutProxyDesc.AtmosphereSunLightIndex значение InLightComponent.GetAtmosphereSunLightIndex()
1741 Записывает в OutProxyDesc.AtmosphereSunDiskColorScale значение InLightComponent.GetAtmosphereSunDiskColorScale()
1742 Записывает в OutProxyDesc.LightType значение InLightComponent.GetLightType()
1743 Записывает в OutProxyDesc.LightingChannelMask значение GetLightingChannelMaskForStruct(InLightComponent.LightingChannels)
1744 Записывает в OutProxyDesc.ViewLightingChannelMask значение InLightComponent.ViewLightingChannels.GetMaskForStruct()
1745 Записывает в OutProxyDesc.ComponentName значение InLightComponent.GetFName()
1746 Записывает в OutProxyDesc.LevelName значение InLightComponent.GetOwner() ? InLightComponent.GetOwner()->GetLevel()->GetOutermost()->GetFName() : NAME_None
1747 Записывает в OutProxyDesc.SamplesPerPixel значение InLightComponent.SamplesPerPixel
1748 Записывает в OutProxyDesc.DeepShadowLayerDistribution значение InLightComponent.DeepShadowLayerDistribution
```

<a id="sym-1321212"></a>

## FLightAndChannel::FLightAndChannel

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1757 · function

```
FLightAndChannel::FLightAndChannel(ULightComponent * InLight)
```

AST · строки 1757–1760

```
1757 Инициализирует — : Light(InLight), Channel(INDEX_NONE)
1760 Пустое тело функции.
```

<a id="sym-1321213"></a>

## FCompareLightsByArrayCount::operator ()

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1765 · function

```
bool FCompareLightsByArrayCount::operator ()(const TArray<FLightAndChannel * > & A,const TArray<FLightAndChannel * > & B) const
```

AST · строки 1765–1769

```
1768 Возвращает B.Num() < A.Num()
```

<a id="sym-1321214"></a>

## ULightComponent::ReassignStationaryLightChannels

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1781 · function

```
void ULightComponent::ReassignStationaryLightChannels(UWorld * TargetWorld,bool bAssignForLightingBuild,FStaticLightingBuildContext * LightingContext)
```

AST · строки 1781–1939

```
1783 Объявляет — TMap<FLightAndChannel*, TArray<FLightAndChannel*> > LightToOverlapMap;
1786 Цикл — for (TObjectIterator<ULightComponent> LightIt(RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage); LightIt; ++LightIt)
1788   Объявляет — ULightComponent* const LightComponent = *LightIt;
1789   Объявляет — AActor* LightOwner = LightComponent->GetOwner();
1791   Объявляет — const bool bLightIsInWorld = IsValid(LightOwner) && TargetWorld->ContainsActor(LightOwner);
1793   Если (bLightIsInWorld // Only operate on stationary light components (static shadowing only) && LightComponent->HasStaticShadowing() && !LightComponent->HasStaticLighting())
1798     Если (!LightingContext || LightingContext->ShouldIncludeActor(LightOwner))
1800       Если (LightComponent->bAffectsWorld && (LightComponent->CastShadows || LightComponent->LightFunctionMaterial) && LightComponent->CastStaticShadows)
1804         Вызывает LightToOverlapMap.Add(new FLightAndChannel(LightComponent), TArray<FLightAndChannel*>())
1806       Иначе
1810         Записывает в LightComponent->PreviewShadowMapChannel значение INDEX_NONE
1812         Ветка препроцессора — #if WITH_EDITOR
1813           Вызывает LightComponent->UpdateLightSpriteTexture()
1821 Цикл — for (TMap<FLightAndChannel*, TArray<FLightAndChannel*> >::TIterator It(LightToOverlapMap); It; ++It)
1823   Объявляет — ULightComponent* CurrentLight = It.Key()->Light;
1824   Объявляет — TArray<FLightAndChannel*>& OverlappingLights = It.Value();
1826   Если (bAssignForLightingBuild)
1828     Объявляет — UMapBuildDataRegistry* Registry = LightingContext->GetOrCreateRegistryForActor(CurrentLight->GetOwner());
1829     Объявляет — FLightComponentMapBuildData& LightBuildData = Registry->FindOrAllocateLightBuildData(CurrentLight->LightGuid, true);
1830     Записывает в LightBuildData.ShadowMapChannel значение INDEX_NONE
1833   Цикл — for (TMap<FLightAndChannel*, TArray<FLightAndChannel*> >::TIterator OtherIt(LightToOverlapMap); OtherIt; ++OtherIt)
1835     Объявляет — ULightComponent* OtherLight = OtherIt.Key()->Light;
1837     Если (CurrentLight != OtherLight // Testing both directions because the spotlight <-> spotlight test is just cone vs bounding sphere //@todo - more accurate spotlight <-> spotlight intersection && CurrentLight->AffectsBounds(FBoxSphereBounds(OtherLight->GetBoundingSphere())) && OtherLight->AffectsBounds(FBoxSphereBounds(CurrentLight->GetBoundingSphere())))
1843       Вызывает OverlappingLights.Add(OtherIt.Key())
1849 Вызывает LightToOverlapMap.ValueSort(FCompareLightsByArrayCount())
1851 Объявляет — TMap<FLightAndChannel*, TArray<FLightAndChannel*> > SortedLightToOverlapMap;
1854 Цикл — for (TMap<FLightAndChannel*, TArray<FLightAndChannel*> >::TIterator It(LightToOverlapMap); It; ++It)
1856   Объявляет — FLightAndChannel* CurrentLight = It.Key();
1858   Если (CurrentLight->Light->GetLightType() == LightType_Directional)
1860     Вызывает SortedLightToOverlapMap.Add(It.Key(), It.Value())
1865 Цикл — for (TMap<FLightAndChannel*, TArray<FLightAndChannel*> >::TIterator It(LightToOverlapMap); It; ++It)
1867   Объявляет — FLightAndChannel* CurrentLight = It.Key();
1869   Если (CurrentLight->Light->GetLightType() != LightType_Directional)
1871     Вызывает SortedLightToOverlapMap.Add(It.Key(), It.Value())
1877 Цикл — for (TMap<FLightAndChannel*, TArray<FLightAndChannel*> >::TIterator It(SortedLightToOverlapMap); It; ++It)
1879   Объявляет — bool bChannelUsed[4] = {0};
1880   Объявляет — FLightAndChannel* CurrentLight = It.Key();
1881   Объявляет — const TArray<FLightAndChannel*>& OverlappingLights = It.Value();
1884   Цикл — for (int32 OverlappingIndex = 0; OverlappingIndex < OverlappingLights.Num(); OverlappingIndex++)
1886     Объявляет — FLightAndChannel* OverlappingLight = OverlappingLights[OverlappingIndex];
1888     Если (OverlappingLight->Channel != INDEX_NONE)
1890       Записывает в bChannelUsed[OverlappingLight->Channel] значение true
1895   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < UE_ARRAY_COUNT(bChannelUsed); ChannelIndex++)
1897     Если (!bChannelUsed[ChannelIndex])
1899       Записывает в CurrentLight->Channel значение ChannelIndex
1900       Выходит из ближайшего цикла или switch — break;
1906 Цикл — for (TMap<FLightAndChannel*, TArray<FLightAndChannel*> >::TIterator It(SortedLightToOverlapMap); It; ++It)
1908   Объявляет — FLightAndChannel* CurrentLight = It.Key();
1910   Если (CurrentLight->Light->PreviewShadowMapChannel != CurrentLight->Channel)
1912     Записывает в CurrentLight->Light->PreviewShadowMapChannel значение CurrentLight->Channel
1913     Ветка препроцессора — #if WITH_EDITOR
1914       Вызывает FStaticLightingSystemInterface::OnStationaryLightChannelReassigned.Broadcast(CurrentLight->Light, CurrentLight->Light->PreviewShadowMapChannel)
1916     Вызывает CurrentLight->Light->MarkRenderStateDirty()
1919   Ветка препроцессора — #if WITH_EDITOR
1920     Вызывает CurrentLight->Light->UpdateLightSpriteTexture()
1923   Если (bAssignForLightingBuild)
1925     Объявляет — UMapBuildDataRegistry* Registry = LightingContext->GetOrCreateRegistryForActor(CurrentLight->Light->GetOwner());
1926     Объявляет — FLightComponentMapBuildData& LightBuildData = Registry->FindOrAllocateLightBuildData(CurrentLight->Light->LightGuid, true);
1927     Записывает в LightBuildData.ShadowMapChannel значение CurrentLight->Channel
1929     Если (CurrentLight->Channel == INDEX_NONE)
1931       Вызывает FMessageLog("LightingResults").PerformanceWarning() ->AddToken(FUObjectToken::Create(CurrentLight->Light->GetOwner())) ->AddToken(FTextToken::Create( NSLOCTEXT("Lightmass", "LightmassError_FailedToAllocateShadowmapChannel", "Severe performance loss: Failed to allocate shadowmap channel for stationary light due to overlap - light will fall back to dynamic shadows!") ) )
1937   Операция — delete CurrentLight
```

<a id="sym-1321215"></a>

## ToggleLight

Source/Runtime/Engine/Private/Components/LightComponent.cpp, строка 1942 · function

```
void ToggleLight(const TArray<FString> & Args)
```

AST · строки 1942–1965

```
1944 Цикл — for (TObjectIterator<ULightComponent> It; It; ++It)
1946   Объявляет — ULightComponent* Light = *It;
1947   Если (Light->Mobility != EComponentMobility::Static)
1949     Объявляет — FString LightName = (Light->GetOwner() ? Light->GetOwner()->GetFName() : Light->GetFName()).ToString();
1950     Цикл — for (int32 ArgIndex = 0; ArgIndex < Args.Num(); ++ArgIndex)
1952       Объявляет — const FString& ToggleName = Args[ArgIndex];
1953       Если (LightName.Contains(ToggleName) )
1955         Вызывает Light->ToggleVisibility(/*bPropagateToChildren=*/ false)
1956         Вызывает UE_LOGF(LogConsoleResponse,Display,"Now%lsvisible: %ls", Light->IsVisible() ? TEXT("") : TEXT(" not "), *Light->GetFullName() )
1960         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1321216"></a>

## FLineBatcherSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 25 · prototype

```
SIZE_T FLineBatcherSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321223)

<a id="sym-1321217"></a>

## FLineBatcherSceneProxy::FLineBatcherSceneProxy

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 27 · prototype

```
FLineBatcherSceneProxy::FLineBatcherSceneProxy(const ULineBatchComponent * InComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321222)

<a id="sym-1321218"></a>

## FLineBatcherSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 29 · prototype

```
void FLineBatcherSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321224)

<a id="sym-1321219"></a>

## FLineBatcherSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 36 · prototype

```
FPrimitiveViewRelevance FLineBatcherSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321225)

Комментарий исходника

```
Returns a struct that describes to the renderer when to draw this proxy.
@param		View view to use to determine our relevance.
@return		View relevance struct
```

<a id="sym-1321220"></a>

## FLineBatcherSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 37 · prototype

```
uint32 FLineBatcherSceneProxy::GetMemoryFootprint(void) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321226)

<a id="sym-1321221"></a>

## FLineBatcherSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 38 · prototype

```
uint32 FLineBatcherSceneProxy::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321227)

<a id="sym-1321222"></a>

## FLineBatcherSceneProxy::FLineBatcherSceneProxy

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 47 · function

```
FLineBatcherSceneProxy::FLineBatcherSceneProxy(const ULineBatchComponent * InComponent)
```

AST · строки 47–52

```
47 Инициализирует — : FPrimitiveSceneProxy(InComponent), Lines(InComponent->BatchedLines), Points(InComponent->BatchedPoints), Meshes(InComponent->BatchedMeshes)
51 Записывает в bWillEverBeLit значение false
```

<a id="sym-1321223"></a>

## FLineBatcherSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 54 · function

```
SIZE_T FLineBatcherSceneProxy::GetTypeHash() const
```

AST · строки 54–58

```
56 Объявляет — static size_t UniquePointer;
57 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1321224"></a>

## FLineBatcherSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 60 · function

```
void FLineBatcherSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 60–113

```
62 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_LineBatcherSceneProxy_GetDynamicMeshElements )
64 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
66   Если (VisibilityMap & (1 << ViewIndex))
68     Объявляет — const FSceneView* View = Views[ViewIndex];
70     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
72       Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetDebugPDI(ViewIndex);
73       Ветка препроцессора — #else
74         Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
76     Перебор — for (const FBatchedLine& Line: Lines)
78       Вызывает PDI->DrawTranslucentLine(Line.Start,Line.End, Line.Color, Line.DepthPriority, Line.Thickness)
81     Перебор — for (const FBatchedPoint& Point: Points)
83       Вызывает PDI->DrawPoint(Point.Position, Point.Color, Point.PointSize, Point.DepthPriority)
86     Перебор — for (const FBatchedMesh& Mesh: Meshes)
88       Объявляет — static FVector const PosX(1.f,0,0);
89       Объявляет — static FVector const PosY(0,1.f,0);
90       Объявляет — static FVector const PosZ(0,0,1.f);
93       Объявляет — FDynamicMeshBuilder MeshBuilder(View->GetFeatureLevel());
96       Перебор — for (const FVector& Vert: Mesh.MeshVerts)
98         Вызывает MeshBuilder.AddVertex((FVector3f)Vert, FVector2f::ZeroVector, (FVector3f)PosX, (FVector3f)PosY, (FVector3f)PosZ, FColor::White )
101       Цикл — for (int32 Idx=0; Idx < Mesh.MeshIndices.Num(); Idx+=3)
103         Вызывает MeshBuilder.AddTriangle( Mesh.MeshIndices[Idx], Mesh.MeshIndices[Idx+1], Mesh.MeshIndices[Idx+2] )
106       Объявляет — FMaterialRenderProxy* const MaterialRenderProxy = new FColoredMaterialRenderProxy(GEngine->DebugMeshMaterial->GetRenderProxy(), Mesh.Color);
107       Вызывает Collector.RegisterOneFrameMaterialProxy(MaterialRenderProxy)
109       Вызывает MeshBuilder.GetMesh(FMatrix::Identity, MaterialRenderProxy, Mesh.DepthPriority, false, false, ViewIndex, Collector)
```

<a id="sym-1321225"></a>

## FLineBatcherSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 120 · function

```
FPrimitiveViewRelevance FLineBatcherSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 120–128

```
122 Объявляет — FPrimitiveViewRelevance ViewRelevance;
123 Записывает в ViewRelevance.bDrawRelevance значение IsShown(View)
124 Записывает в ViewRelevance.bDynamicRelevance значение true
126 Записывает в ViewRelevance.bSeparateTranslucency значение ViewRelevance.bNormalTranslucency = true
127 Возвращает ViewRelevance
```

<a id="sym-1321226"></a>

## FLineBatcherSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 130 · function

```
uint32 FLineBatcherSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 130–133

```
132 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-1321227"></a>

## FLineBatcherSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 135 · function

```
uint32 FLineBatcherSceneProxy::GetAllocatedSize(void) const
```

AST · строки 135–138

```
137 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() + Lines.GetAllocatedSize() + Points.GetAllocatedSize() + Meshes.GetAllocatedSize() )
```

<a id="sym-1321228"></a>

## ULineBatchComponent::ULineBatchComponent

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 140 · function

```
ULineBatchComponent::ULineBatchComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 140–156

```
141 Инициализирует — : Super(ObjectInitializer)
143 Записывает в bAutoActivate значение true
144 Записывает в bTickInEditor значение true
145 Записывает в PrimaryComponentTick.bCanEverTick значение true
147 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
149 Записывает в bUseEditorCompositing значение true
150 Вызывает SetGenerateOverlapEvents(false)
151 Записывает в bCalculateAccurateBounds значение true
152 Записывает в DefaultLifeTime значение 1.0f
155 Вызывает SetIgnoreStreamingManagerUpdate(true)
```

<a id="sym-1321229"></a>

## ULineBatchComponent::DrawLine

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 158 · function

```
void ULineBatchComponent::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriority,const float Thickness,const float LifeTime,uint32 BatchID)
```

AST · строки 158–164

```
160 Вызывает BatchedLines.Emplace(Start, End, Color, LifeTime, Thickness, DepthPriority, BatchID)
163 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321230"></a>

## ULineBatchComponent::DrawLines

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 166 · function

```
void ULineBatchComponent::DrawLines(TArrayView<FBatchedLine> InLines)
```

AST · строки 166–172

```
168 Вызывает BatchedLines.Append(InLines)
171 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321231"></a>

## ULineBatchComponent::DrawPoint

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 174 · function

```
void ULineBatchComponent::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriority,float LifeTime,uint32 BatchID)
```

AST · строки 174–186

```
183 Вызывает BatchedPoints.Emplace(Position, Color, PointSize, LifeTime, DepthPriority, BatchID)
185 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321232"></a>

## ULineBatchComponent::DrawBox

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 188 · function

```
void ULineBatchComponent::DrawBox(const FBox & Box,const FMatrix & TM,FLinearColor Color,uint8 InDepthPriorityGroup,uint32 BatchID)
```

AST · строки 188–214

```
190 Объявляет — FVector B[2], P, Q;
191 Записывает в B[0] значение Box.Min
192 Записывает в B[1] значение Box.Max
194 Цикл — for( int32 ai=0; ai<2; ai++ )
194   Цикл — for( int32 aj=0; aj<2; aj++ )
196     Записывает в P.X значение B[ai].X
196     Записывает в Q.X значение B[ai].X
197     Записывает в P.Y значение B[aj].Y
197     Записывает в Q.Y значение B[aj].Y
198     Записывает в P.Z значение B[0].Z
198     Записывает в Q.Z значение B[1].Z
199     Вызывает BatchedLines.Emplace(TM.TransformPosition(P), TM.TransformPosition(Q), Color, DefaultLifeTime, 0.0f, InDepthPriorityGroup, BatchID)
201     Записывает в P.Y значение B[ai].Y
201     Записывает в Q.Y значение B[ai].Y
202     Записывает в P.Z значение B[aj].Z
202     Записывает в Q.Z значение B[aj].Z
203     Записывает в P.X значение B[0].X
203     Записывает в Q.X значение B[1].X
204     Вызывает BatchedLines.Emplace(TM.TransformPosition(P), TM.TransformPosition(Q), Color, DefaultLifeTime, 0.0f, InDepthPriorityGroup, BatchID)
206     Записывает в P.Z значение B[ai].Z
206     Записывает в Q.Z значение B[ai].Z
207     Записывает в P.X значение B[aj].X
207     Записывает в Q.X значение B[aj].X
208     Записывает в P.Y значение B[0].Y
208     Записывает в Q.Y значение B[1].Y
209     Вызывает BatchedLines.Emplace(TM.TransformPosition(P), TM.TransformPosition(Q), Color, DefaultLifeTime, 0.0f, InDepthPriorityGroup, BatchID)
213 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321233"></a>

## ULineBatchComponent::DrawBox

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 216 · function

```
void ULineBatchComponent::DrawBox(FVector const & Center,FVector const & Box,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID)
```

AST · строки 216–234

```
218 Вызывает BatchedLines.Emplace(Center + FVector( Box.X, Box.Y, Box.Z), Center + FVector( Box.X, -Box.Y, Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
219 Вызывает BatchedLines.Emplace(Center + FVector( Box.X, -Box.Y, Box.Z), Center + FVector(-Box.X, -Box.Y, Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
220 Вызывает BatchedLines.Emplace(Center + FVector(-Box.X, -Box.Y, Box.Z), Center + FVector(-Box.X, Box.Y, Box.Z) ,Color, LifeTime, Thickness, DepthPriority, BatchID)
221 Вызывает BatchedLines.Emplace(Center + FVector(-Box.X, Box.Y, Box.Z), Center + FVector( Box.X, Box.Y, Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
223 Вызывает BatchedLines.Emplace(Center + FVector( Box.X, Box.Y, -Box.Z), Center + FVector( Box.X, -Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
224 Вызывает BatchedLines.Emplace(Center + FVector( Box.X, -Box.Y, -Box.Z), Center + FVector(-Box.X, -Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
225 Вызывает BatchedLines.Emplace(Center + FVector(-Box.X, -Box.Y, -Box.Z), Center + FVector(-Box.X, Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
226 Вызывает BatchedLines.Emplace(Center + FVector(-Box.X, Box.Y, -Box.Z), Center + FVector( Box.X, Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
228 Вызывает BatchedLines.Emplace(Center + FVector( Box.X, Box.Y, Box.Z), Center + FVector( Box.X, Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
229 Вызывает BatchedLines.Emplace(Center + FVector( Box.X, -Box.Y, Box.Z), Center + FVector( Box.X, -Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
230 Вызывает BatchedLines.Emplace(Center + FVector(-Box.X, -Box.Y, Box.Z), Center + FVector(-Box.X, -Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
231 Вызывает BatchedLines.Emplace(Center + FVector(-Box.X, Box.Y, Box.Z), Center + FVector(-Box.X, Box.Y, -Box.Z), Color, LifeTime, Thickness, DepthPriority, BatchID)
233 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321234"></a>

## ULineBatchComponent::DrawBox

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 236 · function

```
void ULineBatchComponent::DrawBox(FVector const & Center,FVector const & Box,const FQuat & Rotation,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID)
```

AST · строки 236–288

```
238 Объявляет — FTransform const Transform(Rotation);
239 Объявляет — FVector Start = Transform.TransformPosition(FVector( Box.X, Box.Y, Box.Z));
240 Объявляет — FVector End = Transform.TransformPosition(FVector( Box.X, -Box.Y, Box.Z));
241 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
243 Записывает в Start значение Transform.TransformPosition(FVector( Box.X, -Box.Y, Box.Z))
244 Записывает в End значение Transform.TransformPosition(FVector(-Box.X, -Box.Y, Box.Z))
245 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
247 Записывает в Start значение Transform.TransformPosition(FVector(-Box.X, -Box.Y, Box.Z))
248 Записывает в End значение Transform.TransformPosition(FVector(-Box.X, Box.Y, Box.Z))
249 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
251 Записывает в Start значение Transform.TransformPosition(FVector(-Box.X, Box.Y, Box.Z))
252 Записывает в End значение Transform.TransformPosition(FVector( Box.X, Box.Y, Box.Z))
253 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
255 Записывает в Start значение Transform.TransformPosition(FVector( Box.X, Box.Y, -Box.Z))
256 Записывает в End значение Transform.TransformPosition(FVector( Box.X, -Box.Y, -Box.Z))
257 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
259 Записывает в Start значение Transform.TransformPosition(FVector( Box.X, -Box.Y, -Box.Z))
260 Записывает в End значение Transform.TransformPosition(FVector(-Box.X, -Box.Y, -Box.Z))
261 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
263 Записывает в Start значение Transform.TransformPosition(FVector(-Box.X, -Box.Y, -Box.Z))
264 Записывает в End значение Transform.TransformPosition(FVector(-Box.X, Box.Y, -Box.Z))
265 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
267 Записывает в Start значение Transform.TransformPosition(FVector(-Box.X, Box.Y, -Box.Z))
268 Записывает в End значение Transform.TransformPosition(FVector( Box.X, Box.Y, -Box.Z))
269 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
271 Записывает в Start значение Transform.TransformPosition(FVector( Box.X, Box.Y, Box.Z))
272 Записывает в End значение Transform.TransformPosition(FVector( Box.X, Box.Y, -Box.Z))
273 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
275 Записывает в Start значение Transform.TransformPosition(FVector( Box.X, -Box.Y, Box.Z))
276 Записывает в End значение Transform.TransformPosition(FVector( Box.X, -Box.Y, -Box.Z))
277 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
279 Записывает в Start значение Transform.TransformPosition(FVector(-Box.X, -Box.Y, Box.Z))
280 Записывает в End значение Transform.TransformPosition(FVector(-Box.X, -Box.Y, -Box.Z))
281 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
283 Записывает в Start значение Transform.TransformPosition(FVector(-Box.X, Box.Y, Box.Z))
284 Записывает в End значение Transform.TransformPosition(FVector(-Box.X, Box.Y, -Box.Z))
285 Вызывает BatchedLines.Emplace(Center + Start, Center + End, Color, LifeTime, Thickness, DepthPriority, BatchID)
287 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321235"></a>

## ULineBatchComponent::DrawSolidBox

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 290 · function

```
void ULineBatchComponent::DrawSolidBox(const FBox & Box,const FTransform & Xform,const FColor & Color,uint8 DepthPriority,float LifeTime,uint32 BatchID)
```

AST · строки 290–331

```
292 Объявляет — int32 const NewMeshIdx = BatchedMeshes.Add(FBatchedMesh());
293 Объявляет — FBatchedMesh& BM = BatchedMeshes[NewMeshIdx];
295 Записывает в BM.Color значение Color
296 Записывает в BM.DepthPriority значение DepthPriority
297 Записывает в BM.RemainingLifeTime значение LifeTime
298 Записывает в BM.BatchID значение BatchID
300 Вызывает BM.MeshVerts.AddUninitialized(8)
301 Записывает в BM.MeshVerts[0] значение Xform.TransformPosition( FVector(Box.Min.X, Box.Min.Y, Box.Max.Z) )
302 Записывает в BM.MeshVerts[1] значение Xform.TransformPosition( FVector(Box.Max.X, Box.Min.Y, Box.Max.Z) )
303 Записывает в BM.MeshVerts[2] значение Xform.TransformPosition( FVector(Box.Min.X, Box.Min.Y, Box.Min.Z) )
304 Записывает в BM.MeshVerts[3] значение Xform.TransformPosition( FVector(Box.Max.X, Box.Min.Y, Box.Min.Z) )
305 Записывает в BM.MeshVerts[4] значение Xform.TransformPosition( FVector(Box.Min.X, Box.Max.Y, Box.Max.Z) )
306 Записывает в BM.MeshVerts[5] значение Xform.TransformPosition( FVector(Box.Max.X, Box.Max.Y, Box.Max.Z) )
307 Записывает в BM.MeshVerts[6] значение Xform.TransformPosition( FVector(Box.Min.X, Box.Max.Y, Box.Min.Z) )
308 Записывает в BM.MeshVerts[7] значение Xform.TransformPosition( FVector(Box.Max.X, Box.Max.Y, Box.Min.Z) )
311 Вызывает BM.MeshIndices.AddUninitialized(36)
312 Объявляет — constexpr int32 Indices[36] = { 3,2,0, 3,0,1, 7,3,1, 7,1,5, 6,7,5, 6,5,4, 2,6,4, 2,4,0, 1,0,4, 1,4,5, 7,6,2, 7,2,3 };
325 Цикл — for (int32 Idx=0; Idx<36; ++Idx)
327   Записывает в BM.MeshIndices[Idx] значение Indices[Idx]
330 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321236"></a>

## ULineBatchComponent::DrawMesh

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 333 · function

```
void ULineBatchComponent::DrawMesh(TArray<FVector> const & Verts,TArray<int32> const & Indices,FColor const & Color,uint8 DepthPriority,float LifeTime,uint32 BatchID)
```

AST · строки 333–347

```
336 Объявляет — int32 const NewMeshIdx = BatchedMeshes.Add(FBatchedMesh());
337 Объявляет — FBatchedMesh& BM = BatchedMeshes[NewMeshIdx];
339 Записывает в BM.MeshIndices значение Indices
340 Записывает в BM.MeshVerts значение Verts
341 Записывает в BM.Color значение Color
342 Записывает в BM.DepthPriority значение DepthPriority
343 Записывает в BM.RemainingLifeTime значение LifeTime
344 Записывает в BM.BatchID значение BatchID
346 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321237"></a>

## ULineBatchComponent::DrawDirectionalArrow

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 349 · function

```
void ULineBatchComponent::DrawDirectionalArrow(const FMatrix & ArrowToWorld,FLinearColor InColor,float Length,float ArrowSize,uint8 DepthPriority,uint32 BatchID)
```

AST · строки 349–359

```
351 Объявляет — const FVector Tip = ArrowToWorld.TransformPosition(FVector(Length,0,0));
352 Вызывает BatchedLines.Emplace(Tip,ArrowToWorld.TransformPosition(FVector::ZeroVector),InColor,DefaultLifeTime,0.0f,DepthPriority, BatchID)
353 Вызывает BatchedLines.Emplace(Tip,ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,+ArrowSize,+ArrowSize)),InColor,DefaultLifeTime,0.0f,DepthPriority, BatchID)
354 Вызывает BatchedLines.Emplace(Tip,ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,+ArrowSize,-ArrowSize)),InColor,DefaultLifeTime,0.0f,DepthPriority, BatchID)
355 Вызывает BatchedLines.Emplace(Tip,ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,-ArrowSize,+ArrowSize)),InColor,DefaultLifeTime,0.0f,DepthPriority, BatchID)
356 Вызывает BatchedLines.Emplace(Tip,ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,-ArrowSize,-ArrowSize)),InColor,DefaultLifeTime,0.0f,DepthPriority, BatchID)
358 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321238"></a>

## ULineBatchComponent::DrawDirectionalArrow

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 361 · function

```
void ULineBatchComponent::DrawDirectionalArrow(FVector const & LineStart,FVector const & LineEnd,float ArrowSize,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID)
```

AST · строки 361–384

```
363 Объявляет — FVector Dir = (LineEnd-LineStart);
364 Вызывает Dir.Normalize()
365 Объявляет — FVector Up(0, 0, 1);
366 Объявляет — FVector Right = Dir ^ Up;
367 Если (!Right.IsNormalized())
369   Вызывает Dir.FindBestAxisVectors(Up, Right)
371 Объявляет — const FVector Origin = FVector::ZeroVector;
372 Объявляет — FMatrix TM;
374 Вызывает TM.SetAxes(&Dir, &Right, &Up, &Origin)
377 Объявляет — const float ArrowSqrt = FMath::Sqrt(ArrowSize);
379 Вызывает BatchedLines.Emplace(LineStart,LineEnd, Color, LifeTime, Thickness, DepthPriority, BatchID)
380 Вызывает BatchedLines.Emplace(LineEnd,LineEnd + TM.TransformPosition(FVector(-ArrowSqrt, ArrowSqrt, 0)), Color, LifeTime, Thickness, DepthPriority, BatchID)
381 Вызывает BatchedLines.Emplace(LineEnd,LineEnd + TM.TransformPosition(FVector(-ArrowSqrt, -ArrowSqrt, 0)), Color, LifeTime, Thickness, DepthPriority, BatchID)
383 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321239"></a>

## ULineBatchComponent::AddHalfCircle

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 387 · function

```
void ULineBatchComponent::AddHalfCircle(const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,const float Radius,int32 NumSides,const float LifeTime,uint8 DepthPriority,const float Thickness,const uint32 BatchID)
```

AST · строки 387–400

```
390 Записывает в NumSides значение FMath::Max(NumSides, 2)
391 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
392 Объявляет — FVector LastVertex = Base + X * Radius;
394 Цикл — for( int32 SideIndex = 0; SideIndex < (NumSides/2); SideIndex++)
396   Объявляет — FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
397   Вызывает BatchedLines.Emplace(LastVertex, Vertex, Color, LifeTime, Thickness, DepthPriority, BatchID)
398   Записывает в LastVertex значение Vertex
```

<a id="sym-1321240"></a>

## ULineBatchComponent::AddCircle

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 402 · function

```
void ULineBatchComponent::AddCircle(const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,const float Radius,int32 NumSides,const float LifeTime,uint8 DepthPriority,const float Thickness,const uint32 BatchID)
```

AST · строки 402–415

```
405 Записывает в NumSides значение FMath::Max(NumSides, 2)
406 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
407 Объявляет — FVector LastVertex = Base + X * Radius;
409 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
411   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
412   Вызывает BatchedLines.Emplace(LastVertex, Vertex, Color, LifeTime, Thickness, DepthPriority, BatchID)
413   Записывает в LastVertex значение Vertex
```

<a id="sym-1321241"></a>

## ULineBatchComponent::DrawCircle

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 418 · function

```
void ULineBatchComponent::DrawCircle(const FVector & Base,const FVector & X,const FVector & Y,FLinearColor Color,float Radius,int32 NumSides,uint8 DepthPriority,uint32 BatchID)
```

AST · строки 418–423

```
420 Вызывает AddCircle(Base, X, Y, Color, Radius, NumSides, DefaultLifeTime, DepthPriority, 0.f, BatchID)
422 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321242"></a>

## ULineBatchComponent::DrawSphere

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 426 · function

```
void ULineBatchComponent::DrawSphere(FVector const & Center,float Radius,int32 Segments,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID)
```

AST · строки 426–467

```
429 Записывает в Segments значение FMath::Max(Segments, 4)
431 Объявляет — const float AngleInc = 2.f * UE_PI / Segments;
432 Объявляет — int32 NumSegmentsY = Segments;
433 Объявляет — float Latitude = AngleInc;
434 Объявляет — float SinY1 = 0.0f, CosY1 = 1.0f;
436 Цикл с условием — while (NumSegmentsY--)
438   Объявляет — const float SinY2 = FMath::Sin(Latitude);
439   Объявляет — const float CosY2 = FMath::Cos(Latitude);
441   Объявляет — FVector Vertex1 = FVector(SinY1, 0.0f, CosY1) * Radius + Center;
442   Объявляет — FVector Vertex3 = FVector(SinY2, 0.0f, CosY2) * Radius + Center;
443   Объявляет — float Longitude = AngleInc;
445   Объявляет — int32 NumSegmentsX = Segments;
446   Цикл с условием — while (NumSegmentsX--)
448     Объявляет — const float SinX = FMath::Sin(Longitude);
449     Объявляет — const float CosX = FMath::Cos(Longitude);
451     Объявляет — const FVector Vertex2 = FVector((CosX * SinY1), (SinX * SinY1), CosY1) * Radius + Center;
452     Объявляет — const FVector Vertex4 = FVector((CosX * SinY2), (SinX * SinY2), CosY2) * Radius + Center;
454     Вызывает BatchedLines.Emplace(Vertex1, Vertex2, Color, LifeTime, Thickness, DepthPriority, BatchID)
455     Вызывает BatchedLines.Emplace(Vertex1, Vertex3, Color, LifeTime, Thickness, DepthPriority, BatchID)
457     Записывает в Vertex1 значение Vertex2
458     Записывает в Vertex3 значение Vertex4
459     Обновляет Longitude операцией += с AngleInc
461   Записывает в SinY1 значение SinY2
462   Записывает в CosY1 значение CosY2
463   Обновляет Latitude операцией += с AngleInc
466 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321243"></a>

## ULineBatchComponent::DrawCylinder

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 469 · function

```
void ULineBatchComponent::DrawCylinder(FVector const & Start,FVector const & End,float Radius,int32 Segments,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID)
```

AST · строки 469–508

```
472 Записывает в Segments значение FMath::Max(Segments, 4)
475 Объявляет — const float AngleInc = 360.f / Segments;
476 Объявляет — float Angle = AngleInc;
479 Объявляет — FVector Axis = (End - Start).GetSafeNormal();
480 Если ( Axis.IsZero() )
482   Записывает в Axis значение FVector(0.f, 0.f, 1.f)
485 Объявляет — FVector Perpendicular, Dummy;
486 Вызывает Axis.FindBestAxisVectors(Perpendicular, Dummy)
488 Объявляет — FVector Segment = Perpendicular.RotateAngleAxis(0, Axis) * Radius;
489 Объявляет — FVector P1 = Segment + Start;
490 Объявляет — FVector P3 = Segment + End;
492 Цикл с условием — while( Segments-- )
494   Записывает в Segment значение Perpendicular.RotateAngleAxis(Angle, Axis) * Radius
495   Объявляет — FVector P2 = Segment + Start;
496   Объявляет — FVector P4 = Segment + End;
498   Вызывает BatchedLines.Emplace(P2, P4, Color, LifeTime, Thickness, DepthPriority, BatchID)
499   Вызывает BatchedLines.Emplace(P1, P2, Color, LifeTime, Thickness, DepthPriority, BatchID)
500   Вызывает BatchedLines.Emplace(P3, P4, Color, LifeTime, Thickness, DepthPriority, BatchID)
502   Записывает в P1 значение P2
503   Записывает в P3 значение P4
504   Обновляет Angle операцией += с AngleInc
507 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321244"></a>

## ULineBatchComponent::DrawCone

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 510 · function

```
void ULineBatchComponent::DrawCone(FVector const & Origin,FVector const & Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FLinearColor DrawColor,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID)
```

AST · строки 510–576

```
513 Записывает в NumSides значение FMath::Max(NumSides, 4)
515 Объявляет — const float Angle1 = FMath::Clamp<float>(AngleHeight, UE_KINDA_SMALL_NUMBER, (UE_PI - UE_KINDA_SMALL_NUMBER));
516 Объявляет — const float Angle2 = FMath::Clamp<float>(AngleWidth, UE_KINDA_SMALL_NUMBER, (UE_PI - UE_KINDA_SMALL_NUMBER));
518 Объявляет — const float SinX_2 = FMath::Sin(0.5f * Angle1);
519 Объявляет — const float SinY_2 = FMath::Sin(0.5f * Angle2);
521 Объявляет — const float SinSqX_2 = SinX_2 * SinX_2;
522 Объявляет — const float SinSqY_2 = SinY_2 * SinY_2;
524 Объявляет — TArray<FVector> ConeVerts;
525 Вызывает ConeVerts.AddUninitialized(NumSides)
527 Цикл — for(int32 i = 0; i < NumSides; i++)
529   Объявляет — const float Fraction = (float)i/(float)(NumSides);
530   Объявляет — const float Thi = 2.f * UE_PI * Fraction;
531   Объявляет — const float Phi = FMath::Atan2(FMath::Sin(Thi)*SinY_2, FMath::Cos(Thi)*SinX_2);
532   Объявляет — const float SinPhi = FMath::Sin(Phi);
533   Объявляет — const float CosPhi = FMath::Cos(Phi);
534   Объявляет — const float SinSqPhi = SinPhi*SinPhi;
535   Объявляет — const float CosSqPhi = CosPhi*CosPhi;
537   Объявляет — const float RSq = SinSqX_2*SinSqY_2 / (SinSqX_2*SinSqPhi + SinSqY_2*CosSqPhi);
538   Объявляет — const float R = FMath::Sqrt(RSq);
539   Объявляет — const float Sqr = FMath::Sqrt(1-RSq);
540   Объявляет — const float Alpha = R*CosPhi;
541   Объявляет — const float Beta = R*SinPhi;
543   Записывает в ConeVerts[i].X значение (1 - 2*RSq)
544   Записывает в ConeVerts[i].Y значение 2 * Sqr * Alpha
545   Записывает в ConeVerts[i].Z значение 2 * Sqr * Beta
549 Объявляет — FVector YAxis, ZAxis;
550 Объявляет — const FVector DirectionNorm = Direction.GetSafeNormal();
551 Вызывает DirectionNorm.FindBestAxisVectors(YAxis, ZAxis)
552 Объявляет — const FMatrix ConeToWorld = FScaleMatrix(FVector(Length)) * FMatrix(DirectionNorm, YAxis, ZAxis, Origin);
554 Объявляет — FVector CurrentPoint, PrevPoint, FirstPoint;
555 Цикл — for(int32 i = 0; i < NumSides; i++)
557   Записывает в CurrentPoint значение ConeToWorld.TransformPosition(ConeVerts[i])
558   Вызывает BatchedLines.Emplace(ConeToWorld.GetOrigin(), CurrentPoint, DrawColor, LifeTime, Thickness, DepthPriority, BatchID)
561   Если ( i > 0 )
563     Вызывает BatchedLines.Emplace(PrevPoint, CurrentPoint, DrawColor, LifeTime, Thickness, DepthPriority, BatchID)
565   Иначе
567     Записывает в FirstPoint значение CurrentPoint
570   Записывает в PrevPoint значение CurrentPoint
573 Вызывает BatchedLines.Emplace(CurrentPoint, FirstPoint, DrawColor, LifeTime, Thickness, DepthPriority, BatchID)
575 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321245"></a>

## ULineBatchComponent::DrawCapsule

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 578 · function

```
void ULineBatchComponent::DrawCapsule(FVector const & Center,float HalfHeight,float Radius,const FQuat & Rotation,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID)
```

AST · строки 578–611

```
580 Объявляет — constexpr int32 DrawCollisionSides = 16;
581 Объявляет — const FVector Origin = Center;
582 Объявляет — const FMatrix Axes = FQuatRotationTranslationMatrix(Rotation, FVector::ZeroVector);
583 Объявляет — const FVector XAxis = Axes.GetScaledAxis( EAxis::X );
584 Объявляет — const FVector YAxis = Axes.GetScaledAxis( EAxis::Y );
585 Объявляет — const FVector ZAxis = Axes.GetScaledAxis( EAxis::Z );
588 Объявляет — const float HalfAxis = FMath::Max<float>(HalfHeight - Radius, 1.f);
589 Объявляет — const FVector TopEnd = Origin + HalfAxis*ZAxis;
590 Объявляет — const FVector BottomEnd = Origin - HalfAxis*ZAxis;
592 Вызывает AddCircle(TopEnd, XAxis, YAxis, Color, Radius, DrawCollisionSides, LifeTime, DepthPriority, Thickness, BatchID)
593 Вызывает AddCircle( BottomEnd, XAxis, YAxis, Color, Radius, DrawCollisionSides, LifeTime, DepthPriority, Thickness, BatchID)
596 Вызывает AddHalfCircle( TopEnd, YAxis, ZAxis, Color, Radius, DrawCollisionSides, LifeTime, DepthPriority, Thickness, BatchID)
597 Вызывает AddHalfCircle( TopEnd, XAxis, ZAxis, Color, Radius, DrawCollisionSides, LifeTime, DepthPriority, Thickness, BatchID)
599 Объявляет — const FVector NegZAxis = -ZAxis;
601 Вызывает AddHalfCircle( BottomEnd, YAxis, NegZAxis, Color, Radius, DrawCollisionSides, LifeTime, DepthPriority, Thickness, BatchID)
602 Вызывает AddHalfCircle( BottomEnd, XAxis, NegZAxis, Color, Radius, DrawCollisionSides, LifeTime, DepthPriority, Thickness, BatchID)
605 Вызывает BatchedLines.Emplace(TopEnd + Radius*XAxis, BottomEnd + Radius*XAxis, Color, LifeTime, Thickness, DepthPriority, BatchID)
606 Вызывает BatchedLines.Emplace(TopEnd - Radius*XAxis, BottomEnd - Radius*XAxis, Color, LifeTime, Thickness, DepthPriority, BatchID)
607 Вызывает BatchedLines.Emplace(TopEnd + Radius*YAxis, BottomEnd + Radius*YAxis, Color, LifeTime, Thickness, DepthPriority, BatchID)
608 Вызывает BatchedLines.Emplace(TopEnd - Radius*YAxis, BottomEnd - Radius*YAxis, Color, LifeTime, Thickness, DepthPriority, BatchID)
610 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321246"></a>

## ULineBatchComponent::TickComponent

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 613 · function

```
void ULineBatchComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 613–668

```
615 Объявляет — bool bDirty = false;
617 Цикл — for(int32 LineIndex=0; LineIndex < BatchedLines.Num(); LineIndex++)
619   Объявляет — FBatchedLine& Line = BatchedLines[LineIndex];
620   Если (Line.RemainingLifeTime > 0.0f)
622     Обновляет Line.RemainingLifeTime операцией -= с DeltaTime
623     Если (Line.RemainingLifeTime <= 0.0f)
626       Вызывает BatchedLines.RemoveAtSwap(LineIndex--)
627       Записывает в bDirty значение true
633 Цикл — for(int32 PtIndex=0; PtIndex < BatchedPoints.Num(); PtIndex++)
635   Объявляет — FBatchedPoint& Pt = BatchedPoints[PtIndex];
636   Если (Pt.RemainingLifeTime > 0.0f)
638     Обновляет Pt.RemainingLifeTime операцией -= с DeltaTime
639     Если (Pt.RemainingLifeTime <= 0.0f)
642       Вызывает BatchedPoints.RemoveAtSwap(PtIndex--)
643       Записывает в bDirty значение true
649 Цикл — for(int32 MeshIndex=0; MeshIndex < BatchedMeshes.Num(); MeshIndex++)
651   Объявляет — FBatchedMesh& Mesh = BatchedMeshes[MeshIndex];
652   Если (Mesh.RemainingLifeTime > 0.0f)
654     Обновляет Mesh.RemainingLifeTime операцией -= с DeltaTime
655     Если (Mesh.RemainingLifeTime <= 0.0f)
658       Вызывает BatchedMeshes.RemoveAtSwap(MeshIndex--)
659       Записывает в bDirty значение true
664 Если (bDirty)
666   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321247"></a>

## ULineBatchComponent::ApplyWorldOffset

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 670 · function

```
void ULineBatchComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 670–701

```
672 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
674 Объявляет — bool bDirty = false;
675 Перебор — for (FBatchedLine& Line : BatchedLines)
677   Обновляет Line.Start операцией += с InOffset
678   Обновляет Line.End операцией += с InOffset
679   Записывает в bDirty значение true
682 Перебор — for (FBatchedPoint& Point : BatchedPoints)
684   Обновляет Point.Position операцией += с InOffset
685   Записывает в bDirty значение true
688 Перебор — for (FBatchedMesh& Mesh : BatchedMeshes)
690   Перебор — for (FVector& Vert : Mesh.MeshVerts)
692     Обновляет Vert операцией += с InOffset
693     Записывает в bDirty значение true
697 Если (bDirty)
699   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321248"></a>

## ULineBatchComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 707 · function

```
FPrimitiveSceneProxy * ULineBatchComponent::CreateSceneProxy()
```

AST · строки 707–710

```
709 Возвращает new FLineBatcherSceneProxy(this)
```

<a id="sym-1321249"></a>

## ULineBatchComponent::CalcBounds

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 712 · function

```
FBoxSphereBounds ULineBatchComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 712–750

```
714 Если (!bCalculateAccurateBounds)
716   Объявляет — const FVector BoxExtent(HALF_WORLD_MAX);
717   Возвращает FBoxSphereBounds(FVector::ZeroVector, BoxExtent, BoxExtent.Size())
720 Объявляет — FBox BBox(ForceInit);
721 Перебор — for (const FBatchedLine& Line : BatchedLines)
723   Обновляет BBox операцией += с Line.Start
724   Обновляет BBox операцией += с Line.End
727 Перебор — for (const FBatchedPoint& Point : BatchedPoints)
729   Обновляет BBox операцией += с Point.Position
732 Перебор — for (const FBatchedMesh& Mesh : BatchedMeshes)
734   Перебор — for (const FVector& Vert : Mesh.MeshVerts)
736     Обновляет BBox операцией += с Vert
740 Если (BBox.IsValid)
743   Возвращает FBoxSphereBounds(BBox)
745 Иначе
747   Объявляет — const FVector BoxExtent(1.f);
748   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), BoxExtent, 1.f)
```

<a id="sym-1321250"></a>

## ULineBatchComponent::Flush

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 752 · function

```
void ULineBatchComponent::Flush()
```

AST · строки 752–761

```
754 Если (BatchedLines.Num() > 0 || BatchedPoints.Num() > 0 || BatchedMeshes.Num() > 0)
756   Вызывает BatchedLines.Empty()
757   Вызывает BatchedPoints.Empty()
758   Вызывает BatchedMeshes.Empty()
759   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321251"></a>

## ULineBatchComponent::ClearBatch

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 763 · function

```
void ULineBatchComponent::ClearBatch(uint32 BatchID)
```

AST · строки 763–778

```
765 Если (BatchID == INVALID_ID)
767   Завершает вызов без значения
770 Объявляет — bool bDirty = BatchedLines.RemoveAllSwap([BatchID](const FBatchedLine& Element) { return Element.BatchID == BatchID; }) > 0;
771 Обновляет bDirty операцией |= с BatchedPoints.RemoveAllSwap([BatchID](const FBatchedPoint& Pt) { return Pt.BatchID == BatchID; }) > 0
772 Обновляет bDirty операцией |= с BatchedMeshes.RemoveAllSwap([BatchID](const FBatchedMesh& Mesh) { return Mesh.BatchID == BatchID; }) > 0
774 Если (bDirty)
776   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321252"></a>

## ULineBatchComponent::ClearBatch::__anonf9133cea0102

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 770 · function

```
ULineBatchComponent::ClearBatch::__anonf9133cea0102(const FBatchedLine& Element)
```

Лямбда AST · строки 770–770

```
770 Захват лямбды — [BatchID]
770 Возвращает Element.BatchID == BatchID
```

<a id="sym-1321253"></a>

## ULineBatchComponent::ClearBatch::__anonf9133cea0202

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 771 · function

```
ULineBatchComponent::ClearBatch::__anonf9133cea0202(const FBatchedPoint& Pt)
```

Лямбда AST · строки 771–771

```
771 Захват лямбды — [BatchID]
771 Возвращает Pt.BatchID == BatchID
```

<a id="sym-1321254"></a>

## ULineBatchComponent::ClearBatch::__anonf9133cea0302

Source/Runtime/Engine/Private/Components/LineBatchComponent.cpp, строка 772 · function

```
ULineBatchComponent::ClearBatch::__anonf9133cea0302(const FBatchedMesh& Mesh)
```

Лямбда AST · строки 772–772

```
772 Захват лямбды — [BatchID]
772 Возвращает Mesh.BatchID == BatchID
```

<a id="sym-1321255"></a>

## ULocalFogVolumeComponent::ULocalFogVolumeComponent

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 20 · function

```
ULocalFogVolumeComponent::ULocalFogVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–25

```
21 Инициализирует — : Super(ObjectInitializer) , LocalFogVolumeSceneProxy(nullptr)
24 Записывает в Mobility значение EComponentMobility::Movable
```

<a id="sym-1321256"></a>

## ULocalFogVolumeComponent::~ULocalFogVolumeComponent

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 27 · function

```
ULocalFogVolumeComponent::~ULocalFogVolumeComponent()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1321257"></a>

## ULocalFogVolumeComponent::SendRenderTransformCommand

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 31 · function

```
void ULocalFogVolumeComponent::SendRenderTransformCommand()
```

AST · строки 31–44

```
33 Если (LocalFogVolumeSceneProxy)
35   Объявляет — FTransform ComponentTransform = GetComponentTransform();
36   Объявляет — FLocalFogVolumeSceneProxy* SceneProxy = LocalFogVolumeSceneProxy;
37   Вызывает ENQUEUE_RENDER_COMMAND(FUpdateLocalFogVolumeSceneProxyTransformCommand)( [SceneProxy, ComponentTransform](FRHICommandList& RHICmdList) { // Nothing else is needed so that command could actually go. SceneProxy->UpdateComponentTransform(ComponentTransform); })
```

<a id="sym-1321258"></a>

## ULocalFogVolumeComponent::SendRenderTransformCommand::__anone3f4583f0102

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 39 · function

```
ULocalFogVolumeComponent::SendRenderTransformCommand::__anone3f4583f0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 39–42

```
38 Захват лямбды — [SceneProxy, ComponentTransform]
41 Вызывает SceneProxy->UpdateComponentTransform(ComponentTransform)
```

<a id="sym-1321259"></a>

## ULocalFogVolumeComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 46 · function

```
void ULocalFogVolumeComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 46–64

```
48 Вызывает Super::CreateRenderState_Concurrent(Context)
50 Объявляет — bool bHidden = false;
51 Ветка препроцессора — #if WITH_EDITORONLY_DATA
52   Записывает в bHidden значение GetOwner() ? GetOwner()->bHiddenEdLevel : false
54 Если (!ShouldComponentAddToScene())
56   Записывает в bHidden значение true
59 Если (GetVisibleFlag() && !bHidden && ShouldComponentAddToScene() && ShouldRender() && IsRegistered() && (GetOuter() == NULL || !GetOuter()->HasAnyFlags(RF_ClassDefaultObject)))
61   Записывает в LocalFogVolumeSceneProxy значение CreateSceneProxy()
62   Вызывает GetWorld()->Scene->AddLocalFogVolume(LocalFogVolumeSceneProxy)
```

<a id="sym-1321260"></a>

## ULocalFogVolumeComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 66 · function

```
void ULocalFogVolumeComponent::SendRenderTransform_Concurrent()
```

AST · строки 66–70

```
68 Вызывает Super::SendRenderTransform_Concurrent()
69 Вызывает SendRenderTransformCommand()
```

<a id="sym-1321261"></a>

## ULocalFogVolumeComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 72 · function

```
void ULocalFogVolumeComponent::DestroyRenderState_Concurrent()
```

AST · строки 72–89

```
74 Вызывает Super::DestroyRenderState_Concurrent()
76 Если (LocalFogVolumeSceneProxy)
78   Вызывает GetWorld()->Scene->RemoveLocalFogVolume(LocalFogVolumeSceneProxy)
80   Объявляет — FLocalFogVolumeSceneProxy* SceneProxy = LocalFogVolumeSceneProxy;
81   Вызывает ENQUEUE_RENDER_COMMAND(FDestroyLocalFogVolumeSceneProxyCommand)( [SceneProxy](FRHICommandList& RHICmdList) { delete SceneProxy; })
87   Записывает в LocalFogVolumeSceneProxy значение nullptr
```

<a id="sym-1321262"></a>

## ULocalFogVolumeComponent::DestroyRenderState_Concurrent::__anone3f4583f0202

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 83 · function

```
ULocalFogVolumeComponent::DestroyRenderState_Concurrent::__anone3f4583f0202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [SceneProxy]
84 Операция — delete SceneProxy
```

<a id="sym-1321263"></a>

## LFV_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 118 · prototype

```
LFV_BLUEPRINT_SETFUNCTION(float,RadialFogExtinction)
```

[Одноимённые определения макроса](macros.md#macro-1518)

<a id="sym-1321264"></a>

## LFV_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 119 · prototype

```
LFV_BLUEPRINT_SETFUNCTION(float,HeightFogExtinction)
```

[Одноимённые определения макроса](macros.md#macro-1518)

<a id="sym-1321265"></a>

## LFV_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 120 · prototype

```
LFV_BLUEPRINT_SETFUNCTION(float,HeightFogFalloff)
```

[Одноимённые определения макроса](macros.md#macro-1518)

<a id="sym-1321266"></a>

## LFV_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 121 · prototype

```
LFV_BLUEPRINT_SETFUNCTION(float,HeightFogOffset)
```

[Одноимённые определения макроса](macros.md#macro-1518)

<a id="sym-1321267"></a>

## LFV_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 122 · prototype

```
LFV_BLUEPRINT_SETFUNCTION(float,FogPhaseG)
```

[Одноимённые определения макроса](macros.md#macro-1518)

<a id="sym-1321268"></a>

## LFV_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 123 · prototype

```
LFV_BLUEPRINT_SETFUNCTION(float,FogStartDistance)
```

[Одноимённые определения макроса](macros.md#macro-1518)

<a id="sym-1321269"></a>

## LFV_BLUEPRINT_SETFUNCTION_LINEARCOLOR01

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 124 · prototype

```
LFV_BLUEPRINT_SETFUNCTION_LINEARCOLOR01(FogAlbedo)
```

[Одноимённые определения макроса](macros.md#macro-1520)

<a id="sym-1321270"></a>

## LFV_BLUEPRINT_SETFUNCTION_LINEARCOLOR

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 125 · prototype

```
LFV_BLUEPRINT_SETFUNCTION_LINEARCOLOR(FogEmissive)
```

[Одноимённые определения макроса](macros.md#macro-1519)

<a id="sym-1321271"></a>

## ULocalFogVolumeComponent::CanEditChange

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 130 · function

```
bool ULocalFogVolumeComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 130–147

```
132 Если (InProperty)
134   Объявляет — FString PropertyName = InProperty->GetName();
136   Если (HeightFogExtinction <= 0.0f)
138     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULocalFogVolumeComponent, HeightFogFalloff) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULocalFogVolumeComponent, HeightFogOffset))
141       Возвращает false
146 Возвращает true
```

<a id="sym-1321272"></a>

## ULocalFogVolumeComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 149 · function

```
void ULocalFogVolumeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 149–166

```
151 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
153 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
154 Объявляет — const FName PropertyName = Property ? Property->GetFName() : NAME_None;
156 Если (PropertyName == TEXT("RelativeLocation") || PropertyName == TEXT("RelativeRotation") || PropertyName == TEXT("RelativeScale3D"))
160   Вызывает SendRenderTransformCommand()
162 Иначе
164   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321273"></a>

## ULocalFogVolumeComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 170 · function

```
FLocalFogVolumeSceneProxy * ULocalFogVolumeComponent::CreateSceneProxy()
```

AST · строки 170–173

```
172 Возвращает new FLocalFogVolumeSceneProxy(this)
```

<a id="sym-1321274"></a>

## ALocalFogVolume::ALocalFogVolume

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 179 · function

```
ALocalFogVolume::ALocalFogVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 179–218

```
180 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<ULocalFogVolumeComponent>(TEXT("NewLocalFogVolumeComponent")))
182 Записывает в LocalFogVolumeVolume значение CreateDefaultSubobject<ULocalFogVolumeComponent>(TEXT("LocalFogVolumeComponent"))
183 Записывает в RootComponent значение LocalFogVolumeVolume
185 Ветка препроцессора — #if WITH_EDITORONLY_DATA
187   Если (!IsRunningCommandlet())
190     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> LocalFogVolumeTextureObject; FName ID_LocalFogVolume; FText NAME_LocalFogVolume; FConstructorStatics() : LocalFogVolumeTextureObject(TEXT("/Engine/EditorResources/S_SkyAtmosphere")) // TODO , ID_LocalFogVolume(TEXT("Fog")) , NAME_LocalFogVolume(NSLOCTEXT("SpriteCategory", "Fog", "Fog")) { } }
202     Объявляет — static FConstructorStatics ConstructorStatics;
204     Если (GetSpriteComponent())
206       Записывает в GetSpriteComponent()->Sprite значение ConstructorStatics.LocalFogVolumeTextureObject.Get()
207       Вызывает GetSpriteComponent()->SetRelativeScale3D(FVector(1.0f, 1.0f, 1.0f))
208       Записывает в GetSpriteComponent()->SpriteInfo.Category значение ConstructorStatics.ID_LocalFogVolume
209       Записывает в GetSpriteComponent()->SpriteInfo.DisplayName значение ConstructorStatics.NAME_LocalFogVolume
210       Вызывает GetSpriteComponent()->SetupAttachment(LocalFogVolumeVolume)
215 Записывает в PrimaryActorTick.bCanEverTick значение false
217 Вызывает SetHidden(false)
```

<a id="sym-1321275"></a>

## ALocalFogVolume::ALocalFogVolume::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/LocalFogVolumeComponent.cpp, строка 195 · function

```
ALocalFogVolume::ALocalFogVolume::FConstructorStatics::FConstructorStatics()
```

AST · строки 195–200

```
196 Инициализирует — : LocalFogVolumeTextureObject(TEXT("/Engine/EditorResources/S_SkyAtmosphere")) // TODO , ID_LocalFogVolume(TEXT("Fog")) , NAME_LocalFogVolume(NSLOCTEXT("SpriteCategory", "Fog", "Fog"))
199 Пустое тело функции.
```

<a id="sym-1321276"></a>

## ULocalLightComponent::ULocalLightComponent

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 10 · function

```
ULocalLightComponent::ULocalLightComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Intensity значение 5000
14 Записывает в IntensityUnits значение ELightUnits::Unitless
15 Записывает в Radius_DEPRECATED значение 1024.0f
16 Записывает в AttenuationRadius значение 1000
17 Записывает в InverseExposureBlend значение 0
```

<a id="sym-1321277"></a>

## ULocalLightComponent::SetAttenuationRadius

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 20 · function

```
void ULocalLightComponent::SetAttenuationRadius(float NewRadius)
```

AST · строки 20–29

```
23 Если (AreDynamicDataChangesAllowed(false) && NewRadius != AttenuationRadius)
26   Записывает в AttenuationRadius значение NewRadius
27   Вызывает PushRadiusToRenderThread()
```

<a id="sym-1321278"></a>

## ULocalLightComponent::SetIntensityUnits

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 31 · function

```
void ULocalLightComponent::SetIntensityUnits(ELightUnits NewIntensityUnits)
```

AST · строки 31–40

```
33 Если (AreDynamicDataChangesAllowed() && IntensityUnits != NewIntensityUnits)
36   Записывает в IntensityUnits значение NewIntensityUnits
38   Вызывает UpdateColorAndBrightness()
```

<a id="sym-1321279"></a>

## ULocalLightComponent::AffectsBounds

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 42 · function

```
bool ULocalLightComponent::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

AST · строки 42–55

```
44 Если ((InBounds.Origin - GetComponentTransform().GetLocation()).SizeSquared() > FMath::Square(AttenuationRadius + InBounds.SphereRadius))
46   Возвращает false
49 Если (!Super::AffectsBounds(InBounds))
51   Возвращает false
54 Возвращает true
```

<a id="sym-1321280"></a>

## ULocalLightComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 57 · function

```
void ULocalLightComponent::SendRenderTransform_Concurrent()
```

AST · строки 57–66

```
60 Если (SceneProxy)
62   Вызывает ((FLocalLightSceneProxy*)SceneProxy)->UpdateRadius_GameThread(AttenuationRadius)
65 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1321281"></a>

## ULocalLightComponent::GetLightPosition

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 68 · function

```
FVector4 ULocalLightComponent::GetLightPosition() const
```

AST · строки 68–71

```
70 Возвращает FVector4(GetComponentTransform().GetLocation(),1)
```

<a id="sym-1321282"></a>

## ULocalLightComponent::GetBoundingBox

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 73 · function

```
FBox ULocalLightComponent::GetBoundingBox() const
```

AST · строки 73–76

```
75 Возвращает FBox(GetComponentLocation() - FVector(AttenuationRadius,AttenuationRadius,AttenuationRadius),GetComponentLocation() + FVector(AttenuationRadius,AttenuationRadius,AttenuationRadius))
```

<a id="sym-1321283"></a>

## ULocalLightComponent::GetBoundingSphere

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 78 · function

```
FSphere ULocalLightComponent::GetBoundingSphere() const
```

AST · строки 78–81

```
80 Возвращает FSphere(GetComponentTransform().GetLocation(), AttenuationRadius)
```

<a id="sym-1321284"></a>

## ULocalLightComponent::Serialize

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 83 · function

```
void ULocalLightComponent::Serialize(FArchive & Ar)
```

AST · строки 83–91

```
85 Вызывает Super::Serialize(Ar)
87 Если (Ar.UEVer() < VER_UE4_INVERSE_SQUARED_LIGHTS_DEFAULT)
89   Записывает в AttenuationRadius значение Radius_DEPRECATED
```

<a id="sym-1321285"></a>

## ULocalLightComponent::CanEditChange

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 95 · function

```
bool ULocalLightComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 95–108

```
97 Если (InProperty)
99   Объявляет — FString PropertyName = InProperty->GetName();
101   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, bCastShadowsFromCinematicObjectsOnly) && bUseRayTracedDistanceFieldShadows)
103     Возвращает false
107 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1321286"></a>

## ULocalLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 115 · function

```
void ULocalLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 115–126

```
118 Если (IntensityUnits != ELightUnits::EV)
120   Записывает в Intensity значение FMath::Max(0.0f, Intensity)
122 Записывает в LightmassSettings.IndirectLightingSaturation значение FMath::Max(LightmassSettings.IndirectLightingSaturation, 0.0f)
123 Записывает в LightmassSettings.ShadowExponent значение FMath::Clamp(LightmassSettings.ShadowExponent, .5f, 8.0f)
125 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1321287"></a>

## ULocalLightComponent::PushRadiusToRenderThread

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 129 · function

```
void ULocalLightComponent::PushRadiusToRenderThread()
```

AST · строки 129–144

```
131 Если (CastShadows)
135   Вызывает MarkRenderStateDirty()
137 Иначе
139   Если (SceneProxy)
141     Вызывает ((FLocalLightSceneProxy*)SceneProxy)->UpdateRadius_GameThread(AttenuationRadius)
```

<a id="sym-1321288"></a>

## ULocalLightComponent::GetUnitsConversionFactor

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 146 · function

```
float ULocalLightComponent::GetUnitsConversionFactor(ELightUnits SrcUnits,ELightUnits TargetUnits,float CosHalfConeAngle)
```

AST · строки 146–226

```
172 Записывает в CosHalfConeAngle значение FMath::Clamp<float>(CosHalfConeAngle, -1, 1 - UE_KINDA_SMALL_NUMBER)
174 Если (SrcUnits == TargetUnits)
176   Возвращает 1.f
178 Иначе
180   Объявляет — float CnvFactor = 1.f;
182   Если (SrcUnits == ELightUnits::Nits)
186   Иначе
186     Если (SrcUnits == ELightUnits::Candelas)
188       Записывает в CnvFactor значение 100.f * 100.f
190     Иначе
190       Если (SrcUnits == ELightUnits::Lumens)
192         Записывает в CnvFactor значение 100.f * 100.f / 2.f / UE_PI / (1.f - CosHalfConeAngle)
194       Иначе
194         Если (SrcUnits == ELightUnits::EV)
196           Записывает в CnvFactor значение 100.f * 100.f
198         Иначе
200           Записывает в CnvFactor значение 16.f
203   Если (TargetUnits == ELightUnits::Nits)
207   Иначе
207     Если (TargetUnits == ELightUnits::Candelas)
209       Обновляет CnvFactor операцией *= с 1.f / 100.f / 100.f
211     Иначе
211       Если (TargetUnits == ELightUnits::Lumens)
213         Обновляет CnvFactor операцией *= с 2.f * UE_PI * (1.f - CosHalfConeAngle) / 100.f / 100.f
215       Иначе
215         Если (TargetUnits == ELightUnits::EV)
217           Обновляет CnvFactor операцией *= с 1.f / 100.f / 100.f
219         Иначе
221           Обновляет CnvFactor операцией *= с 1.f / 16.f
224   Возвращает CnvFactor
```

<a id="sym-1321289"></a>

## ULocalLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Private/Components/LocalLightComponent.cpp, строка 228 · function

```
void ULocalLightComponent::BuildSceneProxyDesc(const ULocalLightComponent & InLightComponent,FLocalLightSceneProxyDesc & OutProxyDesc)
```

AST · строки 228–236

```
230 Вызывает ULightComponent::BuildSceneProxyDesc(InLightComponent, OutProxyDesc)
232 Записывает в OutProxyDesc.MaxDrawDistance значение InLightComponent.MaxDrawDistance
233 Записывает в OutProxyDesc.MaxDistanceFadeRange значение InLightComponent.MaxDistanceFadeRange
234 Записывает в OutProxyDesc.InverseExposureBlend значение InLightComponent.InverseExposureBlend
235 Записывает в OutProxyDesc.AttenuationRadius значение InLightComponent.AttenuationRadius
```

<a id="sym-1321290"></a>

## FMaterialSpriteVertexBuffer::InitRHI

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 35 · function

```
void FMaterialSpriteVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 35–43

```
37 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FMaterialSpriteVertexBuffer"), sizeof(FMaterialSpriteVertex)) .AddUsage(EBufferUsageFlags::Static) .DetermineInitialState();
42 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1321291"></a>

## FMaterialSpriteSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 57 · function

```
SIZE_T FMaterialSpriteSceneProxy::GetTypeHash() const
```

AST · строки 57–61

```
59 Объявляет — static size_t UniquePointer;
60 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1321292"></a>

## FMaterialSpriteSceneProxy::FMaterialSpriteSceneProxy

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 64 · function

```
FMaterialSpriteSceneProxy::FMaterialSpriteSceneProxy(const UMaterialBillboardComponent * InComponent)
```

AST · строки 64–104

```
65 Инициализирует — : FPrimitiveSceneProxy(InComponent) , Elements(InComponent->Elements) , BaseColor(FColor::White) , VertexFactory(GetScene().GetFeatureLevel(), "FMaterialSpriteSceneProxy")
70 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
72   Объявляет — UMaterialInterface* Material = Elements[ElementIndex].Material;
73   Если (Material)
75     Обновляет MaterialRelevance операцией |= с Material->GetRelevance_Concurrent(GetScene().GetShaderPlatform())
80 Записывает в bSinglePassGDME значение true
82 Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.Init(1)
83 Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.Init(1, 1)
84 Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.Init(1)
86 Объявляет — const FMaterialSpriteSceneProxy* Self = this;
87 Вызывает ENQUEUE_RENDER_COMMAND(FMaterialSpriteSceneProxyInit)( [Self](FRHICommandListImmediate& RHICmdList) { Self->StaticMeshVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); Self->StaticMeshVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; Self->StaticMeshVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&Self->VertexFactory, Data); Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&Self->VertexFactory, Data); Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&Self->VertexFactory, Data); Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(&Self->VertexFactory, Data, 0); Self->StaticMeshVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&Self->VertexFactory, Data); Self->VertexFactory.SetData(RHICmdList, Data); Self->VertexFactory.InitResource(RHICmdList); })
```

<a id="sym-1321293"></a>

## FMaterialSpriteSceneProxy::FMaterialSpriteSceneProxy::__anon0b689a9a0102

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 89 · function

```
FMaterialSpriteSceneProxy::FMaterialSpriteSceneProxy::__anon0b689a9a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 89–103

```
88 Захват лямбды — [Self]
90 Вызывает Self->StaticMeshVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
91 Вызывает Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
92 Вызывает Self->StaticMeshVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
94 Объявляет — FLocalVertexFactory::FDataType Data;
95 Вызывает Self->StaticMeshVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&Self->VertexFactory, Data)
96 Вызывает Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&Self->VertexFactory, Data)
97 Вызывает Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&Self->VertexFactory, Data)
98 Вызывает Self->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(&Self->VertexFactory, Data, 0)
99 Вызывает Self->StaticMeshVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&Self->VertexFactory, Data)
100 Вызывает Self->VertexFactory.SetData(RHICmdList, Data)
102 Вызывает Self->VertexFactory.InitResource(RHICmdList)
```

<a id="sym-1321294"></a>

## FMaterialSpriteSceneProxy::~FMaterialSpriteSceneProxy

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 106 · function

```
FMaterialSpriteSceneProxy::~FMaterialSpriteSceneProxy()
```

AST · строки 106–112

```
108 Вызывает VertexFactory.ReleaseResource()
109 Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.ReleaseResource()
110 Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
111 Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.ReleaseResource()
```

<a id="sym-1321295"></a>

## FMaterialSpriteSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 114 · function

```
void FMaterialSpriteSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 114–245

```
116 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_MaterialSpriteSceneProxy_GetDynamicMeshElements )
118 Объявляет — const int ElementStride = 4 * Elements.Num();
119 Объявляет — const int WorstCaseVertexBufferSize = ElementStride * Views.Num();
121 Если (WorstCaseVertexBufferSize > 0)
123   Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.Init(WorstCaseVertexBufferSize)
124   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.Init(WorstCaseVertexBufferSize, 1)
125   Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.Init(WorstCaseVertexBufferSize)
127   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
129     Если (VisibilityMap & (1 << ViewIndex))
131       Объявляет — const FSceneView* View = Views[ViewIndex];
133       Объявляет — const bool bIsWireframe = View->Family->EngineShowFlags.Wireframe;
135       Объявляет — const FVector SourcePosition = GetLocalToWorld().GetOrigin();
136       Объявляет — const FVector CameraToSource = View->ViewMatrices.GetViewOrigin() - SourcePosition;
137       Объявляет — const float DistanceToSource = CameraToSource.Size();
139       Объявляет — const FVector CameraUp = -View->ViewMatrices.GetClipToWorld().TransformVector(FVector(1.0f, 0.0f, 0.0f));
140       Объявляет — const FVector CameraRight = -View->ViewMatrices.GetClipToWorld().TransformVector(FVector(0.0f, 1.0f, 0.0f));
141       Объявляет — const FMatrix WorldToLocal = GetLocalToWorld().InverseFast();
142       Объявляет — const FMatrix ViewToLocal = View->ViewMatrices.GetViewToWorld() * WorldToLocal;
143       Объявляет — const FVector TangentX = -ViewToLocal.TransformVector(FVector(1.0f, 0.0f, 0.0f));
144       Объявляет — const FVector TangentY = -ViewToLocal.TransformVector(FVector(0.0f, 1.0f, 0.0f));
145       Объявляет — const FVector TangentZ = -ViewToLocal.TransformVector(FVector(0.0f, 0.0f, 1.0f));
149       Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
151         Объявляет — const FMaterialSpriteElement& Element = Elements[ElementIndex];
153         Если (Element.Material)
156           Объявляет — float SizeX = Element.BaseSizeX;
157           Объявляет — float SizeY = Element.BaseSizeY;
158           Если (Element.DistanceToSizeCurve)
160             Объявляет — const float SizeFactor = Element.DistanceToSizeCurve->GetFloatValue(DistanceToSource);
161             Обновляет SizeX операцией *= с SizeFactor
162             Обновляет SizeY операцией *= с SizeFactor
166           Объявляет — const float W = View->ViewMatrices.GetWorldToClip().TransformPosition(SourcePosition).W;
167           Объявляет — const float AspectRatio = CameraRight.Size() / CameraUp.Size();
170           Объявляет — const float WorldSizeX = Element.bSizeIsInScreenSpace ? (SizeX * W) : SizeX;
171           Объявляет — const float WorldSizeY = Element.bSizeIsInScreenSpace ? (SizeY * AspectRatio * W) : SizeY;
174           Объявляет — FLinearColor Color = BaseColor;
175           Если (Element.DistanceToOpacityCurve)
177             Обновляет Color.A операцией *= с Element.DistanceToOpacityCurve->GetFloatValue(DistanceToSource)
180           Объявляет — const int WriteOffset = ElementStride * ViewIndex + 4 * ElementIndex;
181           Цикл — for (uint32 VertexIndex = 0; VertexIndex < 4; ++VertexIndex)
183             Объявляет — const int WriteIndex = WriteOffset + VertexIndex;
185             Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(WriteIndex, (FVector3f)-TangentX, (FVector3f)TangentY, (FVector3f)TangentZ)
186             Записывает в StaticMeshVertexBuffers.ColorVertexBuffer.VertexColor(WriteIndex) значение Color.ToFColor(true)
190           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 0) значение FVector3f(-WorldSizeX * TangentY + +WorldSizeY * TangentX)
191           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 1) значение FVector3f(+WorldSizeX * TangentY + +WorldSizeY * TangentX)
192           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 2) значение FVector3f(-WorldSizeX * TangentY + -WorldSizeY * TangentX)
193           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 3) значение FVector3f(+WorldSizeX * TangentY + -WorldSizeY * TangentX)
195           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 0, 0, FVector2f(0, 0))
196           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 1, 0, FVector2f(0, 1))
197           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 2, 0, FVector2f(1, 0))
198           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 3, 0, FVector2f(1, 1))
201           Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
203           Записывает в Mesh.VertexFactory значение &VertexFactory
204           Записывает в Mesh.MaterialRenderProxy значение Element.Material->GetRenderProxy()
205           Записывает в Mesh.LCI значение NULL
206           Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative() ? true : false
207           Записывает в Mesh.CastShadow значение false
208           Записывает в Mesh.DepthPriorityGroup значение (ESceneDepthPriorityGroup)GetDepthPriorityGroup(View)
209           Записывает в Mesh.Type значение PT_TriangleStrip
210           Записывает в Mesh.bDisableBackfaceCulling значение true
213           Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
214           Записывает в BatchElement.IndexBuffer значение NULL
215           Записывает в BatchElement.FirstIndex значение 0
216           Записывает в BatchElement.MinVertexIndex значение 0
217           Записывает в BatchElement.MaxVertexIndex значение 3
218           Записывает в BatchElement.NumPrimitives значение 2
219           Записывает в BatchElement.BaseVertexIndex значение WriteOffset
221           Записывает в Mesh.bCanApplyViewModeOverrides значение true
222           Записывает в Mesh.bUseWireframeSelectionColoring значение IsSelected()
224           Вызывает Collector.AddMesh(ViewIndex, Mesh)
230   Объявляет — FLocalVertexFactory* VertexFactoryPtr = &VertexFactory;
231   Объявляет — FRHICommandListBase& RHICmdList = Collector.GetRHICommandList();
233   Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.UpdateRHI(RHICmdList)
234   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.UpdateRHI(RHICmdList)
235   Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.UpdateRHI(RHICmdList)
237   Объявляет — FLocalVertexFactory::FDataType Data;
238   Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(VertexFactoryPtr, Data)
239   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(VertexFactoryPtr, Data)
240   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(VertexFactoryPtr, Data)
241   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(VertexFactoryPtr, Data, 0)
242   Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(VertexFactoryPtr, Data)
243   Вызывает VertexFactoryPtr->SetData(RHICmdList, Data)
```

<a id="sym-1321296"></a>

## FMaterialSpriteSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 247 · function

```
FPrimitiveViewRelevance FMaterialSpriteSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 247–257

```
249 Объявляет — bool bVisible = View->Family->EngineShowFlags.BillboardSprites;
250 Объявляет — FPrimitiveViewRelevance Result;
251 Записывает в Result.bDrawRelevance значение IsShown(View)
252 Записывает в Result.bDynamicRelevance значение true
253 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
254 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
255 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
256 Возвращает Result
```

<a id="sym-1321297"></a>

## FMaterialSpriteSceneProxy::CanBeOccluded

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 258 · function

```
bool FMaterialSpriteSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 258–258

```
258 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-1321298"></a>

## FMaterialSpriteSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 259 · function

```
uint32 FMaterialSpriteSceneProxy::GetMemoryFootprint() const
```

AST · строки 259–259

```
259 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1321299"></a>

## FMaterialSpriteSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 260 · function

```
uint32 FMaterialSpriteSceneProxy::GetAllocatedSize() const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1321300"></a>

## UMaterialBillboardComponent::UMaterialBillboardComponent

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 272 · function

```
UMaterialBillboardComponent::UMaterialBillboardComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 272–276

```
273 Инициализирует — : Super(ObjectInitializer)
275 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-1321301"></a>

## UMaterialBillboardComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 278 · function

```
FPrimitiveSceneProxy * UMaterialBillboardComponent::CreateSceneProxy()
```

AST · строки 278–281

```
280 Возвращает new FMaterialSpriteSceneProxy(this)
```

<a id="sym-1321302"></a>

## UMaterialBillboardComponent::CalcBounds

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 283 · function

```
FBoxSphereBounds UMaterialBillboardComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 283–303

```
285 Объявляет — FTransform::FReal BoundsSize = 1.0f;
286 Цикл — for (int32 i = 0; i < Elements.Num(); ++i)
288   Если (Elements[i].bSizeIsInScreenSpace)
292     Записывает в BoundsSize значение HALF_WORLD_MAX
293     Выходит из ближайшего цикла или switch — break;
295   Иначе
297     Записывает в BoundsSize значение FMath::Max3<FTransform::FReal>(BoundsSize, Elements[i].BaseSizeX, Elements[i].BaseSizeY)
300 Обновляет BoundsSize операцией *= с LocalToWorld.GetMaximumAxisScale()
302 Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(),FVector(BoundsSize,BoundsSize,BoundsSize),FMath::Sqrt(3.0f * FMath::Square(BoundsSize)))
```

<a id="sym-1321303"></a>

## UMaterialBillboardComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 306 · function

```
bool UMaterialBillboardComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

AST · строки 306–318

```
308 Если (Elements.IsValidIndex(ElementIndex))
310   Записывает в OutOwner значение this
311   Записывает в OutPropertyPath значение FString::Printf(TEXT("%s[%d].%s"), GET_MEMBER_NAME_STRING_CHECKED(UMaterialBillboardComponent, Elements), ElementIndex, GET_MEMBER_NAME_STRING_CHECKED(FMaterialSpriteElement, Material))
312   Записывает в OutProperty значение FMaterialSpriteElement::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMaterialSpriteElement, Material))
314   Возвращает true
317 Возвращает false
```

<a id="sym-1321304"></a>

## UMaterialBillboardComponent::AddElement

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 321 · function

```
void UMaterialBillboardComponent::AddElement(class UMaterialInterface * Material,UCurveFloat * DistanceToOpacityCurve,bool bSizeIsInScreenSpace,float BaseSizeX,float BaseSizeY,UCurveFloat * DistanceToSizeCurve)
```

AST · строки 321–341

```
330 Объявляет — FMaterialSpriteElement* Element = new(Elements) FMaterialSpriteElement;
331 Записывает в Element->Material значение Material
332 Записывает в Element->DistanceToOpacityCurve значение DistanceToOpacityCurve
333 Записывает в Element->bSizeIsInScreenSpace значение bSizeIsInScreenSpace
334 Записывает в Element->BaseSizeX значение BaseSizeX
335 Записывает в Element->BaseSizeY значение BaseSizeY
336 Записывает в Element->DistanceToSizeCurve значение DistanceToSizeCurve
338 Вызывает PrecachePSOs()
340 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321305"></a>

## UMaterialBillboardComponent::SetElements

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 343 · function

```
void UMaterialBillboardComponent::SetElements(const TArray<FMaterialSpriteElement> & NewElements)
```

AST · строки 343–352

```
346 Записывает в Elements значение NewElements
348 Вызывает PrecachePSOs()
351 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321306"></a>

## UMaterialBillboardComponent::GetMaterial

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 355 · function

```
UMaterialInterface * UMaterialBillboardComponent::GetMaterial(int32 Index) const
```

AST · строки 355–363

```
357 Объявляет — UMaterialInterface* ResultMI = nullptr;
358 Если (Elements.IsValidIndex(Index))
360   Записывает в ResultMI значение Elements[Index].Material
362 Возвращает ResultMI
```

<a id="sym-1321307"></a>

## UMaterialBillboardComponent::PostLoad

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 365 · function

```
void UMaterialBillboardComponent::PostLoad()
```

AST · строки 365–370

```
367 Вызывает Super::PostLoad()
369 Вызывает PrecachePSOs()
```

<a id="sym-1321308"></a>

## UMaterialBillboardComponent::SetMaterial

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 372 · function

```
void UMaterialBillboardComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * Material)
```

AST · строки 372–382

```
374 Если (Elements.IsValidIndex(ElementIndex))
376   Записывает в Elements[ElementIndex].Material значение Material
378   Вызывает PrecachePSOs()
380   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321309"></a>

## UMaterialBillboardComponent::GetUsedMaterials

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 384 · function

```
void UMaterialBillboardComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 384–390

```
386 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
388   Вызывает OutMaterials.AddUnique(GetMaterial(ElementIndex))
```

<a id="sym-1321310"></a>

## UMaterialBillboardComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Components/MaterialBillboardComponent.cpp, строка 392 · function

```
void UMaterialBillboardComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 392–439

```
394 Объявляет — FPSOPrecacheParams PrecachePSOParams = BasePrecachePSOParams;
395 Записывает в PrecachePSOParams.PrimitiveType значение PT_TriangleStrip
396 Записывает в PrecachePSOParams.bDisableBackFaceCulling значение true
398 Объявляет — const FVertexFactoryType* VFType = &FLocalVertexFactory::StaticType;
400 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
401 Вызывает GetUsedMaterials(UsedMaterials, false)
402 Перебор — for (UMaterialInterface* MaterialInterface : UsedMaterials)
404   Если (MaterialInterface)
406     Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
407     Записывает в ComponentParams.MaterialInterface значение MaterialInterface
408     Записывает в ComponentParams.PSOPrecacheParams значение PrecachePSOParams
410     Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
412       Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(VFType))
414     Иначе
416       Объявляет — FVertexDeclarationElementList VtxElements;
417       Вызывает VtxElements.Add(FVertexElement(0, 0, VET_Float3, 0, sizeof(FVector3f)))
418       Вызывает VtxElements.Add(FVertexElement(1, 0, VET_PackedNormal, 1, sizeof(FPackedNormal) * 2))
419       Вызывает VtxElements.Add(FVertexElement(1, sizeof(FPackedNormal), VET_PackedNormal, 2, sizeof(FPackedNormal) * 2))
420       Вызывает VtxElements.Add(FVertexElement(2, 0, VET_Color, 3, sizeof(FColor)))
421       Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Half2, 4, 4))
422       Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Half2, 5, 4))
423       Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Half2, 6, 4))
424       Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Half2, 7, 4))
425       Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Half2, 15, 4))
426       Если (IsGPUSkinPassThroughSupported(GMaxRHIShaderPlatform))
428         Вызывает VtxElements.Add(FVertexElement(4, 0, VET_Float4, 14, 0))
429         Вызывает VtxElements.Add(FVertexElement(5, 0, VET_UInt, 13, 0, true))
431       Иначе
433         Вызывает VtxElements.Add(FVertexElement(4, 0, VET_UInt, 13, 0, true))
435       Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(VFType, VtxElements))
```

<a id="sym-1321311"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMaterialParameter,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321312"></a>

## UMeshComponent::UMeshComponent

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 27 · function

```
UMeshComponent::UMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–35

```
28 Инициализирует — : Super(ObjectInitializer)
30 Записывает в CastShadow значение true
31 Записывает в bUseAsOccluder значение true
32 Записывает в bCanEverAffectNavigation значение true
33 Записывает в bCachedMaterialParameterIndicesAreDirty значение true
34 Записывает в bEnableMaterialParameterCaching значение false
```

<a id="sym-1321313"></a>

## UMeshComponent::GetMaterial

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 37 · function

```
UMaterialInterface * UMeshComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 37–53

```
39 Объявляет — UMaterialInterface* OutMaterial = nullptr;
41 Если (OverrideMaterials.IsValidIndex(ElementIndex))
43   Записывает в OutMaterial значение OverrideMaterials[ElementIndex]
46 Если (OutMaterial != nullptr && UseNaniteOverrideMaterials())
48   Объявляет — UMaterialInterface* NaniteOverride = OutMaterial->GetNaniteOverride();
49   Записывает в OutMaterial значение NaniteOverride != nullptr ? NaniteOverride : OutMaterial
52 Возвращает OutMaterial
```

<a id="sym-1321314"></a>

## UMeshComponent::GetMaterialByName

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 55 · function

```
UMaterialInterface * UMeshComponent::GetMaterialByName(FName MaterialSlotName) const
```

AST · строки 55–61

```
57 Объявляет — int32 MaterialIndex = GetMaterialIndex(MaterialSlotName);
58 Если (MaterialIndex < 0)
59   Возвращает nullptr
60 Возвращает GetMaterial(MaterialIndex)
```

<a id="sym-1321315"></a>

## UMeshComponent::SetMaterial

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 63 · function

```
void UMeshComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

AST · строки 63–142

```
65 Если (ElementIndex >= 0)
67   Если (OverrideMaterials.IsValidIndex(ElementIndex) && (OverrideMaterials[ElementIndex] == Material))
71   Иначе
74     Если (OverrideMaterials.Num() <= ElementIndex)
76       Вызывает OverrideMaterials.AddZeroed(ElementIndex + 1 - OverrideMaterials.Num())
80     Если (Material != nullptr)
82       Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(Material);
83       Если (!((DynamicMaterial != nullptr && DynamicMaterial->Parent == OverrideMaterials[ElementIndex]) || OverrideMaterials[ElementIndex] == nullptr))
86         Вызывает MarkCachedMaterialParameterNameIndicesDirty()
90     Если (HasBegunPlay())
92       Если (UMaterialInterface* PreviousMaterial = OverrideMaterials[ElementIndex].Get())
94         Вызывает PreviousMaterial->OnRemovedAsOverride(GetOwner())
99     Записывает в OverrideMaterials[ElementIndex] значение Material
101     Если (HasBegunPlay())
103       Если (Material)
105         Вызывает Material->OnAssignedAsOverride(GetOwner())
110     Вызывает PrecachePSOs()
112     Вызывает MarkRenderStateDirty()
114     Если (!IsIgnoreStreamingManagerUpdate() && OwnerLevelHasRegisteredStaticComponentsInStreamingManager(GetOwner()))
116       Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated_Concurrent(this)
118     Если (Material)
120       Вызывает Material->AddToCluster(this, true)
123     Объявляет — FBodyInstance* BodyInst = GetBodyInstance();
124     Если (BodyInst && BodyInst->IsValidBodyInstance())
126       Вызывает BodyInst->UpdatePhysicalMaterials()
129     Ветка препроцессора — #if WITH_EDITOR
131       Если (!IsCompiling())
133         Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.Broadcast(this)
134         Если (HasValidSettingsForStaticLighting(false))
136           Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.Broadcast(this)
```

<a id="sym-1321316"></a>

## UMeshComponent::SetMaterialByName

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 144 · function

```
void UMeshComponent::SetMaterialByName(FName MaterialSlotName,UMaterialInterface * Material)
```

AST · строки 144–151

```
146 Объявляет — int32 MaterialIndex = GetMaterialIndex(MaterialSlotName);
147 Если (MaterialIndex < 0)
148   Завершает вызов без значения
150 Вызывает SetMaterial(MaterialIndex, Material)
```

<a id="sym-1321317"></a>

## UMeshComponent::GetMaterialRelevance

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 154 · function

```
FMaterialRelevance UMeshComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 154–157

```
156 Возвращает GetMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1321318"></a>

## UMeshComponent::GetMaterialRelevance

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 159 · function

```
FMaterialRelevance UMeshComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

Возвращает результат FMeshComponentHelper::GetMaterialRelevance с аргументами *this, InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FMeshComponentHelper::GetMaterialRelevance(*this, InShaderPlatform)
```

<a id="sym-1321319"></a>

## UMeshComponent::GetNumOverrideMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 164 · function

```
int32 UMeshComponent::GetNumOverrideMaterials() const
```

Возвращает результат OverrideMaterials.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает OverrideMaterials.Num()
```

<a id="sym-1321320"></a>

## UMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 170 · function

```
void UMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 170–185

```
172 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
174 Если (PropertyChangedEvent.Property != nullptr)
176   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(UMeshComponent, OverrideMaterials))
178     Вызывает CleanUpOverrideMaterials()
180   Иначе
180     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(UMeshComponent, MaterialSlotsOverlayMaterial))
182       Вызывает CleanUpMaterialSlotsOverlayMaterial()
```

<a id="sym-1321321"></a>

## UMeshComponent::CleanUpOverrideMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 187 · function

```
void UMeshComponent::CleanUpOverrideMaterials()
```

AST · строки 187–218

```
189 Объявляет — bool bUpdated = false;
190 Объявляет — int32 NumMaterials = GetNumMaterials();
191 Объявляет — int32 NumOverrideMaterials = OverrideMaterials.Num();
194 Если (NumOverrideMaterials > NumMaterials)
197   Объявляет — int32 RemoveCount = NumOverrideMaterials - NumMaterials;
199   Если (HasBegunPlay())
201     Цикл — for (int32 MatIndex = NumMaterials; MatIndex < NumOverrideMaterials; MatIndex++)
203       Если (UMaterialInterface* MatInterface = OverrideMaterials[MatIndex].Get())
205         Вызывает MatInterface->OnRemovedAsOverride(GetOwner())
210   Вызывает OverrideMaterials.RemoveAt(NumMaterials, RemoveCount)
211   Записывает в bUpdated значение true
214 Если (bUpdated)
216   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321322"></a>

## UMeshComponent::CleanUpMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 220 · function

```
void UMeshComponent::CleanUpMaterialSlotsOverlayMaterial()
```

AST · строки 220–242

```
223 Объявляет — const int32 AssetMaterialSlotsOverlayMaterialCount = GetNumMaterials();
224 Объявляет — const int32 ComponentMaterialSlotsOverlayMaterialCount = MaterialSlotsOverlayMaterial.Num();
225 Если (ComponentMaterialSlotsOverlayMaterialCount == 0)
227   Завершает вызов без значения
230 Объявляет — bool bUpdated = false;
231 Если (ComponentMaterialSlotsOverlayMaterialCount > AssetMaterialSlotsOverlayMaterialCount)
233   Объявляет — int32 RemoveCount = ComponentMaterialSlotsOverlayMaterialCount - AssetMaterialSlotsOverlayMaterialCount;
234   Вызывает MaterialSlotsOverlayMaterial.RemoveAt(AssetMaterialSlotsOverlayMaterialCount, RemoveCount)
235   Записывает в bUpdated значение true
238 Если (bUpdated)
240   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321323"></a>

## UMeshComponent::EmptyOverrideMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 246 · function

```
void UMeshComponent::EmptyOverrideMaterials()
```

AST · строки 246–281

```
248 Объявляет — bool bRefresh = false;
249 Если (OverrideMaterials.Num())
251   Если (HasBegunPlay())
253     Цикл — for (int32 MatIndex = 0; MatIndex < OverrideMaterials.Num(); MatIndex++)
255       Если (UMaterialInterface* MatInterface = OverrideMaterials[MatIndex].Get())
257         Вызывает MatInterface->OnRemovedAsOverride(GetOwner())
262   Вызывает OverrideMaterials.Reset()
263   Записывает в bRefresh значение true
268 Если (MaterialSlotsOverlayMaterial.Num())
270   Вызывает MaterialSlotsOverlayMaterial.Reset()
271   Записывает в bRefresh значение true
274 Если (bRefresh)
276   Вызывает MarkRenderStateDirty()
279   Вызывает PrecachePSOs()
```

<a id="sym-1321324"></a>

## UMeshComponent::HasOverrideMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 283 · function

```
bool UMeshComponent::HasOverrideMaterials()
```

AST · строки 283–286

```
285 Возвращает OverrideMaterials.Num() > 0
```

<a id="sym-1321325"></a>

## UMeshComponent::BeginPlay

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 288 · function

```
void UMeshComponent::BeginPlay()
```

AST · строки 288–299

```
290 Вызывает Super::BeginPlay()
292 Цикл — for (int32 MatIndex = 0; MatIndex < OverrideMaterials.Num(); MatIndex++)
294   Если (UMaterialInterface* MatInterface = OverrideMaterials[MatIndex].Get())
296     Вызывает MatInterface->OnAssignedAsOverride(GetOwner())
```

<a id="sym-1321326"></a>

## UMeshComponent::EndPlay

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 301 · function

```
void UMeshComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 301–312

```
303 Цикл — for (int32 MatIndex = 0; MatIndex < OverrideMaterials.Num(); MatIndex++)
305   Если (UMaterialInterface* MatInterface = OverrideMaterials[MatIndex].Get())
307     Вызывает MatInterface->OnRemovedAsOverride(GetOwner())
311 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1321327"></a>

## UMeshComponent::GetNumMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 314 · function

```
int32 UMeshComponent::GetNumMaterials() const
```

AST · строки 314–317

```
316 Возвращает 0
```

<a id="sym-1321328"></a>

## UMeshComponent::GetUsedMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 319 · function

```
void UMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 319–340

```
321 Цикл — for (int32 ElementIndex = 0; ElementIndex < GetNumMaterials(); ElementIndex++)
323   Если (UMaterialInterface* MaterialInterface = GetMaterial(ElementIndex))
325     Вызывает OutMaterials.Add(MaterialInterface)
330 Объявляет — TArray<TObjectPtr<UMaterialInterface>> AssetAndComponentMaterialSlotOverlayMaterials;
331 Вызывает GetMaterialSlotsOverlayMaterial(AssetAndComponentMaterialSlotOverlayMaterials)
332 Вызывает FMaterialOverlayHelper::AppendAllOverlayMaterial(AssetAndComponentMaterialSlotOverlayMaterials, OutMaterials)
335 Объявляет — UMaterialInterface* OverlayMaterialInterface = GetOverlayMaterial();
336 Если (OverlayMaterialInterface != nullptr)
338   Вызывает OutMaterials.Add(OverlayMaterialInterface)
```

<a id="sym-1321329"></a>

## UMeshComponent::GetOverlayMaterial

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 342 · function

```
UMaterialInterface * UMeshComponent::GetOverlayMaterial(bool bGetMaterialSlot,int32 SlotIndex) const
```

AST · строки 342–357

```
344 Если (bGetMaterialSlot)
346   Если (MaterialSlotsOverlayMaterial.IsValidIndex(SlotIndex))
348     Возвращает MaterialSlotsOverlayMaterial[SlotIndex]
351 Иначе
351   Если (OverlayMaterial)
353     Возвращает OverlayMaterial
356 Возвращает GetDefaultOverlayMaterial()
```

<a id="sym-1321330"></a>

## UMeshComponent::SetOverlayMaterial

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 359 · function

```
void UMeshComponent::SetOverlayMaterial(UMaterialInterface * NewOverlayMaterial,bool bSetMaterialSlot,int32 SlotIndex)
```

AST · строки 359–397

```
361 Объявляет — TObjectPtr<UMaterialInterface>* OverrideOverlaySlot = nullptr;
363 Если (bSetMaterialSlot)
365   Если (SlotIndex < 0)
367     Завершает вызов без значения
370   Объявляет — bool bValid = MaterialSlotsOverlayMaterial.IsValidIndex(SlotIndex);
371   Если (!bValid)
373     Если (SlotIndex < GetNumMaterials())
375       Вызывает MaterialSlotsOverlayMaterial.SetNum(SlotIndex + 1)
376       Записывает в bValid значение true
380   Если (bValid)
382     Записывает в OverrideOverlaySlot значение &MaterialSlotsOverlayMaterial[SlotIndex]
385 Иначе
387   Записывает в OverrideOverlaySlot значение &OverlayMaterial
390 Если (OverrideOverlaySlot && *OverrideOverlaySlot != NewOverlayMaterial)
392   Записывает в *OverrideOverlaySlot значение NewOverlayMaterial
394   Вызывает PrecachePSOs()
395   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321331"></a>

## UMeshComponent::GetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 399 · function

```
float UMeshComponent::GetOverlayMaterialMaxDrawDistance() const
```

AST · строки 399–409

```
401 Если (OverlayMaterialMaxDrawDistance != 0.f)
403   Возвращает OverlayMaterialMaxDrawDistance
405 Иначе
407   Возвращает GetDefaultOverlayMaterialMaxDrawDistance()
```

<a id="sym-1321332"></a>

## UMeshComponent::SetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 411 · function

```
void UMeshComponent::SetOverlayMaterialMaxDrawDistance(float InMaxDrawDistance)
```

AST · строки 411–418

```
413 Если (OverlayMaterialMaxDrawDistance != InMaxDrawDistance)
415   Записывает в OverlayMaterialMaxDrawDistance значение InMaxDrawDistance
416   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321333"></a>

## UMeshComponent::GetComponentMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 420 · function

```
const TArray<TObjectPtr<UMaterialInterface>> & UMeshComponent::GetComponentMaterialSlotsOverlayMaterial() const
```

Границы Ctags · строки 420–423

```
422 Возвращает MaterialSlotsOverlayMaterial
```

<a id="sym-1321334"></a>

## UMeshComponent::GetMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 425 · function

```
void UMeshComponent::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

Передаёт управление FMeshComponentHelper::GetMaterialSlotsOverlayMaterial с аргументами *this, OutMaterialSlotOverlayMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает FMeshComponentHelper::GetMaterialSlotsOverlayMaterial(*this, OutMaterialSlotOverlayMaterials)
```

<a id="sym-1321335"></a>

## UMeshComponent::PrestreamTextures

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 430 · function

```
void UMeshComponent::PrestreamTextures(float Seconds,bool bPrioritizeCharacterTextures,int32 CinematicTextureGroups)
```

AST · строки 430–452

```
433 Если (bPrioritizeCharacterTextures)
435   Вызывает IStreamingManager::Get().SetDisregardWorldResourcesForFrames(30)
438 Объявляет — TArray<UTexture*> Textures;
439 Вызывает GetUsedTextures(/*out*/ Textures, GetCurrentMaterialQualityLevelChecked())
441 Ветка препроцессора — #if WITH_EDITOR
442   Вызывает FTextureCompilingManager::Get().FinishCompilation(Textures)
445 Перебор — for (UTexture* Texture : Textures)
447   Если (UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
449     Вызывает Texture2D->SetForceMipLevelsToBeResident(Seconds, CinematicTextureGroups)
```

<a id="sym-1321336"></a>

## UMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 454 · function

```
void UMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && Callback,int32 LODIdx,float TimeoutSecs,bool bOnStreamIn)
```

AST · строки 454–458

```
456 Вызывает check(IsInGameThread())
457 Вызывает Callback(GetPrimitiveComponentInterface(), nullptr, ELODStreamingCallbackResult::NotImplemented)
```

<a id="sym-1321337"></a>

## UMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 460 · function

```
void UMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && CallbackStreamingStart,FLODStreamingCallback && CallbackStreamingDone,float TimeoutStartSecs,float TimeoutDoneSecs)
```

AST · строки 460–464

```
462 Вызывает check(IsInGameThread())
463 Вызывает CallbackStreamingDone(GetPrimitiveComponentInterface(), nullptr, ELODStreamingCallbackResult::NotImplemented)
```

<a id="sym-1321338"></a>

## UMeshComponent::SetTextureForceResidentFlag

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 466 · function

```
void UMeshComponent::SetTextureForceResidentFlag(bool bForceMiplevelsToBeResident)
```

AST · строки 466–486

```
468 Объявляет — const int32 CinematicTextureGroups = 0;
469 Объявляет — const float Seconds = -1.0f;
471 Объявляет — TArray<UTexture*> Textures;
472 Вызывает GetUsedTextures(/*out*/ Textures, GetCurrentMaterialQualityLevelChecked())
474 Ветка препроцессора — #if WITH_EDITOR
475   Вызывает FTextureCompilingManager::Get().FinishCompilation(Textures)
478 Перебор — for (UTexture* Texture : Textures)
480   Если (UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
482     Вызывает Texture2D->SetForceMipLevelsToBeResident(Seconds, CinematicTextureGroups)
483     Записывает в Texture2D->bForceMiplevelsToBeResident значение bForceMiplevelsToBeResident
```

<a id="sym-1321339"></a>

## UMeshComponent::SetMarkTextureAsEditorStreamingPool

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 489 · function

```
void UMeshComponent::SetMarkTextureAsEditorStreamingPool(bool bInMarkAsEditorStreamingPool)
```

AST · строки 489–499

```
491 Объявляет — TArray<UTexture*> Textures;
492 Вызывает GetUsedTextures(/*out*/ Textures, GetCurrentMaterialQualityLevelChecked())
493 Вызывает FTextureCompilingManager::Get().FinishCompilation(Textures)
495 Перебор — for (UTexture* Texture : Textures)
497   Записывает в Texture->bMarkAsEditorStreamingPool значение bInMarkAsEditorStreamingPool
```

<a id="sym-1321340"></a>

## UMeshComponent::GetMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 502 · function

```
TArray<class UMaterialInterface * > UMeshComponent::GetMaterials() const
```

AST · строки 502–518

```
504 Объявляет — TArray<class UMaterialInterface*> OutMaterials;
505 Объявляет — int32 TotalNumMaterials = GetNumMaterials();
506 Если (TotalNumMaterials > 0)
509   Вызывает OutMaterials.AddZeroed(TotalNumMaterials)
511   Цикл — for(int32 MaterialIndex=0; MaterialIndex < TotalNumMaterials; ++MaterialIndex)
513     Записывает в OutMaterials[MaterialIndex] значение GetMaterial(MaterialIndex)
517 Возвращает OutMaterials
```

<a id="sym-1321341"></a>

## UMeshComponent::SetParameterValueOnMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 520 · function

```
void UMeshComponent::SetParameterValueOnMaterials(const FName ParameterName,const TFunction<void (UMaterialInstanceDynamic * DynamicMaterial)> & SetParameterFunction,const TFunction<const TArray<int32> & (const FMaterialParameterCache * ParameterCache)> & GetMaterialIndicesFromCacheFunction)
```

AST · строки 520–619

```
524 Объявляет — bool bDynamicSlotOverlayMaterialCreated = false;
526 Объявляет — TArray<TObjectPtr<UMaterialInterface>> RetrievedMaterialSlotsOverlayMaterials;
527 Вызывает GetMaterialSlotsOverlayMaterial(RetrievedMaterialSlotsOverlayMaterials)
528 Вызывает MaterialSlotsOverlayMaterial.SetNum(RetrievedMaterialSlotsOverlayMaterials.Num())
530 Объявляет — auto CreateMaterialInstanceDynamic = [this](UMaterialInterface* MaterialInterface, int32 MaterialIndex) { return CreateAndSetMaterialInstanceDynamic(MaterialIndex); };
535 Объявляет — auto CreateMaterialSlotsOverlayMaterialInstanceDynamic = [this, &bDynamicSlotOverlayMaterialCreated](UMaterialInterface* MaterialInterface, int32 MaterialIndex) { bDynamicSlotOverlayMaterialCreated = true; UMaterialInstanceDynamic* DynamicMaterial = UMaterialInstanceDynamic::Create(MaterialInterface, this); MaterialSlotsOverlayMaterial[MaterialIndex] = DynamicMaterial; return DynamicMaterial; };
545 Если (!bEnableMaterialParameterCaching)
547   Объявляет — auto SetParameterValueOnMaterials_Internal = [&SetParameterFunction] (const TArray<UMaterialInterface*>& MaterialInterfaces , const TFunction<UMaterialInstanceDynamic*(UMaterialInterface* MaterialInterface, int32 MaterialIndex)>& CreateDynamicMaterialInstanceFunction ) { for (int32 MaterialIndex = 0; MaterialIndex < MaterialInterfaces.Num(); ++MaterialIndex) { UMaterialInterface* MaterialInterface = MaterialInterfaces[MaterialIndex]; if (MaterialInterface) { UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(MaterialInterface); if (!DynamicMaterial) { DynamicMaterial = CreateDynamicMaterialInstanceFunction(MaterialInterface, MaterialIndex); } SetParameterFunction(DynamicMaterial); } } };
567   Вызывает SetParameterValueOnMaterials_Internal(GetMaterials(), CreateMaterialInstanceDynamic)
568   Вызывает SetParameterValueOnMaterials_Internal(RetrievedMaterialSlotsOverlayMaterials, CreateMaterialSlotsOverlayMaterialInstanceDynamic)
570 Иначе
572   Если (bCachedMaterialParameterIndicesAreDirty)
574     Вызывает CacheMaterialParameterNameIndices()
577   Объявляет — auto GetMaterialAtIndex = [this](int32 MaterialIndex) { return GetMaterial(MaterialIndex); };
578   Объявляет — auto GetMaterialSlotOverlayMaterialAtIndex = [RetrievedMaterialSlotsOverlayMaterials](int32 MaterialIndex) { return RetrievedMaterialSlotsOverlayMaterials[MaterialIndex]; };
580   Объявляет — auto SetParameterValueOnMaterials_Internal = [&SetParameterFunction, &GetMaterialIndicesFromCacheFunction, ParameterName, this] (FMaterialParameterCache* ParameterCache , const TFunction<UMaterialInterface*(int32 MaterialIndex)>& GetMaterialFunction , const TFunction<UMaterialInstanceDynamic* (UMaterialInterface* MaterialInterface, int32 MaterialIndex)>& CreateDynamicMaterialInstanceFunction ) { if (ParameterCache != nullptr) { const TArray<int32>& MaterialIndices = GetMaterialIndicesFromCacheFunction(ParameterCache); // Loop over all the material indices and update set the parameter value on the corresponding materials for (int32 MaterialIndex : MaterialIndices) { UMaterialInterface* MaterialInterface = GetMaterialFunction(MaterialIndex); if (MaterialInterface) { UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(MaterialInterface); if (!DynamicMaterial) { DynamicMaterial = CreateDynamicMaterialInstanceFunction(MaterialInterface, MaterialIndex); } SetParameterFunction(DynamicMaterial); } } } else { UE_LOGF(LogMaterialParameter, Log, "%ls material parameter hasn't found on the component %ls", *ParameterName.ToString(), *GetPathName()); } };
610   Вызывает SetParameterValueOnMaterials_Internal(MaterialParameterCache.Find(ParameterName), GetMaterialAtIndex, CreateMaterialInstanceDynamic)
611   Вызывает SetParameterValueOnMaterials_Internal(MaterialSlotsOverlayMaterialParameterCache.Find(ParameterName), GetMaterialSlotOverlayMaterialAtIndex, CreateMaterialSlotsOverlayMaterialInstanceDynamic)
614 Если (bDynamicSlotOverlayMaterialCreated)
616   Вызывает PrecachePSOs()
617   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321342"></a>

## UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0102

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 531 · function

```
UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0102(UMaterialInterface* MaterialInterface, int32 MaterialIndex)
```

Лямбда AST · строки 531–533

```
530 Захват лямбды — [this]
532 Возвращает CreateAndSetMaterialInstanceDynamic(MaterialIndex)
```

<a id="sym-1321343"></a>

## UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0202

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 536 · function

```
UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0202(UMaterialInterface* MaterialInterface, int32 MaterialIndex)
```

Лямбда AST · строки 536–543

```
535 Захват лямбды — [this, &bDynamicSlotOverlayMaterialCreated]
537 Записывает в bDynamicSlotOverlayMaterialCreated значение true
539 Объявляет — UMaterialInstanceDynamic* DynamicMaterial = UMaterialInstanceDynamic::Create(MaterialInterface, this);
540 Записывает в MaterialSlotsOverlayMaterial[MaterialIndex] значение DynamicMaterial
542 Возвращает DynamicMaterial
```

<a id="sym-1321344"></a>

## UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0302

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 551 · function

```
UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0302(const TArray<UMaterialInterface*>& MaterialInterfaces , const TFunction<UMaterialInstanceDynamic*(UMaterialInterface* MaterialInterface, int32 MaterialIndex)>& CreateDynamicMaterialInstanceFunction )
```

Лямбда AST · строки 551–565

```
547 Захват лямбды — [&SetParameterFunction]
552 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialInterfaces.Num(); ++MaterialIndex)
554   Объявляет — UMaterialInterface* MaterialInterface = MaterialInterfaces[MaterialIndex];
555   Если (MaterialInterface)
557     Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(MaterialInterface);
558     Если (!DynamicMaterial)
560       Записывает в DynamicMaterial значение CreateDynamicMaterialInstanceFunction(MaterialInterface, MaterialIndex)
562     Вызывает SetParameterFunction(DynamicMaterial)
```

<a id="sym-1321345"></a>

## UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0402

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 577 · function

```
UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0402(int32 MaterialIndex)
```

Лямбда AST · строки 577–577

```
577 Захват лямбды — [this]
577 Возвращает GetMaterial(MaterialIndex)
```

<a id="sym-1321346"></a>

## UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0502

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 578 · function

```
UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0502(int32 MaterialIndex)
```

Лямбда AST · строки 578–578

```
578 Захват лямбды — [RetrievedMaterialSlotsOverlayMaterials]
578 Возвращает RetrievedMaterialSlotsOverlayMaterials[MaterialIndex]
```

<a id="sym-1321347"></a>

## UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0602

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 585 · function

```
UMeshComponent::SetParameterValueOnMaterials::__anonc6fc9aad0602(FMaterialParameterCache* ParameterCache , const TFunction<UMaterialInterface*(int32 MaterialIndex)>& GetMaterialFunction , const TFunction<UMaterialInstanceDynamic* (UMaterialInterface* MaterialInterface, int32 MaterialIndex)>& CreateDynamicMaterialInstanceFunction )
```

Лямбда AST · строки 585–608

```
580 Захват лямбды — [&SetParameterFunction, &GetMaterialIndicesFromCacheFunction, ParameterName, this]
586 Если (ParameterCache != nullptr)
588   Объявляет — const TArray<int32>& MaterialIndices = GetMaterialIndicesFromCacheFunction(ParameterCache);
590   Перебор — for (int32 MaterialIndex : MaterialIndices)
592     Объявляет — UMaterialInterface* MaterialInterface = GetMaterialFunction(MaterialIndex);
593     Если (MaterialInterface)
595       Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(MaterialInterface);
596       Если (!DynamicMaterial)
598         Записывает в DynamicMaterial значение CreateDynamicMaterialInstanceFunction(MaterialInterface, MaterialIndex)
600       Вызывает SetParameterFunction(DynamicMaterial)
604 Иначе
606   Вызывает UE_LOGF(LogMaterialParameter, Log, "%ls material parameter hasn't found on the component %ls", *ParameterName.ToString(), *GetPathName())
```

<a id="sym-1321348"></a>

## UMeshComponent::SetScalarParameterValueOnMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 621 · function

```
void UMeshComponent::SetScalarParameterValueOnMaterials(const FName ParameterName,const float ParameterValue)
```

AST · строки 621–626

```
623 Вызывает SetParameterValueOnMaterials(ParameterName , [ParameterName, ParameterValue](UMaterialInstanceDynamic* DynamicMaterial) { DynamicMaterial->SetScalarParameterValue(ParameterName, ParameterValue); } , [](const FMaterialParameterCache* ParameterCache) -> const TArray<int32>& { return ParameterCache->ScalarParameterMaterialIndices; })
```

<a id="sym-1321349"></a>

## UMeshComponent::SetScalarParameterValueOnMaterials::__anonc6fc9aad0702

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 624 · function

```
UMeshComponent::SetScalarParameterValueOnMaterials::__anonc6fc9aad0702(UMaterialInstanceDynamic* DynamicMaterial)
```

Лямбда AST · строки 624–624

```
624 Захват лямбды — [ParameterName, ParameterValue]
624 Вызывает DynamicMaterial->SetScalarParameterValue(ParameterName, ParameterValue)
```

<a id="sym-1321350"></a>

## UMeshComponent::SetScalarParameterValueOnMaterials::__anonc6fc9aad0802

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 625 · function

```
const TArray<int32> & UMeshComponent::SetScalarParameterValueOnMaterials::__anonc6fc9aad0802(const FMaterialParameterCache* ParameterCache)
```

Лямбда AST · строки 625–625

```
625 Захват лямбды — []
625 Возвращает ParameterCache->ScalarParameterMaterialIndices
```

<a id="sym-1321351"></a>

## UMeshComponent::SetVectorParameterValueOnMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 628 · function

```
void UMeshComponent::SetVectorParameterValueOnMaterials(const FName ParameterName,const FVector ParameterValue)
```

AST · строки 628–631

```
630 Вызывает SetColorParameterValueOnMaterials(ParameterName, FLinearColor(ParameterValue))
```

<a id="sym-1321352"></a>

## UMeshComponent::SetColorParameterValueOnMaterials

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 633 · function

```
void UMeshComponent::SetColorParameterValueOnMaterials(const FName ParameterName,const FLinearColor ParameterValue)
```

AST · строки 633–638

```
635 Вызывает SetParameterValueOnMaterials(ParameterName , [ParameterName, ParameterValue](UMaterialInstanceDynamic* DynamicMaterial) { DynamicMaterial->SetVectorParameterValue(ParameterName, ParameterValue); } , [](const FMaterialParameterCache* ParameterCache) -> const TArray<int32>& { return ParameterCache->VectorParameterMaterialIndices; })
```

<a id="sym-1321353"></a>

## UMeshComponent::SetColorParameterValueOnMaterials::__anonc6fc9aad0902

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 636 · function

```
UMeshComponent::SetColorParameterValueOnMaterials::__anonc6fc9aad0902(UMaterialInstanceDynamic* DynamicMaterial)
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — [ParameterName, ParameterValue]
636 Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, ParameterValue)
```

<a id="sym-1321354"></a>

## UMeshComponent::SetColorParameterValueOnMaterials::__anonc6fc9aad0a02

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 637 · function

```
const TArray<int32> & UMeshComponent::SetColorParameterValueOnMaterials::__anonc6fc9aad0a02(const FMaterialParameterCache* ParameterCache)
```

Лямбда AST · строки 637–637

```
637 Захват лямбды — []
637 Возвращает ParameterCache->VectorParameterMaterialIndices
```

<a id="sym-1321355"></a>

## UMeshComponent::MarkCachedMaterialParameterNameIndicesDirty

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 640 · function

```
void UMeshComponent::MarkCachedMaterialParameterNameIndicesDirty()
```

Выполняет присваивание bCachedMaterialParameterIndicesAreDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 640–644

```
643 Записывает в bCachedMaterialParameterIndicesAreDirty значение true
```

<a id="sym-1321356"></a>

## UMeshComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 646 · function

```
void UMeshComponent::BeginDestroy()
```

AST · строки 646–654

```
648 Цикл — for (int32 MatIndex = 0; MatIndex < OverrideMaterials.Num(); MatIndex++)
650   Записывает в OverrideMaterials[MatIndex] значение nullptr
653 Вызывает Super::BeginDestroy()
```

<a id="sym-1321357"></a>

## UMeshComponent::CacheMaterialParameterNameIndices

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 656 · function

```
void UMeshComponent::CacheMaterialParameterNameIndices()
```

AST · строки 656–724

```
658 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CacheMaterialParameterNameIndices)
659 Если (!bEnableMaterialParameterCaching)
661   Завершает вызов без значения
665 Объявляет — const UWorld* World = GetWorld();
667 Объявляет — const bool bHasMaterialResource = (World && World->WorldType != EWorldType::Inactive);
669 Объявляет — auto CacheMaterialParameterNameIndices_Internal = [bHasMaterialResource](const TArray<UMaterialInterface*>& MaterialInterfacesToCache, TSortedMap<FName, FMaterialParameterCache, FDefaultAllocator, FNameFastLess>& MaterialParameterCacheToUpdate) { // Clean up possible previous data MaterialParameterCacheToUpdate.Reset(); int32 MaterialIndex = 0; for (UMaterialInterface* MaterialInterface : MaterialInterfacesToCache) { if (MaterialInterface) { TArray<FMaterialParameterInfo> OutParameterInfo; TArray<FGuid> OutParameterIds; // Retrieve all scalar parameter names from the material MaterialInterface->GetAllScalarParameterInfo(OutParameterInfo, OutParameterIds); for (FMaterialParameterInfo& ParameterInfo : OutParameterInfo) { // Add or retrieve entry for this parameter name FMaterialParameterCache& ParameterCache = MaterialParameterCacheToUpdate.FindOrAdd(ParameterInfo.Name); // Add the corresponding material index ParameterCache.ScalarParameterMaterialIndices.Add(MaterialIndex); // GetScalarParameterDefault() expects to use a FMaterialResource, which means the world has to be rendering if (bHasMaterialResource) { // store the default value MaterialInterface->GetScalarParameterDefaultValue(ParameterInfo, ParameterCache.ScalarParameterDefaultValue); } } // Empty parameter names and ids OutParameterInfo.Reset(); OutParameterIds.Reset(); // Retrieve all vector parameter names from the material MaterialInterface->GetAllVectorParameterInfo(OutParameterInfo, OutParameterIds); for (FMaterialParameterInfo& ParameterInfo : OutParameterInfo) { // Add or retrieve entry for this parameter name FMaterialParameterCache& ParameterCache = MaterialParameterCacheToUpdate.FindOrAdd(ParameterInfo.Name); // Add the corresponding material index ParameterCache.VectorParameterMaterialIndices.Add(MaterialIndex); } } ++MaterialIndex; } };
717 Вызывает CacheMaterialParameterNameIndices_Internal(GetMaterials(), MaterialParameterCache)
719 Объявляет — TArray<TObjectPtr<UMaterialInterface>> RetrievedMaterialSlotsOverlayMaterials;
720 Вызывает GetMaterialSlotsOverlayMaterial(RetrievedMaterialSlotsOverlayMaterials)
721 Вызывает CacheMaterialParameterNameIndices_Internal(RetrievedMaterialSlotsOverlayMaterials, MaterialSlotsOverlayMaterialParameterCache)
723 Записывает в bCachedMaterialParameterIndicesAreDirty значение false
```

<a id="sym-1321358"></a>

## UMeshComponent::CacheMaterialParameterNameIndices::__anonc6fc9aad0b02

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 670 · function

```
UMeshComponent::CacheMaterialParameterNameIndices::__anonc6fc9aad0b02(const TArray<UMaterialInterface*>& MaterialInterfacesToCache, TSortedMap<FName, FMaterialParameterCache, FDefaultAllocator, FNameFastLess>& MaterialParameterCacheToUpdate)
```

Лямбда AST · строки 670–715

```
669 Захват лямбды — [bHasMaterialResource]
672 Вызывает MaterialParameterCacheToUpdate.Reset()
674 Объявляет — int32 MaterialIndex = 0;
675 Перебор — for (UMaterialInterface* MaterialInterface : MaterialInterfacesToCache)
677   Если (MaterialInterface)
679     Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
680     Объявляет — TArray<FGuid> OutParameterIds;
683     Вызывает MaterialInterface->GetAllScalarParameterInfo(OutParameterInfo, OutParameterIds)
684     Перебор — for (FMaterialParameterInfo& ParameterInfo : OutParameterInfo)
687       Объявляет — FMaterialParameterCache& ParameterCache = MaterialParameterCacheToUpdate.FindOrAdd(ParameterInfo.Name);
689       Вызывает ParameterCache.ScalarParameterMaterialIndices.Add(MaterialIndex)
692       Если (bHasMaterialResource)
695         Вызывает MaterialInterface->GetScalarParameterDefaultValue(ParameterInfo, ParameterCache.ScalarParameterDefaultValue)
700     Вызывает OutParameterInfo.Reset()
701     Вызывает OutParameterIds.Reset()
704     Вызывает MaterialInterface->GetAllVectorParameterInfo(OutParameterInfo, OutParameterIds)
705     Перебор — for (FMaterialParameterInfo& ParameterInfo : OutParameterInfo)
708       Объявляет — FMaterialParameterCache& ParameterCache = MaterialParameterCacheToUpdate.FindOrAdd(ParameterInfo.Name);
710       Вызывает ParameterCache.VectorParameterMaterialIndices.Add(MaterialIndex)
713   Операция — ++MaterialIndex
```

<a id="sym-1321359"></a>

## UMeshComponent::GetStreamingTextureInfoInner

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 726 · function

```
void UMeshComponent::GetStreamingTextureInfoInner(FStreamingTextureLevelContext & LevelContext,const TArray<FStreamingTextureBuildInfo> * PreBuiltData,float ComponentScaling,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures) const
```

AST · строки 726–744

```
728 Если (CanSkipGetTextureStreamingRenderAssetInfo())
730   Завершает вызов без значения
733 Вызывает LevelContext.BindBuildData(PreBuiltData)
735 Объявляет — const int32 NumMaterials = GetNumMaterials();
736 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
738   Объявляет — FPrimitiveMaterialInfo MaterialData;
739   Если (GetMaterialStreamingData(MaterialIndex, MaterialData))
741     Вызывает LevelContext.ProcessMaterial(Bounds, MaterialData, ComponentScaling, OutStreamingTextures, bIsValidTextureStreamingBuiltData)
```

<a id="sym-1321360"></a>

## UMeshComponent::GetWireframeColorForSceneProxy

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 746 · function

```
FColor UMeshComponent::GetWireframeColorForSceneProxy() const
```

AST · строки 746–767

```
748 Если (Mobility == EComponentMobility::Static)
750   Возвращает FColor(0, 255, 255, 255)
752 Иначе
752   Если (Mobility == EComponentMobility::Stationary)
754     Возвращает FColor(128, 128, 255, 255)
756   Иначе
758     Если (BodyInstance.bSimulatePhysics)
760       Возвращает FColor(0, 255, 128, 255)
762     Иначе
764       Возвращает FColor(255, 0, 255, 255)
```

<a id="sym-1321361"></a>

## UMeshComponent::LogMaterialsAndTextures

Source/Runtime/Engine/Private/Components/MeshComponent.cpp, строка 771 · function

```
void UMeshComponent::LogMaterialsAndTextures(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 771–810

```
773 Вызывает Ar.Logf(TEXT("%s%s:"), FCString::Tab(Indent), *GetClass()->GetName())
775 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < OverrideMaterials.Num(); ++MaterialIndex)
777   Вызывает Ar.Logf(TEXT("%s[Material Override: %d]"), FCString::Tab(Indent + 1), MaterialIndex)
778   Объявляет — const UMaterialInterface* MaterialInterface = OverrideMaterials[MaterialIndex];
779   Если (MaterialInterface)
781     Вызывает MaterialInterface->LogMaterialsAndTextures(Ar, Indent + 2)
783   Иначе
785     Вызывает Ar.Logf(TEXT("%snullptr"), FCString::Tab(Indent + 2), MaterialIndex)
790 Объявляет — TArray<TObjectPtr<class UMaterialInterface>> OverrideMaterialsBackup;
791 Вызывает Swap(OverrideMaterialsBackup, const_cast<UMeshComponent*>(this)->OverrideMaterials)
793 Объявляет — TArray<UMaterialInterface*> MaterialInterfaces = GetMaterials();
794 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialInterfaces.Num(); ++MaterialIndex)
796   Вызывает Ar.Logf(TEXT("%s[Mesh Material: %d]"), FCString::Tab(Indent + 1), MaterialIndex)
797   Объявляет — const UMaterialInterface* MaterialInterface = MaterialInterfaces[MaterialIndex];
798   Если (MaterialInterface)
800     Вызывает MaterialInterface->LogMaterialsAndTextures(Ar, Indent + 2)
802   Иначе
804     Вызывает Ar.Logf(TEXT("%snullptr"), FCString::Tab(Indent + 2), MaterialIndex)
809 Вызывает Swap(OverrideMaterialsBackup, const_cast<UMeshComponent*>(this)->OverrideMaterials)
```

<a id="sym-1321362"></a>

## FModelElement::FModelElement

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 25 · function

```
FModelElement::FModelElement(UModelComponent * InComponent,UMaterialInterface * InMaterial)
```

AST · строки 25–37

```
25 Инициализирует — : Component(InComponent), Material(InMaterial), LegacyMapBuildData(NULL), IndexBuffer(NULL), FirstIndex(0), NumTriangles(0), MinVertexIndex(0), MaxVertexIndex(0), BoundingBox(ForceInitToZero)
36 Записывает в MapBuildDataId значение FGuid::NewGuid()
```

<a id="sym-1321363"></a>

## FModelElement::FModelElement

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 39 · function

```
FModelElement::FModelElement()
```

AST · строки 39–50

```
39 Инициализирует — : Component(nullptr), Material(nullptr), LegacyMapBuildData(NULL), IndexBuffer(NULL), FirstIndex(0), NumTriangles(0), MinVertexIndex(0), MaxVertexIndex(0), BoundingBox(ForceInitToZero)
49 Пустое тело функции.
```

<a id="sym-1321364"></a>

## FModelElement::~FModelElement

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 52 · function

```
FModelElement::~FModelElement()
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-1321365"></a>

## FModelElement::GetMeshMapBuildData

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 55 · function

```
const FMeshMapBuildData * FModelElement::GetMeshMapBuildData() const
```

AST · строки 55–69

```
57 Вызывает check(Component)
58 Объявляет — ULevel* OwnerLevel = Cast<ULevel>(Component->GetModel()->GetOuter());
60 Если (OwnerLevel && OwnerLevel->OwningWorld)
62   Если (UMapBuildDataRegistry* MapBuildData = UMapBuildDataRegistry::Get(OwnerLevel, OwnerLevel->OwningWorld))
64     Возвращает MapBuildData->GetMeshBuildData(MapBuildDataId)
68 Возвращает NULL
```

<a id="sym-1321366"></a>

## operator <<

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 74 · function

```
FArchive & operator <<(FArchive & Ar,FModelElement & Element)
```

Границы Ctags · строки 74–100

```
76 Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MapBuildDataSeparatePackage)
78   Записывает в Element.LegacyMapBuildData значение new FMeshMapBuildData()
79   Операция — Ar << Element.LegacyMapBuildData->LightMap
80   Операция — Ar << Element.LegacyMapBuildData->ShadowMap
83 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::FixedBSPLightmaps)
85   Операция — Ar << Element.MapBuildDataId
87 Иначе
87   Если (Ar.IsLoading())
89     Записывает в Element.MapBuildDataId значение FGuid::NewGuid()
92 Операция — Ar << (UObject*&)Element.Component << (UObject*&)Element.Material << Element.Nodes
94 Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MapBuildDataSeparatePackage)
96   Операция — Ar << Element.LegacyMapBuildData->IrrelevantLights
99 Возвращает Ar
```

<a id="sym-1321367"></a>

## UModelComponent::UModelComponent

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 102 · function

```
UModelComponent::UModelComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 102–111

```
103 Инициализирует — : Super(ObjectInitializer)
105 Записывает в CastShadow значение true
106 Записывает в bUseAsOccluder значение true
107 Записывает в Mobility значение EComponentMobility::Static
108 Вызывает SetGenerateOverlapEvents(false)
110 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
```

<a id="sym-1321368"></a>

## UModelComponent::InitializeModelComponent

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 114 · function

```
void UModelComponent::InitializeModelComponent(UModel * InModel,uint16 InComponentIndex,uint32 MaskedSurfaceFlags,const TArray<uint16> & InNodes)
```

AST · строки 114–129

```
116 Записывает в Model значение InModel
117 Записывает в ComponentIndex значение InComponentIndex
118 Записывает в Nodes значение InNodes
121 Вызывает SetFlags(RF_Transactional)
123 Записывает в CastShadow значение true
124 Записывает в bUseAsOccluder значение true
125 Записывает в Mobility значение EComponentMobility::Static
126 Вызывает SetGenerateOverlapEvents(false)
128 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
```

<a id="sym-1321369"></a>

## UModelComponent::AddReferencedObjects

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 133 · function

```
void UModelComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 133–144

```
135 Объявляет — UModelComponent* This = CastChecked<UModelComponent>(InThis);
136 Вызывает Collector.AddReferencedObject( This->Model, This )
137 Цикл — for( int32 ElementIndex=0; ElementIndex < This->Elements.Num(); ElementIndex++ )
139   Объявляет — FModelElement& Element = This->Elements[ElementIndex];
140   Вызывает Collector.AddReferencedObject( Element.Component, This )
141   Вызывает Collector.AddReferencedObject( Element.Material, This )
143 Вызывает Super::AddReferencedObjects( This, Collector )
```

<a id="sym-1321370"></a>

## UModelComponent::CommitSurfaces

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 146 · function

```
void UModelComponent::CommitSurfaces()
```

AST · строки 146–217

```
148 Объявляет — TArray<int32> InvalidElements;
151 Объявляет — TMap<uint16,FModelElement*> InvalidNodes;
152 Цикл — for(int32 ElementIndex = 0;ElementIndex < Elements.Num();ElementIndex++)
154   Объявляет — FModelElement& Element = Elements[ElementIndex];
155   Объявляет — TArray<uint16> NewNodes;
156   Цикл — for(int32 NodeIndex = 0;NodeIndex < Element.Nodes.Num();NodeIndex++)
158     Объявляет — FBspNode& Node = Model->Nodes[Element.Nodes[NodeIndex]];
159     Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
160     Если (Surf.Material != Element.Material)
163       Вызывает InvalidNodes.Add(Element.Nodes[NodeIndex],&Element)
166       Вызывает InvalidElements.AddUnique(ElementIndex)
168     Иначе
170       Вызывает NewNodes.Add(Element.Nodes[NodeIndex])
173   Записывает в Element.Nodes значение NewNodes
177 Цикл — for(TMap<uint16,FModelElement*>::TConstIterator It(InvalidNodes);It;++It)
179   Объявляет — FBspNode& Node = Model->Nodes[It.Key()];
180   Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
181   Объявляет — FModelElement* OldElement = It.Value();
184   Объявляет — FModelElement* NewElement = NULL;
185   Цикл — for(int32 ElementIndex = 0;ElementIndex < Elements.Num();ElementIndex++)
187     Объявляет — FModelElement& Element = Elements[ElementIndex];
188     Если (Element.Material != Surf.Material)
189       Переходит к следующей итерации — continue;
190     Если (Element.MapBuildDataId != OldElement->MapBuildDataId)
191       Переходит к следующей итерации — continue;
193     Записывает в NewElement значение &Element
197   Если (!NewElement)
199     Записывает в NewElement значение new FModelElement(this,Surf.Material)
200     Вызывает Elements.Add(NewElement)
201     Записывает в NewElement->MapBuildDataId значение OldElement->MapBuildDataId
204   Вызывает NewElement->Nodes.Add(It.Key())
205   Вызывает InvalidElements.AddUnique(Elements.Num() - 1)
209 Вызывает BuildRenderData()
211 Вызывает ShrinkElements()
213 Ветка препроцессора — #if WITH_EDITOR
215   Вызывает InvalidateCollisionData()
```

<a id="sym-1321371"></a>

## UModelComponent::ShrinkElements

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 219 · function

```
void UModelComponent::ShrinkElements()
```

AST · строки 219–231

```
222 Цикл — for(int32 ElementIndex = 0;ElementIndex < Elements.Num();ElementIndex++)
224   Объявляет — FModelElement& Element = Elements[ElementIndex];
225   Если (!Element.Nodes.Num())
228     Вызывает Elements.RemoveAt(ElementIndex--)
```

<a id="sym-1321372"></a>

## UModelComponent::Serialize

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 233 · function

```
void UModelComponent::Serialize(FArchive & Ar)
```

AST · строки 233–273

```
235 Вызывает Super::Serialize(Ar)
237 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
239 Операция — Ar << Model
241 Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_REMOVE_ZONES_FROM_MODEL)
243   Объявляет — int32 DummyZoneIndex;
244   Операция — Ar << DummyZoneIndex << Elements
246 Иначе
248   Операция — Ar << Elements
251 Если (Ar.IsLoading() && Elements.Num() > 0)
253   Объявляет — FMeshMapBuildLegacyData LegacyComponentData;
255   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
257     Объявляет — FModelElement& Element = Elements[ElementIndex];
259     Если (Element.LegacyMapBuildData)
261       Вызывает LegacyComponentData.Data.Emplace(Element.MapBuildDataId, Element.LegacyMapBuildData)
262       Записывает в Element.LegacyMapBuildData значение NULL
266   Если (LegacyComponentData.Data.Num() > 0)
268     Вызывает GComponentsWithLegacyLightmaps.AddAnnotation(this, MoveTemp(LegacyComponentData))
272 Операция — Ar << ComponentIndex << Nodes
```

<a id="sym-1321373"></a>

## UModelComponent::PostLoad

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 275 · function

```
void UModelComponent::PostLoad()
```

AST · строки 275–304

```
277 Вызывает Super::PostLoad()
280 Вызывает SetFlags( RF_Transactional )
283 Вызывает check(Model)
284 Вызывает Model->ConditionalPostLoad()
287 Вызывает BuildRenderData()
290 Если (ModelBodySetup == NULL)
292   Вызывает CreateModelBodySetup()
293   Вызывает check(ModelBodySetup != NULL)
294   Вызывает ModelBodySetup->CreatePhysicsMeshes()
298 Если ((GetLinkerUEVersion() < VER_UE4_NO_MIRROR_BRUSH_MODEL_COLLISION) && (ModelBodySetup != NULL))
300   Записывает в ModelBodySetup->bGenerateMirroredCollision значение false
303 Записывает в ModelBodySetup->bDoubleSidedGeometry значение true
```

<a id="sym-1321374"></a>

## UModelComponent::PostEditUndo

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 307 · function

```
void UModelComponent::PostEditUndo()
```

AST · строки 307–316

```
310 Объявляет — ULevel* Level = GetTypedOuter<ULevel>();
311 Если (ensure(Level))
313   Вызывает Level->InvalidateModelSurface()
315 Вызывает Super::PostEditUndo()
```

<a id="sym-1321375"></a>

## UModelComponent::IsNameStableForNetworking

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 319 · function

```
bool UModelComponent::IsNameStableForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–323

```
322 Возвращает true
```

<a id="sym-1321376"></a>

## UModelComponent::GetUsedMaterials

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 325 · function

```
void UModelComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 325–335

```
327 Цикл — for( int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex )
329   Объявляет — const FModelElement& Element = Elements[ ElementIndex ];
330   Если ( Element.Material )
332     Вызывает OutMaterials.Add( Element.Material )
```

<a id="sym-1321377"></a>

## UModelComponent::GetNumMaterials

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 337 · function

```
int32 UModelComponent::GetNumMaterials() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает Elements.Num()
```

<a id="sym-1321378"></a>

## UModelComponent::GetMaterial

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 343 · function

```
UMaterialInterface * UModelComponent::GetMaterial(int32 MaterialIndex) const
```

AST · строки 343–353

```
345 Объявляет — UMaterialInterface* Material = nullptr;
347 Если (Elements.IsValidIndex(MaterialIndex))
349   Возвращает Elements[MaterialIndex].Material
352 Возвращает Material
```

<a id="sym-1321379"></a>

## UModelComponent::GetMaterialFromCollisionFaceIndex

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 355 · function

```
UMaterialInterface * UModelComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

AST · строки 355–380

```
357 Объявляет — UMaterialInterface* Result = nullptr;
358 Записывает в SectionIndex значение 0
360 Если (FaceIndex >= 0)
363   Объявляет — int32 TotalFaceCount = 0;
364   Цикл — for (int32 ElementIdx = 0; ElementIdx < Elements.Num(); ElementIdx++)
366     Объявляет — const FModelElement& Element = Elements[ElementIdx];
367     Обновляет TotalFaceCount операцией += с Element.NumTriangles
369     Если (FaceIndex < TotalFaceCount)
372       Записывает в Result значение Element.Material
373       Записывает в SectionIndex значение ElementIdx
374       Выходит из ближайшего цикла или switch — break;
379 Возвращает Result
```

<a id="sym-1321380"></a>

## UModelComponent::IsPrecomputedLightingValid

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 382 · function

```
bool UModelComponent::IsPrecomputedLightingValid() const
```

AST · строки 382–395

```
384 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
386   Объявляет — const FModelElement& Element = Elements[ElementIndex];
388   Если (Element.GetMeshMapBuildData() != NULL)
390     Возвращает true
394 Возвращает false
```

<a id="sym-1321381"></a>

## UModelComponent::SelectAllSurfaces

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 398 · function

```
void UModelComponent::SelectAllSurfaces()
```

AST · строки 398–408

```
400 Вызывает check(Model)
401 Цикл — for( int32 NodeIndex=0; NodeIndex<Nodes.Num(); NodeIndex++ )
403   Объявляет — FBspNode& Node = Model->Nodes[Nodes[NodeIndex]];
404   Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
405   Вызывает Model->ModifySurf( Node.iSurf, 0 )
406   Обновляет Surf.PolyFlags операцией |= с PF_Selected
```

<a id="sym-1321382"></a>

## UModelComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 411 · function

```
void UModelComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 411–478

```
413 Если ( Model )
416   Объявляет — TMultiMap<int32,int32> SurfToNodeMap;
417   Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
419     Объявляет — const FBspNode& Node = Model->Nodes[Nodes[NodeIndex]];
420     Вызывает SurfToNodeMap.Add(Node.iSurf,Nodes[NodeIndex])
423   Объявляет — TArray<int32> SurfaceNodes;
424   Объявляет — TArray<FVector> SurfaceVertices;
425   Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < Model->Surfs.Num();SurfaceIndex++)
428     Вызывает SurfaceNodes.Reset()
429     Вызывает SurfToNodeMap.MultiFind(SurfaceIndex,SurfaceNodes)
430     Если (SurfaceNodes.Num())
432       Объявляет — const FBspSurf& Surf = Model->Surfs[SurfaceIndex];
435       Вызывает SurfaceVertices.Reset()
436       Цикл — for(int32 NodeIndex = 0;NodeIndex < SurfaceNodes.Num();NodeIndex++)
438         Объявляет — const FBspNode& Node = Model->Nodes[SurfaceNodes[NodeIndex]];
439         Цикл — for(int32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
441           Объявляет — const FVector WorldVertex = GetComponentTransform().TransformPosition((FVector)Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex]);
442           Вызывает SurfaceVertices.Add(WorldVertex)
445       Объявляет — const FSphere SurfaceBoundingSphere(SurfaceVertices.GetData(),SurfaceVertices.Num());
448       Объявляет — const float BspTexelsPerNormalizedTexel = UModel::GetGlobalBSPTexelScale();
449       Объявляет — const float WorldUnitsPerBspTexel = FMath::Max( Model->Vectors[Surf.vTextureU].Size(), Model->Vectors[Surf.vTextureV].Size() );
450       Объявляет — const float TexelFactor = BspTexelsPerNormalizedTexel / WorldUnitsPerBspTexel;
453       Объявляет — UMaterialInterface* Material = Surf.Material;
454       Если (!Material)
456         Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
460       Объявляет — TArray<UTexture*> Textures;
462       Вызывает Material->GetUsedTextures(Textures, GetCurrentMaterialQualityLevelChecked())
465       Цикл — for(int32 TextureIndex = 0;TextureIndex < Textures.Num();TextureIndex++)
467         Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Textures[TextureIndex]);
468         Если (!Texture2D)
468           Переходит к следующей итерации — continue;
470         Объявляет — FStreamingRenderAssetPrimitiveInfo& StreamingTexture = *new(OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo;
471         Записывает в StreamingTexture.Bounds значение SurfaceBoundingSphere
472         Записывает в StreamingTexture.TexelFactor значение TexelFactor
473         Записывает в StreamingTexture.RenderAsset значение Texture2D
```

<a id="sym-1321383"></a>

## FNodeGroupKey::FNodeGroupKey

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 488 · function

```
FNodeGroupKey::FNodeGroupKey(FNodeGroup * InNodeGroup,float InLightMapScale,UMaterialInterface * InMaterialInterface)
```

AST · строки 488–492

```
489 Инициализирует — : NodeGroup(InNodeGroup) , LightMapScale(FMath::TruncToInt(InLightMapScale)) , MaterialInterface(InMaterialInterface)
492 Пустое тело функции.
```

<a id="sym-1321384"></a>

## operator ==

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 494 · function

```
bool operator ==(const FNodeGroupKey & A,const FNodeGroupKey & B)
```

AST · строки 494–497

```
496 Возвращает A.NodeGroup == B.NodeGroup && A.LightMapScale == B.LightMapScale && A.MaterialInterface == B.MaterialInterface
```

<a id="sym-1321385"></a>

## GetTypeHash

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 499 · function

```
uint32 GetTypeHash(const FNodeGroupKey & Key)
```

AST · строки 499–502

```
501 Возвращает HashCombine(GetTypeHash(Key.NodeGroup), HashCombine(Key.LightMapScale, GetTypeHash(Key.MaterialInterface)))
```

<a id="sym-1321386"></a>

## UModelComponent::GenerateElements

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 505 · function

```
bool UModelComponent::GenerateElements(bool bBuildRenderData)
```

AST · строки 505–581

```
507 Вызывает Elements.Empty()
508 Если (GIsEditor == false)
510   Объявляет — TMap<UMaterialInterface*,FModelElement*> MaterialToElementMap;
513   Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
515     Объявляет — FBspNode& Node = Model->Nodes[Nodes[NodeIndex]];
516     Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
519     Объявляет — FModelElement* Element = MaterialToElementMap.FindRef(Surf.Material);
520     Если (!Element)
523       Объявляет — FModelElement* NewElement = new FModelElement(this,Surf.Material);
524       Вызывает Elements.Add(NewElement)
525       Записывает в Element значение MaterialToElementMap.Add(Surf.Material, NewElement)
529     Вызывает Element->Nodes.Add(Nodes[NodeIndex])
532 Иначе
535   Объявляет — TArray<FNodeGroup*> NodeGroupForNode;
536   Вызывает NodeGroupForNode.AddZeroed(Model->Nodes.Num())
537   Перебор — for (const auto& NodeGroupPair : Model->NodeGroups)
539     Объявляет — FNodeGroup* NodeGroup = NodeGroupPair.Value;
541     Перебор — for (int32 Node : NodeGroup->Nodes)
543       Вызывает check(NodeGroupForNode[Node] == nullptr)
544       Записывает в NodeGroupForNode[Node] значение NodeGroup
548   Объявляет — TMap<FNodeGroupKey, FModelElement*> NodeGroupToElementMap;
549   Вызывает NodeGroupToElementMap.Empty(Nodes.Num())
552   Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
554     Объявляет — FBspNode& Node = Model->Nodes[Nodes[NodeIndex]];
555     Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
558     Объявляет — FNodeGroup* FoundNodeGroup = NodeGroupForNode[Nodes[NodeIndex]];
560     Объявляет — const FNodeGroupKey NodeGroupKey(FoundNodeGroup, Surf.LightMapScale, Surf.Material);
561     Объявляет — FModelElement** Element = NodeGroupToElementMap.Find(NodeGroupKey);
562     Если (Element == nullptr)
564       Объявляет — FModelElement* NewElement = new FModelElement(this, Surf.Material);
565       Вызывает Elements.Add(NewElement)
566       Записывает в Element значение &NodeGroupToElementMap.Add(NodeGroupKey, NewElement)
568     Вызывает check(Element)
571     Вызывает (*Element)->Nodes.Add(Nodes[NodeIndex])
575 Если (bBuildRenderData == true)
577   Вызывает BuildRenderData()
580 Возвращает true
```

<a id="sym-1321387"></a>

## UModelComponent::CopyElementsFrom

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 584 · function

```
void UModelComponent::CopyElementsFrom(UModelComponent * SrcComponent)
```

AST · строки 584–599

```
586 Вызывает Elements.Empty()
587 Цикл — for (int32 ElementIndex = 0; ElementIndex < SrcComponent->Elements.Num(); ++ElementIndex)
589   Объявляет — FModelElement& SrcElement = SrcComponent->Elements[ElementIndex];
590   Объявляет — FModelElement& DestElement = *new FModelElement(SrcElement);
591   Вызывает Elements.Add(&DestElement)
592   Записывает в DestElement.Component значение this
595 Если (ModelBodySetup && SrcComponent->ModelBodySetup)
597   Записывает в ModelBodySetup->BodySetupGuid значение SrcComponent->ModelBodySetup->BodySetupGuid
```

<a id="sym-1321388"></a>

## UModelComponent::CreateModelBodySetup

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 601 · function

```
void UModelComponent::CreateModelBodySetup()
```

AST · строки 601–613

```
603 Если (ModelBodySetup == NULL)
605   Записывает в ModelBodySetup значение NewObject<UBodySetup>(this)
606   Вызывает check(ModelBodySetup)
607   Записывает в ModelBodySetup->BodySetupGuid значение FGuid::NewGuid()
610 Записывает в ModelBodySetup->CollisionTraceFlag значение CTF_UseComplexAsSimple
611 Записывает в ModelBodySetup->bGenerateMirroredCollision значение false
612 Записывает в ModelBodySetup->bDoubleSidedGeometry значение true
```

<a id="sym-1321389"></a>

## UModelComponent::InvalidateCollisionData

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 616 · function

```
void UModelComponent::InvalidateCollisionData()
```

AST · строки 616–626

```
619 Вызывает CreateModelBodySetup()
620 Вызывает check(ModelBodySetup != NULL)
622 Вызывает UE_LOGF(LogPhysics, Log, "Invalidate ModelComponent: %ls", *GetPathName())
625 Вызывает ModelBodySetup->InvalidatePhysicsData()
```

<a id="sym-1321390"></a>

## UModelComponent::GetTriMeshSizeEstimates

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 629 · function

```
bool UModelComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

AST · строки 629–634

```
631 Вызывает check(Model)
632 Записывает в OutTriMeshEstimates.VerticeCount значение Model->VertexBuffer.Vertices.Num()
633 Возвращает true
```

<a id="sym-1321391"></a>

## UModelComponent::GetPhysicsTriMeshData

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 636 · function

```
bool UModelComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

AST · строки 636–734

```
638 Вызывает check(Model)
639 Объявляет — int32 nBadArea = 0;
640 Объявляет — const float AreaThreshold = UPhysicsSettings::Get()->TriangleMeshTriangleMinAreaThreshold;
643 Объявляет — bool bCopyUVs = UPhysicsSettings::Get()->bSupportUVFromHitResults;
644 Если (bCopyUVs)
646   Вызывает CollisionData->UVs.AddZeroed(1)
649 Объявляет — const int32 NumVerts = Model->VertexBuffer.Vertices.Num();
650 Вызывает CollisionData->Vertices.AddUninitialized(NumVerts)
651 Если (bCopyUVs)
653   Вызывает CollisionData->UVs[0].AddUninitialized(NumVerts)
655 Цикл — for(int32 i=0; i<NumVerts; i++)
657   Записывает в CollisionData->Vertices[i] значение Model->VertexBuffer.Vertices[i].Position
658   Если (bCopyUVs)
660     Записывает в CollisionData->UVs[0][i] значение FVector2D(Model->VertexBuffer.Vertices[i].TexCoord)
664 Цикл — for(int32 ElementIndex = 0;ElementIndex < Elements.Num();ElementIndex++)
666   Объявляет — FModelElement& Element = Elements[ElementIndex];
667   Если (Element.NumTriangles == 0)
670     Переходит к следующей итерации — continue;
673   Объявляет — FRawIndexBuffer16or32* IndexBuffer = Element.IndexBuffer;
674   Если (IndexBuffer == nullptr)
676     Вызывает UE_LOGF(LogPhysics, Warning, "Found NULL index buffer when cooking UModelComponent physics data! Component: %ls, Element: %d, NumTriangles: %d.", *GetPathName(), ElementIndex, Element.NumTriangles)
677     Переходит к следующей итерации — continue;
680   Объявляет — int32 NumIndices = IndexBuffer->Indices.Num();
681   Объявляет — int32 NumVertices = Model->VertexBuffer.Vertices.Num();
683   Если (NumVertices < (int32)Element.MaxVertexIndex)
685     Вызывает UE_LOGF(LogPhysics, Warning, "Found bad vertex buffer when cooking UModelComponent physics data! Component: %ls, Element: %d. Expected Vertex Count: %d, Actual Vertex Count: %d", *GetPathName(), ElementIndex, Element.MaxVertexIndex, NumVertices)
687     Переходит к следующей итерации — continue;
690   Если (NumIndices < (int32)(Element.FirstIndex + Element.NumTriangles * 3 - 1))
692     Вызывает UE_LOGF(LogPhysics, Warning, "Found bad index buffer when cooking UModelComponent physics data! Not enough indices in buffer for Element triangles. Component: %ls, Element: %d, Index Start: %d, Tri Count: %d, Index Count: %d", *GetPathName(), ElementIndex, Element.FirstIndex, Element.NumTriangles, NumIndices)
694     Переходит к следующей итерации — continue;
697   Цикл — for (uint32 TriIdx = 0; TriIdx < Element.NumTriangles; TriIdx++)
699     Объявляет — FTriIndices Triangle;
701     Записывает в Triangle.v0 значение IndexBuffer->Indices[Element.FirstIndex + (TriIdx * 3) + 0]
702     Записывает в Triangle.v1 значение IndexBuffer->Indices[Element.FirstIndex + (TriIdx * 3) + 1]
703     Записывает в Triangle.v2 значение IndexBuffer->Indices[Element.FirstIndex + (TriIdx * 3) + 2]
705     Если (AreaThreshold >= 0.f)
707       Объявляет — const FVector V0 = (FVector)Model->VertexBuffer.Vertices[Triangle.v0].Position;
708       Объявляет — const FVector V1 = (FVector)Model->VertexBuffer.Vertices[Triangle.v1].Position;
709       Объявляет — const FVector V2 = (FVector)Model->VertexBuffer.Vertices[Triangle.v2].Position;
711       Объявляет — const FVector V01 = (V1 - V0);
712       Объявляет — const FVector V02 = (V2 - V0);
713       Объявляет — const FVector Cross = FVector::CrossProduct(V01, V02);
714       Объявляет — const float Area = Cross.Size() * 0.5f;
715       Если (Area <= AreaThreshold)
717         Операция — nBadArea++
718         Переходит к следующей итерации — continue;
722     Вызывает CollisionData->Indices.Add(Triangle)
723     Вызывает CollisionData->MaterialIndices.Add(ElementIndex)
727 Если (nBadArea > 0)
729   Вызывает UE_LOGF(LogPhysics, Log, "Cooking removed %d triangle%ls with area <= %f (%ls)", nBadArea, (nBadArea > 1 ? TEXT("s") : TEXT("")), AreaThreshold, *GetPathName(GetOuter()))
732 Записывает в CollisionData->bFlipNormals значение true
733 Возвращает true
```

<a id="sym-1321392"></a>

## UModelComponent::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Private/Components/ModelComponent.cpp, строка 736 · function

```
bool UModelComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

AST · строки 736–739

```
738 Возвращает (Elements.Num() > 0)
```

<a id="sym-1321393"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMovement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321394"></a>

## UMovementComponent::UMovementComponent

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 25 · function

```
UMovementComponent::UMovementComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–49

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
29 Записывает в PrimaryComponentTick.bCanEverTick значение true
31 Записывает в MoveComponentFlags значение MOVECOMP_NoFlags
33 Записывает в bUpdateOnlyIfRendered значение false
34 Записывает в bAutoUpdateTickRegistration значение true
35 Записывает в bTickBeforeOwner значение true
36 Записывает в bAutoRegisterUpdatedComponent значение true
37 Записывает в bAutoRegisterPhysicsVolumeUpdates значение true
38 Записывает в bComponentShouldUpdatePhysicsVolume значение false
40 Записывает в PlaneConstraintNormal значение FVector::ZeroVector
41 Записывает в PlaneConstraintAxisSetting значение EPlaneConstraintAxisSetting::Custom
42 Записывает в bConstrainToPlane значение false
43 Записывает в bSnapToPlaneAtStart значение false
45 Записывает в bWantsInitializeComponent значение true
46 Записывает в bAutoActivate значение true
47 Записывает в bInOnRegister значение false
48 Записывает в bInInitializeComponent значение false
```

<a id="sym-1321395"></a>

## UMovementComponent::SetUpdatedComponent

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 52 · function

```
void UMovementComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

AST · строки 52–108

```
54 Если (UpdatedComponent && UpdatedComponent != NewUpdatedComponent)
56   Если (bAutoRegisterPhysicsVolumeUpdates)
58     Вызывает UpdatedComponent->SetShouldUpdatePhysicsVolume(false)
59     Если (IsValid(UpdatedComponent))
61       Вызывает UpdatedComponent->SetPhysicsVolume(NULL, true)
64   Вызывает UpdatedComponent->PhysicsVolumeChangedDelegate.RemoveDynamic(this, &UMovementComponent::PhysicsVolumeChanged)
67   Вызывает UpdatedComponent->PrimaryComponentTick.RemovePrerequisite(this, PrimaryComponentTick)
71 Записывает в UpdatedComponent значение IsValid(NewUpdatedComponent) ? NewUpdatedComponent : NULL
72 Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
75 Если (UpdatedComponent)
78   Вызывает UpdatedComponent->PhysicsVolumeChangedDelegate.AddUniqueDynamic(this, &UMovementComponent::PhysicsVolumeChanged)
81   Если (bAutoRegisterPhysicsVolumeUpdates)
83     Вызывает UpdatedComponent->SetShouldUpdatePhysicsVolume(bComponentShouldUpdatePhysicsVolume)
84     Если (bComponentShouldUpdatePhysicsVolume)
86       Если (!bInOnRegister && !bInInitializeComponent)
89         Вызывает UpdatedComponent->UpdatePhysicsVolume(true)
92     Иначе
94       Вызывает UpdatedComponent->SetPhysicsVolume(NULL, true)
99   Вызывает UpdatedComponent->PrimaryComponentTick.AddPrerequisite(this, PrimaryComponentTick)
102 Вызывает UpdateTickRegistration()
104 Если (bSnapToPlaneAtStart)
106   Вызывает SnapUpdatedComponentToPlane()
```

<a id="sym-1321396"></a>

## UMovementComponent::InitializeComponent

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 111 · function

```
void UMovementComponent::InitializeComponent()
```

AST · строки 111–133

```
113 Объявляет — TGuardValue<bool> InInitializeComponentGuard(bInInitializeComponent, true);
114 Вызывает Super::InitializeComponent()
117 Если (bAutoRegisterUpdatedComponent && !IsValid(UpdatedComponent))
120   Если (AActor* MyActor = GetOwner())
122     Если (USceneComponent* NewUpdatedComponent = MyActor->GetRootComponent())
124       Вызывает SetUpdatedComponent(NewUpdatedComponent)
129 Если (bSnapToPlaneAtStart)
131   Вызывает SnapUpdatedComponentToPlane()
```

<a id="sym-1321397"></a>

## UMovementComponent::OnRegister

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 136 · function

```
void UMovementComponent::OnRegister()
```

AST с фрагментами · строки 136–175

```
138 Объявляет — TGuardValue<bool> InOnRegisterGuard(bInOnRegister, true);
140 Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
141 Вызывает Super::OnRegister()
143 Если (PlaneConstraintAxisSetting != EPlaneConstraintAxisSetting::Custom)
145   Вызывает SetPlaneConstraintAxisSetting(PlaneConstraintAxisSetting)
148 Объявляет — const UWorld* MyWorld = GetWorld();
149 Если (MyWorld && (MyWorld->IsGameWorld() #if WITH_EDITOR || MyWorld->bForceUseMovementComponentInNonGameWorld #endif ))
155   Записывает в PlaneConstraintNormal значение PlaneConstraintNormal.GetSafeNormal()
157   Объявляет — USceneComponent* NewUpdatedComponent = UpdatedComponent;
158   Если (!UpdatedComponent && bAutoRegisterUpdatedComponent)
161     Объявляет — AActor* MyActor = GetOwner();
162     Если (MyActor)
164       Записывает в NewUpdatedComponent значение MyActor->GetRootComponent()
168   Вызывает SetUpdatedComponent(NewUpdatedComponent)
171 Ветка препроцессора — #if WITH_EDITOR
173   Записывает в bEditorWarnedStaticMobilityMove значение false
```

<a id="sym-1321398"></a>

## UMovementComponent::RegisterComponentTickFunctions

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 177 · function

```
void UMovementComponent::RegisterComponentTickFunctions(bool bRegister)
```

AST · строки 177–190

```
179 Вызывает Super::RegisterComponentTickFunctions(bRegister)
182 Вызывает UpdateTickRegistration()
185 Объявляет — AActor* Owner = GetOwner();
186 Если (bTickBeforeOwner && bRegister && PrimaryComponentTick.bCanEverTick && Owner && Owner->CanEverTick())
188   Вызывает Owner->PrimaryActorTick.AddPrerequisite(this, PrimaryComponentTick)
```

<a id="sym-1321399"></a>

## UMovementComponent::UpdateTickRegistration

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 192 · function

```
void UMovementComponent::UpdateTickRegistration()
```

AST · строки 192–199

```
194 Если (bAutoUpdateTickRegistration)
196   Объявляет — const bool bHasUpdatedComponent = (UpdatedComponent != NULL);
197   Вызывает SetComponentTickEnabled(bHasUpdatedComponent && bAutoActivate)
```

<a id="sym-1321400"></a>

## UMovementComponent::TickComponent

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 202 · function

```
void UMovementComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 202–211

```
204 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
207 Если (UpdatedComponent != NULL && !IsValid(UpdatedComponent))
209   Вызывает SetUpdatedComponent(NULL)
```

<a id="sym-1321401"></a>

## UMovementComponent::Serialize

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 214 · function

```
void UMovementComponent::Serialize(FArchive & Ar)
```

AST · строки 214–225

```
216 Объявляет — USceneComponent* CurrentUpdatedComponent = UpdatedComponent;
217 Вызывает Super::Serialize(Ar)
219 Если (Ar.IsLoading())
222   Записывает в UpdatedComponent значение CurrentUpdatedComponent
223   Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
```

<a id="sym-1321402"></a>

## UMovementComponent::PostLoad

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 227 · function

```
void UMovementComponent::PostLoad()
```

AST · строки 227–238

```
229 Вызывает Super::PostLoad()
231 Если (PlaneConstraintAxisSetting == EPlaneConstraintAxisSetting::UseGlobalPhysicsSetting)
234   Записывает в PlaneConstraintNormal значение GetPlaneConstraintNormalFromAxisSetting(PlaneConstraintAxisSetting)
237 Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
```

<a id="sym-1321403"></a>

## UMovementComponent::Deactivate

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 241 · function

```
void UMovementComponent::Deactivate()
```

AST · строки 241–248

```
243 Вызывает Super::Deactivate()
244 Если (!IsActive())
246   Вызывает StopMovementImmediately()
```

<a id="sym-1321404"></a>

## UMovementComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 251 · function

```
void UMovementComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 251–267

```
253 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
255 Объявляет — const FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
256 Если (PropertyThatChanged)
258   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UMovementComponent, PlaneConstraintAxisSetting))
260     Записывает в PlaneConstraintNormal значение GetPlaneConstraintNormalFromAxisSetting(PlaneConstraintAxisSetting)
262   Иначе
262     Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UMovementComponent, PlaneConstraintNormal))
264       Записывает в PlaneConstraintAxisSetting значение EPlaneConstraintAxisSetting::Custom
```

<a id="sym-1321405"></a>

## UMovementComponent::PhysicsLockedAxisSettingChanged

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 269 · function

```
void UMovementComponent::PhysicsLockedAxisSettingChanged()
```

AST · строки 269–280

```
272 Цикл — for (TObjectIterator<UMovementComponent> Iter; Iter; ++Iter)
274   Объявляет — UMovementComponent* MovementComponent = *Iter;
275   Если (MovementComponent->PlaneConstraintAxisSetting == EPlaneConstraintAxisSetting::UseGlobalPhysicsSetting)
277     Записывает в MovementComponent->PlaneConstraintNormal значение MovementComponent->GetPlaneConstraintNormalFromAxisSetting(MovementComponent->PlaneConstraintAxisSetting)
```

<a id="sym-1321406"></a>

## UMovementComponent::PhysicsVolumeChanged

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 285 · function

```
void UMovementComponent::PhysicsVolumeChanged(APhysicsVolume * NewVolume)
```

AST · строки 285–288

```
286 Пустое тело функции.
```

<a id="sym-1321407"></a>

## UMovementComponent::GetPhysicsVolume

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 290 · function

```
APhysicsVolume * UMovementComponent::GetPhysicsVolume() const
```

AST · строки 290–298

```
292 Если (UpdatedComponent)
294   Возвращает UpdatedComponent->GetPhysicsVolume()
297 Возвращает GetWorld()->GetDefaultPhysicsVolume()
```

<a id="sym-1321408"></a>

## UMovementComponent::IsInWater

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 300 · function

```
bool UMovementComponent::IsInWater() const
```

AST · строки 300–304

```
302 Объявляет — const APhysicsVolume* PhysVolume = GetPhysicsVolume();
303 Возвращает PhysVolume && PhysVolume->bWaterVolume
```

<a id="sym-1321409"></a>

## UMovementComponent::ShouldSkipUpdate

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 306 · function

```
bool UMovementComponent::ShouldSkipUpdate(float DeltaTime) const
```

AST · строки 306–368

```
308 Если (UpdatedComponent == nullptr)
310   Возвращает true
313 Если (UpdatedComponent->Mobility != EComponentMobility::Movable)
315   Ветка препроцессора — #if WITH_EDITOR
316     Если (!bEditorWarnedStaticMobilityMove)
318       Если (UWorld * World = GetWorld())
320         Если (World->HasBegunPlay() && IsRegistered())
322           Записывает в const_cast<UMovementComponent*>(this)->bEditorWarnedStaticMobilityMove значение true
323           Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("InvalidMove", "Mobility of {0} : {1} has to be 'Movable' if you'd like to move it with {2}. "), FText::FromString(GetPathNameSafe(UpdatedComponent->GetOwner())), FText::FromString(UpdatedComponent->GetName()), FText::FromString(GetClass()->GetName())))
330   Возвращает true
333 Если (bUpdateOnlyIfRendered)
335   Если (IsNetMode(NM_DedicatedServer))
338     Возвращает true
341   Объявляет — const float RenderTimeThreshold = 0.41f;
342   Объявляет — UWorld* TheWorld = GetWorld();
343   Если (UpdatedPrimitive && TheWorld->TimeSince(UpdatedPrimitive->GetLastRenderTime()) <= RenderTimeThreshold)
345     Возвращает false
349   Объявляет — TArray<USceneComponent*> Children;
350   Вызывает UpdatedComponent->GetChildrenComponents(true, Children)
351   Перебор — for (auto Child : Children)
353     Объявляет — const UPrimitiveComponent* PrimitiveChild = Cast<UPrimitiveComponent>(Child);
354     Если (PrimitiveChild)
356       Если (PrimitiveChild->IsRegistered() && TheWorld->TimeSince(PrimitiveChild->GetLastRenderTime()) <= RenderTimeThreshold)
358         Возвращает false
364   Возвращает true
367 Возвращает false
```

<a id="sym-1321410"></a>

## UMovementComponent::GetGravityZ

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 371 · function

```
float UMovementComponent::GetGravityZ() const
```

AST · строки 371–375

```
373 Объявляет — APhysicsVolume* PhysicsVolume = GetPhysicsVolume();
374 Возвращает PhysicsVolume ? PhysicsVolume->GetGravityZ() : UPhysicsSettings::Get()->DefaultGravityZ
```

<a id="sym-1321411"></a>

## UMovementComponent::HandleImpact

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 377 · function

```
void UMovementComponent::HandleImpact(const FHitResult & Hit,float TimeSlice,const FVector & MoveDelta)
```

AST · строки 377–380

```
378 Пустое тело функции.
```

<a id="sym-1321412"></a>

## UMovementComponent::UpdateComponentVelocity

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 382 · function

```
void UMovementComponent::UpdateComponentVelocity()
```

AST · строки 382–388

```
384 Если ( UpdatedComponent )
386   Записывает в UpdatedComponent->ComponentVelocity значение Velocity
```

<a id="sym-1321413"></a>

## UMovementComponent::InitCollisionParams

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 390 · function

```
void UMovementComponent::InitCollisionParams(FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam) const
```

AST · строки 390–396

```
392 Если (UpdatedPrimitive)
394   Вызывает UpdatedPrimitive->InitSweepCollisionParams(OutParams, OutResponseParam)
```

<a id="sym-1321414"></a>

## UMovementComponent::OverlapTest

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 398 · function

```
bool UMovementComponent::OverlapTest(const FVector & Location,const FQuat & RotationQuat,const ECollisionChannel CollisionChannel,const FCollisionShape & CollisionShape,const AActor * IgnoreActor) const
```

AST · строки 398–404

```
400 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(MovementOverlapTest), false, IgnoreActor);
401 Объявляет — FCollisionResponseParams ResponseParam;
402 Вызывает InitCollisionParams(QueryParams, ResponseParam)
403 Возвращает GetWorld()->OverlapBlockingTestByChannel(Location, RotationQuat, CollisionChannel, CollisionShape, QueryParams, ResponseParam)
```

<a id="sym-1321415"></a>

## UMovementComponent::IsExceedingMaxSpeed

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 406 · function

```
bool UMovementComponent::IsExceedingMaxSpeed(float MaxSpeed) const
```

AST · строки 406–414

```
408 Записывает в MaxSpeed значение FMath::Max(0.f, MaxSpeed)
409 Объявляет — const float MaxSpeedSquared = FMath::Square(MaxSpeed);
412 Объявляет — const float OverVelocityPercent = 1.01f;
413 Возвращает (Velocity.SizeSquared() > MaxSpeedSquared * OverVelocityPercent)
```

<a id="sym-1321416"></a>

## UMovementComponent::GetPlaneConstraintNormalFromAxisSetting

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 417 · function

```
FVector UMovementComponent::GetPlaneConstraintNormalFromAxisSetting(EPlaneConstraintAxisSetting AxisSetting) const
```

AST · строки 417–444

```
419 Если (AxisSetting == EPlaneConstraintAxisSetting::UseGlobalPhysicsSetting)
421   Объявляет — ESettingsDOF::Type GlobalSetting = UPhysicsSettings::Get()->DefaultDegreesOfFreedom;
422   Выбор ветви — switch (GlobalSetting)
424     Ветка ESettingsDOF::Full3D
424       Возвращает FVector::ZeroVector
425     Ветка ESettingsDOF::YZPlane
425       Возвращает FVector(1.f, 0.f, 0.f)
426     Ветка ESettingsDOF::XZPlane
426       Возвращает FVector(0.f, 1.f, 0.f)
427     Ветка ESettingsDOF::XYPlane
427       Возвращает FVector(0.f, 0.f, 1.f)
428     Ветка default
429       Вызывает checkf(false, TEXT("GetPlaneConstraintNormalFromAxisSetting: Unknown global axis setting %d for %s"), int32(GlobalSetting), *GetNameSafe(GetOwner()))
430       Возвращает FVector::ZeroVector
434 Выбор ветви — switch(AxisSetting)
436   Ветка EPlaneConstraintAxisSetting::Custom
436     Возвращает PlaneConstraintNormal
437   Ветка EPlaneConstraintAxisSetting::X
437     Возвращает FVector(1.f, 0.f, 0.f)
438   Ветка EPlaneConstraintAxisSetting::Y
438     Возвращает FVector(0.f, 1.f, 0.f)
439   Ветка EPlaneConstraintAxisSetting::Z
439     Возвращает FVector(0.f, 0.f, 1.f)
440   Ветка default
441     Вызывает checkf(false, TEXT("GetPlaneConstraintNormalFromAxisSetting: Unknown axis %d for %s"), int32(AxisSetting), *GetNameSafe(GetOwner()))
442     Возвращает FVector::ZeroVector
```

<a id="sym-1321417"></a>

## UMovementComponent::SetPlaneConstraintAxisSetting

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 446 · function

```
void UMovementComponent::SetPlaneConstraintAxisSetting(EPlaneConstraintAxisSetting NewAxisSetting)
```

AST · строки 446–450

```
448 Записывает в PlaneConstraintAxisSetting значение NewAxisSetting
449 Записывает в PlaneConstraintNormal значение GetPlaneConstraintNormalFromAxisSetting(PlaneConstraintAxisSetting)
```

<a id="sym-1321418"></a>

## UMovementComponent::SetPlaneConstraintNormal

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 452 · function

```
void UMovementComponent::SetPlaneConstraintNormal(FVector PlaneNormal)
```

AST · строки 452–456

```
454 Записывает в PlaneConstraintNormal значение PlaneNormal.GetSafeNormal()
455 Записывает в PlaneConstraintAxisSetting значение EPlaneConstraintAxisSetting::Custom
```

<a id="sym-1321419"></a>

## UMovementComponent::SetPlaneConstraintFromVectors

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 458 · function

```
void UMovementComponent::SetPlaneConstraintFromVectors(FVector Forward,FVector Up)
```

AST · строки 458–461

```
460 Записывает в PlaneConstraintNormal значение (Up ^ Forward).GetSafeNormal()
```

<a id="sym-1321420"></a>

## UMovementComponent::SetPlaneConstraintOrigin

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 463 · function

```
void UMovementComponent::SetPlaneConstraintOrigin(FVector PlaneOrigin)
```

Выполняет присваивание PlaneConstraintOrigin из PlaneOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–466

```
465 Записывает в PlaneConstraintOrigin значение PlaneOrigin
```

<a id="sym-1321421"></a>

## UMovementComponent::SetPlaneConstraintEnabled

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 468 · function

```
void UMovementComponent::SetPlaneConstraintEnabled(bool bEnabled)
```

Выполняет присваивание bConstrainToPlane из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 468–471

```
470 Записывает в bConstrainToPlane значение bEnabled
```

<a id="sym-1321422"></a>

## UMovementComponent::GetPlaneConstraintOrigin

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 473 · function

```
const FVector & UMovementComponent::GetPlaneConstraintOrigin() const
```

Границы Ctags · строки 473–476

```
475 Возвращает PlaneConstraintOrigin
```

<a id="sym-1321423"></a>

## UMovementComponent::GetPlaneConstraintNormal

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 478 · function

```
const FVector & UMovementComponent::GetPlaneConstraintNormal() const
```

Границы Ctags · строки 478–481

```
480 Возвращает PlaneConstraintNormal
```

<a id="sym-1321424"></a>

## UMovementComponent::ConstrainDirectionToPlane

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 483 · function

```
FVector UMovementComponent::ConstrainDirectionToPlane(FVector Direction) const
```

AST · строки 483–491

```
485 Если (bConstrainToPlane)
487   Записывает в Direction значение FVector::VectorPlaneProject(Direction, PlaneConstraintNormal)
490 Возвращает Direction
```

<a id="sym-1321425"></a>

## UMovementComponent::ConstrainLocationToPlane

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 494 · function

```
FVector UMovementComponent::ConstrainLocationToPlane(FVector Location) const
```

AST · строки 494–502

```
496 Если (bConstrainToPlane)
498   Записывает в Location значение FVector::PointPlaneProject(Location, PlaneConstraintOrigin, PlaneConstraintNormal)
501 Возвращает Location
```

<a id="sym-1321426"></a>

## UMovementComponent::ConstrainNormalToPlane

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 505 · function

```
FVector UMovementComponent::ConstrainNormalToPlane(FVector Normal) const
```

AST · строки 505–513

```
507 Если (bConstrainToPlane)
509   Записывает в Normal значение FVector::VectorPlaneProject(Normal, PlaneConstraintNormal).GetSafeNormal()
512 Возвращает Normal
```

<a id="sym-1321427"></a>

## UMovementComponent::SnapUpdatedComponentToPlane

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 516 · function

```
void UMovementComponent::SnapUpdatedComponentToPlane()
```

AST · строки 516–522

```
518 Если (UpdatedComponent && bConstrainToPlane)
520   Вызывает UpdatedComponent->SetWorldLocation( ConstrainLocationToPlane(UpdatedComponent->GetComponentLocation()) )
```

<a id="sym-1321428"></a>

## UMovementComponent::MoveUpdatedComponentImpl

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 526 · function

```
bool UMovementComponent::MoveUpdatedComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit,ETeleportType Teleport)
```

AST · строки 526–535

```
528 Если (UpdatedComponent)
530   Объявляет — const FVector NewDelta = ConstrainDirectionToPlane(Delta);
531   Возвращает UpdatedComponent->MoveComponent(NewDelta, NewRotation, bSweep, OutHit, MoveComponentFlags, Teleport)
534 Возвращает false
```

<a id="sym-1321429"></a>

## UMovementComponent::K2_MoveUpdatedComponent

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 538 · function

```
bool UMovementComponent::K2_MoveUpdatedComponent(FVector Delta,FRotator NewRotation,FHitResult & OutHit,bool bSweep,bool bTeleport)
```

AST · строки 538–541

```
540 Возвращает SafeMoveUpdatedComponent(Delta, NewRotation.Quaternion(), bSweep, OutHit, TeleportFlagToEnum(bTeleport))
```

<a id="sym-1321430"></a>

## UMovementComponent::SafeMoveUpdatedComponent

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 558 · function

```
bool UMovementComponent::SafeMoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport)
```

AST · строки 558–588

```
560 Если (UpdatedComponent == NULL)
562   Вызывает OutHit.Reset(1.f)
563   Возвращает false
566 Объявляет — bool bMoveResult = false;
571 Объявляет — const EMoveComponentFlags IncludeBlockingOverlapsWithoutEvents = (MOVECOMP_NeverIgnoreBlockingOverlaps | MOVECOMP_DisableBlockingOverlapDispatch);
572 Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, MovementComponentCVars::MoveIgnoreFirstBlockingOverlap ? MoveComponentFlags : (MoveComponentFlags | IncludeBlockingOverlapsWithoutEvents));
573 Записывает в bMoveResult значение MoveUpdatedComponent(Delta, NewRotation, bSweep, &OutHit, Teleport)
577 Если (OutHit.bStartPenetrating && UpdatedComponent)
579   Объявляет — const FVector RequestedAdjustment = GetPenetrationAdjustment(OutHit);
580   Если (ResolvePenetration(RequestedAdjustment, OutHit, NewRotation))
583     Записывает в bMoveResult значение MoveUpdatedComponent(Delta, NewRotation, bSweep, &OutHit, Teleport)
587 Возвращает bMoveResult
```

<a id="sym-1321431"></a>

## UMovementComponent::GetPenetrationAdjustment

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 608 · function

```
FVector UMovementComponent::GetPenetrationAdjustment(const FHitResult & Hit) const
```

AST · строки 608–622

```
610 Если (!Hit.bStartPenetrating)
612   Возвращает FVector::ZeroVector
615 Объявляет — FVector Result;
616 Объявляет — const float PullBackDistance = FMath::Abs(MovementComponentCVars::PenetrationPullbackDistance);
617 Объявляет — const float PenetrationDepth = (Hit.PenetrationDepth > 0.f ? Hit.PenetrationDepth : 0.125f);
619 Записывает в Result значение Hit.Normal * (PenetrationDepth + PullBackDistance)
621 Возвращает ConstrainDirectionToPlane(Result)
```

<a id="sym-1321432"></a>

## UMovementComponent::ResolvePenetrationImpl

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 624 · function

```
bool UMovementComponent::ResolvePenetrationImpl(const FVector & ProposedAdjustment,const FHitResult & Hit,const FQuat & NewRotationQuat)
```

AST · строки 624–708

```
627 Объявляет — const FVector Adjustment = ConstrainDirectionToPlane(ProposedAdjustment);
628 Если (!Adjustment.IsZero() && UpdatedPrimitive)
630   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_MovementComponent_ResolvePenetration)
632   Объявляет — AActor* ActorOwner = UpdatedComponent->GetOwner();
633   Если (!ActorOwner)
635     Возвращает false
638   Вызывает UE_LOGF(LogMovement, Verbose, "ResolvePenetration: %ls.%ls at location %ls inside %ls.%ls at location %ls by %.3f (netmode: %d)", *ActorOwner->GetName(), *UpdatedComponent->GetName(), *UpdatedComponent->GetComponentLocation().ToString(), *Hit.GetHitObjectHandle().GetName(), *GetNameSafe(Hit.GetComponent()), Hit.Component.IsValid() ? *Hit.GetComponent()->GetComponentLocation().ToString() : TEXT("<unknown>"), Hit.PenetrationDepth, (uint32)GetNetMode())
650   Объявляет — const float OverlapInflation = MovementComponentCVars::PenetrationOverlapCheckInflation;
651   Объявляет — bool bEncroached = OverlapTest(Hit.TraceStart + Adjustment, NewRotationQuat, UpdatedPrimitive->GetCollisionObjectType(), UpdatedPrimitive->GetCollisionShape(OverlapInflation), ActorOwner);
652   Если (!bEncroached)
655     Вызывает MoveUpdatedComponent(Adjustment, NewRotationQuat, false, nullptr, ETeleportType::TeleportPhysics)
656     Вызывает UE_LOGF(LogMovement, Verbose, "ResolvePenetration:   teleport by %ls", *Adjustment.ToString())
657     Возвращает true
659   Иначе
662     Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, EMoveComponentFlags(MoveComponentFlags & (~MOVECOMP_NeverIgnoreBlockingOverlaps)));
665     Объявляет — FHitResult SweepOutHit(1.f);
666     Объявляет — bool bMoved = MoveUpdatedComponent(Adjustment, NewRotationQuat, true, &SweepOutHit, ETeleportType::TeleportPhysics);
667     Вызывает UE_LOGF(LogMovement, Verbose, "ResolvePenetration:   sweep by %ls (success = %d)", *Adjustment.ToString(), bMoved)
670     Если (!bMoved && SweepOutHit.bStartPenetrating)
673       Объявляет — const FVector SecondMTD = GetPenetrationAdjustment(SweepOutHit);
674       Объявляет — const FVector CombinedMTD = Adjustment + SecondMTD;
675       Если (SecondMTD != Adjustment && !CombinedMTD.IsZero())
677         Записывает в bMoved значение MoveUpdatedComponent(CombinedMTD, NewRotationQuat, true, nullptr, ETeleportType::TeleportPhysics)
678         Вызывает UE_LOGF(LogMovement, Verbose, "ResolvePenetration:   sweep by %ls (MTD combo success = %d)", *CombinedMTD.ToString(), bMoved)
683     Если (!bMoved)
686       Объявляет — const FVector MoveDelta = ConstrainDirectionToPlane(Hit.TraceEnd - Hit.TraceStart);
687       Если (!MoveDelta.IsZero())
689         Записывает в bMoved значение MoveUpdatedComponent(Adjustment + MoveDelta, NewRotationQuat, true, nullptr, ETeleportType::TeleportPhysics)
690         Вызывает UE_LOGF(LogMovement, Verbose, "ResolvePenetration:   sweep by %ls (adjusted attempt success = %d)", *(Adjustment + MoveDelta).ToString(), bMoved)
695         Если (!bMoved && FVector::DotProduct(MoveDelta, Adjustment) > 0.f)
697           Записывает в bMoved значение MoveUpdatedComponent(MoveDelta, NewRotationQuat, true, nullptr, ETeleportType::TeleportPhysics)
698           Вызывает UE_LOGF(LogMovement, Verbose, "ResolvePenetration:   sweep by %ls (Original move, attempt success = %d)", *(MoveDelta).ToString(), bMoved)
703     Возвращает bMoved
707 Возвращает false
```

<a id="sym-1321433"></a>

## UMovementComponent::ComputeSlideVector

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 711 · function

```
FVector UMovementComponent::ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit) const
```

AST · строки 711–722

```
713 Если (!bConstrainToPlane)
715   Возвращает FVector::VectorPlaneProject(Delta, Normal) * Time
717 Иначе
719   Объявляет — const FVector ProjectedNormal = ConstrainNormalToPlane(Normal);
720   Возвращает FVector::VectorPlaneProject(Delta, ProjectedNormal) * Time
```

<a id="sym-1321434"></a>

## UMovementComponent::SlideAlongSurface

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 725 · function

```
float UMovementComponent::SlideAlongSurface(const FVector & Delta,float Time,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

AST · строки 725–775

```
727 Если (!Hit.bBlockingHit)
729   Возвращает 0.f
732 Объявляет — float PercentTimeApplied = 0.f;
733 Объявляет — const FVector OldHitNormal = Normal;
735 Объявляет — FVector SlideDelta = ComputeSlideVector(Delta, Time, Normal, Hit);
737 Если ((SlideDelta | Delta) > 0.f)
739   Объявляет — const FQuat Rotation = UpdatedComponent->GetComponentQuat();
740   Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit)
742   Объявляет — const float FirstHitPercent = Hit.Time;
743   Записывает в PercentTimeApplied значение FirstHitPercent
744   Если (Hit.IsValidBlockingHit())
747     Если (bHandleImpact)
749       Вызывает HandleImpact(Hit, FirstHitPercent * Time, SlideDelta)
753     Вызывает TwoWallAdjust(SlideDelta, Hit, OldHitNormal)
756     Если (!SlideDelta.IsNearlyZero(1e-3f) && (SlideDelta | Delta) > 0.f)
759       Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit)
760       Объявляет — const float SecondHitPercent = Hit.Time * (1.f - FirstHitPercent);
761       Обновляет PercentTimeApplied операцией += с SecondHitPercent
764       Если (bHandleImpact && Hit.bBlockingHit)
766         Вызывает HandleImpact(Hit, SecondHitPercent * Time, SlideDelta)
771   Возвращает FMath::Clamp(PercentTimeApplied, 0.f, 1.f)
774 Возвращает 0.f
```

<a id="sym-1321435"></a>

## UMovementComponent::TwoWallAdjust

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 778 · function

```
void UMovementComponent::TwoWallAdjust(FVector & OutDelta,const FHitResult & Hit,const FVector & OldHitNormal) const
```

AST · строки 778–811

```
780 Объявляет — FVector Delta = OutDelta;
781 Объявляет — const FVector HitNormal = Hit.Normal;
783 Если ((OldHitNormal | HitNormal) <= 0.f)
785   Объявляет — const FVector DesiredDir = Delta;
786   Объявляет — FVector NewDir = (HitNormal ^ OldHitNormal);
787   Записывает в NewDir значение NewDir.GetSafeNormal()
788   Записывает в Delta значение (Delta | NewDir) * (1.f - Hit.Time) * NewDir
789   Если ((DesiredDir | Delta) < 0.f)
791     Записывает в Delta значение -1.f * Delta
794 Иначе
796   Объявляет — const FVector DesiredDir = Delta;
797   Записывает в Delta значение ComputeSlideVector(Delta, 1.f - Hit.Time, HitNormal, Hit)
798   Если ((Delta | DesiredDir) <= 0.f)
800     Записывает в Delta значение FVector::ZeroVector
802   Иначе
802     Если ( FMath::Abs((HitNormal | OldHitNormal) - 1.f) < UE_KINDA_SMALL_NUMBER )
806       Обновляет Delta операцией += с HitNormal * 0.01f
810 Записывает в OutDelta значение Delta
```

<a id="sym-1321436"></a>

## UMovementComponent::AddRadialForce

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 813 · function

```
void UMovementComponent::AddRadialForce(const FVector & Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff)
```

AST · строки 813–816

```
814 Пустое тело функции.
```

<a id="sym-1321437"></a>

## UMovementComponent::AddRadialImpulse

Source/Runtime/Engine/Private/Components/MovementComponent.cpp, строка 818 · function

```
void UMovementComponent::AddRadialImpulse(const FVector & Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bVelChange)
```

AST · строки 818–821

```
819 Пустое тело функции.
```

<a id="sym-1321438"></a>

## UNavMovementComponent::UNavMovementComponent

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 13 · function

```
UNavMovementComponent::UNavMovementComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–24

```
14 Инициализирует — : Super(ObjectInitializer) PRAGMA_DISABLE_DEPRECATION_WARNINGS , FixedPathBrakingDistance_DEPRECATED(0.0f) , bUpdateNavAgentWithOwnersCollision_DEPRECATED(true) , bUseAccelerationForPaths_DEPRECATED(false) , bUseFixedBrakingDistanceForPaths_DEPRECATED(false) , bStopMovementAbortPaths_DEPRECATED(true)
23 Записывает в bComponentShouldUpdatePhysicsVolume значение true
```

<a id="sym-1321439"></a>

## UNavMovementComponent::GetActorFeetLocationBased

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 26 · function

```
FBasedPosition UNavMovementComponent::GetActorFeetLocationBased() const
```

AST · строки 26–29

```
28 Возвращает FBasedPosition(NULL, GetActorFeetLocation())
```

<a id="sym-1321440"></a>

## UNavMovementComponent::Serialize

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 31 · function

```
void UNavMovementComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 31–60

```
33 Вызывает Super::Serialize(Ar)
35 Ветка препроцессора — #if WITH_EDITOR
36   Если (Ar.IsLoading() && Ar.IsPersistent())
38     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // If this is an old version of the component we want to load values from the deprecated ones if (GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::NavMovementComponentMovingPropertiesToStruct)
42     Записывает в NavMovementProperties.FixedPathBrakingDistance значение FixedPathBrakingDistance_DEPRECATED
43     Записывает в NavMovementProperties.bUpdateNavAgentWithOwnersCollision значение bUpdateNavAgentWithOwnersCollision_DEPRECATED
44     Записывает в NavMovementProperties.bUseAccelerationForPaths значение bUseAccelerationForPaths_DEPRECATED
45     Записывает в NavMovementProperties.bUseFixedBrakingDistanceForPaths значение bUseFixedBrakingDistanceForPaths_DEPRECATED
46     Записывает в NavMovementProperties.bStopMovementAbortPaths значение bStopMovementAbortPaths_DEPRECATED
49     Операция — else { FixedPathBrakingDistance_DEPRECATED = NavMovementProperties.FixedPathBrakingDistance
52     Записывает в bUpdateNavAgentWithOwnersCollision_DEPRECATED значение NavMovementProperties.bUpdateNavAgentWithOwnersCollision
53     Записывает в bUseAccelerationForPaths_DEPRECATED значение NavMovementProperties.bUseAccelerationForPaths
54     Записывает в bUseFixedBrakingDistanceForPaths_DEPRECATED значение NavMovementProperties.bUseFixedBrakingDistanceForPaths
55     Записывает в bStopMovementAbortPaths_DEPRECATED значение NavMovementProperties.bStopMovementAbortPaths
57   Фрагмент с неоднозначным синтаксисом — PRAGMA_ENABLE_DEPRECATION_WARNINGS }
```

<a id="sym-1321441"></a>

## UNavMovementComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 64 · function

```
void UNavMovementComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 64–102

```
66 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
69 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNavMovementComponent, NavMovementProperties))
72   Если (PropertyChangedEvent.Property)
74     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FNavMovementProperties, FixedPathBrakingDistance))
77     Записывает в FixedPathBrakingDistance_DEPRECATED значение NavMovementProperties.FixedPathBrakingDistance
80     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FNavMovementProperties, bUpdateNavAgentWithOwnersCollision))
82       Записывает в bUpdateNavAgentWithOwnersCollision_DEPRECATED значение NavMovementProperties.bUpdateNavAgentWithOwnersCollision
85     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FNavMovementProperties, bUseAccelerationForPaths))
87       Записывает в bUseAccelerationForPaths_DEPRECATED значение NavMovementProperties.bUseAccelerationForPaths
90     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FNavMovementProperties, bUseFixedBrakingDistanceForPaths))
92       Записывает в bUseFixedBrakingDistanceForPaths_DEPRECATED значение NavMovementProperties.bUseFixedBrakingDistanceForPaths
95     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FNavMovementProperties, bStopMovementAbortPaths))
97       Записывает в bStopMovementAbortPaths_DEPRECATED значение NavMovementProperties.bStopMovementAbortPaths
99     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1321442"></a>

## UNavMovementComponent::UpdateNavAgent

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 106 · function

```
void UNavMovementComponent::UpdateNavAgent(const UObject & ObjectToUpdateFrom)
```

AST · строки 106–130

```
108 Если (!ShouldUpdateNavAgentWithOwnersCollision())
110   Завершает вызов без значения
114 Записывает в NavAgentProps.NavWalkingSearchHeightScale значение FNavigationSystem::GetDefaultSupportedAgent().NavWalkingSearchHeightScale
116 Если (const UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(&ObjectToUpdateFrom))
118   Записывает в NavAgentProps.AgentRadius значение CapsuleComponent->GetScaledCapsuleRadius()
119   Записывает в NavAgentProps.AgentHeight значение CapsuleComponent->GetScaledCapsuleHalfHeight() * 2.f
121 Иначе
121   Если (const AActor* ObjectAsActor = Cast<AActor>(&ObjectToUpdateFrom))
123     Вызывает ensureMsgf(&ObjectToUpdateFrom == GetOwner(), TEXT("Object passed to UpdateNavAgent should be the owner actor of the Nav Movement Component"))
125     Объявляет — float BoundRadius, BoundHalfHeight;
126     Вызывает ObjectAsActor->GetSimpleCollisionCylinder(BoundRadius, BoundHalfHeight)
127     Записывает в NavAgentProps.AgentRadius значение BoundRadius
128     Записывает в NavAgentProps.AgentHeight значение BoundHalfHeight * 2.f
```

<a id="sym-1321443"></a>

## UNavMovementComponent::RequestDirectMove

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 132 · function

```
void UNavMovementComponent::RequestDirectMove(const FVector & MoveVelocity,bool bForceMaxSpeed)
```

Выполняет присваивание Velocity из MoveVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в Velocity значение MoveVelocity
```

<a id="sym-1321444"></a>

## UNavMovementComponent::RequestPathMove

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 137 · function

```
void UNavMovementComponent::RequestPathMove(const FVector & MoveInput)
```

AST · строки 137–140

```
138 Пустое тело функции.
```

<a id="sym-1321445"></a>

## UNavMovementComponent::CanStopPathFollowing

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 142 · function

```
bool UNavMovementComponent::CanStopPathFollowing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–145

```
144 Возвращает true
```

<a id="sym-1321446"></a>

## UNavMovementComponent::ClearFixedBrakingDistance

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 147 · function

```
void UNavMovementComponent::ClearFixedBrakingDistance()
```

Выполняет присваивание NavMovementProperties.bUseFixedBrakingDistanceForPaths из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в NavMovementProperties.bUseFixedBrakingDistanceForPaths значение false
```

<a id="sym-1321447"></a>

## UNavMovementComponent::GetSimpleCollisionCylinder

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 152 · function

```
void UNavMovementComponent::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

AST · строки 152–155

```
154 Вызывает GetOwner()->GetSimpleCollisionCylinder(CollisionRadius, CollisionHalfHeight)
```

<a id="sym-1321448"></a>

## UNavMovementComponent::GetSimpleCollisionCylinderExtent

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 157 · function

```
FVector UNavMovementComponent::GetSimpleCollisionCylinderExtent() const
```

AST · строки 157–160

```
159 Возвращает GetOwner()->GetSimpleCollisionCylinderExtent()
```

<a id="sym-1321449"></a>

## UNavMovementComponent::GetForwardVector

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 162 · function

```
FVector UNavMovementComponent::GetForwardVector() const
```

AST · строки 162–165

```
164 Возвращает GetOwner()->GetActorForwardVector()
```

<a id="sym-1321450"></a>

## UNavMovementComponent::SetUpdateNavAgentWithOwnersCollisions

Source/Runtime/Engine/Private/Components/NavMovementComponent.cpp, строка 167 · function

```
void UNavMovementComponent::SetUpdateNavAgentWithOwnersCollisions(bool bUpdateWithOwner)
```

Выполняет присваивание NavMovementProperties.bUpdateNavAgentWithOwnersCollision из bUpdateWithOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в NavMovementProperties.bUpdateNavAgentWithOwnersCollision значение bUpdateWithOwner
```

<a id="sym-1321451"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPawnMovementComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321452"></a>

## UPawnMovementComponent::SetUpdatedComponent

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 18 · function

```
void UPawnMovementComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

AST · строки 18–31

```
20 Если (NewUpdatedComponent)
22   Если (!ensureMsgf(Cast<APawn>(NewUpdatedComponent->GetOwner()), TEXT("%s must update a component owned by a Pawn"), *GetName()))
24     Завершает вызов без значения
28 Вызывает Super::SetUpdatedComponent(NewUpdatedComponent)
30 Записывает в PawnOwner значение UpdatedComponent ? CastChecked<APawn>(UpdatedComponent->GetOwner()) : NULL
```

<a id="sym-1321453"></a>

## UPawnMovementComponent::Serialize

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 33 · function

```
void UPawnMovementComponent::Serialize(FArchive & Ar)
```

AST · строки 33–43

```
35 Объявляет — APawn* CurrentPawnOwner = PawnOwner;
36 Вызывает Super::Serialize(Ar)
38 Если (Ar.IsLoading())
41   Записывает в PawnOwner значение CurrentPawnOwner
```

<a id="sym-1321454"></a>

## UPawnMovementComponent::GetPawnOwner

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 45 · function

```
APawn * UPawnMovementComponent::GetPawnOwner() const
```

AST · строки 45–48

```
47 Возвращает PawnOwner
```

<a id="sym-1321455"></a>

## UPawnMovementComponent::IsMoveInputIgnored

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 50 · function

```
bool UPawnMovementComponent::IsMoveInputIgnored() const
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

AST · строки 50–62

```
52 Если (UpdatedComponent)
54   Если (PawnOwner)
56     Возвращает PawnOwner->IsMoveInputIgnored()
61 Возвращает true
```

<a id="sym-1321456"></a>

## UPawnMovementComponent::AddInputVector

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 64 · function

```
void UPawnMovementComponent::AddInputVector(FVector WorldAccel,bool bForce)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

AST · строки 64–70

```
66 Если (PawnOwner)
68   Вызывает PawnOwner->Internal_AddMovementInput(WorldAccel, bForce)
```

<a id="sym-1321457"></a>

## UPawnMovementComponent::GetPendingInputVector

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 72 · function

```
FVector UPawnMovementComponent::GetPendingInputVector() const
```

AST · строки 72–75

```
74 Возвращает PawnOwner ? PawnOwner->Internal_GetPendingMovementInputVector() : FVector::ZeroVector
```

<a id="sym-1321458"></a>

## UPawnMovementComponent::GetLastInputVector

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 77 · function

```
FVector UPawnMovementComponent::GetLastInputVector() const
```

AST · строки 77–80

```
79 Возвращает PawnOwner ? PawnOwner->Internal_GetLastMovementInputVector() : FVector::ZeroVector
```

<a id="sym-1321459"></a>

## UPawnMovementComponent::ConsumeInputVector

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 82 · function

```
FVector UPawnMovementComponent::ConsumeInputVector()
```

AST · строки 82–85

```
84 Возвращает PawnOwner ? PawnOwner->Internal_ConsumeMovementInputVector() : FVector::ZeroVector
```

<a id="sym-1321460"></a>

## UPawnMovementComponent::RequestPathMove

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 87 · function

```
void UPawnMovementComponent::RequestPathMove(const FVector & MoveInput)
```

AST · строки 87–93

```
89 Если (PawnOwner)
91   Вызывает PawnOwner->Internal_AddMovementInput(MoveInput)
```

<a id="sym-1321461"></a>

## UPawnMovementComponent::OnTeleported

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 95 · function

```
void UPawnMovementComponent::OnTeleported()
```

AST · строки 95–101

```
97 Если (PawnOwner && PawnOwner->IsNetMode(NM_Client) && PawnOwner->IsLocallyControlled())
99   Вызывает MarkForClientCameraUpdate()
```

<a id="sym-1321462"></a>

## UPawnMovementComponent::GetController

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 103 · function

```
AController * UPawnMovementComponent::GetController() const
```

AST · строки 103–111

```
105 Если (PawnOwner)
107   Возвращает PawnOwner->GetController()
110 Возвращает nullptr
```

<a id="sym-1321463"></a>

## UPawnMovementComponent::MarkForClientCameraUpdate

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 113 · function

```
void UPawnMovementComponent::MarkForClientCameraUpdate()
```

AST · строки 113–124

```
116 Если (APlayerController* PlayerController = Cast<APlayerController>(GetController()))
118   Объявляет — APlayerCameraManager* PlayerCameraManager = PlayerController->PlayerCameraManager;
119   Если (PlayerCameraManager != nullptr && PlayerCameraManager->bUseClientSideCameraUpdates)
121     Записывает в PlayerCameraManager->bShouldSendClientSideCameraUpdate значение true
```

<a id="sym-1321464"></a>

## UPawnMovementComponent::ApplyAsyncPhysicsStateAction

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 126 · function

```
void UPawnMovementComponent::ApplyAsyncPhysicsStateAction(const UPrimitiveComponent * ActionComponent,const FName & BoneName,const EPhysicsStateAction ActionType,const FVector & ActionDatas,const FVector & ActionPosition)
```

AST · строки 126–152

```
129 Если (APawn* MyPawn = Cast<APawn>(GetOwner()))
131   Если (APlayerController* PlayerController = Cast<APlayerController>(MyPawn->GetController()))
133     Если (PlayerController->IsLocalController() && !PlayerController->IsNetMode(NM_DedicatedServer))
135       Объявляет — FAsyncPhysicsTimestamp TimeStamp = PlayerController->GetPhysicsTimestamp();
136       Вызывает ExecuteAsyncPhysicsStateAction(ActionComponent, BoneName, TimeStamp, ActionType, ActionDatas, ActionPosition)
138       Если (!PlayerController->IsNetMode(NM_Standalone))
140         Если (!PlayerController->IsNetMode(NM_ListenServer))
142           Вызывает ServerAsyncPhysicsStateAction(ActionComponent, BoneName, TimeStamp, ActionType, ActionDatas, ActionPosition)
144         Иначе
146           Вызывает MulticastAsyncPhysicsStateAction(ActionComponent, BoneName, TimeStamp, ActionType, ActionDatas, ActionPosition)
```

<a id="sym-1321465"></a>

## UPawnMovementComponent::ServerAsyncPhysicsStateAction_Implementation

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 154 · function

```
void UPawnMovementComponent::ServerAsyncPhysicsStateAction_Implementation(const UPrimitiveComponent * ActionComponent,const FName BoneName,const FAsyncPhysicsTimestamp Timestamp,const EPhysicsStateAction ActionType,const FVector ActionDatas,const FVector ActionPosition)
```

AST · строки 154–162

```
157 Если (ActionComponent)
159   Вызывает ExecuteAsyncPhysicsStateAction(ActionComponent, BoneName, Timestamp, ActionType, ActionDatas, ActionPosition)
160   Вызывает MulticastAsyncPhysicsStateAction(ActionComponent, BoneName, Timestamp, ActionType, ActionDatas, ActionPosition)
```

<a id="sym-1321466"></a>

## UPawnMovementComponent::MulticastAsyncPhysicsStateAction_Implementation

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 164 · function

```
void UPawnMovementComponent::MulticastAsyncPhysicsStateAction_Implementation(const UPrimitiveComponent * ActionComponent,const FName BoneName,const FAsyncPhysicsTimestamp Timestamp,const EPhysicsStateAction ActionType,const FVector ActionDatas,const FVector ActionPosition)
```

AST · строки 164–185

```
167 Если (!ActionComponent)
169   Завершает вызов без значения
172 Если (UWorld* World = GetWorld())
174   Если (APlayerController* PlayerController = World->GetFirstPlayerController())
176     Если (GetController() == nullptr)
178       Объявляет — FAsyncPhysicsTimestamp LocalTimeStamp = Timestamp;
179       Записывает в LocalTimeStamp.LocalFrame значение LocalTimeStamp.ServerFrame - PlayerController->GetNetworkPhysicsTickOffset()
181       Вызывает ExecuteAsyncPhysicsStateAction(ActionComponent, BoneName, LocalTimeStamp, ActionType, ActionDatas, ActionPosition)
```

<a id="sym-1321467"></a>

## UPawnMovementComponent::ExecuteAsyncPhysicsStateAction

Source/Runtime/Engine/Private/Components/PawnMovementComponent.cpp, строка 187 · function

```
void UPawnMovementComponent::ExecuteAsyncPhysicsStateAction(const UPrimitiveComponent * ActionComponent,const FName & BoneName,const FAsyncPhysicsTimestamp & Timestamp,const EPhysicsStateAction ActionType,const FVector & ActionDatas,const FVector & ActionPosition)
```

AST · строки 187–236

```
190 Если (!ActionComponent)
192   Завершает вызов без значения
195 Если (FBodyInstance* BI = ActionComponent->GetBodyInstance(BoneName))
197   Объявляет — APawn* LocalPawn = Cast<APawn>(GetOwner());
198   Объявляет — APlayerController* PlayerController = (LocalPawn && LocalPawn->GetController()) ? Cast<APlayerController>(LocalPawn->GetController()) : GetWorld()->GetFirstPlayerController();
201   Выбор ветви — switch (ActionType)
203     Ветка EPhysicsStateAction::AddImpulseAtPosition
204       Вызывает BI->AddImpulseAtPosition(ActionDatas, ActionPosition, Timestamp, PlayerController)
205       Выходит из ближайшего цикла или switch — break;
206     Ветка EPhysicsStateAction::AddForceAtPosition
207       Вызывает BI->AddForceAtPosition(ActionDatas, ActionPosition, true, false, Timestamp, PlayerController)
208       Выходит из ближайшего цикла или switch — break;
209     Ветка EPhysicsStateAction::AddVelocityAtPosition
210       Вызывает BI->AddVelocityChangeImpulseAtLocation(ActionDatas, ActionPosition, Timestamp, PlayerController)
211       Выходит из ближайшего цикла или switch — break;
212     Ветка EPhysicsStateAction::AddLinearImpulse
213       Вызывает BI->AddImpulse(ActionDatas, false, Timestamp, PlayerController)
214       Выходит из ближайшего цикла или switch — break;
215     Ветка EPhysicsStateAction::AddForce
216       Вызывает BI->AddForce(ActionDatas, true, false, Timestamp, PlayerController)
217       Выходит из ближайшего цикла или switch — break;
218     Ветка EPhysicsStateAction::AddAcceleration
219       Вызывает BI->AddForce(ActionDatas, true, true, Timestamp, PlayerController)
220       Выходит из ближайшего цикла или switch — break;
221     Ветка EPhysicsStateAction::AddLinearVelocity
222       Вызывает BI->AddImpulse(ActionDatas, true, Timestamp, PlayerController)
223       Выходит из ближайшего цикла или switch — break;
224     Ветка EPhysicsStateAction::AddAngularImpulse
225       Вызывает BI->AddAngularImpulseInRadians(ActionDatas, false, Timestamp, PlayerController)
226       Выходит из ближайшего цикла или switch — break;
227     Ветка EPhysicsStateAction::AddTorque
228       Вызывает BI->AddTorqueInRadians(ActionDatas, true, false, Timestamp, PlayerController)
229       Выходит из ближайшего цикла или switch — break;
230     Ветка EPhysicsStateAction::AddAngularVelocity
231       Вызывает BI->AddAngularImpulseInRadians(ActionDatas, true, Timestamp, PlayerController)
232       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1321468"></a>

## UPawnNoiseEmitterComponent::UPawnNoiseEmitterComponent

Source/Runtime/Engine/Private/Components/PawnNoiseEmitterComponent.cpp, строка 11 · function

```
UPawnNoiseEmitterComponent::UPawnNoiseEmitterComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в NoiseLifetime значение 1.0f
15 Записывает в PrimaryComponentTick.bCanEverTick значение false
16 Записывает в bAIPerceptionSystemCompatibilityMode значение true
```

<a id="sym-1321469"></a>

## UPawnNoiseEmitterComponent::MakeNoise

Source/Runtime/Engine/Private/Components/PawnNoiseEmitterComponent.cpp, строка 20 · function

```
void UPawnNoiseEmitterComponent::MakeNoise(AActor * NoiseMaker,float Loudness,const FVector & NoiseLocation)
```

AST · строки 20–84

```
25 Объявляет — static bool bMakeNoiseLockHack = false;
26 Если (bMakeNoiseLockHack)
28   Завершает вызов без значения
31 Если (!NoiseMaker || Loudness <= 0.f)
33   Завершает вызов без значения
37 Объявляет — AActor* Owner = GetOwner();
38 Объявляет — APawn* PawnOwner = Cast<APawn>(Owner);
39 Если (PawnOwner == NULL)
41   Объявляет — AController* OwnerController = Cast<AController>(Owner);
42   Если (IsValid(OwnerController))
44     Записывает в PawnOwner значение OwnerController->GetPawn()
49 Если (!PawnOwner || !IsValidChecked(PawnOwner) || !PawnOwner->GetController())
51   Завершает вызов без значения
55 Если ( NoiseMaker == PawnOwner || ((PawnOwner->GetActorLocation() - NoiseLocation).SizeSquared() <= FMath::Square(PawnOwner->GetSimpleCollisionRadius())) )
59   Объявляет — const bool bNoiseExpired = (GetWorld()->GetTimeSeconds() - LastLocalNoiseTime) > NoiseLifetime;
60   Если (bNoiseExpired || Loudness >= LastLocalNoiseVolume)
62     Записывает в LastLocalNoiseVolume значение Loudness
63     Записывает в LastLocalNoiseTime значение GetWorld()->GetTimeSeconds()
67 Иначе
69   Объявляет — const bool bNoiseExpired = (GetWorld()->GetTimeSeconds() - LastRemoteNoiseTime) > NoiseLifetime;
70   Если (bNoiseExpired || Loudness >= LastRemoteNoiseVolume)
72     Записывает в LastRemoteNoiseVolume значение Loudness
73     Записывает в LastRemoteNoisePosition значение NoiseLocation
74     Записывает в LastRemoteNoiseTime значение GetWorld()->GetTimeSeconds()
78 Если (bAIPerceptionSystemCompatibilityMode)
80   Записывает в bMakeNoiseLockHack значение true
81   Вызывает NoiseMaker->MakeNoise(Loudness, PawnOwner, NoiseLocation)
82   Записывает в bMakeNoiseLockHack значение false
```

<a id="sym-1321470"></a>

## UPawnNoiseEmitterComponent::GetLastNoiseVolume

Source/Runtime/Engine/Private/Components/PawnNoiseEmitterComponent.cpp, строка 86 · function

```
float UPawnNoiseEmitterComponent::GetLastNoiseVolume(bool bSourceWithinNoiseEmitter) const
```

AST · строки 86–94

```
88 Если (bSourceWithinNoiseEmitter)
90   Возвращает LastLocalNoiseVolume
93 Возвращает LastRemoteNoiseVolume
```

<a id="sym-1321471"></a>

## UPawnNoiseEmitterComponent::GetLastNoiseTime

Source/Runtime/Engine/Private/Components/PawnNoiseEmitterComponent.cpp, строка 96 · function

```
float UPawnNoiseEmitterComponent::GetLastNoiseTime(bool bSourceWithinNoiseEmitter) const
```

AST · строки 96–104

```
98 Если (bSourceWithinNoiseEmitter)
100   Возвращает LastLocalNoiseTime
103 Возвращает LastRemoteNoiseTime
```

<a id="sym-1321472"></a>

## UPlatformEventsComponent::UPlatformEventsComponent

Source/Runtime/Engine/Private/Components/PlatformEventsComponent.cpp, строка 9 · function

```
UPlatformEventsComponent::UPlatformEventsComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1321473"></a>

## UPlatformEventsComponent::IsInLaptopMode

Source/Runtime/Engine/Private/Components/PlatformEventsComponent.cpp, строка 14 · function

```
bool UPlatformEventsComponent::IsInLaptopMode()
```

AST · строки 14–17

```
16 Возвращает (FPlatformMisc::GetConvertibleLaptopMode() == EConvertibleLaptopMode::Laptop)
```

<a id="sym-1321474"></a>

## UPlatformEventsComponent::IsInTabletMode

Source/Runtime/Engine/Private/Components/PlatformEventsComponent.cpp, строка 20 · function

```
bool UPlatformEventsComponent::IsInTabletMode()
```

AST · строки 20–23

```
22 Возвращает (FPlatformMisc::GetConvertibleLaptopMode() == EConvertibleLaptopMode::Tablet)
```

<a id="sym-1321475"></a>

## UPlatformEventsComponent::SupportsConvertibleLaptops

Source/Runtime/Engine/Private/Components/PlatformEventsComponent.cpp, строка 26 · function

```
bool UPlatformEventsComponent::SupportsConvertibleLaptops()
```

AST · строки 26–29

```
28 Возвращает (FPlatformMisc::GetConvertibleLaptopMode() != EConvertibleLaptopMode::NotSupported)
```

<a id="sym-1321476"></a>

## UPlatformEventsComponent::OnRegister

Source/Runtime/Engine/Private/Components/PlatformEventsComponent.cpp, строка 32 · function

```
void UPlatformEventsComponent::OnRegister()
```

AST · строки 32–37

```
34 Вызывает Super::OnRegister()
36 Вызывает FCoreDelegates::PlatformChangedLaptopMode.AddUObject(this, &UPlatformEventsComponent::HandlePlatformChangedLaptopMode)
```

<a id="sym-1321477"></a>

## UPlatformEventsComponent::OnUnregister

Source/Runtime/Engine/Private/Components/PlatformEventsComponent.cpp, строка 40 · function

```
void UPlatformEventsComponent::OnUnregister()
```

AST · строки 40–45

```
42 Вызывает Super::OnUnregister()
44 Вызывает FCoreDelegates::PlatformChangedLaptopMode.RemoveAll(this)
```

<a id="sym-1321478"></a>

## UPlatformEventsComponent::HandlePlatformChangedLaptopMode

Source/Runtime/Engine/Private/Components/PlatformEventsComponent.cpp, строка 48 · function

```
void UPlatformEventsComponent::HandlePlatformChangedLaptopMode(EConvertibleLaptopMode NewMode)
```

AST · строки 48–58

```
50 Если (NewMode == EConvertibleLaptopMode::Laptop)
52   Вызывает PlatformChangedToLaptopModeDelegate.Broadcast()
54 Иначе
54   Если (NewMode == EConvertibleLaptopMode::Tablet)
56     Вызывает PlatformChangedToTabletModeDelegate.Broadcast()
```

<a id="sym-1321479"></a>

## UPointLightComponent::UPointLightComponent

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 14 · function

```
UPointLightComponent::UPointLightComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–35

```
15 Инициализирует — : Super(ObjectInitializer)
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Если (!IsRunningCommandlet())
20     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> StaticTexture(TEXT("/Engine/EditorResources/LightIcons/S_LightPoint"));
21     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> DynamicTexture(TEXT("/Engine/EditorResources/LightIcons/S_LightPointMove"));
23     Записывает в StaticEditorTexture значение StaticTexture.Object
24     Записывает в StaticEditorTextureScale значение 0.5f
25     Записывает в DynamicEditorTexture значение DynamicTexture.Object
26     Записывает в DynamicEditorTextureScale значение 0.5f
30 Записывает в LightFalloffExponent значение 8.0f
31 Записывает в SourceRadius значение 0.0f
32 Записывает в SoftSourceRadius значение 0.0f
33 Записывает в SourceLength значение 0.0f
34 Записывает в bUseInverseSquaredFalloff значение true
```

<a id="sym-1321480"></a>

## IsPointLightSupported

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 37 · function

```
bool IsPointLightSupported(const UPointLightComponent * InLight)
```

AST · строки 37–48

```
39 Если (GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1 && InLight->IsMovable())
41   Если (!IsMobileDeferredShadingEnabled(GMaxRHIShaderPlatform))
44     Возвращает MobileForwardEnableLocalLights(GMaxRHIShaderPlatform)
47 Возвращает true
```

<a id="sym-1321481"></a>

## UPointLightComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 50 · function

```
FLightSceneProxy * UPointLightComponent::CreateSceneProxy() const
```

AST · строки 50–57

```
52 Если (IsPointLightSupported(this) && !IsPSOPrecaching())
54   Возвращает new FPointLightSceneProxy(this)
56 Возвращает nullptr
```

<a id="sym-1321482"></a>

## UPointLightComponent::PrecachePSOs

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 59 · function

```
void UPointLightComponent::PrecachePSOs()
```

AST · строки 59–65

```
61 Если (IsPointLightSupported(this))
63   Вызывает Super::PrecachePSOs()
```

<a id="sym-1321483"></a>

## UPointLightComponent::SetUseInverseSquaredFalloff

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 67 · function

```
void UPointLightComponent::SetUseInverseSquaredFalloff(bool bNewValue)
```

AST · строки 67–75

```
69 Если (AreDynamicDataChangesAllowed() && bUseInverseSquaredFalloff != bNewValue)
72   Записывает в bUseInverseSquaredFalloff значение bNewValue
73   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321484"></a>

## UPointLightComponent::SetLightFalloffExponent

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 77 · function

```
void UPointLightComponent::SetLightFalloffExponent(float NewLightFalloffExponent)
```

AST · строки 77–85

```
79 Если (AreDynamicDataChangesAllowed() && NewLightFalloffExponent != LightFalloffExponent)
82   Записывает в LightFalloffExponent значение NewLightFalloffExponent
83   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321485"></a>

## UPointLightComponent::SetInverseExposureBlend

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 87 · function

```
void UPointLightComponent::SetInverseExposureBlend(float NewInverseExposureBlend)
```

AST · строки 87–95

```
89 Если (AreDynamicDataChangesAllowed() && NewInverseExposureBlend != InverseExposureBlend)
92   Записывает в InverseExposureBlend значение NewInverseExposureBlend
93   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321486"></a>

## UPointLightComponent::SetSourceRadius

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 97 · function

```
void UPointLightComponent::SetSourceRadius(float NewValue)
```

AST · строки 97–105

```
99 Если (AreDynamicDataChangesAllowed() && SourceRadius != NewValue)
102   Записывает в SourceRadius значение NewValue
103   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321487"></a>

## UPointLightComponent::SetSoftSourceRadius

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 107 · function

```
void UPointLightComponent::SetSoftSourceRadius(float NewValue)
```

AST · строки 107–115

```
109 Если (AreDynamicDataChangesAllowed() && SoftSourceRadius != NewValue)
112   Записывает в SoftSourceRadius значение NewValue
113   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321488"></a>

## UPointLightComponent::SetSourceLength

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 117 · function

```
void UPointLightComponent::SetSourceLength(float NewValue)
```

AST · строки 117–125

```
119 Если (AreDynamicDataChangesAllowed() && SourceLength != NewValue)
122   Записывает в SourceLength значение NewValue
123   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321489"></a>

## UPointLightComponent::ComputeLightBrightness

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 127 · function

```
float UPointLightComponent::ComputeLightBrightness() const
```

AST · строки 127–157

```
129 Объявляет — float LightBrightness = Super::ComputeLightBrightness();
131 Если (bUseInverseSquaredFalloff)
133   Если (IntensityUnits == ELightUnits::Candelas)
135     Обновляет LightBrightness операцией *= с (100.f * 100.f)
137   Иначе
137     Если (IntensityUnits == ELightUnits::Nits)
140       Объявляет — float AreaInCm2 = (4 * UE_PI) * SourceRadius * (SourceRadius + 0.5f * SourceLength);
141       Обновляет LightBrightness операцией *= с AreaInCm2
143     Иначе
143       Если (IntensityUnits == ELightUnits::Lumens)
145         Обновляет LightBrightness операцией *= с (100.f * 100.f / 4 / UE_PI)
147       Иначе
147         Если (IntensityUnits == ELightUnits::EV)
149           Записывает в LightBrightness значение EV100ToLuminance(LightBrightness) * (100.f * 100.f)
151         Иначе
153           Обновляет LightBrightness операцией *= с 16
156 Возвращает LightBrightness
```

<a id="sym-1321490"></a>

## UPointLightComponent::SetLightBrightness

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 160 · function

```
void UPointLightComponent::SetLightBrightness(float InBrightness)
```

AST · строки 160–191

```
162 Если (bUseInverseSquaredFalloff)
164   Если (IntensityUnits == ELightUnits::Candelas)
166     Вызывает Super::SetLightBrightness(InBrightness / (100.f * 100.f))
168   Иначе
168     Если (IntensityUnits == ELightUnits::Nits)
171       Объявляет — float AreaInCm2 = (4 * UE_PI) * SourceRadius * (SourceRadius + 0.5f * SourceLength);
172       Вызывает Super::SetLightBrightness(InBrightness / AreaInCm2)
174     Иначе
174       Если (IntensityUnits == ELightUnits::Lumens)
176         Вызывает Super::SetLightBrightness(InBrightness / (100.f * 100.f / 4 / UE_PI))
178       Иначе
178         Если (IntensityUnits == ELightUnits::EV)
180           Вызывает Super::SetLightBrightness(LuminanceToEV100(InBrightness / (100.f * 100.f)))
182         Иначе
184           Вызывает Super::SetLightBrightness(InBrightness / 16)
187 Иначе
189   Вызывает Super::SetLightBrightness(InBrightness)
```

<a id="sym-1321491"></a>

## UPointLightComponent::GetLightType

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 197 · function

```
ELightComponentType UPointLightComponent::GetLightType() const
```

AST · строки 197–200

```
199 Возвращает LightType_Point
```

<a id="sym-1321492"></a>

## UPointLightComponent::GetUniformPenumbraSize

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 202 · function

```
float UPointLightComponent::GetUniformPenumbraSize() const
```

AST · строки 202–214

```
204 Если (LightmassSettings.bUseAreaShadowsForStationaryLight)
207   Возвращает 1.0f
209 Иначе
212   Возвращает FMath::Clamp(SourceRadius == 0 ? .05f : SourceRadius * .005f, .0001f, 1.0f)
```

<a id="sym-1321493"></a>

## UPointLightComponent::Serialize

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 216 · function

```
void UPointLightComponent::Serialize(FArchive & Ar)
```

AST · строки 216–234

```
218 Вызывает Super::Serialize(Ar)
220 Если (Ar.UEVer() < VER_UE4_INVERSE_SQUARED_LIGHTS_DEFAULT)
222   Записывает в bUseInverseSquaredFalloff значение InverseSquaredFalloff_DEPRECATED
225 Иначе
225   Если (Ar.UEVer() < VER_UE4_POINTLIGHT_SOURCE_ORIENTATION && SourceLength > UE_KINDA_SMALL_NUMBER && IESTexture == nullptr)
227     Вызывает AddLocalRotation( FRotator(-90.f, 0.f, 0.f) )
230 Если (Ar.IsLoading() && !bUseInverseSquaredFalloff)
232   Записывает в IntensityUnits значение ELightUnits::Unitless
```

<a id="sym-1321494"></a>

## UPointLightComponent::CanEditChange

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 238 · function

```
bool UPointLightComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 238–254

```
240 Если (InProperty)
242   Объявляет — FString PropertyName = InProperty->GetName();
243   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UPointLightComponent, LightFalloffExponent))
245     Возвращает !bUseInverseSquaredFalloff
247   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULocalLightComponent, IntensityUnits))
249     Возвращает bUseInverseSquaredFalloff
253 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1321495"></a>

## UPointLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 261 · function

```
void UPointLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 261–276

```
264 Записывает в LightFalloffExponent значение FMath::Max( (float)UE_KINDA_SMALL_NUMBER, LightFalloffExponent )
265 Записывает в SourceRadius значение FMath::Max(0.0f, SourceRadius)
266 Записывает в SoftSourceRadius значение FMath::Max(0.0f, SoftSourceRadius)
267 Записывает в SourceLength значение FMath::Max(0.0f, SourceLength)
268 Записывает в InverseExposureBlend значение FMath::Clamp(InverseExposureBlend, 0.0f, 1.0f)
270 Если (!bUseInverseSquaredFalloff)
272   Записывает в IntensityUnits значение ELightUnits::Unitless
275 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1321496"></a>

## UPointLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Private/Components/PointLightComponent.cpp, строка 279 · function

```
void UPointLightComponent::BuildSceneProxyDesc(const UPointLightComponent & InLightComponent,FPointLightSceneProxyDesc & OutProxyDesc)
```

AST · строки 279–288

```
281 Вызывает ULocalLightComponent::BuildSceneProxyDesc(InLightComponent, OutProxyDesc)
283 Записывает в OutProxyDesc.LightFalloffExponent значение InLightComponent.LightFalloffExponent
284 Записывает в OutProxyDesc.SourceRadius значение InLightComponent.SourceRadius
285 Записывает в OutProxyDesc.SoftSourceRadius значение InLightComponent.SoftSourceRadius
286 Записывает в OutProxyDesc.SourceLength значение InLightComponent.SourceLength
287 Записывает в OutProxyDesc.bUseInverseSquaredFalloff значение InLightComponent.bUseInverseSquaredFalloff
```

<a id="sym-1321497"></a>

## ALightmassPortal::ALightmassPortal

Source/Runtime/Engine/Private/Components/PortalComponent.cpp, строка 16 · function

```
ALightmassPortal::ALightmassPortal(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–53

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в PortalComponent значение CreateDefaultSubobject<ULightmassPortalComponent>(TEXT("PortalComponent"))
20 Вызывает PortalComponent->SetRelativeScale3D_Direct(FVector(10, 100, 100))
21 Записывает в RootComponent значение PortalComponent
22 Объявляет — UBoxComponent* DrawInfluenceBox = CreateDefaultSubobject<UBoxComponent>(TEXT("DrawBox0"));
23 Вызывает DrawInfluenceBox->SetupAttachment(GetPortalComponent())
24 Записывает в DrawInfluenceBox->bUseEditorCompositing значение true
25 Вызывает DrawInfluenceBox->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
26 Вызывает DrawInfluenceBox->InitBoxExtent(FVector(1, 1, 1))
27 Записывает в PortalComponent->PreviewBox значение DrawInfluenceBox
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
31   Если (!IsRunningCommandlet() && (SpriteComponent != nullptr))
34     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> DecalTexture; FConstructorStatics() : DecalTexture(TEXT("/Engine/EditorResources/S_PortalActorIcon2")) { } }
42     Объявляет — static FConstructorStatics ConstructorStatics;
44     Записывает в SpriteComponent->Sprite значение ConstructorStatics.DecalTexture.Get()
45     Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
46     Записывает в SpriteComponent->bHiddenInGame значение true
47     Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
48     Вызывает SpriteComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
49     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
50     Вызывает SpriteComponent->SetupAttachment(PortalComponent)
```

<a id="sym-1321498"></a>

## ALightmassPortal::ALightmassPortal::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/PortalComponent.cpp, строка 37 · function

```
ALightmassPortal::ALightmassPortal::FConstructorStatics::FConstructorStatics()
```

AST · строки 37–40

```
38 Инициализирует — : DecalTexture(TEXT("/Engine/EditorResources/S_PortalActorIcon2"))
39 Пустое тело функции.
```

<a id="sym-1321499"></a>

## ALightmassPortal::PostEditMove

Source/Runtime/Engine/Private/Components/PortalComponent.cpp, строка 56 · function

```
void ALightmassPortal::PostEditMove(bool bFinished)
```

AST · строки 56–62

```
58 Вызывает Super::PostEditMove(bFinished)
60 Записывает в PortalComponent->GetRelativeScale3D_DirectMutable().X значение 10
61 Вызывает PortalComponent->MarkRenderStateDirty()
```

<a id="sym-1321500"></a>

## ULightmassPortalComponent::ULightmassPortalComponent

Source/Runtime/Engine/Private/Components/PortalComponent.cpp, строка 65 · function

```
ULightmassPortalComponent::ULightmassPortalComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 65–69

```
66 Инициализирует — : Super(ObjectInitializer)
68 Записывает в Mobility значение EComponentMobility::Static
```

<a id="sym-1321501"></a>

## ULightmassPortalComponent::UpdatePreviewShape

Source/Runtime/Engine/Private/Components/PortalComponent.cpp, строка 71 · function

```
void ULightmassPortalComponent::UpdatePreviewShape()
```

AST · строки 71–77

```
73 Если (PreviewBox)
75   Вызывает PreviewBox->InitBoxExtent(FVector(1))
```

<a id="sym-1321502"></a>

## ULightmassPortalComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/PortalComponent.cpp, строка 79 · function

```
void ULightmassPortalComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 79–84

```
81 Вызывает Super::CreateRenderState_Concurrent(Context)
83 Вызывает UpdatePreviewShape()
```

<a id="sym-1321503"></a>

## ULightmassPortalComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/PortalComponent.cpp, строка 86 · function

```
void ULightmassPortalComponent::SendRenderTransform_Concurrent()
```

AST · строки 86–91

```
88 Вызывает UpdatePreviewShape()
90 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1321504"></a>

## UPoseableMeshComponent::UPoseableMeshComponent

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 16 · function

```
UPoseableMeshComponent::UPoseableMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–21

```
17 Инициализирует — : Super(ObjectInitializer) , bNeedsRefreshTransform (false)
19 Пустое тело функции.
```

<a id="sym-1321505"></a>

## UPoseableMeshComponent::AllocateTransformData

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 23 · function

```
bool UPoseableMeshComponent::AllocateTransformData()
```

AST · строки 23–51

```
26 Если ( Super::AllocateTransformData() )
28   Если (BoneSpaceTransforms.Num() != GetSkinnedAsset()->GetRefSkeleton().GetNum() )
30     Записывает в BoneSpaceTransforms значение GetSkinnedAsset()->GetRefSkeleton().GetRefBonePose()
32     Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
33     Вызывает RequiredBoneIndexArray.AddUninitialized(BoneSpaceTransforms.Num())
34     Цикл — for(int32 BoneIndex = 0; BoneIndex < BoneSpaceTransforms.Num(); ++BoneIndex)
36       Записывает в RequiredBoneIndexArray[BoneIndex] значение BoneIndex
39     Вызывает RequiredBones.InitializeTo(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *GetSkinnedAsset())
42   Вызывает FillComponentSpaceTransforms()
43   Вызывает FinalizeBoneTransform()
45   Возвращает true
48 Вызывает BoneSpaceTransforms.Empty()
50 Возвращает false
```

<a id="sym-1321506"></a>

## UPoseableMeshComponent::RefreshBoneTransforms

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 53 · function

```
void UPoseableMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction)
```

AST · строки 53–79

```
55 Вызывает SCOPE_CYCLE_COUNTER(STAT_RefreshBoneTransforms)
58 Если ( !GetSkinnedAsset())
60   Завершает вызов без значения
64 Если ( GetNumComponentSpaceTransforms() == 0 )
66   Завершает вызов без значения
70 Вызывает FillComponentSpaceTransforms()
71 Вызывает FinalizeBoneTransform()
73 Вызывает UpdateChildTransforms()
74 Вызывает UpdateBounds()
75 Вызывает MarkRenderTransformDirty()
76 Вызывает MarkRenderDynamicDataDirty()
78 Записывает в bNeedsRefreshTransform значение false
```

<a id="sym-1321507"></a>

## UPoseableMeshComponent::FillComponentSpaceTransforms

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 81 · function

```
void UPoseableMeshComponent::FillComponentSpaceTransforms()
```

AST · строки 81–139

```
83 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(FillComponentSpaceTransforms, IsRunningParallelEvaluation())
85 Если ( !GetSkinnedAsset())
87   Завершает вызов без значения
91 Если (BoneSpaceTransforms.Num() != GetSkinnedAsset()->GetRefSkeleton().GetNum())
93   Вызывает verify(AllocateTransformData())
97 Вызывает check( GetSkinnedAsset()->GetRefSkeleton().GetNum() == BoneSpaceTransforms.Num() )
98 Вызывает check( GetSkinnedAsset()->GetRefSkeleton().GetNum() == GetNumComponentSpaceTransforms())
99 Вызывает check( GetSkinnedAsset()->GetRefSkeleton().GetNum() == GetBoneVisibilityStates().Num() )
101 Объявляет — const int32 NumBones = BoneSpaceTransforms.Num();
103 Ветка препроцессора — #if DO_GUARD_SLOW
105   Объявляет — TArray<uint8, TInlineAllocator<256>> BoneProcessed;
106   Вызывает BoneProcessed.AddZeroed(NumBones)
109 Объявляет — FTransform* LocalTransformsData = BoneSpaceTransforms.GetData();
110 Объявляет — FTransform* SpaceBasesData = GetEditableComponentSpaceTransforms().GetData();
112 Записывает в GetEditableComponentSpaceTransforms()[0] значение BoneSpaceTransforms[0]
113 Ветка препроцессора — #if DO_GUARD_SLOW
114   Записывает в BoneProcessed[0] значение 1
117 Цикл — for(int32 BoneIndex=1; BoneIndex<BoneSpaceTransforms.Num(); BoneIndex++)
119   Вызывает FPlatformMisc::Prefetch(SpaceBasesData + BoneIndex)
121   Ветка препроцессора — #if DO_GUARD_SLOW
123     Записывает в BoneProcessed[BoneIndex] значение 1
126   Объявляет — const int32 ParentIndex = GetSkinnedAsset()->GetRefSkeleton().GetParentIndex(BoneIndex);
127   Вызывает FPlatformMisc::Prefetch(SpaceBasesData + ParentIndex)
129   Ветка препроцессора — #if DO_GUARD_SLOW
131     Вызывает checkSlow(BoneProcessed[ParentIndex] == 1)
133   Вызывает FTransform::Multiply(SpaceBasesData + BoneIndex, LocalTransformsData + BoneIndex, SpaceBasesData + ParentIndex)
135   Вызывает checkSlow(GetEditableComponentSpaceTransforms()[BoneIndex].IsRotationNormalized())
136   Вызывает checkSlow(!GetEditableComponentSpaceTransforms()[BoneIndex].ContainsNaN())
138 Записывает в bNeedToFlipSpaceBaseBuffers значение true
```

<a id="sym-1321508"></a>

## UPoseableMeshComponent::SetBoneTransformByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 141 · function

```
void UPoseableMeshComponent::SetBoneTransformByName(FName BoneName,const FTransform & InTransform,EBoneSpaces::Type BoneSpace)
```

AST · строки 141–175

```
143 Если ( !GetSkinnedAsset() || !RequiredBones.IsValid() )
145   Завершает вызов без значения
148 Вызывает check(!LeaderPoseComponent.IsValid())
150 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
151 Если (BoneIndex >=0 && BoneIndex < BoneSpaceTransforms.Num())
153   Записывает в BoneSpaceTransforms[BoneIndex] значение InTransform
158   Если (BoneSpace == EBoneSpaces::WorldSpace)
160     Вызывает BoneSpaceTransforms[BoneIndex].SetToRelativeTransform(GetComponentToWorld())
163   Объявляет — int32 ParentIndex = RequiredBones.GetParentBoneIndex(BoneIndex);
164   Если (ParentIndex >=0)
166     Объявляет — FA2CSPose CSPose;
167     Вызывает CSPose.AllocateLocalPoses(RequiredBones, BoneSpaceTransforms)
169     Вызывает BoneSpaceTransforms[BoneIndex].SetToRelativeTransform(CSPose.GetComponentSpaceTransform(ParentIndex))
172   Вызывает MarkRefreshTransformDirty()
```

<a id="sym-1321509"></a>

## UPoseableMeshComponent::SetBoneLocationByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 177 · function

```
void UPoseableMeshComponent::SetBoneLocationByName(FName BoneName,FVector InLocation,EBoneSpaces::Type BoneSpace)
```

AST · строки 177–182

```
179 Объявляет — FTransform CurrentTransform = GetBoneTransformByName(BoneName, BoneSpace);
180 Вызывает CurrentTransform.SetLocation(InLocation)
181 Вызывает SetBoneTransformByName(BoneName, CurrentTransform, BoneSpace)
```

<a id="sym-1321510"></a>

## UPoseableMeshComponent::SetBoneRotationByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 184 · function

```
void UPoseableMeshComponent::SetBoneRotationByName(FName BoneName,FRotator InRotation,EBoneSpaces::Type BoneSpace)
```

AST · строки 184–189

```
186 Объявляет — FTransform CurrentTransform = GetBoneTransformByName(BoneName, BoneSpace);
187 Вызывает CurrentTransform.SetRotation(FQuat(InRotation))
188 Вызывает SetBoneTransformByName(BoneName, CurrentTransform, BoneSpace)
```

<a id="sym-1321511"></a>

## UPoseableMeshComponent::SetBoneScaleByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 191 · function

```
void UPoseableMeshComponent::SetBoneScaleByName(FName BoneName,FVector InScale3D,EBoneSpaces::Type BoneSpace)
```

AST · строки 191–196

```
193 Объявляет — FTransform CurrentTransform = GetBoneTransformByName(BoneName, BoneSpace);
194 Вызывает CurrentTransform.SetScale3D(InScale3D)
195 Вызывает SetBoneTransformByName(BoneName, CurrentTransform, BoneSpace)
```

<a id="sym-1321512"></a>

## GetBoneTransformByNameHelper

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 199 · function

```
FTransform GetBoneTransformByNameHelper(FName BoneName,EBoneSpaces::Type BoneSpace,FBoneContainer & RequiredBones,CompType * Component)
```

AST · строки 199–225

```
201 Объявляет — int32 BoneIndex = Component->GetBoneIndex(BoneName);
202 Если (BoneIndex == INDEX_NONE)
204   Объявляет — FString Message = FString::Printf(TEXT("Invalid Bone Name '%s'"), *BoneName.ToString());
205   Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
206   Возвращает FTransform()
214 Объявляет — FA2CSPose CSPose;
215 Вызывает CSPose.AllocateLocalPoses(RequiredBones, Component->GetBoneSpaceTransforms())
217 Если (BoneSpace == EBoneSpaces::ComponentSpace)
219   Возвращает CSPose.GetComponentSpaceTransform(BoneIndex)
221 Иначе
223   Возвращает CSPose.GetComponentSpaceTransform(BoneIndex) * Component->GetComponentTransform()
```

<a id="sym-1321513"></a>

## UPoseableMeshComponent::GetBoneTransformByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 227 · function

```
FTransform UPoseableMeshComponent::GetBoneTransformByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

AST · строки 227–252

```
229 Если ( !GetSkinnedAsset() || !RequiredBones.IsValid() )
231   Возвращает FTransform()
234 Объявляет — USkinnedMeshComponent* MPCPtr = LeaderPoseComponent.Get();
235 Если (MPCPtr)
237   Если (USkeletalMeshComponent* SMC = Cast<USkeletalMeshComponent>(MPCPtr))
239     Если (UAnimInstance* AnimInstance = SMC->GetAnimInstance())
241       Возвращает GetBoneTransformByNameHelper(BoneName, BoneSpace, AnimInstance->GetRequiredBones(), SMC)
243     Объявляет — FString Message = FString::Printf(TEXT("Cannot return valid bone transform. Leader Pose Component has no anim instance"));
244     Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
245     Возвращает FTransform()
247   Объявляет — FString Message = FString::Printf(TEXT("Cannot return valid bone transform. Leader Pose Component is not of type USkeletalMeshComponent"));
248   Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
249   Возвращает FTransform()
251 Возвращает GetBoneTransformByNameHelper(BoneName, BoneSpace, RequiredBones, this)
```

<a id="sym-1321514"></a>

## UPoseableMeshComponent::GetBoneLocationByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 254 · function

```
FVector UPoseableMeshComponent::GetBoneLocationByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

AST · строки 254–258

```
256 Объявляет — FTransform CurrentTransform = GetBoneTransformByName(BoneName, BoneSpace);
257 Возвращает CurrentTransform.GetLocation()
```

<a id="sym-1321515"></a>

## UPoseableMeshComponent::GetBoneRotationByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 260 · function

```
FRotator UPoseableMeshComponent::GetBoneRotationByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

AST · строки 260–264

```
262 Объявляет — FTransform CurrentTransform = GetBoneTransformByName(BoneName, BoneSpace);
263 Возвращает FRotator(CurrentTransform.GetRotation())
```

<a id="sym-1321516"></a>

## UPoseableMeshComponent::GetBoneScaleByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 266 · function

```
FVector UPoseableMeshComponent::GetBoneScaleByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

AST · строки 266–270

```
268 Объявляет — FTransform CurrentTransform = GetBoneTransformByName(BoneName, BoneSpace);
269 Возвращает CurrentTransform.GetScale3D()
```

<a id="sym-1321517"></a>

## UPoseableMeshComponent::ResetBoneTransformByName

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 272 · function

```
void UPoseableMeshComponent::ResetBoneTransformByName(FName BoneName)
```

AST · строки 272–289

```
274 Если ( !GetSkinnedAsset())
276   Завершает вызов без значения
279 Объявляет — const int32 BoneIndex = GetBoneIndex(BoneName);
280 Если ( BoneIndex != INDEX_NONE )
282   Записывает в BoneSpaceTransforms[BoneIndex] значение GetSkinnedAsset()->GetRefSkeleton().GetRefBonePose()[BoneIndex]
284 Иначе
286   Объявляет — FString Message = FString::Printf(TEXT("Invalid Bone Name '%s'"), *BoneName.ToString());
287   Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
```

<a id="sym-1321518"></a>

## UPoseableMeshComponent::CopyPoseFromSkeletalComponent

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 291 · function

```
void UPoseableMeshComponent::CopyPoseFromSkeletalComponent(USkeletalMeshComponent * InComponentToCopy)
```

AST · строки 291–331

```
293 Если (RequiredBones.IsValid())
295   Объявляет — TArray<FTransform> LocalTransforms = InComponentToCopy->GetBoneSpaceTransforms();
296   Если (LocalTransforms.IsEmpty())
298     Завершает вызов без значения
301   Если (this->GetSkinnedAsset() == InComponentToCopy->GetSkinnedAsset() && LocalTransforms.Num() == BoneSpaceTransforms.Num())
305     Вызывает Exchange(BoneSpaceTransforms, LocalTransforms)
307   Иначе
312     Записывает в BoneSpaceTransforms значение GetSkinnedAsset()->GetRefSkeleton().GetRefBonePose()
315     Объявляет — const int32 NumSourceBones = InComponentToCopy->GetSkinnedAsset()->GetRefSkeleton().GetNum();
317     Цикл — for(int32 SourceBoneIndex = 0 ; SourceBoneIndex < NumSourceBones ; ++SourceBoneIndex)
319       Объявляет — const FName SourceBoneName = InComponentToCopy->GetBoneName(SourceBoneIndex);
320       Объявляет — const int32 TargetBoneIndex = GetBoneIndex(SourceBoneName);
322       Если (TargetBoneIndex != INDEX_NONE)
324         Записывает в BoneSpaceTransforms[TargetBoneIndex] значение LocalTransforms[SourceBoneIndex]
329   Вызывает MarkRefreshTransformDirty()
```

<a id="sym-1321519"></a>

## UPoseableMeshComponent::ShouldUpdateTransform

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 333 · function

```
bool UPoseableMeshComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

AST · строки 333–337

```
336 Возвращает Super::ShouldUpdateTransform(bLODHasChanged) || bNeedsRefreshTransform
```

<a id="sym-1321520"></a>

## UPoseableMeshComponent::MarkRefreshTransformDirty

Source/Runtime/Engine/Private/Components/PoseableMeshComponent.cpp, строка 339 · function

```
void UPoseableMeshComponent::MarkRefreshTransformDirty()
```

Выполняет присваивание bNeedsRefreshTransform из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в bNeedsRefreshTransform значение true
```

<a id="sym-1321521"></a>

## UPostProcessComponent::UPostProcessComponent

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 16 · function

```
UPostProcessComponent::UPostProcessComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–24

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bEnabled значение true
20 Записывает в BlendRadius значение 100.0f
21 Записывает в BlendWeight значение 1.0f
22 Записывает в Priority значение 0
23 Записывает в bUnbound значение 1
```

<a id="sym-1321522"></a>

## UPostProcessComponent::OnRegister

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 26 · function

```
void UPostProcessComponent::OnRegister()
```

AST · строки 26–30

```
28 Вызывает Super::OnRegister()
29 Вызывает GetWorld()->AddPostProcessVolume(this)
```

<a id="sym-1321523"></a>

## UPostProcessComponent::OnUnregister

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 32 · function

```
void UPostProcessComponent::OnUnregister()
```

AST · строки 32–36

```
34 Вызывает Super::OnUnregister()
35 Вызывает GetWorld()->RemovePostProcessVolume(this)
```

<a id="sym-1321524"></a>

## UPostProcessComponent::Serialize

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 38 · function

```
void UPostProcessComponent::Serialize(FArchive & Ar)
```

AST · строки 38–48

```
40 Вызывает Super::Serialize(Ar)
42 Если (Ar.IsLoading())
44   Ветка препроцессора — #if WITH_EDITORONLY_DATA
45     Вызывает Settings.OnAfterLoad()
```

<a id="sym-1321525"></a>

## UPostProcessComponent::GetPostProcessBounds

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 50 · function

```
TOptional<FBoxSphereBounds> UPostProcessComponent::GetPostProcessBounds() const
```

AST · строки 50–76

```
52 Если (!bUnbound)
54   Объявляет — TArray<Chaos::FPhysicsObjectHandle> VolumeBoundsPhysicsObjects {};
55   Если (VolumeBoundsMesh && VolumeBoundsMesh->PhysicsObjectsAccessor)
57     Записывает в VolumeBoundsPhysicsObjects значение VolumeBoundsMesh->PhysicsObjectsAccessor()
60   Если (!VolumeBoundsPhysicsObjects.IsEmpty())
62     Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(VolumeBoundsPhysicsObjects);
63     Объявляет — FBox BoxBounds = Interface->GetWorldBounds(VolumeBoundsPhysicsObjects);
64     Возвращает FBoxSphereBounds(BoxBounds)
66   Иначе
66     Если (const UPrimitiveComponent* Primitive = Cast<UPrimitiveComponent>(GetAttachParent()))
68       Возвращает Primitive->GetBounds()
70     Иначе
70       Если (const UShapeComponent* Shape = Cast<UShapeComponent>(GetAttachParent()))
72         Возвращает Shape->GetBounds()
75 Возвращает NullOpt
```

<a id="sym-1321526"></a>

## UPostProcessComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 78 · function

```
void UPostProcessComponent::PostInitProperties()
```

AST · строки 78–88

```
80 Вызывает Super::PostInitProperties()
82 Ветка препроцессора — #if WITH_EDITOR
83   Если (!IsTemplate() && !VolumeGuid.IsValid())
85     Записывает в VolumeGuid значение FGuid::NewDeterministicGuid(GetPathName())
```

<a id="sym-1321527"></a>

## IsGuaranteedManifoldGeometry

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 93 · function

```
bool IsGuaranteedManifoldGeometry(const Chaos::FImplicitObject * Geometry)
```

AST · строки 93–129

```
95 Если (!Geometry)
97   Возвращает false
99 Иначе
99   Если (const Chaos::FImplicitObjectInstanced* ObjInstanced = Geometry->AsA<Chaos::FImplicitObjectInstanced>())
101     Возвращает IsGuaranteedManifoldGeometry(ObjInstanced->GetInnerObject().Get())
103   Иначе
103     Если (const Chaos::FImplicitObjectScaled* ObjScaled = Geometry->AsA<Chaos::FImplicitObjectScaled>())
105       Возвращает IsGuaranteedManifoldGeometry(ObjScaled->GetInnerObject().Get())
107     Иначе
107       Если (const Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>* ObjTransformed = Geometry->AsA<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>())
109         Возвращает IsGuaranteedManifoldGeometry(ObjTransformed->GetGeometry())
111       Иначе
111         Если (const Chaos::FImplicitObjectUnion* ObjUnion = Geometry->AsA<Chaos::FImplicitObjectUnion>())
113           Перебор — for (const Chaos::FImplicitObject* Element : ObjUnion->GetObjects())
115             Если (!IsGuaranteedManifoldGeometry(Element))
117               Возвращает false
120           Возвращает true
122         Иначе
122           Если (Geometry->IsConvex() || Geometry->IsA<Chaos::FLevelSet>() || Geometry->IsA<Chaos::FMLLevelSet>())
126             Возвращает true
128 Возвращает false
```

<a id="sym-1321528"></a>

## VisitGuaranteedManifoldGeometry

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 132 · function

```
void VisitGuaranteedManifoldGeometry(TArray<Chaos::FPhysicsObjectHandle> & PhysicsObjects,TVisitor Visitor)
```

AST · строки 132–144

```
134 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(PhysicsObjects);
135 Вызывает Interface->VisitEveryShape(PhysicsObjects, [Visitor](const Chaos::FConstPhysicsObjectHandle Handle, Chaos::TThreadShapeInstance<Chaos::EThreadContext::External>* ShapeInstance) -> bool { const Chaos::FImplicitObjectRef Geometry = ShapeInstance->GetGeometry(); if (IsGuaranteedManifoldGeometry(Geometry)) { Visitor(Handle, Geometry); } return false; })
```

<a id="sym-1321529"></a>

## VisitGuaranteedManifoldGeometry::__anon84379d850102

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 136 · function

```
bool VisitGuaranteedManifoldGeometry::__anon84379d850102(const Chaos::FConstPhysicsObjectHandle Handle, Chaos::TThreadShapeInstance<Chaos::EThreadContext::External>* ShapeInstance)
```

Лямбда AST · строки 136–143

```
135 Захват лямбды — [Visitor]
137 Объявляет — const Chaos::FImplicitObjectRef Geometry = ShapeInstance->GetGeometry();
138 Если (IsGuaranteedManifoldGeometry(Geometry))
140   Вызывает Visitor(Handle, Geometry)
142 Возвращает false
```

<a id="sym-1321530"></a>

## FindApproximateDistanceTo

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 146 · function

```
FClosestPhysicsObjectResult FindApproximateDistanceTo(TArray<Chaos::FPhysicsObjectHandle> & PhysicsObjects,FVector WorldLocation,FLockedReadPhysicsObjectExternalInterface & Interface)
```

AST · строки 146–168

```
148 Объявляет — FClosestPhysicsObjectResult AggregateResult {};
149 Вызывает VisitGuaranteedManifoldGeometry(PhysicsObjects, [&AggregateResult, &Interface, WorldLocation](const Chaos::FConstPhysicsObjectHandle Object, const Chaos::FImplicitObjectRef Geometry) { const FTransform WorldTransform = Interface->GetTransform(Object); const FVector LocalLocation = WorldTransform.InverseTransformPosition(WorldLocation); FClosestPhysicsObjectResult Result; Result.PhysicsObject = const_cast<Chaos::FPhysicsObjectHandle>(Object); Chaos::FVec3 Normal; Result.ClosestDistance = static_cast<double>(Geometry->PhiWithNormal(LocalLocation, Normal)); Result.ClosestLocation = WorldTransform.TransformPosition(LocalLocation - Result.ClosestDistance * Normal); if (!AggregateResult || Result.ClosestDistance < AggregateResult.ClosestDistance) { AggregateResult = Result; } })
167 Возвращает AggregateResult
```

<a id="sym-1321531"></a>

## FindApproximateDistanceTo::__anon84379d850202

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 150 · function

```
FindApproximateDistanceTo::__anon84379d850202(const Chaos::FConstPhysicsObjectHandle Object, const Chaos::FImplicitObjectRef Geometry)
```

Лямбда AST · строки 150–166

```
149 Захват лямбды — [&AggregateResult, &Interface, WorldLocation]
151 Объявляет — const FTransform WorldTransform = Interface->GetTransform(Object);
152 Объявляет — const FVector LocalLocation = WorldTransform.InverseTransformPosition(WorldLocation);
154 Объявляет — FClosestPhysicsObjectResult Result;
156 Записывает в Result.PhysicsObject значение const_cast<Chaos::FPhysicsObjectHandle>(Object)
158 Объявляет — Chaos::FVec3 Normal;
159 Записывает в Result.ClosestDistance значение static_cast<double>(Geometry->PhiWithNormal(LocalLocation, Normal))
160 Записывает в Result.ClosestLocation значение WorldTransform.TransformPosition(LocalLocation - Result.ClosestDistance * Normal)
162 Если (!AggregateResult || Result.ClosestDistance < AggregateResult.ClosestDistance)
164   Записывает в AggregateResult значение Result
```

<a id="sym-1321532"></a>

## UPostProcessComponent::EncompassesPoint

Source/Runtime/Engine/Private/Components/PostProcessComponent.cpp, строка 170 · function

```
bool UPostProcessComponent::EncompassesPoint(FVector Point,float SphereRadius,float * OutDistanceToPoint)
```

AST · строки 170–259

```
172 Объявляет — const TOptional<FBoxSphereBounds> PPBounds = GetPostProcessBounds();
173 Если (!PPBounds.IsSet())
175   Если (OutDistanceToPoint)
177     Записывает в *OutDistanceToPoint значение 0
179   Возвращает true
182 Объявляет — const bool bCouldBeInBlendingRange = PPBounds->GetBox().ExpandBy(BlendRadius + SphereRadius).IsInsideOrOn(Point);
183 Если (!bCouldBeInBlendingRange)
185   Если (OutDistanceToPoint)
187     Записывает в *OutDistanceToPoint значение FLT_MAX
189   Возвращает false
192 Объявляет — TArray<Chaos::FPhysicsObjectHandle> ActiveVolumeBoundsPhysicsObjects;
193 Если (VolumeBoundsMesh && VolumeBoundsMesh->PhysicsObjectsAccessor)
195   Записывает в ActiveVolumeBoundsPhysicsObjects значение VolumeBoundsMesh->PhysicsObjectsAccessor()
197 Иначе
197   Если (UPrimitiveComponent* ParentPrimitive = Cast<UPrimitiveComponent>(GetAttachParent()))
199     Записывает в ActiveVolumeBoundsPhysicsObjects значение ParentPrimitive->GetAllPhysicsObjects()
202 Если (!ActiveVolumeBoundsPhysicsObjects.IsEmpty())
204   Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(ActiveVolumeBoundsPhysicsObjects);
205   Объявляет — FClosestPhysicsObjectResult QueryResult = FindApproximateDistanceTo(ActiveVolumeBoundsPhysicsObjects, Point, Interface);
206   Объявляет — float Distance = FMath::Max(0.0f, static_cast<float>(QueryResult.ClosestDistance));
207   Если (QueryResult.PhysicsObject == nullptr)
209     Если (OutDistanceToPoint)
211       Записывает в *OutDistanceToPoint значение FLT_MAX
213     Возвращает false
215   Если (OutDistanceToPoint)
217     Записывает в *OutDistanceToPoint значение Distance
219   Возвращает Distance <= SphereRadius
221 Иначе
221   Если (UShapeComponent* ParentShape = Cast<UShapeComponent>(GetAttachParent()))
223     Объявляет — float Distance = -1.f;
225     Объявляет — FVector ClosestPoint;
226     Объявляет — float DistanceSq = -1.f;
228     Если (ParentShape->GetSquaredDistanceToCollision(Point, DistanceSq, ClosestPoint))
230       Записывает в Distance значение FMath::Sqrt(DistanceSq)
232     Иначе
234       Объявляет — FBoxSphereBounds SphereBounds = ParentShape->CalcBounds(ParentShape->GetComponentTransform());
235       Если (ParentShape->IsA<USphereComponent>())
237         Объявляет — const FSphere& Sphere = SphereBounds.GetSphere();
238         Объявляет — const FVector& Dist = Sphere.Center - Point;
239         Записывает в Distance значение FMath::Max(0.0f, Dist.Size() - Sphere.W)
241       Иначе
243         Записывает в Distance значение FMath::Sqrt(SphereBounds.GetBox().ComputeSquaredDistanceToPoint(Point))
247     Если (OutDistanceToPoint)
249       Записывает в *OutDistanceToPoint значение Distance
252     Возвращает Distance >= 0.f && Distance <= SphereRadius
254 Если (OutDistanceToPoint != nullptr)
256   Записывает в *OutDistanceToPoint значение 0
258 Возвращает true
```

<a id="sym-1321533"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 94 · prototype

```
CSV_DEFINE_CATEGORY(PrimitiveComponent,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1321534"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 106 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPrimitiveComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321535"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 173 · prototype

```
DEFINE_STAT(STAT_BeginComponentOverlap)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1321536"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 174 · prototype

```
DEFINE_STAT(STAT_MoveComponent_FastOverlap)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1321537"></a>

## FOverlapInfo::FOverlapInfo

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 179 · function

```
FOverlapInfo::FOverlapInfo(UPrimitiveComponent * InComponent,int32 InBodyIndex)
```

AST · строки 179–188

```
180 Инициализирует — : bFromSweep(false)
182 Если (InComponent)
184   Записывает в OverlapInfo.HitObjectHandle значение FActorInstanceHandle(InComponent->GetOwner(), InComponent, InBodyIndex)
186 Записывает в OverlapInfo.Component значение InComponent
187 Записывает в OverlapInfo.Item значение InBodyIndex
```

<a id="sym-1321538"></a>

## IndexOfOverlapFast

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 192 · function

```
int32 IndexOfOverlapFast(const TArray<FOverlapInfo,AllocatorType> & OverlapArray,const FOverlapInfo & SearchItem)
```

AST · строки 192–195

```
194 Возвращает OverlapArray.IndexOfByPredicate(FFastOverlapInfoCompare(SearchItem))
```

<a id="sym-1321539"></a>

## IndexOfOverlapFast

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 199 · function

```
int32 IndexOfOverlapFast(const TArray<const FOverlapInfo *,AllocatorType> & OverlapPtrArray,const FOverlapInfo * SearchItem)
```

AST · строки 199–202

```
201 Возвращает OverlapPtrArray.IndexOfByPredicate(FFastOverlapInfoCompare(*SearchItem))
```

<a id="sym-1321540"></a>

## AddUniqueOverlapFast

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 206 · function

```
void AddUniqueOverlapFast(TArray<FOverlapInfo,AllocatorType> & OverlapArray,FOverlapInfo & NewOverlap)
```

AST · строки 206–212

```
208 Если (IndexOfOverlapFast(OverlapArray, NewOverlap) == INDEX_NONE)
210   Вызывает OverlapArray.Add(NewOverlap)
```

<a id="sym-1321541"></a>

## AddUniqueOverlapFast

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 215 · function

```
void AddUniqueOverlapFast(TArray<FOverlapInfo,AllocatorType> & OverlapArray,FOverlapInfo && NewOverlap)
```

AST · строки 215–221

```
217 Если (IndexOfOverlapFast(OverlapArray, NewOverlap) == INDEX_NONE)
219   Вызывает OverlapArray.Add(NewOverlap)
```

<a id="sym-1321542"></a>

## CanComponentsGenerateOverlap

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 224 · function

```
bool CanComponentsGenerateOverlap(const UPrimitiveComponent * MyComponent,UPrimitiveComponent * OtherComp)
```

AST · строки 224–231

```
226 Возвращает OtherComp && OtherComp->GetGenerateOverlapEvents() && MyComponent && MyComponent->GetGenerateOverlapEvents() && MyComponent->GetCollisionResponseToComponent(OtherComp) == ECR_Overlap
```

<a id="sym-1321543"></a>

## FPredicateFilterCanOverlap::FPredicateFilterCanOverlap

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 236 · function

```
FPredicateFilterCanOverlap::FPredicateFilterCanOverlap(const UPrimitiveComponent & OwningComponent)
```

AST · строки 236–239

```
237 Инициализирует — : MyComponent(OwningComponent)
238 Пустое тело функции.
```

<a id="sym-1321544"></a>

## FPredicateFilterCanOverlap::operator () 

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 241 · function

```
bool FPredicateFilterCanOverlap::operator () (const FOverlapInfo & Info) const
```

AST · строки 241–244

```
243 Возвращает CanComponentsGenerateOverlap(&MyComponent, Info.OverlapInfo.GetComponent())
```

<a id="sym-1321545"></a>

## FPredicateFilterCannotOverlap::FPredicateFilterCannotOverlap

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 253 · function

```
FPredicateFilterCannotOverlap::FPredicateFilterCannotOverlap(const UPrimitiveComponent & OwningComponent)
```

AST · строки 253–256

```
254 Инициализирует — : MyComponent(OwningComponent)
255 Пустое тело функции.
```

<a id="sym-1321546"></a>

## FPredicateFilterCannotOverlap::operator () 

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 258 · function

```
bool FPredicateFilterCannotOverlap::operator () (const FOverlapInfo & Info) const
```

AST · строки 258–261

```
260 Возвращает !CanComponentsGenerateOverlap(&MyComponent, Info.OverlapInfo.GetComponent())
```

<a id="sym-1321547"></a>

## GetPointersToArrayData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 269 · function

```
void GetPointersToArrayData(TArray<const ElementType *,AllocatorType1> & Pointers,const TArray<ElementType,AllocatorType2> & DataArray)
```

AST · строки 269–277

```
271 Объявляет — const int32 NumItems = DataArray.Num();
272 Вызывает Pointers.SetNumUninitialized(NumItems)
273 Цикл — for (int32 i=0; i < NumItems; i++)
275   Записывает в Pointers[i] значение &(DataArray[i])
```

<a id="sym-1321548"></a>

## GetPointersToArrayData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 280 · function

```
void GetPointersToArrayData(TArray<const ElementType *,AllocatorType1> & Pointers,const TArrayView<const ElementType> & DataArray)
```

AST · строки 280–288

```
282 Объявляет — const int32 NumItems = DataArray.Num();
283 Вызывает Pointers.SetNumUninitialized(NumItems)
284 Цикл — for (int32 i=0; i < NumItems; i++)
286   Записывает в Pointers[i] значение &(DataArray[i])
```

<a id="sym-1321549"></a>

## GetPointersToArrayDataByPredicate

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 292 · function

```
void GetPointersToArrayDataByPredicate(TArray<const ElementType *,AllocatorType1> & Pointers,const TArray<ElementType,AllocatorType2> & DataArray,PredicateT Predicate)
```

AST · строки 292–302

```
294 Вызывает Pointers.Reserve(Pointers.Num() + DataArray.Num())
295 Перебор — for (const ElementType& Item : DataArray)
297   Если (Invoke(Predicate, Item))
299     Вызывает Pointers.Add(&Item)
```

<a id="sym-1321550"></a>

## GetPointersToArrayDataByPredicate

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 305 · function

```
void GetPointersToArrayDataByPredicate(TArray<const ElementType *,AllocatorType1> & Pointers,const TArrayView<const ElementType> & DataArray,PredicateT Predicate)
```

AST · строки 305–315

```
307 Вызывает Pointers.Reserve(Pointers.Num() + DataArray.Num())
308 Перебор — for (const ElementType& Item : DataArray)
310   Если (Invoke(Predicate, Item))
312     Вызывает Pointers.Add(&Item)
```

<a id="sym-1321551"></a>

## UPrimitiveComponent::UPrimitiveComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 325 · function

```
UPrimitiveComponent::UPrimitiveComponent(FVTableHelper & Helper)
```

AST · строки 325–325

```
325 Инициализирует — : Super(Helper)
325 Пустое тело функции.
```

<a id="sym-1321552"></a>

## UPrimitiveComponent::~UPrimitiveComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 328 · prototype

```
UPrimitiveComponent::~UPrimitiveComponent()
```

Явное объявление · строки 328–328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1321553"></a>

## UPrimitiveComponent::UPrimitiveComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 331 · function

```
UPrimitiveComponent::UPrimitiveComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 331–439

```
332 Инициализирует — : Super(ObjectInitializer)
334 Записывает в OcclusionBoundsSlack значение 0.f
335 Записывает в BoundsScale значение 1.0f
336 Записывает в MinDrawDistance значение 0.0f
337 Записывает в DepthPriorityGroup значение SDPG_World
338 Записывает в bAllowCullDistanceVolume значение true
339 Записывает в bUseAsOccluder значение false
340 Записывает в bReceivesDecals значение true
341 Записывает в CastShadow значение false
342 Записывает в bEmissiveLightSource значение false
343 Записывает в bCastDynamicShadow значение true
344 Записывает в bAffectDynamicIndirectLighting значение true
345 Записывает в bAffectDistanceFieldLighting значение true
346 Записывает в bCastStaticShadow значение true
347 Записывает в ShadowCacheInvalidationBehavior значение EShadowCacheInvalidationBehavior::Auto
348 Записывает в bCastVolumetricTranslucentShadow значение false
349 Записывает в bCastContactShadow значение true
350 Записывает в IndirectLightingCacheQuality значение ILCQ_Point
351 Записывает в bStaticWhenNotMoveable значение true
352 Записывает в bSelectable значение true
353 Записывает в bWantsEditorEffects значение false
354 Ветка препроцессора — #if WITH_EDITORONLY_DATA
355   Записывает в bConsiderForActorPlacementWhenHidden значение false
357 Записывает в bFillCollisionUnderneathForNavmesh значение false
358 Записывает в bRasterizeAsFilledConvexVolume значение false
359 Записывает в AlwaysLoadOnClient значение true
360 Записывает в AlwaysLoadOnServer значение true
361 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
362 Записывает в bAlwaysCreatePhysicsState значение false
363 Записывает в bVisibleInReflectionCaptures значение true
364 Записывает в bVisibleInRealTimeSkyCaptures значение true
365 Записывает в bVisibleInRayTracing значение true
366 Записывает в bVisibleInReflections значение true
367 Записывает в bRenderInMainPass значение true
368 Записывает в bRenderInDepthPass значение true
369 Записывает в VisibilityId значение INDEX_NONE
370 Ветка препроцессора — #if WITH_EDITORONLY_DATA
371   Записывает в CanBeCharacterBase_DEPRECATED значение ECB_Yes
373 Записывает в CanCharacterStepUpOn значение ECB_Yes
374 Записывает в CustomDepthStencilValue значение 0
375 Записывает в CustomDepthStencilWriteMask значение ERendererStencilMask::ERSM_Default
376 Записывает в RayTracingGroupId значение FPrimitiveSceneProxy::InvalidRayTracingGroupId
377 Записывает в RayTracingGroupCullingPriority значение ERayTracingGroupCullingPriority::CP_4_DEFAULT
378 Записывает в bRayTracingFarField значение false
379 Записывает в bLumenHeightfield значение false
381 Записывает в LDMaxDrawDistance значение 0.f
382 Записывает в CachedMaxDrawDistance значение 0.f
384 Записывает в bEnableAutoLODGeneration значение true
385 Записывает в HLODBatchingPolicy значение EHLODBatchingPolicy::None
386 Записывает в ExcludeFromHLODLevels значение 0
388 Ветка препроцессора — #if WITH_EDITORONLY_DATA
389   Записывает в bUseMaxLODAsImposter_DEPRECATED значение false
390   Записывает в bBatchImpostersAsInstances_DEPRECATED значение false
392 Записывает в bIsValidTextureStreamingBuiltData значение false
393 Записывает в bNeverDistanceCull значение false
395 Записывает в bUseEditorCompositing значение false
396 Записывает в bIsBeingMovedByEditor значение false
398 Вызывает SetGenerateOverlapEvents(true)
399 Записывает в bMultiBodyOverlap значение false
400 Записывает в bReturnMaterialOnMove значение false
401 Записывает в bCanEverAffectNavigation значение false
402 Записывает в bNavigationRelevant значение false
404 Записывает в bWantsOnUpdateTransform значение true
406 Записывает в bCachedAllCollideableDescendantsRelative значение false
407 Вызывает SetAttachedToStreamingManagerAsStatic(false)
408 Вызывает SetAttachedToStreamingManagerAsDynamic(false)
409 Вызывает SetHandledByStreamingManagerAsDynamic(false)
410 Вызывает SetIgnoreStreamingManagerUpdate(false)
411 Записывает в bBulkReregister значение false
412 Записывает в LastCheckedAllCollideableDescendantsTime значение 0.f
414 Вызывает PSOPrecacheComponentData.Reset()
416 Записывает в bApplyImpulseOnDamage значение true
417 Записывает в bReplicatePhysicsToAutonomousProxy значение true
419 Записывает в bReceiveMobileCSMShadows значение true
421 Ветка препроцессора — #if WITH_EDITOR
422   Записывает в bAlwaysAllowTranslucentSelect значение false
423   Записывает в bRegisteredForNavigation значение false
425   Записывает в OverlayColor значение FColor(ForceInitToZero)
427   Записывает в SelectionOutlineColorIndex значение 0
430 Ветка препроцессора — #if WITH_EDITORONLY_DATA
431   Записывает в HitProxyPriority значение HPP_World
434 Записывает в bIgnoreBoundsForEditorFocus значение false
435 Записывает в bVisibleInSceneCaptureOnly значение false
436 Записывает в bHiddenInSceneCapture значение false
438 Записывает в FirstPersonPrimitiveType значение EFirstPersonPrimitiveType::None
```

<a id="sym-1321554"></a>

## UPrimitiveComponent::UsesOnlyUnlitMaterials

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 441 · function

```
bool UPrimitiveComponent::UsesOnlyUnlitMaterials() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 441–444

```
443 Возвращает false
```

<a id="sym-1321555"></a>

## UPrimitiveComponent::GetLightMapResolution

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 447 · function

```
bool UPrimitiveComponent::GetLightMapResolution(int32 & Width,int32 & Height) const
```

AST · строки 447–452

```
449 Записывает в Width значение 0
450 Записывает в Height значение 0
451 Возвращает false
```

<a id="sym-1321556"></a>

## UPrimitiveComponent::GetLightmapType

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 456 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ELightmapType UPrimitiveComponent::GetLightmapType() const
```

AST · строки 456–470

```
458 Если (UWorld* World = GetWorld())
460   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
462     Если (WorldSettings->bForceVolumetricLightmapsOnly)
464       Возвращает ELightmapType::ForceVolumetric
469 Возвращает LightmapType
```

<a id="sym-1321557"></a>

## UPrimitiveComponent::SetLightmapType

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 472 · function

```
void UPrimitiveComponent::SetLightmapType(ELightmapType InLightmapType)
```

Выполняет присваивание LightmapType из InLightmapType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 472–475

```
474 Записывает в LightmapType значение InLightmapType
```

<a id="sym-1321558"></a>

## UPrimitiveComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 481 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UPrimitiveComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

AST · строки 481–486

```
483 Записывает в LightMapMemoryUsage значение 0
484 Записывает в ShadowMapMemoryUsage значение 0
485 Завершает вызов без значения
```

<a id="sym-1321559"></a>

## UPrimitiveComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 488 · function

```
void UPrimitiveComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

AST · строки 488–497

```
491 Если (bInvalidateBuildEnqueuedLighting)
493   Записывает в VisibilityId значение INDEX_NONE
496 Вызывает Super::InvalidateLightingCacheDetailed(bInvalidateBuildEnqueuedLighting, bTranslationOnly)
```

<a id="sym-1321560"></a>

## UPrimitiveComponent::IsEditorOnly

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 499 · function

```
bool UPrimitiveComponent::IsEditorOnly() const
```

AST · строки 499–502

```
501 Возвращает Super::IsEditorOnly() || ((AlwaysLoadOnClient == false) && (AlwaysLoadOnServer == false))
```

<a id="sym-1321561"></a>

## UPrimitiveComponent::HasStaticLighting

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 504 · function

```
bool UPrimitiveComponent::HasStaticLighting() const
```

AST · строки 504–507

```
506 Возвращает ((Mobility == EComponentMobility::Static) || GetLightmapType() == ELightmapType::ForceSurface) && SupportsStaticLighting()
```

<a id="sym-1321562"></a>

## UPrimitiveComponent::GetStreamableNaniteAsset

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 509 · function

```
UStreamableRenderAsset * UPrimitiveComponent::GetStreamableNaniteAsset() const
```

AST · строки 509–512

```
511 Возвращает {}
```

<a id="sym-1321563"></a>

## UPrimitiveComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 514 · function

```
void UPrimitiveComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 514–553

```
516 Если (CanSkipGetTextureStreamingRenderAssetInfo())
518   Завершает вызов без значения
521 Если (CVarStreamingUseNewMetrics.GetValueOnGameThread() != 0)
523   Вызывает LevelContext.BindBuildData(nullptr)
525   Объявляет — TArray<UMaterialInterface*> UsedMaterials;
526   Вызывает GetUsedMaterials(UsedMaterials)
528   Если (UsedMaterials.Num())
534     Объявляет — static const FMeshUVChannelInfo UVChannelData(1.f);
536     Объявляет — FPrimitiveMaterialInfo MaterialData;
537     Записывает в MaterialData.PackedRelativeBox значение PackedRelativeBox_Identity
538     Записывает в MaterialData.UVChannelData значение &UVChannelData
540     Цикл с условием — while (UsedMaterials.Num())
542       Объявляет — UMaterialInterface* MaterialInterface = UsedMaterials[0];
543       Если (MaterialInterface)
545         Записывает в MaterialData.Material значение MaterialInterface
546         Вызывает LevelContext.ProcessMaterial(Bounds, MaterialData, Bounds.SphereRadius, OutStreamingRenderAssets, bIsValidTextureStreamingBuiltData)
549       Вызывает UsedMaterials.RemoveSwap(MaterialInterface, EAllowShrinking::No)
```

<a id="sym-1321564"></a>

## UPrimitiveComponent::BuildTextureStreamingDataImpl

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 555 · function

```
bool UPrimitiveComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

AST · строки 555–560

```
558 Записывает в bOutSupportsBuildTextureStreamingData значение false
559 Возвращает true
```

<a id="sym-1321565"></a>

## UPrimitiveComponent::BuildTextureStreamingData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 562 · function

```
bool UPrimitiveComponent::BuildTextureStreamingData(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources)
```

AST с фрагментами · строки 562–585

```
564 Объявляет — bool bSupportsBuildTextureStreamingData = false;
565 Записывает в bIsValidTextureStreamingBuiltData значение false
566 Ветка препроцессора — #if WITH_EDITOR
567   Записывает в bIsActorTextureStreamingBuiltData значение false
570 Объявляет — bool Result = BuildTextureStreamingDataImpl(BuildType, QualityLevel, FeatureLevel, DependentResources, bSupportsBuildTextureStreamingData);
571 Если (Result && bSupportsBuildTextureStreamingData)
573   Если (BuildType == TSB_MapBuild)
575     Записывает в bIsValidTextureStreamingBuiltData значение true
577   Ветка препроцессора — #if WITH_EDITOR
578     Объявляет — else if (BuildType == TSB_ActorBuild)
580     Записывает в bIsActorTextureStreamingBuiltData значение true
584 Возвращает Result
```

<a id="sym-1321566"></a>

## UPrimitiveComponent::GetStreamingRenderAssetInfoWithNULLRemoval

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 587 · function

```
void UPrimitiveComponent::GetStreamingRenderAssetInfoWithNULLRemoval(FStreamingTextureLevelContext & LevelContext,TArray<struct FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 587–590

```
589 Записывает в OutStreamingRenderAssets значение LevelContext.GetStreamingRenderAssetInfoWithNULLRemoval(GetPrimitiveComponentInterface())
```

<a id="sym-1321567"></a>

## UPrimitiveComponent::GetUsedTextures

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 592 · function

```
void UPrimitiveComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 592–615

```
595 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
596 Вызывает GetUsedMaterials( UsedMaterials )
598 Объявляет — TArray<UTexture*> UsedTextures;
599 Цикл — for( int32 MatIndex = 0; MatIndex < UsedMaterials.Num(); ++MatIndex )
602   Если ( UsedMaterials[ MatIndex ] )
604     Объявляет — auto World = GetWorld();
606     Вызывает UsedTextures.Reset()
607     Вызывает UsedMaterials[MatIndex]->GetUsedTextures(UsedTextures, QualityLevel, World ? GetFeatureLevelShaderPlatform_Checked(World->GetFeatureLevel()) : GetMaxShaderPlatformChecked())
609     Цикл — for( int32 TextureIndex=0; TextureIndex<UsedTextures.Num(); TextureIndex++ )
611       Вызывает OutTextures.AddUnique( UsedTextures[TextureIndex] )
```

<a id="sym-1321568"></a>

## UPrimitiveComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 620 · function

```
void UPrimitiveComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST с фрагментами · строки 620–653

```
623 Если ( CachedMaxDrawDistance == 0.f && LDMaxDrawDistance > 0.f )
625   Объявляет — bool bNeverCull = bNeverDistanceCull || GetLODParentPrimitive();
626   Записывает в CachedMaxDrawDistance значение bNeverCull ? 0.f : LDMaxDrawDistance
629 Вызывает Super::CreateRenderState_Concurrent(Context)
631 Вызывает UpdateBounds()
634 Если (ShouldComponentAddToScene() #if WITH_EDITOR // [HOTFIX] When force deleting an asset, a SceneProxy is set to null from a different thread unsafely, causing the old stale value of SceneProxy being read here from the cache. // We need to better investigate why this happens, but for now this prevents a crash from occurring. && SceneProxy == nullptr #endif )
642   Если (Context != nullptr)
644     Вызывает Context->AddPrimitive(this)
646   Иначе
648     Вызывает GetWorld()->Scene->AddPrimitive(this)
652 Вызывает ConditionalNotifyStreamingPrimitiveUpdated_Concurrent()
```

<a id="sym-1321569"></a>

## UPrimitiveComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 655 · function

```
void UPrimitiveComponent::SendRenderTransform_Concurrent()
```

AST · строки 655–668

```
657 Вызывает UpdateBounds()
660 Объявляет — const bool bDetailModeAllowsRendering = DetailMode <= GetCachedScalabilityCVars().DetailMode;
661 Если ( bDetailModeAllowsRendering && (ShouldRender() || bCastHiddenShadow || bAffectIndirectLightingWhileHidden || bRayTracingFarField))
664   Вызывает GetWorld()->Scene->UpdatePrimitiveTransform(this)
667 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1321570"></a>

## UPrimitiveComponent::OnRegister

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 670 · function

```
void UPrimitiveComponent::OnRegister()
```

AST · строки 670–700

```
672 Вызывает Super::OnRegister()
674 Если (bCanEverAffectNavigation)
676   Объявляет — const bool bNavRelevant = bNavigationRelevant = IsNavigationRelevant();
677   Если (bNavRelevant)
679     Вызывает FNavigationSystem::OnComponentRegistered(*this)
680     Ветка препроцессора — #if WITH_EDITOR
681       Записывает в bRegisteredForNavigation значение true
685 Иначе
687   Записывает в bNavigationRelevant значение false
690 Ветка препроцессора — #if WITH_EDITOR
692   Если (!IsCompiling() && HasValidSettingsForStaticLighting(false))
694     Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.Broadcast(this)
699 Вызывает SetLastRenderTime(SceneData.GetLastRenderTime())
```

<a id="sym-1321571"></a>

## UPrimitiveComponent::OnUnregister

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 703 · function

```
void UPrimitiveComponent::OnUnregister()
```

AST · строки 703–760

```
706 Если (!HasAnyFlags(RF_BeginDestroyed) && !IsUnreachable())
708   Объявляет — UWorld* World = GetWorld();
709   Если (World && World->Scene)
711     Вызывает World->Scene->ReleasePrimitive(this)
715 Вызывает Super::OnUnregister()
718 Если (IsAttachedToStreamingManagerAsDynamic())
720   Вызывает IStreamingManager::Get().NotifyPrimitiveDetached(this)
724 Ветка препроцессора — #if WITH_EDITOR
741   Объявляет — const bool bUnregisterNavigation = (bCanEverAffectNavigation || bRegisteredForNavigation);
742   Ветка препроцессора — #else
743     Объявляет — const bool bUnregisterNavigation = bCanEverAffectNavigation;
746 Если (bUnregisterNavigation)
748   Вызывает FNavigationSystem::OnComponentUnregistered(*this)
751 Ветка препроцессора — #if WITH_EDITOR
752   Записывает в bRegisteredForNavigation значение false
755 Ветка препроцессора — #if WITH_EDITOR
756   Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.Broadcast(this)
759 Вызывает PSOPrecacheComponentData.Reset()
```

<a id="sym-1321572"></a>

## FPrimitiveComponentInstanceData::FPrimitiveComponentInstanceData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 762 · function

```
FPrimitiveComponentInstanceData::FPrimitiveComponentInstanceData(const UPrimitiveComponent * SourceComponent)
```

AST · строки 762–782

```
763 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , VisibilityId(SourceComponent->VisibilityId) , LODParent(SourceComponent->GetLODParentPrimitive())
767 Объявляет — UPrimitiveComponent* PrimitiveComponent = const_cast<UPrimitiveComponent*>(SourceComponent);
768 Вызывает PrimitiveComponent->ConditionalUpdateComponentToWorld()
769 Записывает в ComponentTransform значение SourceComponent->GetComponentTransform()
771 Ветка препроцессора — #if WITH_EDITOR
773   Если (PrimitiveComponent->bWantsEditorEffects)
775     Записывает в OverlayColor значение PrimitiveComponent->OverlayColor
777   Иначе
779     Записывает в OverlayColor значение FColor(ForceInitToZero)
```

<a id="sym-1321573"></a>

## FPrimitiveComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 784 · function

```
void FPrimitiveComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 784–814

```
786 Вызывает FSceneComponentInstanceData::ApplyToComponent(Component, CacheApplyPhase)
788 Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Component);
790 Ветка препроцессора — #if WITH_EDITOR
792   Вызывает PrimitiveComponent->UpdateCollisionProfile()
794 Вызывает PrimitiveComponent->SetLODParentPrimitive(LODParent)
796 Если (VisibilityId != INDEX_NONE && GetComponentTransform().Equals(PrimitiveComponent->GetComponentTransform(), 1.e-3f))
798   Записывает в PrimitiveComponent->VisibilityId значение VisibilityId
801 Если (Component->IsRegistered() && ((VisibilityId != INDEX_NONE) || SavedProperties.Num() > 0))
804   Вызывает PrimitiveComponent->ResetCustomPrimitiveData()
805   Вызывает Component->MarkRenderStateDirty()
808 Ветка препроцессора — #if WITH_EDITOR
809   Если (OverlayColor != FColor(ForceInitToZero))
811     Вызывает PrimitiveComponent->SetOverlayColor(OverlayColor)
```

<a id="sym-1321574"></a>

## FPrimitiveComponentInstanceData::ContainsData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 816 · function

```
bool FPrimitiveComponentInstanceData::ContainsData() const
```

AST · строки 816–825

```
818 Объявляет — bool bContainsData = (Super::ContainsData() || LODParent || (VisibilityId != INDEX_NONE));
820 Ветка препроцессора — #if WITH_EDITOR
821   Обновляет bContainsData операцией |= с (OverlayColor != FColor(ForceInitToZero))
824 Возвращает bContainsData
```

<a id="sym-1321575"></a>

## FPrimitiveComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 827 · function

```
void FPrimitiveComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 827–836

```
829 Вызывает Super::AddReferencedObjects(Collector)
832 Если (LODParent)
834   Вызывает Collector.AddReferencedObject(LODParent)
```

<a id="sym-1321576"></a>

## FPrimitiveComponentInstanceData::FindAndReplaceInstances

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 838 · function

```
void FPrimitiveComponentInstanceData::FindAndReplaceInstances(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 838–850

```
840 Вызывает FSceneComponentInstanceData::FindAndReplaceInstances(OldToNewInstanceMap)
843 Если (LODParent)
845   Если (UObject* const* NewLODParent = OldToNewInstanceMap.Find(LODParent))
847     Записывает в LODParent значение CastChecked<UPrimitiveComponent>(*NewLODParent, ECastCheckedType::NullAllowed)
```

<a id="sym-1321577"></a>

## UPrimitiveComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 852 · function

```
TStructOnScope<FActorComponentInstanceData> UPrimitiveComponent::GetComponentInstanceData() const
```

AST · строки 852–855

```
854 Возвращает MakeStructOnScope<FActorComponentInstanceData, FPrimitiveComponentInstanceData>(this)
```

<a id="sym-1321578"></a>

## UPrimitiveComponent::OnAttachmentChanged

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 857 · function

```
void UPrimitiveComponent::OnAttachmentChanged()
```

AST · строки 857–864

```
859 Объявляет — UWorld* World = GetWorld();
860 Если (World && World->Scene)
862   Вызывает World->Scene->UpdatePrimitiveAttachment(this)
```

<a id="sym-1321579"></a>

## UPrimitiveComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 866 · function

```
void UPrimitiveComponent::DestroyRenderState_Concurrent()
```

AST · строки 866–876

```
869 Объявляет — UWorld* World = GetWorld();
870 Если (World && World->Scene)
872   Вызывает World->Scene->RemovePrimitive(this)
875 Вызывает Super::DestroyRenderState_Concurrent()
```

<a id="sym-1321580"></a>

## UPrimitiveComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 882 · function

```
void UPrimitiveComponent::OnCreatePhysicsState()
```

AST · строки 882–973

```
884 Вызывает Super::OnCreatePhysicsState()
887 Если (!BodyInstance.IsValidBodyInstance())
891   Если (AlwaysCreatePhysicsStateConversionHackCVar > 0)
893     Объявляет — static FCollisionResponseContainer IgnoreAll(ECR_Ignore);
894     Если (BodyInstance.GetCollisionEnabled() == ECollisionEnabled::QueryOnly && BodyInstance.GetResponseToChannels() == IgnoreAll)
896       Записывает в bAlwaysCreatePhysicsState значение true
897       Вызывает BodyInstance.SetCollisionEnabled(ECollisionEnabled::NoCollision)
901   Объявляет — UBodySetup* BodySetup = GetBodySetup();
902   Если (BodySetup)
905     Объявляет — FTransform BodyTransform = GetComponentTransform();
909     Объявляет — const FVector BodyScale = BodyTransform.GetScale3D();
910     Если (BodyScale.IsNearlyZero())
912       Вызывает BodyTransform.SetScale3D(FVector(UE_KINDA_SMALL_NUMBER))
914     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
915       Если ((BodyInstance.GetCollisionEnabled() != ECollisionEnabled::NoCollision) && (FMath::IsNearlyZero(BodyScale.X) || FMath::IsNearlyZero(BodyScale.Y) || FMath::IsNearlyZero(BodyScale.Z)))
917         Вызывает UE_LOGF(LogPhysics, Warning, "Scale for %ls has a component set to zero, which will result in a bad body instance. Scale:%ls Package:%ls", *GetPathNameSafe(this), *BodyScale.ToString(), *GetPackage()->GetName())
920         Вызывает BodyTransform.SetScale3D(FVector( FMath::IsNearlyZero(BodyScale.X) ? UE_KINDA_SMALL_NUMBER : BodyScale.X, FMath::IsNearlyZero(BodyScale.Y) ? UE_KINDA_SMALL_NUMBER : BodyScale.Y, FMath::IsNearlyZero(BodyScale.Z) ? UE_KINDA_SMALL_NUMBER : BodyScale.Z ))
929     Вызывает BodyInstance.InitBody(BodySetup, BodyTransform, this, GetWorld()->GetPhysicsScene())
930     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
931       Если (!IsAsyncCreatePhysicsStateRunning())
933         Вызывает SendRenderDebugPhysics()
937     Ветка препроцессора — #if WITH_EDITOR
940       Если (BodyInstance.IsValidBodyInstance())
942         Объявляет — const float RealMass = BodyInstance.GetBodyMass();
943         Объявляет — const float CalcedMass = BodySetup->CalculateMass(this);
944         Объявляет — float MassDifference = RealMass - CalcedMass;
945         Если (RealMass > 1.0f && FMath::Abs(MassDifference) > 0.1f)
947           Вызывает UE_LOGF(LogPhysics, Log, "Calculated mass differs from real mass for %ls:%ls. Mass: %f  CalculatedMass: %f", GetOwner() != NULL ? *GetOwner()->GetName() : TEXT("NoActor"), *GetName(), RealMass, CalcedMass)
955   Если (GetOwner() && !GetOwner()->HasActorBegunPlay())
957     Объявляет — FBodyInstance* RootBodyInstance = GetBodyInstance();
958     Если (RootBodyInstance && !RootBodyInstance->bStartAwake)
960       Вызывает RootBodyInstance->PutInstanceToSleep()
966 Если (!IsAsyncCreatePhysicsStateRunning())
969   Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/true)
971   Вызывает OnComponentPhysicsStateChanged.Broadcast(this, EComponentPhysicsStateChange::Created)
```

<a id="sym-1321581"></a>

## UPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 975 · function

```
void UPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 975–978

```
977 Вызывает BodyInstance.CachePhysicsCreationInputs(this)->GetReferencedObjects(OutRootedObjects)
```

<a id="sym-1321582"></a>

## UPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 980 · function

```
void UPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST · строки 980–996

```
982 Вызывает check(IsPhysicsStateCreated())
984 Вызывает BodyInstance.ClearCachedPhysicsCreationInputs()
986 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
987   Вызывает SendRenderDebugPhysics()
991 Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/true)
993 Вызывает OnComponentPhysicsStateChanged.Broadcast(this, EComponentPhysicsStateChange::Created)
995 Вызывает Super::OnAsyncCreatePhysicsStateEnd_GameThread()
```

<a id="sym-1321583"></a>

## UPrimitiveComponent::EnsurePhysicsStateCreated

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 998 · function

```
void UPrimitiveComponent::EnsurePhysicsStateCreated()
```

AST · строки 998–1006

```
1002 Если ( IsPhysicsStateCreated() != ShouldCreatePhysicsState() )
1004   Вызывает RecreatePhysicsState()
```

<a id="sym-1321584"></a>

## UPrimitiveComponent::MarkChildPrimitiveComponentRenderStateDirty

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1010 · function

```
void UPrimitiveComponent::MarkChildPrimitiveComponentRenderStateDirty()
```

AST · строки 1010–1029

```
1013 Объявляет — TArray<USceneComponent*, TInlineAllocator<8>> ProcessStack;
1014 Вызывает ProcessStack.Append(GetAttachChildren())
1017 Цикл с условием — while (ProcessStack.Num() > 0)
1019   Если (USceneComponent* Current = ProcessStack.Pop(EAllowShrinking::No))
1021     Если (UPrimitiveComponent* CurrentPrimitive = Cast<UPrimitiveComponent>(Current))
1023       Вызывает CurrentPrimitive->MarkRenderStateDirty()
1026     Вызывает ProcessStack.Append(Current->GetAttachChildren())
```

<a id="sym-1321585"></a>

## UPrimitiveComponent::ConditionalNotifyStreamingPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1032 · function

```
void UPrimitiveComponent::ConditionalNotifyStreamingPrimitiveUpdated_Concurrent() const
```

AST · строки 1032–1049

```
1042 Если (!IsIgnoreStreamingManagerUpdate() && (Mobility != EComponentMobility::Static || IsHandledByStreamingManagerAsDynamic() || (!IsAttachedToStreamingManagerAsStatic() && OwnerLevelHasRegisteredStaticComponentsInStreamingManager(GetOwner()))))
1044   Если (FStreamingManagerCollection* Collection = IStreamingManager::Get_Concurrent())
1046     Вызывает Collection->NotifyPrimitiveUpdated_Concurrent(this)
```

<a id="sym-1321586"></a>

## UPrimitiveComponent::IsWelded

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1051 · function

```
bool UPrimitiveComponent::IsWelded() const
```

Результат определяет оператор != для левого операнда BodyInstance.WeldParent и правого операнда nullptr.

AST · строки 1051–1054

```
1053 Возвращает BodyInstance.WeldParent != nullptr
```

<a id="sym-1321587"></a>

## UPrimitiveComponent::OnRenderAssetFirstLodChange

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1056 · function

```
void UPrimitiveComponent::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

AST · строки 1056–1059

```
1057 Пустое тело функции.
```

<a id="sym-1321588"></a>

## UPrimitiveComponent::OnUpdateTransform

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1061 · function

```
void UPrimitiveComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 1061–1077

```
1063 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
1066 Если (bPhysicsStateCreated && !(UpdateTransformFlags & EUpdateTransformFlags::SkipPhysicsUpdate))
1071   Объявляет — const bool bTransformSetDirectly = !(UpdateTransformFlags & EUpdateTransformFlags::PropagateFromParent);
1072   Если ( bTransformSetDirectly || !IsWelded())
1074     Вызывает SendPhysicsTransform(Teleport)
```

<a id="sym-1321589"></a>

## UPrimitiveComponent::SendPhysicsTransform

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1079 · function

```
void UPrimitiveComponent::SendPhysicsTransform(ETeleportType Teleport)
```

AST · строки 1079–1083

```
1081 Вызывает BodyInstance.SetBodyTransform(GetComponentTransform(), Teleport)
1082 Вызывает BodyInstance.UpdateBodyScale(GetComponentTransform().GetScale3D())
```

<a id="sym-1321590"></a>

## UPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1085 · function

```
void UPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 1085–1105

```
1087 Вызывает check(AllowsAsyncPhysicsStateDestruction())
1090 Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/false)
1093 Вызывает UnWeldFromParent()
1094 Вызывает UnWeldChildren()
1097 Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects();
1098 Вызывает FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, nullptr)
1100 Вызывает check(!AsyncTermBodyPayload.IsSet())
1101 Записывает в AsyncTermBodyPayload значение BodyInstance.StartAsyncTermBody_GameThread()
1102 Вызывает check(!BodyInstance.IsValidBodyInstance())
1104 Вызывает Super::OnAsyncDestroyPhysicsStateBegin_GameThread(OutRootedObjects)
```

<a id="sym-1321591"></a>

## UPrimitiveComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1107 · function

```
bool UPrimitiveComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

AST · строки 1107–1119

```
1109 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPrimitiveComponent::OnAsyncDestroyPhysicsState)
1112 Если (ensure(AsyncTermBodyPayload.IsSet()))
1114   Вызывает FBodyInstance::AsyncTermBody(AsyncTermBodyPayload.GetValue())
1115   Вызывает AsyncTermBodyPayload.Reset()
1118 Возвращает Super::OnAsyncDestroyPhysicsState(Timeout)
```

<a id="sym-1321592"></a>

## UPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1121 · function

```
void UPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 1121–1133

```
1123 Вызывает Super::OnAsyncDestroyPhysicsStateEnd_GameThread()
1125 Вызывает check(!BodyInstance.IsValidBodyInstance())
1126 Вызывает check(!BodyInstance.OwnerComponent.IsValid())
1128 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
1129   Вызывает SendRenderDebugPhysics()
1132 Вызывает OnComponentPhysicsStateChanged.Broadcast(this, EComponentPhysicsStateChange::Destroyed)
```

<a id="sym-1321593"></a>

## UPrimitiveComponent::CollectBodySetupsWithPhysicsMeshesToCreate

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1135 · function

```
void UPrimitiveComponent::CollectBodySetupsWithPhysicsMeshesToCreate(TSet<UBodySetup * > & OutBodySetups) const
```

AST · строки 1135–1141

```
1137 Если (UBodySetup* BodySetup = const_cast<UPrimitiveComponent*>(this)->GetBodySetup(); BodySetup && !BodySetup->bCreatedPhysicsMeshes)
1139   Вызывает OutBodySetups.Add(BodySetup)
```

<a id="sym-1321594"></a>

## UPrimitiveComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1143 · function

```
void UPrimitiveComponent::OnDestroyPhysicsState()
```

AST · строки 1143–1170

```
1146 Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/false)
1149 Вызывает UnWeldFromParent()
1150 Вызывает UnWeldChildren()
1153 Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects();
1154 Вызывает FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, nullptr)
1157 Если (BodyInstance.IsValidBodyInstance())
1160   Вызывает BodyInstance.TermBody()
1163 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
1164   Вызывает SendRenderDebugPhysics()
1167 Вызывает Super::OnDestroyPhysicsState()
1169 Вызывает OnComponentPhysicsStateChanged.Broadcast(this, EComponentPhysicsStateChange::Destroyed)
```

<a id="sym-1321595"></a>

## AppendDebugMassData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1173 · function

```
void AppendDebugMassData(UPrimitiveComponent * Component,TArray<FPrimitiveSceneProxy::FDebugMassData> & DebugMassData)
```

AST · строки 1173–1192

```
1175 Если (!Component->IsWelded() && Component->Mobility != EComponentMobility::Static)
1177   Если (FBodyInstance* BI = Component->GetBodyInstance())
1179     Если (BI->IsValidBodyInstance())
1181       Вызывает DebugMassData.AddDefaulted()
1182       Объявляет — FPrimitiveSceneProxy::FDebugMassData& RootMassData = DebugMassData.Last();
1183       Объявляет — const FTransform MassToWorld = BI->GetMassSpaceToWorldSpace();
1185       Записывает в RootMassData.LocalCenterOfMass значение Component->GetComponentTransform().InverseTransformPosition(MassToWorld.GetLocation())
1186       Записывает в RootMassData.LocalTensorOrientation значение MassToWorld.GetRotation() * Component->GetComponentTransform().GetRotation().Inverse()
1187       Записывает в RootMassData.MassSpaceInertiaTensor значение BI->GetBodyInertiaTensor()
1188       Записывает в RootMassData.BoneIndex значение INDEX_NONE
```

<a id="sym-1321596"></a>

## UPrimitiveComponent::SendRenderDebugPhysics

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1194 · function

```
void UPrimitiveComponent::SendRenderDebugPhysics(FPrimitiveSceneProxy * OverrideSceneProxy)
```

AST · строки 1194–1216

```
1197 Если (bBulkReregister)
1199   Завершает вызов без значения
1202 Объявляет — FPrimitiveSceneProxy* UseSceneProxy = OverrideSceneProxy ? OverrideSceneProxy : SceneProxy;
1203 Если (UseSceneProxy)
1205   Объявляет — TArray<FPrimitiveSceneProxy::FDebugMassData> DebugMassData;
1206   Вызывает AppendDebugMassData(this, DebugMassData)
1208   Объявляет — FPrimitiveSceneProxy* PassedSceneProxy = UseSceneProxy;
1209   Объявляет — TArray<FPrimitiveSceneProxy::FDebugMassData> UseDebugMassData = DebugMassData;
1210   Вызывает ENQUEUE_RENDER_COMMAND(PrimitiveComponent_SendRenderDebugPhysics)( [UseSceneProxy, DebugMassData](FRHICommandList& RHICmdList) { UseSceneProxy->SetDebugMassData(DebugMassData); })
```

<a id="sym-1321597"></a>

## UPrimitiveComponent::SendRenderDebugPhysics::__anon391750f90102

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1212 · function

```
UPrimitiveComponent::SendRenderDebugPhysics::__anon391750f90102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1212–1214

```
1211 Захват лямбды — [UseSceneProxy, DebugMassData]
1213 Вызывает UseSceneProxy->SetDebugMassData(DebugMassData)
```

<a id="sym-1321598"></a>

## UPrimitiveComponent::BatchSendRenderDebugPhysics

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1218 · function

```
void UPrimitiveComponent::BatchSendRenderDebugPhysics(TArrayView<UPrimitiveComponent * > InPrimitives)
```

AST · строки 1218–1263

```
1220 Объявляет — TArray<FPrimitiveSceneProxy*> SceneProxies;
1221 Объявляет — TArray<uint32> DebugMassCounts;
1222 Объявляет — TArray<FPrimitiveSceneProxy::FDebugMassData> DebugMassData;
1224 Вызывает SceneProxies.Reserve(InPrimitives.Num())
1225 Вызывает DebugMassCounts.Reserve(InPrimitives.Num())
1226 Вызывает DebugMassData.Reserve(InPrimitives.Num())
1228 Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < InPrimitives.Num(); PrimitiveIndex++)
1230   Если (InPrimitives[PrimitiveIndex]->SceneProxy)
1232     Вызывает SceneProxies.Add(InPrimitives[PrimitiveIndex]->SceneProxy)
1234     Объявляет — uint32 NumDebugMassDataBefore = DebugMassData.Num();
1235     Вызывает AppendDebugMassData(InPrimitives[PrimitiveIndex], DebugMassData)
1236     Вызывает DebugMassCounts.Add(DebugMassData.Num() - NumDebugMassDataBefore)
1240 Если (SceneProxies.Num())
1242   Вызывает ENQUEUE_RENDER_COMMAND(PrimitiveComponent_BatchSendRenderDebugPhysics)( [SceneProxies = MoveTemp(SceneProxies), DebugMassCounts = MoveTemp(DebugMassCounts), DebugMassData = MoveTemp(DebugMassData)](FRHICommandList& RHICmdList) { TArray<FPrimitiveSceneProxy::FDebugMassData> SingleDebugMassData; uint32 DebugMassOffset = 0; for (int32 ProxyIndex = 0; ProxyIndex < SceneProxies.Num(); ProxyIndex++) { uint32 DebugMassCount = DebugMassCounts[ProxyIndex]; SingleDebugMassData.SetNumUninitialized(DebugMassCount); for (uint32 DebugMassIndex = 0; DebugMassIndex < DebugMassCount; DebugMassIndex++) { SingleDebugMassData[DebugMassIndex] = DebugMassData[DebugMassOffset + DebugMassIndex]; } SceneProxies[ProxyIndex]->SetDebugMassData(SingleDebugMassData); DebugMassOffset += DebugMassCount; } })
```

<a id="sym-1321599"></a>

## UPrimitiveComponent::BatchSendRenderDebugPhysics::__anon391750f90202

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1244 · function

```
UPrimitiveComponent::BatchSendRenderDebugPhysics::__anon391750f90202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1244–1261

```
1243 Захват лямбды — [SceneProxies = MoveTemp(SceneProxies), DebugMassCounts = MoveTemp(DebugMassCounts), DebugMassData = MoveTemp(DebugMassData)]
1245 Объявляет — TArray<FPrimitiveSceneProxy::FDebugMassData> SingleDebugMassData;
1246 Объявляет — uint32 DebugMassOffset = 0;
1248 Цикл — for (int32 ProxyIndex = 0; ProxyIndex < SceneProxies.Num(); ProxyIndex++)
1250   Объявляет — uint32 DebugMassCount = DebugMassCounts[ProxyIndex];
1251   Вызывает SingleDebugMassData.SetNumUninitialized(DebugMassCount)
1252   Цикл — for (uint32 DebugMassIndex = 0; DebugMassIndex < DebugMassCount; DebugMassIndex++)
1254     Записывает в SingleDebugMassData[DebugMassIndex] значение DebugMassData[DebugMassOffset + DebugMassIndex]
1257   Вызывает SceneProxies[ProxyIndex]->SetDebugMassData(SingleDebugMassData)
1259   Обновляет DebugMassOffset операцией += с DebugMassCount
```

<a id="sym-1321600"></a>

## UPrimitiveComponent::GetRenderMatrix

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1266 · function

```
FMatrix UPrimitiveComponent::GetRenderMatrix() const
```

AST · строки 1266–1269

```
1268 Возвращает GetComponentTransform().ToMatrixWithScale()
```

<a id="sym-1321601"></a>

## UPrimitiveComponent::Serialize

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1271 · function

```
void UPrimitiveComponent::Serialize(FArchive & Ar)
```

AST · строки 1271–1350

```
1273 Вызывает Super::Serialize(Ar)
1274 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
1275 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1276 Вызывает Ar.UsingCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID)
1284 Если (Ar.IsLoading() && IsTemplate())
1286   Вызывает BodyInstance.FixupData(this)
1289 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::ReplaceLightAsIfStatic)
1291   Если (bLightAsIfStatic_DEPRECATED)
1293     Вызывает SetLightmapType(ELightmapType::ForceSurface)
1297 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1299   Если (Ar.IsMigratingRemoteObjects())
1302     Объявляет — int32 NumOverlappingComponents = OverlappingComponents.Num();
1303     Операция — Ar << NumOverlappingComponents
1304     Если (Ar.IsLoading())
1306       Вызывает OverlappingComponents.SetNum(NumOverlappingComponents)
1309     Перебор — for (FOverlapInfo& OverlapInfo : OverlappingComponents)
1311       Вызывает FOverlapInfo::StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)&OverlapInfo, FOverlapInfo::StaticStruct(), nullptr)
1315     Операция — Ar << MoveIgnoreMask
1317     Вызывает MigratePhysicsState(Ar)
1321 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1322   Если (Ar.CustomVer(FUE5SpecialProjectStreamObjectVersion::GUID) < FUE5SpecialProjectStreamObjectVersion::HLODBatchingPolicy)
1324     Если (bUseMaxLODAsImposter_DEPRECATED)
1326       Записывает в HLODBatchingPolicy значение EHLODBatchingPolicy::MeshSection
1329     Если (bBatchImpostersAsInstances_DEPRECATED)
1331       Записывает в HLODBatchingPolicy значение EHLODBatchingPolicy::Instancing
1335   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1336   Если (Ar.IsLoading() && !ExcludeForSpecificHLODLevels_DEPRECATED.IsEmpty())
1338     Вызывает SetExcludeForSpecificHLODLevels(ExcludeForSpecificHLODLevels_DEPRECATED)
1339     Вызывает ExcludeForSpecificHLODLevels_DEPRECATED.Empty()
1341   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1344 Если (Ar.IsLoading())
1347   Вызывает ResetCustomPrimitiveData()
```

<a id="sym-1321602"></a>

## UPrimitiveComponent::CanSendMigratedPhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1354 · function

```
bool UPrimitiveComponent::CanSendMigratedPhysicsState(const FUObjectMigrationContext * MigrationContext,EObjectMigrationSendType ObjMigrationSendType) const
```

AST · строки 1354–1367

```
1356 Если (!HasValidPhysicsState())
1358   Возвращает false
1361 Если (ObjMigrationSendType == EObjectMigrationSendType::ReturnBorrowed)
1363   Возвращает MigrationContext->MultiServerCommitRequestId.IsValid()
1366 Возвращает true
```

<a id="sym-1321603"></a>

## UPrimitiveComponent::MigratePhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1369 · function

```
void UPrimitiveComponent::MigratePhysicsState(FArchive & Ar)
```

AST · строки 1369–1443

```
1371 Объявляет — const FUObjectMigrationContext* MigrationContext = Ar.GetMigrationContext();
1372 Вызывает check(MigrationContext)
1374 Если (Ar.IsLoading())
1376   Объявляет — Chaos::FSerializedDataBufferPtr MigratedStateDataBuffer = MakeUnique<Chaos::FSerializedDataBuffer>();
1378   Операция — Ar << (*MigratedStateDataBuffer)
1380   Объявляет — const EObjectMigrationRecvType ObjMigrationRecvType = MigrationContext->GetObjectMigrationRecvType(this);
1382   Если (MigratedStateDataBuffer->GetDataAsByteArrayRef().IsEmpty())
1384     Вызывает UE_LOGF(LogPrimitiveComponent, Verbose, "Migrated an empty physics state (this can be expected) | [%ls] will use its default physics state or the one already had | Migration Context [%ls].", *GetPathNameSafe(this), ToString(ObjMigrationRecvType))
1385     Завершает вызов без значения
1388   Если (const bool bFinishedDestroy = HasAnyFlags(EObjectFlags::RF_MirroredGarbage))
1390     Завершает вызов без значения
1393   Объявляет — FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this);
1394   Если (ensure(PhysicsScene))
1396     Вызывает PhysicsScene->PushPendingSerializedStateForObject(this, MoveTemp(MigratedStateDataBuffer))
1399 Иначе
1399   Если (Ar.IsSaving())
1401     Объявляет — const EObjectMigrationSendType ObjMigrationSendType = MigrationContext->GetObjectMigrationSendType(this);
1403     Если (CanSendMigratedPhysicsState(MigrationContext, ObjMigrationSendType))
1405       Объявляет — const Chaos::ESerializedDataContext PhysicsDataContext = ObjMigrationSendType == EObjectMigrationSendType::ReassignOwnership ? Chaos::ESerializedDataContext::Both : Chaos::ESerializedDataContext::External;
1406       Объявляет — Chaos::FSerializedMultiPhysicsState MigratedState(PhysicsDataContext);
1408       Вызывает MigratedState.SetNumOfBodies(1)
1409       Вызывает MigratedState.SetNumOfConstraints(0)
1411       Вызывает MigratedState.AppendDataFromElement(BodyInstance)
1414       Объявляет — Chaos::FSerializedDataBuffer MigratedStateAsBytes;
1415       Объявляет — FMemoryWriter MigratedStateWriter(MigratedStateAsBytes.GetDataAsByteArrayRef());
1416       Вызывает MigratedState.Serialize(MigratedStateWriter)
1418       Операция — Ar << MigratedStateAsBytes
1420     Иначе
1423       Объявляет — FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this);
1424       Объявляет — Chaos::FSerializedDataBufferPtr RawMigratedData = PhysicsScene ? PhysicsScene->PopPendingSerializedStateForObject(this) : nullptr;
1425       Если (!ensure(!RawMigratedData))
1427         Вызывает UE_LOGF(LogPrimitiveComponent, Error, "[%s] Attempted to migrated an object physics state, before processing a previous pending physics state| Discarding pending physics state and sending an empty one...", __func__)
1431       Объявляет — Chaos::FSerializedDataBuffer EmptyPhysicsState;
1432       Операция — Ar << EmptyPhysicsState
1435     Если (ObjMigrationSendType == EObjectMigrationSendType::ReassignOwnership)
1437       Если (FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this))
1439         Вызывает PhysicsScene->RemoveFromComponentOwnerMigratedSet(TObjectPtr<AActor>(GetOwner()).GetRemoteId())
```

<a id="sym-1321604"></a>

## UPrimitiveComponent::ApplyMigratedPhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1445 · function

```
void UPrimitiveComponent::ApplyMigratedPhysicsState(Chaos::FSerializedDataBufferPtr MigratedStateData)
```

AST · строки 1445–1479

```
1447 Если (!ensure(HasValidPhysicsState()))
1449   Завершает вызов без значения
1452 Объявляет — Chaos::FSerializedDataBufferPtr RawMigratedData;
1454 Если (MigratedStateData)
1456   Записывает в RawMigratedData значение MoveTemp(MigratedStateData)
1458 Иначе
1458   Если (FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this))
1460     Записывает в RawMigratedData значение PhysicsScene->PopPendingSerializedStateForObject(this)
1463 Если (RawMigratedData)
1465   Объявляет — FMemoryReader MultiBodyStateReader(RawMigratedData->GetDataAsByteArrayRef());
1467   Объявляет — Chaos::FSerializedMultiPhysicsState MigratedState;
1468   Вызывает MigratedState.Serialize(MultiBodyStateReader)
1470   Объявляет — const Chaos::FSerializedMultiPhysicsState::FHeader& MigratedStateHeader = MigratedState.GetHeader();
1472   Если (ensure(MigratedStateHeader.IsValid()))
1474     Вызывает UE_LOGF(LogPrimitiveComponent, Verbose, "[%s] Applying migrated physics state | Data context [%ls]", __func__, Chaos::LexToString(MigratedStateHeader.DataContext))
1476     Вызывает MigratedState.ApplyDataToElement(BodyInstance)
```

<a id="sym-1321605"></a>

## UPrimitiveComponent::PostMigrate

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1481 · function

```
void UPrimitiveComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

AST · строки 1481–1526

```
1483 Вызывает Super::PostMigrate(MigrationContext)
1485 Если (MigrationContext.MigrationSide == EObjectMigrationSide::Receive)
1487   Объявляет — EObjectMigrationRecvType RecvType = MigrationContext.GetObjectMigrationRecvType(this);
1489   Если (RecvType == EObjectMigrationRecvType::ReturnedLoan)
1491     Если (bPhysicsStateCreated)
1495       Вызывает BodyInstance.UpdatePhysicsFilterData()
1497     Иначе
1499       Объявляет — FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this);
1500       Объявляет — Chaos::FSerializedDataBufferPtr RawMigratedData = PhysicsScene ? PhysicsScene->PopPendingSerializedStateForObject(this) : nullptr;
1502       Если (!ensure(!RawMigratedData))
1504         Вызывает UE_LOGF(LogPrimitiveComponent, Error, "[%s] Received a loaned object that destroyed our physics state, but we still have pending data to process. This should not happen...", __func__)
1509   Если (RecvType == EObjectMigrationRecvType::AssignedOwnership)
1511     Если (FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this))
1513       Вызывает PhysicsScene->AddToComponentOwnerMigratedSet(TObjectPtr<AActor>(GetOwner()).GetRemoteId())
1517   Если (HasValidPhysicsState())
1519     Вызывает ApplyMigratedPhysicsState()
1521   Иначе
1521     Если (IsValid(this))
1523       Вызывает OnComponentPhysicsStateChanged.AddUniqueDynamic(this, &UPrimitiveComponent::HandlePostMigrationPhysicsStateChanged)
```

<a id="sym-1321606"></a>

## UPrimitiveComponent::HandlePostMigrationPhysicsStateChanged

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1529 · function

```
void UPrimitiveComponent::HandlePostMigrationPhysicsStateChanged(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

AST · строки 1529–1538

```
1531 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1532   Если (StateChange == EComponentPhysicsStateChange::Created)
1534     Вызывает ApplyMigratedPhysicsState()
1535     Вызывает OnComponentPhysicsStateChanged.RemoveDynamic(this, &UPrimitiveComponent::HandlePostMigrationPhysicsStateChanged)
```

<a id="sym-1321607"></a>

## UPrimitiveComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1541 · function

```
void UPrimitiveComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1541–1643

```
1543 Объявляет — float NewCachedMaxDrawDistance = CachedMaxDrawDistance;
1544 Объявляет — bool bCullDistanceInvalidated = false;
1546 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1547 Если (PropertyThatChanged)
1549   Объявляет — const FName PropertyName = PropertyThatChanged->GetFName();
1552   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, LDMaxDrawDistance))
1554     Записывает в NewCachedMaxDrawDistance значение LDMaxDrawDistance
1555     Записывает в bCullDistanceInvalidated значение true
1557   Иначе
1557     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bAllowCullDistanceVolume) || PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bNeverDistanceCull) || PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, Mobility))
1561       Записывает в bCullDistanceInvalidated значение true
1565   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, MinDrawDistance))
1567     Вызывает MarkRenderStateDirty()
1572   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bLightAttachmentsAsGroup))
1574     Вызывает MarkChildPrimitiveComponentRenderStateDirty()
1578   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, FirstPersonPrimitiveType))
1580     Вызывает MarkRenderStateDirty()
1584 Если (FProperty* MemberPropertyThatChanged = PropertyChangedEvent.MemberProperty)
1586   Объявляет — const FName MemberPropertyName = MemberPropertyThatChanged->GetFName();
1589   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, CustomPrimitiveData))
1591     Вызывает ResetCustomPrimitiveData()
1592     Вызывает MarkRenderStateDirty()
1596 Если (GetLightmapType() == ELightmapType::ForceSurface && GetStaticLightingType() == LMIT_None)
1598   Вызывает SetLightmapType(ELightmapType::Default)
1601 Если (bCullDistanceInvalidated)
1604   Если (!bAllowCullDistanceVolume || Mobility != EComponentMobility::Static)
1606     Записывает в NewCachedMaxDrawDistance значение LDMaxDrawDistance
1608   Иначе
1608     Если (UWorld* World = GetWorld())
1610       Объявляет — const bool bUpdatedDrawDistances = World->UpdateCullDistanceVolumes(nullptr, this);
1613       Если (bUpdatedDrawDistances)
1615         Если (LDMaxDrawDistance <= 0)
1618           Записывает в NewCachedMaxDrawDistance значение CachedMaxDrawDistance
1620         Иначе
1623           Записывает в NewCachedMaxDrawDistance значение FMath::Min(CachedMaxDrawDistance, LDMaxDrawDistance)
1629   Вызывает SetCachedMaxDrawDistance(NewCachedMaxDrawDistance)
1632 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1636 Если (PropertyThatChanged && PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bCanEverAffectNavigation))
1638   Вызывает HandleCanEverAffectNavigationChange()
1642 Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
```

<a id="sym-1321608"></a>

## UPrimitiveComponent::CanEditChange

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1645 · function

```
bool UPrimitiveComponent::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 1645–1696

```
1647 Объявляет — bool bIsEditable = Super::CanEditChange( InProperty );
1648 Если (bIsEditable && InProperty)
1650   Объявляет — const FName PropertyName = InProperty->GetFName();
1652   Объявляет — static FName LightmassSettingsName = "LightmassSettings";
1653   Объявляет — static FName SingleSampleShadowFromStationaryLightsName = GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bSingleSampleShadowFromStationaryLights);
1654   Объявляет — static FName IndirectLightingCacheQualityName = GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, IndirectLightingCacheQuality);
1655   Объявляет — static FName CastCinematicShadowName = GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bCastCinematicShadow);
1656   Объявляет — static FName CastInsetShadowName = GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bCastInsetShadow);
1658   Если (PropertyName == LightmassSettingsName)
1660     Возвращает Mobility != EComponentMobility::Movable || GetLightmapType() == ELightmapType::ForceSurface
1663   Если (PropertyName == SingleSampleShadowFromStationaryLightsName)
1665     Возвращает Mobility != EComponentMobility::Static
1668   Если (PropertyName == CastCinematicShadowName)
1670     Возвращает Mobility == EComponentMobility::Movable
1673   Если (PropertyName == IndirectLightingCacheQualityName)
1675     Объявляет — UWorld* World = GetWorld();
1676     Объявляет — AWorldSettings* WorldSettings = World ? World->GetWorldSettings() : NULL;
1677     Объявляет — const bool bILCRelevant = WorldSettings ? (WorldSettings->LightmassSettings.VolumeLightingMethod == VLM_SparseVolumeLightingSamples) : true;
1678     Возвращает bILCRelevant && Mobility == EComponentMobility::Movable
1681   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyName == GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, LightmapType))
1684   Возвращает IsStaticLightingAllowed()
1686   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (PropertyName == CastInsetShadowName)
1691   Возвращает !bSelfShadowOnly
1695 Возвращает bIsEditable
```

<a id="sym-1321609"></a>

## UPrimitiveComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1698 · function

```
void UPrimitiveComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1698–1717

```
1700 Объявляет — const FName NAME_Scale3D("Scale3D");
1701 Объявляет — const FName NAME_Scale("Scale");
1702 Объявляет — const FName NAME_Translation("Translation");
1704 Цикл — for( FEditPropertyChain::TIterator It(PropertyChangedEvent.PropertyChain.GetHead()); It; ++It )
1706   Если ( It->GetFName() == NAME_Scale3D || It->GetFName() == NAME_Scale || It->GetFName() == NAME_Translation || It->GetFName() == NAME_Rotation)
1711     Вызывает UpdateComponentToWorld()
1712     Выходит из ближайшего цикла или switch — break;
1716 Вызывает Super::PostEditChangeChainProperty( PropertyChangedEvent )
```

<a id="sym-1321610"></a>

## UPrimitiveComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1719 · function

```
void UPrimitiveComponent::CheckForErrors()
```

AST · строки 1719–1747

```
1721 Объявляет — AActor* Owner = GetOwner();
1723 Если (CastShadow && bCastDynamicShadow && BoundsScale > 1.0f)
1725   Вызывает FMessageLog("MapCheck").PerformanceWarning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_ShadowCasterUsingBoundsScale", "Actor casts dynamic shadows and has a BoundsScale greater than 1! This will have a large performance hit" ))) ->AddToken(FMapErrorToken::Create(FMapErrors::ShadowCasterUsingBoundsScale))
1731 Если (HasStaticLighting() && !HasValidSettingsForStaticLighting(true) && (!Owner || !Owner->IsA(AWorldSettings::StaticClass())))
1733   Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_InvalidLightmapSettings", "Component is a static type but has invalid lightmap settings!  Indirect lighting will be black.  Common causes are lightmap resolution of 0, LightmapCoordinateIndex out of bounds." ))) ->AddToken(FMapErrorToken::Create(FMapErrors::StaticComponentHasInvalidLightmapSettings))
1739 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.TranslucentPerObject.ProjectEnabled"));
1740 Если (bCastVolumetricTranslucentShadow && CastShadow && bCastDynamicShadow && CVar && CVar->GetInt() == 0)
1742   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_NoTranslucentShadowSupport", "Component is a using CastVolumetricTranslucentShadow but this feature is disabled for the project! Turn on r.Shadow.TranslucentPerObject.ProjectEnabled in a project ini if required." ))) ->AddToken(FMapErrorToken::Create(FMapErrors::PrimitiveComponentHasInvalidTranslucentShadowSetting))
```

<a id="sym-1321611"></a>

## UPrimitiveComponent::GetActorDescProperties

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1749 · function

```
void UPrimitiveComponent::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 1749–1761

```
1751 Вызывает Super::GetActorDescProperties(PropertyPairsMap)
1753 Перебор — for (URuntimeVirtualTexture* RuntimeVirtualTexture : RuntimeVirtualTextures)
1755   Если (RuntimeVirtualTexture)
1757     Вызывает PropertyPairsMap.AddProperty(UPrimitiveComponent::RVTActorDescProperty)
1758     Завершает вызов без значения
```

<a id="sym-1321612"></a>

## UPrimitiveComponent::UpdateCollisionProfile

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1763 · function

```
void UPrimitiveComponent::UpdateCollisionProfile()
```

Передаёт управление BodyInstance.LoadProfileData с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1763–1766

```
1765 Вызывает BodyInstance.LoadProfileData(false)
```

<a id="sym-1321613"></a>

## UPrimitiveComponent::RecreateInstanceBody

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1769 · function

```
void UPrimitiveComponent::RecreateInstanceBody(int32 InstanceBodyIndex)
```

Передаёт управление RecreatePhysicsState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1769–1772

```
1771 Вызывает RecreatePhysicsState()
```

<a id="sym-1321614"></a>

## UPrimitiveComponent::ReceiveComponentDamage

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1774 · function

```
void UPrimitiveComponent::ReceiveComponentDamage(float DamageAmount,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

AST · строки 1774–1800

```
1776 Если (bApplyImpulseOnDamage)
1778   Объявляет — UDamageType const* const DamageTypeCDO = DamageEvent.DamageTypeClass ? DamageEvent.DamageTypeClass->GetDefaultObject<UDamageType>() : GetDefault<UDamageType>();
1779   Если (DamageEvent.IsOfType(FPointDamageEvent::ClassID))
1781     Объявляет — FPointDamageEvent* const PointDamageEvent = (FPointDamageEvent*)&DamageEvent;
1782     Если ((DamageTypeCDO->DamageImpulse > 0.f) && !PointDamageEvent->ShotDirection.IsNearlyZero())
1784       Если (IsSimulatingPhysics(PointDamageEvent->HitInfo.BoneName))
1786         Объявляет — FVector const ImpulseToApply = PointDamageEvent->ShotDirection.GetSafeNormal() * DamageTypeCDO->DamageImpulse;
1787         Вызывает AddImpulseAtLocation(ImpulseToApply, PointDamageEvent->HitInfo.ImpactPoint, PointDamageEvent->HitInfo.BoneName)
1791   Иначе
1791     Если (DamageEvent.IsOfType(FRadialDamageEvent::ClassID))
1793       Объявляет — FRadialDamageEvent* const RadialDamageEvent = (FRadialDamageEvent*)&DamageEvent;
1794       Если (DamageTypeCDO->DamageImpulse > 0.f)
1796         Вызывает AddRadialImpulse(RadialDamageEvent->Origin, RadialDamageEvent->Params.OuterRadius, DamageTypeCDO->DamageImpulse, RIF_Linear, DamageTypeCDO->bRadialDamageVelChange)
```

<a id="sym-1321615"></a>

## UPrimitiveComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1802 · function

```
void UPrimitiveComponent::PostInitProperties()
```

AST · строки 1802–1808

```
1804 Вызывает Super::PostInitProperties()
1807 Вызывает BodyInstance.ApplyDeferredCollisionProfileName()
```

<a id="sym-1321616"></a>

## UPrimitiveComponent::PostLoad

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1810 · function

```
void UPrimitiveComponent::PostLoad()
```

AST · строки 1810–1853

```
1812 Вызывает Super::PostLoad()
1814 Объявляет — FPackageFileVersion const UEVersion = GetLinkerUEVersion();
1818 Если (!IsTemplate())
1820   Вызывает BodyInstance.FixupData(this)
1823 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1824   Если (UEVersion < VER_UE4_RENAME_CANBECHARACTERBASE)
1826     Записывает в CanCharacterStepUpOn значение CanBeCharacterBase_DEPRECATED
1831 Если ( LDMaxDrawDistance > 0.f )
1834   Если ( CachedMaxDrawDistance == 0.f )
1836     Записывает в CachedMaxDrawDistance значение LDMaxDrawDistance
1839   Иначе
1841     Записывает в CachedMaxDrawDistance значение FMath::Min( LDMaxDrawDistance, CachedMaxDrawDistance )
1844   Объявляет — bool bNeverCull = bNeverDistanceCull || GetLODParentPrimitive();
1845   Записывает в CachedMaxDrawDistance значение bNeverCull ? 0.f : CachedMaxDrawDistance
1848 Если (GetLightmapType() == ELightmapType::ForceSurface && GetStaticLightingType() == LMIT_None)
1850   Вызывает SetLightmapType(ELightmapType::Default)
```

<a id="sym-1321617"></a>

## UPrimitiveComponent::PostDuplicate

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1855 · function

```
void UPrimitiveComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1855–1863

```
1857 Если (!bDuplicateForPIE)
1859   Записывает в VisibilityId значение INDEX_NONE
1862 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1321618"></a>

## UPrimitiveComponent::CanSkipGetTextureStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1873 · function

```
bool UPrimitiveComponent::CanSkipGetTextureStreamingRenderAssetInfo() const
```

AST · строки 1873–1880

```
1875 Ветка препроцессора — #if WITH_EDITOR
1876   Возвращает false
1877   Ветка препроцессора — #else
1878     Возвращает GEnableAutoDetectNoStreamableTextures && bHasNoStreamableTextures
```

<a id="sym-1321619"></a>

## UPrimitiveComponent::PostEditImport

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1888 · function

```
void UPrimitiveComponent::PostEditImport()
```

AST · строки 1888–1903

```
1890 Вызывает Super::PostEditImport()
1892 Записывает в VisibilityId значение INDEX_NONE
1896 Если (IsTemplate()==false)
1898   Вызывает BodyInstance.FixupData(this)
1902 Вызывает ResetCustomPrimitiveData()
```

<a id="sym-1321620"></a>

## UPrimitiveComponent::PreSave

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1905 · function

```
void UPrimitiveComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1905–1947

```
1907 Вызывает Super::PreSave(ObjectSaveContext)
1909 Если (!IsTemplate() && ObjectSaveContext.IsCooking())
1912   Записывает в bHasNoStreamableTextures значение false
1914   Если (!GEnableAutoDetectNoStreamableTextures || (Mobility != EComponentMobility::Static))
1916     Завершает вызов без значения
1919   Объявляет — TArray<UMaterialInterface*> Materials;
1920   Вызывает GetUsedMaterials(Materials)
1921   Если (Materials.IsEmpty())
1923     Завершает вызов без значения
1926   Объявляет — TSet<const UTexture*> Textures;
1927   Перебор — for (UMaterialInterface* Material : Materials)
1929     Если (Material)
1931       Вызывает Material->GetReferencedTexturesAndOverrides(Textures)
1935   Объявляет — bool bHasStreamableTextures = false;
1936   Перебор — for (const UTexture* Texture : Textures)
1938     Если (Texture && Texture->IsCandidateForTextureStreamingOnPlatformDuringCook(ObjectSaveContext.GetTargetPlatform()))
1940       Записывает в bHasStreamableTextures значение true
1941       Выходит из ближайшего цикла или switch — break;
1945   Записывает в bHasNoStreamableTextures значение !bHasStreamableTextures
```

<a id="sym-1321621"></a>

## UPrimitiveComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1950 · function

```
void UPrimitiveComponent::BeginDestroy()
```

AST · строки 1950–2024

```
1953 Если (IsAttachedToStreamingManager())
1955   Вызывает IStreamingManager::Get().NotifyPrimitiveDetached(this)
1958 Если (FSimpleStreamableAssetManager::IsEnabled())
1974   Объявляет — const FSSAMPrimitiveHandle CapturedSSAMHandle = AutoRTFM::Open([&] { return SSAMPrimitiveHandle.Exchange(FSSAMPrimitiveHandle{}); });
1981   Объявляет — bool bMissedUnregister = false;
1982   Если (CapturedSSAMHandle.IsValid())
1984     Объявляет — const bool bStale = AutoRTFM::Open([&] { return CapturedSSAMHandle.IsStale(); });
1988     Записывает в bMissedUnregister значение !bStale
1991   Если (bMissedUnregister)
1998     Объявляет — static bool bLoggedOnce = false;
1999     Если (!bLoggedOnce)
2001       Записывает в bLoggedOnce значение true
2002       Вызывает UE_LOGF(LogPrimitiveComponent, Warning, "Component '%ls' held a live SSAM handle at BeginDestroy -- Unregister was missed. " "This component should be created and destroyed alongside its scene proxy. " "Further occurrences this session will be suppressed.", *GetPathName())
2011     Вызывает AutoRTFM::OnCommit([CapturedSSAMHandle] { FSimpleStreamableAssetManager::RecoverMissedUnregister(CapturedSSAMHandle); })
2018 Вызывает OnComponentPhysicsStateChanged.RemoveDynamic(this, &UPrimitiveComponent::HandlePostMigrationPhysicsStateChanged)
2020 Вызывает Super::BeginDestroy()
2023 Вызывает DetachFence.BeginFence()
```

<a id="sym-1321622"></a>

## UPrimitiveComponent::BeginDestroy::__anon391750f90302

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1975 · function

```
UPrimitiveComponent::BeginDestroy::__anon391750f90302
```

Лямбда AST · строки 1975–1977

```
1974 Захват лямбды — [&]
1976 Возвращает SSAMPrimitiveHandle.Exchange(FSSAMPrimitiveHandle{})
```

<a id="sym-1321623"></a>

## UPrimitiveComponent::BeginDestroy::__anon391750f90402

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 1985 · function

```
UPrimitiveComponent::BeginDestroy::__anon391750f90402
```

Лямбда AST · строки 1985–1987

```
1984 Захват лямбды — [&]
1986 Возвращает CapturedSSAMHandle.IsStale()
```

<a id="sym-1321624"></a>

## UPrimitiveComponent::BeginDestroy::__anon391750f90502

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2012 · function

```
UPrimitiveComponent::BeginDestroy::__anon391750f90502
```

Лямбда AST · строки 2012–2014

```
2011 Захват лямбды — [CapturedSSAMHandle]
2013 Вызывает FSimpleStreamableAssetManager::RecoverMissedUnregister(CapturedSSAMHandle)
```

<a id="sym-1321625"></a>

## UPrimitiveComponent::OnComponentDestroyed

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2026 · function

```
void UPrimitiveComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 2026–2048

```
2029 Вызывает SetGenerateOverlapEvents(false)
2031 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
2034   Объявляет — const bool bClearComponentOverlaps = (OverlappingComponents.Num() > 0) && !HasAnyInternalFlags(EInternalObjectFlags::Remote);
2035   Ветка препроцессора — #else
2036     Объявляет — const bool bClearComponentOverlaps = (OverlappingComponents.Num() > 0);
2040 Если (bClearComponentOverlaps)
2042   Объявляет — const bool bDoNotifies = true;
2043   Объявляет — const bool bSkipNotifySelf = false;
2044   Вызывает ClearComponentOverlaps(bDoNotifies, bSkipNotifySelf)
2047 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-1321626"></a>

## UPrimitiveComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2050 · function

```
bool UPrimitiveComponent::IsReadyForFinishDestroy()
```

AST · строки 2050–2054

```
2053 Возвращает Super::IsReadyForFinishDestroy() && DetachFence.IsFenceComplete()
```

<a id="sym-1321627"></a>

## UPrimitiveComponent::FinishDestroy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2056 · function

```
void UPrimitiveComponent::FinishDestroy()
```

AST · строки 2056–2061

```
2059 Вызывает check(SceneData.AttachmentCounter.GetValue() == 0)
2060 Вызывает Super::FinishDestroy()
```

<a id="sym-1321628"></a>

## UPrimitiveComponent::NeedsLoadForClient

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2063 · function

```
bool UPrimitiveComponent::NeedsLoadForClient() const
```

AST · строки 2063–2073

```
2065 Если (!IsVisible() && !IsCollisionEnabled() && !AlwaysLoadOnClient)
2067   Возвращает 0
2069 Иначе
2071   Возвращает Super::NeedsLoadForClient()
```

<a id="sym-1321629"></a>

## UPrimitiveComponent::NeedsLoadForServer

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2076 · function

```
bool UPrimitiveComponent::NeedsLoadForServer() const
```

AST · строки 2076–2086

```
2078 Если (!IsCollisionEnabled() && !AlwaysLoadOnServer)
2080   Возвращает 0
2082 Иначе
2084   Возвращает Super::NeedsLoadForServer()
```

<a id="sym-1321630"></a>

## UPrimitiveComponent::SetOwnerNoSee

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2088 · function

```
void UPrimitiveComponent::SetOwnerNoSee(bool bNewOwnerNoSee)
```

AST · строки 2088–2095

```
2090 Если (bOwnerNoSee != bNewOwnerNoSee)
2092   Записывает в bOwnerNoSee значение bNewOwnerNoSee
2093   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321631"></a>

## UPrimitiveComponent::SetOnlyOwnerSee

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2097 · function

```
void UPrimitiveComponent::SetOnlyOwnerSee(bool bNewOnlyOwnerSee)
```

AST · строки 2097–2104

```
2099 Если (bOnlyOwnerSee != bNewOnlyOwnerSee)
2101   Записывает в bOnlyOwnerSee значение bNewOnlyOwnerSee
2102   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321632"></a>

## UPrimitiveComponent::ShouldComponentAddToScene

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2106 · function

```
bool UPrimitiveComponent::ShouldComponentAddToScene() const
```

AST · строки 2106–2122

```
2108 Объявляет — bool bSceneAdd = USceneComponent::ShouldComponentAddToScene();
2110 Ветка препроцессора — #if WITH_EDITOR
2111   Объявляет — AActor* Owner = GetOwner();
2112   Объявляет — const bool bIsHiddenInEditor = GIsEditor && Owner && Owner->IsHiddenEd();
2113   Ветка препроцессора — #else
2114     Объявляет — const bool bIsHiddenInEditor = false;
2115     Объявляет — const bool bIsTemporarilyHiddenInEditor = false;
2118 Возвращает bSceneAdd && (ShouldRender() || (CastShadow && bCastHiddenShadow && !bIsHiddenInEditor) || (bAffectDynamicIndirectLighting && bAffectIndirectLightingWhileHidden && !bIsHiddenInEditor) || bRayTracingFarField)
```

<a id="sym-1321633"></a>

## UPrimitiveComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2124 · function

```
bool UPrimitiveComponent::ShouldCreatePhysicsState() const
```

AST · строки 2124–2160

```
2126 Если (IsBeingDestroyed())
2128   Возвращает false
2131 Объявляет — bool bShouldCreatePhysicsState = (IsRegistered() || (IsPreRegistering() && AllowsAsyncPhysicsStateCreation())) && (bAlwaysCreatePhysicsState || BodyInstance.GetCollisionEnabled() != ECollisionEnabled::NoCollision);
2133 Ветка препроцессора — #if WITH_EDITOR
2134   Если (BodyInstance.bSimulatePhysics)
2136     Если (UWorld* World = GetWorld())
2138       Если (World->IsGameWorld())
2140         Объявляет — const ECollisionEnabled::Type CollisionEnabled = GetCollisionEnabled();
2141         Если (CollisionEnabled == ECollisionEnabled::NoCollision || CollisionEnabled == ECollisionEnabled::QueryOnly)
2143           Вызывает UE_LOGF(LogPhysics, Warning, "Invalid Simulate Options: Body (%ls) is set to simulate physics but Collision Enabled is incompatible", *GetReadableName())
2150   Если (!bShouldCreatePhysicsState)
2152     Объявляет — UWorld* World = GetWorld();
2153     Если (World && World->bEnableTraceCollision && !GetComponentTransform().GetScale3D().IsNearlyZero())
2155       Записывает в bShouldCreatePhysicsState значение true
2159 Возвращает bShouldCreatePhysicsState
```

<a id="sym-1321634"></a>

## UPrimitiveComponent::HasValidPhysicsState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2162 · function

```
bool UPrimitiveComponent::HasValidPhysicsState() const
```

Возвращает результат BodyInstance.IsValidBodyInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2162–2165

```
2164 Возвращает BodyInstance.IsValidBodyInstance()
```

<a id="sym-1321635"></a>

## UPrimitiveComponent::IsComponentIndividuallySelected

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2167 · function

```
bool UPrimitiveComponent::IsComponentIndividuallySelected() const
```

AST · строки 2167–2177

```
2169 Объявляет — bool bIndividuallySelected = false;
2170 Ветка препроцессора — #if WITH_EDITOR
2171   Если (SelectionOverrideDelegate.IsBound())
2173     Записывает в bIndividuallySelected значение SelectionOverrideDelegate.Execute(this)
2176 Возвращает bIndividuallySelected
```

<a id="sym-1321636"></a>

## UPrimitiveComponent::ShouldRenderSelected

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2179 · function

```
bool UPrimitiveComponent::ShouldRenderSelected() const
```

AST · строки 2179–2189

```
2181 Если (bSelectable)
2183   Если (const AActor* Owner = GetOwner())
2185     Возвращает Owner->IsActorOrSelectionParentSelected()
2188 Возвращает false
```

<a id="sym-1321637"></a>

## UPrimitiveComponent::GetLevelInstanceEditingState

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2191 · function

```
bool UPrimitiveComponent::GetLevelInstanceEditingState() const
```

AST · строки 2191–2201

```
2193 Ветка препроцессора — #if WITH_EDITOR
2194   Если (const AActor* Owner = GetOwner())
2196     Возвращает Owner->IsInEditLevelInstanceHierarchy()
2200 Возвращает false
```

<a id="sym-1321638"></a>

## UPrimitiveComponent::SetVisibleInRayTracing

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2203 · function

```
void UPrimitiveComponent::SetVisibleInRayTracing(bool bNewVisibleInRayTracing)
```

AST · строки 2203–2210

```
2205 Если (bNewVisibleInRayTracing != bVisibleInRayTracing)
2207   Записывает в bVisibleInRayTracing значение bNewVisibleInRayTracing
2208   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321639"></a>

## UPrimitiveComponent::SetCastShadow

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2212 · function

```
void UPrimitiveComponent::SetCastShadow(bool NewCastShadow)
```

AST · строки 2212–2219

```
2214 Если (NewCastShadow != CastShadow)
2216   Записывает в CastShadow значение NewCastShadow
2217   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321640"></a>

## UPrimitiveComponent::SetEmissiveLightSource

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2221 · function

```
void UPrimitiveComponent::SetEmissiveLightSource(bool NewEmissiveLightSource)
```

AST · строки 2221–2228

```
2223 Если (NewEmissiveLightSource != bEmissiveLightSource)
2225   Записывает в bEmissiveLightSource значение NewEmissiveLightSource
2226   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321641"></a>

## UPrimitiveComponent::SetCastHiddenShadow

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2230 · function

```
void UPrimitiveComponent::SetCastHiddenShadow(bool NewCastHiddenShadow)
```

AST · строки 2230–2237

```
2232 Если (NewCastHiddenShadow != bCastHiddenShadow)
2234   Записывает в bCastHiddenShadow значение NewCastHiddenShadow
2235   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321642"></a>

## UPrimitiveComponent::SetCastInsetShadow

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2239 · function

```
void UPrimitiveComponent::SetCastInsetShadow(bool bInCastInsetShadow)
```

AST · строки 2239–2246

```
2241 Если (bInCastInsetShadow != bCastInsetShadow)
2243   Записывает в bCastInsetShadow значение bInCastInsetShadow
2244   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321643"></a>

## UPrimitiveComponent::SetCastContactShadow

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2248 · function

```
void UPrimitiveComponent::SetCastContactShadow(bool bInCastContactShadow)
```

AST · строки 2248–2255

```
2250 Если (bInCastContactShadow != bCastContactShadow)
2252   Записывает в bCastContactShadow значение bInCastContactShadow
2253   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321644"></a>

## UPrimitiveComponent::SetLightAttachmentsAsGroup

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2257 · function

```
void UPrimitiveComponent::SetLightAttachmentsAsGroup(bool bInLightAttachmentsAsGroup)
```

AST · строки 2257–2265

```
2259 Если (bInLightAttachmentsAsGroup != bLightAttachmentsAsGroup)
2261   Записывает в bLightAttachmentsAsGroup значение bInLightAttachmentsAsGroup
2262   Вызывает MarkRenderStateDirty()
2263   Вызывает MarkChildPrimitiveComponentRenderStateDirty()
```

<a id="sym-1321645"></a>

## UPrimitiveComponent::SetExcludeFromLightAttachmentGroup

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2267 · function

```
void UPrimitiveComponent::SetExcludeFromLightAttachmentGroup(bool bInExcludeFromLightAttachmentGroup)
```

AST · строки 2267–2274

```
2269 Если (bExcludeFromLightAttachmentGroup != bInExcludeFromLightAttachmentGroup)
2271   Записывает в bExcludeFromLightAttachmentGroup значение bInExcludeFromLightAttachmentGroup
2272   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321646"></a>

## UPrimitiveComponent::SetSingleSampleShadowFromStationaryLights

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2276 · function

```
void UPrimitiveComponent::SetSingleSampleShadowFromStationaryLights(bool bNewSingleSampleShadowFromStationaryLights)
```

AST · строки 2276–2283

```
2278 Если (bNewSingleSampleShadowFromStationaryLights != bSingleSampleShadowFromStationaryLights)
2280   Записывает в bSingleSampleShadowFromStationaryLights значение bNewSingleSampleShadowFromStationaryLights
2281   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321647"></a>

## UPrimitiveComponent::SetTranslucentSortPriority

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2285 · function

```
void UPrimitiveComponent::SetTranslucentSortPriority(int32 NewTranslucentSortPriority)
```

AST · строки 2285–2292

```
2287 Если (NewTranslucentSortPriority != TranslucencySortPriority)
2289   Записывает в TranslucencySortPriority значение NewTranslucentSortPriority
2290   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321648"></a>

## UPrimitiveComponent::SetAffectDistanceFieldLighting

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2294 · function

```
void UPrimitiveComponent::SetAffectDistanceFieldLighting(bool NewAffectDistanceFieldLighting)
```

AST · строки 2294–2301

```
2296 Если (NewAffectDistanceFieldLighting != bAffectDistanceFieldLighting)
2298   Записывает в bAffectDistanceFieldLighting значение NewAffectDistanceFieldLighting
2299   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321649"></a>

## UPrimitiveComponent::SetTranslucencySortDistanceOffset

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2303 · function

```
void UPrimitiveComponent::SetTranslucencySortDistanceOffset(float NewTranslucencySortDistanceOffset)
```

AST · строки 2303–2310

```
2305 Если ( !FMath::IsNearlyEqual(NewTranslucencySortDistanceOffset, TranslucencySortDistanceOffset) )
2307   Записывает в TranslucencySortDistanceOffset значение NewTranslucencySortDistanceOffset
2308   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321650"></a>

## UPrimitiveComponent::SetReceivesDecals

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2312 · function

```
void UPrimitiveComponent::SetReceivesDecals(bool bNewReceivesDecals)
```

AST · строки 2312–2319

```
2314 Если (bNewReceivesDecals != bReceivesDecals)
2316   Записывает в bReceivesDecals значение bNewReceivesDecals
2317   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321651"></a>

## UPrimitiveComponent::SetHoldout

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2321 · function

```
void UPrimitiveComponent::SetHoldout(bool bNewHoldout)
```

AST · строки 2321–2328

```
2323 Если (bHoldout != bNewHoldout)
2325   Записывает в bHoldout значение bNewHoldout
2326   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321652"></a>

## UPrimitiveComponent::SetAffectDynamicIndirectLighting

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2330 · function

```
void UPrimitiveComponent::SetAffectDynamicIndirectLighting(bool bNewAffectDynamicIndirectLighting)
```

AST · строки 2330–2337

```
2332 Если (bAffectDynamicIndirectLighting != bNewAffectDynamicIndirectLighting)
2334   Записывает в bAffectDynamicIndirectLighting значение bNewAffectDynamicIndirectLighting
2335   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321653"></a>

## UPrimitiveComponent::SetAffectIndirectLightingWhileHidden

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2340 · function

```
void UPrimitiveComponent::SetAffectIndirectLightingWhileHidden(bool bNewAffectIndirectLightingWhileHidden)
```

AST · строки 2340–2347

```
2342 Если (bAffectIndirectLightingWhileHidden != bNewAffectIndirectLightingWhileHidden)
2344   Записывает в bAffectIndirectLightingWhileHidden значение bNewAffectIndirectLightingWhileHidden
2345   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321654"></a>

## UPrimitiveComponent::PushSelectionToProxy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2350 · function

```
void UPrimitiveComponent::PushSelectionToProxy()
```

AST · строки 2350–2357

```
2353 Если (SceneProxy)
2355   Вызывает SceneProxy->SetSelection_GameThread(ShouldRenderSelected(), IsComponentIndividuallySelected())
```

<a id="sym-1321655"></a>

## UPrimitiveComponent::PushLevelInstanceEditingStateToProxy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2359 · function

```
void UPrimitiveComponent::PushLevelInstanceEditingStateToProxy(bool bInEditingState)
```

AST · строки 2359–2366

```
2362 Если (SceneProxy)
2364   Вызывает SceneProxy->SetLevelInstanceEditingState_GameThread(bInEditingState)
```

<a id="sym-1321656"></a>

## UPrimitiveComponent::PushEditorVisibilityToProxy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2368 · function

```
void UPrimitiveComponent::PushEditorVisibilityToProxy(uint64 InVisibility)
```

AST · строки 2368–2375

```
2371 Если (SceneProxy)
2373   Вызывает SceneProxy->SetHiddenEdViews_GameThread( InVisibility )
```

<a id="sym-1321657"></a>

## UPrimitiveComponent::PushPrimitiveColorToProxy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2378 · function

```
void UPrimitiveComponent::PushPrimitiveColorToProxy(const FLinearColor & InPrimitiveColor)
```

AST · строки 2378–2385

```
2381 Если (SceneProxy)
2383   Вызывает SceneProxy->SetPrimitiveColor_GameThread(InPrimitiveColor)
```

<a id="sym-1321658"></a>

## UPrimitiveComponent::GetHiddenEditorViews

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2389 · function

```
uint64 UPrimitiveComponent::GetHiddenEditorViews() const
```

AST · строки 2389–2393

```
2391 Объявляет — const AActor* OwnerActor = GetOwner();
2392 Возвращает OwnerActor ? OwnerActor->HiddenEditorViews : 0
```

<a id="sym-1321659"></a>

## UPrimitiveComponent::SetIsBeingMovedByEditor

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2395 · function

```
void UPrimitiveComponent::SetIsBeingMovedByEditor(bool bIsBeingMoved)
```

AST · строки 2395–2403

```
2397 Записывает в bIsBeingMovedByEditor значение bIsBeingMoved
2399 Если (SceneProxy)
2401   Вызывает SceneProxy->SetIsBeingMovedByEditor_GameThread(bIsBeingMoved)
```

<a id="sym-1321660"></a>

## UPrimitiveComponent::SetSelectionOutlineColorIndex

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2405 · function

```
void UPrimitiveComponent::SetSelectionOutlineColorIndex(uint8 InSelectionOutlineColorIndex)
```

AST · строки 2405–2416

```
2407 Объявляет — bool bShouldOverride = InSelectionOutlineColorIndex != 0;
2408 Записывает в SelectionOutlineColorIndex значение InSelectionOutlineColorIndex
2409 Обновляет bWantsEditorEffects операцией |= с bShouldOverride
2411 Если (SceneProxy)
2413   Вызывает SceneProxy->SetSelectionOutlineColorIndex_GameThread(InSelectionOutlineColorIndex)
2414   Вызывает SceneProxy->SetSelectionOverride_GameThread(bShouldOverride)
```

<a id="sym-1321661"></a>

## UPrimitiveComponent::SetOverlayColor

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2418 · function

```
void UPrimitiveComponent::SetOverlayColor(FColor InOverlayColor)
```

AST · строки 2418–2428

```
2420 Записывает в OverlayColor значение InOverlayColor
2421 Записывает в bWantsEditorEffects значение true
2423 Если (SceneProxy)
2425   Вызывает SceneProxy->SetOverlayColor_GameThread(InOverlayColor)
2426   Вызывает SceneProxy->SetSelectionOverride_GameThread(true)
```

<a id="sym-1321662"></a>

## UPrimitiveComponent::RemoveOverlayColor

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2430 · function

```
void UPrimitiveComponent::RemoveOverlayColor()
```

AST · строки 2430–2440

```
2432 Записывает в OverlayColor значение FColor(ForceInitToZero)
2433 Записывает в bWantsEditorEffects значение false
2435 Если (SceneProxy)
2437   Вызывает SceneProxy->SetOverlayColor_GameThread(OverlayColor)
2438   Вызывает SceneProxy->SetSelectionOverride_GameThread(false)
```

<a id="sym-1321663"></a>

## UPrimitiveComponent::ResetSceneVelocity

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2444 · function

```
void UPrimitiveComponent::ResetSceneVelocity()
```

AST · строки 2444–2450

```
2446 Если (SceneProxy)
2448   Вызывает SceneProxy->ResetSceneVelocity_GameThread()
```

<a id="sym-1321664"></a>

## UPrimitiveComponent::PushHoveredToProxy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2452 · function

```
void UPrimitiveComponent::PushHoveredToProxy(const bool bInHovered)
```

AST · строки 2452–2459

```
2455 Если (SceneProxy)
2457   Вызывает SceneProxy->SetHovered_GameThread(bInHovered)
```

<a id="sym-1321665"></a>

## UPrimitiveComponent::SetCullDistance

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2461 · function

```
void UPrimitiveComponent::SetCullDistance(const float NewCullDistance)
```

AST · строки 2461–2483

```
2463 Если (NewCullDistance >= 0.f && NewCullDistance != LDMaxDrawDistance)
2465   Объявляет — const float OldLDMaxDrawDistance = LDMaxDrawDistance;
2467   Записывает в LDMaxDrawDistance значение NewCullDistance
2469   Если (CachedMaxDrawDistance == 0.f || LDMaxDrawDistance < CachedMaxDrawDistance)
2471     Вызывает SetCachedMaxDrawDistance(LDMaxDrawDistance)
2473   Иначе
2473     Если (OldLDMaxDrawDistance == CachedMaxDrawDistance)
2475       Вызывает SetCachedMaxDrawDistance(LDMaxDrawDistance)
2477       Если (UWorld* World = GetWorld())
2479         Вызывает World->UpdateCullDistanceVolumes(nullptr, this)
```

<a id="sym-1321666"></a>

## UPrimitiveComponent::SetCachedMaxDrawDistance

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2485 · function

```
void UPrimitiveComponent::SetCachedMaxDrawDistance(const float NewCachedMaxDrawDistance)
```

AST · строки 2485–2499

```
2487 Объявляет — bool bNeverCull = bNeverDistanceCull || GetLODParentPrimitive();
2488 Объявляет — float NewMaxDrawDistance = bNeverCull ? 0.f : NewCachedMaxDrawDistance;
2490 Если ( !FMath::IsNearlyEqual(CachedMaxDrawDistance, NewMaxDrawDistance) )
2492   Записывает в CachedMaxDrawDistance значение NewMaxDrawDistance
2494   Если (GetScene() && SceneProxy)
2496     Вызывает GetScene()->UpdatePrimitiveDrawDistance(this, MinDrawDistance, NewMaxDrawDistance, GetVirtualTextureMainPassMaxDrawDistance())
```

<a id="sym-1321667"></a>

## UPrimitiveComponent::SetDepthPriorityGroup

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2502 · function

```
void UPrimitiveComponent::SetDepthPriorityGroup(ESceneDepthPriorityGroup NewDepthPriorityGroup)
```

AST · строки 2502–2509

```
2504 Если (DepthPriorityGroup != NewDepthPriorityGroup)
2506   Записывает в DepthPriorityGroup значение NewDepthPriorityGroup
2507   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321668"></a>

## UPrimitiveComponent::SetViewOwnerDepthPriorityGroup

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2513 · function

```
void UPrimitiveComponent::SetViewOwnerDepthPriorityGroup(bool bNewUseViewOwnerDepthPriorityGroup,ESceneDepthPriorityGroup NewViewOwnerDepthPriorityGroup)
```

AST · строки 2513–2521

```
2518 Записывает в bUseViewOwnerDepthPriorityGroup значение bNewUseViewOwnerDepthPriorityGroup
2519 Записывает в ViewOwnerDepthPriorityGroup значение NewViewOwnerDepthPriorityGroup
2520 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321669"></a>

## UPrimitiveComponent::IsWorldGeometry

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2523 · function

```
bool UPrimitiveComponent::IsWorldGeometry() const
```

AST · строки 2523–2531

```
2530 Возвращает Mobility != EComponentMobility::Movable && GetCollisionObjectType()==ECC_WorldStatic
```

<a id="sym-1321670"></a>

## UPrimitiveComponent::GetCollisionObjectType

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2533 · function

```
ECollisionChannel UPrimitiveComponent::GetCollisionObjectType() const
```

AST · строки 2533–2536

```
2535 Возвращает ECollisionChannel(BodyInstance.GetObjectType())
```

<a id="sym-1321671"></a>

## UPrimitiveComponent::SetBoundsScale

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2538 · function

```
void UPrimitiveComponent::SetBoundsScale(float NewBoundsScale)
```

AST · строки 2538–2543

```
2540 Записывает в BoundsScale значение NewBoundsScale
2541 Вызывает UpdateBounds()
2542 Вызывает MarkRenderTransformDirty()
```

<a id="sym-1321672"></a>

## UPrimitiveComponent::GetMaterial

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2545 · function

```
UMaterialInterface * UPrimitiveComponent::GetMaterial(int32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2545–2549

```
2548 Возвращает nullptr
```

<a id="sym-1321673"></a>

## UPrimitiveComponent::GetMaterialIndex

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2551 · function

```
int32 UPrimitiveComponent::GetMaterialIndex(FName MaterialSlotName) const
```

AST · строки 2551–2555

```
2554 Возвращает INDEX_NONE
```

<a id="sym-1321674"></a>

## UPrimitiveComponent::GetMaterialSlotNames

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2557 · function

```
TArray<FName> UPrimitiveComponent::GetMaterialSlotNames() const
```

AST · строки 2557–2561

```
2560 Возвращает TArray<FName>()
```

<a id="sym-1321675"></a>

## UPrimitiveComponent::IsMaterialSlotNameValid

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2563 · function

```
bool UPrimitiveComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2563–2567

```
2566 Возвращает false
```

<a id="sym-1321676"></a>

## UPrimitiveComponent::GetMaterialByName

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2569 · function

```
UMaterialInterface * UPrimitiveComponent::GetMaterialByName(FName MaterialSlotName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2569–2572

```
2571 Возвращает nullptr
```

<a id="sym-1321677"></a>

## UPrimitiveComponent::SetMaterial

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2574 · function

```
void UPrimitiveComponent::SetMaterial(int32 Index,UMaterialInterface * InMaterial)
```

AST · строки 2574–2577

```
2575 Пустое тело функции.
```

<a id="sym-1321678"></a>

## UPrimitiveComponent::SetMaterialByName

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2579 · function

```
void UPrimitiveComponent::SetMaterialByName(FName MaterialSlotName,class UMaterialInterface * Material)
```

AST · строки 2579–2582

```
2580 Пустое тело функции.
```

<a id="sym-1321679"></a>

## UPrimitiveComponent::GetNumMaterials

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2584 · function

```
int32 UPrimitiveComponent::GetNumMaterials() const
```

AST · строки 2584–2588

```
2587 Возвращает 0
```

<a id="sym-1321680"></a>

## UPrimitiveComponent::CreateAndSetMaterialInstanceDynamic

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2590 · function

```
UMaterialInstanceDynamic * UPrimitiveComponent::CreateAndSetMaterialInstanceDynamic(int32 ElementIndex)
```

AST · строки 2590–2607

```
2592 Объявляет — UMaterialInterface* MaterialInstance = GetMaterial(ElementIndex);
2593 Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(MaterialInstance);
2595 Если (MaterialInstance && !MID)
2598   Записывает в MID значение UMaterialInstanceDynamic::Create(MaterialInstance, this)
2599   Вызывает SetMaterial(ElementIndex, MID)
2601 Иначе
2601   Если (!MaterialInstance)
2603     Вызывает UE_LOGF(LogPrimitiveComponent, Warning, "CreateAndSetMaterialInstanceDynamic on %ls: Material index %d is invalid.", *GetPathName(), ElementIndex)
2606 Возвращает MID
```

<a id="sym-1321681"></a>

## UPrimitiveComponent::CreateAndSetMaterialInstanceDynamicFromMaterial

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2609 · function

```
UMaterialInstanceDynamic * UPrimitiveComponent::CreateAndSetMaterialInstanceDynamicFromMaterial(int32 ElementIndex,class UMaterialInterface * Parent)
```

AST · строки 2609–2618

```
2611 Если (Parent)
2613   Вызывает SetMaterial(ElementIndex, Parent)
2614   Возвращает CreateAndSetMaterialInstanceDynamic(ElementIndex)
2617 Возвращает NULL
```

<a id="sym-1321682"></a>

## UPrimitiveComponent::CreateDynamicMaterialInstance

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2620 · function

```
UMaterialInstanceDynamic * UPrimitiveComponent::CreateDynamicMaterialInstance(int32 ElementIndex,class UMaterialInterface * SourceMaterial,FName OptionalName)
```

AST · строки 2620–2644

```
2622 Если (SourceMaterial)
2624   Вызывает SetMaterial(ElementIndex, SourceMaterial)
2627 Объявляет — UMaterialInterface* MaterialInstance = GetMaterial(ElementIndex);
2628 Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(MaterialInstance);
2630 Если (MaterialInstance && !MID)
2633   Записывает в MID значение UMaterialInstanceDynamic::Create(MaterialInstance, this, OptionalName)
2634   Вызывает SetMaterial(ElementIndex, MID)
2636 Иначе
2636   Если (!MaterialInstance)
2638     Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
2639       Вызывает UE_LOGF(LogPrimitiveComponent, Warning, "CreateDynamicMaterialInstance on %ls: Material index %d is invalid.", *GetPathName(), ElementIndex)
2643 Возвращает MID
```

<a id="sym-1321683"></a>

## UPrimitiveComponent::ResetCustomPrimitiveData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2646 · function

```
void UPrimitiveComponent::ResetCustomPrimitiveData()
```

Выполняет присваивание CustomPrimitiveDataInternal.Data из CustomPrimitiveData.Data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2646–2649

```
2648 Записывает в CustomPrimitiveDataInternal.Data значение CustomPrimitiveData.Data
```

<a id="sym-1321684"></a>

## SetPrimitiveData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2652 · function

```
bool SetPrimitiveData(FCustomPrimitiveData & PrimitiveData,int32 DataIndex,TConstArrayView<float> Values)
```

AST · строки 2652–2679

```
2655 Если (DataIndex >= 0 && DataIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats && Values.Num() > 0)
2658   Объявляет — const int32 NeededFloats = FMath::Min(DataIndex + Values.Num(), FCustomPrimitiveData::NumCustomPrimitiveDataFloats);
2661   Объявляет — const int32 NumValuesToSet = FMath::Min(Values.Num(), FCustomPrimitiveData::NumCustomPrimitiveDataFloats - DataIndex);
2664   Если (NeededFloats > PrimitiveData.Data.Num())
2666     Вызывает PrimitiveData.Data.SetNumZeroed(NeededFloats)
2670   Если (FMemory::Memcmp(&PrimitiveData.Data[DataIndex], Values.GetData(), NumValuesToSet * sizeof(float)) != 0)
2672     Вызывает FMemory::Memcpy(&PrimitiveData.Data[DataIndex], Values.GetData(), NumValuesToSet * sizeof(float))
2674     Возвращает true
2678 Возвращает false
```

<a id="sym-1321685"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataInternal

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2681 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataInternal(int32 DataIndex,TConstArrayView<float> Values)
```

AST · строки 2681–2691

```
2683 Если (SetPrimitiveData(CustomPrimitiveDataInternal, DataIndex, Values))
2685   Объявляет — UWorld* World = GetWorld();
2686   Если (World && World->Scene)
2688     Вызывает World->Scene->UpdateCustomPrimitiveData(this)
```

<a id="sym-1321686"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2693 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveData(int32 DataIndex,TConstArrayView<float> Values)
```

AST · строки 2693–2700

```
2695 Если (SetPrimitiveData(CustomPrimitiveData, DataIndex, Values))
2697   Вызывает ResetCustomPrimitiveData()
2698   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321687"></a>

## UPrimitiveComponent::GetCustomPrimitiveDataIndexForScalarParameter

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2702 · function

```
int32 UPrimitiveComponent::GetCustomPrimitiveDataIndexForScalarParameter(FName ParameterName) const
```

AST · строки 2702–2719

```
2704 Объявляет — const int32 NumMaterials = GetNumMaterials();
2706 Цикл — for (int32 i = 0; i < NumMaterials; ++i)
2708   Если (UMaterialInterface* Material = GetMaterial(i))
2710     Объявляет — FMaterialParameterMetadata ParameterMetadata;
2711     Если (Material->GetParameterValue(EMaterialParameterType::Scalar, FMemoryImageMaterialParameterInfo(ParameterName), ParameterMetadata, EMaterialGetParameterValueFlags::CheckAll))
2713       Возвращает ParameterMetadata.PrimitiveDataIndex
2718 Возвращает INDEX_NONE
```

<a id="sym-1321688"></a>

## UPrimitiveComponent::GetCustomPrimitiveDataIndexForVectorParameter

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2721 · function

```
int32 UPrimitiveComponent::GetCustomPrimitiveDataIndexForVectorParameter(FName ParameterName) const
```

AST · строки 2721–2738

```
2723 Объявляет — const int32 NumMaterials = GetNumMaterials();
2725 Цикл — for (int32 i = 0; i < NumMaterials; ++i)
2727   Если (UMaterialInterface* Material = GetMaterial(i))
2729     Объявляет — FMaterialParameterMetadata ParameterMetadata;
2730     Если (Material->GetParameterValue(EMaterialParameterType::Vector, FMemoryImageMaterialParameterInfo(ParameterName), ParameterMetadata, EMaterialGetParameterValueFlags::CheckAll))
2732       Возвращает ParameterMetadata.PrimitiveDataIndex
2737 Возвращает INDEX_NONE
```

<a id="sym-1321689"></a>

## UPrimitiveComponent::SetScalarParameterForCustomPrimitiveData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2740 · function

```
void UPrimitiveComponent::SetScalarParameterForCustomPrimitiveData(FName ParameterName,float Value)
```

AST · строки 2740–2748

```
2742 Объявляет — int32 PrimitiveDataIndex = GetCustomPrimitiveDataIndexForScalarParameter(ParameterName);
2744 Если (PrimitiveDataIndex > INDEX_NONE)
2746   Вызывает SetCustomPrimitiveDataInternal(PrimitiveDataIndex, {Value})
```

<a id="sym-1321690"></a>

## UPrimitiveComponent::SetVectorParameterForCustomPrimitiveData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2750 · function

```
void UPrimitiveComponent::SetVectorParameterForCustomPrimitiveData(FName ParameterName,FVector4 Value)
```

AST · строки 2750–2759

```
2752 Объявляет — const int32 PrimitiveDataIndex = GetCustomPrimitiveDataIndexForVectorParameter(ParameterName);
2754 Если (PrimitiveDataIndex > INDEX_NONE)
2756   Объявляет — FVector4f ValueFlt(Value);
2757   Вызывает SetCustomPrimitiveDataInternal(PrimitiveDataIndex, { ValueFlt.X, ValueFlt.Y, ValueFlt.Z, ValueFlt.W })
```

<a id="sym-1321691"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataFloat

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2761 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataFloat(int32 DataIndex,float Value)
```

Передаёт управление SetCustomPrimitiveDataInternal с аргументами DataIndex, {Value}. Сам вызов записан как отдельная инструкция.

AST · строки 2761–2764

```
2763 Вызывает SetCustomPrimitiveDataInternal(DataIndex, {Value})
```

<a id="sym-1321692"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector2

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2766 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector2(int32 DataIndex,FVector2D Value)
```

AST · строки 2766–2771

```
2769 Объявляет — FVector2f ValueFlt(Value);
2770 Вызывает SetCustomPrimitiveDataInternal(DataIndex, {ValueFlt.X, ValueFlt.Y})
```

<a id="sym-1321693"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector2f

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2773 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector2f(int32 DataIndex,FVector2f Value)
```

Передаёт управление SetCustomPrimitiveDataInternal с аргументами DataIndex, { Value.X, Value.Y }. Сам вызов записан как отдельная инструкция.

AST · строки 2773–2776

```
2775 Вызывает SetCustomPrimitiveDataInternal(DataIndex, { Value.X, Value.Y })
```

<a id="sym-1321694"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector3

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2778 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector3(int32 DataIndex,FVector Value)
```

AST · строки 2778–2783

```
2781 Объявляет — FVector3f ValueFlt(Value);
2782 Вызывает SetCustomPrimitiveDataInternal(DataIndex, {ValueFlt.X, ValueFlt.Y, ValueFlt.Z})
```

<a id="sym-1321695"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector3f

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2785 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector3f(int32 DataIndex,FVector3f Value)
```

Передаёт управление SetCustomPrimitiveDataInternal с аргументами DataIndex, { Value.X, Value.Y, Value.Z }. Сам вызов записан как отдельная инструкция.

AST · строки 2785–2788

```
2787 Вызывает SetCustomPrimitiveDataInternal(DataIndex, { Value.X, Value.Y, Value.Z })
```

<a id="sym-1321696"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector4

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2790 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector4(int32 DataIndex,FVector4 Value)
```

AST · строки 2790–2795

```
2793 Объявляет — FVector4f ValueFlt(Value);
2794 Вызывает SetCustomPrimitiveDataInternal(DataIndex, {ValueFlt.X, ValueFlt.Y, ValueFlt.Z, ValueFlt.W})
```

<a id="sym-1321697"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector4f

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2797 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector4f(int32 DataIndex,FVector4f Value)
```

Передаёт управление SetCustomPrimitiveDataInternal с аргументами DataIndex, { Value.X, Value.Y, Value.Z, Value.W }. Сам вызов записан как отдельная инструкция.

AST · строки 2797–2800

```
2799 Вызывает SetCustomPrimitiveDataInternal(DataIndex, { Value.X, Value.Y, Value.Z, Value.W })
```

<a id="sym-1321698"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2802 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataFloatArray(int32 DataIndex,const TArray<float> & Values)
```

AST · строки 2802–2805

```
2804 Вызывает SetCustomPrimitiveDataInternal(DataIndex, MakeConstArrayView(Values.GetData(), Values.Num()))
```

<a id="sym-1321699"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2807 · function

```
void UPrimitiveComponent::SetCustomPrimitiveDataFloatArray(int32 DataIndex,TConstArrayView<float> Values)
```

Передаёт управление SetCustomPrimitiveDataInternal с аргументами DataIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 2807–2810

```
2809 Вызывает SetCustomPrimitiveDataInternal(DataIndex, Values)
```

<a id="sym-1321700"></a>

## UPrimitiveComponent::SetScalarParameterForDefaultCustomPrimitiveData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2812 · function

```
void UPrimitiveComponent::SetScalarParameterForDefaultCustomPrimitiveData(FName ParameterName,float Value)
```

AST · строки 2812–2820

```
2814 Объявляет — int32 PrimitiveDataIndex = GetCustomPrimitiveDataIndexForScalarParameter(ParameterName);
2816 Если (PrimitiveDataIndex > INDEX_NONE)
2818   Вызывает SetDefaultCustomPrimitiveData(PrimitiveDataIndex, { Value })
```

<a id="sym-1321701"></a>

## UPrimitiveComponent::SetVectorParameterForDefaultCustomPrimitiveData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2822 · function

```
void UPrimitiveComponent::SetVectorParameterForDefaultCustomPrimitiveData(FName ParameterName,FVector4 Value)
```

AST · строки 2822–2832

```
2824 Объявляет — const int32 PrimitiveDataIndex = GetCustomPrimitiveDataIndexForVectorParameter(ParameterName);
2826 Если (PrimitiveDataIndex > INDEX_NONE)
2829   Объявляет — FVector4f ValueFlt(Value);
2830   Вызывает SetDefaultCustomPrimitiveData(PrimitiveDataIndex, { ValueFlt.X, ValueFlt.Y, ValueFlt.Z, ValueFlt.W })
```

<a id="sym-1321702"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloat

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2834 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloat(int32 DataIndex,float Value)
```

Передаёт управление SetDefaultCustomPrimitiveData с аргументами DataIndex, { Value }. Сам вызов записан как отдельная инструкция.

AST · строки 2834–2837

```
2836 Вызывает SetDefaultCustomPrimitiveData(DataIndex, { Value })
```

<a id="sym-1321703"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2839 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2(int32 DataIndex,FVector2D Value)
```

AST · строки 2839–2843

```
2841 Объявляет — FVector2f ValueFlt(Value);
2842 Вызывает SetDefaultCustomPrimitiveData(DataIndex, { ValueFlt.X, ValueFlt.Y })
```

<a id="sym-1321704"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2f

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2845 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2f(int32 DataIndex,FVector2f Value)
```

Передаёт управление SetDefaultCustomPrimitiveData с аргументами DataIndex, { Value.X, Value.Y }. Сам вызов записан как отдельная инструкция.

AST · строки 2845–2848

```
2847 Вызывает SetDefaultCustomPrimitiveData(DataIndex, { Value.X, Value.Y })
```

<a id="sym-1321705"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2850 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3(int32 DataIndex,FVector Value)
```

AST · строки 2850–2854

```
2852 Объявляет — FVector3f ValueFlt(Value);
2853 Вызывает SetDefaultCustomPrimitiveData(DataIndex, { ValueFlt.X, ValueFlt.Y, ValueFlt.Z })
```

<a id="sym-1321706"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3f

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2856 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3f(int32 DataIndex,FVector3f Value)
```

Передаёт управление SetDefaultCustomPrimitiveData с аргументами DataIndex, { Value.X, Value.Y, Value.Z }. Сам вызов записан как отдельная инструкция.

AST · строки 2856–2859

```
2858 Вызывает SetDefaultCustomPrimitiveData(DataIndex, { Value.X, Value.Y, Value.Z })
```

<a id="sym-1321707"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2861 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4(int32 DataIndex,FVector4 Value)
```

AST · строки 2861–2865

```
2863 Объявляет — FVector4f ValueFlt(Value);
2864 Вызывает SetDefaultCustomPrimitiveData(DataIndex, { ValueFlt.X, ValueFlt.Y, ValueFlt.Z, ValueFlt.W })
```

<a id="sym-1321708"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4f

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2867 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4f(int32 DataIndex,FVector4f Value)
```

Передаёт управление SetDefaultCustomPrimitiveData с аргументами DataIndex, { Value.X, Value.Y, Value.Z, Value.W }. Сам вызов записан как отдельная инструкция.

AST · строки 2867–2870

```
2869 Вызывает SetDefaultCustomPrimitiveData(DataIndex, { Value.X, Value.Y, Value.Z, Value.W })
```

<a id="sym-1321709"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2872 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray(int32 DataIndex,const TArray<float> & Values)
```

AST · строки 2872–2875

```
2874 Вызывает SetDefaultCustomPrimitiveData(DataIndex, MakeConstArrayView(Values.GetData(), Values.Num()))
```

<a id="sym-1321710"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2877 · function

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray(int32 DataIndex,TConstArrayView<float> Values)
```

Передаёт управление SetDefaultCustomPrimitiveData с аргументами DataIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 2877–2880

```
2879 Вызывает SetDefaultCustomPrimitiveData(DataIndex, Values)
```

<a id="sym-1321711"></a>

## UPrimitiveComponent::GatherDefaultCustomPrimitiveDataParametersFromMaterials

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2882 · function

```
void UPrimitiveComponent::GatherDefaultCustomPrimitiveDataParametersFromMaterials(TArray<TPair<uint8,FCustomPrimitiveDataParameter>> & OutParameters,int32 & OutMaxPrimitiveDataIndex)
```

AST с фрагментами · строки 2882–2935

```
2884 Вызывает OutParameters.Reset()
2886 Объявляет — const int32 NumMaterials = GetNumMaterials();
2888 Цикл — for (int32 i = 0; i < NumMaterials; ++i)
2890   Объявляет — UMaterialInterface* MaterialInterface = GetMaterial(i);
2892   Если (MaterialInterface == nullptr)
2894     Переходит к следующей итерации — continue;
2897   Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> Parameters;
2899   Объявляет — auto GatherForType = [this, &Parameters, &OutParameters, MaterialInterface, &OutMaxPrimitiveDataIndex](const EMaterialParameterType Type, const int32 TypeSize) { Parameters.Reset(); MaterialInterface->GetAllParametersOfType(Type, Parameters); for (const TPair<FMaterialParameterInfo, FMaterialParameterMetadata>& Parameter : Parameters) { const FMaterialParameterInfo& Info = Parameter.Key; const FMaterialParameterMetadata& ParameterMetadata = Parameter.Value; if (ParameterMetadata.PrimitiveDataIndex > INDEX_NONE) { OutParameters.Emplace( static_cast<uint8>(ParameterMetadata.PrimitiveDataIndex), FCustomPrimitiveDataParameter { .Component = this, .Material = MaterialInterface, .Info = Info, .IndexOffset = 0, .Type = Type, #if WITH_EDITOR .ExpressionID = ParameterMetadata.ExpressionGuid, #endif // WITH_EDITOR } ); OutMaxPrimitiveDataIndex = FMath::Max(OutMaxPrimitiveDataIndex, ParameterMetadata.PrimitiveDataIndex + TypeSize - 1); } } };
2932   Вызывает GatherForType(EMaterialParameterType::Vector, 4)
2933   Вызывает GatherForType(EMaterialParameterType::Scalar, 1)
```

<a id="sym-1321712"></a>

## UPrimitiveComponent::GatherDefaultCustomPrimitiveDataParametersFromMaterials::__anon391750f90602

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2900 · function

```
UPrimitiveComponent::GatherDefaultCustomPrimitiveDataParametersFromMaterials::__anon391750f90602(const EMaterialParameterType Type, const int32 TypeSize)
```

Лямбда AST с фрагментами · строки 2900–2930

```
2899 Захват лямбды — [this, &Parameters, &OutParameters, MaterialInterface, &OutMaxPrimitiveDataIndex]
2901 Вызывает Parameters.Reset()
2903 Вызывает MaterialInterface->GetAllParametersOfType(Type, Parameters)
2905 Перебор — for (const TPair<FMaterialParameterInfo, FMaterialParameterMetadata>& Parameter : Parameters)
2907   Объявляет — const FMaterialParameterInfo& Info = Parameter.Key;
2908   Объявляет — const FMaterialParameterMetadata& ParameterMetadata = Parameter.Value;
2910   Если (ParameterMetadata.PrimitiveDataIndex > INDEX_NONE)
2912     Вызывает OutParameters.Emplace( static_cast<uint8>(ParameterMetadata.PrimitiveDataIndex), FCustomPrimitiveDataParameter { .Component = this, .Material = MaterialInterface, .Info = Info, .IndexOffset = 0, .Type = Type, #if WITH_EDITOR .ExpressionID = ParameterMetadata.ExpressionGuid, #endif // WITH_EDITOR } )
2927     Записывает в OutMaxPrimitiveDataIndex значение FMath::Max(OutMaxPrimitiveDataIndex, ParameterMetadata.PrimitiveDataIndex + TypeSize - 1)
```

<a id="sym-1321713"></a>

## UPrimitiveComponent::SetupDefaultCustomPrimitiveDataFromMaterials

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2937 · function

```
void UPrimitiveComponent::SetupDefaultCustomPrimitiveDataFromMaterials()
```

AST · строки 2937–2975

```
2939 Объявляет — TArray<TPair<uint8, FCustomPrimitiveDataParameter>> Parameters;
2940 Объявляет — int32 MaxPrimitiveDataIndex = INDEX_NONE;
2942 Вызывает GatherDefaultCustomPrimitiveDataParametersFromMaterials(Parameters, MaxPrimitiveDataIndex)
2944 Вызывает CustomPrimitiveData.Data.SetNumZeroed(MaxPrimitiveDataIndex + 1)
2946 Перебор — for (const auto& [PrimIdx, Parameter] : Parameters)
2948   Если (!Parameter.Material.IsValid())
2950     Переходит к следующей итерации — continue;
2953   Если (Parameter.Type == EMaterialParameterType::Scalar)
2955     Объявляет — float Value = 0.f;
2956     Если (Parameter.Material->GetScalarParameterValue(Parameter.Info, Value))
2958       Вызывает SetDefaultCustomPrimitiveDataFloat(PrimIdx, Value)
2961   Иначе
2961     Если (Parameter.Type == EMaterialParameterType::Vector)
2963       Объявляет — FVector4 Value(ForceInitToZero);
2964       Если (Parameter.Material->GetDoubleVectorParameterDefaultValue(Parameter.Info, Value))
2966         Вызывает SetDefaultCustomPrimitiveDataVector4(PrimIdx, Value)
2969     Иначе
2972       Вызывает ensure(false)
```

<a id="sym-1321714"></a>

## UPrimitiveComponent::GetMaterialFromCollisionFaceIndex

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 2977 · function

```
UMaterialInterface * UPrimitiveComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

AST · строки 2977–2982

```
2980 Записывает в SectionIndex значение 0
2981 Возвращает nullptr
```

<a id="sym-1321715"></a>

## FScopedMoveCompTimer::FScopedMoveCompTimer

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3027 · function

```
FScopedMoveCompTimer::FScopedMoveCompTimer(AActor * Actor,const FVector & Delta)
```

AST · строки 3027–3044

```
3028 Инициализирует — : StartTime(0.0) , MoveIndex(-1) , bDidLineCheck(false) , bDidEncroachCheck(false)
3033 Если (GShouldLogOutAFrameOfMoveComponent)
3036   Записывает в MoveIndex значение Moves.AddZeroed(1)
3037   Записывает в Moves(MoveIndex).Actor значение Actor
3038   Записывает в Moves(MoveIndex).Depth значение Depth
3039   Записывает в Moves(MoveIndex).Delta значение Delta
3040   Операция — Depth++
3042   Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1321716"></a>

## FScopedMoveCompTimer::~FScopedMoveCompTimer

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3046 · function

```
FScopedMoveCompTimer::~FScopedMoveCompTimer()
```

AST · строки 3046–3084

```
3048 Если (GShouldLogOutAFrameOfMoveComponent)
3051   Объявляет — const double TakeTime = FPlatformTime::Seconds() - StartTime;
3053   Вызывает check(Depth > 0)
3054   Вызывает check(MoveIndex < Moves.Num())
3057   Записывает в Moves(MoveIndex).Time значение TakeTime
3058   Записывает в Moves(MoveIndex).bDidLineCheck значение bDidLineCheck
3059   Записывает в Moves(MoveIndex).bDidEncroachCheck значение bDidEncroachCheck
3061   Операция — Depth--
3064   Если (Depth == 0)
3066     Цикл — for(int32 MoveIdx=0; MoveIdx<Moves.Num(); MoveIdx++)
3068       Объявляет — const FMoveTimer& Move = Moves(MoveIdx);
3071       Объявляет — FString Indent;
3072       Цикл — for(int32 i=0; i<Move.Depth; i++)
3074         Обновляет Indent операцией += с TEXT("  ")
3077       Вызывает UE_LOGF(LogPrimitiveComponent, Log, "MOVE%ls - %ls %5.2fms (%f %f %f) %d %d %ls", *Indent, *Move.Actor->GetName(), Move.Time * 1000.f, Move.Delta.X, Move.Delta.Y, Move.Delta.Z, Move.bDidLineCheck, Move.bDidEncroachCheck, *Move.Actor->GetDetailedInfo())
3081     Вызывает Moves.Reset()
```

<a id="sym-1321717"></a>

## PullBackHit

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3095 · function

```
void PullBackHit(FHitResult & Hit,const FVector & Start,const FVector & End,const float Dist)
```

AST · строки 3095–3099

```
3097 Объявляет — const float DesiredTimeBack = FMath::Clamp(0.1f, 0.1f/Dist, 1.f/Dist) + 0.001f;
3098 Записывает в Hit.Time значение FMath::Clamp( Hit.Time - DesiredTimeBack, 0.f, 1.f )
```

<a id="sym-1321718"></a>

## ShouldIgnoreHitResult

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3115 · function

```
bool ShouldIgnoreHitResult(const UWorld * InWorld,FHitResult const & TestHit,FVector const & MovementDirDenormalized,const AActor * MovingActor,EMoveComponentFlags MoveFlags)
```

AST · строки 3115–3168

```
3117 Если (TestHit.bBlockingHit)
3120   Если ( (MoveFlags & MOVECOMP_IgnoreBases) && MovingActor )
3123     Объявляет — AActor const* const HitActor = TestHit.HitObjectHandle.FetchActor();
3124     Если (HitActor)
3126       Если (MovingActor->IsBasedOnActor(HitActor) || HitActor->IsBasedOnActor(MovingActor))
3128         Возвращает true
3135   Если ( (TestHit.Distance < PrimitiveComponentCVars::HitDistanceToleranceCVar || TestHit.bStartPenetrating) && !(MoveFlags & MOVECOMP_NeverIgnoreBlockingOverlaps) )
3137     Объявляет — const float DotTolerance = PrimitiveComponentCVars::InitialOverlapToleranceCVar;
3140     Объявляет — const FVector MovementDir = MovementDirDenormalized.GetSafeNormal();
3141     Объявляет — const float MoveDot = (TestHit.ImpactNormal | MovementDir);
3143     Объявляет — const bool bMovingOut = MoveDot > DotTolerance;
3145     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3147       Если (CVarShowInitialOverlaps != 0)
3149         Вызывает UE_LOGF(LogTemp, Log, "Overlapping %ls Dir %ls Dot %f Normal %ls Depth %f", *GetNameSafe(TestHit.Component.Get()), *MovementDir.ToString(), MoveDot, *TestHit.ImpactNormal.ToString(), TestHit.PenetrationDepth)
3150         Вызывает DrawDebugDirectionalArrow(InWorld, TestHit.TraceStart, TestHit.TraceStart + 30.f * TestHit.ImpactNormal, 5.f, bMovingOut ? FColor(64,128,255) : FColor(255,64,64), false, 4.f)
3151         Если (TestHit.PenetrationDepth > UE_KINDA_SMALL_NUMBER)
3153           Вызывает DrawDebugDirectionalArrow(InWorld, TestHit.TraceStart, TestHit.TraceStart + TestHit.PenetrationDepth * TestHit.Normal, 5.f, FColor(64,255,64), false, 4.f)
3160     Если (bMovingOut)
3162       Возвращает true
3167 Возвращает false
```

<a id="sym-1321719"></a>

## ShouldIgnoreOverlapResult

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3170 · function

```
bool ShouldIgnoreOverlapResult(const UWorld * World,const AActor * ThisActor,const UPrimitiveComponent & ThisComponent,const FActorInstanceHandle & OtherActor,const UPrimitiveComponent & OtherComponent,bool bCheckOverlapFlags)
```

AST · строки 3170–3198

```
3173 Если (&ThisComponent == &OtherComponent)
3175   Возвращает true
3178 Если (bCheckOverlapFlags)
3181   Если (!ThisComponent.GetGenerateOverlapEvents() || !OtherComponent.GetGenerateOverlapEvents())
3183     Возвращает true
3187 Если (!ThisActor || !OtherActor)
3189   Возвращает true
3192 Если (!World || OtherActor == World->GetWorldSettings() || (OtherActor.GetCachedActor() && !OtherActor.GetCachedActor()->IsActorInitialized()))
3194   Возвращает true
3197 Возвращает false
```

<a id="sym-1321720"></a>

## UPrimitiveComponent::InitSweepCollisionParams

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3201 · function

```
void UPrimitiveComponent::InitSweepCollisionParams(FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam) const
```

AST · строки 3201–3209

```
3203 Записывает в OutResponseParam.CollisionResponse значение BodyInstance.GetResponseToChannels()
3204 Вызывает OutParams.AddIgnoredActors(MoveIgnoreActors)
3205 Вызывает OutParams.AddIgnoredComponents(MoveIgnoreComponents)
3206 Записывает в OutParams.bTraceComplex значение bTraceComplexOnMove
3207 Записывает в OutParams.bReturnPhysicalMaterial значение bReturnMaterialOnMove
3208 Записывает в OutParams.IgnoreMask значение GetMoveIgnoreMask()
```

<a id="sym-1321721"></a>

## UPrimitiveComponent::SetMoveIgnoreMask

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3211 · function

```
void UPrimitiveComponent::SetMoveIgnoreMask(FMaskFilter InMoveIgnoreMask)
```

AST · строки 3211–3217

```
3213 Если (ensure(InMoveIgnoreMask < (1 << NumExtraFilterBits)))
3215   Записывает в MoveIgnoreMask значение InMoveIgnoreMask
```

<a id="sym-1321722"></a>

## UPrimitiveComponent::ShouldComponentIgnoreHitResult

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3219 · function

```
bool UPrimitiveComponent::ShouldComponentIgnoreHitResult(FHitResult const & TestHit,EMoveComponentFlags MoveFlags)
```

AST · строки 3219–3241

```
3222 Если (MoveFlags & MOVECOMP_CheckBlockingRootActorInIgnoreList && MoveIgnoreActors.Num())
3227   Объявляет — AActor const* const HitActor = TestHit.HitObjectHandle.FetchActor();
3228   Если (HitActor)
3230     Если (USceneComponent* RootSceneComp = HitActor->GetRootComponent())
3232       Если (AActor* RootActor = RootSceneComp->GetAttachmentRootActor())
3234         Возвращает MoveIgnoreActors.Contains(RootActor)
3240 Возвращает false
```

<a id="sym-1321723"></a>

## UPrimitiveComponent::GetCollisionShape

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3243 · function

```
FCollisionShape UPrimitiveComponent::GetCollisionShape(float Inflation) const
```

AST · строки 3243–3247

```
3246 Возвращает FCollisionShape::MakeBox(Bounds.BoxExtent).Inflate(Inflation)
```

<a id="sym-1321724"></a>

## UPrimitiveComponent::MoveComponentImpl

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3250 · function

```
bool UPrimitiveComponent::MoveComponentImpl(const FVector & Delta,const FQuat & NewRotationQuat,bool bSweep,FHitResult * OutHit,EMoveComponentFlags MoveFlags,ETeleportType Teleport)
```

AST · строки 3250–3585

```
3252 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoveComponentTime)
3253 Вызывает CSV_SCOPED_TIMING_STAT(PrimitiveComponent, MoveComponentTime)
3255 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && PERF_MOVECOMPONENT_STATS
3256   Объявляет — FScopedMoveCompTimer MoveTimer(this, Delta);
3259 Ветка препроцессора — #if defined(PERF_SHOW_MOVECOMPONENT_TAKING_LONG_TIME) || LOOKING_FOR_PERF_ISSUES
3260   Объявляет — uint32 MoveCompTakingLongTime=0;
3261   Вызывает CLOCK_CYCLES(MoveCompTakingLongTime)
3265 Если (!IsValidChecked(this) || CheckStaticMobilityAndWarn(PrimitiveComponentStatics::MobilityWarnText))
3267   Если (OutHit)
3269     Вызывает OutHit->Init()
3271   Возвращает false
3274 Вызывает ConditionalUpdateComponentToWorld()
3277 Объявляет — const FVector TraceStart = GetComponentLocation();
3278 Объявляет — const FVector TraceEnd = TraceStart + Delta;
3279 Объявляет — float DeltaSizeSq = (TraceEnd - TraceStart).SizeSquared();
3280 Объявляет — const FQuat InitialRotationQuat = GetComponentTransform().GetRotation();
3283 Объявляет — const float MinMovementDistSq = (bSweep ? FMath::Square(4.f* UE_KINDA_SMALL_NUMBER) : 0.f);
3284 Если (DeltaSizeSq <= MinMovementDistSq)
3287   Если (NewRotationQuat.Equals(InitialRotationQuat, SCENECOMPONENT_QUAT_TOLERANCE))
3290     Если (OutHit)
3292       Вызывает OutHit->Init(TraceStart, TraceEnd)
3294     Возвращает true
3296   Записывает в DeltaSizeSq значение 0.f
3299 Объявляет — const bool bSkipPhysicsMove = ((MoveFlags & MOVECOMP_SkipPhysicsMove) != MOVECOMP_NoFlags);
3302 Объявляет — FHitResult BlockingHit(NoInit);
3303 Записывает в BlockingHit.bBlockingHit значение false
3304 Записывает в BlockingHit.Time значение 1.f
3305 Объявляет — bool bFilledHitResult = false;
3306 Объявляет — bool bMoved = false;
3307 Объявляет — bool bIncludesOverlapsAtEnd = false;
3308 Объявляет — bool bRotationOnly = false;
3309 Объявляет — TInlineOverlapInfoArray PendingOverlaps;
3310 Объявляет — AActor* const Actor = GetOwner();
3312 Если ( !bSweep )
3315   Записывает в bMoved значение InternalSetWorldLocationAndRotation(TraceEnd, NewRotationQuat, bSkipPhysicsMove, Teleport)
3316   Записывает в bRotationOnly значение (DeltaSizeSq == 0)
3317   Записывает в bIncludesOverlapsAtEnd значение bRotationOnly && (AreSymmetricRotations(InitialRotationQuat, NewRotationQuat, GetComponentScale())) && IsQueryCollisionEnabled()
3319 Иначе
3321   Объявляет — TArray<FHitResult> Hits;
3322   Объявляет — FVector NewLocation = TraceStart;
3325   Объявляет — const bool bCollisionEnabled = IsQueryCollisionEnabled();
3326   Объявляет — UWorld* const MyWorld = GetWorld();
3327   Если (MyWorld && bCollisionEnabled && (DeltaSizeSq > 0.f))
3329     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3330       Если (!IsRegistered() && !MyWorld->bIsTearingDown)
3332         Если (Actor)
3334           Вызывает ensureMsgf(IsRegistered(), TEXT("%s MovedComponent %s not registered during sweep (IsValid %d)"), *Actor->GetName(), *GetName(), IsValid(Actor))
3336         Иначе
3338           Вызывает ensureMsgf(IsRegistered(), TEXT("Non-actor MovedComponent %s not registered during sweep"), *GetFullName())
3343     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && PERF_MOVECOMPONENT_STATS
3344       Записывает в MoveTimer.bDidLineCheck значение true
3346     Объявляет — static const FName TraceTagName = "MoveComponent";
3347     Объявляет — const bool bForceGatherOverlaps = !ShouldCheckOverlapFlagToQueueOverlaps(*this);
3348     Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(MoveComponent), Actor);
3349     Объявляет — FCollisionResponseParams ResponseParam;
3350     Вызывает InitSweepCollisionParams(Params, ResponseParam)
3351     Обновляет Params.bIgnoreTouches операцией |= с !(GetGenerateOverlapEvents() || bForceGatherOverlaps)
3352     Записывает в Params.TraceTag значение TraceTagName
3354     Объявляет — bool const bHadBlockingHit = MyWorld->ComponentSweepMulti(Hits, this, TraceStart, TraceEnd, InitialRotationQuat, Params);
3356     Если (Hits.Num() > 0)
3358       Объявляет — const float DeltaSize = FMath::Sqrt(DeltaSizeSq);
3359       Цикл — for(int32 HitIdx=0; HitIdx<Hits.Num(); HitIdx++)
3361         Вызывает PullBackHit(Hits[HitIdx], TraceStart, TraceEnd, DeltaSize)
3367     Объявляет — int32 FirstNonInitialOverlapIdx = INDEX_NONE;
3368     Если (bHadBlockingHit || (GetGenerateOverlapEvents() || bForceGatherOverlaps))
3370       Объявляет — int32 BlockingHitIndex = INDEX_NONE;
3371       Объявляет — float BlockingHitNormalDotDelta = UE_BIG_NUMBER;
3372       Цикл — for( int32 HitIdx = 0; HitIdx < Hits.Num(); HitIdx++ )
3374         Объявляет — const FHitResult& TestHit = Hits[HitIdx];
3376         Если (TestHit.bBlockingHit)
3378           Если (!ShouldIgnoreHitResult(MyWorld, TestHit, Delta, Actor, MoveFlags) && !ShouldComponentIgnoreHitResult(TestHit, MoveFlags))
3380             Если (TestHit.bStartPenetrating)
3383               Объявляет — const float NormalDotDelta = (TestHit.ImpactNormal | Delta);
3384               Если (NormalDotDelta < BlockingHitNormalDotDelta)
3386                 Записывает в BlockingHitNormalDotDelta значение NormalDotDelta
3387                 Записывает в BlockingHitIndex значение HitIdx
3390             Иначе
3390               Если (BlockingHitIndex == INDEX_NONE)
3394                 Записывает в BlockingHitIndex значение HitIdx
3395                 Выходит из ближайшего цикла или switch — break;
3399         Иначе
3399           Если (GetGenerateOverlapEvents() || bForceGatherOverlaps)
3401             Объявляет — UPrimitiveComponent* OverlapComponent = TestHit.Component.Get();
3402             Если (OverlapComponent && (OverlapComponent->GetGenerateOverlapEvents() || bForceGatherOverlaps))
3404               Если (!ShouldIgnoreOverlapResult(MyWorld, Actor, *this, TestHit.HitObjectHandle, *OverlapComponent, /*bCheckOverlapFlags=*/ !bForceGatherOverlaps))
3407                 Если (BlockingHitIndex >= 0 && TestHit.Time > Hits[BlockingHitIndex].Time)
3409                   Выходит из ближайшего цикла или switch — break;
3412                 Если (FirstNonInitialOverlapIdx == INDEX_NONE && TestHit.Time > 0.f)
3415                   Записывает в FirstNonInitialOverlapIdx значение PendingOverlaps.Num()
3419                 Вызывает AddUniqueOverlapFast(PendingOverlaps, FOverlapInfo(TestHit))
3426       Если (BlockingHitIndex >= 0)
3428         Записывает в BlockingHit значение Hits[BlockingHitIndex]
3429         Записывает в bFilledHitResult значение true
3434     Если (!BlockingHit.bBlockingHit)
3436       Записывает в NewLocation значение TraceEnd
3438     Иначе
3440       Вызывает check(bFilledHitResult)
3441       Записывает в NewLocation значение TraceStart + (BlockingHit.Time * (TraceEnd - TraceStart))
3444       Объявляет — const FVector ToNewLocation = (NewLocation - TraceStart);
3445       Если (ToNewLocation.SizeSquared() <= MinMovementDistSq)
3448         Записывает в NewLocation значение TraceStart
3449         Записывает в BlockingHit.Time значение 0.f
3452         Если (FirstNonInitialOverlapIdx != INDEX_NONE)
3454           Вызывает PendingOverlaps.SetNum(FirstNonInitialOverlapIdx, EAllowShrinking::No)
3459     Записывает в bIncludesOverlapsAtEnd значение AreSymmetricRotations(InitialRotationQuat, NewRotationQuat, GetComponentScale())
3461     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3462       Если (UCheatManager::IsDebugCapsuleSweepPawnEnabled() && BlockingHit.bBlockingHit && !IsZeroExtent())
3466         Объявляет — APawn const* const ActorPawn = (Actor ? Cast<APawn>(Actor) : NULL);
3467         Если (ActorPawn && ActorPawn->GetController() && ActorPawn->GetController()->IsLocalPlayerController())
3469           Объявляет — APlayerController const* const PC = CastChecked<APlayerController>(ActorPawn->GetController());
3470           Если (PC->CheatManager)
3472             Объявляет — FVector CylExtent = ActorPawn->GetSimpleCollisionCylinderExtent()*FVector(1.001f,1.001f,1.0f);
3473             Объявляет — FCollisionShape CapsuleShape = FCollisionShape::MakeCapsule(CylExtent);
3474             Вызывает PC->CheatManager->AddCapsuleSweepDebugInfo(TraceStart, TraceEnd, BlockingHit.ImpactPoint, BlockingHit.Normal, BlockingHit.ImpactNormal, BlockingHit.Location, CapsuleShape.GetCapsuleHalfHeight(), CapsuleShape.GetCapsuleRadius(), true, (BlockingHit.bStartPenetrating && BlockingHit.bBlockingHit) ? true: false)
3480   Иначе
3480     Если (DeltaSizeSq > 0.f)
3483       Обновляет NewLocation операцией += с Delta
3484       Записывает в bIncludesOverlapsAtEnd значение false
3486     Иначе
3486       Если (DeltaSizeSq == 0.f && bCollisionEnabled)
3488         Записывает в bIncludesOverlapsAtEnd значение AreSymmetricRotations(InitialRotationQuat, NewRotationQuat, GetComponentScale())
3489         Записывает в bRotationOnly значение true
3493   Записывает в bMoved значение InternalSetWorldLocationAndRotation(NewLocation, NewRotationQuat, bSkipPhysicsMove, Teleport)
3497 Если (bMoved)
3499   Если (IsDeferringMovementUpdates())
3502     Объявляет — FScopedMovementUpdate* ScopedUpdate = GetCurrentScopedMovement();
3503     Если (bRotationOnly && bIncludesOverlapsAtEnd)
3505       Вызывает ScopedUpdate->KeepCurrentOverlapsAfterRotation(bSweep)
3507     Иначе
3509       Вызывает ScopedUpdate->AppendOverlapsAfterMove(PendingOverlaps, bSweep, bIncludesOverlapsAtEnd)
3512   Иначе
3514     Если (bIncludesOverlapsAtEnd)
3516       Объявляет — TInlineOverlapInfoArray OverlapsAtEndLocation;
3517       Объявляет — bool bHasEndOverlaps = false;
3518       Если (bRotationOnly)
3520         Записывает в bHasEndOverlaps значение ConvertRotationOverlapsToCurrentOverlaps(OverlapsAtEndLocation, OverlappingComponents)
3522       Иначе
3524         Записывает в bHasEndOverlaps значение ConvertSweptOverlapsToCurrentOverlaps(OverlapsAtEndLocation, PendingOverlaps, 0, GetComponentLocation(), GetComponentQuat())
3526       Объявляет — TOverlapArrayView PendingOverlapsView(PendingOverlaps);
3527       Объявляет — TOverlapArrayView OverlapsAtEndView(OverlapsAtEndLocation);
3528       Вызывает UpdateOverlaps(&PendingOverlapsView, true, bHasEndOverlaps ? &OverlapsAtEndView : nullptr)
3530     Иначе
3532       Объявляет — TOverlapArrayView PendingOverlapsView(PendingOverlaps);
3533       Вызывает UpdateOverlaps(&PendingOverlapsView, true, nullptr)
3539 Объявляет — const bool bAllowHitDispatch = !BlockingHit.bStartPenetrating || !(MoveFlags & MOVECOMP_DisableBlockingOverlapDispatch);
3540 Если (BlockingHit.bBlockingHit && bAllowHitDispatch && IsValidChecked(this))
3542   Вызывает check(bFilledHitResult)
3543   Если (IsDeferringMovementUpdates())
3545     Объявляет — FScopedMovementUpdate* ScopedUpdate = GetCurrentScopedMovement();
3546     Вызывает ScopedUpdate->AppendBlockingHitAfterMove(BlockingHit)
3548   Иначе
3550     Вызывает DispatchBlockingHit(*Actor, BlockingHit)
3554 Ветка препроцессора — #if defined(PERF_SHOW_MOVECOMPONENT_TAKING_LONG_TIME) || LOOKING_FOR_PERF_ISSUES
3555   Вызывает UNCLOCK_CYCLES(MoveCompTakingLongTime)
3556   Объявляет — const float MSec = FPlatformTime::ToMilliseconds(MoveCompTakingLongTime);
3557   Если ( MSec > PERF_SHOW_MOVECOMPONENT_TAKING_LONG_TIME_AMOUNT )
3559     Если (GetOwner())
3561       Вызывает UE_LOGF(LogPrimitiveComponent, Log, "%10f executing MoveComponent for %ls owned by %ls", MSec, *GetName(), *GetOwner()->GetFullName() )
3563     Иначе
3565       Вызывает UE_LOGF(LogPrimitiveComponent, Log, "%10f executing MoveComponent for %ls", MSec, *GetFullName() )
3571 Если (OutHit)
3573   Если (bFilledHitResult)
3575     Записывает в *OutHit значение BlockingHit
3577   Иначе
3579     Вызывает OutHit->Init(TraceStart, TraceEnd)
3584 Возвращает bMoved
```

<a id="sym-1321725"></a>

## UPrimitiveComponent::DispatchBlockingHit

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3588 · function

```
void UPrimitiveComponent::DispatchBlockingHit(AActor & Owner,FHitResult const & BlockingHit)
```

AST · строки 3588–3607

```
3590 Вызывает SCOPE_CYCLE_COUNTER(STAT_DispatchBlockingHit)
3592 Объявляет — UPrimitiveComponent* const BlockingHitComponent = BlockingHit.Component.Get();
3593 Если (BlockingHitComponent)
3595   Вызывает Owner.DispatchBlockingHit(this, BlockingHitComponent, true, BlockingHit)
3598   Если (IsValid(BlockingHitComponent))
3601     Если (AActor* const BlockingHitActor = BlockingHit.HitObjectHandle.GetManagingActor())
3603       Вызывает BlockingHitActor->DispatchBlockingHit(BlockingHitComponent, this, false, BlockingHit)
```

<a id="sym-1321726"></a>

## UPrimitiveComponent::DispatchWakeEvents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3609 · function

```
void UPrimitiveComponent::DispatchWakeEvents(ESleepEvent WakeEvent,FName BoneName)
```

AST · строки 3609–3650

```
3611 Если (ShouldDispatchWakeEvents(BoneName))
3613   Если (WakeEvent == ESleepEvent::SET_Wakeup)
3615     Вызывает OnComponentWake.Broadcast(this, BoneName)
3617   Иначе
3619     Вызывает OnComponentSleep.Broadcast(this, BoneName)
3624 Объявляет — FBodyInstance* RootBI = GetBodyInstance(BoneName, false);
3625 Перебор — for(USceneComponent* SceneComp : GetAttachChildren())
3627   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(SceneComp))
3629     Если (FBodyInstance* BI = PrimComp->GetBodyInstance(BoneName, false))
3631       Если (BI->WeldParent == RootBI)
3633         Вызывает PrimComp->DispatchWakeEvents(WakeEvent, BoneName)
3639 Если (PhysicsReplicationCVars::PredictiveInterpolationCVars::bFakeTargetOnClientWakeUp)
3641   Если (WakeEvent == ESleepEvent::SET_Wakeup && IsSimulatingPhysics())
3643     Объявляет — AActor* Owner = GetOwner();
3644     Если (Owner && Owner->GetRootComponent() == this)
3646       Вызывает Owner->SetFakeNetPhysicsState(/*bShouldSleep*/ true)
```

<a id="sym-1321727"></a>

## UPrimitiveComponent::ShouldDispatchWakeEvents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3652 · function

```
bool UPrimitiveComponent::ShouldDispatchWakeEvents(FName BoneName) const
```

AST · строки 3652–3660

```
3654 Объявляет — FBodyInstance* RootBI = GetBodyInstance(BoneName, false);
3655 Если (RootBI)
3657   Возвращает RootBI->bGenerateWakeEvents
3659 Возвращает false
```

<a id="sym-1321728"></a>

## UPrimitiveComponent::GetNavigationData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3662 · function

```
void UPrimitiveComponent::GetNavigationData(FNavigationRelevantData & OutData) const
```

Передаёт управление FPrimitiveComponentHelper::GetNavigationData с аргументами *this, OutData. Сам вызов записан как отдельная инструкция.

AST · строки 3662–3665

```
3664 Вызывает FPrimitiveComponentHelper::GetNavigationData(*this, OutData)
```

<a id="sym-1321729"></a>

## UPrimitiveComponent::AddNavigationModifier

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3667 · function

```
void UPrimitiveComponent::AddNavigationModifier(FNavigationRelevantData & OutData) const
```

Передаёт управление FPrimitiveComponentHelper::AddNavigationModifier с аргументами *this, OutData. Сам вызов записан как отдельная инструкция.

AST · строки 3667–3670

```
3669 Вызывает FPrimitiveComponentHelper::AddNavigationModifier(*this, OutData)
```

<a id="sym-1321730"></a>

## UPrimitiveComponent::IsNavigationRelevant

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3672 · function

```
bool UPrimitiveComponent::IsNavigationRelevant() const
```

AST · строки 3672–3687

```
3674 Если (!CanEverAffectNavigation())
3676   Возвращает false
3679 Если (HasCustomNavigableGeometry() >= EHasCustomNavigableGeometry::EvenIfNotCollidable)
3681   Возвращает true
3684 Объявляет — const FCollisionResponseContainer& ResponseToChannels = GetCollisionResponseToChannels();
3685 Возвращает IsQueryCollisionEnabled() && (ResponseToChannels.GetResponse(ECC_Pawn) == ECR_Block || ResponseToChannels.GetResponse(ECC_Vehicle) == ECR_Block)
```

<a id="sym-1321731"></a>

## UPrimitiveComponent::GetNavigableGeometryBodySetup

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3689 · function

```
UBodySetup * UPrimitiveComponent::GetNavigableGeometryBodySetup()
```

Возвращает результат GetBodySetup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3689–3692

```
3691 Возвращает GetBodySetup()
```

<a id="sym-1321732"></a>

## UPrimitiveComponent::GetNavigableGeometryTransform

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3694 · function

```
FTransform UPrimitiveComponent::GetNavigableGeometryTransform() const
```

Возвращает результат GetComponentTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3694–3697

```
3696 Возвращает GetComponentTransform()
```

<a id="sym-1321733"></a>

## UPrimitiveComponent::HasCustomNavigableGeometry

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3699 · function

```
EHasCustomNavigableGeometry::Type UPrimitiveComponent::HasCustomNavigableGeometry() const
```

AST · строки 3699–3702

```
3701 Возвращает bHasCustomNavigableGeometry
```

<a id="sym-1321734"></a>

## UPrimitiveComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3704 · function

```
bool UPrimitiveComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3704–3707

```
3706 Возвращает true
```

<a id="sym-1321735"></a>

## UPrimitiveComponent::GetNavigationBounds

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3709 · function

```
FBox UPrimitiveComponent::GetNavigationBounds() const
```

AST · строки 3709–3713

```
3712 Возвращает bRegistered ? Bounds.GetBox() : FBox(ForceInit)
```

<a id="sym-1321736"></a>

## UPrimitiveComponent::LineTraceComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3721 · function

```
bool UPrimitiveComponent::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params)
```

Возвращает результат LineTraceComponent с аргументами OutHit, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3721–3724

```
3723 Возвращает LineTraceComponent(OutHit, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1321737"></a>

## UPrimitiveComponent::LineTraceComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3726 · function

```
bool UPrimitiveComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 3726–3771

```
3728 Объявляет — bool bHaveHit = false;
3730 Если (FBodyInstance* ThisBodyInstance = GetBodyInstance(); ThisBodyInstance && ThisBodyInstance->IsValidBodyInstance())
3732   Записывает в bHaveHit значение ThisBodyInstance->LineTrace(OutHit, Start, End, Params.bTraceComplex, Params.bReturnPhysicalMaterial)
3734 Иначе
3736   Объявляет — TArray<Chaos::FPhysicsObjectHandle> Objects = GetAllPhysicsObjects();
3737   Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Objects);
3738   Записывает в Objects значение Objects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
3745   Объявляет — Chaos::FPhysicsObjectCollisionInterface_External CollisionInterface{ Interface.GetInterface() };
3746   Объявляет — ChaosInterface::FRaycastHit BestHit;
3747   Если (CollisionInterface.LineTrace(Objects, Start, End, Params.bTraceComplex, BestHit))
3749     Записывает в bHaveHit значение true
3751     Объявляет — const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryObjectFilterBuilder::BuildBlockAll();
3752     Вызывает ChaosInterface::SetFlags(BestHit, EHitFlags::Distance | EHitFlags::Normal | EHitFlags::Position)
3754     Вызывает ConvertQueryImpactHit(GetWorld(), BestHit, OutHit, (End - Start).Size(), QueryFilter, Start, End, nullptr, FTransform{ Start }, true, Params.bReturnPhysicalMaterial)
3758 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3759   Если (GetWorld()->DebugDrawSceneQueries(Params.TraceTag))
3761     Объявляет — TArray<FHitResult> Hits;
3762     Если (bHaveHit)
3764       Вызывает Hits.Add(OutHit)
3767     Вызывает DrawLineTraces(GetWorld(), Start, End, Hits, DebugLineLifetime)
3770 Возвращает bHaveHit
```

<a id="sym-1321738"></a>

## UPrimitiveComponent::LineTraceComponent::__anon391750f90702

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3740 · function

```
UPrimitiveComponent::LineTraceComponent::__anon391750f90702(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 3740–3742

```
3739 Захват лямбды — [&Interface]
3741 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1321739"></a>

## UPrimitiveComponent::SweepComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3773 · function

```
bool UPrimitiveComponent::SweepComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex)
```

AST · строки 3773–3790

```
3775 Если (FBodyInstance* ThisBodyInstance = GetBodyInstance())
3777   Возвращает ThisBodyInstance->Sweep(OutHit, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex)
3780 Объявляет — FCollisionQueryParams Params = FCollisionQueryParams::DefaultQueryParam;
3781 Записывает в Params.bTraceComplex значение bTraceComplex
3783 Если (CollisionShape.IsNearlyZero())
3785   Возвращает LineTraceComponent(OutHit, Start, End, Params)
3788 Объявляет — FPhysicsShapeAdapter_Chaos ShapeAdapter(ShapeWorldRotation, CollisionShape);
3789 Возвращает SweepComponent(OutHit, Start, End, ShapeWorldRotation, ShapeAdapter.GetGeometry(), DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1321740"></a>

## UPrimitiveComponent::SweepComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3792 · function

```
bool UPrimitiveComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 3792–3824

```
3794 Объявляет — TArray<Chaos::FPhysicsObjectHandle> Objects = GetAllPhysicsObjects();
3795 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Objects);
3796 Записывает в Objects значение Objects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
3803 Объявляет — Chaos::FPhysicsObjectCollisionInterface_External CollisionInterface{ Interface.GetInterface() };
3804 Объявляет — ChaosInterface::FSweepHit BestHit;
3806 Объявляет — Chaos::FSweepParameters SweepParams;
3807 Записывает в SweepParams.bSweepComplex значение Params.bTraceComplex
3812 Записывает в SweepParams.bComputeMTD значение true
3813 Если (CollisionInterface.ShapeSweep(Objects, Geometry, FTransform{ ShapeWorldRotation, Start }, End, SweepParams, BestHit))
3815   Объявляет — const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryObjectFilterBuilder::BuildBlockAll();
3816   Вызывает ChaosInterface::SetFlags(BestHit, EHitFlags::Distance | EHitFlags::Normal | EHitFlags::Position | EHitFlags::FaceIndex)
3818   Объявляет — bool bHasHit = false;
3819   Вызывает ConvertTraceResults<ChaosInterface::FSweepHit>(bHasHit, GetWorld(), 1, &BestHit, (End - Start).Size(), QueryFilter, OutHit, Start, End, &Geometry, FTransform{ ShapeWorldRotation, Start }, 0.f, Params.bReturnFaceIndex, Params.bReturnPhysicalMaterial)
3820   Возвращает bHasHit
3823 Возвращает false
```

<a id="sym-1321741"></a>

## UPrimitiveComponent::SweepComponent::__anon391750f90802

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3798 · function

```
UPrimitiveComponent::SweepComponent::__anon391750f90802(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 3798–3800

```
3797 Захват лямбды — [&Interface]
3799 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1321742"></a>

## UPrimitiveComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3826 · function

```
bool UPrimitiveComponent::ComponentOverlapComponentImpl(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Quat,const struct FCollisionQueryParams & Params)
```

AST · строки 3826–3890

```
3829 Объявляет — USkeletalMeshComponent * OtherComp = Cast<USkeletalMeshComponent>(PrimComp);
3830 Если (OtherComp)
3832   Вызывает UE_LOGF(LogCollision, Warning, "ComponentOverlapMulti : (%ls) Does not support skeletalmesh with Physics Asset", *PrimComp->GetPathName())
3833   Возвращает false
3837 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMesh = Cast<UInstancedStaticMeshComponent>(PrimComp);
3838 Если (InstancedStaticMesh)
3840   Если (FBodyInstance* ThisBodyInstance = GetBodyInstance())
3842     Если (ensure(ThisBodyInstance->IsValidBodyInstance()))
3844       Возвращает ThisBodyInstance->OverlapTestForBodies(Pos, Quat, InstancedStaticMesh->GetInstanceBodies())
3847   Возвращает false
3850 Объявляет — FBodyInstance* BI = PrimComp->GetBodyInstance();
3851 Объявляет — FBodyInstance* ThisBodyInstance = GetBodyInstance();
3852 Если (BI && ThisBodyInstance)
3854   Если (ensure(BI->IsValidBodyInstance() && ThisBodyInstance->IsValidBodyInstance()))
3856     Возвращает BI->OverlapTestForBody(Pos, Quat, ThisBodyInstance)
3860 Объявляет — TArray<Chaos::FPhysicsObjectHandle> InObjects = PrimComp->GetAllPhysicsObjects();
3861 Объявляет — TArray<Chaos::FPhysicsObjectHandle> ThisObjects = GetAllPhysicsObjects();
3863 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(InObjects);
3864 Записывает в InObjects значение InObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
3871 Записывает в ThisObjects значение ThisObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
3878 Объявляет — Chaos::FPhysicsObjectCollisionInterface_External CollisionInterface{ Interface.GetInterface() };
3879 Перебор — for (Chaos::FPhysicsObjectHandle InObject : InObjects)
3881   Перебор — for (Chaos::FPhysicsObjectHandle ThisObject : ThisObjects)
3883     Если (CollisionInterface.PhysicsObjectOverlap(InObject, FTransform::Identity, ThisObject, FTransform::Identity, Params.bTraceComplex))
3885       Возвращает true
3889 Возвращает false
```

<a id="sym-1321743"></a>

## UPrimitiveComponent::ComponentOverlapComponentImpl::__anon391750f90902

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3866 · function

```
UPrimitiveComponent::ComponentOverlapComponentImpl::__anon391750f90902(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 3866–3868

```
3865 Захват лямбды — [&Interface]
3867 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1321744"></a>

## UPrimitiveComponent::ComponentOverlapComponentImpl::__anon391750f90a02

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3873 · function

```
UPrimitiveComponent::ComponentOverlapComponentImpl::__anon391750f90a02(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 3873–3875

```
3872 Захват лямбды — [&Interface]
3874 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1321745"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResultImpl

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3892 · function

```
bool UPrimitiveComponent::ComponentOverlapComponentWithResultImpl(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FQuat & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

AST · строки 3892–3935

```
3894 Объявляет — const FTransform InTransform{ Rot, Pos };
3895 Объявляет — TArray<Chaos::FPhysicsObjectHandle> InObjects = PrimComp->GetAllPhysicsObjects();
3896 Объявляет — TArray<Chaos::FPhysicsObjectHandle> ThisObjects = GetAllPhysicsObjects();
3898 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(InObjects);
3899 Записывает в InObjects значение InObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
3906 Записывает в ThisObjects значение ThisObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
3913 Объявляет — Chaos::FPhysicsObjectCollisionInterface_External CollisionInterface{ Interface.GetInterface() };
3914 Перебор — for (Chaos::FPhysicsObjectHandle InObject : InObjects)
3916   Перебор — for (Chaos::FPhysicsObjectHandle ThisObject : ThisObjects)
3918     Объявляет — TArray<ChaosInterface::FOverlapHit> OverlapHits;
3919     Если (CollisionInterface.PhysicsObjectOverlap(ThisObject, FTransform::Identity, InObject, InTransform, Params.bTraceComplex, OverlapHits))
3921       Объявляет — TArray<FOverlapResult> Overlaps;
3923       Объявляет — const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryObjectFilterBuilder::BuildBlockAll();
3924       Вызывает ConvertOverlapResults(OverlapHits.Num(), OverlapHits.GetData(), QueryFilter, Overlaps)
3926       Если (!Overlaps.IsEmpty())
3928         Записывает в OutOverlap значение Overlaps
3929         Возвращает true
3934 Возвращает false
```

<a id="sym-1321746"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResultImpl::__anon391750f90b02

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3901 · function

```
UPrimitiveComponent::ComponentOverlapComponentWithResultImpl::__anon391750f90b02(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 3901–3903

```
3900 Захват лямбды — [&Interface]
3902 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1321747"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResultImpl::__anon391750f90c02

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3908 · function

```
UPrimitiveComponent::ComponentOverlapComponentWithResultImpl::__anon391750f90c02(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 3908–3910

```
3907 Захват лямбды — [&Interface]
3909 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1321748"></a>

## UPrimitiveComponent::OverlapComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3937 · function

```
bool UPrimitiveComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const struct FCollisionShape & CollisionShape) const
```

AST · строки 3937–3946

```
3939 Если (FBodyInstance* ThisBodyInstance = GetBodyInstance())
3941   Возвращает ThisBodyInstance->OverlapTest(Pos, Rot, CollisionShape)
3944 Объявляет — TArray<FOverlapResult> NopResult;
3945 Возвращает OverlapComponentWithResult(Pos, Rot, CollisionShape, NopResult)
```

<a id="sym-1321749"></a>

## UPrimitiveComponent::OverlapComponentWithResult

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3948 · function

```
bool UPrimitiveComponent::OverlapComponentWithResult(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape,TArray<FOverlapResult> & OutOverlap) const
```

AST · строки 3948–3952

```
3950 Объявляет — FPhysicsShapeAdapter_Chaos ShapeAdapter(Rot, CollisionShape);
3951 Возвращает OverlapComponentWithResult(Pos, Rot, ShapeAdapter.GetGeometry(), DefaultCollisionChannel, FCollisionQueryParams::DefaultQueryParam, FCollisionResponseParams::DefaultResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, OutOverlap)
```

<a id="sym-1321750"></a>

## UPrimitiveComponent::OverlapComponentWithResult

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3954 · function

```
bool UPrimitiveComponent::OverlapComponentWithResult(const FVector & Pos,const FQuat & Rot,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & OutOverlap) const
```

AST · строки 3954–3982

```
3956 Объявляет — TArray<Chaos::FPhysicsObjectHandle> Objects = GetAllPhysicsObjects();
3957 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Objects);
3958 Записывает в Objects значение Objects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
3965 Объявляет — Chaos::FPhysicsObjectCollisionInterface_External CollisionInterface{ Interface.GetInterface() };
3966 Объявляет — TArray<ChaosInterface::FOverlapHit> OverlapHits;
3967 Если (CollisionInterface.ShapeOverlap(Objects, Geometry, FTransform{ Rot, Pos }, OverlapHits))
3969   Объявляет — TArray<FOverlapResult> Overlaps;
3971   Объявляет — const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryObjectFilterBuilder::BuildBlockAll();
3972   Вызывает ConvertOverlapResults(OverlapHits.Num(), OverlapHits.GetData(), QueryFilter, Overlaps)
3974   Если (!Overlaps.IsEmpty())
3976     Записывает в OutOverlap значение Overlaps
3977     Возвращает true
3981 Возвращает false
```

<a id="sym-1321751"></a>

## UPrimitiveComponent::OverlapComponentWithResult::__anon391750f90d02

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3960 · function

```
UPrimitiveComponent::OverlapComponentWithResult::__anon391750f90d02(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 3960–3962

```
3959 Захват лямбды — [&Interface]
3961 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1321752"></a>

## UPrimitiveComponent::ComputePenetration

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3984 · function

```
bool UPrimitiveComponent::ComputePenetration(FMTDResult & OutMTD,const FCollisionShape & CollisionShape,const FVector & Pos,const FQuat & Rot)
```

AST · строки 3984–3992

```
3986 Если (FBodyInstance* ComponentBodyInstance = GetBodyInstance())
3988   Возвращает ComponentBodyInstance->OverlapTest(Pos, Rot, CollisionShape, &OutMTD)
3991 Возвращает false
```

<a id="sym-1321753"></a>

## UPrimitiveComponent::IsOverlappingComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 3994 · function

```
bool UPrimitiveComponent::IsOverlappingComponent(const UPrimitiveComponent * OtherComp) const
```

AST · строки 3994–4004

```
3996 Цикл — for (int32 i=0; i < OverlappingComponents.Num(); ++i)
3998   Если (OverlappingComponents[i].OverlapInfo.Component.Get() == OtherComp)
4000     Возвращает true
4003 Возвращает false
```

<a id="sym-1321754"></a>

## UPrimitiveComponent::IsOverlappingComponent

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4006 · function

```
bool UPrimitiveComponent::IsOverlappingComponent(const FOverlapInfo & Overlap) const
```

AST · строки 4006–4009

```
4008 Возвращает OverlappingComponents.Find(Overlap) != INDEX_NONE
```

<a id="sym-1321755"></a>

## UPrimitiveComponent::IsOverlappingActor

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4011 · function

```
bool UPrimitiveComponent::IsOverlappingActor(const AActor * Other) const
```

AST · строки 4011–4026

```
4013 Если (Other)
4015   Цикл — for (int32 OverlapIdx=0; OverlapIdx<OverlappingComponents.Num(); ++OverlapIdx)
4017     Объявляет — UPrimitiveComponent const* const PrimComp = OverlappingComponents[OverlapIdx].OverlapInfo.Component.Get();
4018     Если ( PrimComp && (PrimComp->GetOwner() == Other) )
4020       Возвращает true
4025 Возвращает false
```

<a id="sym-1321756"></a>

## UPrimitiveComponent::GetOverlapsWithActor

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4028 · function

```
bool UPrimitiveComponent::GetOverlapsWithActor(const AActor * Actor,TArray<FOverlapInfo> & OutOverlaps) const
```

Возвращает результат GetOverlapsWithActor_Template с аргументами Actor, OutOverlaps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4028–4031

```
4030 Возвращает GetOverlapsWithActor_Template(Actor, OutOverlaps)
```

<a id="sym-1321757"></a>

## UPrimitiveComponent::IsShown

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4033 · function

```
bool UPrimitiveComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4033–4036

```
4035 Возвращает true
```

<a id="sym-1321758"></a>

## UPrimitiveComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4040 · function

```
bool UPrimitiveComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST · строки 4040–4057

```
4042 Если (!bConsiderOnlyBSP)
4044   Объявляет — const FBox& ComponentBounds = Bounds.GetBox();
4049   Если ((!bMustEncompassEntireComponent && InSelBBox.Intersect(ComponentBounds)) || (bMustEncompassEntireComponent && InSelBBox.IsInside(ComponentBounds)))
4052     Возвращает true
4056 Возвращает false
```

<a id="sym-1321759"></a>

## UPrimitiveComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4059 · function

```
bool UPrimitiveComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST · строки 4059–4071

```
4061 Если (!bConsiderOnlyBSP)
4063   Объявляет — bool bIsFullyContained;
4064   Если (InFrustum.IntersectBox(Bounds.Origin, Bounds.BoxExtent, bIsFullyContained))
4066     Возвращает !bMustEncompassEntireComponent || bIsFullyContained
4070 Возвращает false
```

<a id="sym-1321760"></a>

## IsActorValidToNotify

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4077 · prototype

```
bool IsActorValidToNotify(AActor * Actor)
```

Комментарий исходника

```
Used to determine if it is ok to call a notification on this object
```

<a id="sym-1321761"></a>

## IsPrimCompValidAndAlive

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4080 · function

```
bool IsPrimCompValidAndAlive(UPrimitiveComponent * PrimComp)
```

Возвращает результат IsValid с аргументами PrimComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4080–4083

```
4082 Возвращает IsValid(PrimComp)
```

<a id="sym-1321762"></a>

## AreActorsOverlapping

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4085 · function

```
bool AreActorsOverlapping(const AActor & A,const AActor & B)
```

AST · строки 4085–4097

```
4089 Если (A.GetComponents().Num() <= B.GetComponents().Num())
4091   Возвращает A.IsOverlappingActor(&B)
4093 Иначе
4095   Возвращает B.IsOverlappingActor(&A)
```

<a id="sym-1321763"></a>

## UPrimitiveComponent::BeginComponentOverlap

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4100 · function

```
void UPrimitiveComponent::BeginComponentOverlap(const FOverlapInfo & OtherOverlap,bool bDoNotifies)
```

AST с фрагментами · строки 4100–4171

```
4102 Вызывает SCOPE_CYCLE_COUNTER(STAT_BeginComponentOverlap)
4105 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
4112 Объявляет — const bool bComponentsAlreadyTouching = (IndexOfOverlapFast(OverlappingComponents, OtherOverlap) != INDEX_NONE);
4113 Если (!bComponentsAlreadyTouching)
4115   Объявляет — UPrimitiveComponent* OtherComp = OtherOverlap.OverlapInfo.Component.Get();
4116   Если (CanComponentsGenerateOverlap(this, OtherComp))
4119     Операция — GlobalOverlapEventsCounter++
4120     Объявляет — AActor* const OtherActor = OtherComp->GetOwner();
4121     Объявляет — AActor* const MyActor = GetOwner();
4123     Объявляет — const bool bSameActor = (MyActor == OtherActor);
4124     Объявляет — const bool bNotifyActorTouch = bDoNotifies && !bSameActor && !AreActorsOverlapping(*MyActor, *OtherActor);
4127     Вызывает OverlappingComponents.Add(OtherOverlap)
4128     Вызывает AddUniqueOverlapFast(OtherComp->OverlappingComponents, FOverlapInfo(this, OtherOverlap.OverlapInfo.MyItem))
4130     Объявляет — const UWorld* World = GetWorld();
4131     Объявляет — const bool bLevelStreamingOverlap = (bDoNotifies && MyActor->bGenerateOverlapEventsDuringLevelStreaming && MyActor->IsActorBeginningPlayFromLevelStreaming());
4132     Если (bDoNotifies && ((World && World->HasBegunPlay()) || bLevelStreamingOverlap))
4135       Вызывает OnComponentBeginOverlap.Broadcast(this, OtherActor, OtherComp, OtherOverlap.GetBodyIndex(), OtherOverlap.bFromSweep, OtherOverlap.OverlapInfo)
4137       Если (IsValid(OtherComp))
4140         Вызывает OtherComp->OnComponentBeginOverlap.Broadcast(OtherComp, MyActor, this, OtherOverlap.OverlapInfo.MyItem, OtherOverlap.bFromSweep, OtherOverlap.bFromSweep ? FHitResult::GetReversedHit(OtherOverlap.OverlapInfo) : OtherOverlap.OverlapInfo)
4144       Если (bNotifyActorTouch)
4147         Если (IsActorValidToNotify(MyActor))
4149           Вызывает MyActor->NotifyActorBeginOverlap(OtherActor)
4152         Если (IsActorValidToNotify(OtherActor))
4154           Вызывает OtherActor->NotifyActorBeginOverlap(MyActor)
4158         Если (IsActorValidToNotify(MyActor))
4160           Вызывает MyActor->OnActorBeginOverlap.Broadcast(MyActor, OtherActor)
4163         Если (IsActorValidToNotify(OtherActor))
4165           Вызывает OtherActor->OnActorBeginOverlap.Broadcast(OtherActor, MyActor)
```

<a id="sym-1321764"></a>

## UPrimitiveComponent::EndComponentOverlap

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4174 · function

```
void UPrimitiveComponent::EndComponentOverlap(const FOverlapInfo & OtherOverlap,bool bDoNotifies,bool bSkipNotifySelf)
```

AST · строки 4174–4234

```
4176 Вызывает SCOPE_CYCLE_COUNTER(STAT_EndComponentOverlap)
4178 Объявляет — UPrimitiveComponent* OtherComp = OtherOverlap.OverlapInfo.Component.Get();
4179 Если (OtherComp == nullptr)
4181   Завершает вызов без значения
4184 Объявляет — const int32 OtherOverlapIdx = IndexOfOverlapFast(OtherComp->OverlappingComponents, FOverlapInfo(this, OtherOverlap.OverlapInfo.MyItem));
4185 Если (OtherOverlapIdx != INDEX_NONE)
4187   Вызывает OtherComp->OverlappingComponents.RemoveAtSwap(OtherOverlapIdx, EAllowShrinking::No)
4190 Объявляет — const int32 OverlapIdx = IndexOfOverlapFast(OverlappingComponents, OtherOverlap);
4191 Если (OverlapIdx != INDEX_NONE)
4194   Операция — GlobalOverlapEventsCounter++
4195   Вызывает OverlappingComponents.RemoveAtSwap(OverlapIdx, EAllowShrinking::No)
4197   Объявляет — AActor* const MyActor = GetOwner();
4198   Объявляет — const UWorld* World = GetWorld();
4199   Объявляет — const bool bLevelStreamingOverlap = (bDoNotifies && MyActor && MyActor->bGenerateOverlapEventsDuringLevelStreaming && MyActor->IsActorBeginningPlayFromLevelStreaming());
4200   Если (bDoNotifies && ((World && World->HasBegunPlay()) || bLevelStreamingOverlap))
4202     Объявляет — AActor* const OtherActor = OtherComp->GetOwner();
4203     Если (OtherActor)
4205       Если (!bSkipNotifySelf && IsPrimCompValidAndAlive(this))
4207         Вызывает OnComponentEndOverlap.Broadcast(this, OtherActor, OtherComp, OtherOverlap.GetBodyIndex())
4210       Если (IsPrimCompValidAndAlive(OtherComp))
4212         Вызывает OtherComp->OnComponentEndOverlap.Broadcast(OtherComp, MyActor, this, OtherOverlap.OverlapInfo.MyItem)
4216       Объявляет — const bool bSameActor = (MyActor == OtherActor);
4217       Если (MyActor && !bSameActor && !AreActorsOverlapping(*MyActor, *OtherActor))
4219         Если (IsActorValidToNotify(MyActor))
4221           Вызывает MyActor->NotifyActorEndOverlap(OtherActor)
4222           Вызывает MyActor->OnActorEndOverlap.Broadcast(MyActor, OtherActor)
4225         Если (IsActorValidToNotify(OtherActor))
4227           Вызывает OtherActor->NotifyActorEndOverlap(MyActor)
4228           Вызывает OtherActor->OnActorEndOverlap.Broadcast(OtherActor, MyActor)
```

<a id="sym-1321765"></a>

## UPrimitiveComponent::GetOverlappingActors

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4236 · function

```
void UPrimitiveComponent::GetOverlappingActors(TArray<AActor * > & OutOverlappingActors,TSubclassOf<AActor> ClassFilter) const
```

AST · строки 4236–4267

```
4238 Если (OverlappingComponents.Num() <= 12)
4241   Вызывает OutOverlappingActors.Reset(OverlappingComponents.Num())
4242   Перебор — for (const FOverlapInfo& OtherOverlap : OverlappingComponents)
4244     Если (UPrimitiveComponent* OtherComponent = OtherOverlap.OverlapInfo.Component.Get())
4246       Объявляет — AActor* OtherActor = OtherComponent->GetOwner();
4247       Если (OtherActor && ((*ClassFilter) == nullptr || OtherActor->IsA(ClassFilter)))
4249         Вызывает OutOverlappingActors.AddUnique(OtherActor)
4254 Иначе
4257   Объявляет — TSet<AActor*> OverlapSet;
4258   Вызывает GetOverlappingActors(OverlapSet, ClassFilter)
4261   Вызывает OutOverlappingActors.Reset(OverlapSet.Num())
4262   Перебор — for (AActor* OverlappingActor : OverlapSet)
4264     Вызывает OutOverlappingActors.Add(OverlappingActor)
```

<a id="sym-1321766"></a>

## UPrimitiveComponent::GetOverlappingActors

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4269 · function

```
void UPrimitiveComponent::GetOverlappingActors(TSet<AActor * > & OutOverlappingActors,TSubclassOf<AActor> ClassFilter) const
```

AST · строки 4269–4285

```
4271 Вызывает OutOverlappingActors.Reset()
4272 Вызывает OutOverlappingActors.Reserve(OverlappingComponents.Num())
4274 Перебор — for (const FOverlapInfo& OtherOverlap : OverlappingComponents)
4276   Если (UPrimitiveComponent* OtherComponent = OtherOverlap.OverlapInfo.Component.Get())
4278     Объявляет — AActor* OtherActor = OtherComponent->GetOwner();
4279     Если (OtherActor && ((*ClassFilter) == nullptr || OtherActor->IsA(ClassFilter)))
4281       Вызывает OutOverlappingActors.Add(OtherActor)
```

<a id="sym-1321767"></a>

## UPrimitiveComponent::GetOverlappingComponents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4287 · function

```
void UPrimitiveComponent::GetOverlappingComponents(TArray<UPrimitiveComponent * > & OutOverlappingComponents) const
```

AST · строки 4287–4315

```
4289 Если (OverlappingComponents.Num() <= 12)
4292   Вызывает OutOverlappingComponents.Reset(OverlappingComponents.Num())
4293   Перебор — for (const FOverlapInfo& OtherOverlap : OverlappingComponents)
4295     Объявляет — UPrimitiveComponent* const OtherComp = OtherOverlap.OverlapInfo.Component.Get();
4296     Если (OtherComp)
4298       Вызывает OutOverlappingComponents.AddUnique(OtherComp)
4302 Иначе
4305   Объявляет — TSet<UPrimitiveComponent*> OverlapSet;
4306   Вызывает GetOverlappingComponents(OverlapSet)
4309   Вызывает OutOverlappingComponents.Reset(OverlapSet.Num())
4310   Перебор — for (UPrimitiveComponent* OtherOverlap : OverlapSet)
4312     Вызывает OutOverlappingComponents.Add(OtherOverlap)
```

<a id="sym-1321768"></a>

## UPrimitiveComponent::GetOverlappingComponents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4317 · function

```
void UPrimitiveComponent::GetOverlappingComponents(TSet<UPrimitiveComponent * > & OutOverlappingComponents) const
```

AST · строки 4317–4330

```
4319 Вызывает OutOverlappingComponents.Reset()
4320 Вызывает OutOverlappingComponents.Reserve(OverlappingComponents.Num())
4322 Перебор — for (const FOverlapInfo& OtherOverlap : OverlappingComponents)
4324   Объявляет — UPrimitiveComponent* const OtherComp = OtherOverlap.OverlapInfo.Component.Get();
4325   Если (OtherComp)
4327     Вызывает OutOverlappingComponents.Add(OtherComp)
```

<a id="sym-1321769"></a>

## UPrimitiveComponent::AreAllCollideableDescendantsRelative

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4332 · function

```
bool UPrimitiveComponent::AreAllCollideableDescendantsRelative(bool bAllowCachedValue) const
```

AST · строки 4332–4376

```
4334 Объявляет — UPrimitiveComponent* MutableThis = const_cast<UPrimitiveComponent*>(this);
4335 Если (GetAttachChildren().Num() > 0)
4337   Объявляет — UWorld* MyWorld = GetWorld();
4338   Вызывает check(MyWorld)
4341   Если (bAllowCachedValue && !bCachedAllCollideableDescendantsRelative && MyWorld->TimeSince(LastCheckedAllCollideableDescendantsTime) < 1.f)
4343     Возвращает false
4347   Объявляет — TInlineComponentArray<USceneComponent*> ComponentStack;
4348   Объявляет — const bool bForceGatherOverlaps = !ShouldCheckOverlapFlagToQueueOverlaps(*this);
4350   Вызывает ComponentStack.Append(GetAttachChildren())
4351   Цикл с условием — while (ComponentStack.Num() > 0)
4353     Объявляет — USceneComponent* const CurrentComp = ComponentStack.Pop(EAllowShrinking::No);
4354     Если (CurrentComp)
4357       Если (CurrentComp->IsUsingAbsoluteLocation() || CurrentComp->IsUsingAbsoluteRotation())
4360         Объявляет — UPrimitiveComponent* const CurrentPrimitive = Cast<UPrimitiveComponent>(CurrentComp);
4361         Если (CurrentPrimitive && (CurrentPrimitive->GetGenerateOverlapEvents() || bForceGatherOverlaps) && CurrentPrimitive->IsQueryCollisionEnabled() && CurrentPrimitive->GetCollisionResponseToChannel(GetCollisionObjectType()) != ECR_Ignore)
4363           Записывает в MutableThis->bCachedAllCollideableDescendantsRelative значение false
4364           Записывает в MutableThis->LastCheckedAllCollideableDescendantsTime значение MyWorld->GetTimeSeconds()
4365           Возвращает false
4369       Вызывает ComponentStack.Append(CurrentComp->GetAttachChildren())
4374 Записывает в MutableThis->bCachedAllCollideableDescendantsRelative значение true
4375 Возвращает true
```

<a id="sym-1321770"></a>

## UPrimitiveComponent::BeginPlay

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4378 · function

```
void UPrimitiveComponent::BeginPlay()
```

AST · строки 4378–4393

```
4380 Вызывает Super::BeginPlay()
4381 Если (FBodyInstance* BI = GetBodyInstance(NAME_None, /*bGetWelded=*/ false))
4383   Если (BI->bSimulatePhysics && !BI->WeldParent)
4386     Объявляет — const bool bSavedDisableDetachmentUpdateOverlaps = bDisableDetachmentUpdateOverlaps;
4387     Записывает в bDisableDetachmentUpdateOverlaps значение true
4388     Вызывает DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
4389     Записывает в bDisableDetachmentUpdateOverlaps значение bSavedDisableDetachmentUpdateOverlaps
```

<a id="sym-1321771"></a>

## UPrimitiveComponent::IgnoreActorWhenMoving

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4395 · function

```
void UPrimitiveComponent::IgnoreActorWhenMoving(AActor * Actor,bool bShouldIgnore)
```

AST · строки 4395–4412

```
4398 Вызывает MoveIgnoreActors.RemoveSwap(nullptr)
4401 Если (Actor)
4403   Если (bShouldIgnore)
4405     Вызывает MoveIgnoreActors.AddUnique(Actor)
4407   Иначе
4409     Вызывает MoveIgnoreActors.RemoveSingleSwap(Actor)
```

<a id="sym-1321772"></a>

## UPrimitiveComponent::CopyArrayOfMoveIgnoreActors

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4414 · function

```
TArray<AActor * > UPrimitiveComponent::CopyArrayOfMoveIgnoreActors()
```

AST · строки 4414–4425

```
4416 Цикл — for (int32 Index = MoveIgnoreActors.Num() - 1; Index >=0; --Index)
4418   Объявляет — const AActor* const MoveIgnoreActor = MoveIgnoreActors[Index];
4419   Если (!IsValid(MoveIgnoreActor))
4421     Вызывает MoveIgnoreActors.RemoveAtSwap(Index,EAllowShrinking::No)
4424 Возвращает MoveIgnoreActors
```

<a id="sym-1321773"></a>

## UPrimitiveComponent::ClearMoveIgnoreActors

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4427 · function

```
void UPrimitiveComponent::ClearMoveIgnoreActors()
```

Передаёт управление MoveIgnoreActors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4427–4430

```
4429 Вызывает MoveIgnoreActors.Empty()
```

<a id="sym-1321774"></a>

## UPrimitiveComponent::IgnoreComponentWhenMoving

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4432 · function

```
void UPrimitiveComponent::IgnoreComponentWhenMoving(UPrimitiveComponent * Component,bool bShouldIgnore)
```

AST · строки 4432–4449

```
4435 Вызывает MoveIgnoreComponents.RemoveSwap(nullptr)
4438 Если (Component)
4440   Если (bShouldIgnore)
4442     Вызывает MoveIgnoreComponents.AddUnique(Component)
4444   Иначе
4446     Вызывает MoveIgnoreComponents.RemoveSingleSwap(Component)
```

<a id="sym-1321775"></a>

## UPrimitiveComponent::CopyArrayOfMoveIgnoreComponents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4451 · function

```
TArray<UPrimitiveComponent * > UPrimitiveComponent::CopyArrayOfMoveIgnoreComponents()
```

AST · строки 4451–4462

```
4453 Цикл — for (int32 Index = MoveIgnoreComponents.Num() - 1; Index >= 0; --Index)
4455   Объявляет — const UPrimitiveComponent* const MoveIgnoreComponent = MoveIgnoreComponents[Index];
4456   Если (!IsValid(MoveIgnoreComponent))
4458     Вызывает MoveIgnoreComponents.RemoveAtSwap(Index, EAllowShrinking::No)
4461 Возвращает MoveIgnoreComponents
```

<a id="sym-1321776"></a>

## UPrimitiveComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4464 · function

```
bool UPrimitiveComponent::UpdateOverlapsImpl(const TOverlapArrayView * NewPendingOverlaps,bool bDoNotifies,const TOverlapArrayView * OverlapsAtEndLocation)
```

AST · строки 4464–4665

```
4466 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateOverlaps)
4467 Вызывает SCOPE_CYCLE_UOBJECT(ComponentScope, this)
4471 Объявляет — const AActor* const MyActor = GetOwner();
4472 Если (MyActor && !MyActor->HasActorBegunPlay() && !MyActor->IsActorBeginningPlay())
4474   Возвращает false
4477 Объявляет — bool bCanSkipUpdateOverlaps = true;
4480 Если (GetGenerateOverlapEvents() && IsQueryCollisionEnabled())
4482   Записывает в bCanSkipUpdateOverlaps значение false
4483   Если (MyActor)
4485     Объявляет — const FTransform PrevTransform = GetComponentTransform();
4488     Объявляет — const bool bIgnoreChildren = (MyActor->GetRootComponent() == this);
4490     Если (NewPendingOverlaps)
4493       Объявляет — const int32 NumNewPendingOverlaps = NewPendingOverlaps->Num();
4494       Цикл — for (int32 Idx=0; Idx < NumNewPendingOverlaps; ++Idx)
4496         Вызывает BeginComponentOverlap( (*NewPendingOverlaps)[Idx], bDoNotifies )
4501     Объявляет — TInlineOverlapInfoArray OverlapMultiResult;
4502     Объявляет — TInlineOverlapPointerArray NewOverlappingComponentPtrs;
4505     Если (IsValidChecked(this) && GetGenerateOverlapEvents())
4508       Если (OverlapsAtEndLocation != nullptr && PrimitiveComponentCVars::bAllowCachedOverlapsCVar && PrevTransform.Equals(GetComponentTransform()))
4510         Вызывает UE_LOGF(LogPrimitiveComponent, VeryVerbose, "%ls->%ls Skipping overlap test!", *GetNameSafe(GetOwner()), *GetName())
4511         Объявляет — const bool bCheckForInvalid = (NewPendingOverlaps && NewPendingOverlaps->Num() > 0);
4512         Если (bCheckForInvalid)
4515           Вызывает GetPointersToArrayDataByPredicate(NewOverlappingComponentPtrs, *OverlapsAtEndLocation, FPredicateFilterCanOverlap(*this))
4517         Иначе
4519           Вызывает GetPointersToArrayData(NewOverlappingComponentPtrs, *OverlapsAtEndLocation)
4522       Иначе
4524         Вызывает SCOPE_CYCLE_COUNTER(STAT_PerformOverlapQuery)
4525         Вызывает UE_LOGF(LogPrimitiveComponent, VeryVerbose, "%ls->%ls Performing overlaps!", *GetNameSafe(GetOwner()), *GetName())
4526         Объявляет — UWorld* const MyWorld = GetWorld();
4527         Объявляет — TArray<FOverlapResult> Overlaps;
4529         Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(UpdateOverlaps), bIgnoreChildren ? MyActor : nullptr);
4530         Записывает в Params.bIgnoreBlocks значение true
4531         Объявляет — FCollisionResponseParams ResponseParam;
4532         Вызывает InitSweepCollisionParams(Params, ResponseParam)
4533         Вызывает ComponentOverlapMulti(Overlaps, MyWorld, GetComponentLocation(), GetComponentQuat(), GetCollisionObjectType(), Params)
4535         Цикл — for (int32 ResultIdx=0; ResultIdx < Overlaps.Num(); ResultIdx++)
4537           Объявляет — const FOverlapResult& Result = Overlaps[ResultIdx];
4539           Объявляет — UPrimitiveComponent* const HitComp = Result.Component.Get();
4540           Если (HitComp && (HitComp != this) && HitComp->GetGenerateOverlapEvents())
4542             Объявляет — const bool bCheckOverlapFlags = false;
4543             Если (!ShouldIgnoreOverlapResult(MyWorld, MyActor, *this, Result.OverlapObjectHandle, *HitComp, bCheckOverlapFlags))
4545               Объявляет — FOverlapInfo& NewOverlap = OverlapMultiResult.Emplace_GetRef(HitComp, Result.GetItemIndex());
4546               Записывает в NewOverlap.OverlapInfo.MyItem значение Result.MyItemIndex
4552         Вызывает GetPointersToArrayData(NewOverlappingComponentPtrs, OverlapMultiResult)
4557     Если (OverlappingComponents.Num() > 0)
4559       Объявляет — TInlineOverlapPointerArray OldOverlappingComponentPtrs;
4560       Если (bIgnoreChildren)
4562         Вызывает GetPointersToArrayDataByPredicate(OldOverlappingComponentPtrs, OverlappingComponents, FPredicateOverlapHasDifferentActor(*MyActor))
4564       Иначе
4566         Вызывает GetPointersToArrayData(OldOverlappingComponentPtrs, OverlappingComponents)
4574       Цикл — for (int32 CompIdx=0; CompIdx < OldOverlappingComponentPtrs.Num() && NewOverlappingComponentPtrs.Num() > 0; ++CompIdx)
4578         Объявляет — const FOverlapInfo* SearchItem = OldOverlappingComponentPtrs[CompIdx];
4579         Объявляет — const int32 NewElementIdx = IndexOfOverlapFast(NewOverlappingComponentPtrs, SearchItem);
4580         Если (NewElementIdx != INDEX_NONE)
4582           Вызывает NewOverlappingComponentPtrs.RemoveAtSwap(NewElementIdx, EAllowShrinking::No)
4583           Вызывает OldOverlappingComponentPtrs.RemoveAtSwap(CompIdx, EAllowShrinking::No)
4584           Операция — --CompIdx
4588       Объявляет — const int32 NumOldOverlaps = OldOverlappingComponentPtrs.Num();
4589       Если (NumOldOverlaps > 0)
4592         Объявляет — TInlineOverlapInfoArray OldOverlappingComponents;
4593         Вызывает OldOverlappingComponents.SetNumUninitialized(NumOldOverlaps)
4594         Цикл — for (int32 i=0; i < NumOldOverlaps; i++)
4596           Записывает в OldOverlappingComponents[i] значение *(OldOverlappingComponentPtrs[i])
4600         Перебор — for (const FOverlapInfo& OtherOverlap : OldOverlappingComponents)
4602           Если (OtherOverlap.OverlapInfo.Component.IsValid())
4604             Вызывает EndComponentOverlap(OtherOverlap, bDoNotifies, false)
4606           Иначе
4609             Объявляет — const bool bAllowShrinking = (OverlappingComponents.Max() >= 24);
4610             Объявляет — const int32 StaleElementIndex = IndexOfOverlapFast(OverlappingComponents, OtherOverlap);
4611             Если (StaleElementIndex != INDEX_NONE)
4613               Вызывает OverlappingComponents.RemoveAtSwap(StaleElementIndex, 1, bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No)
4621     Операция — static_assert(sizeof(OverlapMultiResult) != 0, "Variable must be in this scope");
4622     Операция — static_assert(sizeof(*OverlapsAtEndLocation) != 0, "Variable must be in this scope");
4625     Перебор — for (const FOverlapInfo* NewOverlap : NewOverlappingComponentPtrs)
4627       Вызывает BeginComponentOverlap(*NewOverlap, bDoNotifies)
4631 Иначе
4635   Если (OverlappingComponents.Num() > 0)
4637     Объявляет — const bool bSkipNotifySelf = false;
4638     Вызывает ClearComponentOverlaps(bDoNotifies, bSkipNotifySelf)
4645 Объявляет — TInlineComponentArray<USceneComponent*> AttachedChildren;
4646 Вызывает AttachedChildren.Append(GetAttachChildren())
4648 Перебор — for (USceneComponent* const ChildComp : AttachedChildren)
4650   Если (ChildComp)
4653     Обновляет bCanSkipUpdateOverlaps операцией &= с ChildComp->UpdateOverlaps(nullptr, bDoNotifies, nullptr)
4658 Если (GetShouldUpdatePhysicsVolume())
4660   Вызывает UpdatePhysicsVolume(bDoNotifies)
4661   Записывает в bCanSkipUpdateOverlaps значение false
4664 Возвращает bCanSkipUpdateOverlaps
```

<a id="sym-1321777"></a>

## UPrimitiveComponent::SetGenerateOverlapEvents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4667 · function

```
void UPrimitiveComponent::SetGenerateOverlapEvents(bool bInGenerateOverlapEvents)
```

AST · строки 4667–4675

```
4669 Если (bGenerateOverlapEvents != bInGenerateOverlapEvents)
4671   Записывает в bGenerateOverlapEvents значение bInGenerateOverlapEvents
4673   Вызывает OnGenerateOverlapEventsChanged()
```

<a id="sym-1321778"></a>

## UPrimitiveComponent::OnGenerateOverlapEventsChanged

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4677 · function

```
void UPrimitiveComponent::OnGenerateOverlapEventsChanged()
```

Передаёт управление ClearSkipUpdateOverlaps без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4677–4680

```
4679 Вызывает ClearSkipUpdateOverlaps()
```

<a id="sym-1321779"></a>

## UPrimitiveComponent::SetLightingChannels

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4682 · function

```
void UPrimitiveComponent::SetLightingChannels(bool bChannel0,bool bChannel1,bool bChannel2)
```

AST · строки 4682–4697

```
4684 Если (bChannel0 != LightingChannels.bChannel0 || bChannel1 != LightingChannels.bChannel1 || bChannel2 != LightingChannels.bChannel2)
4688   Записывает в LightingChannels.bChannel0 значение bChannel0
4689   Записывает в LightingChannels.bChannel1 значение bChannel1
4690   Записывает в LightingChannels.bChannel2 значение bChannel2
4691   Если (SceneProxy)
4693     Вызывает SceneProxy->SetLightingChannels_GameThread(LightingChannels)
4695   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321780"></a>

## UPrimitiveComponent::InvalidateLumenSurfaceCache

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4699 · function

```
void UPrimitiveComponent::InvalidateLumenSurfaceCache()
```

AST · строки 4699–4702

```
4701 Вызывает GetScene()->InvalidateLumenSurfaceCache_GameThread(this)
```

<a id="sym-1321781"></a>

## UPrimitiveComponent::ClearComponentOverlaps

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4704 · function

```
void UPrimitiveComponent::ClearComponentOverlaps(bool bDoNotifies,bool bSkipNotifySelf)
```

AST · строки 4704–4715

```
4706 Если (OverlappingComponents.Num() > 0)
4709   Объявляет — const TInlineOverlapInfoArray OverlapsCopy(OverlappingComponents);
4710   Перебор — for (const FOverlapInfo& OtherOverlap : OverlapsCopy)
4712     Вызывает EndComponentOverlap(OtherOverlap, bDoNotifies, bSkipNotifySelf)
```

<a id="sym-1321782"></a>

## UPrimitiveComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4717 · function

```
bool UPrimitiveComponent::ComponentOverlapMultiImpl(TArray<struct FOverlapResult> & OutOverlaps,const UWorld * World,const FVector & Pos,const FQuat & Quat,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 4717–4723

```
4719 Объявляет — FComponentQueryParams ParamsWithSelf = Params;
4720 Вызывает ParamsWithSelf.AddIgnoredComponent_LikelyDuplicatedRoot(this)
4721 Вызывает OutOverlaps.Reset()
4722 Возвращает BodyInstance.OverlapMulti(OutOverlaps, World, /*pWorldToComponent=*/ nullptr, Pos, Quat, TestChannel, ParamsWithSelf, FCollisionResponseParams(GetCollisionResponseToChannels()), ObjectQueryParams)
```

<a id="sym-1321783"></a>

## UPrimitiveComponent::GetLightingAttachmentRoot

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4725 · function

```
const UPrimitiveComponent * UPrimitiveComponent::GetLightingAttachmentRoot() const
```

AST · строки 4725–4750

```
4728 Если (bExcludeFromLightAttachmentGroup)
4730   Возвращает nullptr
4733 Объявляет — const USceneComponent* CurrentHead = this;
4735 Цикл с условием — while (CurrentHead)
4738   Если (const UPrimitiveComponent* CurrentHeadPrim = Cast<UPrimitiveComponent>(CurrentHead))
4740     Если (CurrentHeadPrim->bLightAttachmentsAsGroup)
4742       Возвращает CurrentHeadPrim
4746   Записывает в CurrentHead значение CurrentHead->GetAttachParent()
4749 Возвращает nullptr
```

<a id="sym-1321784"></a>

## UPrimitiveComponent::UpdateBounds

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4753 · function

```
void UPrimitiveComponent::UpdateBounds()
```

AST · строки 4753–4771

```
4756 Объявляет — FBoxSphereBounds OriginalBounds = Bounds;
4758 Вызывает Super::UpdateBounds()
4760 Если (IsRegistered() && (GetWorld() != nullptr) && !GetWorld()->IsGameWorld() && (!OriginalBounds.Origin.Equals(Bounds.Origin) || !OriginalBounds.BoxExtent.Equals(Bounds.BoxExtent)) )
4762   Если (!IsIgnoreStreamingManagerUpdate() && !IsHandledByStreamingManagerAsDynamic() && IsAttachedToStreamingManagerAsStatic())
4764     Объявляет — FStreamingManagerCollection* Collection = IStreamingManager::Get_Concurrent();
4765     Если (Collection)
4767       Вызывает Collection->NotifyPrimitiveUpdated_Concurrent(this)
```

<a id="sym-1321785"></a>

## UPrimitiveComponent::UpdateOcclusionBoundsSlack

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4774 · function

```
void UPrimitiveComponent::UpdateOcclusionBoundsSlack(float NewSlack)
```

AST · строки 4774–4781

```
4776 Если (SceneProxy && GetWorld() && GetWorld()->Scene && NewSlack != OcclusionBoundsSlack)
4778   Вызывает GetWorld()->Scene->UpdatePrimitiveOcclusionBoundsSlack(this, NewSlack)
4779   Записывает в OcclusionBoundsSlack значение NewSlack
```

<a id="sym-1321786"></a>

## UPrimitiveComponent::UpdatePhysicsVolume

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4783 · function

```
void UPrimitiveComponent::UpdatePhysicsVolume(bool bTriggerNotifiers)
```

AST · строки 4783–4825

```
4785 Если (GetShouldUpdatePhysicsVolume() && IsValidChecked(this))
4787   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdatePhysicsVolume)
4788   Если (UWorld* MyWorld = GetWorld())
4790     Если (MyWorld->GetNonDefaultPhysicsVolumeCount() == 0)
4792       Вызывает SetPhysicsVolume(MyWorld->GetDefaultPhysicsVolume(), bTriggerNotifiers)
4794     Иначе
4794       Если (GetGenerateOverlapEvents() && IsQueryCollisionEnabled())
4796         Объявляет — APhysicsVolume* BestVolume = MyWorld->GetDefaultPhysicsVolume();
4797         Объявляет — int32 BestPriority = BestVolume->Priority;
4799         Цикл — for (auto CompIt = OverlappingComponents.CreateIterator(); CompIt; ++CompIt)
4801           Объявляет — const FOverlapInfo& Overlap = *CompIt;
4802           Объявляет — UPrimitiveComponent* OtherComponent = Overlap.OverlapInfo.Component.Get();
4803           Если (OtherComponent && OtherComponent->GetGenerateOverlapEvents())
4805             Объявляет — APhysicsVolume* V = Cast<APhysicsVolume>(OtherComponent->GetOwner());
4806             Если (V && V->Priority > BestPriority)
4808               Если (V->IsOverlapInVolume(*this))
4810                 Записывает в BestPriority значение V->Priority
4811                 Записывает в BestVolume значение V
4817         Вызывает SetPhysicsVolume(BestVolume, bTriggerNotifiers)
4819       Иначе
4821         Вызывает Super::UpdatePhysicsVolume(bTriggerNotifiers)
```

<a id="sym-1321787"></a>

## UPrimitiveComponent::DispatchMouseOverEvents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4828 · function

```
void UPrimitiveComponent::DispatchMouseOverEvents(UPrimitiveComponent * CurrentComponent,UPrimitiveComponent * NewComponent)
```

AST · строки 4828–4897

```
4830 Если (NewComponent)
4832   Объявляет — AActor* NewOwner = NewComponent->GetOwner();
4834   Объявляет — bool bBroadcastComponentBegin = true;
4835   Объявляет — bool bBroadcastActorBegin = true;
4836   Если (CurrentComponent)
4838     Объявляет — AActor* CurrentOwner = CurrentComponent->GetOwner();
4840     Если (NewComponent == CurrentComponent)
4842       Записывает в bBroadcastComponentBegin значение false
4844     Иначе
4846       Записывает в bBroadcastActorBegin значение (NewOwner != CurrentOwner)
4848       Если (IsValid(CurrentComponent))
4850         Вызывает CurrentComponent->OnEndCursorOver.Broadcast(CurrentComponent)
4852       Если (bBroadcastActorBegin && IsActorValidToNotify(CurrentOwner))
4854         Вызывает CurrentOwner->NotifyActorEndCursorOver()
4855         Если (IsActorValidToNotify(CurrentOwner))
4857           Вызывает CurrentOwner->OnEndCursorOver.Broadcast(CurrentOwner)
4863   Если (bBroadcastComponentBegin)
4865     Если (bBroadcastActorBegin && IsActorValidToNotify(NewOwner))
4867       Вызывает NewOwner->NotifyActorBeginCursorOver()
4868       Если (IsActorValidToNotify(NewOwner))
4870         Вызывает NewOwner->OnBeginCursorOver.Broadcast(NewOwner)
4873     Если (IsValid(NewComponent))
4875       Вызывает NewComponent->OnBeginCursorOver.Broadcast(NewComponent)
4879 Иначе
4879   Если (CurrentComponent)
4881     Объявляет — AActor* CurrentOwner = CurrentComponent->GetOwner();
4883     Если (IsValid(CurrentComponent))
4885       Вызывает CurrentComponent->OnEndCursorOver.Broadcast(CurrentComponent)
4888     Если (IsActorValidToNotify(CurrentOwner))
4890       Вызывает CurrentOwner->NotifyActorEndCursorOver()
4891       Если (IsActorValidToNotify(CurrentOwner))
4893         Вызывает CurrentOwner->OnEndCursorOver.Broadcast(CurrentOwner)
```

<a id="sym-1321788"></a>

## UPrimitiveComponent::DispatchTouchHitResult

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4899 · function

```
void UPrimitiveComponent::DispatchTouchHitResult(const FTouchId TouchId,const ETouchType::Type Type,const FHitResult & HitResult,const bool bHit,APlayerController * const Controller,const ETouchEventFamilies EnabledFamilies,TArrayView<TWeakObjectPtr<UPrimitiveComponent>> TouchedPrimitives)
```

AST · строки 4899–4948

```
4903 Объявляет — TWeakObjectPtr<UPrimitiveComponent>& Slot = TouchedPrimitives[TouchId.GetIndex()];
4904 Объявляет — UPrimitiveComponent* PreviousComponent = Slot.Get();
4905 Объявляет — UPrimitiveComponent* CurrentComponent = (bHit ? HitResult.Component.Get() : nullptr);
4907 Объявляет — const bool bBeginEnd = EnumHasAnyFlags(EnabledFamilies, ETouchEventFamilies::BeginEnd);
4908 Объявляет — const bool bOver = EnumHasAnyFlags(EnabledFamilies, ETouchEventFamilies::Over);
4910 Выбор ветви — switch (Type)
4912   Ветка ETouchType::Began
4913     Если (bBeginEnd && CurrentComponent != nullptr)
4915       Вызывает CurrentComponent->DispatchOnInputTouchBegin(TouchId, Controller, HitResult)
4918     Если (bOver)
4920       Вызывает DispatchTouchOverEvents(TouchId, Controller, HitResult, PreviousComponent, CurrentComponent)
4921       Записывает в Slot значение CurrentComponent
4923     Выходит из ближайшего цикла или switch — break;
4924   Ветка ETouchType::Ended
4925     Если (bBeginEnd && CurrentComponent != nullptr)
4927       Вызывает CurrentComponent->DispatchOnInputTouchEnd(TouchId, Controller, HitResult)
4930     Если (bOver)
4934       Если (PreviousComponent != CurrentComponent && PreviousComponent != nullptr)
4936         Вызывает DispatchTouchOverEvents(TouchId, Controller, HitResult, PreviousComponent, CurrentComponent)
4939       Записывает в PreviousComponent значение CurrentComponent
4940       Записывает в CurrentComponent значение nullptr
4941       Вызывает DispatchTouchOverEvents(TouchId, Controller, HitResult, PreviousComponent, CurrentComponent)
4942       Записывает в Slot значение CurrentComponent
4944     Выходит из ближайшего цикла или switch — break;
4945   Ветка default
4946     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1321789"></a>

## UPrimitiveComponent::DispatchTouchOverEvents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 4950 · function

```
void UPrimitiveComponent::DispatchTouchOverEvents(ETouchIndex::Type FingerIndex,UPrimitiveComponent * CurrentComponent,UPrimitiveComponent * NewComponent)
```

AST · строки 4950–5019

```
4952 Если (NewComponent)
4954   Объявляет — AActor* NewOwner = NewComponent->GetOwner();
4956   Объявляет — bool bBroadcastComponentBegin = true;
4957   Объявляет — bool bBroadcastActorBegin = true;
4958   Если (CurrentComponent)
4960     Объявляет — AActor* CurrentOwner = CurrentComponent->GetOwner();
4962     Если (NewComponent == CurrentComponent)
4964       Записывает в bBroadcastComponentBegin значение false
4966     Иначе
4968       Записывает в bBroadcastActorBegin значение (NewOwner != CurrentOwner)
4970       Если (IsValid(CurrentComponent))
4972         Вызывает CurrentComponent->OnInputTouchLeave.Broadcast(FingerIndex, CurrentComponent)
4974       Если (bBroadcastActorBegin && IsActorValidToNotify(CurrentOwner))
4976         Вызывает CurrentOwner->NotifyActorOnInputTouchLeave(FingerIndex)
4977         Если (IsActorValidToNotify(CurrentOwner))
4979           Вызывает CurrentOwner->OnInputTouchLeave.Broadcast(FingerIndex, CurrentOwner)
4985   Если (bBroadcastComponentBegin)
4987     Если (bBroadcastActorBegin && IsActorValidToNotify(NewOwner))
4989       Вызывает NewOwner->NotifyActorOnInputTouchEnter(FingerIndex)
4990       Если (IsActorValidToNotify(NewOwner))
4992         Вызывает NewOwner->OnInputTouchEnter.Broadcast(FingerIndex, NewOwner)
4995     Если (IsValid(NewComponent))
4997       Вызывает NewComponent->OnInputTouchEnter.Broadcast(FingerIndex, NewComponent)
5001 Иначе
5001   Если (CurrentComponent)
5003     Объявляет — AActor* CurrentOwner = CurrentComponent->GetOwner();
5005     Если (IsValid(CurrentComponent))
5007       Вызывает CurrentComponent->OnInputTouchLeave.Broadcast(FingerIndex, CurrentComponent)
5010     Если (IsActorValidToNotify(CurrentOwner))
5012       Вызывает CurrentOwner->NotifyActorOnInputTouchLeave(FingerIndex)
5013       Если (IsActorValidToNotify(CurrentOwner))
5015         Вызывает CurrentOwner->OnInputTouchLeave.Broadcast(FingerIndex, CurrentOwner)
```

<a id="sym-1321790"></a>

## UPrimitiveComponent::DispatchOnClicked

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5021 · function

```
void UPrimitiveComponent::DispatchOnClicked(FKey ButtonPressed)
```

AST · строки 5021–5036

```
5023 Если (IsActorValidToNotify(GetOwner()))
5025   Вызывает GetOwner()->NotifyActorOnClicked(ButtonPressed)
5026   Если (IsActorValidToNotify(GetOwner()))
5028     Вызывает GetOwner()->OnClicked.Broadcast(GetOwner(), ButtonPressed)
5032 Если (IsValidChecked(this))
5034   Вызывает OnClicked.Broadcast(this, ButtonPressed)
```

<a id="sym-1321791"></a>

## UPrimitiveComponent::DispatchOnReleased

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5038 · function

```
void UPrimitiveComponent::DispatchOnReleased(FKey ButtonReleased)
```

AST · строки 5038–5053

```
5040 Если (IsActorValidToNotify(GetOwner()))
5042   Вызывает GetOwner()->NotifyActorOnReleased(ButtonReleased)
5043   Если (IsActorValidToNotify(GetOwner()))
5045     Вызывает GetOwner()->OnReleased.Broadcast(GetOwner(), ButtonReleased)
5049 Если (IsValidChecked(this))
5051   Вызывает OnReleased.Broadcast(this, ButtonReleased)
```

<a id="sym-1321792"></a>

## UPrimitiveComponent::DispatchOnInputTouchBegin

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5055 · function

```
void UPrimitiveComponent::DispatchOnInputTouchBegin(const ETouchIndex::Type FingerIndex)
```

AST · строки 5055–5070

```
5057 Если (IsActorValidToNotify(GetOwner()))
5059   Вызывает GetOwner()->NotifyActorOnInputTouchBegin(FingerIndex)
5060   Если (IsActorValidToNotify(GetOwner()))
5062     Вызывает GetOwner()->OnInputTouchBegin.Broadcast(FingerIndex, GetOwner())
5066 Если (IsValidChecked(this))
5068   Вызывает OnInputTouchBegin.Broadcast(FingerIndex, this)
```

<a id="sym-1321793"></a>

## UPrimitiveComponent::DispatchOnInputTouchEnd

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5072 · function

```
void UPrimitiveComponent::DispatchOnInputTouchEnd(const ETouchIndex::Type FingerIndex)
```

AST · строки 5072–5087

```
5074 Если (IsActorValidToNotify(GetOwner()))
5076   Вызывает GetOwner()->NotifyActorOnInputTouchEnd(FingerIndex)
5077   Если (IsActorValidToNotify(GetOwner()))
5079     Вызывает GetOwner()->OnInputTouchEnd.Broadcast(FingerIndex, GetOwner())
5083 Если (IsValidChecked(this))
5085   Вызывает OnInputTouchEnd.Broadcast(FingerIndex, this)
```

<a id="sym-1321794"></a>

## UPrimitiveComponent::DispatchOnInputTouchBegin

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5089 · function

```
void UPrimitiveComponent::DispatchOnInputTouchBegin(const FTouchId TouchId,APlayerController * const Controller,const FHitResult & HitResult)
```

AST · строки 5089–5099

```
5091 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DispatchOnInputTouchBegin(TouchId.GetIndex());
5093 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1321795"></a>

## UPrimitiveComponent::DispatchOnInputTouchEnd

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5101 · function

```
void UPrimitiveComponent::DispatchOnInputTouchEnd(const FTouchId TouchId,APlayerController * const Controller,const FHitResult & HitResult)
```

AST · строки 5101–5111

```
5103 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DispatchOnInputTouchEnd(TouchId.GetIndex());
5105 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1321796"></a>

## UPrimitiveComponent::DispatchTouchOverEvents

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5113 · function

```
void UPrimitiveComponent::DispatchTouchOverEvents(const FTouchId TouchId,APlayerController * const Controller,const FHitResult & HitResult,UPrimitiveComponent * const CurrentComponent,UPrimitiveComponent * const NewComponent)
```

AST с фрагментами · строки 5113–5130

```
5115 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DispatchTouchOverEvents(TouchId.GetIndex(), CurrentComponent, NewComponent);
5117 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CurrentComponent != NewComponent)
5121 Если (IsValid(CurrentComponent))
5123   Вызывает CurrentComponent->OnTouchExited.Broadcast(TouchId, Controller, HitResult, CurrentComponent)
5125 Если (IsValid(NewComponent))
5127   Вызывает NewComponent->OnTouchEntered.Broadcast(TouchId, Controller, HitResult, NewComponent)
```

<a id="sym-1321797"></a>

## UPrimitiveComponent::GetResourceSizeEx

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5132 · function

```
void UPrimitiveComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 5132–5145

```
5134 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
5136 Если (BodyInstance.IsValidBodyInstance())
5138   Вызывает BodyInstance.GetBodyInstanceResourceSizeEx(CumulativeResourceSize)
5140 Если (SceneProxy)
5142   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SceneProxy->GetMemoryFootprint())
```

<a id="sym-1321798"></a>

## UPrimitiveComponent::SetRenderCustomDepth

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5147 · function

```
void UPrimitiveComponent::SetRenderCustomDepth(bool bValue)
```

AST · строки 5147–5161

```
5149 Если ( bRenderCustomDepth != bValue )
5151   Записывает в bRenderCustomDepth значение bValue
5154   Если (UPSOPrecacheSettingsManager::GetSettings().CustomDepthMode == 1)
5156     Вызывает PrecachePSOs()
5159   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321799"></a>

## UPrimitiveComponent::SetCustomDepthStencilValue

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5163 · function

```
void UPrimitiveComponent::SetCustomDepthStencilValue(int32 Value)
```

AST · строки 5163–5176

```
5166 Объявляет — int32 ClampedValue = FMath::Clamp(Value, 0, 255);
5168 Если (CustomDepthStencilValue != ClampedValue)
5170   Записывает в CustomDepthStencilValue значение ClampedValue
5171   Если (SceneProxy)
5173     Вызывает SceneProxy->SetCustomDepthStencilValue_GameThread(CustomDepthStencilValue)
```

<a id="sym-1321800"></a>

## UPrimitiveComponent::SetCustomDepthStencilWriteMask

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5178 · function

```
void UPrimitiveComponent::SetCustomDepthStencilWriteMask(ERendererStencilMask WriteMask)
```

AST · строки 5178–5185

```
5180 Если (CustomDepthStencilWriteMask != WriteMask)
5182   Записывает в CustomDepthStencilWriteMask значение WriteMask
5183   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321801"></a>

## UPrimitiveComponent::SetRenderInMainPass

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5187 · function

```
void UPrimitiveComponent::SetRenderInMainPass(bool bValue)
```

AST · строки 5187–5194

```
5189 Если (bRenderInMainPass != bValue)
5191   Записывает в bRenderInMainPass значение bValue
5192   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321802"></a>

## UPrimitiveComponent::SetRenderInDepthPass

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5196 · function

```
void UPrimitiveComponent::SetRenderInDepthPass(bool bValue)
```

AST · строки 5196–5203

```
5198 Если (bRenderInDepthPass != bValue)
5200   Записывает в bRenderInDepthPass значение bValue
5201   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321803"></a>

## UPrimitiveComponent::SetVisibleInSceneCaptureOnly

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5205 · function

```
void UPrimitiveComponent::SetVisibleInSceneCaptureOnly(bool bValue)
```

AST · строки 5205–5212

```
5207 Если (bVisibleInSceneCaptureOnly != bValue)
5209   Записывает в bVisibleInSceneCaptureOnly значение bValue
5210   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321804"></a>

## UPrimitiveComponent::SetHiddenInSceneCapture

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5214 · function

```
void UPrimitiveComponent::SetHiddenInSceneCapture(bool bValue)
```

AST · строки 5214–5221

```
5216 Если (bHiddenInSceneCapture != bValue)
5218   Записывает в bHiddenInSceneCapture значение bValue
5219   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321805"></a>

## UPrimitiveComponent::SetFirstPersonPrimitiveType

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5223 · function

```
void UPrimitiveComponent::SetFirstPersonPrimitiveType(EFirstPersonPrimitiveType Value)
```

AST · строки 5223–5230

```
5225 Если (FirstPersonPrimitiveType != Value)
5227   Записывает в FirstPersonPrimitiveType значение Value
5228   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321806"></a>

## UPrimitiveComponent::SetLODParentPrimitive

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5232 · function

```
void UPrimitiveComponent::SetLODParentPrimitive(UPrimitiveComponent * InLODParentPrimitive)
```

AST с фрагментами · строки 5232–5260

```
5234 Если (LODParentPrimitive == InLODParentPrimitive)
5236   Завершает вызов без значения
5240 Ветка препроцессора — #if WITH_EDITOR
5241   Объявляет — const ALODActor* ParentLODActor = [&]() -> const ALODActor* { if (InLODParentPrimitive) { if (ALODActor* ParentActor = Cast<ALODActor>(InLODParentPrimitive->GetOwner())) { return ParentActor; } } return nullptr; }();
5254   Если (!GIsEditor || !InLODParentPrimitive || ShouldGenerateAutoLOD(ParentLODActor ? ParentLODActor->LODLevel - 1 : INDEX_NONE))
5254     Операция — 
5257 Записывает в LODParentPrimitive значение InLODParentPrimitive
5258 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321807"></a>

## UPrimitiveComponent::SetLODParentPrimitive::__anon391750f90e02

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5242 · function

```
const ALODActor * UPrimitiveComponent::SetLODParentPrimitive::__anon391750f90e02()
```

Лямбда AST · строки 5242–5252

```
5241 Захват лямбды — [&]
5243 Если (InLODParentPrimitive)
5245   Если (ALODActor* ParentActor = Cast<ALODActor>(InLODParentPrimitive->GetOwner()))
5247     Возвращает ParentActor
5251 Возвращает nullptr
```

<a id="sym-1321808"></a>

## UPrimitiveComponent::AllowHLODLevelsExclusion

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5262 · function

```
bool UPrimitiveComponent::AllowHLODLevelsExclusion() const
```

AST · строки 5262–5265

```
5264 Возвращает bEnableAutoLODGeneration && (!UWorld::IsPartitionedWorld(GetWorld()) || PrimitiveComponentCVars::CVarDisplayExcludeFromHLODLevelsProperty.GetValueOnAnyThread())
```

<a id="sym-1321809"></a>

## UPrimitiveComponent::GetLODParentPrimitive

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5267 · function

```
UPrimitiveComponent * UPrimitiveComponent::GetLODParentPrimitive() const
```

AST · строки 5267–5270

```
5269 Возвращает LODParentPrimitive
```

<a id="sym-1321810"></a>

## UPrimitiveComponent::GetNumUncachedStaticLightingInteractions

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5273 · function

```
const int32 UPrimitiveComponent::GetNumUncachedStaticLightingInteractions() const
```

AST · строки 5273–5283

```
5275 Объявляет — int32 NumUncachedStaticLighting = 0;
5277 Обновляет NumUncachedStaticLighting операцией += с Super::GetNumUncachedStaticLightingInteractions()
5278 Если (SceneProxy)
5280   Обновляет NumUncachedStaticLighting операцией += с SceneProxy->GetNumUncachedStaticLightingInteractions()
5282 Возвращает NumUncachedStaticLighting
```

<a id="sym-1321811"></a>

## UPrimitiveComponent::CanCharacterStepUp

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5287 · function

```
bool UPrimitiveComponent::CanCharacterStepUp(APawn * Pawn) const
```

AST · строки 5287–5298

```
5289 Если ( CanCharacterStepUpOn != ECB_Owner )
5291   Возвращает CanCharacterStepUpOn == ECB_Yes
5293 Иначе
5295   Объявляет — const AActor* Owner = GetOwner();
5296   Возвращает Owner && Owner->CanBeBaseForCharacter(Pawn)
```

<a id="sym-1321812"></a>

## UPrimitiveComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5300 · function

```
bool UPrimitiveComponent::CanEditSimulatePhysics()
```

AST · строки 5300–5305

```
5304 Возвращает GetBodySetup() != nullptr
```

<a id="sym-1321813"></a>

## UPrimitiveComponent::SetCustomNavigableGeometry

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5307 · function

```
void UPrimitiveComponent::SetCustomNavigableGeometry(const EHasCustomNavigableGeometry::Type InType)
```

Выполняет присваивание bHasCustomNavigableGeometry из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5307–5310

```
5309 Записывает в bHasCustomNavigableGeometry значение InType
```

<a id="sym-1321814"></a>

## UPrimitiveComponent::GetRayTracingGroupId

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5312 · function

```
int32 UPrimitiveComponent::GetRayTracingGroupId() const
```

AST · строки 5312–5320

```
5314 Если (RayTracingGroupId == FPrimitiveSceneProxy::InvalidRayTracingGroupId && GetOwner() != nullptr)
5316   Возвращает GetOwner()->GetRayTracingGroupId()
5319 Возвращает RayTracingGroupId
```

<a id="sym-1321815"></a>

## UPrimitiveComponent::WasRecentlyRendered

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5322 · function

```
bool UPrimitiveComponent::WasRecentlyRendered(float Tolerance) const
```

AST · строки 5322–5333

```
5324 Если (const UWorld* const World = GetWorld())
5327   Объявляет — const float RenderTimeThreshold = FMath::Max(Tolerance, World->DeltaTimeSeconds + UE_KINDA_SMALL_NUMBER);
5330   Возвращает World->TimeSince(GetLastRenderTime()) <= RenderTimeThreshold
5332 Возвращает false
```

<a id="sym-1321816"></a>

## UPrimitiveComponent::SetLastRenderTime

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5335 · function

```
void UPrimitiveComponent::SetLastRenderTime(float InLastRenderTime)
```

AST · строки 5335–5345

```
5337 Вызывает SceneData.SetLastRenderTime(InLastRenderTime)
5338 Если (AActor* Owner = GetOwner())
5340   Если (InLastRenderTime > Owner->GetLastRenderTime())
5342     Вызывает FActorLastRenderTime::Set(Owner, InLastRenderTime)
```

<a id="sym-1321817"></a>

## UPrimitiveComponent::GetLastRenderTime

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5347 · function

```
float UPrimitiveComponent::GetLastRenderTime() const
```

AST · строки 5347–5354

```
5349 Если (IsAlwaysVisible())
5351   Возвращает GetWorld()->GetTimeSeconds()
5353 Возвращает SceneData.GetLastRenderTime()
```

<a id="sym-1321818"></a>

## UPrimitiveComponent::GetLastRenderTimeOnScreen

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5356 · function

```
float UPrimitiveComponent::GetLastRenderTimeOnScreen() const
```

AST · строки 5356–5363

```
5358 Если (IsAlwaysVisible())
5360   Возвращает GetWorld()->GetTimeSeconds()
5362 Возвращает SceneData.GetLastRenderTimeOnScreen()
```

<a id="sym-1321819"></a>

## UPrimitiveComponent::SetMeshDrawCommandStatsCategory

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5366 · function

```
void UPrimitiveComponent::SetMeshDrawCommandStatsCategory(FName StatsCategory)
```

AST · строки 5366–5373

```
5368 Если (MeshDrawCommandStatsCategory != StatsCategory)
5370   Записывает в MeshDrawCommandStatsCategory значение StatsCategory
5371   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321820"></a>

## UPrimitiveComponent::GetMeshDrawCommandStatsCategory

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5375 · function

```
FName UPrimitiveComponent::GetMeshDrawCommandStatsCategory() const
```

AST · строки 5375–5379

```
5378 Возвращает MeshDrawCommandStatsCategory.IsNone() ? GetClass()->GetFName() : MeshDrawCommandStatsCategory
```

<a id="sym-1321821"></a>

## UPrimitiveComponent::SetupPrecachePSOParams

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5382 · function

```
void UPrimitiveComponent::SetupPrecachePSOParams(FPSOPrecacheParams & Params)
```

AST · строки 5382–5405

```
5384 Записывает в Params.bRenderInMainPass значение bRenderInMainPass
5385 Записывает в Params.bRenderInDepthPass значение bRenderInDepthPass
5386 Записывает в Params.bStaticLighting значение HasStaticLighting()
5387 Записывает в Params.bUsesIndirectLightingCache значение Params.bStaticLighting && IndirectLightingCacheQuality != ILCQ_Off && (!IsPrecomputedLightingValid() || GetLightmapType() == ELightmapType::ForceVolumetric)
5388 Записывает в Params.bAffectDynamicIndirectLighting значение bAffectDynamicIndirectLighting
5389 Записывает в Params.bCastShadow значение CastShadow
5390 Записывает в Params.bRenderCustomDepth значение bRenderCustomDepth
5391 Записывает в Params.bCastShadowAsTwoSided значение bCastShadowAsTwoSided
5392 Вызывает Params.SetMobility(Mobility)
5393 Вызывает Params.SetStencilWriteMask(FRendererStencilMaskEvaluation::ToStencilMask(CustomDepthStencilWriteMask))
5395 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
5396 Вызывает GetUsedMaterials(UsedMaterials)
5397 Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
5399   Если (MaterialInterface && MaterialInterface->IsUsingWorldPositionOffset_Concurrent(GMaxRHIShaderPlatform))
5401     Записывает в Params.bAnyMaterialHasWorldPositionOffset значение true
5402     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1321822"></a>

## UPrimitiveComponent::PrecachePSOs

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5407 · function

```
void UPrimitiveComponent::PrecachePSOs()
```

AST · строки 5407–5435

```
5409 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
5414   Если (!FApp::CanEverRender() || !IsComponentPSOPrecachingEnabled())
5416     Завершает вызов без значения
5419   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPrimitiveComponent::PrecachePSOs)
5421   Вызывает PSOPrecacheComponentData.Reset()
5424   Объявляет — FPSOPrecacheParams PSOPrecacheParams;
5425   Вызывает SetupPrecachePSOParams(PSOPrecacheParams)
5426   Объявляет — FMaterialInterfacePSOPrecacheParamsList PSOPrecacheDataArray;
5427   Вызывает CollectPSOPrecacheData(PSOPrecacheParams, PSOPrecacheDataArray)
5429   Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
5430   Объявляет — FGraphEventArray PSOPrecacheCompileEvents;
5431   Вызывает PrecacheMaterialPSOs(PSOPrecacheDataArray, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents)
5433   Вызывает SetMaterialPSOPrecacheData(MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents)
```

<a id="sym-1321823"></a>

## UPrimitiveComponent::SetMaterialPSOPrecacheData

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5437 · function

```
void UPrimitiveComponent::SetMaterialPSOPrecacheData(TArray<FMaterialPSOPrecacheRequestID> & MaterialPSOPrecacheRequestIDs,const FGraphEventArray & PSOPrecacheCompileEvents)
```

AST · строки 5437–5449

```
5439 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
5440   Объявляет — auto Callback = [this]() { if (GetWorld()) { GetWorld()->AddPrimitiveComponentPSOPrecacheCompleted(this); } };
5447   Вызывает PSOPrecacheComponentData.SetMaterialPSOPrecacheData(this, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents, Callback)
```

<a id="sym-1321824"></a>

## UPrimitiveComponent::SetMaterialPSOPrecacheData::__anon391750f90f02

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5441 · function

```
UPrimitiveComponent::SetMaterialPSOPrecacheData::__anon391750f90f02()
```

Лямбда AST · строки 5441–5446

```
5440 Захват лямбды — [this]
5442 Если (GetWorld())
5444   Вызывает GetWorld()->AddPrimitiveComponentPSOPrecacheCompleted(this)
```

<a id="sym-1321825"></a>

## UPrimitiveComponent::UsePSOPrecacheRenderProxyDelay

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5451 · function

```
bool UPrimitiveComponent::UsePSOPrecacheRenderProxyDelay() const
```

AST · строки 5451–5458

```
5453 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
5454   Возвращает true
5455   Ветка препроцессора — #else
5456     Возвращает false
```

<a id="sym-1321826"></a>

## UPrimitiveComponent::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5461 · function

```
FPrimitiveMaterialPropertyDescriptor UPrimitiveComponent::GetUsedMaterialPropertyDesc(ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 5461–5464

```
5463 Возвращает GetUsedMaterialPropertyDesc(GetFeatureLevelShaderPlatform_Checked(FeatureLevel))
```

<a id="sym-1321827"></a>

## UPrimitiveComponent::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5466 · function

```
FPrimitiveMaterialPropertyDescriptor UPrimitiveComponent::GetUsedMaterialPropertyDesc(EShaderPlatform InShaderPlatform) const
```

Возвращает результат FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc с аргументами *this, InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5466–5469

```
5468 Возвращает FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc(*this, InShaderPlatform)
```

<a id="sym-1321828"></a>

## UPrimitiveComponent::ShouldGenerateAutoLOD

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5472 · function

```
const bool UPrimitiveComponent::ShouldGenerateAutoLOD(const int32 HierarchicalLevelIndex) const
```

AST · строки 5472–5499

```
5474 Если (GetOwner() && GetOwner()->IsA<ALODActor>())
5476   Возвращает true
5479 Если (!IsHLODRelevant())
5481   Возвращает false
5485 Объявляет — bool bExcluded = false;
5486 Если (HierarchicalLevelIndex < CHAR_BIT && IsExcludedFromHLODLevel(EHLODLevelExclusion(1 << HierarchicalLevelIndex)))
5488   Объявляет — const TArray<FHierarchicalSimplification>& HLODSetup = GetOwner()->GetLevel()->GetWorldSettings()->GetHierarchicalLODSetup();
5489   Если (HLODSetup.IsValidIndex(HierarchicalLevelIndex))
5491     Если (HLODSetup[HierarchicalLevelIndex].bAllowSpecificExclusion)
5493       Записывает в bExcluded значение true
5498 Возвращает !bExcluded
```

<a id="sym-1321829"></a>

## UPrimitiveComponent::SetExcludeForSpecificHLODLevels

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5503 · function

```
void UPrimitiveComponent::SetExcludeForSpecificHLODLevels(const TArray<int32> & InExcludeForSpecificHLODLevels)
```

AST · строки 5503–5513

```
5505 Записывает в ExcludeFromHLODLevels значение 0
5506 Перебор — for (int32 ExcludeFromLevel : InExcludeForSpecificHLODLevels)
5508   Если (ExcludeFromLevel < CHAR_BIT)
5510     Вызывает SetExcludedFromHLODLevel(EHLODLevelExclusion(1 << ExcludeFromLevel), true)
```

<a id="sym-1321830"></a>

## UPrimitiveComponent::GetExcludeForSpecificHLODLevels

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5515 · function

```
TArray<int32> UPrimitiveComponent::GetExcludeForSpecificHLODLevels() const
```

AST · строки 5515–5528

```
5517 Объявляет — TArray<int32> ExcludeFromLevels;
5519 Цикл — for (int32 ExcludeFromLevel = 0; ExcludeFromLevel < CHAR_BIT; ExcludeFromLevel++)
5521   Если (IsExcludedFromHLODLevel(EHLODLevelExclusion(1 << ExcludeFromLevel)))
5523     Вызывает ExcludeFromLevels.Add(ExcludeFromLevel)
5527 Возвращает ExcludeFromLevels
```

<a id="sym-1321831"></a>

## UPrimitiveComponent::IsExcludedFromHLODLevel

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5530 · function

```
bool UPrimitiveComponent::IsExcludedFromHLODLevel(EHLODLevelExclusion HLODLevel) const
```

AST · строки 5530–5533

```
5532 Возвращает EnumHasAllFlags((EHLODLevelExclusion)ExcludeFromHLODLevels, HLODLevel)
```

<a id="sym-1321832"></a>

## UPrimitiveComponent::SetExcludedFromHLODLevel

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5535 · function

```
void UPrimitiveComponent::SetExcludedFromHLODLevel(EHLODLevelExclusion HLODLevel,bool bExcluded)
```

AST · строки 5535–5545

```
5537 Если (bExcluded)
5539   Вызывает EnumAddFlags((EHLODLevelExclusion&)ExcludeFromHLODLevels, HLODLevel)
5541 Иначе
5543   Вызывает EnumRemoveFlags((EHLODLevelExclusion&)ExcludeFromHLODLevels, HLODLevel)
```

<a id="sym-1321833"></a>

## UPrimitiveComponent::ComputeHLODHash

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5548 · function

```
void UPrimitiveComponent::ComputeHLODHash(FHLODHashBuilder & HashBuilder) const
```

AST · строки 5548–5570

```
5550 Вызывает Super::ComputeHLODHash(HashBuilder)
5552 Вызывает HashBuilder.HashField(GetComponentTransform(), TEXT("TransformHash"))
5553 Вызывает HashBuilder.HashField(HLODBatchingPolicy, GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, HLODBatchingPolicy))
5554 Вызывает HashBuilder.HashField(CastShadow, GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, CastShadow))
5555 Вызывает HashBuilder.HashField(bCastStaticShadow, GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bCastStaticShadow))
5556 Вызывает HashBuilder.HashField(bCastDynamicShadow, GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bCastDynamicShadow))
5557 Вызывает HashBuilder.HashField(bCastFarShadow, GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, bCastFarShadow))
5559 Если (!GetCustomPrimitiveData().Data.IsEmpty())
5561   Вызывает HashBuilder.HashField(GetCustomPrimitiveData(), TEXT("CustomPrimitiveData"))
5565 Объявляет — const int32 NumMaterials = GetNumMaterials();
5566 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
5568   Операция — HashBuilder << GetMaterial(MaterialIndex)
```

<a id="sym-1321834"></a>

## UPrimitiveComponent::GetPrimitiveStats

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5573 · function

```
void UPrimitiveComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

AST · строки 5573–5576

```
5574 Пустое тело функции.
```

<a id="sym-1321835"></a>

## UPrimitiveComponent::AssignSceneProxy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5578 · function

```
void UPrimitiveComponent::AssignSceneProxy(FPrimitiveSceneProxy * InSceneProxy)
```

AST · строки 5578–5600

```
5580 Вызывает check(SceneProxy == nullptr && SceneData.SceneProxy == nullptr)
5581 Записывает в SceneProxy значение InSceneProxy
5582 Записывает в SceneData.SceneProxy значение InSceneProxy
5583 Если (SceneData.SceneProxy)
5585   Записывает в SceneData.bAlwaysVisible значение SceneProxy->IsAlwaysVisible()
5586   Записывает в SceneData.OwnerLastRenderTimePtr значение FActorLastRenderTime::GetPtr(GetOwner())
5588   Если (SceneData.bAlwaysVisible && SceneData.OwnerLastRenderTimePtr)
5590     Вызывает SceneData.OwnerLastRenderTimePtr->IncrementAlwaysVisibleComponents()
5593   Ветка препроцессора — #if WITH_EDITOR
5594     Если (bWantsEditorEffects)
5596       Вызывает SetOverlayColor(OverlayColor)
```

<a id="sym-1321836"></a>

## UPrimitiveComponent::PostRename

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5602 · function

```
void UPrimitiveComponent::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 5602–5625

```
5604 Вызывает Super::PostRename(OldOuter, OldName)
5606 Если (OldOuter == GetOuter())
5608   Завершает вызов без значения
5611 Объявляет — FActorLastRenderTime* OldLastRenderTimePtr = SceneData.OwnerLastRenderTimePtr;
5612 Объявляет — FActorLastRenderTime* NewLastRenderTimePtr = FActorLastRenderTime::GetPtr(GetOwner());
5614 Если (SceneData.bAlwaysVisible && OldLastRenderTimePtr)
5616   Вызывает OldLastRenderTimePtr->DecrementAlwaysVisibleComponents()
5619 Записывает в SceneData.OwnerLastRenderTimePtr значение NewLastRenderTimePtr
5621 Если (SceneData.bAlwaysVisible && NewLastRenderTimePtr)
5623   Вызывает NewLastRenderTimePtr->IncrementAlwaysVisibleComponents()
```

<a id="sym-1321837"></a>

## UPrimitiveComponent::ReleaseSceneProxy

Source/Runtime/Engine/Private/Components/PrimitiveComponent.cpp, строка 5627 · function

```
void UPrimitiveComponent::ReleaseSceneProxy()
```

AST · строки 5627–5639

```
5629 Вызывает check(SceneProxy == SceneData.SceneProxy)
5630 Если (SceneData.bAlwaysVisible && SceneData.OwnerLastRenderTimePtr)
5632   Объявляет — const int32 NumRefs = SceneData.OwnerLastRenderTimePtr->DecrementAlwaysVisibleComponents();
5633   Вызывает check(NumRefs > 0)
5636 Записывает в SceneProxy значение nullptr
5637 Записывает в SceneData.SceneProxy значение nullptr
5638 Записывает в SceneData.bAlwaysVisible значение false
```

<a id="sym-1321838"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProjectileMovement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321839"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProjectileMovementInterpolation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321840"></a>

## UProjectileMovementComponent::UProjectileMovementComponent

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 18 · function

```
UProjectileMovementComponent::UProjectileMovementComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–64

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bUpdateOnlyIfRendered значение false
22 Записывает в bInitialVelocityInLocalSpace значение true
23 Записывает в bForceSubStepping значение false
24 Записывает в bSimulationEnabled значение true
25 Записывает в bSweepCollision значение true
26 Записывает в bInterpMovement значение false
27 Записывает в bInterpRotation значение false
28 Записывает в bInterpolationComplete значение true
29 Записывает в bSimulationUseScopedMovement значение false
30 Записывает в bInterpolationUseScopedMovement значение true
31 Записывает в InterpLocationTime значение 0.100f
32 Записывает в InterpRotationTime значение 0.050f
33 Записывает в InterpLocationMaxLagDistance значение 300.0f
34 Записывает в InterpLocationSnapToTargetDistance значение 500.0f
35 Записывает в bThrottleInterpolation значение false
36 Записывает в ThrottleInterpolationThresholdNotRenderedShortTime значение 0.20f
37 Записывает в ThrottleInterpolationThresholdNotRenderedLongTime значение 1.0f
38 Записывает в ThrottleInterpolationFramesSinceInterp значение 0
39 Записывает в ThrottleInterpolationSkipFramesRecent значение 1
40 Записывает в ThrottleInterpolationSkipFramesNotRecent значение 2
42 Записывает в Velocity значение FVector(1.f,0.f,0.f)
44 Записывает в ProjectileGravityScale значение 1.f
46 Записывает в Bounciness значение 0.6f
47 Записывает в Friction значение 0.2f
48 Записывает в BounceVelocityStopSimulatingThreshold значение 5.f
49 Записывает в MinFrictionFraction значение 0.0f
51 Записывает в HomingAccelerationMagnitude значение 0.f
53 Записывает в bWantsInitializeComponent значение true
54 Записывает в bComponentShouldUpdatePhysicsVolume значение false
56 Записывает в MaxSimulationTimeStep значение 0.05f
57 Записывает в MaxSimulationIterations значение 4
58 Записывает в BounceAdditionalIterations значение 1
60 Записывает в bBounceAngleAffectsFriction значение false
61 Записывает в bIsSliding значение false
62 Записывает в PreviousHitTime значение 1.f
63 Записывает в PreviousHitNormal значение FVector::UpVector
```

<a id="sym-1321841"></a>

## UProjectileMovementComponent::PostLoad

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 66 · function

```
void UProjectileMovementComponent::PostLoad()
```

AST · строки 66–80

```
68 Вызывает Super::PostLoad()
70 Объявляет — const FPackageFileVersion LinkerUEVer = GetLinkerUEVersion();
72 Если (LinkerUEVer < VER_UE4_REFACTOR_PROJECTILE_MOVEMENT)
75   Записывает в Friction значение FMath::Clamp(1.f - Bounciness, 0.f, 1.f)
78   Записывает в bInitialVelocityInLocalSpace значение false
```

<a id="sym-1321842"></a>

## UProjectileMovementComponent::InitializeComponent

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 83 · function

```
void UProjectileMovementComponent::InitializeComponent()
```

AST · строки 83–123

```
85 Вызывает Super::InitializeComponent()
87 Если (Velocity.SizeSquared() > 0.f)
90   Если (InitialSpeed > 0.f)
92     Записывает в Velocity значение Velocity.GetSafeNormal() * InitialSpeed
95   Если (bInitialVelocityInLocalSpace)
97     Вызывает SetVelocityInLocalSpace(Velocity)
100   Если (bRotationFollowsVelocity)
102     Если (UpdatedComponent)
104       Объявляет — FRotator DesiredRotation = Velocity.Rotation();
105       Если (bRotationRemainsVertical)
107         Записывает в DesiredRotation.Pitch значение 0.0f
108         Записывает в DesiredRotation.Yaw значение FRotator::NormalizeAxis(DesiredRotation.Yaw)
109         Записывает в DesiredRotation.Roll значение 0.0f
112       Вызывает UpdatedComponent->SetWorldRotation(DesiredRotation)
116   Вызывает UpdateComponentVelocity()
118   Если (UpdatedPrimitive && UpdatedPrimitive->IsSimulatingPhysics())
120     Вызывает UpdatedPrimitive->SetPhysicsLinearVelocity(Velocity)
```

<a id="sym-1321843"></a>

## UProjectileMovementComponent::UpdateTickRegistration

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 126 · function

```
void UProjectileMovementComponent::UpdateTickRegistration()
```

AST · строки 126–139

```
128 Если (bAutoUpdateTickRegistration)
130   Если (!bInterpolationComplete)
132     Вызывает SetComponentTickEnabled(true)
134   Иначе
136     Вызывает Super::UpdateTickRegistration()
```

<a id="sym-1321844"></a>

## UProjectileMovementComponent::TickComponent

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 141 · function

```
void UProjectileMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 141–333

```
143 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_ProjectileMovementComponent_TickComponent )
144 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ProjectileMovement)
148 Объявляет — const bool bUseScopedInterpolatedMove = bInterpolationUseScopedMovement && bSimulationEnabled;
149 Объявляет — const FScopedMovementUpdate ScopedInterpolatedMove(GetInterpolatedComponent(), bUseScopedInterpolatedMove ? EScopedUpdate::DeferredUpdates : EScopedUpdate::ImmediateUpdates);
152 Если (!bInterpolationComplete)
154   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ProjectileMovementComponent_TickInterpolation)
155   Вызывает TickInterpolation(DeltaTime)
160 Записывает в PendingForceThisUpdate значение PendingForce
161 Вызывает ClearPendingForce()
164 Если (HasStoppedSimulation() || ShouldSkipUpdate(DeltaTime))
166   Завершает вызов без значения
169 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
171 Если (!IsValid(UpdatedComponent) || !bSimulationEnabled)
173   Завершает вызов без значения
176 Объявляет — AActor* ActorOwner = UpdatedComponent->GetOwner();
177 Если ( !ActorOwner || !CheckStillInWorld() )
179   Завершает вызов без значения
182 Если (UpdatedComponent->IsSimulatingPhysics())
184   Завершает вызов без значения
187 Объявляет — FVector::FReal VelocityTolerance = 0.0;
188 Выбор ветви — switch (ActorOwner->GetReplicatedMovement().VelocityQuantizationLevel)
190   Ветка EVectorQuantization::RoundWholeNumber
190     Записывает в VelocityTolerance значение 1.0
190     Выходит из ближайшего цикла или switch — break;
191   Ветка EVectorQuantization::RoundOneDecimal
191     Записывает в VelocityTolerance значение 0.1
191     Выходит из ближайшего цикла или switch — break;
192   Ветка EVectorQuantization::RoundTwoDecimals
192     Записывает в VelocityTolerance значение 0.01
192     Выходит из ближайшего цикла или switch — break;
193   Ветка default
193     Записывает в VelocityTolerance значение UE_KINDA_SMALL_NUMBER
193     Выходит из ближайшего цикла или switch — break;
196 Объявляет — float RemainingTime = DeltaTime;
197 Объявляет — int32 NumImpacts = 0;
198 Объявляет — int32 NumBounces = 0;
199 Объявляет — int32 LoopCount = 0;
200 Объявляет — int32 Iterations = 0;
201 Объявляет — FHitResult Hit(1.f);
203 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_ProjectileMovementComponent_PerformMovement )
204 Объявляет — const FScopedMovementUpdate ScopedProjectileUpdate(bSimulationUseScopedMovement ? UpdatedComponent : nullptr, EScopedUpdate::DeferredUpdates);
206 Цикл с условием — while (bSimulationEnabled && RemainingTime >= MIN_TICK_TIME && (Iterations < MaxSimulationIterations) && IsValid(ActorOwner) && !HasStoppedSimulation())
208   Операция — LoopCount++
209   Операция — Iterations++
212   Объявляет — const float InitialTimeRemaining = RemainingTime;
213   Объявляет — const float TimeTick = ShouldUseSubStepping() ? GetSimulationTimeStep(RemainingTime, Iterations) : RemainingTime;
214   Обновляет RemainingTime операцией -= с TimeTick
217   Вызывает UE_LOGF(LogProjectileMovement, Verbose, "Projectile %ls: (Role: %d, Iteration %d, step %.3f, [%.3f / %.3f] cur/total) sim (Pos %ls, Vel %ls)", *GetNameSafe(ActorOwner), (int32)ActorOwner->GetLocalRole(), LoopCount, TimeTick, FMath::Max(0.f, DeltaTime - InitialTimeRemaining), DeltaTime, *UpdatedComponent->GetComponentLocation().ToString(), *Velocity.ToString())
222   Записывает в Hit.Time значение 1.f
223   Объявляет — const FVector OldVelocity = Velocity;
224   Объявляет — const FVector MoveDelta = ComputeMoveDelta(OldVelocity, TimeTick);
225   Объявляет — FQuat NewRotation = (bRotationFollowsVelocity && !OldVelocity.IsNearlyZero(VelocityTolerance)) ? OldVelocity.ToOrientationQuat() : UpdatedComponent->GetComponentQuat();
227   Если (bRotationFollowsVelocity && bRotationRemainsVertical)
229     Объявляет — FRotator DesiredRotation = NewRotation.Rotator();
230     Записывает в DesiredRotation.Pitch значение 0.0f
231     Записывает в DesiredRotation.Yaw значение FRotator::NormalizeAxis(DesiredRotation.Yaw)
232     Записывает в DesiredRotation.Roll значение 0.0f
233     Записывает в NewRotation значение DesiredRotation.Quaternion()
237   Если (bShouldBounce)
240     Вызывает SafeMoveUpdatedComponent( MoveDelta, NewRotation, bSweepCollision, Hit )
242   Иначе
245     Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, MoveComponentFlags | MOVECOMP_NeverIgnoreBlockingOverlaps);
246     Вызывает MoveUpdatedComponent(MoveDelta, NewRotation, bSweepCollision, &Hit )
250   Если ( !IsValid(ActorOwner) || HasStoppedSimulation() )
252     Завершает вызов без значения
256   Если ( !Hit.bBlockingHit )
258     Записывает в PreviousHitTime значение 1.f
259     Записывает в bIsSliding значение false
262     Если (Velocity == OldVelocity)
264       Записывает в Velocity значение ComputeVelocity(Velocity, TimeTick)
268     Вызывает UE_LOGF(LogProjectileMovement, VeryVerbose, "Projectile %ls: (Role: %d, Iteration %d, step %.3f) no hit (Pos %ls, Vel %ls)", *GetNameSafe(ActorOwner), (int32)ActorOwner->GetLocalRole(), LoopCount, TimeTick, *UpdatedComponent->GetComponentLocation().ToString(), *Velocity.ToString())
271   Иначе
274     Если (Velocity == OldVelocity)
277       Записывает в Velocity значение (Hit.Time > UE_KINDA_SMALL_NUMBER) ? ComputeVelocity(OldVelocity, TimeTick * Hit.Time) : OldVelocity
281     Вызывает UE_CLOGF(UpdatedComponent != nullptr, LogProjectileMovement, VeryVerbose, "Projectile %ls: (Role: %d, Iteration %d, step %.3f) new hit at t=%.3f: (Pos %ls, Vel %ls)", *GetNameSafe(ActorOwner), (int32)ActorOwner->GetLocalRole(), LoopCount, TimeTick, Hit.Time, *UpdatedComponent->GetComponentLocation().ToString(), *Velocity.ToString())
285     Операция — NumImpacts++
286     Объявляет — float SubTickTimeRemaining = TimeTick * (1.f - Hit.Time);
287     Объявляет — const EHandleBlockingHitResult HandleBlockingResult = HandleBlockingHit(Hit, TimeTick, MoveDelta, SubTickTimeRemaining);
288     Если (HandleBlockingResult == EHandleBlockingHitResult::Abort || HasStoppedSimulation())
290       Выходит из ближайшего цикла или switch — break;
292     Иначе
292       Если (HandleBlockingResult == EHandleBlockingHitResult::Deflect)
294         Операция — NumBounces++
295         Вызывает HandleDeflection(Hit, OldVelocity, NumBounces, SubTickTimeRemaining)
296         Записывает в PreviousHitTime значение Hit.Time
297         Записывает в PreviousHitNormal значение ConstrainNormalToPlane(Hit.Normal)
299       Иначе
299         Если (HandleBlockingResult == EHandleBlockingHitResult::AdvanceNextSubstep)
302           Записывает в PreviousHitTime значение 1.f
304         Иначе
307           Вызывает checkNoEntry()
311     Вызывает UE_CLOGF(UpdatedComponent != nullptr, LogProjectileMovement, VeryVerbose, "Projectile %ls: (Role: %d, Iteration %d, step %.3f) deflect at t=%.3f: (Pos %ls, Vel %ls)", *GetNameSafe(ActorOwner), (int32)ActorOwner->GetLocalRole(), Iterations, TimeTick, Hit.Time, *UpdatedComponent->GetComponentLocation().ToString(), *Velocity.ToString())
315     Если (SubTickTimeRemaining >= MIN_TICK_TIME)
317       Обновляет RemainingTime операцией += с SubTickTimeRemaining
320       Если (NumImpacts <= BounceAdditionalIterations)
322         Операция — Iterations--
325         Вызывает UE_LOGF(LogProjectileMovement, Verbose, "Projectile %ls: (Role: %d, Iteration %d, step %.3f) allowing extra iteration after bounce %u (t=%.3f, adding %.3f secs)", *GetNameSafe(ActorOwner), (int32)ActorOwner->GetLocalRole(), LoopCount, TimeTick, NumBounces, Hit.Time, SubTickTimeRemaining)
332 Вызывает UpdateComponentVelocity()
```

<a id="sym-1321845"></a>

## UProjectileMovementComponent::HandleDeflection

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 336 · function

```
bool UProjectileMovementComponent::HandleDeflection(FHitResult & Hit,const FVector & OldVelocity,const uint32 NumBounces,float & SubTickTimeRemaining)
```

AST · строки 336–386

```
338 Объявляет — const FVector Normal = ConstrainNormalToPlane(Hit.Normal);
341 Объявляет — const bool bMultiHit = (PreviousHitTime < 1.f && Hit.Time <= UE_KINDA_SMALL_NUMBER);
344 Объявляет — const float DotTolerance = 0.01f;
345 Записывает в bIsSliding значение (bMultiHit && FVector::Coincident(PreviousHitNormal, Normal)) || ((Velocity.GetSafeNormal() | Normal) <= DotTolerance)
348 Если (bIsSliding)
350   Если (bMultiHit && (PreviousHitNormal | Normal) <= 0.f)
353     Объявляет — FVector NewDir = (Normal ^ PreviousHitNormal);
354     Записывает в NewDir значение NewDir.GetSafeNormal()
355     Записывает в Velocity значение Velocity.ProjectOnToNormal(NewDir)
356     Если ((OldVelocity | Velocity) < 0.f)
358       Обновляет Velocity операцией *= с -1.f
360     Записывает в Velocity значение ConstrainDirectionToPlane(Velocity)
362   Иначе
365     Записывает в Velocity значение ComputeSlideVector(Velocity, 1.f, Normal, Hit)
369   Если (IsVelocityUnderSimulationThreshold())
371     Вызывает StopSimulating(Hit)
372     Возвращает false
376   Если (SubTickTimeRemaining > UE_KINDA_SMALL_NUMBER)
378     Если (!HandleSliding(Hit, SubTickTimeRemaining))
380       Возвращает false
385 Возвращает true
```

<a id="sym-1321846"></a>

## UProjectileMovementComponent::HandleSliding

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 389 · function

```
bool UProjectileMovementComponent::HandleSliding(FHitResult & Hit,float & SubTickTimeRemaining)
```

AST · строки 389–447

```
391 Объявляет — FHitResult InitialHit(Hit);
392 Объявляет — const FVector OldHitNormal = ConstrainDirectionToPlane(Hit.Normal);
396 Вызывает SafeMoveUpdatedComponent(Velocity * SubTickTimeRemaining, UpdatedComponent->GetComponentQuat(), bSweepCollision, Hit)
398 Если (HasStoppedSimulation())
400   Возвращает false
404 Если (Hit.bBlockingHit)
406   Объявляет — const float TimeTick = SubTickTimeRemaining;
407   Записывает в SubTickTimeRemaining значение TimeTick * (1.f - Hit.Time)
409   Если (HandleBlockingHit(Hit, TimeTick, Velocity * TimeTick, SubTickTimeRemaining) == EHandleBlockingHitResult::Abort || HasStoppedSimulation())
412     Возвращает false
415 Иначе
418   Объявляет — const FVector PostTickVelocity = ComputeVelocity(Velocity, SubTickTimeRemaining);
421   Объявляет — const FVector Force = (PostTickVelocity - Velocity);
422   Объявляет — const float ForceDotN = (Force | OldHitNormal);
423   Если (ForceDotN < 0.f)
425     Объявляет — const FVector ProjectedForce = FVector::VectorPlaneProject(Force, OldHitNormal);
426     Объявляет — const FVector NewVelocity = Velocity + ProjectedForce;
428     Объявляет — const FVector FrictionForce = -NewVelocity.GetSafeNormal() * FMath::Min(-ForceDotN * Friction, NewVelocity.Size());
429     Записывает в Velocity значение ConstrainDirectionToPlane(NewVelocity + FrictionForce)
431   Иначе
433     Записывает в Velocity значение PostTickVelocity
437   Если (IsVelocityUnderSimulationThreshold())
439     Вызывает StopSimulating(InitialHit)
440     Возвращает false
443   Записывает в SubTickTimeRemaining значение 0.f
446 Возвращает true
```

<a id="sym-1321847"></a>

## UProjectileMovementComponent::SetVelocityInLocalSpace

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 450 · function

```
void UProjectileMovementComponent::SetVelocityInLocalSpace(FVector NewVelocity)
```

AST · строки 450–456

```
452 Если (UpdatedComponent)
454   Записывает в Velocity значение UpdatedComponent->GetComponentToWorld().TransformVectorNoScale(NewVelocity)
```

<a id="sym-1321848"></a>

## UProjectileMovementComponent::ComputeVelocity

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 459 · function

```
FVector UProjectileMovementComponent::ComputeVelocity(FVector InitialVelocity,float DeltaTime) const
```

AST · строки 459–466

```
462 Объявляет — const FVector Acceleration = ComputeAcceleration(InitialVelocity, DeltaTime);
463 Объявляет — FVector NewVelocity = InitialVelocity + (Acceleration * DeltaTime);
465 Возвращает LimitVelocity(NewVelocity)
```

<a id="sym-1321849"></a>

## UProjectileMovementComponent::LimitVelocity

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 469 · function

```
FVector UProjectileMovementComponent::LimitVelocity(FVector NewVelocity) const
```

AST · строки 469–478

```
471 Объявляет — const float CurrentMaxSpeed = GetMaxSpeed();
472 Если (CurrentMaxSpeed > 0.f)
474   Записывает в NewVelocity значение NewVelocity.GetClampedToMaxSize(CurrentMaxSpeed)
477 Возвращает ConstrainDirectionToPlane(NewVelocity)
```

<a id="sym-1321850"></a>

## UProjectileMovementComponent::ComputeMoveDelta

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 480 · function

```
FVector UProjectileMovementComponent::ComputeMoveDelta(const FVector & InVelocity,float DeltaTime) const
```

AST · строки 480–493

```
490 Объявляет — const FVector NewVelocity = ComputeVelocity(InVelocity, DeltaTime);
491 Объявляет — const FVector Delta = (InVelocity * DeltaTime) + (NewVelocity - InVelocity) * (0.5f * DeltaTime);
492 Возвращает Delta
```

<a id="sym-1321851"></a>

## UProjectileMovementComponent::ComputeAcceleration

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 495 · function

```
FVector UProjectileMovementComponent::ComputeAcceleration(const FVector & InVelocity,float DeltaTime) const
```

AST · строки 495–509

```
497 Объявляет — FVector Acceleration(FVector::ZeroVector);
499 Обновляет Acceleration.Z операцией += с GetGravityZ()
501 Обновляет Acceleration операцией += с PendingForceThisUpdate
503 Если (bIsHomingProjectile && HomingTargetComponent.IsValid())
505   Обновляет Acceleration операцией += с ComputeHomingAcceleration(InVelocity, DeltaTime)
508 Возвращает Acceleration
```

<a id="sym-1321852"></a>

## UProjectileMovementComponent::ComputeHomingAcceleration

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 512 · function

```
FVector UProjectileMovementComponent::ComputeHomingAcceleration(const FVector & InVelocity,float DeltaTime) const
```

AST · строки 512–516

```
514 Объявляет — FVector HomingAcceleration = ((HomingTargetComponent->GetComponentLocation() - UpdatedComponent->GetComponentLocation()).GetSafeNormal() * HomingAccelerationMagnitude);
515 Возвращает HomingAcceleration
```

<a id="sym-1321853"></a>

## UProjectileMovementComponent::AddForce

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 519 · function

```
void UProjectileMovementComponent::AddForce(FVector Force)
```

AST · строки 519–522

```
521 Обновляет PendingForce операцией += с Force
```

<a id="sym-1321854"></a>

## UProjectileMovementComponent::ClearPendingForce

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 524 · function

```
void UProjectileMovementComponent::ClearPendingForce(bool bClearImmediateForce)
```

AST · строки 524–531

```
526 Записывает в PendingForce значение FVector::ZeroVector
527 Если (bClearImmediateForce)
529   Записывает в PendingForceThisUpdate значение FVector::ZeroVector
```

<a id="sym-1321855"></a>

## UProjectileMovementComponent::GetGravityZ

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 533 · function

```
float UProjectileMovementComponent::GetGravityZ() const
```

AST · строки 533–537

```
536 Возвращает ShouldApplyGravity() ? Super::GetGravityZ() * ProjectileGravityScale : 0.f
```

<a id="sym-1321856"></a>

## UProjectileMovementComponent::StopSimulating

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 540 · function

```
void UProjectileMovementComponent::StopSimulating(const FHitResult & HitResult)
```

AST · строки 540–548

```
542 Записывает в Velocity значение FVector::ZeroVector
543 Записывает в PendingForce значение FVector::ZeroVector
544 Записывает в PendingForceThisUpdate значение FVector::ZeroVector
545 Вызывает UpdateComponentVelocity()
546 Вызывает SetUpdatedComponent(NULL)
547 Вызывает OnProjectileStop.Broadcast(HitResult)
```

<a id="sym-1321857"></a>

## UProjectileMovementComponent::HandleBlockingHit

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 551 · function

```
UProjectileMovementComponent::EHandleBlockingHitResult UProjectileMovementComponent::HandleBlockingHit(const FHitResult & Hit,float TimeTick,const FVector & MoveDelta,float & SubTickTimeRemaining)
```

AST · строки 551–574

```
553 Объявляет — AActor* ActorOwner = UpdatedComponent ? UpdatedComponent->GetOwner() : NULL;
554 Если (!CheckStillInWorld() || !IsValid(ActorOwner))
556   Возвращает EHandleBlockingHitResult::Abort
559 Вызывает HandleImpact(Hit, TimeTick, MoveDelta)
561 Если (!IsValid(ActorOwner) || HasStoppedSimulation())
563   Возвращает EHandleBlockingHitResult::Abort
566 Если (Hit.bStartPenetrating)
568   Вызывает UE_LOGF(LogProjectileMovement, Verbose, "Projectile %ls is stuck inside %ls.%ls with velocity %ls!", *GetNameSafe(ActorOwner), *Hit.HitObjectHandle.GetName(), *GetNameSafe(Hit.GetComponent()), *Velocity.ToString())
569   Возвращает EHandleBlockingHitResult::Abort
572 Записывает в SubTickTimeRemaining значение TimeTick * (1.f - Hit.Time)
573 Возвращает EHandleBlockingHitResult::Deflect
```

<a id="sym-1321858"></a>

## UProjectileMovementComponent::ComputeBounceResult

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 576 · function

```
FVector UProjectileMovementComponent::ComputeBounceResult(const FHitResult & Hit,float TimeSlice,const FVector & MoveDelta)
```

AST · строки 576–603

```
578 Объявляет — FVector TempVelocity = Velocity;
579 Объявляет — const FVector Normal = ConstrainNormalToPlane(Hit.Normal);
580 Объявляет — const float VDotNormal = (TempVelocity | Normal);
583 Если (VDotNormal <= 0.f)
586   Объявляет — const FVector ProjectedNormal = Normal * -VDotNormal;
589   Обновляет TempVelocity операцией += с ProjectedNormal
592   Объявляет — const float ScaledFriction = (bBounceAngleAffectsFriction || bIsSliding) ? FMath::Clamp(-VDotNormal / TempVelocity.Size(), MinFrictionFraction, 1.f) * Friction : Friction;
593   Обновляет TempVelocity операцией *= с FMath::Clamp(1.f - ScaledFriction, 0.f, 1.f)
596   Обновляет TempVelocity операцией += с (ProjectedNormal * FMath::Max(Bounciness, 0.f))
599   Записывает в TempVelocity значение LimitVelocity(TempVelocity)
602 Возвращает TempVelocity
```

<a id="sym-1321859"></a>

## UProjectileMovementComponent::HandleImpact

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 605 · function

```
void UProjectileMovementComponent::HandleImpact(const FHitResult & Hit,float TimeSlice,const FVector & MoveDelta)
```

AST · строки 605–634

```
607 Объявляет — bool bStopSimulating = false;
609 Если (bShouldBounce)
611   Объявляет — const FVector OldVelocity = Velocity;
612   Записывает в Velocity значение ComputeBounceResult(Hit, TimeSlice, MoveDelta)
615   Вызывает OnProjectileBounce.Broadcast(Hit, OldVelocity)
618   Записывает в Velocity значение LimitVelocity(Velocity)
619   Если (IsVelocityUnderSimulationThreshold())
621     Записывает в bStopSimulating значение true
624 Иначе
626   Записывает в bStopSimulating значение true
630 Если (bStopSimulating)
632   Вызывает StopSimulating(Hit)
```

<a id="sym-1321860"></a>

## UProjectileMovementComponent::CheckStillInWorld

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 636 · function

```
bool UProjectileMovementComponent::CheckStillInWorld()
```

AST · строки 636–684

```
638 Если ( !UpdatedComponent )
640   Возвращает false
643 Объявляет — const UWorld* MyWorld = GetWorld();
644 Если (!MyWorld)
646   Возвращает false
650 Объявляет — AWorldSettings* WorldSettings = MyWorld->GetWorldSettings( true );
651 Если (!WorldSettings->AreWorldBoundsChecksEnabled())
653   Возвращает true
655 Объявляет — AActor* ActorOwner = UpdatedComponent->GetOwner();
656 Если (!IsValid(ActorOwner))
658   Возвращает false
660 Если ( ActorOwner->GetActorLocation().Z < WorldSettings->KillZ )
662   Объявляет — UDamageType const* DmgType = WorldSettings->KillZDamageType ? WorldSettings->KillZDamageType->GetDefaultObject<UDamageType>() : GetDefault<UDamageType>();
663   Вызывает ActorOwner->FellOutOfWorld(*DmgType)
664   Возвращает false
667 Иначе
667   Если ( UpdatedComponent && UpdatedComponent->IsRegistered() )
669     Объявляет — const FBox& Box = UpdatedComponent->Bounds.GetBox();
670     Если ( Box.Min.X < -HALF_WORLD_MAX || Box.Max.X > HALF_WORLD_MAX || Box.Min.Y < -HALF_WORLD_MAX || Box.Max.Y > HALF_WORLD_MAX || Box.Min.Z < -HALF_WORLD_MAX || Box.Max.Z > HALF_WORLD_MAX )
674       Вызывает UE_LOGF(LogProjectileMovement, Warning, "%ls is outside the world bounds!", *ActorOwner->GetName())
675       Вызывает ActorOwner->OutsideWorldBounds()
677       Вызывает ActorOwner->SetActorEnableCollision(false)
678       Объявляет — FHitResult Hit(1.f);
679       Вызывает StopSimulating(Hit)
680       Возвращает false
683 Возвращает true
```

<a id="sym-1321861"></a>

## UProjectileMovementComponent::ShouldUseSubStepping

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 687 · function

```
bool UProjectileMovementComponent::ShouldUseSubStepping() const
```

AST · строки 687–690

```
689 Возвращает bForceSubStepping || (GetGravityZ() != 0.f) || (bIsHomingProjectile && HomingTargetComponent.IsValid())
```

<a id="sym-1321862"></a>

## UProjectileMovementComponent::GetSimulationTimeStep

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 693 · function

```
float UProjectileMovementComponent::GetSimulationTimeStep(float RemainingTime,int32 Iterations) const
```

AST · строки 693–725

```
695 Если (RemainingTime > MaxSimulationTimeStep)
697   Если (Iterations < MaxSimulationIterations)
700     Записывает в RemainingTime значение FMath::Min(MaxSimulationTimeStep, RemainingTime * 0.5f)
702   Иначе
706     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
707       Если (const UWorld* const World = GetWorld())
710         Если (World->DeltaTimeSeconds < 0.20f)
712           Объявляет — static uint32 s_WarningCount = 0;
713           Если ((s_WarningCount++ < 100) || (GFrameCounter & 15) == 0)
715             Вызывает UE_LOGF(LogProjectileMovement, Warning, "GetSimulationTimeStep() - Max iterations %d hit while remaining time %.6f > MaxSimulationTimeStep (%.3f) for '%ls'", MaxSimulationIterations, RemainingTime, MaxSimulationTimeStep, *GetPathNameSafe(UpdatedComponent))
724 Возвращает FMath::Max(MIN_TICK_TIME, RemainingTime)
```

<a id="sym-1321863"></a>

## UProjectileMovementComponent::SetInterpolatedComponent

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 727 · function

```
void UProjectileMovementComponent::SetInterpolatedComponent(USceneComponent * Component)
```

AST · строки 727–764

```
729 Если (Component == GetInterpolatedComponent())
731   Завершает вызов без значения
734 Если (Component)
736   Если (!ensureMsgf(Component != UpdatedComponent, TEXT("ProjectileMovement interpolated component should not be the same as the simulated component.")))
738     Завершает вызов без значения
741   Вызывает ResetInterpolation()
742   Записывает в InterpolatedComponentPtr значение Component
743   Записывает в InterpInitialLocationOffset значение Component->GetRelativeLocation()
744   Записывает в InterpInitialRotationOffset значение Component->GetRelativeRotation().Quaternion()
746   Записывает в bInterpolationComplete значение true
749   Записывает в ThrottleInterpolationFramesSinceInterp значение ThrottleInterpolationSkipFramesRecent > 0 ? FMath::RandRange(0, ThrottleInterpolationSkipFramesRecent) : 0
751 Иначе
753   Вызывает ResetInterpolation()
754   Записывает в InterpolatedComponentPtr значение nullptr
755   Записывает в InterpInitialLocationOffset значение FVector::ZeroVector
756   Записывает в InterpInitialRotationOffset значение FQuat::Identity
757   Записывает в bInterpolationComplete значение true
759   Если (bAutoUpdateTickRegistration && (UpdatedComponent == nullptr))
761     Вызывает UpdateTickRegistration()
```

<a id="sym-1321864"></a>

## UProjectileMovementComponent::GetInterpolatedComponent

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 766 · function

```
USceneComponent * UProjectileMovementComponent::GetInterpolatedComponent() const
```

Возвращает результат InterpolatedComponentPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает InterpolatedComponentPtr.Get()
```

<a id="sym-1321865"></a>

## UProjectileMovementComponent::MoveInterpolationTarget

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 771 · function

```
void UProjectileMovementComponent::MoveInterpolationTarget(const FVector & NewLocation,const FRotator & NewRotation)
```

AST · строки 771–833

```
773 Если (!UpdatedComponent)
775   Завершает вызов без значения
778 Объявляет — bool bHandledMovement = false;
779 Если (bInterpMovement)
781   Если (USceneComponent* InterpComponent = GetInterpolatedComponent())
784     Объявляет — const FRotator InterpRelativeRotation = InterpComponent->GetRelativeRotation();
785     Объявляет — FScopedPreventAttachedComponentMove ScopedChildNoMove(InterpComponent);
788     Объявляет — const FVector OldLocation = UpdatedComponent->GetComponentLocation();
789     Объявляет — const FVector NewToOldVector = (OldLocation - NewLocation);
790     Обновляет InterpLocationOffset операцией += с NewToOldVector
793     Если (NewToOldVector.SizeSquared() > FMath::Square(InterpLocationSnapToTargetDistance))
795       Записывает в InterpLocationOffset значение FVector::ZeroVector
797     Иначе
797       Если (InterpLocationOffset.SizeSquared() > FMath::Square(InterpLocationMaxLagDistance))
799         Записывает в InterpLocationOffset значение InterpLocationMaxLagDistance * InterpLocationOffset.GetSafeNormal()
803     Если (bInterpRotation)
805       Объявляет — const FQuat OldRotation = UpdatedComponent->GetComponentQuat();
806       Записывает в InterpRotationOffset значение (NewRotation.Quaternion().Inverse() * OldRotation) * InterpRotationOffset
808     Иначе
812       Вызывает InterpComponent->SetUsingAbsoluteRotation(false)
813       Вызывает InterpComponent->SetRelativeRotation_Direct(InterpRelativeRotation)
814       Записывает в InterpRotationOffset значение FQuat::Identity
818     Вызывает UpdatedComponent->SetRelativeLocationAndRotation(NewLocation, NewRotation)
819     Записывает в bHandledMovement значение true
820     Записывает в bInterpolationComplete значение false
822   Иначе
824     Вызывает ResetInterpolation()
825     Записывает в bInterpolationComplete значение true
829 Если (!bHandledMovement)
831   Вызывает UpdatedComponent->SetRelativeLocationAndRotation(NewLocation, NewRotation)
```

<a id="sym-1321866"></a>

## UProjectileMovementComponent::ResetInterpolation

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 835 · function

```
void UProjectileMovementComponent::ResetInterpolation()
```

AST · строки 835–848

```
837 Если (USceneComponent* InterpComponent = GetInterpolatedComponent())
840   Вызывает InterpComponent->SetRelativeLocationAndRotation(InterpInitialLocationOffset, InterpInitialRotationOffset)
843 Записывает в InterpLocationOffset значение FVector::ZeroVector
844 Записывает в InterpRotationOffset значение FQuat::Identity
845 Записывает в bInterpolationComplete значение true
847 Записывает в ThrottleInterpolationFramesSinceInterp значение 0
```

<a id="sym-1321867"></a>

## UProjectileMovementComponent::TickInterpolation

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 850 · function

```
void UProjectileMovementComponent::TickInterpolation(float DeltaTime)
```

AST · строки 850–931

```
852 Если (!bInterpolationComplete)
854   Если (bInterpMovement)
857     Объявляет — const float ActualInterpLocationTime = Velocity.IsZero() ? 0.5f * InterpLocationTime : InterpLocationTime;
858     Если (DeltaTime < ActualInterpLocationTime)
861       Записывает в InterpLocationOffset значение (InterpLocationOffset * (1.f - DeltaTime / ActualInterpLocationTime))
863     Иначе
865       Записывает в InterpLocationOffset значение FVector::ZeroVector
869     Если (DeltaTime < InterpRotationTime && bInterpRotation)
872       Записывает в InterpRotationOffset значение FQuat::FastLerp(InterpRotationOffset, FQuat::Identity, DeltaTime / InterpRotationTime).GetNormalized()
874     Иначе
876       Записывает в InterpRotationOffset значение FQuat::Identity
880     Если (InterpLocationOffset.IsNearlyZero(1e-2f) && InterpRotationOffset.Equals(FQuat::Identity, 1e-5f))
882       Записывает в InterpLocationOffset значение FVector::ZeroVector
883       Записывает в InterpRotationOffset значение FQuat::Identity
884       Записывает в bInterpolationComplete значение true
887     Если (USceneComponent* InterpComponent = GetInterpolatedComponent())
889       Объявляет — const bool bShouldThrottleNow = UpdateThrottleInterpolation(DeltaTime, InterpComponent);
890       Если (bShouldThrottleNow)
892         Вызывает UE_LOGF(LogProjectileMovementInterpolation, Verbose, "--- Skip  Interpolation (%d frames : %ls)", ThrottleInterpolationFramesSinceInterp, *GetPathNameSafe(InterpComponent))
895         Записывает в bInterpolationComplete значение false
897       Иначе
899         Записывает в ThrottleInterpolationFramesSinceInterp значение 0
900         Вызывает UE_LOGF(LogProjectileMovementInterpolation, Verbose, "+++ Apply Interpolation (%d frames : %ls)", ThrottleInterpolationFramesSinceInterp, *GetPathNameSafe(InterpComponent))
903         Если (UpdatedComponent)
905           Объявляет — const FVector NewRelTranslation = UpdatedComponent->GetComponentToWorld().InverseTransformVectorNoScale(InterpLocationOffset) + InterpInitialLocationOffset;
906           Если (bInterpRotation)
908             Объявляет — const FQuat NewRelRotation = InterpRotationOffset * InterpInitialRotationOffset;
909             Вызывает InterpComponent->SetRelativeLocationAndRotation(NewRelTranslation, NewRelRotation)
911           Иначе
913             Вызывает InterpComponent->SetRelativeLocation(NewRelTranslation)
919   Иначе
921     Вызывает ResetInterpolation()
922     Записывает в bInterpolationComplete значение true
926   Если (bInterpolationComplete && bAutoUpdateTickRegistration && (UpdatedComponent == nullptr))
928     Вызывает UpdateTickRegistration()
```

<a id="sym-1321868"></a>

## UProjectileMovementComponent::UpdateThrottleInterpolation

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 934 · function

```
bool UProjectileMovementComponent::UpdateThrottleInterpolation(float DeltaTime,USceneComponent * InterpComponent)
```

AST · строки 934–962

```
936 Объявляет — bool bIsThrottlingThisFrame = false;
938 Если (bThrottleInterpolation && bInterpMovement && InterpComponent)
940   Объявляет — const int32 ThrottleFrames = ComputeThrottleInterpolationMaxFrames(DeltaTime, InterpComponent);
941   Если (ThrottleFrames > 0)
943     Обновляет ThrottleInterpolationFramesSinceInterp операцией += с 1
944     Если (ThrottleInterpolationFramesSinceInterp <= ThrottleFrames)
946       Записывает в bIsThrottlingThisFrame значение true
952 Если (!bIsThrottlingThisFrame && ThrottleInterpolationFramesSinceInterp > 0)
955   Записывает в ThrottleInterpolationFramesSinceInterp значение 0
958   Вызывает ResetThrottleInterpolation(DeltaTime)
961 Возвращает bIsThrottlingThisFrame
```

<a id="sym-1321869"></a>

## UProjectileMovementComponent::ComputeThrottleInterpolationMaxFrames

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 964 · function

```
int32 UProjectileMovementComponent::ComputeThrottleInterpolationMaxFrames(float DeltaTime,USceneComponent * InterpComponent)
```

AST · строки 964–985

```
966 Объявляет — int32 ThrottleFrames = 0;
967 Если (AActor* ActorOwner = InterpComponent->GetOwner())
970   Если (!ActorOwner->WasRecentlyRendered(ThrottleInterpolationThresholdNotRenderedShortTime))
973     Если (!ActorOwner->WasRecentlyRendered(ThrottleInterpolationThresholdNotRenderedLongTime))
975       Записывает в ThrottleFrames значение ThrottleInterpolationSkipFramesNotRecent
977     Иначе
979       Записывает в ThrottleFrames значение ThrottleInterpolationSkipFramesRecent
984 Возвращает ThrottleFrames
```

<a id="sym-1321870"></a>

## UProjectileMovementComponent::ResetThrottleInterpolation

Source/Runtime/Engine/Private/Components/ProjectileMovementComponent.cpp, строка 987 · function

```
void UProjectileMovementComponent::ResetThrottleInterpolation(float DeltaTime)
```

Выполняет присваивание ThrottleInterpolationFramesSinceInterp из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 987–990

```
989 Записывает в ThrottleInterpolationFramesSinceInterp значение 0
```

<a id="sym-1321871"></a>

## GetRectLightBarnDoorMaxAngle

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 19 · function

```
float GetRectLightBarnDoorMaxAngle()
```

AST · строки 19–22

```
21 Возвращает 88.f
```

<a id="sym-1321872"></a>

## SolveQuadraticEq

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 24 · function

```
float SolveQuadraticEq(float A,float B,float C)
```

AST · строки 24–38

```
26 Объявляет — float Disc = B * B - 4.0f * C * A;
27 Если (Disc > UE_KINDA_SMALL_NUMBER)
29   Записывает в Disc значение FMath::Sqrt(Disc)
30   Объявляет — const float Denom = 1.0f / (2.0f * A);
31   Объявляет — float Root0 = (-B + Disc) * Denom;
32   Объявляет — float Root1 = (-B - Disc) * Denom;
34   Возвращает Root0
37 Возвращает -1
```

<a id="sym-1321873"></a>

## CalculateRectLightCullingBarnExtentAndDepth

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 40 · function

```
void CalculateRectLightCullingBarnExtentAndDepth(float Size,float Length,float AngleRad,float Radius,float & OutExtent,float & OutDepth)
```

AST · строки 40–71

```
42 Объявляет — float T = Size / 2.0f;
45 Объявляет — float A = Size;
46 Объявляет — float B = Length;
47 Объявляет — float C = FMath::Sqrt(A * A + B * B - 2 * A * B * FMath::Cos(AngleRad + UE_HALF_PI));
50 Объявляет — float AuxAngleRad = FMath::Asin(B * FMath::Sin(AngleRad + UE_HALF_PI) / C);
53 Объявляет — float M = FMath::Tan(AuxAngleRad);
54 Объявляет — float K = M * T;
57 Объявляет — float X = SolveQuadraticEq(M * M + 1, 2 * M * K, K * K - Radius * Radius);
58 Объявляет — float Y = M * X + K;
60 Если (FMath::Sqrt((X + T) * (X + T) + Y * Y) >= C)
62   Записывает в OutExtent значение X - T
63   Записывает в OutDepth значение Y
65 Иначе
68   Записывает в OutExtent значение FMath::Sin(AngleRad) * Length
69   Записывает в OutDepth значение FMath::Cos(AngleRad) * Length
```

<a id="sym-1321874"></a>

## CalculateRectLightBarnCorners

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 73 · function

```
void CalculateRectLightBarnCorners(float SourceWidth,float SourceHeight,float BarnExtent,float BarnDepth,TStaticArray<FVector,8> & OutCorners)
```

AST · строки 73–83

```
75 Записывает в OutCorners[0] значение FVector(0.0f, +0.5f * SourceWidth, +0.5f * SourceHeight)
76 Записывает в OutCorners[1] значение FVector(0.0f, +0.5f * SourceWidth, -0.5f * SourceHeight)
77 Записывает в OutCorners[2] значение FVector(BarnDepth, +0.5f * SourceWidth + BarnExtent, +0.5f * SourceHeight + BarnExtent)
78 Записывает в OutCorners[3] значение FVector(BarnDepth, +0.5f * SourceWidth + BarnExtent, -0.5f * SourceHeight - BarnExtent)
79 Записывает в OutCorners[4] значение FVector(0.0f, -0.5f * SourceWidth, +0.5f * SourceHeight)
80 Записывает в OutCorners[5] значение FVector(0.0f, -0.5f * SourceWidth, -0.5f * SourceHeight)
81 Записывает в OutCorners[6] значение FVector(BarnDepth, -0.5f * SourceWidth - BarnExtent, +0.5f * SourceHeight + BarnExtent)
82 Записывает в OutCorners[7] значение FVector(BarnDepth, -0.5f * SourceWidth - BarnExtent, -0.5f * SourceHeight - BarnExtent)
```

<a id="sym-1321875"></a>

## URectLightComponent::URectLightComponent

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 85 · function

```
URectLightComponent::URectLightComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 85–109

```
86 Инициализирует — : Super(ObjectInitializer)
88 Ветка препроцессора — #if WITH_EDITORONLY_DATA
89   Если (!IsRunningCommandlet())
91     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> StaticTexture(TEXT("/Engine/EditorResources/LightIcons/S_LightRect"));
92     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> DynamicTexture(TEXT("/Engine/EditorResources/LightIcons/S_LightRect"));
94     Записывает в StaticEditorTexture значение StaticTexture.Object
95     Записывает в StaticEditorTextureScale значение 0.5f
96     Записывает в DynamicEditorTexture значение DynamicTexture.Object
97     Записывает в DynamicEditorTextureScale значение 0.5f
101 Записывает в SourceWidth значение 64.0f
102 Записывает в SourceHeight значение 64.0f
103 Записывает в SourceTexture значение nullptr
104 Записывает в SourceTextureOffset значение FVector2f(0.0f, 0.0f)
105 Записывает в SourceTextureScale значение FVector2f(1.0f, 1.0f)
106 Записывает в BarnDoorAngle значение GetRectLightBarnDoorMaxAngle()
107 Записывает в BarnDoorLength значение 20.0f
108 Записывает в LightFunctionConeAngle значение 0.0f
```

<a id="sym-1321876"></a>

## URectLightComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 111 · function

```
FLightSceneProxy * URectLightComponent::CreateSceneProxy() const
```

AST · строки 111–118

```
113 Если (!IsPSOPrecaching())
115   Возвращает new FRectLightSceneProxy(this)
117 Возвращает nullptr
```

<a id="sym-1321877"></a>

## URectLightComponent::SetSourceTexture

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 120 · function

```
void URectLightComponent::SetSourceTexture(UTexture * NewValue)
```

AST с фрагментами · строки 120–138

```
122 Если (NewValue && NewValue->VirtualTextureStreaming)
126   Вызывает UE_LOGF(LogTemp, Warning, "RectLightComponent (%ls) doesn't support Virtual Textures (%ls).", *GetName(), *NewValue->GetName())
130 Если (AreDynamicDataChangesAllowed() && SourceTexture != NewValue)
133   Записывает в SourceTexture значение NewValue
136   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321878"></a>

## URectLightComponent::SetSourceWidth

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 140 · function

```
void URectLightComponent::SetSourceWidth(float NewValue)
```

AST · строки 140–148

```
142 Если (AreDynamicDataChangesAllowed() && SourceWidth != NewValue)
145   Записывает в SourceWidth значение NewValue
146   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321879"></a>

## URectLightComponent::SetSourceHeight

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 150 · function

```
void URectLightComponent::SetSourceHeight(float NewValue)
```

AST · строки 150–158

```
152 Если (AreDynamicDataChangesAllowed() && SourceHeight != NewValue)
155   Записывает в SourceHeight значение NewValue
156   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321880"></a>

## URectLightComponent::SetBarnDoorLength

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 160 · function

```
void URectLightComponent::SetBarnDoorLength(float NewValue)
```

AST · строки 160–168

```
162 Если (AreDynamicDataChangesAllowed() && BarnDoorLength != NewValue)
165   Записывает в BarnDoorLength значение FMath::Max(NewValue, 0.1f)
166   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321881"></a>

## URectLightComponent::SetBarnDoorAngle

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 170 · function

```
void URectLightComponent::SetBarnDoorAngle(float NewValue)
```

AST · строки 170–179

```
172 Если (AreDynamicDataChangesAllowed() && BarnDoorAngle != NewValue)
175   Объявляет — const float MaxAngle = GetRectLightBarnDoorMaxAngle();
176   Записывает в BarnDoorAngle значение FMath::Clamp(NewValue, 0.f, MaxAngle)
177   Вызывает MarkRenderStateDirty()
```

<a id="sym-1321882"></a>

## URectLightComponent::ComputeLightBrightness

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 181 · function

```
float URectLightComponent::ComputeLightBrightness() const
```

AST · строки 181–219

```
183 Объявляет — float LightBrightness = Super::ComputeLightBrightness();
185 Если (IntensityUnits == ELightUnits::Candelas)
187   Обновляет LightBrightness операцией *= с (100.f * 100.f)
189 Иначе
189   Если (IntensityUnits == ELightUnits::Nits)
191     Объявляет — const float AreaInCm2 = SourceWidth * SourceHeight;
192     Обновляет LightBrightness операцией *= с AreaInCm2
194   Иначе
194     Если (IntensityUnits == ELightUnits::Lumens)
196       Обновляет LightBrightness операцией *= с (100.f * 100.f / UE_PI)
198     Иначе
198       Если (IntensityUnits == ELightUnits::EV)
200         Если (bLightRequiresBrokenEVMath)
205           Обновляет LightBrightness операцией *= с EV100ToLuminance(LightBrightness) * (100.f * 100.f)
207         Иначе
210           Записывает в LightBrightness значение EV100ToLuminance(LightBrightness) * (100.f * 100.f)
213       Иначе
215         Обновляет LightBrightness операцией *= с 16
218 Возвращает LightBrightness
```

<a id="sym-1321883"></a>

## URectLightComponent::SetLightBrightness

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 222 · function

```
void URectLightComponent::SetLightBrightness(float InBrightness)
```

AST · строки 222–245

```
224 Если (IntensityUnits == ELightUnits::Candelas)
226   Вызывает Super::SetLightBrightness(InBrightness / (100.f * 100.f))
228 Иначе
228   Если (IntensityUnits == ELightUnits::Nits)
230     Объявляет — const float AreaInCm2 = SourceWidth * SourceHeight;
231     Вызывает Super::SetLightBrightness(InBrightness / AreaInCm2)
233   Иначе
233     Если (IntensityUnits == ELightUnits::Lumens)
235       Вызывает Super::SetLightBrightness(InBrightness / (100.f * 100.f / UE_PI))
237     Иначе
237       Если (IntensityUnits == ELightUnits::EV)
239         Вызывает Super::SetLightBrightness(LuminanceToEV100(InBrightness / (100.f * 100.f)))
241       Иначе
243         Вызывает Super::SetLightBrightness(InBrightness / 16)
```

<a id="sym-1321884"></a>

## URectLightComponent::CanEditChange

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 247 · function

```
bool URectLightComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 247–264

```
249 Если (InProperty)
251   Объявляет — FString PropertyName = InProperty->GetName();
253   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(URectLightComponent, LightFunctionConeAngle))
255     Если (Mobility == EComponentMobility::Static)
257       Возвращает false
259     Возвращает LightFunctionMaterial != NULL
263 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1321885"></a>

## URectLightComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 266 · function

```
void URectLightComponent::CheckForErrors()
```

AST · строки 266–271

```
268 Вызывает Super::CheckForErrors()
270 Вызывает ValidateTexture()
```

<a id="sym-1321886"></a>

## URectLightComponent::ValidateTexture

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 273 · function

```
void URectLightComponent::ValidateTexture() const
```

AST · строки 273–284

```
275 Если (SourceTexture && SourceTexture->VirtualTextureStreaming)
277   Объявляет — FFormatNamedArguments Arguments;
278   Вызывает Arguments.Add(TEXT("SourceTexture"), FText::FromString(SourceTexture->GetName()))
280   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("RectLight_VirtualTextureWarning", "Source Texture {SourceTexture} is a Virtual Texture.\n This is unsupported for Rect Lights and won't appear correctly in cooked builds."), Arguments)))
```

<a id="sym-1321887"></a>

## URectLightComponent::ShouldFilterSourceTexture

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 286 · function

```
bool URectLightComponent::ShouldFilterSourceTexture(const FAssetData & InAssetData) const
```

AST · строки 286–291

```
288 Объявляет — const FName VirtualTexturePropertyName("VirtualTextureStreaming");
289 Объявляет — const bool VirtualTextureStreaming = InAssetData.GetTagValueRef<bool>(VirtualTexturePropertyName);
290 Возвращает VirtualTextureStreaming != 0
```

<a id="sym-1321888"></a>

## URectLightComponent::GetLightType

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 297 · function

```
ELightComponentType URectLightComponent::GetLightType() const
```

AST · строки 297–300

```
299 Возвращает LightType_Rect
```

<a id="sym-1321889"></a>

## URectLightComponent::GetUniformPenumbraSize

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 302 · function

```
float URectLightComponent::GetUniformPenumbraSize() const
```

AST · строки 302–315

```
304 Если (LightmassSettings.bUseAreaShadowsForStationaryLight)
307   Возвращает 1.0f
309 Иначе
311   Объявляет — float SourceRadius = FMath::Sqrt( SourceWidth * SourceHeight );
313   Возвращает FMath::Clamp(SourceRadius == 0 ? .05f : SourceRadius * .005f, .0001f, 1.0f)
```

<a id="sym-1321890"></a>

## URectLightComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 317 · function

```
void URectLightComponent::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает Super::BeginDestroy()
```

<a id="sym-1321891"></a>

## URectLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 328 · function

```
void URectLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 328–334

```
330 Записывает в SourceWidth значение FMath::Max(1.0f, SourceWidth)
331 Записывает в SourceHeight значение FMath::Max(1.0f, SourceHeight)
333 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1321892"></a>

## URectLightComponent::Serialize

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 338 · function

```
void URectLightComponent::Serialize(FArchive & Ar)
```

AST · строки 338–358

```
340 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
342 Вызывает Super::Serialize(Ar)
344 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::RectLightFixedEVUnitConversion)
353   Если (IntensityUnits == ELightUnits::EV)
355     Записывает в bLightRequiresBrokenEVMath значение true
```

<a id="sym-1321893"></a>

## URectLightComponent::PostLoad

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 360 · function

```
void URectLightComponent::PostLoad()
```

AST · строки 360–367

```
362 Вызывает Super::PostLoad()
364 Ветка препроцессора — #if WITH_EDITOR
365   Вызывает ValidateTexture()
```

<a id="sym-1321894"></a>

## URectLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Private/Components/RectLightComponent.cpp, строка 369 · function

```
void URectLightComponent::BuildSceneProxyDesc(const URectLightComponent & InLightComponent,FRectLightSceneProxyDesc & OutProxyDesc)
```

AST · строки 369–381

```
371 Вызывает ULocalLightComponent::BuildSceneProxyDesc(InLightComponent, OutProxyDesc)
373 Записывает в OutProxyDesc.SourceWidth значение InLightComponent.SourceWidth
374 Записывает в OutProxyDesc.SourceHeight значение InLightComponent.SourceHeight
375 Записывает в OutProxyDesc.BarnDoorAngle значение InLightComponent.BarnDoorAngle
376 Записывает в OutProxyDesc.BarnDoorLength значение InLightComponent.BarnDoorLength
377 Записывает в OutProxyDesc.LightFunctionConeAngle значение InLightComponent.LightFunctionConeAngle
378 Записывает в OutProxyDesc.SourceTexture значение InLightComponent.SourceTexture
379 Записывает в OutProxyDesc.SourceTextureScale значение InLightComponent.SourceTextureScale
380 Записывает в OutProxyDesc.SourceTextureOffset значение InLightComponent.SourceTextureOffset
```

<a id="sym-1321895"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogReflectionCaptureComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1321896"></a>

## ReflectionCaptureRuntimeModeChanged

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 77 · function

```
void ReflectionCaptureRuntimeModeChanged(UReflectionCaptureComponent * Component)
```

AST · строки 77–94

```
80 Если (Component->IsA<UPlaneReflectionCaptureComponent>())
82   Завершает вызов без значения
85 Если (UWorld* World = Component->GetWorld())
87   Если (FSceneInterface* Scene = World->Scene)
89     Вызывает Scene->ReleaseReflectionCubemap(Component)
92 Вызывает Component->MarkRenderStateDirty()
93 Вызывает Component->MarkDirtyForRecaptureOrUpload()
```

<a id="sym-1321897"></a>

## __anone1bc517f0102

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 104 · function

```
__anone1bc517f0102(IConsoleVariable* )
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — []
106 Цикл — for (TObjectIterator<UReflectionCaptureComponent> It; It; ++It)
108   Вызывает ReflectionCaptureRuntimeModeChanged(*It)
```

<a id="sym-1321898"></a>

## SanitizeReflectionCaptureSize

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 113 · function

```
int32 SanitizeReflectionCaptureSize(int32 ReflectionCaptureSize)
```

AST · строки 113–119

```
115 Объявляет — const int32 MaxReflectionCaptureSize = GetMaxCubeTextureDimension();
116 Объявляет — const int32 MinReflectionCaptureSize = 1;
118 Возвращает FMath::Clamp(ReflectionCaptureSize, MinReflectionCaptureSize, MaxReflectionCaptureSize)
```

<a id="sym-1321899"></a>

## UReflectionCaptureComponent::GetReflectionCaptureSize

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 121 · function

```
int32 UReflectionCaptureComponent::GetReflectionCaptureSize()
```

AST · строки 121–124

```
123 Возвращает SanitizeReflectionCaptureSize(CVarReflectionCaptureSize.GetValueOnAnyThread())
```

<a id="sym-1321900"></a>

## UReflectionCaptureComponent::RefreshCapture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 126 · function

```
void UReflectionCaptureComponent::RefreshCapture(bool bFastRender,bool bSmoothBlend)
```

AST · строки 126–146

```
128 Если (!IsRuntimeCapture())
130   Вызывает UE_LOGF(LogReflectionCaptureComponent, Warning, "RefreshCapture called on '%ls' which is not a runtime capture (bRuntimeCapture=false). Refresh is a no-op for baked captures.", *GetPathName())
131   Завершает вызов без значения
134 Если (bSmoothBlend)
136   Объявляет — static const auto CVarSmoothBlendSlots = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ReflectionCapture.Runtime.SmoothBlendSlots"));
137   Если (!CVarSmoothBlendSlots || CVarSmoothBlendSlots->GetValueOnGameThread() == 0)
139     Вызывает UE_LOGF(LogReflectionCaptureComponent, Warning, "RefreshCapture(bSmoothBlend=true) on '%ls' will pop instead of cross-fading because r.ReflectionCapture.Runtime.SmoothBlendSlots is 0. Set it >0 (max %d) to enable smooth refresh blends.", *GetPathName(), 4)
143 Записывает в bRefreshRequested значение true
144 Записывает в bFastRenderRequested значение bFastRender
145 Записывает в bSmoothBlendRequested значение bSmoothBlend
```

<a id="sym-1321901"></a>

## UReflectionCaptureComponent::GetMapBuildData

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 148 · function

```
FReflectionCaptureMapBuildData * UReflectionCaptureComponent::GetMapBuildData() const
```

AST · строки 148–190

```
150 Объявляет — AActor* Owner = GetOwner();
152 Если (Owner)
154   Объявляет — ULevel* OwnerLevel = Owner->GetLevel();
156   Если (OwnerLevel && OwnerLevel->OwningWorld)
158     Объявляет — ULevel* ActiveLightingScenario = OwnerLevel->OwningWorld->GetActiveLightingScenario();
159     Объявляет — UMapBuildDataRegistry* MapBuildData = NULL;
161     Если (ActiveLightingScenario && ActiveLightingScenario->MapBuildData)
163       Записывает в MapBuildData значение ActiveLightingScenario->MapBuildData
165     Иначе
165       Если (OwnerLevel->MapBuildData)
167         Записывает в MapBuildData значение OwnerLevel->MapBuildData
169       Иначе
169         Если (OwnerLevel->OwningWorld->IsPartitionedWorld())
174           Записывает в MapBuildData значение OwnerLevel->OwningWorld->PersistentLevel->MapBuildData
177     Если (MapBuildData)
179       Объявляет — FReflectionCaptureMapBuildData* ReflectionBuildData = MapBuildData->GetReflectionCaptureBuildData(MapBuildDataId);
181       Если (ReflectionBuildData && (ReflectionBuildData->CubemapSize == UReflectionCaptureComponent::GetReflectionCaptureSize() || ReflectionBuildData->HasBeenUploadedFinal()))
183         Возвращает ReflectionBuildData
189 Возвращает NULL
```

<a id="sym-1321902"></a>

## UReflectionCaptureComponent::IsEncodedHDRCubemapTextureRequired

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 192 · function

```
bool UReflectionCaptureComponent::IsEncodedHDRCubemapTextureRequired(EShaderPlatform ShaderPlatform)
```

AST · строки 192–198

```
194 Объявляет — const bool bEncodedHDRCubemapTextureRequired = (GIsEditor || IsMobilePlatform(ShaderPlatform)) // mobile forward renderer or translucensy in mobile deferred need encoded reflection texture when clustered reflections disabled && !MobileForwardEnableClusteredReflections(ShaderPlatform);
197 Возвращает bEncodedHDRCubemapTextureRequired
```

<a id="sym-1321903"></a>

## UReflectionCaptureComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 200 · function

```
void UReflectionCaptureComponent::PropagateLightingScenarioChange()
```

AST · строки 200–216

```
202 Объявляет — const FSceneInterface* Scene = GetWorld()->Scene;
203 Объявляет — const EShaderPlatform ShaderPlatform = Scene ? Scene->GetShaderPlatform() : GMaxRHIShaderPlatform;
204 Объявляет — const bool bEncodedDataRequired = IsEncodedHDRCubemapTextureRequired(ShaderPlatform);
206 Если (bEncodedDataRequired && EncodedHDRCubemapTexture == nullptr)
208   Вызывает ReregisterComponent()
211 Если (!IsMobilePlatform(ShaderPlatform) || MobileForwardEnableClusteredReflections(ShaderPlatform))
214   Вызывает MarkDirtyForRecaptureOrUpload()
```

<a id="sym-1321904"></a>

## AReflectionCapture::AReflectionCapture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 218 · function

```
AReflectionCapture::AReflectionCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 218–280

```
219 Инициализирует — : Super(ObjectInitializer)
221 Записывает в CaptureComponent значение CreateDefaultSubobject<UReflectionCaptureComponent>(TEXT("NewReflectionComponent"))
223 Записывает в bCanBeInCluster значение true
225 Ветка препроцессора — #if WITH_EDITORONLY_DATA
226   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
227   Если (!IsRunningCommandlet() && (SpriteComponent != nullptr))
230     Операция — struct FConstructorStatics { FName NAME_ReflectionCapture; ConstructorHelpers::FObjectFinderOptional<UTexture2D> DecalTexture; FConstructorStatics() : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , DecalTexture(TEXT("/Engine/EditorResources/S_ReflActorIcon")) { } }
240     Объявляет — static FConstructorStatics ConstructorStatics;
242     Записывает в SpriteComponent->Sprite значение ConstructorStatics.DecalTexture.Get()
243     Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
244     Записывает в SpriteComponent->bHiddenInGame значение true
245     Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
246     Вызывает SpriteComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
247     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
250   Записывает в CaptureOffsetComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("CaptureOffset"))
251   Если (!IsRunningCommandlet() && (CaptureOffsetComponent != nullptr))
254     Операция — struct FConstructorStatics { FName NAME_ReflectionCapture; ConstructorHelpers::FObjectFinderOptional<UTexture2D> DecalTexture; FConstructorStatics() : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , DecalTexture(TEXT("/Engine/EditorResources/S_ReflActorIcon")) { } }
264     Объявляет — static FConstructorStatics ConstructorStatics;
266     Записывает в CaptureOffsetComponent->Sprite значение ConstructorStatics.DecalTexture.Get()
267     Вызывает CaptureOffsetComponent->SetRelativeScale3D_Direct(FVector(0.2f, 0.2f, 0.2f))
268     Записывает в CaptureOffsetComponent->bHiddenInGame значение true
269     Вызывает CaptureOffsetComponent->SetUsingAbsoluteScale(true)
270     Вызывает CaptureOffsetComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
271     Записывает в CaptureOffsetComponent->bIsScreenSizeScaled значение true
274   Если (CaptureComponent)
276     Записывает в CaptureComponent->CaptureOffsetComponent значение CaptureOffsetComponent
```

<a id="sym-1321905"></a>

## AReflectionCapture::AReflectionCapture::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 234 · function

```
AReflectionCapture::AReflectionCapture::FConstructorStatics::FConstructorStatics()
```

AST · строки 234–238

```
235 Инициализирует — : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , DecalTexture(TEXT("/Engine/EditorResources/S_ReflActorIcon"))
237 Пустое тело функции.
```

<a id="sym-1321906"></a>

## AReflectionCapture::AReflectionCapture::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 258 · function

```
AReflectionCapture::AReflectionCapture::FConstructorStatics::FConstructorStatics()
```

AST · строки 258–262

```
259 Инициализирует — : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , DecalTexture(TEXT("/Engine/EditorResources/S_ReflActorIcon"))
261 Пустое тело функции.
```

<a id="sym-1321907"></a>

## ASphereReflectionCapture::ASphereReflectionCapture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 282 · function

```
ASphereReflectionCapture::ASphereReflectionCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 282–311

```
283 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<USphereReflectionCaptureComponent>(TEXT("NewReflectionComponent")))
285 Объявляет — USphereReflectionCaptureComponent* SphereComponent = CastChecked<USphereReflectionCaptureComponent>(GetCaptureComponent());
286 Записывает в RootComponent значение SphereComponent
287 Ветка препроцессора — #if WITH_EDITORONLY_DATA
288   Если (GetSpriteComponent())
290     Вызывает GetSpriteComponent()->SetupAttachment(SphereComponent)
292   Если (GetCaptureOffsetComponent())
294     Вызывает GetCaptureOffsetComponent()->SetupAttachment(SphereComponent)
298 Объявляет — UDrawSphereComponent* DrawInfluenceRadius = CreateDefaultSubobject<UDrawSphereComponent>(TEXT("DrawRadius0"));
299 Вызывает DrawInfluenceRadius->SetupAttachment(GetCaptureComponent())
300 Записывает в DrawInfluenceRadius->bDrawOnlyIfSelected значение true
301 Записывает в DrawInfluenceRadius->bUseEditorCompositing значение true
302 Вызывает DrawInfluenceRadius->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
303 Записывает в SphereComponent->PreviewInfluenceRadius значение DrawInfluenceRadius
305 Записывает в DrawCaptureRadius значение CreateDefaultSubobject<UDrawSphereComponent>(TEXT("DrawRadius1"))
306 Вызывает DrawCaptureRadius->SetupAttachment(GetCaptureComponent())
307 Записывает в DrawCaptureRadius->bDrawOnlyIfSelected значение true
308 Записывает в DrawCaptureRadius->bUseEditorCompositing значение true
309 Вызывает DrawCaptureRadius->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
310 Записывает в DrawCaptureRadius->ShapeColor значение FColor(100, 90, 40)
```

<a id="sym-1321908"></a>

## ASphereReflectionCapture::EditorApplyScale

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 314 · function

```
void ASphereReflectionCapture::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 314–322

```
316 Объявляет — USphereReflectionCaptureComponent* SphereComponent = Cast<USphereReflectionCaptureComponent>(GetCaptureComponent());
317 Вызывает check(SphereComponent)
318 Объявляет — const FVector ModifiedScale = DeltaScale * ( AActor::bUsePercentageBasedScaling ? 5000.0f : 50.0f );
319 Вызывает FMath::ApplyScaleToFloat(SphereComponent->InfluenceRadius, ModifiedScale)
320 Вызывает GetCaptureComponent()->InvalidateLightingCache()
321 Вызывает PostEditChange()
```

<a id="sym-1321909"></a>

## APlaneReflectionCapture::EditorApplyScale

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 324 · function

```
void APlaneReflectionCapture::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 324–332

```
326 Объявляет — UPlaneReflectionCaptureComponent* PlaneComponent = Cast<UPlaneReflectionCaptureComponent>(GetCaptureComponent());
327 Вызывает check(PlaneComponent)
328 Объявляет — const FVector ModifiedScale = DeltaScale * ( AActor::bUsePercentageBasedScaling ? 5000.0f : 50.0f );
329 Вызывает FMath::ApplyScaleToFloat(PlaneComponent->InfluenceRadiusScale, ModifiedScale)
330 Вызывает GetCaptureComponent()->InvalidateLightingCache()
331 Вызывает PostEditChange()
```

<a id="sym-1321910"></a>

## ABoxReflectionCapture::ABoxReflectionCapture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 335 · function

```
ABoxReflectionCapture::ABoxReflectionCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 335–385

```
336 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UBoxReflectionCaptureComponent>(TEXT("NewReflectionComponent")))
338 Объявляет — UBoxReflectionCaptureComponent* BoxComponent = CastChecked<UBoxReflectionCaptureComponent>(GetCaptureComponent());
339 Вызывает BoxComponent->SetRelativeScale3D_Direct(FVector(1000, 1000, 400))
340 Записывает в RootComponent значение BoxComponent
341 Ветка препроцессора — #if WITH_EDITORONLY_DATA
342   Если (GetSpriteComponent())
344     Вызывает GetSpriteComponent()->SetupAttachment(BoxComponent)
348     Операция — struct FConstructorStatics { FName NAME_ReflectionCapture; ConstructorHelpers::FObjectFinderOptional<UTexture2D> Texture; FConstructorStatics() : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , Texture(TEXT("/Engine/EditorResources/S_BoxReflectionCapture")) { } }
358     Объявляет — static FConstructorStatics ConstructorStatics;
360     Записывает в GetSpriteComponent()->Sprite значение ConstructorStatics.Texture.Get()
363   Если (GetCaptureOffsetComponent())
365     Вызывает GetCaptureOffsetComponent()->SetupAttachment(BoxComponent)
369 Объявляет — UBoxComponent* DrawInfluenceBox = CreateDefaultSubobject<UBoxComponent>(TEXT("DrawBox0"));
370 Вызывает DrawInfluenceBox->SetupAttachment(GetCaptureComponent())
371 Записывает в DrawInfluenceBox->bDrawOnlyIfSelected значение true
372 Записывает в DrawInfluenceBox->bUseEditorCompositing значение true
373 Вызывает DrawInfluenceBox->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
374 Вызывает DrawInfluenceBox->InitBoxExtent(FVector(1, 1, 1))
375 Записывает в BoxComponent->PreviewInfluenceBox значение DrawInfluenceBox
377 Объявляет — UBoxComponent* DrawCaptureBox = CreateDefaultSubobject<UBoxComponent>(TEXT("DrawBox1"));
378 Вызывает DrawCaptureBox->SetupAttachment(GetCaptureComponent())
379 Записывает в DrawCaptureBox->bDrawOnlyIfSelected значение true
380 Записывает в DrawCaptureBox->bUseEditorCompositing значение true
381 Вызывает DrawCaptureBox->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
382 Записывает в DrawCaptureBox->ShapeColor значение FColor(100, 90, 40)
383 Вызывает DrawCaptureBox->InitBoxExtent(FVector(1, 1, 1))
384 Записывает в BoxComponent->PreviewCaptureBox значение DrawCaptureBox
```

<a id="sym-1321911"></a>

## ABoxReflectionCapture::ABoxReflectionCapture::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 352 · function

```
ABoxReflectionCapture::ABoxReflectionCapture::FConstructorStatics::FConstructorStatics()
```

AST · строки 352–356

```
353 Инициализирует — : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , Texture(TEXT("/Engine/EditorResources/S_BoxReflectionCapture"))
355 Пустое тело функции.
```

<a id="sym-1321912"></a>

## APlaneReflectionCapture::APlaneReflectionCapture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 387 · function

```
APlaneReflectionCapture::APlaneReflectionCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 387–419

```
388 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UPlaneReflectionCaptureComponent>(TEXT("NewReflectionComponent")))
390 Объявляет — UPlaneReflectionCaptureComponent* PlaneComponent = CastChecked<UPlaneReflectionCaptureComponent>(GetCaptureComponent());
391 Вызывает PlaneComponent->SetRelativeScale3D_Direct(FVector(1, 1000, 1000))
392 Записывает в RootComponent значение PlaneComponent
393 Ветка препроцессора — #if WITH_EDITORONLY_DATA
394   Если (GetSpriteComponent())
396     Вызывает GetSpriteComponent()->SetupAttachment(PlaneComponent)
398   Если (GetCaptureOffsetComponent())
400     Вызывает GetCaptureOffsetComponent()->SetupAttachment(PlaneComponent)
403 Объявляет — UDrawSphereComponent* DrawInfluenceRadius = CreateDefaultSubobject<UDrawSphereComponent>(TEXT("DrawRadius0"));
404 Вызывает DrawInfluenceRadius->SetupAttachment(GetCaptureComponent())
405 Записывает в DrawInfluenceRadius->bDrawOnlyIfSelected значение true
406 Вызывает DrawInfluenceRadius->SetUsingAbsoluteScale(true)
407 Записывает в DrawInfluenceRadius->bUseEditorCompositing значение true
408 Вызывает DrawInfluenceRadius->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
409 Записывает в PlaneComponent->PreviewInfluenceRadius значение DrawInfluenceRadius
411 Объявляет — UBoxComponent* DrawCaptureBox = CreateDefaultSubobject<UBoxComponent>(TEXT("DrawBox1"));
412 Вызывает DrawCaptureBox->SetupAttachment(GetCaptureComponent())
413 Записывает в DrawCaptureBox->bDrawOnlyIfSelected значение true
414 Записывает в DrawCaptureBox->bUseEditorCompositing значение true
415 Вызывает DrawCaptureBox->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
416 Записывает в DrawCaptureBox->ShapeColor значение FColor(100, 90, 40)
417 Вызывает DrawCaptureBox->InitBoxExtent(FVector(1, 1, 1))
418 Записывает в PlaneComponent->PreviewCaptureBox значение DrawCaptureBox
```

<a id="sym-1321913"></a>

## RGBMEncode

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 421 · function

```
FColor RGBMEncode(FLinearColor Color,float MaxValueRGBM)
```

AST · строки 421–449

```
423 Объявляет — FColor Encoded;
426 Записывает в Color.R значение FMath::Sqrt( Color.R )
427 Записывает в Color.G значение FMath::Sqrt( Color.G )
428 Записывает в Color.B значение FMath::Sqrt( Color.B )
431 Обновляет Color операцией /= с MaxValueRGBM
433 Объявляет — float MaxValue = FMath::Max( FMath::Max(Color.R, Color.G), FMath::Max(Color.B, UE_DELTA) );
435 Если ( MaxValue > 0.75f )
438   Объявляет — float Tonemapped = ( MaxValue - 0.75 * 0.75 ) / ( MaxValue - 0.5 );
439   Обновляет Color операцией *= с Tonemapped / MaxValue
440   Записывает в MaxValue значение Tonemapped
443 Записывает в Encoded.A значение FMath::Min( FMath::CeilToInt( MaxValue * 255.0f ), 255 )
444 Записывает в Encoded.R значение FMath::RoundToInt( ( Color.R * 255.0f / Encoded.A ) * 255.0f )
445 Записывает в Encoded.G значение FMath::RoundToInt( ( Color.G * 255.0f / Encoded.A ) * 255.0f )
446 Записывает в Encoded.B значение FMath::RoundToInt( ( Color.B * 255.0f / Encoded.A ) * 255.0f )
448 Возвращает Encoded
```

<a id="sym-1321914"></a>

## EdgeWalkSetup

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 543 · function

```
void EdgeWalkSetup(bool ReverseDirection,int32 Edge,int32 MipSize,int32 & EdgeStart,int32 & EdgeStep)
```

AST · строки 543–589

```
545 Если ( ReverseDirection )
547   Выбор ветви — switch( Edge )
549     Ветка EDGE_LEFT
550       Записывает в EdgeStart значение MipSize * (MipSize - 1)
551       Записывает в EdgeStep значение -MipSize
552       Выходит из ближайшего цикла или switch — break;
553     Ветка EDGE_RIGHT
554       Записывает в EdgeStart значение MipSize * (MipSize - 1) + (MipSize - 1)
555       Записывает в EdgeStep значение -MipSize
556       Выходит из ближайшего цикла или switch — break;
557     Ветка EDGE_TOP
558       Записывает в EdgeStart значение (MipSize - 1)
559       Записывает в EdgeStep значение -1
560       Выходит из ближайшего цикла или switch — break;
561     Ветка EDGE_BOTTOM
562       Записывает в EdgeStart значение MipSize * (MipSize - 1) + (MipSize - 1)
563       Записывает в EdgeStep значение -1
564       Выходит из ближайшего цикла или switch — break;
567 Иначе
569   Выбор ветви — switch( Edge )
571     Ветка EDGE_LEFT
572       Записывает в EdgeStart значение 0
573       Записывает в EdgeStep значение MipSize
574       Выходит из ближайшего цикла или switch — break;
575     Ветка EDGE_RIGHT
576       Записывает в EdgeStart значение (MipSize - 1)
577       Записывает в EdgeStep значение MipSize
578       Выходит из ближайшего цикла или switch — break;
579     Ветка EDGE_TOP
580       Записывает в EdgeStart значение 0
581       Записывает в EdgeStep значение 1
582       Выходит из ближайшего цикла или switch — break;
583     Ветка EDGE_BOTTOM
584       Записывает в EdgeStart значение MipSize * (MipSize - 1)
585       Записывает в EdgeStep значение 1
586       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1321915"></a>

## GenerateEncodedHDRData

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 591 · function

```
void GenerateEncodedHDRData(const TArray<uint8> & FullHDRData,int32 CubemapSize,TArray<uint8> & OutEncodedHDRData)
```

AST · строки 591–638

```
593 Вызывает check(FullHDRData.Num() > 0)
594 Объявляет — const int32 NumMips = FMath::CeilLogTwo(CubemapSize) + 1;
596 Объявляет — int32 SourceMipBaseIndex = 0;
597 Объявляет — int32 DestMipBaseIndex = 0;
599 Объявляет — int32 EncodedDataSize = FullHDRData.Num() * sizeof(FFloat3Packed) / sizeof(FFloat16Color);
601 Вызывает OutEncodedHDRData.Empty(EncodedDataSize)
602 Вызывает OutEncodedHDRData.AddZeroed(EncodedDataSize)
604 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; MipIndex++)
606   Объявляет — const int32 MipSize = 1 << (NumMips - MipIndex - 1);
607   Объявляет — const int32 SourceCubeFaceBytes = MipSize * MipSize * sizeof(FFloat16Color);
608   Объявляет — const int32 DestCubeFaceBytes = MipSize * MipSize * sizeof(FFloat3Packed);
610   Объявляет — const FFloat16Color* MipSrcData = (const FFloat16Color*)&FullHDRData[SourceMipBaseIndex];
611   Объявляет — FFloat3Packed* MipDstData = (FFloat3Packed*)&OutEncodedHDRData[DestMipBaseIndex];
614   Цикл — for (int32 CubeFace = 0; CubeFace < CubeFace_MAX; CubeFace++)
616     Объявляет — const int32 FaceSourceIndex = SourceMipBaseIndex + CubeFace * SourceCubeFaceBytes;
617     Объявляет — const int32 FaceDestIndex = DestMipBaseIndex + CubeFace * DestCubeFaceBytes;
618     Объявляет — const FFloat16Color* FaceSourceData = (const FFloat16Color*)&FullHDRData[FaceSourceIndex];
619     Объявляет — FFloat3Packed* FaceDestData = (FFloat3Packed*)&OutEncodedHDRData[FaceDestIndex];
624     Цикл — for (int32 y = 0; y < MipSize; y++)
626       Цикл — for (int32 x = 0; x < MipSize; x++)
628         Объявляет — int32 TexelIndex = x + y * MipSize;
629         Объявляет — const FLinearColor LinearColor = FLinearColor(FaceSourceData[TexelIndex]);
630         Записывает в FaceDestData[ TexelIndex ] значение FFloat3Packed(LinearColor)
635   Обновляет SourceMipBaseIndex операцией += с SourceCubeFaceBytes * CubeFace_MAX
636   Обновляет DestMipBaseIndex операцией += с DestCubeFaceBytes * CubeFace_MAX
```

<a id="sym-1321916"></a>

## FReflectionTextureCubeResource::FReflectionTextureCubeResource

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 648 · function

```
FReflectionTextureCubeResource::FReflectionTextureCubeResource()
```

AST · строки 648–652

```
648 Инициализирует — : Size(0), NumMips(0), Format(PF_Unknown)
652 Пустое тело функции.
```

<a id="sym-1321917"></a>

## FReflectionTextureCubeResource::SetupParameters

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 654 · function

```
void FReflectionTextureCubeResource::SetupParameters(int32 InSize,int32 InNumMips,EPixelFormat InFormat,TArray<uint8> && InSourceData)
```

AST · строки 654–660

```
656 Записывает в Size значение InSize
657 Записывает в NumMips значение InNumMips
658 Записывает в Format значение InFormat
659 Записывает в SourceData значение MoveTemp(InSourceData)
```

<a id="sym-1321918"></a>

## FReflectionTextureCubeResource::InitRHI

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 662 · function

```
void FReflectionTextureCubeResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 662–730

```
664 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::CreateCube(TEXT("ReflectionTextureCube"), Size, Format) .SetNumMips(NumMips) .SetFlags(ETextureCreateFlags::ShaderResource);
669 Записывает в TextureCubeRHI значение RHICmdList.CreateTexture(Desc)
670 Записывает в TextureRHI значение TextureCubeRHI
672 Если (SourceData.Num())
674   Объявляет — const int32 BlockBytes = GPixelFormats[Format].BlockBytes;
675   Объявляет — int32 MipBaseIndex = 0;
677   Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; MipIndex++)
679     Объявляет — const int32 MipSize = 1 << (NumMips - MipIndex - 1);
680     Объявляет — const int32 CubeFaceBytes = MipSize * MipSize * BlockBytes;
682     Объявляет — uint32 SrcPitch = MipSize * BlockBytes;
684     Цикл — for (int32 CubeFace = 0; CubeFace < CubeFace_MAX; CubeFace++)
686       Объявляет — uint32 DestPitch = 0;
687       Объявляет — uint8* DestBuffer = (uint8*)RHICmdList.GetAsImmediate().LockTextureCubeFace(TextureCubeRHI, CubeFace, 0, MipIndex, RLM_WriteOnly, DestPitch, false);
689       Объявляет — const int32 SourceIndex = MipBaseIndex + CubeFace * CubeFaceBytes;
690       Объявляет — const uint8* SourceBuffer = &SourceData[SourceIndex];
692       Если (SrcPitch == DestPitch)
694         Вызывает FMemory::Memcpy(DestBuffer, SourceBuffer, CubeFaceBytes)
696       Иначе
699         Объявляет — uint8* Src = (uint8*)SourceBuffer;
700         Объявляет — uint8* Dst = (uint8*)DestBuffer;
701         Цикл — for (int32 Row = 0; Row < MipSize; ++Row)
703           Вызывает FMemory::Memcpy(Dst, Src, SrcPitch)
704           Обновляет Src операцией += с SrcPitch
705           Обновляет Dst операцией += с DestPitch
707         Вызывает check((PTRINT(Src) - PTRINT(SourceBuffer)) == PTRINT(CubeFaceBytes))
710       Вызывает RHICmdList.GetAsImmediate().UnlockTextureCubeFace(TextureCubeRHI, CubeFace, 0, MipIndex, false)
713     Обновляет MipBaseIndex операцией += с CubeFaceBytes * CubeFace_MAX
716   Вызывает SourceData.Empty()
720 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer ( SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp );
727 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
729 Вызывает INC_MEMORY_STAT_BY(STAT_ReflectionCaptureTextureMemory, CalcTextureSize(Size, Size, Format, NumMips) * 6)
```

<a id="sym-1321919"></a>

## FReflectionTextureCubeResource::ReleaseRHI

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 732 · function

```
void FReflectionTextureCubeResource::ReleaseRHI()
```

AST · строки 732–737

```
734 Вызывает DEC_MEMORY_STAT_BY(STAT_ReflectionCaptureTextureMemory, CalcTextureSize(Size, Size, Format, NumMips) * 6)
735 Вызывает TextureCubeRHI.SafeRelease()
736 Вызывает FTexture::ReleaseRHI()
```

<a id="sym-1321920"></a>

## FReflectionTextureCubeResource::GetSizeX

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 739 · function

```
uint32 FReflectionTextureCubeResource::GetSizeX() const
```

AST · строки 739–742

```
741 Возвращает Size
```

<a id="sym-1321921"></a>

## FReflectionTextureCubeResource::GetSizeY

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 744 · function

```
uint32 FReflectionTextureCubeResource::GetSizeY() const
```

AST · строки 744–747

```
746 Возвращает Size
```

<a id="sym-1321922"></a>

## FReflectionTextureCubeResource::GetTextureRHI

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 749 · function

```
FRHITexture * FReflectionTextureCubeResource::GetTextureRHI()
```

AST · строки 749–752

```
751 Возвращает TextureCubeRHI
```

<a id="sym-1321923"></a>

## UReflectionCaptureComponent::UReflectionCaptureComponent

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 768 · function

```
UReflectionCaptureComponent::UReflectionCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 768–780

```
769 Инициализирует — : Super(ObjectInitializer)
771 Записывает в Brightness значение 1
773 Записывает в Mobility значение EComponentMobility::Static
774 Записывает в EncodedHDRCubemapTexture значение nullptr
775 Записывает в CachedAverageBrightness значение 1.0f
776 Записывает в bNeedsRecaptureOrUpload значение false
777 Записывает в bRuntimeCapture значение false
778 Записывает в RuntimeLastRenderedFrame значение 0
779 Записывает в RuntimeSkylightScale значение FLinearColor(0.1f, 0.1f, 0.1f)
```

<a id="sym-1321924"></a>

## UReflectionCaptureComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 782 · function

```
void UReflectionCaptureComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 782–798

```
784 Вызывает Super::CreateRenderState_Concurrent(Context)
786 Вызывает UpdatePreviewShape()
788 Если (ShouldComponentAddToScene() && ShouldRender())
792   Объявляет — const bool bRuntimeMode = CVarReflectionCaptureRuntime.GetValueOnGameThread() != 0;
793   Если (IsA<UPlaneReflectionCaptureComponent>() || (bRuntimeMode == IsRuntimeCapture()))
795     Вызывает GetWorld()->Scene->AddReflectionCapture(this)
```

<a id="sym-1321925"></a>

## UReflectionCaptureComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 800 · function

```
void UReflectionCaptureComponent::SendRenderTransform_Concurrent()
```

AST · строки 800–815

```
804 Если (!bNeedsRecaptureOrUpload)
806   Вызывает UpdatePreviewShape()
808   Если (ShouldComponentAddToScene() && ShouldRender())
810     Вызывает GetWorld()->Scene->UpdateReflectionCaptureTransform(this)
814 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1321926"></a>

## UReflectionCaptureComponent::SafeReleaseEncodedHDRCubemapTexture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 817 · function

```
void UReflectionCaptureComponent::SafeReleaseEncodedHDRCubemapTexture()
```

AST · строки 817–829

```
819 Если (EncodedHDRCubemapTexture)
821   Вызывает BeginReleaseResource(EncodedHDRCubemapTexture)
822   Вызывает ENQUEUE_RENDER_COMMAND(DeleteEncodedHDRCubemapTexture)( [ParamPointerToRelease = EncodedHDRCubemapTexture](FRHICommandListImmediate& RHICmdList) { delete ParamPointerToRelease; })
827   Записывает в EncodedHDRCubemapTexture значение nullptr
```

<a id="sym-1321927"></a>

## UReflectionCaptureComponent::SafeReleaseEncodedHDRCubemapTexture::__anone1bc517f0202

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 824 · function

```
UReflectionCaptureComponent::SafeReleaseEncodedHDRCubemapTexture::__anone1bc517f0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — [ParamPointerToRelease = EncodedHDRCubemapTexture]
825 Операция — delete ParamPointerToRelease
```

<a id="sym-1321928"></a>

## UReflectionCaptureComponent::ComputeCurrentRuntimeCaptureFade

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 831 · function

```
float UReflectionCaptureComponent::ComputeCurrentRuntimeCaptureFade(double Now,float Duration) const
```

AST · строки 831–848

```
833 Если (RuntimeFade.StartValue == RuntimeFade.TargetValue)
835   Возвращает RuntimeFade.TargetValue
837 Если (Duration <= 0.0f)
839   Возвращает RuntimeFade.TargetValue
841 Объявляет — const float Elapsed = static_cast<float>(Now - RuntimeFade.StartTime);
842 Объявляет — const float Delta = Elapsed / Duration;
843 Объявляет — const float Direction = (RuntimeFade.TargetValue >= RuntimeFade.StartValue) ? 1.0f : -1.0f;
844 Объявляет — const float Value = RuntimeFade.StartValue + Direction * Delta;
845 Возвращает FMath::Clamp(Value, FMath::Min(RuntimeFade.StartValue, RuntimeFade.TargetValue), FMath::Max(RuntimeFade.StartValue, RuntimeFade.TargetValue))
```

<a id="sym-1321929"></a>

## UReflectionCaptureComponent::RuntimeCaptureFadeIn

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 850 · function

```
void UReflectionCaptureComponent::RuntimeCaptureFadeIn(double Now,float FromValue,TArray<FRuntimeFadeEntry> & FadeEntries)
```

AST · строки 850–856

```
852 Записывает в RuntimeFade.StartValue значение FromValue
853 Записывает в RuntimeFade.TargetValue значение 1.0f
854 Записывает в RuntimeFade.StartTime значение Now
855 Вызывает FadeEntries.Add({ RuntimeFade, this })
```

<a id="sym-1321930"></a>

## UReflectionCaptureComponent::RuntimeCaptureFadeOut

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 858 · function

```
void UReflectionCaptureComponent::RuntimeCaptureFadeOut(double Now,float FromValue,TArray<FRuntimeFadeEntry> & FadeEntries)
```

AST · строки 858–864

```
860 Записывает в RuntimeFade.StartValue значение FromValue
861 Записывает в RuntimeFade.TargetValue значение 0.0f
862 Записывает в RuntimeFade.StartTime значение Now
863 Вызывает FadeEntries.Add({ RuntimeFade, this })
```

<a id="sym-1321931"></a>

## UReflectionCaptureComponent::RuntimeCaptureFadeSet

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 867 · function

```
void UReflectionCaptureComponent::RuntimeCaptureFadeSet(float Value,TArray<FRuntimeFadeEntry> & FadeEntries)
```

AST · строки 867–873

```
869 Записывает в RuntimeFade.StartValue значение Value
870 Записывает в RuntimeFade.TargetValue значение Value
871 Записывает в RuntimeFade.StartTime значение 0.0
872 Вызывает FadeEntries.Add({ RuntimeFade, this })
```

<a id="sym-1321932"></a>

## UReflectionCaptureComponent::AllocateEncodedHDRCubemapTexture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 875 · function

```
void UReflectionCaptureComponent::AllocateEncodedHDRCubemapTexture(FStaticShaderPlatform ShaderPlatform)
```

AST · строки 875–917

```
877 Вызывает check(IsEncodedHDRCubemapTextureRequired(ShaderPlatform))
879 Объявляет — FReflectionCaptureMapBuildData* MapBuildData = GetMapBuildData();
881 Если (MapBuildData && MapBuildData->CubemapSize > 0)
883   Если (!EncodedHDRCubemapTexture)
886     Вызывает check(!MapBuildData->HasBeenUploadedFinal())
888     Записывает в EncodedHDRCubemapTexture значение new FReflectionTextureCubeResource()
889     Объявляет — TArray<uint8> EncodedHDRCapturedData;
890     Объявляет — EPixelFormat EncodedHDRCubemapTextureFormat = PF_Unknown;
891     Если (IsMobileDeferredShadingEnabled(ShaderPlatform))
894       Записывает в EncodedHDRCapturedData значение MapBuildData->FullHDRCapturedData
895       Записывает в EncodedHDRCubemapTextureFormat значение PF_FloatRGBA
897     Иначе
899       Если (GIsEditor)
901         Записывает в EncodedHDRCapturedData значение MapBuildData->EncodedHDRCapturedData
903       Иначе
906         Вызывает Swap(EncodedHDRCapturedData, MapBuildData->EncodedHDRCapturedData)
908       Записывает в EncodedHDRCubemapTextureFormat значение PF_FloatR11G11B10
911     Вызывает EncodedHDRCubemapTexture->SetupParameters(MapBuildData->CubemapSize, FMath::CeilLogTwo(MapBuildData->CubemapSize) + 1, EncodedHDRCubemapTextureFormat, MoveTemp(EncodedHDRCapturedData))
912     Вызывает BeginInitResource(EncodedHDRCubemapTexture)
915   Записывает в CachedAverageBrightness значение MapBuildData->AverageBrightness
```

<a id="sym-1321933"></a>

## UReflectionCaptureComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 919 · function

```
void UReflectionCaptureComponent::DestroyRenderState_Concurrent()
```

AST · строки 919–923

```
921 Вызывает Super::DestroyRenderState_Concurrent()
922 Вызывает GetWorld()->Scene->RemoveReflectionCapture(this)
```

<a id="sym-1321934"></a>

## UReflectionCaptureComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 925 · function

```
void UReflectionCaptureComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

AST · строки 925–935

```
928 Вызывает Modify(true)
930 Вызывает Super::InvalidateLightingCacheDetailed(bInvalidateBuildEnqueuedLighting, bTranslationOnly)
932 Записывает в MapBuildDataId значение FGuid::NewGuid()
934 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321935"></a>

## UReflectionCaptureComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 937 · function

```
void UReflectionCaptureComponent::PostInitProperties()
```

AST · строки 937–956

```
939 Вызывает Super::PostInitProperties()
942 Если (!IsTemplate())
944   Вызывает FPlatformMisc::CreateGuid(MapBuildDataId)
946 Ветка препроцессора — #if WITH_EDITOR
947   Записывает в bMapBuildDataIdLoaded значение false
950 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
952   Объявляет — FScopeLock Lock(&ReflectionCapturesToUpdateForLoadLock);
953   Вызывает ReflectionCapturesToUpdateForLoad.AddUnique(this)
954   Записывает в bNeedsRecaptureOrUpload значение true
```

<a id="sym-1321936"></a>

## UReflectionCaptureComponent::SerializeLegacyData

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 958 · function

```
void UReflectionCaptureComponent::SerializeLegacyData(FArchive & Ar)
```

AST · строки 958–1043

```
960 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
961 Вызывает Ar.UsingCustomVersion(FReflectionCaptureObjectVersion::GUID)
962 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
964 Если (Ar.CustomVer(FReflectionCaptureObjectVersion::GUID) < FReflectionCaptureObjectVersion::MoveReflectionCaptureDataToMapBuildData)
966   Если (Ar.UEVer() >= VER_UE4_REFLECTION_CAPTURE_COOKING)
968     Объявляет — bool bLegacy = false;
969     Операция — Ar << bLegacy
972   Если (Ar.UEVer() >= VER_UE4_REFLECTION_DATA_IN_PACKAGES)
974     Объявляет — FGuid SavedVersion;
975     Операция — Ar << SavedVersion
977     Объявляет — float AverageBrightness = 1.0f;
979     Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::ReflectionCapturesStoreAverageBrightness)
981       Операция — Ar << AverageBrightness
984     Объявляет — int32 EndOffset = 0;
985     Операция — Ar << EndOffset
987     Объявляет — FGuid LegacyReflectionCaptureVer(0x0c669396, 0x9cb849ae, 0x9f4120ff, 0x5812f4d3);
989     Если (SavedVersion != LegacyReflectionCaptureVer)
993       Вызывает Ar.Seek(EndOffset)
995     Иначе
997       Объявляет — bool bValid = false;
998       Операция — Ar << bValid
1000       Если (bValid)
1002         Объявляет — FReflectionCaptureMapBuildData* LegacyMapBuildData = new FReflectionCaptureMapBuildData();
1004         Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::CustomReflectionCaptureResolutionSupport)
1006           Операция — Ar << LegacyMapBuildData->CubemapSize
1008         Иначе
1010           Записывает в LegacyMapBuildData->CubemapSize значение 128
1014         Объявляет — TArray<uint8> CompressedCapturedData;
1015         Операция — Ar << CompressedCapturedData
1017         Вызывает check(CompressedCapturedData.Num() > 0)
1018         Объявляет — FMemoryReader MemoryAr(CompressedCapturedData);
1020         Объявляет — int32 UncompressedSize;
1021         Операция — MemoryAr << UncompressedSize
1023         Объявляет — int32 CompressedSize;
1024         Операция — MemoryAr << CompressedSize
1026         Вызывает LegacyMapBuildData->FullHDRCapturedData.Empty(UncompressedSize)
1027         Вызывает LegacyMapBuildData->FullHDRCapturedData.AddUninitialized(UncompressedSize)
1029         Объявляет — const uint8* SourceData = &CompressedCapturedData[MemoryAr.Tell()];
1030         Вызывает verify(FCompression::UncompressMemory(NAME_Zlib, LegacyMapBuildData->FullHDRCapturedData.GetData(), UncompressedSize, SourceData, CompressedSize))
1033         Записывает в LegacyMapBuildData->AverageBrightness значение AverageBrightness
1035         Объявляет — FReflectionCaptureMapBuildLegacyData LegacyComponentData;
1036         Записывает в LegacyComponentData.Id значение MapBuildDataId
1037         Записывает в LegacyComponentData.MapBuildData значение LegacyMapBuildData
1038         Вызывает GReflectionCapturesWithLegacyBuildData.AddAnnotation(this, MoveTemp(LegacyComponentData))
```

<a id="sym-1321937"></a>

## UReflectionCaptureComponent::Serialize

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1045 · function

```
void UReflectionCaptureComponent::Serialize(FArchive & Ar)
```

AST · строки 1045–1069

```
1047 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UReflectionCaptureComponent::Serialize"), STAT_ReflectionCaptureComponent_Serialize, STATGROUP_LoadTime)
1049 Ветка препроцессора — #if WITH_EDITOR
1050   Объявляет — FGuid OldMapBuildDataId = MapBuildDataId;
1053 Вызывает Super::Serialize(Ar)
1055 Вызывает SerializeLegacyData(Ar)
1057 Ветка препроцессора — #if WITH_EDITOR
1059   Если (Ar.IsLoading())
1061     Записывает в bMapBuildDataIdLoaded значение OldMapBuildDataId != MapBuildDataId
1063   Иначе
1066     Вызывает UE_CLOGF(Ar.IsCooking() && !GetOutermost()->HasAnyPackageFlags(PKG_CompiledIn) && !bMapBuildDataIdLoaded, LogReflectionCaptureComponent, Warning, "%ls contains a legacy UReflectionCaptureComponent and is being non-deterministically cooked - please resave the asset and recook.", *GetOutermost()->GetName())
```

<a id="sym-1321938"></a>

## UReflectionCaptureComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1071 · function

```
FReflectionCaptureProxy * UReflectionCaptureComponent::CreateSceneProxy()
```

AST · строки 1071–1074

```
1073 Возвращает new FReflectionCaptureProxy(this)
```

<a id="sym-1321939"></a>

## UReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1076 · function

```
void UReflectionCaptureComponent::UpdatePreviewShape()
```

AST · строки 1076–1090

```
1078 Если (CaptureOffsetComponent)
1080   Вызывает CaptureOffsetComponent->SetRelativeLocation_Direct(CaptureOffset / GetComponentTransform().GetScale3D())
1081   Если (CaptureOffset.IsNearlyZero())
1083     Вызывает CaptureOffsetComponent->SetVisibility(false)
1085   Иначе
1087     Вызывает CaptureOffsetComponent->SetVisibility(true)
```

<a id="sym-1321940"></a>

## UReflectionCaptureComponent::CanEditChange

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1093 · function

```
bool UReflectionCaptureComponent::CanEditChange(const FProperty * Property) const
```

AST · строки 1093–1104

```
1095 Объявляет — bool bCanEditChange = Super::CanEditChange(Property);
1097 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, Cubemap) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, SourceCubemapAngle))
1100   Обновляет bCanEditChange операцией &= с ReflectionSourceType == EReflectionSourceType::SpecifiedCubemap
1103 Возвращает bCanEditChange
```

<a id="sym-1321941"></a>

## UReflectionCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1106 · function

```
void UReflectionCaptureComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1106–1121

```
1108 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, Cubemap) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, SourceCubemapAngle) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, ReflectionSourceType))
1112   Вызывает MarkDirtyForRecapture()
1115 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, bRuntimeCapture))
1117   Вызывает ReflectionCaptureRuntimeModeChanged(this)
1120 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1321942"></a>

## UReflectionCaptureComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1125 · function

```
void UReflectionCaptureComponent::BeginDestroy()
```

AST · строки 1125–1151

```
1128 Если (bNeedsRecaptureOrUpload)
1130   Объявляет — FScopeLock Lock(&ReflectionCapturesToUpdateForLoadLock);
1131   Вызывает ReflectionCapturesToUpdate.Remove(this)
1132   Вызывает ReflectionCapturesToUpdateForLoad.Remove(this)
1136 Цикл — for (TSet<FSceneInterface*>::TConstIterator SceneIt(GetRendererModule().GetAllocatedScenes()); SceneIt; ++SceneIt)
1138   Объявляет — FSceneInterface* Scene = *SceneIt;
1139   Вызывает Scene->ReleaseReflectionCubemap(this)
1142 Если (EncodedHDRCubemapTexture)
1144   Вызывает BeginReleaseResource(EncodedHDRCubemapTexture)
1148 Вызывает ReleaseResourcesFence.BeginFence()
1150 Вызывает Super::BeginDestroy()
```

<a id="sym-1321943"></a>

## UReflectionCaptureComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1153 · function

```
bool UReflectionCaptureComponent::IsReadyForFinishDestroy()
```

AST · строки 1153–1157

```
1156 Возвращает Super::IsReadyForFinishDestroy() && ReleaseResourcesFence.IsFenceComplete()
```

<a id="sym-1321944"></a>

## UReflectionCaptureComponent::FinishDestroy

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1159 · function

```
void UReflectionCaptureComponent::FinishDestroy()
```

AST · строки 1159–1168

```
1161 Если (EncodedHDRCubemapTexture)
1163   Операция — delete EncodedHDRCubemapTexture
1164   Записывает в EncodedHDRCubemapTexture значение nullptr
1167 Вызывает Super::FinishDestroy()
```

<a id="sym-1321945"></a>

## UReflectionCaptureComponent::MarkDirtyForRecaptureOrUpload

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1170 · function

```
void UReflectionCaptureComponent::MarkDirtyForRecaptureOrUpload()
```

AST · строки 1170–1177

```
1172 Если (GetVisibleFlag())
1174   Вызывает ReflectionCapturesToUpdate.AddUnique(this)
1175   Записывает в bNeedsRecaptureOrUpload значение true
```

<a id="sym-1321946"></a>

## UReflectionCaptureComponent::MarkDirtyForRecapture

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1179 · function

```
void UReflectionCaptureComponent::MarkDirtyForRecapture()
```

AST · строки 1179–1188

```
1181 Если (GetVisibleFlag())
1183   Вызывает MarkPackageDirty()
1184   Записывает в MapBuildDataId значение FGuid::NewGuid()
1185   Вызывает ReflectionCapturesToUpdate.AddUnique(this)
1186   Записывает в bNeedsRecaptureOrUpload значение true
```

<a id="sym-1321947"></a>

## UReflectionCaptureComponent::UpdateReflectionCaptureContents

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1190 · function

```
void UReflectionCaptureComponent::UpdateReflectionCaptureContents(UWorld * WorldToUpdate,const TCHAR * CaptureReason,bool bVerifyOnlyCapturing,bool bCapturingForMobile,bool bInsideTick)
```

AST с фрагментами · строки 1190–1299

```
1192 Если (WorldToUpdate && WorldToUpdate->Scene // Don't capture and read back capture contents if we are currently doing async shader compiling // This will keep the update requests in the queue until compiling finishes // Note: this will also prevent uploads of cubemaps from DDC, which is unintentional && (GShaderCompilingManager == NULL || !GShaderCompilingManager->IsCompiling()) #if WITH_EDITOR // Prevent any reflection capture if textures are still compiling && FTextureCompilingManager::Get().GetNumRemainingTextures() == 0 #endif )
1207   Объявляет — const bool bHasCapturesToUpdate = ReflectionCapturesToUpdate.Num() > 0;
1208   Объявляет — const bool bHasCapturesToLoad = ReflectionCapturesToUpdateForLoad.Num() > 0;
1209   Объявляет — const bool bAlwaysUpdatesCaptures = CVarReflectionCaptureUpdateEveryFrame.GetValueOnGameThread() != 0;
1210   Объявляет — const bool bNeedsAnyUpdate = bHasCapturesToUpdate || bHasCapturesToLoad || bAlwaysUpdatesCaptures;
1213   Объявляет — int32 ReflectionCaptureRuntime = CVarReflectionCaptureRuntime.GetValueOnGameThread();
1218   Объявляет — static int32 ReflectionCaptureRuntimeLast = 0;
1219   Объявляет — bool bPreviousFrameRuntimeCaptures = ReflectionCaptureRuntimeLast != 0;
1220   Если (bInsideTick)
1222     Записывает в ReflectionCaptureRuntimeLast значение ReflectionCaptureRuntime
1225   Если (!bNeedsAnyUpdate)
1227     Если ((ReflectionCaptureRuntime != 0 || bPreviousFrameRuntimeCaptures) && bInsideTick)
1229       Вызывает WorldToUpdate->Scene->AllocateReflectionCaptures({}, CaptureReason, bVerifyOnlyCapturing, bCapturingForMobile, bInsideTick)
1231     Завершает вызов без значения
1235   Вызывает WorldToUpdate->SendAllEndOfFrameUpdates()
1237   Объявляет — int32 UpdateEveryFrameMode = CVarReflectionCaptureUpdateEveryFrame.GetValueOnGameThread();
1238   Если (UpdateEveryFrameMode)
1240     Вызывает ForEachObjectOfClass(UReflectionCaptureComponent::StaticClass(), [WorldToUpdate, UpdateEveryFrameMode](UObject* ComponentObject) { if (ComponentObject->GetWorld() == WorldToUpdate) { if (UReflectionCaptureComponent* Component = CastChecked<UReflectionCaptureComponent>(ComponentObject)) { AActor* Owner = Component->GetOwner(); #if WITH_EDITOR // UpdateEveryFrameMode == 2 indicates only selected objects should be refreshed, mode 1 refreshes everything. if (Owner && Component->IsVisibleInEditor() && !Owner->IsHiddenEd() && (UpdateEveryFrameMode == 1 || Component->IsSelectedInEditor() || Owner->IsSelectedInEditor())) #endif { Component->MarkDirtyForRecapture(); // Continuously refresh reflection captures } } } }, /*bIncludeDerivedClasses=*/ true, RF_ClassDefaultObject, EInternalObjectFlags::Garbage)
1260   Объявляет — TArray<UReflectionCaptureComponent*> WorldCombinedCaptures;
1262   Цикл — for (int32 CaptureIndex = ReflectionCapturesToUpdate.Num() - 1; CaptureIndex >= 0; CaptureIndex--)
1264     Объявляет — UReflectionCaptureComponent* CaptureComponent = ReflectionCapturesToUpdate[CaptureIndex];
1266     Если (CaptureComponent->GetWorld() == WorldToUpdate)
1271       Если (CaptureComponent->SceneProxy)
1273         Вызывает WorldCombinedCaptures.Add(CaptureComponent)
1275       Вызывает ReflectionCapturesToUpdate.RemoveAt(CaptureIndex)
1279   Если (ReflectionCapturesToUpdateForLoad.Num() > 0)
1281     Объявляет — FScopeLock Lock(&ReflectionCapturesToUpdateForLoadLock);
1282     Цикл — for (int32 CaptureIndex = ReflectionCapturesToUpdateForLoad.Num() - 1; CaptureIndex >= 0; CaptureIndex--)
1284       Объявляет — UReflectionCaptureComponent* CaptureComponent = ReflectionCapturesToUpdateForLoad[CaptureIndex];
1286       Если (CaptureComponent->GetWorld() == WorldToUpdate)
1288         Если (CaptureComponent->SceneProxy)
1290           Вызывает WorldCombinedCaptures.Add(CaptureComponent)
1292         Вызывает ReflectionCapturesToUpdateForLoad.RemoveAt(CaptureIndex)
1297   Вызывает WorldToUpdate->Scene->AllocateReflectionCaptures(WorldCombinedCaptures, CaptureReason, bVerifyOnlyCapturing, bCapturingForMobile, bInsideTick)
```

<a id="sym-1321948"></a>

## UReflectionCaptureComponent::UpdateReflectionCaptureContents::__anone1bc517f0302

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1241 · function

```
UReflectionCaptureComponent::UpdateReflectionCaptureContents::__anone1bc517f0302(UObject* ComponentObject)
```

Лямбда AST с фрагментами · строки 1241–1257

```
1240 Захват лямбды — [WorldToUpdate, UpdateEveryFrameMode]
1242 Если (ComponentObject->GetWorld() == WorldToUpdate)
1244   Если (UReflectionCaptureComponent* Component = CastChecked<UReflectionCaptureComponent>(ComponentObject))
1246     Объявляет — AActor* Owner = Component->GetOwner();
1248     Ветка препроцессора — #if WITH_EDITOR
1250       Если (Owner && Component->IsVisibleInEditor() && !Owner->IsHiddenEd() && (UpdateEveryFrameMode == 1 || Component->IsSelectedInEditor() || Owner->IsSelectedInEditor()))
1250         Операция — 
1253     Вызывает Component->MarkDirtyForRecapture()
```

<a id="sym-1321949"></a>

## UReflectionCaptureComponent::HasReflectionCapturesToUpdate

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1301 · function

```
bool UReflectionCaptureComponent::HasReflectionCapturesToUpdate()
```

AST · строки 1301–1304

```
1303 Возвращает !ReflectionCapturesToUpdate.IsEmpty() || !ReflectionCapturesToUpdateForLoad.IsEmpty() || (CVarReflectionCaptureUpdateEveryFrame.GetValueOnGameThread() != 0)
```

<a id="sym-1321950"></a>

## UReflectionCaptureComponent::PreFeatureLevelChange

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1307 · function

```
void UReflectionCaptureComponent::PreFeatureLevelChange(ERHIFeatureLevel::Type PendingFeatureLevel)
```

AST · строки 1307–1315

```
1309 Если (SupportsTextureCubeArray(PendingFeatureLevel))
1311   Вызывает SafeReleaseEncodedHDRCubemapTexture()
1313   Вызывает MarkDirtyForRecaptureOrUpload()
```

<a id="sym-1321951"></a>

## USphereReflectionCaptureComponent::USphereReflectionCaptureComponent

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1318 · function

```
USphereReflectionCaptureComponent::USphereReflectionCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1318–1322

```
1319 Инициализирует — : Super(ObjectInitializer)
1321 Записывает в InfluenceRadius значение 3000
```

<a id="sym-1321952"></a>

## USphereReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1324 · function

```
void USphereReflectionCaptureComponent::UpdatePreviewShape()
```

AST · строки 1324–1332

```
1326 Если (PreviewInfluenceRadius)
1328   Вызывает PreviewInfluenceRadius->InitSphereRadius(InfluenceRadius)
1331 Вызывает Super::UpdatePreviewShape()
```

<a id="sym-1321953"></a>

## USphereReflectionCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1335 · function

```
void USphereReflectionCaptureComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1335–1345

```
1338 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1340 Если (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(USphereReflectionCaptureComponent, InfluenceRadius)))
1343   Вызывает InvalidateLightingCache()
```

<a id="sym-1321954"></a>

## UBoxReflectionCaptureComponent::UBoxReflectionCaptureComponent

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1348 · function

```
UBoxReflectionCaptureComponent::UBoxReflectionCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1348–1352

```
1349 Инициализирует — : Super(ObjectInitializer)
1351 Записывает в BoxTransitionDistance значение 100
```

<a id="sym-1321955"></a>

## UBoxReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1354 · function

```
void UBoxReflectionCaptureComponent::UpdatePreviewShape()
```

AST · строки 1354–1362

```
1356 Если (PreviewCaptureBox)
1358   Вызывает PreviewCaptureBox->InitBoxExtent(((GetComponentTransform().GetScale3D() - FVector(BoxTransitionDistance)) / GetComponentTransform().GetScale3D()).ComponentMax(FVector::ZeroVector))
1361 Вызывает Super::UpdatePreviewShape()
```

<a id="sym-1321956"></a>

## UBoxReflectionCaptureComponent::GetInfluenceBoundingRadius

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1364 · function

```
float UBoxReflectionCaptureComponent::GetInfluenceBoundingRadius() const
```

AST · строки 1364–1367

```
1366 Возвращает GetComponentTransform().GetScale3D().Size()
```

<a id="sym-1321957"></a>

## UBoxReflectionCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1370 · function

```
void UBoxReflectionCaptureComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1370–1379

```
1373 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1375 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UBoxReflectionCaptureComponent, BoxTransitionDistance))
1377   Вызывает InvalidateLightingCache()
```

<a id="sym-1321958"></a>

## UPlaneReflectionCaptureComponent::UPlaneReflectionCaptureComponent

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1382 · function

```
UPlaneReflectionCaptureComponent::UPlaneReflectionCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1382–1386

```
1383 Инициализирует — : Super(ObjectInitializer)
1385 Записывает в InfluenceRadiusScale значение 2
```

<a id="sym-1321959"></a>

## UPlaneReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1388 · function

```
void UPlaneReflectionCaptureComponent::UpdatePreviewShape()
```

AST · строки 1388–1396

```
1390 Если (PreviewInfluenceRadius)
1392   Вызывает PreviewInfluenceRadius->InitSphereRadius(GetInfluenceBoundingRadius())
1395 Вызывает Super::UpdatePreviewShape()
```

<a id="sym-1321960"></a>

## UPlaneReflectionCaptureComponent::GetInfluenceBoundingRadius

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1398 · function

```
float UPlaneReflectionCaptureComponent::GetInfluenceBoundingRadius() const
```

AST · строки 1398–1401

```
1400 Возвращает FVector2D(GetComponentTransform().GetScale3D().Y, GetComponentTransform().GetScale3D().Z).Size() * InfluenceRadiusScale
```

<a id="sym-1321961"></a>

## FReflectionCaptureProxy::FReflectionCaptureProxy

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1403 · function

```
FReflectionCaptureProxy::FReflectionCaptureProxy(const UReflectionCaptureComponent * InComponent)
```

AST · строки 1403–1449

```
1405 Записывает в PackedIndex значение INDEX_NONE
1406 Записывает в SortedCaptureIndex значение INDEX_NONE
1407 Записывает в CaptureOffset значение FVector3f(InComponent->CaptureOffset)
1409 Объявляет — const USphereReflectionCaptureComponent* SphereComponent = Cast<const USphereReflectionCaptureComponent>(InComponent);
1410 Объявляет — const UBoxReflectionCaptureComponent* BoxComponent = Cast<const UBoxReflectionCaptureComponent>(InComponent);
1411 Объявляет — const UPlaneReflectionCaptureComponent* PlaneComponent = Cast<const UPlaneReflectionCaptureComponent>(InComponent);
1414 Записывает в Shape значение EReflectionCaptureShape::Num
1415 Записывает в BoxTransitionDistance значение 0
1417 Если (SphereComponent)
1419   Записывает в Shape значение EReflectionCaptureShape::Sphere
1421 Иначе
1421   Если (BoxComponent)
1423     Записывает в Shape значение EReflectionCaptureShape::Box
1424     Записывает в BoxTransitionDistance значение BoxComponent->BoxTransitionDistance
1426   Иначе
1426     Если (PlaneComponent)
1428       Записывает в Shape значение EReflectionCaptureShape::Plane
1430     Иначе
1432       Вызывает check(0)
1436 Записывает в Component значение InComponent
1437 Объявляет — const FReflectionCaptureMapBuildData* MapBuildData = InComponent->GetMapBuildData();
1439 Записывает в EncodedHDRCubemap значение Component->EncodedHDRCubemapTexture
1440 Записывает в EncodedHDRAverageBrightness значение Component->CachedAverageBrightness
1441 Вызывает SetTransform(InComponent->GetComponentTransform().ToMatrixWithScale())
1442 Записывает в InfluenceRadius значение InComponent->GetInfluenceBoundingRadius()
1443 Записывает в Brightness значение InComponent->Brightness
1445 Объявляет — FString PathName = Component->GetPathName();
1446 Записывает в Guid значение FXxHash64::HashBuffer(*PathName, PathName.NumBytesWithoutNull())
1448 Записывает в bUsingPreviewCaptureData значение MapBuildData == NULL
```

<a id="sym-1321962"></a>

## FReflectionCaptureProxy::SetTransform

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1451 · function

```
void FReflectionCaptureProxy::SetTransform(const FMatrix & InTransform)
```

AST · строки 1451–1470

```
1453 Записывает в Position значение FDFVector3(InTransform.GetOrigin())
1455 Объявляет — const FMatrix44f LocalToRelativeWorld = FMatrix44f(InTransform.RemoveTranslation());
1456 Записывает в BoxTransform значение LocalToRelativeWorld.Inverse()
1458 Объявляет — FVector3f ForwardVector(1.0f,0.0f,0.0f);
1459 Объявляет — FVector3f RightVector(0.0f,-1.0f,0.0f);
1460 Объявляет — const FVector4f PlaneNormal = LocalToRelativeWorld.TransformVector(ForwardVector);
1463 Записывает в LocalReflectionPlane значение FPlane4f(FVector3f::ZeroVector, FVector3f(PlaneNormal).GetSafeNormal())
1464 Объявляет — const FVector3f ReflectionXAxis = LocalToRelativeWorld.TransformVector(RightVector);
1465 Объявляет — const FVector3f ScaleVector = LocalToRelativeWorld.GetScaleVector();
1466 Записывает в BoxScales значение ScaleVector
1468 Записывает в ReflectionXAxisAndYScale значение FVector4(FVector4f(ReflectionXAxis.GetSafeNormal() * ScaleVector.Y))
1469 Записывает в ReflectionXAxisAndYScale.W значение ScaleVector.Y / ScaleVector.Z
```

<a id="sym-1321963"></a>

## FReflectionCaptureProxy::UpdateMobileUniformBuffer

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1472 · function

```
void FReflectionCaptureProxy::UpdateMobileUniformBuffer()
```

AST · строки 1472–1475

```
1474 Вызывает UpdateMobileUniformBuffer(FRHICommandListImmediate::Get())
```

<a id="sym-1321964"></a>

## FReflectionCaptureProxy::UpdateMobileUniformBuffer

Source/Runtime/Engine/Private/Components/ReflectionCaptureComponent.cpp, строка 1477 · function

```
void FReflectionCaptureProxy::UpdateMobileUniformBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 1477–1502

```
1479 Объявляет — FTexture* CaptureTexture = GBlackTextureCube;
1480 Если (EncodedHDRCubemap)
1482   Вызывает check(EncodedHDRCubemap->IsInitialized())
1483   Записывает в CaptureTexture значение EncodedHDRCubemap
1486 Объявляет — FMobileReflectionCaptureShaderParameters Parameters;
1488 Записывает в Parameters.Params значение FVector4f(EncodedHDRAverageBrightness, 0.f, 0.0f, Brightness)
1489 Записывает в Parameters.Texture значение CaptureTexture->TextureRHI
1490 Записывает в Parameters.TextureSampler значение CaptureTexture->SamplerStateRHI
1491 Записывает в Parameters.TextureBlend значение Parameters.Texture
1492 Записывает в Parameters.TextureBlendSampler значение Parameters.TextureSampler
1494 Если (MobileUniformBuffer.GetReference())
1496   Вызывает MobileUniformBuffer.UpdateUniformBufferImmediate(RHICmdList, Parameters)
1498 Иначе
1500   Записывает в MobileUniformBuffer значение TUniformBufferRef<FMobileReflectionCaptureShaderParameters>::CreateUniformBufferImmediate(Parameters, UniformBuffer_MultiFrame)
```

<a id="sym-1321965"></a>

## URotatingMovementComponent::URotatingMovementComponent

Source/Runtime/Engine/Private/Components/RotatingMovementComponent.cpp, строка 7 · function

```
URotatingMovementComponent::URotatingMovementComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–17

```
8 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bAutoRegisterPhysicsVolumeUpdates значение false
13 Записывает в bComponentShouldUpdatePhysicsVolume значение false
15 Записывает в RotationRate.Yaw значение 180.0f
16 Записывает в bRotationInLocalSpace значение true
```

<a id="sym-1321966"></a>

## URotatingMovementComponent::TickComponent

Source/Runtime/Engine/Private/Components/RotatingMovementComponent.cpp, строка 20 · function

```
void URotatingMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 20–51

```
23 Если (ShouldSkipUpdate(DeltaTime))
25   Завершает вызов без значения
28 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
30 Если (!IsValid(UpdatedComponent))
32   Завершает вызов без значения
36 Объявляет — const FQuat OldRotation = UpdatedComponent->GetComponentQuat();
37 Объявляет — const FQuat DeltaRotation = (RotationRate * DeltaTime).Quaternion();
38 Объявляет — const FQuat NewRotation = bRotationInLocalSpace ? (OldRotation * DeltaRotation) : (DeltaRotation * OldRotation);
41 Объявляет — FVector DeltaLocation = FVector::ZeroVector;
42 Если (!PivotTranslation.IsZero())
44   Объявляет — const FVector OldPivot = OldRotation.RotateVector(PivotTranslation);
45   Объявляет — const FVector NewPivot = NewRotation.RotateVector(PivotTranslation);
46   Записывает в DeltaLocation значение (OldPivot - NewPivot)
49 Объявляет — const bool bEnableCollision = false;
50 Вызывает MoveUpdatedComponent(DeltaLocation, NewRotation, bEnableCollision)
```

<a id="sym-1321967"></a>

## __anon8dc0247c0102

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 36 · function

```
__anon8dc0247c0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1321968"></a>

## __anon8dc0247c0202

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 48 · function

```
__anon8dc0247c0202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1321969"></a>

## __anon8dc0247c0302

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 57 · function

```
__anon8dc0247c0302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1321970"></a>

## URuntimeVirtualTextureComponent::URuntimeVirtualTextureComponent

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 67 · function

```
URuntimeVirtualTextureComponent::URuntimeVirtualTextureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–73

```
68 Инициализирует — : Super(ObjectInitializer) , EnableInGamePerPlatform(true) , SceneProxy(nullptr)
72 Записывает в Mobility значение EComponentMobility::Stationary
```

<a id="sym-1321971"></a>

## URuntimeVirtualTextureComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 75 · function

```
void URuntimeVirtualTextureComponent::BeginDestroy()
```

AST · строки 75–83

```
77 Вызывает Super::BeginDestroy()
82 Вызывает DestroyFence.BeginFence()
```

<a id="sym-1321972"></a>

## URuntimeVirtualTextureComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 85 · function

```
bool URuntimeVirtualTextureComponent::IsReadyForFinishDestroy()
```

AST · строки 85–89

```
87 Объявляет — bool bResult = Super::IsReadyForFinishDestroy() && DestroyFence.IsFenceComplete();
88 Возвращает bResult
```

<a id="sym-1321973"></a>

## URuntimeVirtualTextureComponent::IsActiveInWorld

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 91 · function

```
bool URuntimeVirtualTextureComponent::IsActiveInWorld() const
```

AST · строки 91–98

```
93 Объявляет — UWorld* World = GetWorld();
94 Возвращает ((World != nullptr) && ((World->WorldType == EWorldType::Game) || (World->WorldType == EWorldType::Editor) || (World->WorldType == EWorldType::PIE)))
```

<a id="sym-1321974"></a>

## URuntimeVirtualTextureComponent::Serialize

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 100 · function

```
void URuntimeVirtualTextureComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 100–112

```
102 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
104 Вызывает Super::Serialize(Ar)
106 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AddedRuntimeVirtualTextureUseStreamingMipsInEditorMode)
108   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UseStreamingMipsInEditorMode = bUseStreamingMipsInEditor_DEPRECATED ? ERuntimeVirtualTextureUseStreamingMipsInEditorMode::Always : ERuntimeVirtualTextureUseStreamingMipsInEditorMode::Never;
110   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1321975"></a>

## URuntimeVirtualTextureComponent::OnRegister

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 116 · function

```
void URuntimeVirtualTextureComponent::OnRegister()
```

AST · строки 116–122

```
118 Вызывает Super::OnRegister()
121 Записывает в PieEndDelegateHandle значение FGameDelegates::Get().GetEndPlayMapDelegate().AddUObject(this, &URuntimeVirtualTextureComponent::MarkRenderStateDirty)
```

<a id="sym-1321976"></a>

## URuntimeVirtualTextureComponent::OnUnregister

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 124 · function

```
void URuntimeVirtualTextureComponent::OnUnregister()
```

AST · строки 124–130

```
126 Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().Remove(PieEndDelegateHandle)
127 Вызывает PieEndDelegateHandle.Reset()
129 Вызывает Super::OnUnregister()
```

<a id="sym-1321977"></a>

## URuntimeVirtualTextureComponent::SetVirtualTexture

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 134 · function

```
void URuntimeVirtualTextureComponent::SetVirtualTexture(URuntimeVirtualTexture * InVirtualTexture)
```

AST · строки 134–138

```
136 Записывает в VirtualTexture значение InVirtualTexture
137 Вызывает MarkRenderStateDirty()
```

<a id="sym-1321978"></a>

## URuntimeVirtualTextureComponent::GetHidePrimitiveSettings

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 140 · function

```
void URuntimeVirtualTextureComponent::GetHidePrimitiveSettings(bool & OutHidePrimitiveEditor,bool & OutHidePrimitiveGame) const
```

AST · строки 140–146

```
142 Записывает в OutHidePrimitiveEditor значение bHidePrimitives
143 Записывает в OutHidePrimitiveGame значение bHidePrimitives
145 Вызывает HidePrimitivesDelegate.Broadcast(OutHidePrimitiveEditor, OutHidePrimitiveGame)
```

<a id="sym-1321979"></a>

## URuntimeVirtualTextureComponent::ShouldCreateRenderState

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 148 · function

```
bool URuntimeVirtualTextureComponent::ShouldCreateRenderState() const
```

AST · строки 148–152

```
151 Возвращает Super::ShouldCreateRenderState() && IsActiveInWorld() && UseVirtualTexturing(GetScene()->GetShaderPlatform())
```

<a id="sym-1321980"></a>

## URuntimeVirtualTextureComponent::ApplyWorldOffset

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 154 · function

```
void URuntimeVirtualTextureComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 154–159

```
156 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
158 Вызывает MarkRenderTransformDirty()
```

<a id="sym-1321981"></a>

## URuntimeVirtualTextureComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 161 · function

```
void URuntimeVirtualTextureComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 161–170

```
163 Если (VirtualTexture != nullptr)
166   Вызывает GetScene()->AddRuntimeVirtualTexture(this)
169 Вызывает Super::CreateRenderState_Concurrent(Context)
```

<a id="sym-1321982"></a>

## URuntimeVirtualTextureComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 172 · function

```
void URuntimeVirtualTextureComponent::SendRenderTransform_Concurrent()
```

AST · строки 172–183

```
174 Если (IsRenderStateCreated())
179   Вызывает GetScene()->AddRuntimeVirtualTexture(this)
182 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1321983"></a>

## URuntimeVirtualTextureComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 185 · function

```
void URuntimeVirtualTextureComponent::DestroyRenderState_Concurrent()
```

AST · строки 185–191

```
188 Вызывает GetScene()->RemoveRuntimeVirtualTexture(this)
190 Вызывает Super::DestroyRenderState_Concurrent()
```

<a id="sym-1321984"></a>

## ConvertMaterialQualityEnum

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 193 · function

```
ERuntimeVirtualTextureMaterialQuality ConvertMaterialQualityEnum(EMaterialQualityLevel::Type InMaterialQualityLevel)
```

AST · строки 193–205

```
195 Выбор ветви — switch (InMaterialQualityLevel)
197   Ветка EMaterialQualityLevel::Low
197     Возвращает ERuntimeVirtualTextureMaterialQuality::Low
198   Ветка EMaterialQualityLevel::Medium
198     Возвращает ERuntimeVirtualTextureMaterialQuality::Medium
199   Ветка EMaterialQualityLevel::High
199     Возвращает ERuntimeVirtualTextureMaterialQuality::High
200   Ветка EMaterialQualityLevel::Epic
200     Возвращает ERuntimeVirtualTextureMaterialQuality::Epic
201   Ветка default
201     Вызывает check(0)
204 Возвращает ERuntimeVirtualTextureMaterialQuality::Low
```

<a id="sym-1321985"></a>

## URuntimeVirtualTextureComponent::IsEnabledInScene

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 207 · function

```
bool URuntimeVirtualTextureComponent::IsEnabledInScene() const
```

AST · строки 207–250

```
209 Объявляет — const EShaderPlatform ShaderPlatform = GetScene()->GetShaderPlatform();
210 Объявляет — const bool bUseNanite = UseNanite(ShaderPlatform);
211 Если (bEnableForNaniteOnly && !bUseNanite)
213   Возвращает false
216 Если (!RuntimeVirtualTexture::IsMaterialTypeSupported(VirtualTexture->GetMaterialType(), ShaderPlatform))
218   Возвращает false
221 Если (UWorld* World = GetWorld())
223   Если (World->WorldType == EWorldType::Game || World->WorldType == EWorldType::PIE)
225     Если (!EnableInGamePerPlatform.GetValue())
227       Возвращает false
230     Объявляет — const ERuntimeVirtualTextureMaterialQuality CurrentQuality = ConvertMaterialQualityEnum(GetCachedScalabilityCVars().MaterialQualityLevel);
232     Если (IsMobilePlatform(ShaderPlatform) && bUseMinMaterialQualityMobile)
234       Если (CurrentQuality < MinInGameMaterialQualityMobile)
236         Возвращает false
239     Иначе
239       Если (bUseMinMaterialQuality)
241         Если (CurrentQuality < MinInGameMaterialQuality)
243           Возвращает false
249 Возвращает true
```

<a id="sym-1321986"></a>

## URuntimeVirtualTextureComponent::Invalidate

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 252 · function

```
void URuntimeVirtualTextureComponent::Invalidate(FBoxSphereBounds const & InWorldBounds,EVTInvalidatePriority InvalidatePriority)
```

AST · строки 252–261

```
254 Если (GetScene() != nullptr)
256   Вызывает GetScene()->InvalidateRuntimeVirtualTexture(this, InWorldBounds, InvalidatePriority)
258   Вызывает UE_CVLOG_BOX(CVarVTVisLogManualInvalidations.GetValueOnGameThread(), this, LogVirtualTexturing, Log, InWorldBounds.GetBox(), (InvalidatePriority == EVTInvalidatePriority::High) ? FColor::Red : FColor::Green, TEXT("Invalidate RVT for %s(%s) %s"), *GetOwner()->GetActorNameOrLabel(), VirtualTexture ? *VirtualTexture->GetName() : TEXT_EMPTY, (InvalidatePriority == EVTInvalidatePriority::High) ? TEXT("(prioritized)"): TEXT_EMPTY)
```

<a id="sym-1321987"></a>

## URuntimeVirtualTextureComponent::RequestPreload

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 263 · function

```
void URuntimeVirtualTextureComponent::RequestPreload(FBoxSphereBounds const & InWorldBounds,int32 InLevel)
```

AST · строки 263–269

```
265 Если (GetScene() != nullptr)
267   Вызывает GetScene()->RequestPreloadRuntimeVirtualTexture(this, InWorldBounds, InLevel)
```

<a id="sym-1321988"></a>

## URuntimeVirtualTextureComponent::CalcBounds

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 271 · function

```
FBoxSphereBounds URuntimeVirtualTextureComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 271–274

```
273 Возвращает FBoxSphereBounds(FBox(FVector(0.f, 0.f, 0.f), FVector(1.f, 1.f, 1.f))).TransformBy(LocalToWorld)
```

<a id="sym-1321989"></a>

## URuntimeVirtualTextureComponent::SetBoundsAlignActor

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 277 · function

```
void URuntimeVirtualTextureComponent::SetBoundsAlignActor(AActor * InActor)
```

Выполняет присваивание BoundsAlignActor из InActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в BoundsAlignActor значение InActor
```

<a id="sym-1321990"></a>

## URuntimeVirtualTextureComponent::GetTexelSnapTransform

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 283 · function

```
FTransform URuntimeVirtualTextureComponent::GetTexelSnapTransform() const
```

AST · строки 283–292

```
285 Объявляет — FVector Offset(ForceInitToZero);
286 Если (bSnapBoundsToLandscape && VirtualTexture != nullptr)
288   Записывает в Offset значение GetRelativeScale3D() * -0.5f / VirtualTexture->GetSize()
289   Записывает в Offset.Z значение 0.f
291 Возвращает FTransform(Offset)
```

<a id="sym-1321991"></a>

## FPackedStreamingMipsSettings::RemoveDeprecated

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 312 · function

```
uint64 FPackedStreamingMipsSettings::RemoveDeprecated(uint64 InHash)
```

AST · строки 312–320

```
316 Объявляет — FPackedStreamingMipsSettings Settings;
317 Записывает в Settings.PackedValue значение InHash
318 Записывает в Settings.ContinuousUpdate_Deprecated значение 0
319 Возвращает Settings.PackedValue
```

<a id="sym-1321992"></a>

## URuntimeVirtualTextureComponent::CalculateStreamingTextureSettingsHash

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 323 · function

```
uint64 URuntimeVirtualTextureComponent::CalculateStreamingTextureSettingsHash() const
```

AST · строки 323–341

```
326 Вызывает check(VirtualTexture != nullptr)
328 Объявляет — FPackedStreamingMipsSettings Settings;
329 Записывает в Settings.PackedValue значение 0
330 Записывает в Settings.PackedSettingsVersion значение 2
331 Записывает в Settings.MaterialType значение (uint32)VirtualTexture->GetMaterialType()
332 Записывает в Settings.TileSize значение (uint32)VirtualTexture->GetTileSize()
333 Записывает в Settings.TileBorderSize значение (uint32)VirtualTexture->GetTileBorderSize()
334 Записывает в Settings.LODGroup значение (uint32)VirtualTexture->GetLODGroup()
335 Записывает в Settings.CompressTextures значение (uint32)VirtualTexture->GetCompressTextures()
336 Записывает в Settings.SinglePhysicalSpace значение (uint32)VirtualTexture->GetSinglePhysicalSpace()
337 Записывает в Settings.bUseLowQualityCompression значение (uint32)VirtualTexture->GetLQCompression()
338 Записывает в Settings.LossyCompressionAmount значение (uint32)GetLossyCompressionAmount()
340 Возвращает Settings.PackedValue
```

<a id="sym-1321993"></a>

## URuntimeVirtualTextureComponent::IsStreamingLowMips

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 343 · function

```
bool URuntimeVirtualTextureComponent::IsStreamingLowMips(EShadingPath ShadingPath) const
```

AST · строки 343–365

```
345 Ветка препроцессора — #if WITH_EDITOR
346   Если (GIsEditor)
348     Объявляет — const int32 ShowStreamingMipsInEditor = CVarVTStreamingMipsShowInEditor.GetValueOnAnyThread();
349     Если (ShowStreamingMipsInEditor == 0)
351       Возвращает false
353     Иначе
353       Если (ShowStreamingMipsInEditor == 1)
355         Объявляет — UWorld* World = GetWorld();
356         Если ((UseStreamingMipsInEditorMode == ERuntimeVirtualTextureUseStreamingMipsInEditorMode::Never) || ((UseStreamingMipsInEditorMode == ERuntimeVirtualTextureUseStreamingMipsInEditorMode::PIEOnly) && ((World == nullptr) || !World->IsPlayInEditor())))
359           Возвращает false
364 Возвращает VirtualTexture != nullptr && StreamingTexture != nullptr && StreamingTexture->GetVirtualTexture(ShadingPath) != nullptr && CVarVTStreamingMips.GetValueOnAnyThread()
```

<a id="sym-1321994"></a>

## URuntimeVirtualTextureComponent::IsStreamingLowMipsOnly

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 367 · function

```
bool URuntimeVirtualTextureComponent::IsStreamingLowMipsOnly()
```

AST · строки 367–370

```
369 Возвращает bUseStreamingMipsOnly || CVarVTStreamingMipsUseAlways.GetValueOnAnyThread()
```

<a id="sym-1321995"></a>

## IsCompatibleFormat

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 376 · function

```
bool IsCompatibleFormat(URuntimeVirtualTexture const & RuntimeVirtualTexture,UVirtualTexture2D const & StreamingVirtualTexture)
```

AST · строки 376–393

```
378 Если (FTexturePlatformData const* StreamingTextureData = StreamingVirtualTexture.GetPlatformData())
380   Если (FVirtualTextureBuiltData const* VTData = StreamingTextureData->VTData)
382     Цикл — for (int32 LayerIndex = 0; LayerIndex < RuntimeVirtualTexture.GetLayerCount(); ++LayerIndex)
384       Если (RuntimeVirtualTexture.GetLayerFormat(LayerIndex) != VTData->LayerTypes[LayerIndex])
386         Возвращает false
389     Возвращает true
392 Возвращает false
```

<a id="sym-1321996"></a>

## URuntimeVirtualTextureComponent::IsStreamingTextureInvalid

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 395 · function

```
bool URuntimeVirtualTextureComponent::IsStreamingTextureInvalid(EShadingPath ShadingPath) const
```

AST · строки 395–400

```
397 Объявляет — EStreamingTextureStatusFlags Status = GetStreamingTextureStatus(ShadingPath);
398 Возвращает EnumHasAllFlags(Status, EStreamingTextureStatusFlags::HasVirtualTexture | EStreamingTextureStatusFlags::HasStreamingTexture) && EnumHasAnyFlags(Status, EStreamingTextureStatusFlags::InvalidStreamingTexture | EStreamingTextureStatusFlags::NonMatchingStreamingTextureSettings)
```

<a id="sym-1321997"></a>

## URuntimeVirtualTextureComponent::GetStreamingTextureStatus

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 402 · function

```
URuntimeVirtualTextureComponent::EStreamingTextureStatusFlags URuntimeVirtualTextureComponent::GetStreamingTextureStatus(EShadingPath ShadingPath) const
```

AST · строки 402–431

```
404 Объявляет — EStreamingTextureStatusFlags Status = EStreamingTextureStatusFlags::None;
405 Если (VirtualTexture != nullptr)
407   Обновляет Status операцией |= с EStreamingTextureStatusFlags::HasVirtualTexture
409 Если (StreamingTexture != nullptr)
411   Обновляет Status операцией |= с EStreamingTextureStatusFlags::HasStreamingTexture
414 Если (EnumHasAllFlags(Status, EStreamingTextureStatusFlags::HasVirtualTexture | EStreamingTextureStatusFlags::HasStreamingTexture))
416   Объявляет — UVirtualTexture2D* BuiltTexture = ((ShadingPath == EShadingPath::Mobile) && StreamingTexture->bSeparateTextureForMobile) ? StreamingTexture->TextureMobile : StreamingTexture->Texture;
417   Если (BuiltTexture == nullptr)
419     Обновляет Status операцией |= с EStreamingTextureStatusFlags::InvalidStreamingTexture
421   Иначе
423     Объявляет — const uint64 StreamingMipsBuildHash = FPackedStreamingMipsSettings::RemoveDeprecated(StreamingTexture->BuildHash);
424     Если (StreamingMipsBuildHash != CalculateStreamingTextureSettingsHash() || !IsCompatibleFormat(*VirtualTexture, *BuiltTexture))
426       Обновляет Status операцией |= с EStreamingTextureStatusFlags::NonMatchingStreamingTextureSettings
430 Возвращает Status
```

<a id="sym-1321998"></a>

## URuntimeVirtualTextureComponent::GetPriority

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 433 · function

```
EVTProducerPriority URuntimeVirtualTextureComponent::GetPriority() const
```

AST · строки 433–436

```
435 Возвращает (VirtualTexture != nullptr) ? VirtualTexture->GetPriority() : EVTProducerPriority::Normal
```

<a id="sym-1321999"></a>

## URuntimeVirtualTextureComponent::GetCustomMaterialData

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 438 · function

```
FVector4f URuntimeVirtualTextureComponent::GetCustomMaterialData() const
```

AST · строки 438–441

```
440 Возвращает (VirtualTexture != nullptr) ? VirtualTexture->GetCustomMaterialData() : FVector4f::Zero()
```

<a id="sym-1322000"></a>

## URuntimeVirtualTextureComponent::IsStreamingTextureInvalid

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 445 · function

```
bool URuntimeVirtualTextureComponent::IsStreamingTextureInvalid() const
```

AST · строки 445–448

```
447 Возвращает IsStreamingTextureInvalid(EShadingPath::Mobile) || IsStreamingTextureInvalid(EShadingPath::Deferred)
```

