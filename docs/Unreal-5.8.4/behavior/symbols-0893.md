# Записи 892001–893000

[По модулям](README.md) · [Предыдущий том](symbols-0892.md) · [Следующий том](symbols-0894.md)

<a id="sym-892001"></a>

## FRemoteControlModule::GetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1543 · function

```
bool FRemoteControlModule::GetObjectProperties(const FRCObjectReference & ObjectAccess,IStructSerializerBackend & Backend)
```

AST · строки 1543–1602

```
1545 Если (ObjectAccess.IsValid() && ObjectAccess.Access == ERCAccess::READ_ACCESS)
1547   Объявляет — bool bCanSerialize = true;
1548   Объявляет — UObject* Object = ObjectAccess.Object.Get();
1549   Объявляет — UStruct* ContainerType = ObjectAccess.ContainerType.Get();
1551   Объявляет — FStructSerializerPolicies Policies;
1552   Если (ObjectAccess.Property.IsValid())
1554     Если (ObjectAccess.PropertyPathInfo.IsResolved())
1556       Записывает в Policies.MapSerialization значение EStructSerializerMapPolicies::Array
1557       Записывает в Policies.PropertyFilter значение [&ObjectAccess](const FProperty* CurrentProp, const FProperty* ParentProp) { return CurrentProp == ObjectAccess.Property || ParentProp != nullptr; }
1562     Иначе
1564       Записывает в bCanSerialize значение false
1567   Иначе
1569     Объявляет — bool bObjectInGame = !GIsEditor || Object->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
1570     Записывает в Policies.PropertyFilter значение [&ObjectAccess, bObjectInGame](const FProperty* CurrentProp, const FProperty* ParentProp) { FString ErrorText; const bool bIsPropertyAllowed = RemoteControlUtil::IsPropertyAllowed(CurrentProp, ObjectAccess.Access, ObjectAccess.Object.Get(), bObjectInGame, &ErrorText); if (bIsPropertyAllowed || ParentProp != nullptr) { return true; } IRemoteControlModule::BroadcastError(ErrorText + TEXT("\nAlso parent property is not valid.")); return false; }
1584   Если (bCanSerialize)
1587     Если (ObjectAccess.PropertyPathInfo.IsResolved())
1589       Объявляет — const FRCFieldPathSegment& LastSegment = ObjectAccess.PropertyPathInfo.GetFieldSegment(ObjectAccess.PropertyPathInfo.GetSegmentCount() - 1);
1590       Объявляет — int32 Index = LastSegment.ArrayIndex != INDEX_NONE ? LastSegment.ArrayIndex : LastSegment.ResolvedData.MapIndex;
1592       Вызывает FStructSerializer::SerializeElement(ObjectAccess.ContainerAdress, LastSegment.ResolvedData.Field, Index, Backend, Policies)
1594     Иначе
1596       Вызывает FStructSerializer::Serialize(ObjectAccess.ContainerAdress, *ObjectAccess.ContainerType, Backend, Policies)
1598     Возвращает true
1601 Возвращает false
```

<a id="sym-892002"></a>

## FRemoteControlModule::GetObjectProperties::__anon8ad487b90402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1558 · function

```
FRemoteControlModule::GetObjectProperties::__anon8ad487b90402(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 1558–1560

```
1557 Захват лямбды — [&ObjectAccess]
1559 Возвращает CurrentProp == ObjectAccess.Property || ParentProp != nullptr
```

<a id="sym-892003"></a>

## FRemoteControlModule::GetObjectProperties::__anon8ad487b90502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1571 · function

```
FRemoteControlModule::GetObjectProperties::__anon8ad487b90502(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 1571–1581

```
1570 Захват лямбды — [&ObjectAccess, bObjectInGame]
1572 Объявляет — FString ErrorText;
1573 Объявляет — const bool bIsPropertyAllowed = RemoteControlUtil::IsPropertyAllowed(CurrentProp, ObjectAccess.Access, ObjectAccess.Object.Get(), bObjectInGame, &ErrorText);
1574 Если (bIsPropertyAllowed || ParentProp != nullptr)
1576   Возвращает true
1579 Вызывает IRemoteControlModule::BroadcastError(ErrorText + TEXT("\nAlso parent property is not valid."))
1580 Возвращает false
```

<a id="sym-892004"></a>

## FRemoteControlModule::StartPropertyTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1605 · function

```
bool FRemoteControlModule::StartPropertyTransaction(FRCObjectReference & ObjectReference,const FText & InChangeDescription,bool & bOutGeneratedTransaction)
```

AST · строки 1605–1656

```
1607 Объявляет — const bool bUseOngoingChangeOptimization = CVarRemoteControlEnableOngoingChangeOptimization.GetValueOnAnyThread() == 1;
1608 Если (bUseOngoingChangeOptimization)
1610   Объявляет — const FString ObjectPath = ObjectReference.Object->GetPathName();
1613   Вызывает EndOngoingModificationIfMismatched(GetTypeHash(ObjectReference))
1616   Если (!ObjectReference.Object.IsValid())
1618     Записывает в ObjectReference.Object значение StaticFindObject(UObject::StaticClass(), nullptr, *ObjectPath)
1619     Если (ObjectReference.Object.IsValid() && ObjectReference.PropertyPathInfo.IsResolved())
1622       Если (ObjectReference.PropertyPathInfo.Resolve(ObjectReference.Object.Get()))
1624         Записывает в ObjectReference.ContainerAdress значение ObjectReference.PropertyPathInfo.GetResolvedData().ContainerAddress
1627     Иначе
1629       Возвращает false
1634 Записывает в bOutGeneratedTransaction значение ObjectReference.Access == ERCAccess::WRITE_TRANSACTION_ACCESS
1635 Объявляет — const bool bIsNewTransaction = bOutGeneratedTransaction && (!bUseOngoingChangeOptimization || !OngoingModification);
1637 Если (bIsNewTransaction && GEditor)
1639   Вызывает GEditor->BeginTransaction(InChangeDescription)
1641   Если (bUseOngoingChangeOptimization)
1644     Вызывает ObjectReference.Object->Modify()
1648 Если (!bOutGeneratedTransaction)
1650   Объявляет — FEditPropertyChain PreEditChain;
1651   Вызывает ObjectReference.PropertyPathInfo.ToEditPropertyChain(PreEditChain)
1652   Вызывает ObjectReference.Object->PreEditChange(PreEditChain)
1655 Возвращает true
```

<a id="sym-892005"></a>

## FRemoteControlModule::SnapshotOrEndTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1660 · function

```
void FRemoteControlModule::SnapshotOrEndTransaction(FRCObjectReference & ObjectReference,bool bGeneratedTransaction)
```

AST · строки 1660–1721

```
1662 Объявляет — const bool bUseOngoingChangeOptimization = CVarRemoteControlEnableOngoingChangeOptimization.GetValueOnAnyThread() == 1;
1663 Объявляет — const bool bHasOngoingTransaction = bUseOngoingChangeOptimization && OngoingModification && GetTypeHash(*OngoingModification) == GetTypeHash(ObjectReference) && OngoingModification->bHasStartedTransaction;
1666 Если (bHasOngoingTransaction || ObjectReference.Access == ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS)
1668   Вызывает SnapshotTransactionBuffer(ObjectReference.Object.Get())
1669   Объявляет — FPropertyChangedEvent PropertyEvent(ObjectReference.PropertyPathInfo.ToPropertyChangedEvent());
1670   Записывает в PropertyEvent.ChangeType значение EPropertyChangeType::Interactive
1671   Вызывает ObjectReference.Object->PostEditChangeProperty(PropertyEvent)
1673   Если (UActorComponent* Component = Cast<UActorComponent>(ObjectReference.Object.Get()))
1675     Вызывает Component->MarkRenderStateDirty()
1676     Вызывает Component->UpdateComponentToWorld()
1680 Если (bUseOngoingChangeOptimization)
1684   Если (OngoingModification && GetTypeHash(*OngoingModification) == GetTypeHash(ObjectReference))
1686     Записывает в OngoingModification->bWasTriggeredSinceLastPass значение true
1689     Если (ObjectReference.IsValid())
1691       Если (ObjectReference.Object->IsA<ULightComponent>())
1693         Объявляет — UClass* OwnerClass = ObjectReference.Property->GetOwnerClass();
1694         Если (OwnerClass && OwnerClass->IsChildOf(ULightComponentBase::StaticClass()))
1696           Объявляет — UWorld* World = ObjectReference.Object->GetWorld();
1697           Если (World && World->Scene)
1699             Вызывает World->Scene->UpdateLightColorAndBrightness(Cast<ULightComponent>(ObjectReference.Object.Get()))
1705   Иначе
1705     Если (ObjectReference.Access != ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS)
1707       Записывает в OngoingModification значение ObjectReference
1708       Записывает в OngoingModification->bHasStartedTransaction значение bGeneratedTransaction
1711 Иначе
1713   Если (GEditor && bGeneratedTransaction)
1715     Вызывает GEditor->EndTransaction()
1718   Объявляет — FPropertyChangedEvent PropertyEvent(ObjectReference.PropertyPathInfo.ToPropertyChangedEvent());
1719   Вызывает ObjectReference.Object->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-892006"></a>

## FRemoteControlModule::SetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1724 · function

```
bool FRemoteControlModule::SetObjectProperties(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType,const TArray<uint8> & InPayload,ERCModifyOperation Operation,const ERCModifyOperationFlags ModifyOperationFlags)
```

AST · строки 1724–1930

```
1726 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::SetObjectProperties)
1727 Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "Set Object Properties")
1730 Если (InPayload.Num() != 0 && ObjectAccess.Object.IsValid())
1733   Если (RemoteControlUtil::PropertyModificationShouldUseSetter(ObjectAccess.Object.Get(), ObjectAccess.Property.Get()))
1735     Объявляет — FRCCall Call;
1736     Объявляет — FRCInterceptionPayload InterceptionPayload;
1737     Объявляет — constexpr bool bCreateInterceptionPayload = true;
1738     Объявляет — RemoteControlSetterUtils::FConvertToFunctionCallArgs Args(ObjectAccess, Backend, Call);
1741     Объявляет — TArray<uint8> DeltaData;
1742     Если (Operation != ERCModifyOperation::EQUAL)
1744       Если (!DeserializeDeltaModificationData(ObjectAccess, Backend, Operation, DeltaData))
1746         Возвращает false
1749       Записывает в Args.ValuePtrOverride значение ObjectAccess.Property->ContainerPtrToValuePtr<void>(DeltaData.GetData())
1752     Если (RemoteControlSetterUtils::ConvertModificationToFunctionCall(Args, InterceptionPayload))
1754       Объявляет — const bool bResult = InvokeCall(Call, InterceptionPayload.Type, InterceptionPayload.Payload);
1756       Если (bResult)
1758         Вызывает RefreshEditorPostSetObjectProperties(ObjectAccess)
1761       Возвращает bResult
1766   Объявляет — bool bObjectInGame = !GIsEditor;
1767   Объявляет — FString ErrorText;
1769   Если (!RemoteControlUtil::IsPropertyAllowed(ObjectAccess.Property.Get(), ObjectAccess.Access, ObjectAccess.Object.Get() ,bObjectInGame, &ErrorText))
1771     Вызывает IRemoteControlModule::BroadcastError(ErrorText)
1772     Возвращает false
1776   Объявляет — FString PropertyPathString = TFieldPath<FProperty>(ObjectAccess.Property.Get()).ToString();
1777   Объявляет — FRCIPropertiesMetadata PropsMetadata(ObjectAccess.Object->GetPathName(), PropertyPathString, ObjectAccess.PropertyPathInfo.ToString(), ToExternal(ObjectAccess.Access), ToExternal(InPayloadType), ToExternal(Operation), InPayload);
1780   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
1781   Объявляет — const FName InterceptorFeatureName = IRemoteControlInterceptionFeatureInterceptor::GetName();
1782   Объявляет — const int32 InterceptorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureInterceptor::GetName());
1785   Объявляет — bool bShouldIntercept = false;
1786   Цикл — for (int32 InterceptorIdx = 0; InterceptorIdx < InterceptorsAmount; ++InterceptorIdx)
1788     Объявляет — IRemoteControlInterceptionFeatureInterceptor* const Interceptor = static_cast<IRemoteControlInterceptionFeatureInterceptor*>(ModularFeatures.GetModularFeatureImplementation(InterceptorFeatureName, InterceptorIdx));
1789     Если (Interceptor)
1792       Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "Set Object Properties - Intercepted")
1793       Обновляет bShouldIntercept операцией |= с (Interceptor->SetObjectProperties(PropsMetadata) == ERCIResponse::Intercept)
1798   Если (bShouldIntercept)
1800     Возвращает true
1805 Если (RemoteControlUtil::PropertyModificationShouldUseSetter(ObjectAccess.Object.Get(), ObjectAccess.Property.Get()))
1807   Объявляет — FRCCall Call;
1808   Объявляет — RemoteControlSetterUtils::FConvertToFunctionCallArgs Args(ObjectAccess, Backend, Call);
1811   Объявляет — TArray<uint8> DeltaData;
1812   Если (Operation != ERCModifyOperation::EQUAL)
1814     Если (!DeserializeDeltaModificationData(ObjectAccess, Backend, Operation, DeltaData))
1816       Возвращает false
1819     Записывает в Args.ValuePtrOverride значение ObjectAccess.Property->ContainerPtrToValuePtr<void>(DeltaData.GetData())
1822   Если (RemoteControlSetterUtils::ConvertModificationToFunctionCall(Args))
1824     Объявляет — const bool bResult = InvokeCall(Call);
1826     Если (bResult)
1828       Вызывает RefreshEditorPostSetObjectProperties(ObjectAccess)
1831     Возвращает bResult
1836 Если (ObjectAccess.IsValid() && (RemoteControlUtil::IsWriteAccess(ObjectAccess.Access)) && ObjectAccess.Property.IsValid() && ObjectAccess.PropertyPathInfo.IsResolved())
1841   Объявляет — UStruct* ContainerType = ObjectAccess.ContainerType.Get();
1842   Объявляет — FRCObjectReference MutableObjectReference = ObjectAccess;
1844   Ветка препроцессора — #if WITH_EDITOR
1845     Объявляет — const bool bWithPropertyChangedEvents = !EnumHasAnyFlags(ModifyOperationFlags, ERCModifyOperationFlags::SkipPropertyChangeEvents);
1847     Объявляет — bool bGeneratedTransaction = false;
1848     Если (bWithPropertyChangedEvents && !StartPropertyTransaction(MutableObjectReference, LOCTEXT("RemoteSetPropertyTransaction", "Remote Set Object Property"), bGeneratedTransaction))
1851       Возвращает false
1855   Объявляет — FStructDeserializerPolicies Policies;
1856   Если (MutableObjectReference.Property.IsValid())
1858     Записывает в Policies.PropertyFilter значение [&MutableObjectReference](const FProperty* CurrentProp, const FProperty* ParentProp) { return CurrentProp == MutableObjectReference.Property || ParentProp != nullptr; }
1863   Иначе
1865     Объявляет — bool bObjectInGame = !GIsEditor || MutableObjectReference.Object->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
1866     Записывает в Policies.PropertyFilter значение [&MutableObjectReference, bObjectInGame](const FProperty* CurrentProp, const FProperty* ParentProp) { FString ErrorText; const bool bIsPropertyAllowed = RemoteControlUtil::IsPropertyAllowed(CurrentProp, MutableObjectReference.Access, MutableObjectReference.Object.Get(), bObjectInGame, &ErrorText); if (bIsPropertyAllowed || ParentProp != nullptr) { return true; } IRemoteControlModule::BroadcastError(ErrorText + TEXT("\nAlso parent property is not valid.")); return false; }
1880   Объявляет — bool bSuccess = false;
1882   Если (Operation == ERCModifyOperation::EQUAL)
1885     Если (MutableObjectReference.PropertyPathInfo.IsResolved())
1887       Объявляет — const FRCFieldPathSegment& LastSegment = MutableObjectReference.PropertyPathInfo.GetFieldSegment(MutableObjectReference.PropertyPathInfo.GetSegmentCount() - 1);
1888       Объявляет — int32 Index = LastSegment.ArrayIndex != INDEX_NONE ? LastSegment.ArrayIndex : LastSegment.ResolvedData.MapIndex;
1889       Записывает в bSuccess значение FStructDeserializer::DeserializeElement(MutableObjectReference.ContainerAdress, *LastSegment.ResolvedData.Struct, Index, Backend, Policies)
1891     Иначе
1893       Записывает в bSuccess значение FStructDeserializer::Deserialize(MutableObjectReference.ContainerAdress, *ContainerType, Backend, Policies)
1896   Иначе
1899     Объявляет — TArray<uint8> DeltaData;
1900     Если (!DeserializeDeltaModificationData(MutableObjectReference, Backend, Operation, DeltaData))
1902       Возвращает false
1906     Вызывает MutableObjectReference.Property->CopyCompleteValue_InContainer(MutableObjectReference.ContainerAdress, DeltaData.GetData())
1907     Записывает в bSuccess значение true
1910   Ветка препроцессора — #if WITH_EDITOR
1911     Если (bWithPropertyChangedEvents)
1913       Вызывает SnapshotOrEndTransaction(MutableObjectReference, bGeneratedTransaction)
1917   Перебор — for (const TPair<FName, TSharedPtr<IRemoteControlPropertyFactory>>& EntityFactoryPair : EntityFactories)
1919     Вызывает EntityFactoryPair.Value->PostSetObjectProperties(MutableObjectReference.Object.Get(), bSuccess)
1922   Если (bSuccess)
1924     Вызывает RefreshEditorPostSetObjectProperties(ObjectAccess)
1927   Возвращает bSuccess
1929 Возвращает false
```

<a id="sym-892007"></a>

## FRemoteControlModule::SetObjectProperties::__anon8ad487b90602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1859 · function

```
FRemoteControlModule::SetObjectProperties::__anon8ad487b90602(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 1859–1861

```
1858 Захват лямбды — [&MutableObjectReference]
1860 Возвращает CurrentProp == MutableObjectReference.Property || ParentProp != nullptr
```

<a id="sym-892008"></a>

## FRemoteControlModule::SetObjectProperties::__anon8ad487b90702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1867 · function

```
FRemoteControlModule::SetObjectProperties::__anon8ad487b90702(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 1867–1877

```
1866 Захват лямбды — [&MutableObjectReference, bObjectInGame]
1868 Объявляет — FString ErrorText;
1869 Объявляет — const bool bIsPropertyAllowed = RemoteControlUtil::IsPropertyAllowed(CurrentProp, MutableObjectReference.Access, MutableObjectReference.Object.Get(), bObjectInGame, &ErrorText);
1870 Если (bIsPropertyAllowed || ParentProp != nullptr)
1872   Возвращает true
1875 Вызывает IRemoteControlModule::BroadcastError(ErrorText + TEXT("\nAlso parent property is not valid."))
1876 Возвращает false
```

<a id="sym-892009"></a>

## FRemoteControlModule::AppendToObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1932 · function

```
bool FRemoteControlModule::AppendToObjectArrayProperty(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType,const TArray<uint8> & InPayload)
```

AST · строки 1932–1941

```
1934 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::AppendToObjectArrayProperty)
1935 Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "Append to Object Array Property")
1937 Возвращает AddToArrayProperty(ObjectAccess, Backend, [](FScriptArrayHelper& ArrayHelper) { return ArrayHelper.AddValue(); })
```

<a id="sym-892010"></a>

## FRemoteControlModule::AppendToObjectArrayProperty::__anon8ad487b90802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1938 · function

```
FRemoteControlModule::AppendToObjectArrayProperty::__anon8ad487b90802(FScriptArrayHelper& ArrayHelper)
```

Лямбда AST · строки 1938–1940

```
1937 Захват лямбды — []
1939 Возвращает ArrayHelper.AddValue()
```

<a id="sym-892011"></a>

## FRemoteControlModule::InsertToObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1943 · function

```
bool FRemoteControlModule::InsertToObjectArrayProperty(int32 Index,const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType,const TArray<uint8> & InPayload)
```

AST · строки 1943–1958

```
1945 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::InsertToObjectArrayProperty)
1946 Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "Insert to Object Array Property")
1948 Возвращает AddToArrayProperty(ObjectAccess, Backend, [Index](FScriptArrayHelper& ArrayHelper) { if (!ArrayHelper.IsValidIndex(Index)) { return (int32)INDEX_NONE; } ArrayHelper.InsertValues(Index, 1); return Index; })
```

<a id="sym-892012"></a>

## FRemoteControlModule::InsertToObjectArrayProperty::__anon8ad487b90902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1949 · function

```
FRemoteControlModule::InsertToObjectArrayProperty::__anon8ad487b90902(FScriptArrayHelper& ArrayHelper)
```

Лямбда AST · строки 1949–1957

```
1948 Захват лямбды — [Index]
1950 Если (!ArrayHelper.IsValidIndex(Index))
1952   Возвращает (int32)INDEX_NONE
1955 Вызывает ArrayHelper.InsertValues(Index, 1)
1956 Возвращает Index
```

<a id="sym-892013"></a>

## FRemoteControlModule::RemoveFromObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1960 · function

```
bool FRemoteControlModule::RemoveFromObjectArrayProperty(int32 Index,const FRCObjectReference & ObjectAccess)
```

AST · строки 1960–1975

```
1962 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::RemoveFromObjectArrayProperty)
1963 Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "Remove from Object Array Property")
1965 Возвращает ModifyArrayProperty(ObjectAccess, [Index](FScriptArrayHelper& ArrayHelper) { if (!ArrayHelper.IsValidIndex(Index)) { return false; } ArrayHelper.RemoveValues(Index); return true; })
```

<a id="sym-892014"></a>

## FRemoteControlModule::RemoveFromObjectArrayProperty::__anon8ad487b90a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1966 · function

```
FRemoteControlModule::RemoveFromObjectArrayProperty::__anon8ad487b90a02(FScriptArrayHelper& ArrayHelper)
```

Лямбда AST · строки 1966–1974

```
1965 Захват лямбды — [Index]
1967 Если (!ArrayHelper.IsValidIndex(Index))
1969   Возвращает false
1972 Вызывает ArrayHelper.RemoveValues(Index)
1973 Возвращает true
```

<a id="sym-892015"></a>

## FRemoteControlModule::RefreshEditorPostSetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1977 · function

```
void FRemoteControlModule::RefreshEditorPostSetObjectProperties(const FRCObjectReference & ObjectAccess)
```

AST · строки 1977–2001

```
1979 Ветка препроцессора — #if WITH_EDITOR
1980   Объявляет — UObject* Object = ObjectAccess.Object.Get();
1982   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Object))
1984     Если (FProperty* Property = ObjectAccess.Property.Get())
1987       Объявляет — const bool bCheckSegmentParent = ObjectAccess.PropertyPathInfo.Segments.Num() ? ObjectAccess.PropertyPathInfo.Segments[0].Name == RemoteControlUtil::NAME_RelativeLocation : false;
1988       Если (Property->GetFName() == RemoteControlUtil::NAME_RelativeLocation || bCheckSegmentParent)
1990         Если (AActor* Actor = SceneComponent->GetOwner())
1992           Если (Actor->IsSelectedInEditor())
1994             Вызывает GUnrealEd->UpdatePivotLocationForSelection()
```

<a id="sym-892016"></a>

## FRemoteControlModule::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2003 · function

```
bool FRemoteControlModule::SetPresetController(const FName PresetName,const FName ControllerName,IStructDeserializerBackend & Backend,const TArray<uint8> & InPayload,const bool bAllowIntercept)
```

AST · строки 2003–2018

```
2005 Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(PresetName);
2006 Если (!ensure(Preset))
2008   Возвращает false
2011 Объявляет — URCVirtualPropertyBase* VirtualProperty = Preset->GetController(ControllerName);
2012 Если (!ensure(VirtualProperty))
2014   Возвращает false
2017 Возвращает SetPresetController(PresetName, VirtualProperty, Backend, InPayload, bAllowIntercept)
```

<a id="sym-892017"></a>

## FRemoteControlModule::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2024 · function

```
bool FRemoteControlModule::SetPresetController(const FName PresetName,class URCVirtualPropertyBase * VirtualProperty,IStructDeserializerBackend & Backend,const TArray<uint8> & InPayload,const bool bAllowIntercept)
```

AST · строки 2024–2074

```
2026 Если (!ensure(VirtualProperty))
2028   Возвращает false
2031 Объявляет — URemoteControlPreset* Preset = VirtualProperty->PresetWeakPtr.Get();
2032 Если (!ensure(Preset))
2034   Возвращает false
2037 Если (bAllowIntercept)
2040   Объявляет — FRCIControllerMetadata ControllersMetadata(PresetName, VirtualProperty->PropertyName, InPayload);
2043   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
2044   Объявляет — const FName InterceptorFeatureName = IRemoteControlInterceptionFeatureInterceptor::GetName();
2045   Объявляет — const int32 InterceptorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureInterceptor::GetName());
2047   Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "SetPresetController - Num Interceptors: %d", InterceptorsAmount)
2050   Объявляет — bool bShouldIntercept = false;
2051   Цикл — for (int32 InterceptorIdx = 0; InterceptorIdx < InterceptorsAmount; ++InterceptorIdx)
2053     Объявляет — IRemoteControlInterceptionFeatureInterceptor* const Interceptor = static_cast<IRemoteControlInterceptionFeatureInterceptor*>(ModularFeatures.GetModularFeatureImplementation(InterceptorFeatureName, InterceptorIdx));
2054     Если (Interceptor)
2057       Обновляет bShouldIntercept операцией |= с (Interceptor->SetPresetController(ControllersMetadata) == ERCIResponse::Intercept)
2062   Если (bShouldIntercept)
2064     Возвращает true
2068 Объявляет — bool bSuccess = VirtualProperty->DeserializeFromBackend(Backend);
2069 Если (bSuccess)
2071   Вызывает Preset->OnControllerModified().Broadcast(Preset, {VirtualProperty->Id})
2073 Возвращает bSuccess
```

<a id="sym-892018"></a>

## FRemoteControlModule::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2076 · function

```
bool FRemoteControlModule::ResetObjectProperties(const FRCObjectReference & ObjectAccess,const bool bAllowIntercept)
```

AST с фрагментами · строки 2076–2181

```
2079 Если (bAllowIntercept && ObjectAccess.Object.IsValid())
2082   Объявляет — FString PropertyPathString = TFieldPath<FProperty>(ObjectAccess.Property.Get()).ToString();
2083   Объявляет — FRCIObjectMetadata ObjectMetadata(ObjectAccess.Object->GetPathName(), PropertyPathString, ObjectAccess.PropertyPathInfo.ToString(), ToExternal(ObjectAccess.Access));
2086   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
2087   Объявляет — const FName InterceptorFeatureName = IRemoteControlInterceptionFeatureInterceptor::GetName();
2088   Объявляет — const int32 InterceptorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureInterceptor::GetName());
2091   Объявляет — bool bShouldIntercept = false;
2092   Цикл — for (int32 InterceptorIdx = 0; InterceptorIdx < InterceptorsAmount; ++InterceptorIdx)
2094     Объявляет — IRemoteControlInterceptionFeatureInterceptor* const Interceptor = static_cast<IRemoteControlInterceptionFeatureInterceptor*>(ModularFeatures.GetModularFeatureImplementation(InterceptorFeatureName, InterceptorIdx));
2095     Если (Interceptor)
2098       Обновляет bShouldIntercept операцией |= с (Interceptor->ResetObjectProperties(ObjectMetadata) == ERCIResponse::Intercept)
2103   Если (bShouldIntercept)
2105     Возвращает true
2109 Если (ObjectAccess.IsValid() && RemoteControlUtil::IsWriteAccess(ObjectAccess.Access))
2111   Объявляет — UObject* Object = ObjectAccess.Object.Get();
2112   Объявляет — UStruct* ContainerType = ObjectAccess.ContainerType.Get();
2114   Ветка препроцессора — #if WITH_EDITOR
2115     Объявляет — bool bGenerateTransaction = ObjectAccess.Access == ERCAccess::WRITE_TRANSACTION_ACCESS;
2116     Объявляет — constexpr bool bForceEndChange = true;
2117     Вызывает TestOrFinalizeOngoingChange(true)
2118     Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoteResetPropertyTransaction", "Remote Reset Object Property"), bGenerateTransaction);
2119     Если (bGenerateTransaction)
2121       Объявляет — FEditPropertyChain PreEditChain;
2122       Вызывает ObjectAccess.PropertyPathInfo.ToEditPropertyChain(PreEditChain)
2123       Вызывает Object->PreEditChange(PreEditChain)
2126     Если (HasDefaultValueCustomization(Object, ObjectAccess.Property.Get()))
2128       Объявляет — FRCResetToDefaultArgs Args;
2129       Записывает в Args.Property значение ObjectAccess.Property.Get()
2130       Записывает в Args.Path значение ObjectAccess.PropertyPathInfo.ToPathPropertyString()
2131       Записывает в Args.ArrayIndex значение ObjectAccess.PropertyPathInfo.Segments[0].ArrayIndex
2132       Записывает в Args.bCreateTransaction значение false
2133       Вызывает ResetToDefaultValue(Object, Args)
2135     Фрагмент с неоднозначным синтаксисом — else
2138   Объявляет — FRCFieldPathInfo FieldPathInfo = ObjectAccess.PropertyPathInfo;
2139   Объявляет — void* TargetAddress = FieldPathInfo.GetResolvedData().ContainerAddress;
2141   Объявляет — UObject* DefaultObject = Object->GetClass()->GetDefaultObject();
2142   Если (FieldPathInfo.Resolve(DefaultObject))
2145     Объявляет — FRCFieldResolvedData DefaultObjectResolvedData = FieldPathInfo.GetResolvedData();
2146     Вызывает ObjectAccess.Property->CopyCompleteValue_InContainer(TargetAddress, DefaultObjectResolvedData.ContainerAddress)
2148   Иначе
2148     Если (UStruct* ContainerStruct = ObjectAccess.ContainerType.Get())
2151       Объявляет — TArray<uint8> NewStructDataArray;
2152       Объявляет — const int32 StructureSize = ContainerStruct->GetStructureSize();
2153       Вызывает NewStructDataArray.SetNumUninitialized(StructureSize)
2155       Объявляет — void* NewStructData = NewStructDataArray.GetData();
2156       Вызывает ContainerStruct->InitializeStruct(NewStructData)
2158       Вызывает ObjectAccess.Property->CopyCompleteValue_InContainer(TargetAddress, NewStructData)
2160       Вызывает ContainerStruct->DestroyStruct(NewStructData)
2162     Иначе
2165       Вызывает ObjectAccess.Property->InitializeValue_InContainer(TargetAddress)
2171   Ветка препроцессора — #if WITH_EDITOR
2172     Если (bGenerateTransaction)
2174       Объявляет — FPropertyChangedEvent PropertyEvent(ObjectAccess.Property.Get());
2175       Вызывает Object->PostEditChangeProperty(PropertyEvent)
2178   Возвращает true
2180 Возвращает false
```

<a id="sym-892019"></a>

## FRemoteControlModule::ResolvePresetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2183 · function

```
TOptional<FExposedFunction> FRemoteControlModule::ResolvePresetFunction(const FResolvePresetFieldArgs & Args) const
```

AST · строки 2183–2193

```
2185 Объявляет — TOptional<FExposedFunction> ExposedFunction;
2187 Если (URemoteControlPreset* Preset = ResolvePreset(FName(*Args.PresetName)))
2189   Записывает в ExposedFunction значение Preset->ResolveExposedFunction(FName(*Args.FieldLabel))
2192 Возвращает ExposedFunction
```

<a id="sym-892020"></a>

## FRemoteControlModule::ResolvePresetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2195 · function

```
TOptional<FExposedProperty> FRemoteControlModule::ResolvePresetProperty(const FResolvePresetFieldArgs & Args) const
```

AST · строки 2195–2205

```
2197 Объявляет — TOptional<FExposedProperty> ExposedProperty;
2199 Если (URemoteControlPreset* Preset = ResolvePreset(FName(*Args.PresetName)))
2201   Записывает в ExposedProperty значение Preset->ResolveExposedProperty(FName(*Args.FieldLabel))
2204 Возвращает ExposedProperty
```

<a id="sym-892021"></a>

## FRemoteControlModule::ResolvePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2207 · function

```
URemoteControlPreset * FRemoteControlModule::ResolvePreset(FName PresetName) const
```

AST · строки 2207–2239

```
2209 Если (const TWeakObjectPtr<URemoteControlPreset>* EmbeddedPreset = EmbeddedPresets.Find(PresetName))
2211   Если (EmbeddedPreset->IsValid())
2213     Возвращает EmbeddedPreset->Get()
2217 Если (const TArray<FAssetData>* Assets = CachedPresetsByName.Find(PresetName))
2219   Перебор — for (const FAssetData& Asset : *Assets)
2221     Если (Asset.AssetName == PresetName)
2223       Возвращает Cast<URemoteControlPreset>(Asset.GetAsset())
2232 Если (URemoteControlPreset* FoundPreset = RemoteControlUtil::GetPresetByName(PresetName))
2234   Вызывает CachedPresetsByName.FindOrAdd(PresetName).AddUnique(FoundPreset)
2235   Возвращает FoundPreset
2238 Возвращает nullptr
```

<a id="sym-892022"></a>

## FRemoteControlModule::ResolvePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2241 · function

```
URemoteControlPreset * FRemoteControlModule::ResolvePreset(const FGuid & PresetId) const
```

AST · строки 2241–2293

```
2243 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::ResolvePreset)
2245 Если (const FName* AssetName = CachedPresetNamesById.Find(PresetId))
2247   Если (const TWeakObjectPtr<URemoteControlPreset>* EmbeddedPreset = EmbeddedPresets.Find(*AssetName))
2249     Если (EmbeddedPreset->IsValid())
2251       Возвращает EmbeddedPreset->Get()
2255   Если (const TArray<FAssetData>* Assets = CachedPresetsByName.Find(*AssetName))
2257     Перебор — for (const FAssetData& Asset : *Assets)
2259       Если (RemoteControlUtil::GetPresetId(Asset) == PresetId)
2261         Возвращает Cast<URemoteControlPreset>(Asset.GetAsset())
2265   Иначе
2267     Вызывает ensureMsgf(false, TEXT("Preset id should be cached if the asset name already is."))
2271 Перебор — for (const auto& Pair : EmbeddedPresets)
2273   Если (Pair.Value.IsValid())
2275     Объявляет — URemoteControlPreset* EmbeddedPreset = Pair.Value.Get();
2276     Объявляет — FGuid EmbeddedPresetId = Pair.Value->GetPresetId();
2278     Если (EmbeddedPresetId.IsValid() && EmbeddedPresetId == PresetId)
2280       Вызывает CachedPresetNamesById.Emplace(PresetId, Pair.Key)
2281       Возвращает EmbeddedPreset
2286 Если (URemoteControlPreset* FoundPreset = RemoteControlUtil::GetPresetById(PresetId))
2288   Вызывает CachedPresetNamesById.Emplace(PresetId, FoundPreset->GetName())
2289   Возвращает FoundPreset
2292 Возвращает nullptr
```

<a id="sym-892023"></a>

## FRemoteControlModule::CreateTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2295 · function

```
URemoteControlPreset * FRemoteControlModule::CreateTransientPreset()
```

AST · строки 2295–2317

```
2297 Объявляет — const FName AssetName(*FString::Printf(TEXT("TransientRCPreset%d"), NextTransientPresetIndex));
2298 Операция — ++NextTransientPresetIndex
2300 Объявляет — const FString AssetPath = FString::Printf(TEXT("/Temp/%s"), *AssetName.ToString());
2301 Если (UPackage* Package = CreatePackage(*AssetPath))
2303   Если (URemoteControlPreset* Preset = NewObject<URemoteControlPreset>(Package, AssetName, RF_Transient | RF_Public | RF_Standalone))
2305     Вызывает FAssetRegistryModule::AssetCreated(Preset)
2306     Объявляет — const FAssetData AssetData(Preset);
2307     Объявляет — const FGuid PresetId = RemoteControlUtil::GetPresetId(AssetData);
2309     Вызывает TransientPresets.Add(AssetData)
2310     Вызывает OnAssetAdded(AssetData)
2312     Возвращает Preset
2316 Возвращает nullptr
```

<a id="sym-892024"></a>

## FRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2319 · function

```
bool FRemoteControlModule::DestroyTransientPreset(FName PresetName)
```

AST · строки 2319–2327

```
2321 Если (URemoteControlPreset* Preset = ResolvePreset(PresetName))
2323   Возвращает DestroyTransientPreset(Preset)
2326 Возвращает false
```

<a id="sym-892025"></a>

## FRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2329 · function

```
bool FRemoteControlModule::DestroyTransientPreset(const FGuid & PresetId)
```

AST · строки 2329–2337

```
2331 Если (URemoteControlPreset* Preset = ResolvePreset(PresetId))
2333   Возвращает DestroyTransientPreset(Preset)
2336 Возвращает false
```

<a id="sym-892026"></a>

## FRemoteControlModule::IsPresetTransient

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2339 · function

```
bool FRemoteControlModule::IsPresetTransient(FName PresetName) const
```

AST · строки 2339–2353

```
2341 Если (URemoteControlPreset* Preset = ResolvePreset(PresetName))
2343   Перебор — for (const FAssetData& TransientAssetData : TransientPresets)
2345     Если (TransientAssetData.GetAsset() == Preset)
2347       Возвращает true
2352 Возвращает false
```

<a id="sym-892027"></a>

## FRemoteControlModule::IsPresetTransient

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2355 · function

```
bool FRemoteControlModule::IsPresetTransient(const FGuid & PresetId) const
```

AST · строки 2355–2369

```
2357 Если (URemoteControlPreset* Preset = ResolvePreset(PresetId))
2359   Перебор — for (const FAssetData& TransientAssetData : TransientPresets)
2361     Если (TransientAssetData.GetAsset() == Preset)
2363       Возвращает true
2368 Возвращает false
```

<a id="sym-892028"></a>

## FRemoteControlModule::GetPresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2371 · function

```
void FRemoteControlModule::GetPresets(TArray<TSoftObjectPtr<URemoteControlPreset>> & OutPresets) const
```

AST · строки 2371–2378

```
2373 Вызывает OutPresets.Reserve(CachedPresetsByName.Num())
2374 Перебор — for (const TPair<FName, TArray<FAssetData>>& Entry : CachedPresetsByName)
2376   Вызывает Algo::Transform(Entry.Value, OutPresets, [this](const FAssetData& AssetData) { return Cast<URemoteControlPreset>(AssetData.GetAsset()); })
```

<a id="sym-892029"></a>

## FRemoteControlModule::GetPresets::__anon8ad487b90b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2376 · function

```
FRemoteControlModule::GetPresets::__anon8ad487b90b02(const FAssetData& AssetData)
```

Лямбда AST · строки 2376–2376

```
2376 Захват лямбды — [this]
2376 Возвращает Cast<URemoteControlPreset>(AssetData.GetAsset())
```

<a id="sym-892030"></a>

## FRemoteControlModule::GetPresetAssets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2380 · function

```
void FRemoteControlModule::GetPresetAssets(TArray<FAssetData> & OutPresetAssets,bool bIncludeTransient) const
```

AST · строки 2380–2409

```
2382 Если (CachedPresetsByName.Num() == 0)
2384   Вызывает CachePresets()
2387 Вызывает OutPresetAssets.Reserve(CachedPresetsByName.Num())
2389 Если (bIncludeTransient)
2391   Перебор — for (const TPair<FName, TArray<FAssetData>>& Entry : CachedPresetsByName)
2393     Вызывает OutPresetAssets.Append(Entry.Value)
2396 Иначе
2398   Перебор — for (const TPair<FName, TArray<FAssetData>>& Entry : CachedPresetsByName)
2400     Перебор — for (const FAssetData& AssetData : Entry.Value)
2402       Если (!TransientPresets.Contains(AssetData))
2404         Вызывает OutPresetAssets.Add(AssetData)
```

<a id="sym-892031"></a>

## FRemoteControlModule::GetEmbeddedPresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2411 · function

```
void FRemoteControlModule::GetEmbeddedPresets(TArray<TWeakObjectPtr<URemoteControlPreset>> & OutEmbeddedPresets) const
```

AST · строки 2411–2420

```
2413 Перебор — for (const auto& Pair : EmbeddedPresets)
2415   Если (Pair.Value.IsValid())
2417     Вызывает OutEmbeddedPresets.Add(Pair.Value)
```

<a id="sym-892032"></a>

## FRemoteControlModule::GetDefaultMetadataInitializers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2422 · function

```
const TMap<FName,FEntityMetadataInitializer> & FRemoteControlModule::GetDefaultMetadataInitializers() const
```

Границы Ctags · строки 2422–2425

```
2424 Возвращает DefaultMetadataInitializers
```

<a id="sym-892033"></a>

## FRemoteControlModule::RegisterDefaultEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2427 · function

```
bool FRemoteControlModule::RegisterDefaultEntityMetadata(FName MetadataKey,FEntityMetadataInitializer MetadataInitializer)
```

AST · строки 2427–2435

```
2429 Если (!DefaultMetadataInitializers.Contains(MetadataKey))
2431   Записывает в DefaultMetadataInitializers.FindOrAdd(MetadataKey) значение MoveTemp(MetadataInitializer)
2432   Возвращает true
2434 Возвращает false
```

<a id="sym-892034"></a>

## FRemoteControlModule::UnregisterDefaultEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2437 · function

```
void FRemoteControlModule::UnregisterDefaultEntityMetadata(FName MetadataKey)
```

Передаёт управление DefaultMetadataInitializers.Remove с аргументами MetadataKey. Сам вызов записан как отдельная инструкция.

AST · строки 2437–2440

```
2439 Вызывает DefaultMetadataInitializers.Remove(MetadataKey)
```

<a id="sym-892035"></a>

## FRemoteControlModule::PropertySupportsRawModificationWithoutEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2442 · function

```
bool FRemoteControlModule::PropertySupportsRawModificationWithoutEditor(FProperty * Property,UClass * OwnerClass) const
```

AST · строки 2442–2449

```
2444 Объявляет — constexpr bool bInGameOrPackage = true;
2445 Ветка препроцессора — #if WITH_EDITOR
2446   Объявляет — TGuardValue EmulatePackagedGuard(RemoteControlUtil::GEmulatePackagedAccess, bInGameOrPackage);
2448 Возвращает Property && (RemoteControlUtil::IsPropertyAllowed(Property, ERCAccess::WRITE_ACCESS, nullptr, bInGameOrPackage, nullptr) || !!RemoteControlPropertyUtilities::FindSetterFunction(Property, OwnerClass))
```

<a id="sym-892036"></a>

## FRemoteControlModule::PropertySupportsRawModification

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2451 · function

```
bool FRemoteControlModule::PropertySupportsRawModification(FProperty * InProperty,const UObject * InObject,const bool bInWithEditor,FString * OutError) const
```

AST · строки 2451–2495

```
2453 Объявляет — FString ErrorTextSet;
2454 Объявляет — FString ErrorTextGet;
2455 Объявляет — const bool bCheckPackaged = !bInWithEditor;
2456 Если (!InProperty)
2458   Если (OutError)
2460     Записывает в *OutError значение TEXT("Property is not bound")
2462   Возвращает false
2465 Ветка препроцессора — #if WITH_EDITOR
2466   Объявляет — TGuardValue EmulatePackagedGuard(RemoteControlUtil::GEmulatePackagedAccess, bCheckPackaged);
2468 Объявляет — const bool bIsPropertyAllowedToSet = RemoteControlUtil::IsPropertyAllowed(InProperty, ERCAccess::WRITE_ACCESS, InObject, bCheckPackaged, &ErrorTextSet);
2469 Объявляет — const bool bIsPropertyAllowedToRead = RemoteControlUtil::IsPropertyAllowed(InProperty, ERCAccess::READ_ACCESS, InObject, bCheckPackaged, &ErrorTextGet);
2471 Если (bIsPropertyAllowedToSet && bIsPropertyAllowedToRead)
2473   Возвращает true
2476 Если (OutError)
2478   Если (!bIsPropertyAllowedToSet)
2480     Если (!bIsPropertyAllowedToRead)
2482       Записывает в *OutError значение FString::Printf(TEXT("%s\n\n%s"), *ErrorTextSet, *ErrorTextGet)
2484     Иначе
2486       Записывает в *OutError значение ErrorTextSet
2489   Иначе
2489     Если (!bIsPropertyAllowedToRead)
2491       Записывает в *OutError значение ErrorTextGet
2494 Возвращает false
```

<a id="sym-892037"></a>

## FRemoteControlModule::RegisterEntityFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2497 · function

```
void FRemoteControlModule::RegisterEntityFactory(const FName InFactoryName,const TSharedRef<IRemoteControlPropertyFactory> & InFactory)
```

AST · строки 2497–2508

```
2499 Если ( InFactoryName != NAME_None )
2501   Вызывает EntityFactories.Add(InFactoryName, InFactory)
2503 Иначе
2505   Вызывает UE_LOGF(LogRemoteControl, Error, "Factory should have a name")
2506   Вызывает ensure(false)
```

<a id="sym-892038"></a>

## FRemoteControlModule::UnregisterEntityFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2510 · function

```
void FRemoteControlModule::UnregisterEntityFactory(const FName InFactoryName)
```

Передаёт управление EntityFactories.Remove с аргументами InFactoryName. Сам вызов записан как отдельная инструкция.

AST · строки 2510–2513

```
2512 Вызывает EntityFactories.Remove(InFactoryName)
```

<a id="sym-892039"></a>

## FRemoteControlModule::BeginManualEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2515 · function

```
FGuid FRemoteControlModule::BeginManualEditorTransaction(const FText & InDescription,uint32 TypeHash)
```

AST · строки 2515–2543

```
2517 Ветка препроцессора — #if WITH_EDITOR
2518   Если (CVarRemoteControlEnableOngoingChangeOptimization.GetValueOnAnyThread() == 1)
2520     Вызывает EndOngoingModificationIfMismatched(TypeHash)
2522     Если (OngoingModification)
2525       Возвращает FGuid()
2529   Если (GEditor && GEditor->Trans)
2531     Если (GEditor->BeginTransaction(InDescription) != INDEX_NONE)
2533       Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - 1);
2534       Если (ensure(Transaction))
2536         Возвращает Transaction->GetId()
2542 Возвращает FGuid()
```

<a id="sym-892040"></a>

## FRemoteControlModule::EndManualEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2545 · function

```
int32 FRemoteControlModule::EndManualEditorTransaction(const FGuid & TransactionId)
```

AST · строки 2545–2561

```
2547 Ветка препроцессора — #if WITH_EDITOR
2548   Если (GEditor && GEditor->Trans && GEditor->Trans->IsActive())
2550     Если (const FTransaction* CurrentTransaction = GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - 1))
2552       Если (CurrentTransaction->GetId() == TransactionId)
2554         Возвращает GEditor->EndTransaction()
2560 Возвращает INDEX_NONE
```

<a id="sym-892041"></a>

## FRemoteControlModule::CanBeAccessedRemotely

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2563 · function

```
bool FRemoteControlModule::CanBeAccessedRemotely(UObject * Object) const
```

AST · строки 2563–2585

```
2565 Вызывает check(Object)
2567 Если (!GetDefault<URemoteControlSettings>()->bEnableRemotePythonExecution)
2569   Объявляет — static const FName PythonScriptName = "PythonScriptLibrary";
2570   Объявляет — static const FName PythonScriptSettingsName = "PythonScriptPluginSettings";
2572   Объявляет — const FName ObjectClassName = Object->GetClass()->GetFName();
2573   Если (ObjectClassName == PythonScriptName || ObjectClassName == PythonScriptSettingsName)
2575     Возвращает false
2579 Если (Object == GetDefault<URemoteControlSettings>())
2581   Возвращает false
2584 Возвращает true
```

<a id="sym-892042"></a>

## FRemoteControlModule::GetPropertyIdHandlerFor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2587 · function

```
TSharedPtr<IPropertyIdHandler> FRemoteControlModule::GetPropertyIdHandlerFor(FProperty * InProperty)
```

AST · строки 2587–2597

```
2589 Перебор — for (TSharedPtr<IPropertyIdHandler> Handler : PropertyIdPropertyHandlers)
2591   Если (Handler->IsPropertySupported(InProperty))
2593     Возвращает Handler
2596 Возвращает nullptr
```

<a id="sym-892043"></a>

## FRemoteControlModule::RegisterPropertyIdPropertyHandlerImpl

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2599 · function

```
void FRemoteControlModule::RegisterPropertyIdPropertyHandlerImpl(const TSharedRef<IPropertyIdHandler> & InPropertyIdPropertyHandler)
```

Передаёт управление PropertyIdPropertyHandlers.Add с аргументами InPropertyIdPropertyHandler. Сам вызов записан как отдельная инструкция.

AST · строки 2599–2602

```
2601 Вызывает PropertyIdPropertyHandlers.Add(InPropertyIdPropertyHandler)
```

<a id="sym-892044"></a>

## FRemoteControlModule::CachePresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2604 · function

```
void FRemoteControlModule::CachePresets() const
```

AST · строки 2604–2630

```
2606 Объявляет — TArray<FAssetData> Assets;
2607 Вызывает RemoteControlUtil::GetAllPresetAssets(Assets)
2609 Перебор — for (const FAssetData& AssetData : Assets)
2611   Вызывает CachedPresetsByName.FindOrAdd(AssetData.AssetName).AddUnique(AssetData)
2613   Объявляет — const FGuid PresetAssetId = RemoteControlUtil::GetPresetId(AssetData);
2614   Если (PresetAssetId.IsValid())
2616     Вызывает CachedPresetNamesById.Add(PresetAssetId, AssetData.AssetName)
2618   Иначе
2618     Если (URemoteControlPreset* Preset = Cast<URemoteControlPreset>(AssetData.GetAsset()))
2622       Объявляет — const FGuid PresetId = Preset->GetPresetId();
2623       Если (PresetId.IsValid())
2625         Вызывает CachedPresetNamesById.Add(PresetId, AssetData.AssetName)
2626         Вызывает CachedPresetsByName.FindOrAdd(AssetData.AssetName).AddUnique(AssetData)
```

<a id="sym-892045"></a>

## FRemoteControlModule::OnAssetAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2632 · function

```
void FRemoteControlModule::OnAssetAdded(const FAssetData & AssetData)
```

AST · строки 2632–2645

```
2634 Если (AssetData.AssetClassPath != URemoteControlPreset::StaticClass()->GetClassPathName())
2636   Завершает вызов без значения
2639 Объявляет — const FGuid PresetAssetId = RemoteControlUtil::GetPresetId(AssetData);
2640 Если (PresetAssetId.IsValid())
2642   Вызывает CachedPresetNamesById.Add(PresetAssetId, AssetData.AssetName)
2643   Вызывает CachedPresetsByName.FindOrAdd(AssetData.AssetName).AddUnique(AssetData)
```

<a id="sym-892046"></a>

## FRemoteControlModule::OnAssetRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2647 · function

```
void FRemoteControlModule::OnAssetRemoved(const FAssetData & AssetData)
```

AST · строки 2647–2671

```
2649 Если (AssetData.AssetClassPath != URemoteControlPreset::StaticClass()->GetClassPathName())
2651   Завершает вызов без значения
2654 Вызывает TransientPresets.Remove(AssetData)
2656 Объявляет — const FGuid PresetId = RemoteControlUtil::GetPresetId(AssetData);
2657 Если (FName* PresetName = CachedPresetNamesById.Find(PresetId))
2659   Если (TArray<FAssetData>* Assets = CachedPresetsByName.Find(*PresetName))
2661     Цикл — for (auto It = Assets->CreateIterator(); It; ++It)
2663       Если (RemoteControlUtil::GetPresetId(*It) == PresetId)
2665         Вызывает It.RemoveCurrent()
2666         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-892047"></a>

## FRemoteControlModule::OnAssetRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2673 · function

```
void FRemoteControlModule::OnAssetRenamed(const FAssetData & AssetData,const FString & OldName)
```

AST · строки 2673–2765

```
2675 Если (AssetData.AssetClassPath != URemoteControlPreset::StaticClass()->GetClassPathName())
2679   Объявляет — FString PackageName = OldName;
2680   Объявляет — int32 DotIdx = INDEX_NONE;
2682   Если (PackageName.FindChar('.', DotIdx))
2684     Записывает в PackageName значение PackageName.Left(DotIdx)
2687   Объявляет — FName PackageFName = FName(PackageName);
2690   Объявляет — TWeakObjectPtr<URemoteControlPreset> EmbeddedPreset;
2692   Перебор — for (const auto& Pair : EmbeddedPresets)
2694     Если (Pair.Key == PackageFName)
2696       Записывает в EmbeddedPreset значение Pair.Value
2699       Вызывает EmbeddedPresets.Remove(Pair.Key)
2700       Объявляет — bool bRemovedId = false;
2703       Если (EmbeddedPreset.IsValid())
2705         Объявляет — FGuid EmbeddedPresetId = EmbeddedPreset->GetPresetId();
2707         Если (EmbeddedPresetId.IsValid())
2709           Вызывает CachedPresetNamesById.Remove(EmbeddedPresetId)
2710           Записывает в bRemovedId значение true
2715       Если (!bRemovedId)
2717         Цикл — for (auto It = CachedPresetNamesById.CreateIterator(); It; ++It)
2719           Если (It.Value() == Pair.Key)
2721             Вызывает It.RemoveCurrent()
2726       Выходит из ближайшего цикла или switch — break;
2731   Если (EmbeddedPreset.IsValid())
2733     Вызывает RegisterEmbeddedPreset(EmbeddedPreset.Get(), true)
2736   Завершает вызов без значения
2740 Объявляет — const FGuid PresetId = RemoteControlUtil::GetPresetId(AssetData);
2741 Если (FName* OldPresetName = CachedPresetNamesById.Find(PresetId))
2743   Если (TArray<FAssetData>* Assets = CachedPresetsByName.Find(*OldPresetName))
2745     Цикл — for (auto It = Assets->CreateIterator(); It; ++It)
2747       Если (RemoteControlUtil::GetPresetId(*It) == PresetId)
2749         Вызывает It.RemoveCurrent()
2750         Выходит из ближайшего цикла или switch — break;
2754     Если (Assets->Num() == 0)
2756       Вызывает CachedPresetsByName.Remove(*OldPresetName)
2761 Вызывает CachedPresetNamesById.Remove(PresetId)
2762 Вызывает CachedPresetNamesById.Add(PresetId, AssetData.AssetName)
2764 Вызывает CachedPresetsByName.FindOrAdd(AssetData.AssetName).AddUnique(AssetData)
```

<a id="sym-892048"></a>

## FRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2767 · function

```
bool FRemoteControlModule::DestroyTransientPreset(URemoteControlPreset * Preset)
```

AST · строки 2767–2791

```
2769 Перебор — for (const FAssetData& TransientAssetData : TransientPresets)
2771   Если (TransientAssetData.GetAsset() == Preset)
2774     Вызывает OnAssetRemoved(TransientAssetData)
2776     Вызывает FAssetRegistryModule::AssetDeleted(Preset)
2778     Если (UPackage* Package = Preset->GetPackage())
2780       Вызывает Package->MarkAsGarbage()
2783     Вызывает Preset->ClearFlags(RF_Public | RF_Standalone)
2784     Вызывает Preset->MarkAsGarbage()
2786     Возвращает true
2790 Возвращает false
```

<a id="sym-892049"></a>

## FRemoteControlModule::DeserializeDeltaModificationData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2793 · function

```
bool FRemoteControlModule::DeserializeDeltaModificationData(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCModifyOperation Operation,TArray<uint8> & OutData)
```

AST · строки 2793–2870

```
2796 Объявляет — const int32 StructureSize = ObjectAccess.ContainerType->GetStructureSize();
2797 Вызывает OutData.SetNumUninitialized(StructureSize)
2798 Объявляет — void* OutContainerAddress = OutData.GetData();
2801 Вызывает ObjectAccess.Property->CopyCompleteValue_InContainer(OutContainerAddress, ObjectAccess.ContainerAdress)
2804 Объявляет — FStructDeserializerPolicies Policies;
2805 Записывает в Policies.PropertyFilter значение [&ObjectAccess](const FProperty* CurrentProp, const FProperty* ParentProp) { return CurrentProp == ObjectAccess.Property || ParentProp != nullptr; }
2811 Объявляет — FPropertyMapStructDeserializerBackendWrapper BackendWrapper(Backend);
2813 Объявляет — bool bSuccess;
2814 Если (ObjectAccess.PropertyPathInfo.IsResolved())
2816   Объявляет — const FRCFieldPathSegment& LastSegment = ObjectAccess.PropertyPathInfo.GetFieldSegment(ObjectAccess.PropertyPathInfo.GetSegmentCount() - 1);
2817   Объявляет — int32 Index = LastSegment.ArrayIndex != INDEX_NONE ? LastSegment.ArrayIndex : LastSegment.ResolvedData.MapIndex;
2818   Записывает в bSuccess значение FStructDeserializer::DeserializeElement(OutContainerAddress, *LastSegment.ResolvedData.Struct, Index, BackendWrapper, Policies)
2820 Иначе
2822   Записывает в bSuccess значение FStructDeserializer::Deserialize(OutContainerAddress, *ObjectAccess.ContainerType, BackendWrapper, Policies)
2825 Если (!bSuccess)
2827   Возвращает false
2831 Объявляет — const ptrdiff_t ContainerFromBaseOffset = ((const uint8*)ObjectAccess.ContainerAdress) - ((const uint8*)ObjectAccess.Object.Get());
2834 Перебор — for (const FPropertyMapStructDeserializerBackendWrapper::FReadPropertyData& ReadProperty : BackendWrapper.GetReadProperties())
2837   Объявляет — void* OutPropertyValue = ReadProperty.Data;
2840   Объявляет — const ptrdiff_t Offset = ((const uint8*)OutPropertyValue) - ((const uint8*)OutContainerAddress);
2843   Объявляет — const void* BasePropertyValue = ((uint8*)ObjectAccess.Object.Get()) + ContainerFromBaseOffset + Offset;
2845   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(ReadProperty.Property))
2848     Если (NumericProperty->IsFloatingPoint())
2850       Обновляет bSuccess операцией &= с RemoteControlUtil::ApplySimpleDeltaOperation<double>(Operation, BasePropertyValue, OutPropertyValue, ReadProperty.Property, [&NumericProperty](const void* Data) { return NumericProperty->GetFloatingPointPropertyValue(Data); }, [&NumericProperty](void* Data, double Value) { NumericProperty->SetFloatingPointPropertyValue(Data, Value); })
2855     Иначе
2855       Если (NumericProperty->IsInteger() && !NumericProperty->IsEnum())
2857         Обновляет bSuccess операцией &= с RemoteControlUtil::ApplySimpleDeltaOperation<int64>(Operation, BasePropertyValue, OutPropertyValue, ReadProperty.Property, [&NumericProperty](const void* Data) { return NumericProperty->GetSignedIntPropertyValue(Data); }, [&NumericProperty](void* Data, int64 Value) { NumericProperty->SetIntPropertyValue(Data, Value); })
2863   Если (!bSuccess)
2865     Выходит из ближайшего цикла или switch — break;
2869 Возвращает bSuccess
```

<a id="sym-892050"></a>

## FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2806 · function

```
FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90c02(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 2806–2808

```
2805 Захват лямбды — [&ObjectAccess]
2807 Возвращает CurrentProp == ObjectAccess.Property || ParentProp != nullptr
```

<a id="sym-892051"></a>

## FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2851 · function

```
FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90d02(const void* Data)
```

Лямбда AST · строки 2851–2851

```
2851 Захват лямбды — [&NumericProperty]
2851 Возвращает NumericProperty->GetFloatingPointPropertyValue(Data)
```

<a id="sym-892052"></a>

## FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2852 · function

```
FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90e02(void* Data, double Value)
```

Лямбда AST · строки 2852–2852

```
2852 Захват лямбды — [&NumericProperty]
2852 Вызывает NumericProperty->SetFloatingPointPropertyValue(Data, Value)
```

<a id="sym-892053"></a>

## FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2858 · function

```
FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b90f02(const void* Data)
```

Лямбда AST · строки 2858–2858

```
2858 Захват лямбды — [&NumericProperty]
2858 Возвращает NumericProperty->GetSignedIntPropertyValue(Data)
```

<a id="sym-892054"></a>

## FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b91002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2859 · function

```
FRemoteControlModule::DeserializeDeltaModificationData::__anon8ad487b91002(void* Data, int64 Value)
```

Лямбда AST · строки 2859–2859

```
2859 Захват лямбды — [&NumericProperty]
2859 Вызывает NumericProperty->SetIntPropertyValue(Data, Value)
```

<a id="sym-892055"></a>

## FRemoteControlModule::RegisterDefaultValueFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2872 · function

```
void FRemoteControlModule::RegisterDefaultValueFactoryForType(UClass * RemoteControlPropertyType,const FName PropertyName,const TSharedPtr<IRCDefaultValueFactory> & InDefaultValueFactory)
```

AST · строки 2872–2880

```
2874 Объявляет — const FString DefaultValueKey = RemoteControlPropertyType->GetName() + TEXT(".") + PropertyName.ToString();
2876 Если (!DefaultValueFactories.Contains(*DefaultValueKey))
2878   Вызывает DefaultValueFactories.Add(*DefaultValueKey, InDefaultValueFactory)
```

<a id="sym-892056"></a>

## FRemoteControlModule::UnregisterDefaultValueFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2882 · function

```
void FRemoteControlModule::UnregisterDefaultValueFactoryForType(UClass * RemoteControlPropertyType,const FName PropertyName)
```

AST · строки 2882–2887

```
2884 Объявляет — const FString DefaultValueKey = RemoteControlPropertyType->GetName() + TEXT(".") + PropertyName.ToString();
2886 Вызывает DefaultValueFactories.Remove(*DefaultValueKey)
```

<a id="sym-892057"></a>

## FRemoteControlModule::RegisterDefaultValueFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2889 · function

```
void FRemoteControlModule::RegisterDefaultValueFactories()
```

AST · строки 2889–2894

```
2892 Вызывает RegisterDefaultValueFactoryForType(ULightComponentBase::StaticClass(), GET_MEMBER_NAME_CHECKED(ULightComponentBase, Intensity), FLightIntensityDefaultValueFactory::MakeInstance())
2893 Вызывает RegisterDefaultValueFactoryForType(UMeshComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials), FOverrideMaterialsDefaultValueFactory::MakeInstance())
```

<a id="sym-892058"></a>

## FRemoteControlModule::RegisterMaskingFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2896 · function

```
void FRemoteControlModule::RegisterMaskingFactories()
```

AST · строки 2896–2906

```
2899 Вызывает RegisterMaskingFactoryForType(TBaseStructure<FVector>::Get(), FVectorMaskingFactory::MakeInstance())
2900 Вызывает RegisterMaskingFactoryForType(TBaseStructure<FVector4>::Get(), FVector4MaskingFactory::MakeInstance())
2901 Вызывает RegisterMaskingFactoryForType(TBaseStructure<FIntVector>::Get(), FIntVectorMaskingFactory::MakeInstance())
2902 Вызывает RegisterMaskingFactoryForType(TBaseStructure<FIntVector4>::Get(), FIntVector4MaskingFactory::MakeInstance())
2903 Вызывает RegisterMaskingFactoryForType(TBaseStructure<FRotator>::Get(), FRotatorMaskingFactory::MakeInstance())
2904 Вызывает RegisterMaskingFactoryForType(TBaseStructure<FColor>::Get(), FColorMaskingFactory::MakeInstance())
2905 Вызывает RegisterMaskingFactoryForType(TBaseStructure<FLinearColor>::Get(), FLinearColorMaskingFactory::MakeInstance())
```

<a id="sym-892059"></a>

## FRemoteControlModule::RegisterPropertyIdHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2908 · function

```
void FRemoteControlModule::RegisterPropertyIdHandler()
```

AST · строки 2908–2914

```
2910 Вызывает RegisterPropertyIdPropertyHandler<FBasePropertyIdHandler>()
2911 Вызывает RegisterPropertyIdPropertyHandler<FStructPropertyIdHandler>()
2912 Вызывает RegisterPropertyIdPropertyHandler<FEnumPropertyIdHandler>()
2913 Вызывает RegisterPropertyIdPropertyHandler<FObjectPropertyIdHandler>()
```

<a id="sym-892060"></a>

## FRemoteControlModule::PopulateDisallowedFunctions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2916 · function

```
void FRemoteControlModule::PopulateDisallowedFunctions()
```

AST · строки 2916–2919

```
2918 Вызывает FunctionDisallowList.Add(GetDefault<UKismetSystemLibrary>()->FindFunction(GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, LaunchURL)))
```

<a id="sym-892061"></a>

## FRemoteControlModule::CanInterceptFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2921 · function

```
bool FRemoteControlModule::CanInterceptFunction(const FRCCall & RCCall) const
```

AST · строки 2921–2947

```
2923 Если (RCCall.IsValid())
2925   Если (!RCCall.CallRef.Function.IsValid())
2927     Возвращает false
2930   Цикл — for (TFieldIterator<FProperty> It(RCCall.CallRef.Function.Get()); It; ++It)
2933     Если (It->HasAnyPropertyFlags(CPF_ReturnParm) || (It->HasAnyPropertyFlags(CPF_OutParm) && !It->HasAnyPropertyFlags(CPF_ConstParm)))
2935       Ветка препроцессора — #if WITH_EDITOR
2936         Объявляет — FString FunctionName = RCCall.CallRef.Function->GetDisplayNameText().ToString();
2937         Ветка препроцессора — #else
2938           Объявляет — FString FunctionName = RCCall.CallRef.Function->GetName();
2940       Вызывает REMOTE_CONTROL_LOG_ONCE(Log, TEXT("Function \"%s\" on object \"%s\" could not be intercepted because it contains out parameters."), *FunctionName, *RCCall.CallRef.Object->GetName())
2941       Возвращает false
2946 Возвращает true
```

<a id="sym-892062"></a>

## FRemoteControlModule::LogOnce

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 2949 · function

```
void FRemoteControlModule::LogOnce(ELogVerbosity::Type InVerbosity,const FString & LogDetails,const FString & FileName,int32 LineNumber) const
```

AST · строки 2949–3008

```
2952 Ветка препроцессора — #if !NO_LOGGING
2954   Объявляет — static FCriticalSection Cs;
2955   Объявляет — static TSet<uint32> LogHistory;
2957   Объявляет — FScopeLock Lock(&Cs);
2958   Объявляет — const FString MessageToHash = FString::Printf(TEXT("%s (File %s, Line %d)"), *LogDetails, *FileName, LineNumber);
2960   Объявляет — uint32 Hash = GetTypeHash(MessageToHash);
2961   Если (!LogHistory.Contains(Hash))
2963     Выбор ветви — switch (InVerbosity)
2965       Ветка ELogVerbosity::Fatal
2966         Вызывает UE_LOGF(LogRemoteControl, Fatal, "%ls", *LogDetails)
2967         Выходит из ближайшего цикла или switch — break;
2969       Ветка ELogVerbosity::Error
2970         Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *LogDetails)
2971         Выходит из ближайшего цикла или switch — break;
2973       Ветка ELogVerbosity::Warning
2974         Вызывает UE_LOGF(LogRemoteControl, Warning, "%ls", *LogDetails)
2975         Выходит из ближайшего цикла или switch — break;
2977       Ветка ELogVerbosity::Display
2978         Вызывает UE_LOGF(LogRemoteControl, Display, "%ls", *LogDetails)
2979         Выходит из ближайшего цикла или switch — break;
2981       Ветка ELogVerbosity::Log
2982         Вызывает UE_LOGF(LogRemoteControl, Log, "%ls", *LogDetails)
2983         Выходит из ближайшего цикла или switch — break;
2985       Ветка ELogVerbosity::Verbose
2986         Вызывает UE_LOGF(LogRemoteControl, Verbose, "%ls", *LogDetails)
2987         Выходит из ближайшего цикла или switch — break;
2989       Ветка ELogVerbosity::VeryVerbose
2990         Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "%ls", *LogDetails)
2991         Выходит из ближайшего цикла или switch — break;
2993       Ветка default
2994         Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *LogDetails)
2996         Операция — static_assert(static_cast<uint8>(ELogVerbosity::NumVerbosity) == 8, "Missing ELogVerbosity case coverage");
2998         Выходит из ближайшего цикла или switch — break;
3001     Вызывает LogHistory.Add(Hash)
3002     Если (InVerbosity == ELogVerbosity::Fatal || InVerbosity == ELogVerbosity::Error || InVerbosity == ELogVerbosity::Warning)
3004       Вызывает BroadcastError(LogDetails, InVerbosity)
```

<a id="sym-892063"></a>

## FRemoteControlModule::AddToArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3010 · function

```
bool FRemoteControlModule::AddToArrayProperty(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,TFunctionRef<int32 (FScriptArrayHelper &)> ModifyFunction)
```

AST · строки 3010–3030

```
3012 Возвращает ModifyArrayProperty(ObjectAccess, [&ObjectAccess, &Backend, &ModifyFunction](FScriptArrayHelper& ArrayHelper) { const int32 Index = ModifyFunction(ArrayHelper); if (Index == INDEX_NONE) { return false; } const FRCFieldPathSegment& LastSegment = ObjectAccess.PropertyPathInfo.GetFieldSegment(ObjectAccess.PropertyPathInfo.GetSegmentCount() - 1); FStructDeserializerPolicies Policies; Policies.PropertyFilter = [&ObjectAccess](const FProperty* CurrentProp, const FProperty* ParentProp) { return CurrentProp == ObjectAccess.Property || ParentProp != nullptr; }; return FStructDeserializer::DeserializeElement(ObjectAccess.ContainerAdress, *LastSegment.ResolvedData.Struct, Index, Backend, Policies); })
```

<a id="sym-892064"></a>

## FRemoteControlModule::AddToArrayProperty::__anon8ad487b91102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3012 · function

```
FRemoteControlModule::AddToArrayProperty::__anon8ad487b91102(FScriptArrayHelper& ArrayHelper)
```

Лямбда AST · строки 3012–3029

```
3012 Захват лямбды — [&ObjectAccess, &Backend, &ModifyFunction]
3013 Объявляет — const int32 Index = ModifyFunction(ArrayHelper);
3015 Если (Index == INDEX_NONE)
3017   Возвращает false
3020 Объявляет — const FRCFieldPathSegment& LastSegment = ObjectAccess.PropertyPathInfo.GetFieldSegment(ObjectAccess.PropertyPathInfo.GetSegmentCount() - 1);
3022 Объявляет — FStructDeserializerPolicies Policies;
3023 Записывает в Policies.PropertyFilter значение [&ObjectAccess](const FProperty* CurrentProp, const FProperty* ParentProp) { return CurrentProp == ObjectAccess.Property || ParentProp != nullptr; }
3028 Возвращает FStructDeserializer::DeserializeElement(ObjectAccess.ContainerAdress, *LastSegment.ResolvedData.Struct, Index, Backend, Policies)
```

<a id="sym-892065"></a>

## FRemoteControlModule::AddToArrayProperty::__anon8ad487b91102::__anon8ad487b91202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3024 · function

```
FRemoteControlModule::AddToArrayProperty::__anon8ad487b91102::__anon8ad487b91202(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 3024–3026

```
3023 Захват лямбды — [&ObjectAccess]
3025 Возвращает CurrentProp == ObjectAccess.Property || ParentProp != nullptr
```

<a id="sym-892066"></a>

## FRemoteControlModule::ModifyArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3032 · function

```
bool FRemoteControlModule::ModifyArrayProperty(const FRCObjectReference & ObjectAccess,TFunctionRef<bool (FScriptArrayHelper &)> ModifyFunction)
```

AST · строки 3032–3074

```
3034 Если (ObjectAccess.IsValid() && (RemoteControlUtil::IsWriteAccess(ObjectAccess.Access)) && ObjectAccess.Property.IsValid() && ObjectAccess.PropertyPathInfo.IsResolved())
3039   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ObjectAccess.Property.Get()))
3041     Ветка препроцессора — #if WITH_EDITOR
3042       Объявляет — FRCObjectReference MutableObjectReference = ObjectAccess;
3044       Объявляет — bool bGeneratedTransaction;
3045       Если (!StartPropertyTransaction(MutableObjectReference, LOCTEXT("RemoteArrayAppendTransaction", "Remote Append to Object Array Property"), bGeneratedTransaction))
3047         Возвращает false
3051     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(ObjectAccess.ContainerAdress));
3053     Объявляет — const bool bSuccess = ModifyFunction(ArrayHelper);
3055     Ветка препроцессора — #if WITH_EDITOR
3056       Вызывает SnapshotOrEndTransaction(MutableObjectReference, bGeneratedTransaction)
3058       Перебор — for (const TPair<FName, TSharedPtr<IRemoteControlPropertyFactory>>& EntityFactoryPair : EntityFactories)
3060         Вызывает EntityFactoryPair.Value->PostSetObjectProperties(MutableObjectReference.Object.Get(), bSuccess)
3064     Если (bSuccess)
3066       Вызывает RefreshEditorPostSetObjectProperties(ObjectAccess)
3069     Возвращает bSuccess
3073 Возвращает false
```

<a id="sym-892067"></a>

## FRemoteControlModule::IsFunctionAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3076 · function

```
bool FRemoteControlModule::IsFunctionAllowed(UFunction * Function)
```

AST · строки 3076–3079

```
3078 Возвращает !FunctionDisallowList.Contains(Function)
```

<a id="sym-892068"></a>

## FRemoteControlModule::EndOngoingModificationIfMismatched

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3082 · function

```
void FRemoteControlModule::EndOngoingModificationIfMismatched(uint32 TypeHash)
```

AST · строки 3082–3088

```
3084 Если (OngoingModification && GetTypeHash(*OngoingModification) != TypeHash)
3086   Вызывает TestOrFinalizeOngoingChange(true)
```

<a id="sym-892069"></a>

## FRemoteControlModule::TestOrFinalizeOngoingChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3090 · function

```
void FRemoteControlModule::TestOrFinalizeOngoingChange(bool bForceEndChange)
```

AST · строки 3090–3163

```
3092 Если (OngoingModification)
3094   Если (bForceEndChange || !OngoingModification->bWasTriggeredSinceLastPass)
3097     Если (OngoingModification->Reference.IsType<FRCObjectReference>())
3099       Объявляет — FRCObjectReference& Reference = OngoingModification->Reference.Get<FRCObjectReference>();
3100       Если (Reference.IsValid())
3102         Объявляет — FEditPropertyChain PreEditChain;
3103         Вызывает Reference.PropertyPathInfo.ToEditPropertyChain(PreEditChain)
3104         Вызывает Reference.Object->PreEditChange(PreEditChain)
3109     Если (GEditor && OngoingModification->bHasStartedTransaction)
3111       Вызывает GEditor->EndTransaction()
3114     Если (OngoingModification->Reference.IsType<FRCObjectReference>())
3116       Объявляет — const FRCObjectReference& ObjectReference = OngoingModification->Reference.Get<FRCObjectReference>();
3118       Если (UObject* const Object = ObjectReference.Object.Get())
3120         Объявляет — FPropertyChangedEvent PropertyEvent = ObjectReference.PropertyPathInfo.ToPropertyChangedEvent(EPropertyChangeType::ValueSet);
3122         Объявляет — FEditPropertyChain EditPropertyChain;
3123         Вызывает ObjectReference.PropertyPathInfo.ToEditPropertyChain(EditPropertyChain)
3125         Если (EditPropertyChain.IsEmpty())
3127           Вызывает Object->PostEditChangeProperty(PropertyEvent)
3129         Иначе
3131           Объявляет — FPropertyChangedChainEvent ChainEvent(EditPropertyChain, PropertyEvent);
3133           Объявляет — TArray<TMap<FString, int32>> ArrayIndicesPerObject;
3135           Объявляет — TMap<FString, int32> ArrayIndices;
3136           Вызывает ArrayIndices.Reserve(ObjectReference.PropertyPathInfo.Segments.Num())
3138           Перебор — for (const FRCFieldPathSegment& Segment : ObjectReference.PropertyPathInfo.Segments)
3140             Вызывает ArrayIndices.Add(Segment.Name.ToString(), Segment.ArrayIndex)
3143           Вызывает ArrayIndicesPerObject.Add(MoveTemp(ArrayIndices))
3146           Записывает в ChainEvent.ObjectIteratorIndex значение 0
3147           Вызывает ChainEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
3149           Вызывает Object->PostEditChangeChainProperty(ChainEvent)
3150           Вызывает RefreshEditorPostSetObjectProperties(ObjectReference)
3155     Вызывает OngoingModification.Reset()
3157   Иначе
3160     Записывает в OngoingModification->bWasTriggeredSinceLastPass значение false
```

<a id="sym-892070"></a>

## FRemoteControlModule::HandleEnginePostInit

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3165 · function

```
void FRemoteControlModule::HandleEnginePostInit()
```

AST · строки 3165–3169

```
3167 Вызывает CachePresets()
3168 Вызывает RegisterEditorDelegates()
```

<a id="sym-892071"></a>

## FRemoteControlModule::HandleMapPreLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3171 · function

```
void FRemoteControlModule::HandleMapPreLoad(const FString & MapName)
```

AST · строки 3171–3175

```
3173 Объявляет — constexpr bool bForceFinalizeChange = true;
3174 Вызывает TestOrFinalizeOngoingChange(bForceFinalizeChange)
```

<a id="sym-892072"></a>

## FRemoteControlModule::RegisterEditorDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3177 · function

```
void FRemoteControlModule::RegisterEditorDelegates()
```

AST · строки 3177–3193

```
3179 Если (GEditor)
3181   Вызывает GEditor->GetTimerManager()->SetTimer(OngoingChangeTimer, FTimerDelegate::CreateRaw(this, &FRemoteControlModule::TestOrFinalizeOngoingChange, false), SecondsBetweenOngoingChangeCheck, true)
3183 Иначе
3185   Записывает в FallbackOngoingChangeTimer значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([&](float DeltaTime) { TestOrFinalizeOngoingChange(false); return true; } ), SecondsBetweenOngoingChangeCheck)
```

<a id="sym-892073"></a>

## FRemoteControlModule::RegisterEditorDelegates::__anon8ad487b91302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3186 · function

```
FRemoteControlModule::RegisterEditorDelegates::__anon8ad487b91302(float DeltaTime)
```

Лямбда AST · строки 3186–3190

```
3185 Захват лямбды — [&]
3187 Вызывает TestOrFinalizeOngoingChange(false)
3189 Возвращает true
```

<a id="sym-892074"></a>

## FRemoteControlModule::UnregisterEditorDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3195 · function

```
void FRemoteControlModule::UnregisterEditorDelegates()
```

AST · строки 3195–3205

```
3197 Если (GEditor)
3199   Вызывает GEditor->GetTimerManager()->ClearTimer(OngoingChangeTimer)
3201 Иначе
3203   Вызывает FTSTicker::RemoveTicker(FallbackOngoingChangeTimer)
```

<a id="sym-892075"></a>

## FRemoteControlModule::FOngoingChange::FOngoingChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3207 · function

```
FRemoteControlModule::FOngoingChange::FOngoingChange(FRCObjectReference InReference)
```

Границы Ctags · строки 3207–3210

```
3209 Вызывает Reference.Set<FRCObjectReference>(MoveTemp(InReference))
```

<a id="sym-892076"></a>

## FRemoteControlModule::FOngoingChange::FOngoingChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3212 · function

```
FRemoteControlModule::FOngoingChange::FOngoingChange(FRCCallReference InReference)
```

Границы Ctags · строки 3212–3215

```
3214 Вызывает Reference.Set<FRCCallReference>(MoveTemp(InReference))
```

<a id="sym-892077"></a>

## FRemoteControlModule::RegisterLocalForwardingInterceptor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3219 · function

```
void FRemoteControlModule::RegisterLocalForwardingInterceptor()
```

AST · строки 3219–3226

```
3221 Если (!RCILocalForwardingInterceptor)
3223   Записывает в RCILocalForwardingInterceptor значение MakeUnique<FRemoteControlInterceptionForwardInterceptor>()
3224   Вызывает IModularFeatures::Get().RegisterModularFeature(IRemoteControlInterceptionFeatureInterceptor::GetName(), RCILocalForwardingInterceptor.Get())
```

<a id="sym-892078"></a>

## FRemoteControlModule::UnregisterLocalForwardingInterceptor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3228 · function

```
void FRemoteControlModule::UnregisterLocalForwardingInterceptor()
```

AST · строки 3228–3235

```
3230 Если (RCILocalForwardingInterceptor)
3232   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRemoteControlInterceptionFeatureInterceptor::GetName(), RCILocalForwardingInterceptor.Get())
3233   Вызывает RCILocalForwardingInterceptor.Reset()
```

<a id="sym-892079"></a>

## FRemoteControlModule::UnregisterConsoleObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 3237 · function

```
void FRemoteControlModule::UnregisterConsoleObjects()
```

AST · строки 3237–3244

```
3239 Перебор — for (IConsoleObject* ConsoleObject : ConsoleObjects)
3241   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleObject)
3243 Вызывает ConsoleObjects.Empty()
```

<a id="sym-892080"></a>

## FRemoteControlModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 22 · prototype

```
void FRemoteControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0892.md#sym-891978)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-892081"></a>

## FRemoteControlModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 23 · prototype

```
void FRemoteControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0892.md#sym-891980)

<a id="sym-892082"></a>

## FRemoteControlModule::OnPresetRegistered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 27 · prototype

```
FOnPresetRegistered & FRemoteControlModule::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0892.md#sym-891981)

Комментарий исходника

```
~ Begin IRemoteControlModule
```

<a id="sym-892083"></a>

## FRemoteControlModule::OnPresetUnregistered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 28 · prototype

```
FOnPresetUnregistered & FRemoteControlModule::OnPresetUnregistered()
```

[Разбор связанной реализации](symbols-0892.md#sym-891982)

<a id="sym-892084"></a>

## FRemoteControlModule::OnError

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 29 · prototype

```
FOnError & FRemoteControlModule::OnError()
```

[Разбор связанной реализации](symbols-0892.md#sym-891983)

<a id="sym-892085"></a>

## FRemoteControlModule::RegisterPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 30 · prototype

```
bool FRemoteControlModule::RegisterPreset(FName Name,URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0892.md#sym-891984)

<a id="sym-892086"></a>

## FRemoteControlModule::UnregisterPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 31 · prototype

```
void FRemoteControlModule::UnregisterPreset(FName Name)
```

[Разбор связанной реализации](symbols-0892.md#sym-891985)

<a id="sym-892087"></a>

## FRemoteControlModule::RegisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 32 · prototype

```
bool FRemoteControlModule::RegisterEmbeddedPreset(URemoteControlPreset * Preset,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-0892.md#sym-891986)

<a id="sym-892088"></a>

## FRemoteControlModule::UnregisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 33 · prototype

```
void FRemoteControlModule::UnregisterEmbeddedPreset(FName Name)
```

[Разбор связанной реализации](symbols-0892.md#sym-891987)

<a id="sym-892089"></a>

## FRemoteControlModule::UnregisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 34 · prototype

```
void FRemoteControlModule::UnregisterEmbeddedPreset(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0892.md#sym-891988)

<a id="sym-892090"></a>

## FRemoteControlModule::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 35 · prototype

```
bool FRemoteControlModule::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891989)

<a id="sym-892091"></a>

## FRemoteControlModule::HasDefaultValueCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 36 · prototype

```
bool FRemoteControlModule::HasDefaultValueCustomization(const UObject * InObject,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891990)

<a id="sym-892092"></a>

## FRemoteControlModule::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 37 · prototype

```
void FRemoteControlModule::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

[Разбор связанной реализации](symbols-0892.md#sym-891991)

<a id="sym-892093"></a>

## FRemoteControlModule::PerformMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 39 · prototype

```
void FRemoteControlModule::PerformMasking(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891992)

<a id="sym-892094"></a>

## FRemoteControlModule::RegisterMaskingFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 40 · prototype

```
void FRemoteControlModule::RegisterMaskingFactoryForType(UScriptStruct * RemoteControlPropertyType,const TSharedPtr<IRemoteControlMaskingFactory> & InMaskingFactory)
```

[Разбор связанной реализации](symbols-0892.md#sym-891993)

<a id="sym-892095"></a>

## FRemoteControlModule::UnregisterMaskingFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 41 · prototype

```
void FRemoteControlModule::UnregisterMaskingFactoryForType(UScriptStruct * RemoteControlPropertyType)
```

[Разбор связанной реализации](symbols-0892.md#sym-891994)

<a id="sym-892096"></a>

## FRemoteControlModule::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 42 · prototype

```
bool FRemoteControlModule::SupportsMasking(const UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891995)

<a id="sym-892097"></a>

## FRemoteControlModule::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 43 · prototype

```
bool FRemoteControlModule::SupportsMasking(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891996)

<a id="sym-892098"></a>

## FRemoteControlModule::ResolveCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 44 · prototype

```
bool FRemoteControlModule::ResolveCall(const FString & ObjectPath,const FString & FunctionName,FRCCallReference & OutCallRef,FString * OutErrorText)
```

[Разбор связанной реализации](symbols-0892.md#sym-891997)

<a id="sym-892099"></a>

## FRemoteControlModule::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 45 · prototype

```
bool FRemoteControlModule::InvokeCall(FRCCall & InCall,ERCPayloadType InPayloadType=ERCPayloadType::Json,const TArray<uint8> & InInterceptPayload=TArray<uint8> ())
```

[Разбор связанной реализации](symbols-0892.md#sym-891998)

<a id="sym-892100"></a>

## FRemoteControlModule::ResolveObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 46 · prototype

```
bool FRemoteControlModule::ResolveObject(ERCAccess AccessType,const FString & ObjectPath,const FString & PropertyName,FRCObjectReference & OutObjectRef,FString * OutErrorText=nullptr)
```

[Разбор связанной реализации](symbols-0892.md#sym-891999)

<a id="sym-892101"></a>

## FRemoteControlModule::ResolveObjectProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 47 · prototype

```
bool FRemoteControlModule::ResolveObjectProperty(ERCAccess AccessType,UObject * Object,FRCFieldPathInfo PropertyPath,FRCObjectReference & OutObjectRef,FString * OutErrorText=nullptr)
```

[Разбор связанной реализации](symbols-0892.md#sym-892000)

<a id="sym-892102"></a>

## FRemoteControlModule::GetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 48 · prototype

```
bool FRemoteControlModule::GetObjectProperties(const FRCObjectReference & ObjectAccess,IStructSerializerBackend & Backend)
```

[Разбор связанной реализации](symbols-0893.md#sym-892001)

<a id="sym-892103"></a>

## FRemoteControlModule::SetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 49 · prototype

```
bool FRemoteControlModule::SetObjectProperties(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType,const TArray<uint8> & InPayload,ERCModifyOperation Operation,const ERCModifyOperationFlags ModifyOperationFlags=ERCModifyOperationFlags::None)
```

[Разбор связанной реализации](symbols-0893.md#sym-892006)

<a id="sym-892104"></a>

## FRemoteControlModule::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 50 · prototype

```
bool FRemoteControlModule::ResetObjectProperties(const FRCObjectReference & ObjectAccess,const bool bAllowIntercept)
```

[Разбор связанной реализации](symbols-0893.md#sym-892018)

<a id="sym-892105"></a>

## FRemoteControlModule::InsertToObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 51 · prototype

```
bool FRemoteControlModule::InsertToObjectArrayProperty(int32 Index,const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType,const TArray<uint8> & InInterceptPayload)
```

[Разбор связанной реализации](symbols-0893.md#sym-892011)

<a id="sym-892106"></a>

## FRemoteControlModule::RemoveFromObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 52 · prototype

```
bool FRemoteControlModule::RemoveFromObjectArrayProperty(int32 Index,const FRCObjectReference & ObjectAccess)
```

[Разбор связанной реализации](symbols-0893.md#sym-892013)

<a id="sym-892107"></a>

## FRemoteControlModule::AppendToObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 53 · prototype

```
bool FRemoteControlModule::AppendToObjectArrayProperty(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType,const TArray<uint8> & InInterceptPayload)
```

[Разбор связанной реализации](symbols-0893.md#sym-892009)

<a id="sym-892108"></a>

## FRemoteControlModule::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 54 · prototype

```
bool FRemoteControlModule::SetPresetController(const FName PresetName,const FName ControllerName,IStructDeserializerBackend & Backend,const TArray<uint8> & InPayload,const bool bAllowIntercept)
```

[Разбор связанной реализации](symbols-0893.md#sym-892016)

<a id="sym-892109"></a>

## FRemoteControlModule::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 55 · prototype

```
bool FRemoteControlModule::SetPresetController(const FName PresetName,class URCVirtualPropertyBase * VirtualProperty,IStructDeserializerBackend & Backend,const TArray<uint8> & InPayload,const bool bAllowIntercept)
```

[Разбор связанной реализации](symbols-0893.md#sym-892017)

<a id="sym-892110"></a>

## FRemoteControlModule::ResolvePresetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 56 · prototype

```
TOptional<FExposedFunction> FRemoteControlModule::ResolvePresetFunction(const FResolvePresetFieldArgs & Args) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892019)

<a id="sym-892111"></a>

## FRemoteControlModule::ResolvePresetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 57 · prototype

```
TOptional<FExposedProperty> FRemoteControlModule::ResolvePresetProperty(const FResolvePresetFieldArgs & Args) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892020)

<a id="sym-892112"></a>

## FRemoteControlModule::ResolvePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 58 · prototype

```
URemoteControlPreset * FRemoteControlModule::ResolvePreset(FName PresetName) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892021)

<a id="sym-892113"></a>

## FRemoteControlModule::ResolvePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 59 · prototype

```
URemoteControlPreset * FRemoteControlModule::ResolvePreset(const FGuid & PresetId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892022)

<a id="sym-892114"></a>

## FRemoteControlModule::CreateTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 60 · prototype

```
URemoteControlPreset * FRemoteControlModule::CreateTransientPreset()
```

[Разбор связанной реализации](symbols-0893.md#sym-892023)

<a id="sym-892115"></a>

## FRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 61 · prototype

```
bool FRemoteControlModule::DestroyTransientPreset(FName PresetName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892024)

<a id="sym-892116"></a>

## FRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 62 · prototype

```
bool FRemoteControlModule::DestroyTransientPreset(const FGuid & PresetId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892025)

<a id="sym-892117"></a>

## FRemoteControlModule::IsPresetTransient

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 63 · prototype

```
bool FRemoteControlModule::IsPresetTransient(FName PresetName) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892026)

<a id="sym-892118"></a>

## FRemoteControlModule::IsPresetTransient

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 64 · prototype

```
bool FRemoteControlModule::IsPresetTransient(const FGuid & PresetId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892027)

<a id="sym-892119"></a>

## FRemoteControlModule::GetPresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 65 · prototype

```
void FRemoteControlModule::GetPresets(TArray<TSoftObjectPtr<URemoteControlPreset>> & OutPresets) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892028)

<a id="sym-892120"></a>

## FRemoteControlModule::GetPresetAssets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 66 · prototype

```
void FRemoteControlModule::GetPresetAssets(TArray<FAssetData> & OutPresetAssets,bool bIncludeTransient=true) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892030)

<a id="sym-892121"></a>

## FRemoteControlModule::GetEmbeddedPresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 67 · prototype

```
void FRemoteControlModule::GetEmbeddedPresets(TArray<TWeakObjectPtr<URemoteControlPreset>> & OutEmbeddedPresets) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892031)

<a id="sym-892122"></a>

## FRemoteControlModule::GetDefaultMetadataInitializers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 68 · prototype

```
const TMap<FName,FEntityMetadataInitializer> & FRemoteControlModule::GetDefaultMetadataInitializers() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892032)

<a id="sym-892123"></a>

## FRemoteControlModule::RegisterDefaultEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 69 · prototype

```
bool FRemoteControlModule::RegisterDefaultEntityMetadata(FName MetadataKey,FEntityMetadataInitializer MetadataInitializer)
```

[Разбор связанной реализации](symbols-0893.md#sym-892033)

<a id="sym-892124"></a>

## FRemoteControlModule::UnregisterDefaultEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 70 · prototype

```
void FRemoteControlModule::UnregisterDefaultEntityMetadata(FName MetadataKey)
```

[Разбор связанной реализации](symbols-0893.md#sym-892034)

<a id="sym-892125"></a>

## FRemoteControlModule::PropertySupportsRawModificationWithoutEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 71 · prototype

```
bool FRemoteControlModule::PropertySupportsRawModificationWithoutEditor(FProperty * Property,UClass * OwnerClass=nullptr) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892035)

<a id="sym-892126"></a>

## FRemoteControlModule::PropertySupportsRawModification

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 72 · prototype

```
bool FRemoteControlModule::PropertySupportsRawModification(FProperty * InProperty,const UObject * InObject,const bool bInWithEditor,FString * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892036)

<a id="sym-892127"></a>

## FRemoteControlModule::RegisterEntityFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 73 · prototype

```
void FRemoteControlModule::RegisterEntityFactory(const FName InFactoryName,const TSharedRef<IRemoteControlPropertyFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0893.md#sym-892037)

<a id="sym-892128"></a>

## FRemoteControlModule::UnregisterEntityFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 74 · prototype

```
void FRemoteControlModule::UnregisterEntityFactory(const FName InFactoryName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892038)

<a id="sym-892129"></a>

## FRemoteControlModule::BeginManualEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 75 · prototype

```
FGuid FRemoteControlModule::BeginManualEditorTransaction(const FText & InDescription,uint32 TypeHash)
```

[Разбор связанной реализации](symbols-0893.md#sym-892039)

<a id="sym-892130"></a>

## FRemoteControlModule::EndManualEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 76 · prototype

```
int32 FRemoteControlModule::EndManualEditorTransaction(const FGuid & TransactionId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892040)

<a id="sym-892131"></a>

## FRemoteControlModule::GetEntityFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 77 · function

```
const TMap<FName,TSharedPtr<IRemoteControlPropertyFactory>> & FRemoteControlModule::GetEntityFactories() const
```

Границы Ctags · строки 77–77

```
77 Возвращает EntityFactories
```

<a id="sym-892132"></a>

## FRemoteControlModule::CanBeAccessedRemotely

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 78 · prototype

```
bool FRemoteControlModule::CanBeAccessedRemotely(UObject * Object) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892041)

<a id="sym-892133"></a>

## FRemoteControlModule::GetPropertyIdHandlerFor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 79 · prototype

```
TSharedPtr<IPropertyIdHandler> FRemoteControlModule::GetPropertyIdHandlerFor(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0893.md#sym-892042)

<a id="sym-892134"></a>

## FRemoteControlModule::RegisterPropertyIdPropertyHandlerImpl

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 83 · prototype

```
void FRemoteControlModule::RegisterPropertyIdPropertyHandlerImpl(const TSharedRef<IPropertyIdHandler> & InPropertyIdPropertyHandler)
```

[Разбор связанной реализации](symbols-0893.md#sym-892043)

<a id="sym-892135"></a>

## FRemoteControlModule::RefreshEditorPostSetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 87 · prototype

```
void FRemoteControlModule::RefreshEditorPostSetObjectProperties(const FRCObjectReference & ObjectAccess)
```

[Разбор связанной реализации](symbols-0893.md#sym-892015)

Комментарий исходника

```
Refreshes Editor related visuals like location Gizmo for relevant properties (like Location of a SceneComponent)
```

<a id="sym-892136"></a>

## FRemoteControlModule::CachePresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 90 · prototype

```
void FRemoteControlModule::CachePresets() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892044)

Комментарий исходника

```
Cache all presets in the project for the ResolvePreset function.
```

<a id="sym-892137"></a>

## FRemoteControlModule::OnAssetAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 93 · prototype

```
void FRemoteControlModule::OnAssetAdded(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0893.md#sym-892045)

Комментарий исходника

```
~ Asset registry callbacks
```

<a id="sym-892138"></a>

## FRemoteControlModule::OnAssetRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 94 · prototype

```
void FRemoteControlModule::OnAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0893.md#sym-892046)

<a id="sym-892139"></a>

## FRemoteControlModule::OnAssetRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 95 · prototype

```
void FRemoteControlModule::OnAssetRenamed(const FAssetData & AssetData,const FString &)
```

[Разбор связанной реализации](symbols-0893.md#sym-892047)

<a id="sym-892140"></a>

## FRemoteControlModule::OnEmbeddedPresetRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 96 · prototype

```
void FRemoteControlModule::OnEmbeddedPresetRenamed(URemoteControlPreset * Preset)
```

Реализация для этой записи пока не установлена.

<a id="sym-892141"></a>

## FRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 99 · prototype

```
bool FRemoteControlModule::DestroyTransientPreset(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0893.md#sym-892048)

Комментарий исходника

```
Destroy a transient preset using an object reference.
```

<a id="sym-892142"></a>

## FRemoteControlModule::DeserializeDeltaModificationData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 110 · prototype

```
bool FRemoteControlModule::DeserializeDeltaModificationData(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCModifyOperation Operation,TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0893.md#sym-892049)

Комментарий исходника

```
Deserialize data for a non-EQUAL modification request and apply the operation to the resulting data.

@param ObjectAccess Data about the object/property for which modification was requested.
@param Backend Deserialization backend for the modification request.
@param Operation Type of operation to apply to the value.
@param OutData Buffer used to deserialize data from the backend and contain the result value.
@return True if the data was successfully deserialized and modified.
```

<a id="sym-892143"></a>

## FRemoteControlModule::RegisterDefaultValueFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 115 · prototype

```
void FRemoteControlModule::RegisterDefaultValueFactoryForType(UClass * RemoteControlPropertyType,const FName PropertyName,const TSharedPtr<IRCDefaultValueFactory> & InDefaultValueFactory)
```

[Разбор связанной реализации](symbols-0893.md#sym-892055)

Комментарий исходника

```
Register a default factory to handle that default value for the supported properties.
```

<a id="sym-892144"></a>

## FRemoteControlModule::UnregisterDefaultValueFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 120 · prototype

```
void FRemoteControlModule::UnregisterDefaultValueFactoryForType(UClass * RemoteControlPropertyType,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892056)

Комментарий исходника

```
Unregister a previously registered default value factory.
```

<a id="sym-892145"></a>

## FRemoteControlModule::RegisterDefaultValueFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 125 · prototype

```
void FRemoteControlModule::RegisterDefaultValueFactories()
```

[Разбор связанной реализации](symbols-0893.md#sym-892057)

Комментарий исходника

```
Register(s) default value factories of supported types.
```

<a id="sym-892146"></a>

## FRemoteControlModule::RegisterMaskingFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 130 · prototype

```
void FRemoteControlModule::RegisterMaskingFactories()
```

[Разбор связанной реализации](symbols-0893.md#sym-892058)

Комментарий исходника

```
Register(s) masking factories of supported types.
```

<a id="sym-892147"></a>

## FRemoteControlModule::RegisterPropertyIdHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 135 · prototype

```
void FRemoteControlModule::RegisterPropertyIdHandler()
```

[Разбор связанной реализации](symbols-0893.md#sym-892059)

Комментарий исходника

```
Register(s) masking factories of supported types.
```

<a id="sym-892148"></a>

## FRemoteControlModule::PopulateDisallowedFunctions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 140 · prototype

```
void FRemoteControlModule::PopulateDisallowedFunctions()
```

[Разбор связанной реализации](symbols-0893.md#sym-892060)

Комментарий исходника

```
Populate the list of functions that cannot be called remotely.
```

<a id="sym-892149"></a>

## FRemoteControlModule::CanInterceptFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 145 · prototype

```
bool FRemoteControlModule::CanInterceptFunction(const FRCCall & RCCall) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892061)

Комментарий исходника

```
Whether function can be intercepted by a remote control interceptor.
```

<a id="sym-892150"></a>

## FRemoteControlModule::LogOnce

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 150 · prototype

```
void FRemoteControlModule::LogOnce(ELogVerbosity::Type InVerbosity,const FString & LogDetails,const FString & FileName,int32 LineNumber) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892062)

Комментарий исходника

```
Used to log once per program execution. Called by the REMOTE_CONTROL_LOG_ONCE macro.
```

<a id="sym-892151"></a>

## FRemoteControlModule::AddToArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 159 · prototype

```
bool FRemoteControlModule::AddToArrayProperty(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,TFunctionRef<int32 (FScriptArrayHelper &)> ModifyFunction)
```

[Разбор связанной реализации](symbols-0893.md#sym-892063)

Комментарий исходника

```
Add an item to an array property, handling transactions and editor events automatically.
@param ObjectAccess Reference to the array property to be modified.
@param Backend Deserialization backend for the value to be added to the array. This will be deserialized into the array at the index provided by ModifyFunction.
@param ModifyFunction Function which takes an array helper, attempts to modify the array, and returns the index of the new item (or INDEX_NONE if the request is invalid).
```

<a id="sym-892152"></a>

## FRemoteControlModule::ModifyArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 166 · prototype

```
bool FRemoteControlModule::ModifyArrayProperty(const FRCObjectReference & ObjectAccess,TFunctionRef<bool (FScriptArrayHelper &)> ModifyFunction)
```

[Разбор связанной реализации](symbols-0893.md#sym-892066)

Комментарий исходника

```
Modify an array property, handling transactions and editor events automatically.
@param ObjectAccess Reference to the array property to be modified.
@param ModifyFunction Function which takes an array helper, attempts to modify the array, and returns true if the request was valid.
```

<a id="sym-892153"></a>

## FRemoteControlModule::IsFunctionAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 169 · prototype

```
bool FRemoteControlModule::IsFunctionAllowed(UFunction * Function)
```

[Разбор связанной реализации](symbols-0893.md#sym-892067)

Комментарий исходника

```
Returns whether the function is allowed to be called remotely.
```

<a id="sym-892154"></a>

## FRemoteControlModule::StartPropertyTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 180 · prototype

```
bool FRemoteControlModule::StartPropertyTransaction(FRCObjectReference & ObjectReference,const FText & InChangeDescription,bool & bOutGeneratedTransaction)
```

[Разбор связанной реализации](symbols-0893.md#sym-892004)

Комментарий исходника

```
Create a transaction to modify an object's property, taking into account any ongoing transactions before this one.
@param ObjectReference A reference to the object to be modified.
@param InChangeDescription The description of the transaction to be created.
@param bOutGeneratedTransaction Set to true if a transaction needed to be created, else false.
@return true if the property is ready to be modified, else false.
```

<a id="sym-892155"></a>

## FRemoteControlModule::SnapshotOrEndTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 188 · prototype

```
void FRemoteControlModule::SnapshotOrEndTransaction(FRCObjectReference & ObjectReference,bool bGeneratedTransaction)
```

[Разбор связанной реализации](symbols-0893.md#sym-892005)

Комментарий исходника

```
Depending on transaction mode, either snapshot the object to the transaction buffer or end the transaction.
This should be called after StartPropertyTransaction and then modifying the object's properties.
@param ObjectReference A reference to the object to be modified.
@param bGeneratedTransaction The value of bOutGeneratedTransaction provided by StartPropertyTransaction.
```

<a id="sym-892156"></a>

## FRemoteControlModule::EndOngoingModificationIfMismatched

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 194 · prototype

```
void FRemoteControlModule::EndOngoingModificationIfMismatched(uint32 TypeHash)
```

[Разбор связанной реализации](symbols-0893.md#sym-892068)

Комментарий исходника

```
End the ongoing modification if one exists and is a mismatch for the new object to edit.
@param TypeHash The type hash of the object we want to modify after this check.
```

<a id="sym-892157"></a>

## FRemoteControlModule::TestOrFinalizeOngoingChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 197 · prototype

```
void FRemoteControlModule::TestOrFinalizeOngoingChange(bool bForceEndChange=false)
```

[Разбор связанной реализации](symbols-0893.md#sym-892069)

Комментарий исходника

```
Finalize an ongoing change, triggering post edit change on the tracked object.
```

<a id="sym-892158"></a>

## FRemoteControlModule::HandleMapPreLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 200 · prototype

```
void FRemoteControlModule::HandleMapPreLoad(const FString & MapName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892071)

Комментарий исходника

```
End ongoing change on map preload.
```

<a id="sym-892159"></a>

## FRemoteControlModule::HandleEnginePostInit

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 203 · prototype

```
void FRemoteControlModule::HandleEnginePostInit()
```

[Разбор связанной реализации](symbols-0893.md#sym-892070)

Комментарий исходника

```
Callback to handle registering delegates once the engine has finished its startup.
```

<a id="sym-892160"></a>

## FRemoteControlModule::RegisterEditorDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 206 · prototype

```
void FRemoteControlModule::RegisterEditorDelegates()
```

[Разбор связанной реализации](symbols-0893.md#sym-892072)

Комментарий исходника

```
~ Register/Unregister editor delegates.
```

<a id="sym-892161"></a>

## FRemoteControlModule::UnregisterEditorDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 207 · prototype

```
void FRemoteControlModule::UnregisterEditorDelegates()
```

[Разбор связанной реализации](symbols-0893.md#sym-892074)

<a id="sym-892162"></a>

## FRemoteControlModule::RegisterLocalForwardingInterceptor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 212 · prototype

```
void FRemoteControlModule::RegisterLocalForwardingInterceptor()
```

[Разбор связанной реализации](symbols-0893.md#sym-892077)

Комментарий исходника

```
Registers the local forwarding interceptor.
```

<a id="sym-892163"></a>

## FRemoteControlModule::UnregisterLocalForwardingInterceptor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 215 · prototype

```
void FRemoteControlModule::UnregisterLocalForwardingInterceptor()
```

[Разбор связанной реализации](symbols-0893.md#sym-892078)

Комментарий исходника

```
Unregisters the local forwarding interceptor.
```

<a id="sym-892164"></a>

## FRemoteControlModule::UnregisterConsoleObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 218 · prototype

```
void FRemoteControlModule::UnregisterConsoleObjects()
```

[Разбор связанной реализации](symbols-0893.md#sym-892079)

Комментарий исходника

```
Unregisters the console objects from the console manager.
```

<a id="sym-892165"></a>

## FRemoteControlModule::FOngoingChange::FOngoingChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 264 · prototype

```
FRemoteControlModule::FOngoingChange::FOngoingChange(FRCObjectReference InReference)
```

[Разбор связанной реализации](symbols-0893.md#sym-892075)

<a id="sym-892166"></a>

## FRemoteControlModule::FOngoingChange::FOngoingChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 265 · prototype

```
FRemoteControlModule::FOngoingChange::FOngoingChange(FRCCallReference InReference)
```

[Разбор связанной реализации](symbols-0893.md#sym-892076)

<a id="sym-892167"></a>

## FRemoteControlModule::GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.h, строка 267 · function

```
uint32 FRemoteControlModule::GetTypeHash(const FOngoingChange & Modification)
```

AST · строки 267–277

```
269 Если (Modification.Reference.IsType<FRCObjectReference>())
271   Возвращает GetTypeHash(Modification.Reference.Get<FRCObjectReference>())
273 Иначе
275   Возвращает GetTypeHash(Modification.Reference.Get<FRCCallReference>())
```

<a id="sym-892168"></a>

## __anon37723ca60111::FindCommonBase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 63 · function

```
UClass * __anon37723ca60111::FindCommonBase(const TArray<UObject * > & ObjectsToTest)
```

AST · строки 63–69

```
65 Объявляет — TArray<UClass*> Classes;
66 Вызывает Classes.Reserve(ObjectsToTest.Num())
67 Вызывает Algo::TransformIf(ObjectsToTest, Classes, [](const UObject* Object) { return !!Object; }, [](const UObject* Object) { return Object->GetClass(); })
68 Возвращает UClass::FindCommonBase(Classes)
```

<a id="sym-892169"></a>

## __anon37723ca60111::FindCommonBase::__anon37723ca60202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 67 · function

```
__anon37723ca60111::FindCommonBase::__anon37723ca60202(const UObject* Object)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-892169)

<a id="sym-892170"></a>

## __anon37723ca60111::FindCommonBase::__anon37723ca60302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 67 · function

```
__anon37723ca60111::FindCommonBase::__anon37723ca60302(const UObject* Object)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-892170)

<a id="sym-892171"></a>

## __anon37723ca60111::MakeUniqueName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 72 · function

```
FName __anon37723ca60111::MakeUniqueName(FName InBase,TFunctionRef<bool (FName)> NamePoolContains,const FString & InSeparatorLeft=TEXT (" ("),const FString & InSeparatorRight=TEXT (")"))
```

AST · строки 72–93

```
75 Если (!NamePoolContains(InBase))
77   Возвращает InBase
81 Цикл — for (uint32 Index = 1; Index < 1000; ++Index)
83   Объявляет — const FName Candidate = FName(*FString::Printf(TEXT("%s%s%d%s"), *InBase.ToString(), *InSeparatorLeft, Index, *InSeparatorRight));
84   Если (!NamePoolContains(Candidate))
86     Возвращает Candidate
91 Вызывает checkNoEntry()
92 Возвращает NAME_None
```

<a id="sym-892172"></a>

## __anon37723ca60111::GenerateExposedFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 95 · function

```
FName __anon37723ca60111::GenerateExposedFieldLabel(const FString & FieldName,UObject * FieldOwner)
```

AST с фрагментами · строки 95–121

```
97 Объявляет — FName OutputName;
99 Если (ensure(FieldOwner))
101   Объявляет — FString ObjectName;
102   Ветка препроцессора — #if WITH_EDITOR
103     Если (AActor* Actor = Cast<AActor>(FieldOwner))
105       Записывает в ObjectName значение Actor->GetActorLabel()
107     Иначе
107       Если (UActorComponent* Component = Cast<UActorComponent>(FieldOwner))
109         Записывает в ObjectName значение Component->GetOwner()->GetActorLabel()
111     Фрагмент с неоднозначным синтаксисом — else
115   Записывает в ObjectName значение FieldOwner->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) ? FieldOwner->GetClass()->GetName() : FieldOwner->GetName()
118   Записывает в OutputName значение *FString::Printf(TEXT("%s"), *FieldName)
120 Возвращает OutputName
```

<a id="sym-892173"></a>

## __anon37723ca60111::GetLaunchConfiguration

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 130 · function

```
ELaunchConfiguration __anon37723ca60111::GetLaunchConfiguration()
```

AST · строки 130–146

```
132 Объявляет — ELaunchConfiguration CurrentConfiguration = ELaunchConfiguration::Packaged;
134 Ветка препроцессора — #if WITH_EDITOR
135   Если (GEditor)
137     Записывает в CurrentConfiguration значение ELaunchConfiguration::Editor
139   Иначе
141     Записывает в CurrentConfiguration значение ELaunchConfiguration::DashGame
145 Возвращает CurrentConfiguration
```

<a id="sym-892174"></a>

## __anon37723ca60111::RehashMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 149 · function

```
void __anon37723ca60111::RehashMap(TMap<FGuid,InValueType> & InOutMapToRehash,const TMap<FGuid,FGuid> & InGuidMap)
```

AST · строки 149–160

```
151 Объявляет — TMap<FGuid, InValueType> RehashedMap;
152 Вызывает RehashedMap.Reserve(InOutMapToRehash.Num())
154 Перебор — for (TPair<FGuid, InValueType>& Entry : InOutMapToRehash)
156   Вызывает RehashedMap.Add(InGuidMap.Contains(Entry.Key) ? InGuidMap[Entry.Key] : Entry.Key, MoveTemp(Entry.Value))
159 Записывает в InOutMapToRehash значение MoveTemp(RehashedMap)
```

<a id="sym-892175"></a>

## __anon37723ca60111::RehashSet

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 162 · function

```
void __anon37723ca60111::RehashSet(TSet<FGuid> & InOutSetToRehash,const TMap<FGuid,FGuid> & InGuidMap)
```

AST · строки 162–171

```
164 Объявляет — TSet<FGuid> RehashedSet;
165 Вызывает RehashedSet.Reserve(InOutSetToRehash.Num())
166 Перебор — for (const FGuid& Key : InOutSetToRehash)
168   Вызывает RehashedSet.Add(InGuidMap.Contains(Key) ? InGuidMap[Key] : Key)
170 Записывает в InOutSetToRehash значение MoveTemp(RehashedSet)
```

<a id="sym-892176"></a>

## FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 174 · function

```
FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs()
```

AST · строки 174–177

```
175 Инициализирует — : GroupId(DefaultGroupId)
176 Пустое тело функции.
```

<a id="sym-892177"></a>

## FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 179 · function

```
FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs(FString InLabel,FGuid InGroupId,bool bEnableEditCondition)
```

AST · строки 179–184

```
180 Инициализирует — : Label(MoveTemp(InLabel)) , GroupId(MoveTemp(InGroupId)) , bEnableEditCondition(bEnableEditCondition)
183 Пустое тело функции.
```

<a id="sym-892178"></a>

## FRCPresetGuidRenewGuard::FRCPresetGuidRenewGuard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 186 · function

```
FRCPresetGuidRenewGuard::FRCPresetGuidRenewGuard()
```

AST · строки 186–190

```
188 Записывает в bPreviousValue значение bAllowPresetGuidRenewal
189 Записывает в bAllowPresetGuidRenewal значение false
```

<a id="sym-892179"></a>

## FRCPresetGuidRenewGuard::~FRCPresetGuidRenewGuard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 192 · function

```
FRCPresetGuidRenewGuard::~FRCPresetGuidRenewGuard()
```

Выполняет присваивание bAllowPresetGuidRenewal из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в bAllowPresetGuidRenewal значение bPreviousValue
```

<a id="sym-892180"></a>

## FRCPresetGuidRenewGuard::IsAllowingPresetGuidRenewal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 197 · function

```
bool FRCPresetGuidRenewGuard::IsAllowingPresetGuidRenewal()
```

AST · строки 197–200

```
199 Возвращает bAllowPresetGuidRenewal
```

<a id="sym-892181"></a>

## FRemoteControlPresetGroup::GetFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 202 · function

```
const TArray<FGuid> & FRemoteControlPresetGroup::GetFields() const
```

Границы Ctags · строки 202–205

```
204 Возвращает Fields
```

<a id="sym-892182"></a>

## FRemoteControlPresetGroup::AccessFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 207 · function

```
TArray<FGuid> & FRemoteControlPresetGroup::AccessFields()
```

Границы Ctags · строки 207–210

```
209 Возвращает Fields
```

<a id="sym-892183"></a>

## FRemoteControlPresetLayout::FRemoteControlPresetLayout

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 212 · function

```
FRemoteControlPresetLayout::FRemoteControlPresetLayout(URemoteControlPreset * OwnerPreset)
```

AST · строки 212–216

```
213 Инициализирует — : Owner(OwnerPreset)
215 Вызывает Groups.Emplace(NAME_DefaultLayoutGroup, DefaultGroupId)
```

<a id="sym-892184"></a>

## FRemoteControlPresetLayout::GetDefaultGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 218 · function

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::GetDefaultGroup()
```

Границы Ctags · строки 218–228

```
220 Если (FRemoteControlPresetGroup* Group = GetGroup(DefaultGroupId))
222   Возвращает *Group
224 Иначе
226   Возвращает CreateGroupInternal(NAME_DefaultLayoutGroup, DefaultGroupId)
```

<a id="sym-892185"></a>

## FRemoteControlPresetLayout::IsDefaultGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 230 · function

```
bool FRemoteControlPresetLayout::IsDefaultGroup(FGuid GroupId) const
```

Результат определяет оператор == для левого операнда GroupId и правого операнда DefaultGroupId.

AST · строки 230–233

```
232 Возвращает GroupId == DefaultGroupId
```

<a id="sym-892186"></a>

## FRemoteControlPresetLayout::GetTagColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 235 · function

```
FLinearColor FRemoteControlPresetLayout::GetTagColor(FGuid GroupId)
```

AST · строки 235–248

```
237 Если (IsDefaultGroup(GroupId))
239   Возвращает FLinearColor::Transparent
242 Если (FRemoteControlPresetGroup* Group = GetGroup(GroupId))
244   Возвращает Group->TagColor
247 Возвращает FLinearColor::White
```

<a id="sym-892187"></a>

## FRemoteControlPresetLayout::GetGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 250 · function

```
FRemoteControlPresetGroup * FRemoteControlPresetLayout::GetGroup(FGuid GroupId)
```

AST · строки 250–253

```
252 Возвращает Groups.FindByPredicate([GroupId](const FRemoteControlPresetGroup& Group) { return Group.Id == GroupId; })
```

<a id="sym-892188"></a>

## FRemoteControlPresetLayout::GetGroup::__anon37723ca60402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 252 · function

```
FRemoteControlPresetLayout::GetGroup::__anon37723ca60402(const FRemoteControlPresetGroup& Group)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [GroupId]
252 Возвращает Group.Id == GroupId
```

<a id="sym-892189"></a>

## FRemoteControlPresetLayout::GetGroupByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 255 · function

```
FRemoteControlPresetGroup * FRemoteControlPresetLayout::GetGroupByName(FName GroupName)
```

AST · строки 255–258

```
257 Возвращает Groups.FindByPredicate([GroupName](const FRemoteControlPresetGroup& Group) { return Group.Name == GroupName; })
```

<a id="sym-892190"></a>

## FRemoteControlPresetLayout::GetGroupByName::__anon37723ca60502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 257 · function

```
FRemoteControlPresetLayout::GetGroupByName::__anon37723ca60502(const FRemoteControlPresetGroup& Group)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [GroupName]
257 Возвращает Group.Name == GroupName
```

<a id="sym-892191"></a>

## FRemoteControlPresetLayout::CreateGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 260 · function

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::CreateGroup(FName GroupName,FGuid GroupId)
```

Границы Ctags · строки 260–275

```
262 Объявляет — FRemoteControlPresetGroup& Group = Groups.Emplace_GetRef(GroupName, GroupId);
263 Вызывает Owner->CacheLayoutData()
264 Вызывает OnGroupAddedDelegate.Broadcast(Group)
266 Вызывает FRCTransactionListenerHelper<FRemoteControlPresetGroup>(ERCTransaction::Undo, Owner->GetPresetId(), OnGroupDeleted(), Group)
267 Вызывает FRCTransactionListenerHelper<const FRemoteControlPresetGroup&>(ERCTransaction::Redo, Owner->GetPresetId(), OnGroupAdded(), Group)
269 Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
271 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
272 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
274 Возвращает Group
```

<a id="sym-892192"></a>

## FRemoteControlPresetLayout::CreateGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 277 · function

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::CreateGroup(FName GroupName)
```

Границы Ctags · строки 277–285

```
279 Если (GroupName == NAME_None)
281   Записывает в GroupName значение NAME_DefaultNewGroup
284 Возвращает CreateGroupInternal(MakeUniqueName(GroupName, [this](FName Candidate) { return !!GetGroupByName(Candidate); }), FGuid::NewGuid())
```

<a id="sym-892193"></a>

## FRemoteControlPresetLayout::CreateGroup::__anon37723ca60602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 284 · function

```
FRemoteControlPresetLayout::CreateGroup::__anon37723ca60602(FName Candidate)
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [this]
284 Возвращает !!GetGroupByName(Candidate)
```

<a id="sym-892194"></a>

## FRemoteControlPresetLayout::FindGroupFromField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 287 · function

```
FRemoteControlPresetGroup * FRemoteControlPresetLayout::FindGroupFromField(FGuid FieldId)
```

AST · строки 287–295

```
289 Если (FRCCachedFieldData* CachedData = Owner->FieldCache.Find(FieldId))
291   Возвращает GetGroup(CachedData->LayoutGroupId)
294 Возвращает nullptr
```

<a id="sym-892195"></a>

## FRemoteControlPresetLayout::SwapGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 297 · function

```
void FRemoteControlPresetLayout::SwapGroups(FGuid OriginGroupId,FGuid TargetGroupId)
```

AST · строки 297–337

```
299 Объявляет — FRemoteControlPresetGroup* OriginGroup = GetGroup(OriginGroupId);
300 Объявляет — FRemoteControlPresetGroup* TargetGroup = GetGroup(TargetGroupId);
302 Если (OriginGroup && TargetGroup)
304   Объявляет — int32 OriginGroupIndex = Groups.IndexOfByKey(*OriginGroup);
305   Объявляет — int32 TargetGroupIndex = Groups.IndexOfByKey(*TargetGroup);
307   Если (TargetGroupIndex > OriginGroupIndex)
309     Обновляет TargetGroupIndex операцией += с 1
311   Иначе
313     Обновляет OriginGroupIndex операцией += с 1
316   Объявляет — TArray<FGuid> GroupIdsBeforeTransaction;
317   Вызывает GroupIdsBeforeTransaction.Reserve(Groups.Num())
318   Вызывает Algo::Transform(Groups, GroupIdsBeforeTransaction, &FRemoteControlPresetGroup::Id)
319   Вызывает FRCTransactionListenerHelper<const TArray<FGuid>&>(ERCTransaction::Undo, Owner->GetPresetId(), OnGroupOrderChanged(), GroupIdsBeforeTransaction)
321   Вызывает Groups.Insert(FRemoteControlPresetGroup{ *OriginGroup }, TargetGroupIndex)
322   Вызывает Groups.Swap(TargetGroupIndex, OriginGroupIndex)
323   Вызывает Groups.RemoveAt(OriginGroupIndex)
325   Объявляет — TArray<FGuid> GroupIds;
326   Вызывает GroupIds.Reserve(Groups.Num())
327   Вызывает Algo::Transform(Groups, GroupIds, &FRemoteControlPresetGroup::Id)
328   Вызывает OnGroupOrderChangedDelegate.Broadcast(GroupIds)
330   Вызывает FRCTransactionListenerHelper<const TArray<FGuid>&>(ERCTransaction::Redo, Owner->GetPresetId(), OnGroupOrderChanged(), GroupIds)
332   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
334   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
335   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892196"></a>

## FRemoteControlPresetLayout::SwapFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 339 · function

```
void FRemoteControlPresetLayout::SwapFields(const FFieldSwapArgs & InFieldSwapArgs)
```

AST · строки 339–427

```
341 Объявляет — FRemoteControlPresetGroup* DragOriginGroup = GetGroup(InFieldSwapArgs.OriginGroupId);
342 Объявляет — FRemoteControlPresetGroup* DragTargetGroup = GetGroup(InFieldSwapArgs.TargetGroupId);
344 Если (!DragOriginGroup || !DragTargetGroup || InFieldSwapArgs.DraggedFieldsIds.Num() < 1)
346   Завершает вызов без значения
349 Объявляет — int32 DragOriginFieldIndex = DragOriginGroup->AccessFields().IndexOfByKey(InFieldSwapArgs.DraggedFieldsIds[0]);
350 Объявляет — int32 DragTargetInitialFieldIndex = DragTargetGroup->AccessFields().IndexOfByKey(InFieldSwapArgs.TargetFieldId);
352 Если (DragOriginFieldIndex == INDEX_NONE)
354   Завершает вызов без значения
357 Если (InFieldSwapArgs.OriginGroupId == InFieldSwapArgs.TargetGroupId && DragTargetInitialFieldIndex != INDEX_NONE)
360   Объявляет — TArray<FGuid>& Fields = DragTargetGroup->AccessFields();
362   Вызывает FRCTransactionListenerHelper<const FGuid&, const TArray<FGuid>&>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldOrderChanged(), InFieldSwapArgs.TargetGroupId, Fields)
364   Объявляет — int32 TargetFieldOffset = 0;
365   Объявляет — int32 DragOriginSelectedFieldIndex = Fields.IndexOfByKey(InFieldSwapArgs.DraggedFieldsIds[0]);
366   Объявляет — int32 DragTargetFieldIndex = Fields.IndexOfByKey(InFieldSwapArgs.TargetFieldId);
367   Объявляет — const bool bInitialTargetIsGreaterThanOrigin = DragTargetFieldIndex >= DragOriginSelectedFieldIndex;
368   Перебор — for (FGuid SelectedField : InFieldSwapArgs.DraggedFieldsIds)
370     Записывает в DragOriginSelectedFieldIndex значение Fields.IndexOfByKey(SelectedField)
371     Записывает в DragTargetFieldIndex значение Fields.IndexOfByKey(InFieldSwapArgs.TargetFieldId)
372     Если (DragTargetFieldIndex == DragOriginSelectedFieldIndex)
374       Переходит к следующей итерации — continue;
376     Если (bInitialTargetIsGreaterThanOrigin)
378       Операция — TargetFieldOffset++
379       Обновляет DragTargetFieldIndex операцией += с TargetFieldOffset
381     Если (DragTargetFieldIndex < DragOriginSelectedFieldIndex)
383       Обновляет DragOriginSelectedFieldIndex операцией += с 1
385     Вызывает Fields.Insert(SelectedField, DragTargetFieldIndex)
386     Вызывает Fields.Swap(DragTargetFieldIndex, DragOriginSelectedFieldIndex)
387     Вызывает Fields.RemoveAt(DragOriginSelectedFieldIndex)
390   Вызывает Owner->CacheLayoutData()
391   Вызывает OnFieldOrderChangedDelegate.Broadcast(InFieldSwapArgs.TargetGroupId, Fields)
392   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
394   Вызывает FRCTransactionListenerHelper<const FGuid&, const TArray<FGuid>&>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldOrderChanged(), InFieldSwapArgs.TargetGroupId, Fields)
396   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
397   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
399 Иначе
402   Цикл — for (int32 Index = InFieldSwapArgs.DraggedFieldsIds.Num() - 1; Index >= 0; --Index)
404     Объявляет — TArray<FGuid>& Fields = DragOriginGroup->AccessFields();
405     Записывает в DragOriginFieldIndex значение Fields.IndexOfByKey(InFieldSwapArgs.DraggedFieldsIds[Index])
407     Вызывает DragOriginGroup->AccessFields().RemoveAt(DragOriginFieldIndex)
409     Записывает в DragTargetInitialFieldIndex значение DragTargetInitialFieldIndex == INDEX_NONE ? 0 : DragTargetInitialFieldIndex
410     Вызывает DragTargetGroup->AccessFields().Insert(InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
412     Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldDeleted(), InFieldSwapArgs.TargetGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
413     Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldAdded(), InFieldSwapArgs.OriginGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragOriginFieldIndex)
415     Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldDeleted(), InFieldSwapArgs.OriginGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragOriginFieldIndex)
416     Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldAdded(), InFieldSwapArgs.TargetGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
418     Вызывает Owner->CacheLayoutData()
419     Вызывает OnFieldDeletedDelegate.Broadcast(InFieldSwapArgs.OriginGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragOriginFieldIndex)
420     Вызывает OnFieldAddedDelegate.Broadcast(InFieldSwapArgs.TargetGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
421     Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
423     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
424     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892197"></a>

## FRemoteControlPresetLayout::SwapFieldsDefaultGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 429 · function

```
void FRemoteControlPresetLayout::SwapFieldsDefaultGroup(const FFieldSwapArgs & InFieldSwapArgs,const FGuid InFieldRealGroup,TArray<FGuid> InEntities)
```

AST · строки 429–521

```
431 Объявляет — FRemoteControlPresetGroup* DragOriginGroup = GetGroup(InFieldRealGroup);
432 Объявляет — FRemoteControlPresetGroup* DragTargetGroup = GetGroup(InFieldSwapArgs.TargetGroupId);
434 Если (!DragOriginGroup || !DragTargetGroup || InFieldSwapArgs.DraggedFieldsIds.Num() < 1)
436   Завершает вызов без значения
439 Объявляет — int32 DragOriginFieldIndex = InEntities.IndexOfByKey(InFieldSwapArgs.DraggedFieldsIds[0]);
440 Объявляет — int32 DragTargetInitialFieldIndex = InEntities.IndexOfByKey(InFieldSwapArgs.TargetFieldId);
442 Если (DragOriginFieldIndex == INDEX_NONE)
444   Завершает вызов без значения
447 Если (DragTargetInitialFieldIndex != INDEX_NONE)
450   Объявляет — TArray<FGuid>& Fields = InEntities;
452   Вызывает FRCTransactionListenerHelper<const FGuid&, const TArray<FGuid>&>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldOrderChanged(), InFieldSwapArgs.TargetGroupId, Fields)
454   Объявляет — int32 TargetFieldOffset = 0;
455   Объявляет — int32 DragOriginSelectedFieldIndex = InEntities.IndexOfByKey(InFieldSwapArgs.DraggedFieldsIds[0]);
456   Объявляет — int32 DragTargetFieldIndex = InEntities.IndexOfByKey(InFieldSwapArgs.TargetFieldId);
457   Объявляет — const bool bInitialTargetIsGreaterThanOrigin = DragTargetFieldIndex >= DragOriginSelectedFieldIndex;
458   Перебор — for (FGuid SelectedField : InFieldSwapArgs.DraggedFieldsIds)
460     Записывает в DragOriginSelectedFieldIndex значение InEntities.IndexOfByKey(SelectedField)
461     Записывает в DragTargetFieldIndex значение InEntities.IndexOfByKey(InFieldSwapArgs.TargetFieldId)
462     Если (DragTargetFieldIndex == DragOriginSelectedFieldIndex)
464       Переходит к следующей итерации — continue;
466     Если (bInitialTargetIsGreaterThanOrigin)
468       Операция — TargetFieldOffset++
469       Обновляет DragTargetFieldIndex операцией += с TargetFieldOffset
471     Если (DragTargetFieldIndex < DragOriginSelectedFieldIndex)
473       Обновляет DragOriginSelectedFieldIndex операцией += с 1
475     Вызывает Fields.Insert(SelectedField, DragTargetFieldIndex)
476     Вызывает Fields.Swap(DragTargetFieldIndex, DragOriginSelectedFieldIndex)
477     Вызывает Fields.RemoveAt(DragOriginSelectedFieldIndex)
480   Вызывает Owner->CacheLayoutData()
481   Вызывает OnFieldOrderChangedDelegate.Broadcast(GetDefaultGroup().Id, Fields)
482   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
484   Вызывает FRCTransactionListenerHelper<const FGuid&, const TArray<FGuid>&>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldOrderChanged(), InFieldSwapArgs.TargetGroupId, Fields)
486   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
487   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
489 Иначе
489   Если (!IsDefaultGroup(DragTargetGroup->Id))
492     Цикл — for (int32 Index = InFieldSwapArgs.DraggedFieldsIds.Num() - 1; Index >= 0; --Index)
494       Если (DragTargetGroup->AccessFields().Contains(InFieldSwapArgs.DraggedFieldsIds[Index]))
497         Переходит к следующей итерации — continue;
499       Записывает в DragOriginFieldIndex значение InEntities.IndexOfByKey(InFieldSwapArgs.DraggedFieldsIds[Index])
501       Вызывает DragOriginGroup->AccessFields().RemoveSwap(InFieldSwapArgs.DraggedFieldsIds[Index], EAllowShrinking::Yes)
503       Записывает в DragTargetInitialFieldIndex значение DragTargetInitialFieldIndex == INDEX_NONE ? 0 : DragTargetInitialFieldIndex
504       Вызывает DragTargetGroup->AccessFields().Insert(InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
506       Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldDeleted(), InFieldSwapArgs.TargetGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
507       Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldAdded(), InFieldSwapArgs.OriginGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragOriginFieldIndex)
509       Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldDeleted(), InFieldSwapArgs.OriginGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragOriginFieldIndex)
510       Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldAdded(), InFieldSwapArgs.TargetGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
512       Вызывает Owner->CacheLayoutData()
513       Вызывает OnFieldDeletedDelegate.Broadcast(InFieldSwapArgs.OriginGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragOriginFieldIndex)
514       Вызывает OnFieldAddedDelegate.Broadcast(InFieldSwapArgs.TargetGroupId, InFieldSwapArgs.DraggedFieldsIds[Index], DragTargetInitialFieldIndex)
515       Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
517       Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
518       Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892198"></a>

## FRemoteControlPresetLayout::DeleteGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 523 · function

```
void FRemoteControlPresetLayout::DeleteGroup(FGuid GroupId)
```

AST · строки 523–548

```
526 Объявляет — int32 Index = Groups.IndexOfByPredicate([GroupId](const FRemoteControlPresetGroup& Group) { return Group.Id == GroupId; });
527 Если (Index != INDEX_NONE)
529   Объявляет — FRemoteControlPresetGroup DeletedGroup = MoveTemp(Groups[Index]);
530   Вызывает Groups.RemoveAt(Index)
532   Перебор — for (const FGuid& FieldId : DeletedGroup.GetFields())
534     Вызывает Owner->Unexpose(FieldId)
537   Вызывает Owner->CacheLayoutData()
539   Вызывает FRCTransactionListenerHelper<const FRemoteControlPresetGroup&>(ERCTransaction::Undo, Owner->GetPresetId(), OnGroupAdded(), CopyTemp(DeletedGroup))
540   Вызывает FRCTransactionListenerHelper<FRemoteControlPresetGroup>(ERCTransaction::Redo, Owner->GetPresetId(), OnGroupDeleted(), CopyTemp(DeletedGroup))
542   Вызывает OnGroupDeletedDelegate.Broadcast(MoveTemp(DeletedGroup))
543   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
545   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
546   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892199"></a>

## FRemoteControlPresetLayout::DeleteGroup::__anon37723ca60702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 526 · function

```
FRemoteControlPresetLayout::DeleteGroup::__anon37723ca60702(const FRemoteControlPresetGroup& Group)
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [GroupId]
526 Возвращает Group.Id == GroupId
```

<a id="sym-892200"></a>

## FRemoteControlPresetLayout::RenameGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 550 · function

```
void FRemoteControlPresetLayout::RenameGroup(FGuid GroupId,FName NewGroupName)
```

AST · строки 550–564

```
552 Если (FRemoteControlPresetGroup* Group = GetGroup(GroupId))
554   Вызывает FRCTransactionListenerHelper<const FGuid&, FName>(ERCTransaction::Undo, Owner->GetPresetId(), OnGroupRenamed(), GroupId, Group->Name)
555   Вызывает FRCTransactionListenerHelper<const FGuid&, FName>(ERCTransaction::Redo, Owner->GetPresetId(), OnGroupRenamed(), GroupId, NewGroupName)
557   Записывает в Group->Name значение NewGroupName
558   Вызывает OnGroupRenamedDelegate.Broadcast(GroupId, NewGroupName)
559   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
561   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
562   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892201"></a>

## FRemoteControlPresetLayout::GetGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 566 · function

```
const TArray<FRemoteControlPresetGroup> & FRemoteControlPresetLayout::GetGroups() const
```

Границы Ctags · строки 566–569

```
568 Возвращает Groups
```

<a id="sym-892202"></a>

## FRemoteControlPresetLayout::AccessGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 571 · function

```
TArray<FRemoteControlPresetGroup> & FRemoteControlPresetLayout::AccessGroups()
```

Границы Ctags · строки 571–574

```
573 Возвращает Groups
```

<a id="sym-892203"></a>

## FRemoteControlPresetLayout::AddField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 576 · function

```
void FRemoteControlPresetLayout::AddField(FGuid GroupId,FGuid FieldId)
```

AST · строки 576–591

```
578 Если (FRemoteControlPresetGroup* Group = GetGroup(GroupId))
580   Вызывает Group->AccessFields().Add(FieldId)
581   Вызывает OnFieldAddedDelegate.Broadcast(GroupId, FieldId, Group->AccessFields().Num() - 1)
583   Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldDeleted(), GroupId, FieldId, Group->AccessFields().Num() - 1)
584   Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldAdded(), GroupId, FieldId, Group->AccessFields().Num() - 1)
586   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
588   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
589   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892204"></a>

## FRemoteControlPresetLayout::InsertFieldAt

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 593 · function

```
void FRemoteControlPresetLayout::InsertFieldAt(FGuid GroupId,FGuid FieldId,int32 Index)
```

AST · строки 593–608

```
595 Если (FRemoteControlPresetGroup* Group = GetGroup(GroupId))
597   Вызывает Group->AccessFields().Insert(FieldId, Index)
598   Вызывает OnFieldAddedDelegate.Broadcast(GroupId, FieldId, Index)
600   Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldDeleted(), GroupId, FieldId, Index)
601   Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldAdded(), GroupId, FieldId, Index)
603   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
605   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
606   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892205"></a>

## FRemoteControlPresetLayout::RemoveField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 610 · function

```
void FRemoteControlPresetLayout::RemoveField(FGuid GroupId,FGuid FieldId)
```

AST · строки 610–617

```
612 Если (FRemoteControlPresetGroup* Group = GetGroup(GroupId))
614   Объявляет — int32 Index = Group->AccessFields().IndexOfByKey(FieldId);
615   Вызывает RemoveFieldAt(GroupId, Index)
```

<a id="sym-892206"></a>

## FRemoteControlPresetLayout::RemoveFieldAt

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 619 · function

```
void FRemoteControlPresetLayout::RemoveFieldAt(FGuid GroupId,int32 Index)
```

AST · строки 619–643

```
621 Если (FRemoteControlPresetGroup* Group = GetGroup(GroupId))
624   Объявляет — TArray<FGuid>& Fields = Group->AccessFields();
625   Если (!Fields.IsValidIndex(Index))
627     Завершает вызов без значения
630   Объявляет — FGuid FieldId = Fields[Index];
631   Вызывает Fields.RemoveAt(Index)
633   Вызывает OnFieldDeletedDelegate.Broadcast(GroupId, FieldId, Index)
635   Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Undo, Owner->GetPresetId(), OnFieldAdded(), GroupId, FieldId, Index)
636   Вызывает FRCTransactionListenerHelper<const FGuid&, const FGuid&, int32>(ERCTransaction::Redo, Owner->GetPresetId(), OnFieldDeleted(), GroupId, FieldId, Index)
638   Вызывает Owner->OnPresetLayoutModified().Broadcast(Owner.Get())
640   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Undo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
641   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*>(ERCTransaction::Redo, Owner->GetPresetId(), Owner->OnPresetLayoutModified(), Owner.Get())
```

<a id="sym-892207"></a>

## FRemoteControlPresetLayout::GetOwner

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 645 · function

```
URemoteControlPreset * FRemoteControlPresetLayout::GetOwner()
```

Возвращает результат Owner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает Owner.Get()
```

<a id="sym-892208"></a>

## FRemoteControlPresetLayout::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 650 · function

```
void FRemoteControlPresetLayout::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 650–662

```
652 Перебор — for (FRemoteControlPresetGroup& Group : Groups)
654   Перебор — for (FGuid& FieldId : Group.AccessFields())
656     Если (InEntityIdMap.Contains(FieldId))
658       Записывает в FieldId значение InEntityIdMap[FieldId]
```

<a id="sym-892209"></a>

## FRemoteControlPresetLayout::CreateGroupInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 664 · function

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::CreateGroupInternal(FName GroupName,FGuid GroupId)
```

Границы Ctags с фрагментами · строки 664–669

```
666 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateGroup(GroupName, GroupId);
668 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-892210"></a>

## URemoteControlPreset::URemoteControlPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 671 · function

```
URemoteControlPreset::URemoteControlPreset()
```

AST · строки 671–682

```
672 Инициализирует — : Layout(FRemoteControlPresetLayout{ this }) , PresetId(FGuid::NewGuid()) , RebindingManager(MakePimpl<FRemoteControlPresetRebindingManager>()) , NewControllerCategory(FString())
677 Записывает в Registry значение CreateDefaultSubobject<URemoteControlExposeRegistry>(FName("ExposeRegistry"))
678 Записывает в Signatures значение CreateDefaultSubobject<URCSignatureRegistry>(TEXT("Signatures"))
680 Записывает в PropertyIdRegistry значение CreateDefaultSubobject<URemoteControlPropertyIdRegistry>(FName("PropertyIdRegistry"))
681 Вызывает PropertyIdRegistry->Initialize()
```

<a id="sym-892211"></a>

## URemoteControlPreset::PostInitProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 684 · function

```
void URemoteControlPreset::PostInitProperties()
```

AST · строки 684–699

```
686 Вызывает Super::PostInitProperties()
687 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
689   Если (IsInAsyncLoadingThread())
691     Записывает в bPendingPostInitNotify значение true
693   Иначе
695     Вызывает RegisterDelegates()
696     Вызывает OnPostInitPropertiesRemoteControlPreset.Broadcast(this)
```

<a id="sym-892212"></a>

## URemoteControlPreset::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 702 · function

```
void URemoteControlPreset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 702–709

```
704 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
705 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URemoteControlPreset, Metadata))
707   Вызывает OnMetadataModified().Broadcast(this)
```

<a id="sym-892213"></a>

## URemoteControlPreset::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 712 · function

```
void URemoteControlPreset::PostLoad()
```

AST · строки 712–742

```
714 Вызывает Super::PostLoad()
716 Если (bPendingPostInitNotify)
718   Вызывает OnPostInitPropertiesRemoteControlPreset.Broadcast(this)
719   Записывает в bPendingPostInitNotify значение false
721 Вызывает OnPostLoadRemoteControlPreset.Broadcast(this)
723 Вызывает RegisterDelegates()
725 Вызывает CacheFieldLayoutData()
727 Вызывает FixAndCacheControllersLabels()
729 Вызывает InitializeEntitiesMetadata()
731 Вызывает RegisterEntityDelegates()
733 Вызывает CreatePropertyWatchers()
735 Вызывает PostLoadProperties()
737 Вызывает RemoveUnusedBindings()
739 Вызывает PropertyIdRegistry->Initialize()
741 Вызывает UpdateEntityUsage()
```

<a id="sym-892214"></a>

## URemoteControlPreset::PostDuplicate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 744 · function

```
void URemoteControlPreset::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 744–757

```
746 Вызывает Super::PostDuplicate(bDuplicateForPIE)
747 Если (!bDuplicateForPIE && bAllowPresetGuidRenewal)
749   Записывает в PresetId значение FGuid::NewGuid()
751   Если (IsEmbeddedPreset())
753     Вызывает RenewEntityIds()
754     Вызывает RenewControllerIds()
```

<a id="sym-892215"></a>

## URemoteControlPreset::BeginDestroy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 759 · function

```
void URemoteControlPreset::BeginDestroy()
```

AST · строки 759–763

```
761 Вызывает UnregisterDelegates()
762 Вызывает Super::BeginDestroy()
```

<a id="sym-892216"></a>

## URemoteControlPreset::GetPresetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 765 · function

```
FName URemoteControlPreset::GetPresetName() const
```

AST · строки 765–773

```
767 Если (!IsEmbeddedPreset())
769   Возвращает GetFName()
772 Возвращает GetPackage()->GetFName()
```

<a id="sym-892217"></a>

## URemoteControlPreset::ExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 775 · function

```
TWeakPtr<FRemoteControlActor> URemoteControlPreset::ExposeActor(AActor * Actor,FRemoteControlPresetExposeArgs Args)
```

AST · строки 775–790

```
777 Вызывает check(Actor)
779 Ветка препроцессора — #if WITH_EDITOR
780   Объявляет — const FName UniqueLabel = Registry->GenerateUniqueLabel(Args.Label.IsEmpty() ? *Actor->GetActorLabel() : *Args.Label);
781   Ветка препроцессора — #else
782     Объявляет — const FName UniqueLabel = Registry->GenerateUniqueLabel(Args.Label.IsEmpty() ? *Actor->GetName() : *Args.Label);
785 Объявляет — FText LogText = FText::Format(LOCTEXT("ExposedActor", "Exposed actor ({0})"), FText::FromString(Actor->GetName()));
786 Вызывает FRemoteControlLogger::Get().Log(TEXT("RemoteControlPreset"), [Text = MoveTemp(LogText)](){ return Text; })
788 Объявляет — FRemoteControlActor RCActor{this, UniqueLabel, { FindOrAddBinding(Actor)} };
789 Возвращает StaticCastSharedPtr<FRemoteControlActor>(Expose(MoveTemp(RCActor), FRemoteControlActor::StaticStruct(), Args.GroupId))
```

<a id="sym-892218"></a>

## URemoteControlPreset::ExposeActor::__anon37723ca60802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 786 · function

```
URemoteControlPreset::ExposeActor::__anon37723ca60802()
```

Лямбда AST · строки 786–786

```
786 Захват лямбды — [Text = MoveTemp(LogText)]
786 Возвращает Text
```

<a id="sym-892219"></a>

## URemoteControlPreset::FindExposedProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 792 · function

```
TSharedPtr<FRemoteControlProperty> URemoteControlPreset::FindExposedProperty(UObject * InOuterObject,const FRCFieldPathInfo & InFieldPath) const
```

AST · строки 792–812

```
794 Если (!InOuterObject || !Registry)
796   Возвращает nullptr
799 Объявляет — const FString FieldPathStr = InFieldPath.ToString();
801 Объявляет — const TArray<UObject*> OuterObjects = { InOuterObject };
803 Перебор — for (TSharedPtr<FRemoteControlProperty> Property : Registry->GetExposedEntities<FRemoteControlProperty>())
805   Если (Property->FieldPathInfo.ToString() == FieldPathStr && Property->ContainsBoundObjects(OuterObjects))
807     Возвращает Property
811 Возвращает nullptr
```

<a id="sym-892220"></a>

## URemoteControlPreset::GenerateUniqueLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 814 · function

```
FName URemoteControlPreset::GenerateUniqueLabel(const FName InDesiredName) const
```

Возвращает результат Registry->GenerateUniqueLabel с аргументами InDesiredName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–817

```
816 Возвращает Registry->GenerateUniqueLabel(InDesiredName)
```

<a id="sym-892221"></a>

## URemoteControlPreset::GetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 819 · function

```
URCVirtualPropertyBase * URemoteControlPreset::GetController(const FName InPropertyName) const
```

AST · строки 819–827

```
821 Если (!ensure(ControllerContainer))
823   Возвращает nullptr
826 Возвращает ControllerContainer->GetVirtualProperty(InPropertyName)
```

<a id="sym-892222"></a>

## URemoteControlPreset::GetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 829 · function

```
URCVirtualPropertyBase * URemoteControlPreset::GetController(const FGuid & InId) const
```

AST · строки 829–837

```
831 Если (!ensure(ControllerContainer))
833   Возвращает nullptr
836 Возвращает ControllerContainer->GetVirtualProperty(InId)
```

<a id="sym-892223"></a>

## URemoteControlPreset::GetControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 839 · function

```
TArray<URCVirtualPropertyBase * > URemoteControlPreset::GetControllers() const
```

Возвращает результат ControllerContainer->VirtualProperties.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает ControllerContainer->VirtualProperties.Array()
```

<a id="sym-892224"></a>

## URemoteControlPreset::GetControllerByDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 844 · function

```
URCVirtualPropertyBase * URemoteControlPreset::GetControllerByDisplayName(const FName InDisplayName) const
```

AST · строки 844–852

```
846 Если (!ensure(ControllerContainer))
848   Возвращает nullptr
851 Возвращает ControllerContainer->GetVirtualPropertyByDisplayName(InDisplayName)
```

<a id="sym-892225"></a>

## URemoteControlPreset::GetControllerByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 854 · function

```
URCVirtualPropertyBase * URemoteControlPreset::GetControllerByFieldId(const FName InFieldId) const
```

AST · строки 854–862

```
856 Если (!ensure(ControllerContainer))
858   Возвращает nullptr
861 Возвращает ControllerContainer->GetVirtualPropertyByFieldId(InFieldId)
```

<a id="sym-892226"></a>

## URemoteControlPreset::GetControllerByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 864 · function

```
URCVirtualPropertyBase * URemoteControlPreset::GetControllerByFieldId(const FName InFieldId,const EPropertyBagPropertyType InType) const
```

AST · строки 864–872

```
866 Если (!ensure(ControllerContainer))
868   Возвращает nullptr
871 Возвращает ControllerContainer->GetVirtualPropertyByFieldId(InFieldId, InType)
```

<a id="sym-892227"></a>

## URemoteControlPreset::GetControllersByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 874 · function

```
TArray<URCVirtualPropertyBase * > URemoteControlPreset::GetControllersByFieldId(const FName InFieldId) const
```

AST · строки 874–882

```
876 Если (!ensure(ControllerContainer))
878   Возвращает {}
881 Возвращает ControllerContainer->GetVirtualPropertiesByFieldId(InFieldId)
```

<a id="sym-892228"></a>

## URemoteControlPreset::GetControllersTypesByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 884 · function

```
TArray<EPropertyBagPropertyType> URemoteControlPreset::GetControllersTypesByFieldId(const FName InFieldId) const
```

AST · строки 884–897

```
886 Объявляет — TArray<EPropertyBagPropertyType> ValueTypes;
888 Перебор — for (const URCVirtualPropertyBase* Controller : GetControllersByFieldId(InFieldId))
890   Если (Controller)
892     Вызывает ValueTypes.Add(Controller->GetValueType())
896 Возвращает ValueTypes
```

<a id="sym-892229"></a>

## URemoteControlPreset::AddController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 899 · function

```
URCVirtualPropertyInContainer * URemoteControlPreset::AddController(TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject,const FName InPropertyName)
```

AST · строки 899–931

```
901 Если (!ensure(ControllerContainer))
903   Возвращает nullptr
907 Объявляет — FName NewPropertyName = InPropertyName;
908 Если (NewPropertyName.IsNone())
912   Записывает в NewPropertyName значение TEXT("0001")
915 Ветка препроцессора — #if WITH_EDITOR
916   Вызывает ControllerContainer->Modify()
919 Объявляет — URCVirtualPropertyInContainer* NewController = ControllerContainer->AddProperty(NewPropertyName, InPropertyClass, InValueType, InValueTypeObject);
920 Если (NewController)
922   Вызывает OnControllerAdded().Broadcast(this, NewPropertyName, NewController->Id)
924   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Undo, GetPresetId(), OnControllerRemoved(), this, NewController->Id)
925   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FName, const FGuid&>(ERCTransaction::Redo, GetPresetId(), OnControllerAdded(), this, NewPropertyName, NewController->Id)
927   Вызывает InitializeEntityMetadata(NewController)
930 Возвращает NewController
```

<a id="sym-892230"></a>

## URemoteControlPreset::HasController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 933 · function

```
bool URemoteControlPreset::HasController(const URCVirtualPropertyBase * InController) const
```

AST · строки 933–941

```
935 Если (!ensure(ControllerContainer))
937   Возвращает false
940 Возвращает ControllerContainer->HasVirtualProperty(InController)
```

<a id="sym-892231"></a>

## URemoteControlPreset::RemoveController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 943 · function

```
bool URemoteControlPreset::RemoveController(const FName & InPropertyName)
```

AST · строки 943–964

```
945 Если (ensure(ControllerContainer))
947   Ветка препроцессора — #if WITH_EDITOR
948     Вызывает ControllerContainer->Modify()
951   Если (const URCVirtualPropertyBase* ControllerToDelete = ControllerContainer->GetVirtualProperty(InPropertyName))
953     Вызывает OnControllerRemoved().Broadcast(this, ControllerToDelete->Id)
954     Вызывает ControllerContainer->RemoveProperty(ControllerToDelete->GetPropertyName())
956     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FName, const FGuid&>(ERCTransaction::Undo, GetPresetId(), OnControllerAdded(), this, ControllerToDelete->DisplayName, ControllerToDelete->Id)
957     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Redo, GetPresetId(), OnControllerRemoved(), this, ControllerToDelete->Id)
959     Возвращает true
963 Возвращает false
```

<a id="sym-892232"></a>

## URemoteControlPreset::DuplicateController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 966 · function

```
URCVirtualPropertyInContainer * URemoteControlPreset::DuplicateController(URCVirtualPropertyInContainer * InVirtualProperty)
```

AST · строки 966–975

```
968 Если (ensure(ControllerContainer))
970   Объявляет — URCVirtualPropertyInContainer* DuplicatedController = ControllerContainer->DuplicateVirtualProperty(InVirtualProperty);
971   Возвращает DuplicatedController
974 Возвращает nullptr
```

<a id="sym-892233"></a>

## URemoteControlPreset::ResetControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 977 · function

```
void URemoteControlPreset::ResetControllers()
```

AST · строки 977–995

```
979 Если (ensure(ControllerContainer))
981   Ветка препроцессора — #if WITH_EDITOR
982     Вызывает ControllerContainer->Modify()
986   Перебор — for (const TObjectPtr<URCVirtualPropertyBase>& Controller : ControllerContainer->VirtualProperties)
988     Вызывает OnControllerRemoved().Broadcast(this, Controller->Id)
990     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FName, const FGuid&>(ERCTransaction::Undo, GetPresetId(), OnControllerAdded(), this, Controller->DisplayName, Controller->Id)
991     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Redo, GetPresetId(), OnControllerRemoved(), this, Controller->Id)
993   Вызывает ControllerContainer->Reset()
```

<a id="sym-892234"></a>

## URemoteControlPreset::GetNumControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 997 · function

```
int32 URemoteControlPreset::GetNumControllers() const
```

AST · строки 997–1005

```
999 Если (ensure(ControllerContainer))
1001   Возвращает ControllerContainer->GetNumVirtualProperties()
1004 Возвращает 0
```

<a id="sym-892235"></a>

## URemoteControlPreset::GetControllerContainerStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1007 · function

```
TSharedPtr<FStructOnScope> URemoteControlPreset::GetControllerContainerStructOnScope()
```

AST · строки 1007–1015

```
1009 Если (ensure(ControllerContainer))
1011   Возвращает ControllerContainer->CreateStructOnScope()
1014 Возвращает nullptr
```

<a id="sym-892236"></a>

## URemoteControlPreset::SetControllerContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1017 · function

```
void URemoteControlPreset::SetControllerContainer(URCVirtualPropertyContainerBase * InControllerContainer)
```

Выполняет присваивание ControllerContainer из InControllerContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1017–1020

```
1019 Записывает в ControllerContainer значение InControllerContainer
```

<a id="sym-892237"></a>

## URemoteControlPreset::OnNotifyPreChangeVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1024 · function

```
void URemoteControlPreset::OnNotifyPreChangeVirtualProperty(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1024–1030

```
1026 Если (ensure(ControllerContainer))
1028   Вызывает ControllerContainer->OnPreChangePropertyValue(PropertyChangedEvent)
```

<a id="sym-892238"></a>

## URemoteControlPreset::OnModifyController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1032 · function

```
void URemoteControlPreset::OnModifyController(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1032–1052

```
1034 Если (ensure(ControllerContainer))
1036   Объявляет — URCVirtualPropertyBase* ModifiedController = ControllerContainer->GetVirtualProperty(PropertyChangedEvent.MemberProperty->GetFName());
1038   Если (!ModifiedController)
1040     Записывает в ModifiedController значение ControllerContainer->GetVirtualProperty(PropertyChangedEvent.Property->GetFName())
1043   Если (ModifiedController)
1045     Вызывает ControllerContainer->OnModifyPropertyValue(PropertyChangedEvent)
1046     Вызывает OnControllerModified().Broadcast(this, {ModifiedController->Id})
1048     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const TSet<FGuid>&>(ERCTransaction::Undo, GetPresetId(), OnControllerModified(), this, {ModifiedController->Id})
1049     Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const TSet<FGuid>&>(ERCTransaction::Redo, GetPresetId(), OnControllerModified(), this, {ModifiedController->Id})
```

<a id="sym-892239"></a>

## URemoteControlPreset::OnVirtualPropertyContainerModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1055 · function

```
FOnVirtualPropertyContainerModified & URemoteControlPreset::OnVirtualPropertyContainerModified() const
```

Границы Ctags · строки 1055–1060

```
1057 Вызывает check(ControllerContainer)
1059 Возвращает ControllerContainer->OnVirtualPropertyContainerModified()
```

<a id="sym-892240"></a>

## URemoteControlPreset::ExposeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1062 · function

```
TWeakPtr<FRemoteControlProperty> URemoteControlPreset::ExposeProperty(UObject * Object,FRCFieldPathInfo FieldPath,FRemoteControlPresetExposeArgs Args)
```

AST · строки 1062–1135

```
1064 Если (!Object)
1066   Возвращает nullptr
1069 Если (!IRemoteControlModule::Get().CanBeAccessedRemotely(Object))
1071   Вызывает UE_LOGF(LogRemoteControl, Warning, "Object %ls cannot be accessed remotely. Check project settings.", *Object->GetName())
1072   Возвращает nullptr
1075 Объявляет — TSharedPtr<FRemoteControlProperty> RCPropertyPtr;
1076 Объявляет — const TMap<FName, TSharedPtr<IRemoteControlPropertyFactory>>& PropertyFactories = IRemoteControlModule::Get().GetEntityFactories();
1077 Перебор — for (const TPair<FName, TSharedPtr<IRemoteControlPropertyFactory>>& EntityFactoryPair : PropertyFactories)
1079   Если (EntityFactoryPair.Value->SupportExposedClass(Object->GetClass()))
1081     Записывает в RCPropertyPtr значение EntityFactoryPair.Value->CreateRemoteControlProperty(this, Object, FieldPath, Args)
1082     Выходит из ближайшего цикла или switch — break;
1087 Если (!RCPropertyPtr)
1089   Если (!FieldPath.Resolve(Object))
1091     Возвращает nullptr
1094   Объявляет — const FName FieldName = GetEntityName(*Args.Label, Object, FieldPath);
1096   Объявляет — URemoteControlBinding* Binding = FindOrAddBinding(Object);
1097   Если (!Binding->Resolve())
1108     Вызывает Binding->SetBoundObject(Object)
1111   Объявляет — FRemoteControlProperty RCProperty{ this, Registry->GenerateUniqueLabel(FieldName), MoveTemp(FieldPath), { Binding } };
1113   Записывает в RCPropertyPtr значение StaticCastSharedPtr<FRemoteControlProperty>(Expose(MoveTemp(RCProperty), FRemoteControlProperty::StaticStruct(), Args.GroupId))
1116 Если (!RCPropertyPtr)
1118   Возвращает nullptr
1121 Если (Args.bEnableEditCondition)
1123   Вызывает RCPropertyPtr->EnableEditCondition()
1126 Если (PropertyShouldBeWatched(RCPropertyPtr))
1128   Вызывает CreatePropertyWatcher(RCPropertyPtr)
1131 Объявляет — FText LogText = FText::Format(LOCTEXT("ExposedProperty", "Exposed property ({0}) on object {1}"), FText::FromString(RCPropertyPtr->FieldPathInfo.ToString()), FText::FromString(Object->GetPathName()));
1132 Вызывает FRemoteControlLogger::Get().Log(TEXT("RemoteControlPreset"), [Text = MoveTemp(LogText)](){ return Text; })
1134 Возвращает RCPropertyPtr
```

<a id="sym-892241"></a>

## URemoteControlPreset::ExposeProperty::__anon37723ca60902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1132 · function

```
URemoteControlPreset::ExposeProperty::__anon37723ca60902()
```

Лямбда AST · строки 1132–1132

```
1132 Захват лямбды — [Text = MoveTemp(LogText)]
1132 Возвращает Text
```

<a id="sym-892242"></a>

## URemoteControlPreset::ExposeFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1137 · function

```
TWeakPtr<FRemoteControlFunction> URemoteControlPreset::ExposeFunction(UObject * Object,UFunction * Function,FRemoteControlPresetExposeArgs Args)
```

AST · строки 1137–1173

```
1139 Если (!Object || !Function || !Object->GetClass() || !Object->GetClass()->FindFunctionByName(Function->GetFName()))
1141   Возвращает nullptr
1144 Если (!IRemoteControlModule::Get().CanBeAccessedRemotely(Object))
1146   Вызывает UE_LOGF(LogRemoteControl, Warning, "Object %ls cannot be accessed remotely. Check project settings.", *Object->GetName())
1147   Возвращает nullptr
1150 Объявляет — FName DesiredName = *Args.Label;
1152 Если (DesiredName == NAME_None)
1154   Объявляет — FString FunctionName;
1155   Ветка препроцессора — #if WITH_EDITOR
1156     Записывает в FunctionName значение Function->GetDisplayNameText().ToString()
1157     Ветка препроцессора — #else
1158       Записывает в FunctionName значение Function->GetName()
1161   Записывает в DesiredName значение GenerateExposedFieldLabel(FunctionName, Object)
1164 Объявляет — FRemoteControlFunction RCFunction{ this, Registry->GenerateUniqueLabel(DesiredName), Function->GetName(), Function, { FindOrAddBinding(Object) } };
1165 Объявляет — TSharedPtr<FRemoteControlFunction> RCFunctionPtr = StaticCastSharedPtr<FRemoteControlFunction>(Expose(MoveTemp(RCFunction), FRemoteControlFunction::StaticStruct(), Args.GroupId));
1167 Вызывает RegisterOnCompileEvent(RCFunctionPtr)
1169 Объявляет — FText LogText = FText::Format(LOCTEXT("ExposedFunction", "Exposed function ({0}) on object {1}"), FText::FromString(Function->GetPathName()), FText::FromString(Object->GetPathName()));
1170 Вызывает FRemoteControlLogger::Get().Log(TEXT("RemoteControlPreset"), [Text = MoveTemp(LogText)](){ return Text; })
1172 Возвращает RCFunctionPtr
```

<a id="sym-892243"></a>

## URemoteControlPreset::ExposeFunction::__anon37723ca60a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1170 · function

```
URemoteControlPreset::ExposeFunction::__anon37723ca60a02()
```

Лямбда AST · строки 1170–1170

```
1170 Захват лямбды — [Text = MoveTemp(LogText)]
1170 Возвращает Text
```

<a id="sym-892244"></a>

## URemoteControlPreset::Expose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1175 · function

```
TSharedPtr<FRemoteControlEntity> URemoteControlPreset::Expose(FRemoteControlEntity && Entity,UScriptStruct * EntityType,const FGuid & GroupId)
```

AST · строки 1175–1216

```
1177 Вызывает Registry->Modify()
1178 Вызывает PropertyIdRegistry->Modify()
1180 Ветка препроцессора — #if WITH_EDITOR
1181   Если (FEngineAnalytics::IsAvailable())
1183     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
1184     Вызывает check(EntityType)
1185     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ExposedEntityType"), EntityType->GetName()))
1186     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("RemoteControl.EntityExposed"), EventAttributes)
1190 Объявляет — TSharedPtr<FRemoteControlEntity> RCEntity = Registry->AddExposedEntity(MoveTemp(Entity), EntityType);
1191 Вызывает InitializeEntityMetadata(RCEntity)
1193 Если (const TSharedPtr<FRemoteControlField> RCField = StaticCastSharedPtr<FRemoteControlField>(RCEntity))
1195   Вызывает PropertyIdRegistry->AddIdentifiedField(RCField.ToSharedRef())
1198 Вызывает RCEntity->OnEntityModifiedDelegate.BindUObject(this, &URemoteControlPreset::OnEntityModified)
1199 Объявляет — FRemoteControlPresetGroup* Group = Layout.GetGroup(GroupId);
1200 Если (!Group)
1202   Записывает в Group значение &Layout.GetDefaultGroup()
1205 Объявляет — FRCCachedFieldData& CachedData = FieldCache.Add(RCEntity->GetId());
1206 Записывает в CachedData.LayoutGroupId значение Group->Id
1208 Вызывает Layout.AddField(Group->Id, RCEntity->GetId())
1210 Вызывает OnEntityExposed().Broadcast(this, RCEntity->GetId())
1212 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Undo, GetPresetId(), OnEntityUnexposed(), this, RCEntity->GetId())
1213 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Redo, GetPresetId(), OnEntityExposed(), this, RCEntity->GetId())
1215 Возвращает RCEntity
```

<a id="sym-892245"></a>

## URemoteControlPreset::PerformChainReaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1218 · function

```
void URemoteControlPreset::PerformChainReaction(const FRemoteControlPropertyIdArgs & InArgs) const
```

AST · строки 1218–1225

```
1220 Если (PropertyIdRegistry->IsEmpty())
1222   Завершает вызов без значения
1224 Вызывает PropertyIdRegistry->PerformChainReaction(InArgs)
```

<a id="sym-892246"></a>

## URemoteControlPreset::UpdateIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1227 · function

```
void URemoteControlPreset::UpdateIdentifiedField(const TSharedRef<FRemoteControlField> & InFieldToIdentify) const
```

AST · строки 1227–1234

```
1229 Если (PropertyIdRegistry->IsEmpty())
1231   Завершает вызов без значения
1233 Вызывает PropertyIdRegistry->UpdateIdentifiedField(InFieldToIdentify)
```

<a id="sym-892247"></a>

## URemoteControlPreset::FindOrAddBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1236 · function

```
URemoteControlBinding * URemoteControlPreset::FindOrAddBinding(const TSoftObjectPtr<UObject> & Object)
```

AST · строки 1236–1295

```
1238 Если (!ensureAlways(Object.ToString().Len()))
1240   Возвращает nullptr
1243 Перебор — for (URemoteControlBinding* Binding : Bindings)
1245   Если (Binding && Binding->IsBound(Object))
1247     Возвращает Binding
1251 Объявляет — URemoteControlBinding* NewBinding = nullptr;
1253 Если (UObject* ResolvedObject = Object.Get())
1255   Если (ResolvedObject->GetTypedOuter<ULevel>())
1257     Записывает в NewBinding значение NewObject<URemoteControlLevelDependantBinding>(this, NAME_None, RF_Transactional)
1259   Иначе
1261     Записывает в NewBinding значение NewObject<URemoteControlLevelIndependantBinding>(this, NAME_None, RF_Transactional)
1264   Вызывает NewBinding->Modify()
1265   Вызывает NewBinding->SetBoundObject(Object)
1267 Иначе
1270   Объявляет — FString Path = Object.ToString();
1271   Объявляет — static const FString PersistentLevelText = TEXT(":PersistentLevel.");
1272   Объявляет — int32 PersistentLevelIndex = Path.Find(PersistentLevelText);
1273   Если (PersistentLevelIndex != INDEX_NONE)
1275     Объявляет — TSoftObjectPtr<ULevel> Level = TSoftObjectPtr<ULevel>{ FSoftObjectPath{ Path.Left(PersistentLevelIndex + PersistentLevelText.Len() - 1) } };
1276     Объявляет — URemoteControlLevelDependantBinding* LevelDependantBinding = NewObject<URemoteControlLevelDependantBinding>(this, NAME_None, RF_Transactional);
1277     Вызывает LevelDependantBinding->SetBoundObject(Level, Object)
1278     Записывает в NewBinding значение LevelDependantBinding
1280   Иначе
1282     Записывает в NewBinding значение NewObject<URemoteControlLevelIndependantBinding>(this, NAME_None, RF_Transactional)
1283     Вызывает NewBinding->Modify()
1284     Вызывает NewBinding->SetBoundObject(Object)
1289 Если (NewBinding)
1291   Вызывает Bindings.Add(NewBinding)
1294 Возвращает NewBinding
```

<a id="sym-892248"></a>

## URemoteControlPreset::FindMatchingBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1297 · function

```
URemoteControlBinding * URemoteControlPreset::FindMatchingBinding(const URemoteControlBinding * InBinding,UObject * InObject)
```

AST · строки 1297–1351

```
1299 Перебор — for (URemoteControlBinding* Binding : Bindings)
1301   Объявляет — URemoteControlLevelDependantBinding* LevelDependantBindingIt = Cast<URemoteControlLevelDependantBinding>(Binding);
1302   Объявляет — const URemoteControlLevelDependantBinding* InLevelDependingBinding = Cast<URemoteControlLevelDependantBinding>(InBinding);
1304   Если (!Binding || InBinding == Binding || Binding->Resolve() != InObject)
1308     Переходит к следующей итерации — continue;
1311   Если (LevelDependantBindingIt && InLevelDependingBinding)
1313     Если (LevelDependantBindingIt->BindingContext != InLevelDependingBinding->BindingContext)
1315       Переходит к следующей итерации — continue;
1318     Объявляет — TSoftObjectPtr<ULevel> CurrentWorldLevel = LevelDependantBindingIt->SubLevelSelectionMapByPath.FindRef(InObject->GetWorld());
1320     Объявляет — bool bSameBoundObjectMap = true;
1322     Перебор — for (const TPair<FSoftObjectPath, TSoftObjectPtr<UObject>>& Pair : InLevelDependingBinding->BoundObjectMapByPath)
1324       Если (Pair.Key != CurrentWorldLevel.ToSoftObjectPath())
1326         Объявляет — TSoftObjectPtr<UObject>* BoundObject = LevelDependantBindingIt->BoundObjectMapByPath.Find(Pair.Key);
1327         Если (BoundObject)
1329           Если (*BoundObject != Pair.Value)
1331             Записывает в bSameBoundObjectMap значение false
1332             Выходит из ближайшего цикла или switch — break;
1335         Иначе
1337           Записывает в bSameBoundObjectMap значение false
1338           Выходит из ближайшего цикла или switch — break;
1343     Если (bSameBoundObjectMap)
1345       Возвращает Binding
1350 Возвращает nullptr
```

<a id="sym-892249"></a>

## URemoteControlPreset::OnEntityModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1353 · function

```
void URemoteControlPreset::OnEntityModified(const FGuid & EntityId)
```

AST · строки 1353–1357

```
1355 Вызывает PerFrameUpdatedEntities.Add(EntityId)
1356 Вызывает PerFrameModifiedProperties.Add(EntityId)
```

<a id="sym-892250"></a>

## URemoteControlPreset::InitializeEntitiesMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1359 · function

```
void URemoteControlPreset::InitializeEntitiesMetadata()
```

AST · строки 1359–1370

```
1361 Перебор — for (const TSharedPtr<FRemoteControlEntity>& Entity : Registry->GetExposedEntities())
1363   Вызывает InitializeEntityMetadata(Entity)
1366 Перебор — for (URCVirtualPropertyBase* Controller : GetControllers())
1368   Вызывает InitializeEntityMetadata(Controller)
```

<a id="sym-892251"></a>

## URemoteControlPreset::InitializeEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1372 · function

```
void URemoteControlPreset::InitializeEntityMetadata(const TSharedPtr<FRemoteControlEntity> & Entity)
```

AST · строки 1372–1391

```
1374 Если (!Entity)
1376   Завершает вызов без значения
1379 Объявляет — const TMap<FName, FEntityMetadataInitializer>& Initializers = IRemoteControlModule::Get().GetDefaultMetadataInitializers();
1380 Перебор — for (const TPair<FName, FEntityMetadataInitializer>& Entry : Initializers)
1382   Если (Entry.Value.IsBound())
1385     Если (!Entity->UserMetadata.Contains(Entry.Key))
1387       Вызывает Entity->UserMetadata.Add(Entry.Key, Entry.Value.Execute(this, Entity->GetId()))
```

<a id="sym-892252"></a>

## URemoteControlPreset::InitializeEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1393 · function

```
void URemoteControlPreset::InitializeEntityMetadata(URCVirtualPropertyBase * Controller)
```

AST · строки 1393–1412

```
1395 Если (!Controller)
1397   Завершает вызов без значения
1400 Объявляет — const TMap<FName, FEntityMetadataInitializer>& Initializers = IRemoteControlModule::Get().GetDefaultMetadataInitializers();
1401 Перебор — for (const TPair<FName, FEntityMetadataInitializer>& Entry : Initializers)
1403   Если (Entry.Value.IsBound())
1406     Если (!Controller->Metadata.Contains(Entry.Key))
1408       Вызывает Controller->Metadata.Add(Entry.Key, Entry.Value.Execute(this, Controller->Id))
```

<a id="sym-892253"></a>

## URemoteControlPreset::RegisterEntityDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1414 · function

```
void URemoteControlPreset::RegisterEntityDelegates()
```

AST · строки 1414–1425

```
1416 Перебор — for (const TSharedPtr<FRemoteControlEntity>& Entity : Registry->GetExposedEntities())
1418   Вызывает Entity->OnEntityModifiedDelegate.BindUObject(this, &URemoteControlPreset::OnEntityModified)
1420   Если (Entity->GetStruct() == FRemoteControlFunction::StaticStruct())
1422     Вызывает RegisterOnCompileEvent(StaticCastSharedPtr<FRemoteControlFunction>(Entity))
```

<a id="sym-892254"></a>

## URemoteControlPreset::RegisterOnCompileEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1427 · function

```
void URemoteControlPreset::RegisterOnCompileEvent(const TSharedPtr<FRemoteControlFunction> & RCFunction)
```

AST · строки 1427–1445

```
1429 Ветка препроцессора — #if WITH_EDITOR
1430   Если (UFunction* UnderlyingFunction = RCFunction->GetFunction())
1432     Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(UnderlyingFunction->GetOwnerClass()))
1434       Если (UBlueprint* Blueprint = Cast<UBlueprint>(BPClass->ClassGeneratedBy))
1436         Если (!BlueprintsWithRegisteredDelegates.Contains(Blueprint))
1438           Вызывает BlueprintsWithRegisteredDelegates.Emplace(Blueprint)
1439           Вызывает Blueprint->OnCompiled().AddUObject(this, &URemoteControlPreset::OnBlueprintRecompiled)
```

<a id="sym-892255"></a>

## URemoteControlPreset::CreatePropertyWatcher

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1447 · function

```
void URemoteControlPreset::CreatePropertyWatcher(const TSharedPtr<FRemoteControlProperty> & RCProperty)
```

AST · строки 1447–1464

```
1449 Если (ensure(RCProperty))
1451   Если (!PropertyWatchers.Contains(RCProperty->GetId()))
1453     Объявляет — FRCPropertyWatcher Watcher{RCProperty, FSimpleDelegate::CreateLambda([this, WeakProperty = TWeakPtr<FRemoteControlProperty>(RCProperty)]() { if (TSharedPtr<FRemoteControlProperty> PinnedProperty = WeakProperty.Pin()) { PerFrameModifiedProperties.Add(PinnedProperty->GetId()); } })};
1461     Вызывает PropertyWatchers.Add(RCProperty->GetId(), MoveTemp(Watcher))
```

<a id="sym-892256"></a>

## URemoteControlPreset::CreatePropertyWatcher::__anon37723ca60b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1454 · function

```
URemoteControlPreset::CreatePropertyWatcher::__anon37723ca60b02()
```

Лямбда AST · строки 1454–1459

```
1453 Захват лямбды — [this, WeakProperty = TWeakPtr<FRemoteControlProperty>(RCProperty)]
1455 Если (TSharedPtr<FRemoteControlProperty> PinnedProperty = WeakProperty.Pin())
1457   Вызывает PerFrameModifiedProperties.Add(PinnedProperty->GetId())
```

<a id="sym-892257"></a>

## URemoteControlPreset::PropertyShouldBeWatched

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1466 · function

```
bool URemoteControlPreset::PropertyShouldBeWatched(const TSharedPtr<FRemoteControlProperty> & RCProperty) const
```

AST · строки 1466–1491

```
1469 Объявляет — static const TSet<FName> WatchedPropertyNames = { UStaticMeshComponent::GetRelativeLocationPropertyName(), UStaticMeshComponent::GetRelativeRotationPropertyName(), UStaticMeshComponent::GetRelativeScale3DPropertyName() };
1476 Объявляет — static const ELaunchConfiguration LaunchConfiguration = GetLaunchConfiguration();
1479 Если (LaunchConfiguration == ELaunchConfiguration::Packaged || CVarRemoteControlEnablePropertyWatchInEditor.GetValueOnAnyThread())
1481   Возвращает true
1483 Иначе
1483   Если (LaunchConfiguration == ELaunchConfiguration::DashGame)
1485     Возвращает RCProperty && WatchedPropertyNames.Contains(RCProperty->FieldName)
1487   Иначе
1489     Возвращает false
```

<a id="sym-892258"></a>

## URemoteControlPreset::CreatePropertyWatchers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1493 · function

```
void URemoteControlPreset::CreatePropertyWatchers()
```

AST · строки 1493–1502

```
1495 Перебор — for (const TSharedPtr<FRemoteControlProperty>& ExposedProperty : Registry->GetExposedEntities<FRemoteControlProperty>())
1497   Если (PropertyShouldBeWatched(ExposedProperty))
1499     Вызывает CreatePropertyWatcher(ExposedProperty)
```

<a id="sym-892259"></a>

## URemoteControlPreset::RemoveUnusedBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1504 · function

```
void URemoteControlPreset::RemoveUnusedBindings()
```

AST · строки 1504–1522

```
1506 Объявляет — TSet<TWeakObjectPtr<URemoteControlBinding>> ReferencedBindings;
1507 Перебор — for (TSharedPtr<FRemoteControlEntity> Entity : Registry->GetExposedEntities())
1509   Перебор — for (TWeakObjectPtr<URemoteControlBinding> Binding : Entity->GetBindings())
1511     Вызывает ReferencedBindings.Add(Binding)
1515 Цикл — for (auto It = Bindings.CreateIterator(); It; It++)
1517   Если (!ReferencedBindings.Contains(*It))
1519     Вызывает It.RemoveCurrent()
```

<a id="sym-892260"></a>

## URemoteControlPreset::PostLoadProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1524 · function

```
void URemoteControlPreset::PostLoadProperties()
```

AST · строки 1524–1530

```
1526 Перебор — for (const TSharedPtr<FRemoteControlProperty>& ExposedProperty : Registry->GetExposedEntities<FRemoteControlProperty>())
1528   Вызывает ExposedProperty->PostLoad()
```

<a id="sym-892261"></a>

## URemoteControlPreset::HandleDisplayClusterConfigChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1532 · function

```
void URemoteControlPreset::HandleDisplayClusterConfigChange(UObject * DisplayClusterConfigData)
```

AST · строки 1532–1595

```
1534 Ветка препроцессора — #if WITH_EDITOR
1535   Объявляет — AActor* OwnerActor = DisplayClusterConfigData->GetTypedOuter<AActor>();
1536   Объявляет — FTimerManager& TimerManager = GEditor ? *GEditor->GetTimerManager() : OwnerActor->GetWorld()->GetTimerManager();
1537   Вызывает TimerManager.SetTimerForNextTick(FTimerDelegate::CreateLambda([OwnerActor, PresetPtr = TWeakObjectPtr<URemoteControlPreset>{ this }]() { TSet<URemoteControlBinding*> ModifiedBindings; if (URemoteControlPreset* Preset = PresetPtr.Get()) { for (URemoteControlBinding* Binding : Preset->Bindings) { UObject* NewObject = nullptr; UObject* ResolvedBinding = Binding->Resolve(); static const FName NDisplayConfigurationData = "DisplayClusterConfigurationData"; if (ResolvedBinding && ResolvedBinding->GetClass()->GetFName() == NDisplayConfigurationData) { AActor* BindingOwnerActor = ResolvedBinding->GetTypedOuter<AActor>(); if (OwnerActor == BindingOwnerActor) { // Replace binding static const FName ConfigDataName = "CurrentConfigData"; FProperty* ConfigDataProperty = BindingOwnerActor->GetClass()->FindPropertyByName(ConfigDataName); if (void* NewConfigData = ConfigDataProperty->ContainerPtrToValuePtr<void>(BindingOwnerActor)) { if (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ConfigDataProperty)) { NewObject = ObjectProperty->GetObjectPropertyValue(NewConfigData); } } } } if (NewObject) { ModifiedBindings.Add(Binding); PresetPtr->Modify(); Binding->Modify(); Binding->SetBoundObject(NewObject); } for (const TSharedPtr<FRemoteControlField>& Entity : PresetPtr->Registry->GetExposedEntities<FRemoteControlField>()) { for (TWeakObjectPtr<URemoteControlBinding> WeakBinding : Entity->Bindings) { if (!WeakBinding.IsValid()) { continue; } if (ModifiedBindings.Contains(WeakBinding.Get())) { PresetPtr->PerFrameUpdatedEntities.Add(Entity->GetId()); } } } } } }))
```

<a id="sym-892262"></a>

## URemoteControlPreset::HandleDisplayClusterConfigChange::__anon37723ca60c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1538 · function

```
URemoteControlPreset::HandleDisplayClusterConfigChange::__anon37723ca60c02()
```

Лямбда AST · строки 1538–1593

```
1537 Захват лямбды — [OwnerActor, PresetPtr = TWeakObjectPtr<URemoteControlPreset>{ this }]
1539 Объявляет — TSet<URemoteControlBinding*> ModifiedBindings;
1541 Если (URemoteControlPreset* Preset = PresetPtr.Get())
1543   Перебор — for (URemoteControlBinding* Binding : Preset->Bindings)
1545     Объявляет — UObject* NewObject = nullptr;
1546     Объявляет — UObject* ResolvedBinding = Binding->Resolve();
1548     Объявляет — static const FName NDisplayConfigurationData = "DisplayClusterConfigurationData";
1549     Если (ResolvedBinding && ResolvedBinding->GetClass()->GetFName() == NDisplayConfigurationData)
1551       Объявляет — AActor* BindingOwnerActor = ResolvedBinding->GetTypedOuter<AActor>();
1552       Если (OwnerActor == BindingOwnerActor)
1555         Объявляет — static const FName ConfigDataName = "CurrentConfigData";
1556         Объявляет — FProperty* ConfigDataProperty = BindingOwnerActor->GetClass()->FindPropertyByName(ConfigDataName);
1558         Если (void* NewConfigData = ConfigDataProperty->ContainerPtrToValuePtr<void>(BindingOwnerActor))
1560           Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ConfigDataProperty))
1562             Записывает в NewObject значение ObjectProperty->GetObjectPropertyValue(NewConfigData)
1568     Если (NewObject)
1570       Вызывает ModifiedBindings.Add(Binding)
1571       Вызывает PresetPtr->Modify()
1572       Вызывает Binding->Modify()
1573       Вызывает Binding->SetBoundObject(NewObject)
1576     Перебор — for (const TSharedPtr<FRemoteControlField>& Entity : PresetPtr->Registry->GetExposedEntities<FRemoteControlField>())
1578       Перебор — for (TWeakObjectPtr<URemoteControlBinding> WeakBinding : Entity->Bindings)
1580         Если (!WeakBinding.IsValid())
1582           Переходит к следующей итерации — continue;
1585         Если (ModifiedBindings.Contains(WeakBinding.Get()))
1587           Вызывает PresetPtr->PerFrameUpdatedEntities.Add(Entity->GetId())
```

<a id="sym-892263"></a>

## URemoteControlPreset::GetWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1597 · function

```
UWorld * URemoteControlPreset::GetWorld(const URemoteControlPreset * Preset,bool bAllowPIE)
```

AST · строки 1597–1640

```
1599 Если (Preset && Preset->IsEmbeddedPreset())
1601   Объявляет — UWorld* EmbeddedPresetWorld = Preset->GetEmbeddedWorld();
1603   Если (EmbeddedPresetWorld)
1605     Возвращает EmbeddedPresetWorld
1609 Ветка препроцессора — #if WITH_EDITOR
1610   Если (GEditor)
1612     Если (bAllowPIE)
1614       Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
1616       Если (PIEWorldContext)
1618         Возвращает PIEWorldContext->World()
1622     Возвращает GEditor->GetEditorWorldContext(false).World()
1625   Если (GWorld)
1627     Возвращает GWorld
1631 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
1633   Если (WorldContext.WorldType == EWorldType::Game)
1635     Возвращает WorldContext.World()
1639 Возвращает nullptr
```

<a id="sym-892264"></a>

## URemoteControlPreset::GetWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1642 · function

```
UWorld * URemoteControlPreset::GetWorld(bool bAllowPIE) const
```

Возвращает результат URemoteControlPreset::GetWorld с аргументами this, bAllowPIE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1642–1645

```
1644 Возвращает URemoteControlPreset::GetWorld(this, bAllowPIE)
```

<a id="sym-892265"></a>

## URemoteControlPreset::GetEmbeddedWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1647 · function

```
UWorld * URemoteControlPreset::GetEmbeddedWorld() const
```

AST · строки 1647–1658

```
1649 Если (UObject* Outer = GetOuter())
1651   Если (UWorld* OuterWorld = Outer->GetWorld())
1653     Возвращает OuterWorld
1657 Возвращает nullptr
```

<a id="sym-892266"></a>

## URemoteControlPreset::IsEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1660 · function

```
bool URemoteControlPreset::IsEmbeddedPreset() const
```

AST · строки 1660–1676

```
1662 Объявляет — UObject* Outer = GetOuter();
1664 Если (!Outer)
1666   Возвращает false
1670 Если (Outer->IsA<UPackage>())
1672   Возвращает false
1675 Возвращает true
```

<a id="sym-892267"></a>

## URemoteControlPreset::GetEntityName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1678 · function

```
FName URemoteControlPreset::GetEntityName(const FName InDesiredName,UObject * InObject,const FRCFieldPathInfo & InFieldPath) const
```

AST · строки 1678–1699

```
1680 Объявляет — FName DesiredName = InDesiredName;
1682 Если (DesiredName == NAME_None)
1684   Объявляет — FProperty* Property = InFieldPath.GetResolvedData().Field;
1685   Вызывает check(Property)
1687   Объявляет — FString FieldPath;
1689   Ветка препроцессора — #if WITH_EDITOR
1690     Записывает в FieldPath значение Property->GetDisplayNameText().ToString()
1691     Ветка препроцессора — #else
1692       Записывает в FieldPath значение InFieldPath.GetFieldName().ToString()
1695   Записывает в DesiredName значение *FString::Printf(TEXT("%s"), *FieldPath)
1698 Возвращает DesiredName
```

<a id="sym-892268"></a>

## URemoteControlPreset::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1701 · function

```
TOptional<FRemoteControlFunction> URemoteControlPreset::GetFunction(FName FunctionLabel) const
```

AST с фрагментами · строки 1701–1706

```
1703 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetFunction(GetExposedEntityId(FunctionLabel));
1705 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-892269"></a>

## URemoteControlPreset::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1708 · function

```
TOptional<FRemoteControlFunction> URemoteControlPreset::GetFunction(FGuid FunctionId) const
```

AST · строки 1708–1717

```
1710 Объявляет — TOptional<FRemoteControlFunction> OptionalFunction;
1711 Если (TSharedPtr<FRemoteControlFunction> RCFunction = Registry->GetExposedEntity<FRemoteControlFunction>(FunctionId))
1713   Записывает в OptionalFunction значение *RCFunction
1716 Возвращает OptionalFunction
```

<a id="sym-892270"></a>

## URemoteControlPreset::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1719 · function

```
TOptional<FRemoteControlProperty> URemoteControlPreset::GetProperty(FName PropertyLabel) const
```

AST с фрагментами · строки 1719–1724

```
1721 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetProperty(GetExposedEntityId(PropertyLabel));
1723 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-892271"></a>

## URemoteControlPreset::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1726 · function

```
TOptional<FRemoteControlProperty> URemoteControlPreset::GetProperty(FGuid PropertyId) const
```

AST · строки 1726–1735

```
1728 Объявляет — TOptional<FRemoteControlProperty> OptionalProperty;
1729 Если (TSharedPtr<FRemoteControlProperty> RCProperty = Registry->GetExposedEntity<FRemoteControlProperty>(PropertyId))
1731   Записывает в OptionalProperty значение *RCProperty
1734 Возвращает OptionalProperty
```

<a id="sym-892272"></a>

## URemoteControlPreset::RenameField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1737 · function

```
void URemoteControlPreset::RenameField(FName OldFieldLabel,FName NewFieldLabel)
```

AST · строки 1737–1740

```
1739 Вызывает RenameExposedEntity(GetExposedEntityId(OldFieldLabel), NewFieldLabel)
```

<a id="sym-892273"></a>

## URemoteControlPreset::ResolveExposedProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1743 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<FExposedProperty> URemoteControlPreset::ResolveExposedProperty(FName PropertyLabel) const
```

AST · строки 1743–1754

```
1745 Объявляет — TOptional<FExposedProperty> OptionalExposedProperty;
1746 Если (TSharedPtr<FRemoteControlProperty> RCProp = Registry->GetExposedEntity<FRemoteControlProperty>(GetExposedEntityId(PropertyLabel)))
1748   Записывает в OptionalExposedProperty значение FExposedProperty()
1749   Записывает в OptionalExposedProperty->OwnerObjects значение RCProp->GetBoundObjects()
1750   Записывает в OptionalExposedProperty->Property значение RCProp->GetProperty()
1753 Возвращает OptionalExposedProperty
```

<a id="sym-892274"></a>

## URemoteControlPreset::ResolveExposedFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1758 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<FExposedFunction> URemoteControlPreset::ResolveExposedFunction(FName FunctionLabel) const
```

AST · строки 1758–1770

```
1760 Объявляет — TOptional<FExposedFunction> OptionalExposedFunction;
1761 Если (TSharedPtr<FRemoteControlFunction> RCProp = Registry->GetExposedEntity<FRemoteControlFunction>(GetExposedEntityId(FunctionLabel)))
1763   Записывает в OptionalExposedFunction значение FExposedFunction()
1764   Записывает в OptionalExposedFunction->DefaultParameters значение RCProp->FunctionArguments
1765   Записывает в OptionalExposedFunction->OwnerObjects значение RCProp->GetBoundObjects()
1766   Записывает в OptionalExposedFunction->Function значение RCProp->GetFunction()
1769 Возвращает OptionalExposedFunction
```

<a id="sym-892275"></a>

## URemoteControlPreset::Unexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1773 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void URemoteControlPreset::Unexpose(FName EntityLabel)
```

AST · строки 1773–1776

```
1775 Вызывает Unexpose(GetExposedEntityId(EntityLabel))
```

<a id="sym-892276"></a>

## URemoteControlPreset::Unexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1778 · function

```
void URemoteControlPreset::Unexpose(const FGuid & EntityId)
```

AST · строки 1778–1800

```
1780 Если (EntityId.IsValid() && Registry->GetExposedEntity(EntityId).IsValid())
1782   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Undo, GetPresetId(), OnEntityExposed(), this, EntityId)
1783   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Redo, GetPresetId(), OnEntityUnexposed(), this, EntityId)
1785   Вызывает OnEntityUnexposedDelegate.Broadcast(this, EntityId)
1787   Вызывает Registry->Modify()
1788   Вызывает Registry->RemoveExposedEntity(EntityId)
1790   Вызывает PropertyIdRegistry->Modify()
1791   Вызывает PropertyIdRegistry->RemoveIdentifiedField(EntityId)
1793   Если (FRCCachedFieldData* CachedData = FieldCache.Find(EntityId))
1795     Вызывает Layout.RemoveField(CachedData->LayoutGroupId, EntityId)
1796     Вызывает FieldCache.Remove(EntityId)
1797     Вызывает PropertyWatchers.Remove(EntityId)
```

<a id="sym-892277"></a>

## URemoteControlPreset::CacheLayoutData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1802 · function

```
void URemoteControlPreset::CacheLayoutData()
```

Передаёт управление CacheFieldLayoutData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1802–1805

```
1804 Вызывает CacheFieldLayoutData()
```

<a id="sym-892278"></a>

## URemoteControlPreset::CacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1807 · function

```
void URemoteControlPreset::CacheControllersLabels() const
```

AST · строки 1807–1813

```
1809 Если (ControllerContainer)
1811   Вызывает ControllerContainer->CacheControllersLabels()
```

<a id="sym-892279"></a>

## URemoteControlPreset::ResolvedBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1815 · function

```
TArray<UObject * > URemoteControlPreset::ResolvedBoundObjects(FName FieldLabel)
```

AST · строки 1815–1825

```
1817 Объявляет — TArray<UObject*> Objects;
1819 Если (TSharedPtr<FRemoteControlField> Field = Registry->GetExposedEntity<FRemoteControlField>(GetExposedEntityId(FieldLabel)))
1821   Записывает в Objects значение Field->GetBoundObjects()
1824 Возвращает Objects
```

<a id="sym-892280"></a>

## URemoteControlPreset::RebindUnboundEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1827 · function

```
void URemoteControlPreset::RebindUnboundEntities()
```

AST · строки 1827–1833

```
1829 Вызывает Modify()
1830 Вызывает RebindingManager->Rebind(this)
1831 Вызывает Algo::Transform(Registry->GetExposedEntities(), PerFrameUpdatedEntities, [](const TSharedPtr<FRemoteControlEntity>& Entity) { return Entity->GetId(); })
1832 Вызывает PropertyIdRegistry->Initialize()
```

<a id="sym-892281"></a>

## URemoteControlPreset::RebindUnboundEntities::__anon37723ca60d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1831 · function

```
URemoteControlPreset::RebindUnboundEntities::__anon37723ca60d02(const TSharedPtr<FRemoteControlEntity>& Entity)
```

Лямбда AST · строки 1831–1831

```
1831 Захват лямбды — []
1831 Возвращает Entity->GetId()
```

<a id="sym-892282"></a>

## URemoteControlPreset::RebindAllEntitiesUnderSameActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1835 · function

```
void URemoteControlPreset::RebindAllEntitiesUnderSameActor(const FGuid & EntityId,AActor * NewActor,bool bUseRebindingContext)
```

AST · строки 1835–1841

```
1837 Если (TSharedPtr<FRemoteControlEntity> Entity = Registry->GetExposedEntity(EntityId))
1839   Вызывает RebindingManager->RebindAllEntitiesUnderSameActor(this, Entity, NewActor, bUseRebindingContext)
```

<a id="sym-892283"></a>

## URemoteControlPreset::RenewEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1843 · function

```
void URemoteControlPreset::RenewEntityIds()
```

AST · строки 1843–1894

```
1845 Вызывает Modify()
1847 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> ExposedEntities = Registry->GetExposedEntities();
1850 Объявляет — TMap<FGuid, FGuid> EntityIdMap;
1851 Вызывает EntityIdMap.Reserve(ExposedEntities.Num())
1853 Перебор — for (const TSharedPtr<FRemoteControlEntity>& Entity : ExposedEntities)
1855   Если (Entity)
1857     Объявляет — const FGuid OldEntityId = Entity->Id;
1858     Записывает в Entity->Id значение FGuid::NewGuid()
1859     Вызывает EntityIdMap.Add(OldEntityId, Entity->Id)
1864 Вызывает Registry->CacheLabels()
1867 Вызывает PropertyIdRegistry->UpdateEntityIds(EntityIdMap)
1868 Вызывает Layout.UpdateEntityIds(EntityIdMap)
1871 Перебор — for (TPair<FName, FGuid>& NameToGuid : NameToGuidMap)
1873   Если (const FGuid* FoundNewId = EntityIdMap.Find(NameToGuid.Value))
1875     Записывает в NameToGuid.Value значение *FoundNewId
1879 Вызывает RehashMap(FieldCache, EntityIdMap)
1880 Вызывает RehashMap(PropertyWatchers, EntityIdMap)
1881 Вызывает RehashMap(PreObjectsModifiedCache, EntityIdMap)
1882 Вызывает RehashMap(PreObjectsModifiedActorCache, EntityIdMap)
1883 Вызывает RehashMap(PreMaterialModifiedCache, EntityIdMap)
1884 Вызывает RehashSet(PerFrameModifiedProperties, EntityIdMap)
1885 Вызывает RehashSet(PerFrameUpdatedEntities, EntityIdMap)
1887 Если (ControllerContainer)
1889   Вызывает ControllerContainer->UpdateEntityIds(EntityIdMap)
1893 Вызывает OnPropertyIdsRenewed().Broadcast(this, EntityIdMap)
```

<a id="sym-892284"></a>

## URemoteControlPreset::RenewControllerIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1896 · function

```
void URemoteControlPreset::RenewControllerIds()
```

AST · строки 1896–1922

```
1898 Если (!ControllerContainer)
1900   Завершает вызов без значения
1903 Ветка препроцессора — #if WITH_EDITOR
1904   Вызывает ControllerContainer->Modify()
1908 Объявляет — TMap<FGuid, FGuid> ControllerIdMap;
1909 Вызывает ControllerIdMap.Reserve(ControllerContainer->VirtualProperties.Num())
1911 Перебор — for (const TObjectPtr<URCVirtualPropertyBase>& Controller : ControllerContainer->VirtualProperties)
1913   Объявляет — const FGuid OldControllerId = Controller->Id;
1914   Записывает в Controller->Id значение FGuid::NewGuid()
1915   Вызывает ControllerIdMap.Add(OldControllerId, Controller->Id)
1919 Вызывает CacheControllersLabels()
1921 Вызывает OnControllerIdsRenewed().Broadcast(this, ControllerIdMap)
```

<a id="sym-892285"></a>

## URemoteControlPreset::SetControllerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1924 · function

```
FName URemoteControlPreset::SetControllerDisplayName(FGuid InControllerGuid,const FName & InNewName) const
```

AST · строки 1924–1931

```
1926 Если (ControllerContainer)
1928   Возвращает ControllerContainer->SetControllerDisplayName(InControllerGuid, InNewName)
1930 Возвращает NAME_None
```

<a id="sym-892286"></a>

## URemoteControlPreset::NotifyExposedPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1933 · function

```
void URemoteControlPreset::NotifyExposedPropertyChanged(FName PropertyLabel)
```

AST · строки 1933–1939

```
1935 Если (TSharedPtr<FRemoteControlProperty> ExposedProperty = GetExposedEntity<FRemoteControlProperty>(GetExposedEntityId(PropertyLabel)).Pin())
1937   Вызывает PerFrameModifiedProperties.Add(ExposedProperty->GetId())
```

<a id="sym-892287"></a>

## URemoteControlPreset::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1941 · function

```
void URemoteControlPreset::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 1941–1969

```
1943 Вызывает Super::Serialize(Ar)
1945 Вызывает Ar.UsingCustomVersion(FRemoteControlObjectVersion::GUID)
1947 Если (Ar.IsLoading())
1949   Если (!PresetId.IsValid())
1951     Записывает в PresetId значение FGuid::NewGuid()
1954   Ветка препроцессора — #if WITH_EDITOR
1956     Если (Ar.CustomVer(FRemoteControlObjectVersion::GUID) < FRemoteControlObjectVersion::AddedPerPresetModifyOperationFlags)
1958       Объявляет — const URemoteControlSettings* Settings = GetDefault<URemoteControlSettings>();
1960       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Settings->bProtocolsGenerateTransactions_DEPRECATED)
1963       Записывает в ModifyOperationFlagsForProtocols значение ERCModifyOperationFlags::None
1965       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-892288"></a>

## URemoteControlPreset::GetFieldPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1971 · function

```
FRemoteControlField * URemoteControlPreset::GetFieldPtr(FGuid FieldId)
```

AST · строки 1971–1974

```
1973 Возвращает Registry->GetExposedEntity<FRemoteControlField>(FieldId).Get()
```

<a id="sym-892289"></a>

## URemoteControlPreset::FindEntityById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1976 · function

```
TSharedPtr<const FRemoteControlEntity> URemoteControlPreset::FindEntityById(const FGuid & EntityId,const UScriptStruct * EntityType) const
```

Возвращает результат Registry->GetExposedEntity с аргументами EntityId, EntityType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1976–1979

```
1978 Возвращает Registry->GetExposedEntity(EntityId, EntityType)
```

<a id="sym-892290"></a>

## URemoteControlPreset::FindEntityById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1981 · function

```
TSharedPtr<FRemoteControlEntity> URemoteControlPreset::FindEntityById(const FGuid & EntityId,const UScriptStruct * EntityType)
```

Возвращает результат Registry->GetExposedEntity с аргументами EntityId, EntityType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1981–1984

```
1983 Возвращает Registry->GetExposedEntity(EntityId, EntityType)
```

<a id="sym-892291"></a>

## URemoteControlPreset::GetExposedEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1986 · function

```
FGuid URemoteControlPreset::GetExposedEntityId(FName EntityLabel) const
```

AST · строки 1986–1993

```
1988 Если (const FGuid* FoundGuid = NameToGuidMap.Find(EntityLabel))
1990   Возвращает *FoundGuid
1992 Возвращает Registry->GetExposedEntityId(EntityLabel)
```

<a id="sym-892292"></a>

## URemoteControlPreset::GetEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 1995 · function

```
TArray<TSharedPtr<FRemoteControlEntity>> URemoteControlPreset::GetEntities(UScriptStruct * EntityType)
```

Возвращает результат Registry->GetExposedEntities с аргументами EntityType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1995–1998

```
1997 Возвращает Registry->GetExposedEntities(EntityType)
```

<a id="sym-892293"></a>

## URemoteControlPreset::GetEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2000 · function

```
TArray<TSharedPtr<const FRemoteControlEntity>> URemoteControlPreset::GetEntities(UScriptStruct * EntityType) const
```

AST · строки 2000–2003

```
2002 Возвращает const_cast<const URemoteControlExposeRegistry*>(ToRawPtr(Registry))->GetExposedEntities(EntityType)
```

<a id="sym-892294"></a>

## URemoteControlPreset::GetExposedEntityType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2005 · function

```
const UScriptStruct * URemoteControlPreset::GetExposedEntityType(const FGuid & ExposedEntityId) const
```

Возвращает результат Registry->GetExposedEntityType с аргументами ExposedEntityId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2005–2008

```
2007 Возвращает Registry->GetExposedEntityType(ExposedEntityId)
```

<a id="sym-892295"></a>

## URemoteControlPreset::GetExposedEntityTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2010 · function

```
const TSet<TObjectPtr<UScriptStruct>> & URemoteControlPreset::GetExposedEntityTypes() const
```

Возвращает результат Registry->GetExposedEntityTypes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2010–2013

```
2012 Возвращает Registry->GetExposedEntityTypes()
```

<a id="sym-892296"></a>

## URemoteControlPreset::HasEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2015 · function

```
const bool URemoteControlPreset::HasEntities() const
```

AST · строки 2015–2018

```
2017 Возвращает !Registry->IsEmpty()
```

<a id="sym-892297"></a>

## URemoteControlPreset::RenameExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2020 · function

```
FName URemoteControlPreset::RenameExposedEntity(const FGuid & ExposedEntityId,FName NewLabel)
```

AST · строки 2020–2036

```
2022 Вызывает Registry->Modify()
2024 Объявляет — FName OldLabel = FName(TEXT("Invalid Label"));
2025 Если (const TSharedPtr<FRemoteControlEntity>& Entity = Registry->GetExposedEntity(ExposedEntityId))
2027   Записывает в OldLabel значение Entity->GetLabel()
2030 Объявляет — const FName AssignedLabel = Registry->RenameExposedEntity(ExposedEntityId, NewLabel);
2032 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, FName, FName>(ERCTransaction::Undo, GetPresetId(), OnFieldRenamed(), this, AssignedLabel, OldLabel)
2033 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, FName, FName>(ERCTransaction::Redo, GetPresetId(), OnFieldRenamed(), this, OldLabel, AssignedLabel)
2035 Возвращает AssignedLabel
```

<a id="sym-892298"></a>

## URemoteControlPreset::IsExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2038 · function

```
bool URemoteControlPreset::IsExposed(const FGuid & ExposedEntityId) const
```

AST · строки 2038–2046

```
2040 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URemoteControlPreset::IsExposed)
2041 Если (FieldCache.Contains(ExposedEntityId))
2043   Возвращает true
2045 Возвращает Registry->GetExposedEntity(ExposedEntityId).IsValid()
```

<a id="sym-892299"></a>

## URemoteControlPreset::GetField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2048 · function

```
TOptional<FRemoteControlField> URemoteControlPreset::GetField(FGuid FieldId) const
```

AST · строки 2048–2058

```
2050 Объявляет — TOptional<FRemoteControlField> Field;
2052 Если (TSharedPtr<FRemoteControlField> FieldPtr = Registry->GetExposedEntity<FRemoteControlField>(FieldId))
2054   Записывает в Field значение *FieldPtr
2057 Возвращает Field
```

<a id="sym-892300"></a>

## URemoteControlPreset::OnExpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2060 · function

```
void URemoteControlPreset::OnExpose(const FExposeInfo & Info)
```

AST · строки 2060–2084

```
2062 Объявляет — FRCCachedFieldData CachedData;
2064 Объявляет — FGuid FieldGroupId = !Info.LayoutGroupId.IsValid() ? DefaultGroupId : Info.LayoutGroupId;
2065 Объявляет — FRemoteControlPresetGroup* Group = Layout.GetGroup(FieldGroupId);
2066 Если (!Group)
2068   Записывает в Group значение &Layout.GetDefaultGroup()
2071 Записывает в CachedData.LayoutGroupId значение FieldGroupId
2072 Записывает в CachedData.OwnerObjectAlias значение Info.Alias
2073 Записывает в FieldCache.FindOrAdd(Info.FieldId) значение CachedData
2075 Если (FRemoteControlField* Field = GetFieldPtr(Info.FieldId))
2077   Вызывает NameToGuidMap.Add(Field->GetLabel(), Info.FieldId)
2078   Вызывает Layout.AddField(FieldGroupId, Info.FieldId)
2079   Вызывает OnEntityExposed().Broadcast(this, Info.FieldId)
2081   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Undo, GetPresetId(), OnEntityUnexposed(), this, Info.FieldId)
2082   Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Redo, GetPresetId(), OnEntityExposed(), this, Info.FieldId)
```

<a id="sym-892301"></a>

## URemoteControlPreset::OnUnexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2086 · function

```
void URemoteControlPreset::OnUnexpose(FGuid UnexposedFieldId)
```

AST · строки 2086–2108

```
2088 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Undo, GetPresetId(), OnEntityExposed(), this, UnexposedFieldId)
2089 Вызывает FRCTransactionListenerHelper<URemoteControlPreset*, const FGuid&>(ERCTransaction::Redo, GetPresetId(), OnEntityUnexposed(), this, UnexposedFieldId)
2091 Вызывает OnEntityUnexposed().Broadcast(this, UnexposedFieldId)
2093 Объявляет — FRCCachedFieldData CachedData = FieldCache.FindChecked(UnexposedFieldId);
2095 Вызывает Layout.RemoveField(CachedData.LayoutGroupId, UnexposedFieldId)
2097 Вызывает FieldCache.Remove(UnexposedFieldId)
2099 Объявляет — FName FieldLabel;
2100 Цикл — for (auto It = NameToGuidMap.CreateIterator(); It; ++It)
2102   Если (It.Value() == UnexposedFieldId)
2104     Записывает в FieldLabel значение It.Key()
2105     Вызывает It.RemoveCurrent()
```

<a id="sym-892302"></a>

## URemoteControlPreset::CacheFieldLayoutData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2110 · function

```
void URemoteControlPreset::CacheFieldLayoutData()
```

AST · строки 2110–2119

```
2112 Перебор — for (FRemoteControlPresetGroup& Group : Layout.AccessGroups())
2114   Цикл — for (auto It = Group.AccessFields().CreateIterator(); It; ++It)
2116     Записывает в FieldCache.FindOrAdd(*It).LayoutGroupId значение Group.Id
```

<a id="sym-892303"></a>

## URemoteControlPreset::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2121 · function

```
void URemoteControlPreset::OnObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

AST · строки 2121–2258

```
2124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URemoteControlPreset::OnObjectPropertyChanged)
2127 Если (bReentryGuard)
2129   Завершает вызов без значения
2131 Объявляет — TGuardValue<bool> Guard(bReentryGuard, true);
2134 Если (Object == this->GetPackage() && Event.ChangeType == EPropertyChangeType::Redirected)
2136   Перебор — for (const TSharedPtr<FRemoteControlEntity>& Entity : Registry->GetExposedEntities<FRemoteControlEntity>())
2138     Вызывает PerFrameUpdatedEntities.Add(Entity->GetId())
2140   Завершает вызов без значения
2143 Если (Object == this && Event.Property && Event.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URemoteControlPreset, Metadata))
2146   Вызывает OnMetadataModified().Broadcast(this)
2147   Завершает вызов без значения
2150 Если (Object && Object->GetClass()->GetName() == TEXT("DisplayClusterConfigurationData"))
2152   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URemoteControlPreset::OnObjectPropertyChanged::HandleDisplayClusterConfigChange)
2155   Вызывает HandleDisplayClusterConfigChange(Object)
2156   Завершает вызов без значения
2159 Объявляет — TMap<URemoteControlBinding*, UObject*> BoundObjectsCache;
2161 Если (Event.Property == nullptr)
2163   Если (Event.MemberProperty == nullptr)
2166     Перебор — for (TSharedPtr<FRemoteControlProperty> Property : Registry->GetExposedEntities<FRemoteControlProperty>())
2168       Объявляет — bool bPropertyModified = false;
2170       Перебор — for (TWeakObjectPtr<URemoteControlBinding> Binding : Property->GetBindings())
2172         Если (!Binding.IsValid())
2174           Переходит к следующей итерации — continue;
2177         Если (UObject** BoundObject = BoundObjectsCache.Find(Binding.Get()))
2179           Если (Object == *BoundObject)
2181             Вызывает PerFrameModifiedProperties.Add(Property->GetId())
2182             Выходит из ближайшего цикла или switch — break;
2185         Иначе
2187           Объявляет — UObject* ResolvedObject = Binding->Resolve();
2188           Вызывает BoundObjectsCache.Add(Binding.Get(), ResolvedObject)
2190           Если (Object == ResolvedObject)
2192             Вызывает PerFrameModifiedProperties.Add(Property->GetId())
2193             Выходит из ближайшего цикла или switch — break;
2200 Иначе
2202   Цикл — for (auto Iter = PreObjectsModifiedCache.CreateIterator(); Iter; ++Iter)
2204     Объявляет — FGuid& PropertyId = Iter.Key();
2205     Объявляет — FPreObjectsModifiedCache& CacheEntry = Iter.Value();
2207     Если (CacheEntry.Objects.Contains(Object) && CacheEntry.Property == Event.Property)
2210       Если (TSharedPtr<FRemoteControlProperty> Property = Registry->GetExposedEntity<FRemoteControlProperty>(PropertyId))
2212         Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "(%ls) Change detected on %ls::%ls", *GetName(), *Object->GetName(), *Event.Property->GetName())
2213         Вызывает PerFrameModifiedProperties.Add(Property->GetId())
2214         Вызывает Property->OnObjectPropertyChanged(Object, Event)
2215         Вызывает Iter.RemoveCurrent()
2219   Цикл — for (auto Iter = PreMaterialModifiedCache.CreateIterator(); Iter; ++Iter)
2221     Объявляет — FGuid& PropertyId = Iter.Key();
2222     Объявляет — FPreMaterialModifiedCache& CacheEntry = Iter.Value();
2223     Если (TSharedPtr<FRemoteControlProperty> Property = Registry->GetExposedEntity<FRemoteControlProperty>(PropertyId))
2225       Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(Object))
2227         Если (CacheEntry.bHadValue && MeshComponent->OverrideMaterials.IsValidIndex(CacheEntry.ArrayIndex) && MeshComponent->OverrideMaterials[CacheEntry.ArrayIndex] == NULL)
2229           Объявляет — FRCResetToDefaultArgs Args;
2230           Записывает в Args.Property значение Event.Property
2231           Записывает в Args.Path значение Property->FieldPathInfo.ToPathPropertyString()
2232           Записывает в Args.ArrayIndex значение Property->FieldPathInfo.Segments[0].ArrayIndex
2233           Записывает в Args.bCreateTransaction значение false
2234           Объявляет — IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get();
2235           Вызывает RemoteControlModule.ResetToDefaultValue(Object, Args)
2239     Вызывает Iter.RemoveCurrent()
2243 Цикл — for (auto Iter = PreObjectsModifiedActorCache.CreateIterator(); Iter; ++Iter)
2245   Объявляет — FGuid& ActorId = Iter.Key();
2246   Объявляет — FPreObjectsModifiedCache& CacheEntry = Iter.Value();
2248   Если (CacheEntry.Objects.Contains(Object) && CacheEntry.Property == Event.Property)
2251     Если (TSharedPtr<FRemoteControlActor> RCActor = GetExposedEntity<FRemoteControlActor>(ActorId).Pin())
2253       Вызывает OnActorPropertyModified().Broadcast(this, *RCActor, Object, CacheEntry.MemberProperty)
2254       Вызывает Iter.RemoveCurrent()
```

<a id="sym-892304"></a>

## URemoteControlPreset::OnPreObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2260 · function

```
void URemoteControlPreset::OnPreObjectPropertyChanged(UObject * Object,const class FEditPropertyChain & PropertyChain)
```

AST · строки 2260–2357

```
2262 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URemoteControlPreset::OnPreObjectPropertyChanged)
2263 Операция — using PropertyNode = TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode;
2266 Объявляет — PropertyNode* Head = PropertyChain.GetHead();
2267 Если (!Head || !Head->GetValue())
2269   Завершает вызов без значения
2272 Объявляет — PropertyNode* Tail = PropertyChain.GetTail();
2273 Если (!Tail || !Tail->GetValue())
2275   Завершает вызов без значения
2278 Перебор — for (const TSharedPtr<FRemoteControlEntity>& Entity : Registry->GetExposedEntities(FRemoteControlActor::StaticStruct()))
2280   Если (TSharedPtr<FRemoteControlActor> RCActor = StaticCastSharedPtr<FRemoteControlActor>(Entity))
2282     Объявляет — FString ActorPath = RCActor->Path.ToString();
2283     Если (Object->GetPathName() == ActorPath || Object->GetTypedOuter<AActor>()->GetPathName() == ActorPath)
2285       Объявляет — FPreObjectsModifiedCache& CacheEntry = PreObjectsModifiedActorCache.FindOrAdd(RCActor->GetId());
2290       Объявляет — bool bParentObjectCached = CacheEntry.Objects.ContainsByPredicate([Object](UObject* InObjectToCompare){ return InObjectToCompare->GetTypedOuter<AActor>() == Object; });
2291       Если (CacheEntry.Property == PropertyChain.GetActiveNode()->GetValue() || CacheEntry.MemberProperty == PropertyChain.GetActiveMemberNode()->GetValue() || bParentObjectCached)
2295         Переходит к следующей итерации — continue;
2298       Вызывает CacheEntry.Objects.AddUnique(Object)
2299       Записывает в CacheEntry.Property значение PropertyChain.GetActiveNode()->GetValue()
2300       Записывает в CacheEntry.MemberProperty значение PropertyChain.GetActiveMemberNode()->GetValue()
2305 Перебор — for (TSharedPtr<FRemoteControlProperty> RCProperty : Registry->GetExposedEntities<FRemoteControlProperty>())
2308   Если (PreObjectsModifiedCache.Contains(RCProperty->GetId()))
2310     Переходит к следующей итерации — continue;
2313   Объявляет — TArray<UObject*> BoundObjects = RCProperty->GetBoundObjects();
2314   Если (BoundObjects.Num() == 0)
2316     Переходит к следующей итерации — continue;
2319   Перебор — for (UObject* BoundObject : BoundObjects)
2321     Если (BoundObject == Object || BoundObject->GetOuter() == Object)
2323       Если (FProperty* ExposedProperty = RCProperty->GetProperty())
2325         Объявляет — bool bHasFound = false;
2326         Объявляет — PropertyNode* Current = Tail;
2327         Цикл с условием — while (Current && bHasFound == false)
2330           Если (ExposedProperty == Current->GetValue())
2332             Записывает в bHasFound значение true
2334             Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(Object))
2336               Если (PropertyChain.GetActiveNode()->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials))
2338                 Объявляет — FPreMaterialModifiedCache& NewEntry = PreMaterialModifiedCache.FindOrAdd(RCProperty->GetId());
2339                 Записывает в NewEntry.ArrayIndex значение RCProperty->FieldPathInfo.Segments[0].ArrayIndex
2340                 Записывает в NewEntry.bHadValue значение MeshComponent->OverrideMaterials.IsValidIndex(NewEntry.ArrayIndex) && MeshComponent->OverrideMaterials[NewEntry.ArrayIndex] != NULL
2344             Объявляет — FPreObjectsModifiedCache& NewEntry = PreObjectsModifiedCache.FindOrAdd(RCProperty->GetId());
2345             Вызывает NewEntry.Objects.AddUnique(Object)
2346             Записывает в NewEntry.Property значение PropertyChain.GetActiveNode()->GetValue()
2347             Записывает в NewEntry.MemberProperty значение PropertyChain.GetActiveMemberNode()->GetValue()
2351           Записывает в Current значение Current->GetPrevNode()
```

<a id="sym-892305"></a>

## URemoteControlPreset::OnPreObjectPropertyChanged::__anon37723ca60e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2290 · function

```
URemoteControlPreset::OnPreObjectPropertyChanged::__anon37723ca60e02(UObject* InObjectToCompare)
```

Лямбда AST · строки 2290–2290

```
2290 Захват лямбды — [Object]
2290 Возвращает InObjectToCompare->GetTypedOuter<AActor>() == Object
```

<a id="sym-892306"></a>

## URemoteControlPreset::OnObjectTransacted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2359 · function

```
void URemoteControlPreset::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 2359–2459

```
2361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URemoteControlPreset::OnObjectTransacted)
2363 Если (InTransactionEvent.GetEventType() != ETransactionObjectEventType::Finalized || InObject == nullptr)
2365   Завершает вызов без значения
2372 Объявляет — const bool bHasRootComponentChanged = InTransactionEvent.GetChangedProperties().Contains("RootComponent");
2375 Объявляет — bool bIsObjectBound = false;
2376 Перебор — for (const URemoteControlBinding* Binding : Bindings)
2378   Если (Binding && Binding->IsBound(InObject))
2380     Записывает в bIsObjectBound значение true
2381     Выходит из ближайшего цикла или switch — break;
2383   Если (bHasRootComponentChanged && Binding)
2385     Если (UActorComponent* Component = Cast<UActorComponent>(Binding->Resolve()))
2387       Если (Component->GetOwner() == InObject)
2389         Записывает в bIsObjectBound значение true
2390         Выходит из ближайшего цикла или switch — break;
2396 Если (bIsObjectBound == false)
2398   Завершает вызов без значения
2402 Перебор — for (const TSharedPtr<FRemoteControlProperty>& Property : Registry->GetExposedEntities<FRemoteControlProperty>())
2404   Если (PerFrameModifiedProperties.Contains(Property->GetId()))
2406     Переходит к следующей итерации — continue;
2409   Объявляет — TArray<UObject*> BoundObjects = Property->GetBoundObjects();
2410   Если (BoundObjects.Num() == 0 || Property->FieldPathInfo.Segments.Num() < 1)
2412     Переходит к следующей итерации — continue;
2415   Перебор — for (UObject* BoundObject : BoundObjects)
2417     Объявляет — bool bPropertyModified = false;
2418     Если (BoundObject == InObject || BoundObject->GetOuter() == InObject)
2422       Если (bHasRootComponentChanged)
2424         Если (UActorComponent* Component = Cast<UActorComponent>(BoundObject))
2426           Если (Component->GetOwner() == InObject)
2428             Вызывает PerFrameModifiedProperties.Add(Property->GetId())
2429             Записывает в bPropertyModified значение true
2435       Если (bPropertyModified == false)
2437         Перебор — for (const FName ChangedProperty : InTransactionEvent.GetChangedProperties())
2441           Если (Property->FieldPathInfo.Segments[0].Name == ChangedProperty)
2443             Вызывает PerFrameModifiedProperties.Add(Property->GetId())
2444             Записывает в bPropertyModified значение true
2445             Выходит из ближайшего цикла или switch — break;
2452     Если (bPropertyModified)
2454       Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "(%ls) Exposed property '%ls'::'%ls' change detected during transaction of %ls", *GetName(), *BoundObject->GetName(), *Property->FieldName.ToString(), *InObject->GetName())
2455       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-892307"></a>

## URemoteControlPreset::FixAndCacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2461 · function

```
void URemoteControlPreset::FixAndCacheControllersLabels() const
```

AST · строки 2461–2467

```
2463 Если (ControllerContainer)
2465   Вызывает ControllerContainer->FixAndCacheControllersLabels()
```

<a id="sym-892308"></a>

## URemoteControlPreset::RegisterDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2469 · function

```
void URemoteControlPreset::RegisterDelegates()
```

AST · строки 2469–2499

```
2471 Вызывает UnregisterDelegates()
2473 Ветка препроцессора — #if WITH_EDITOR
2474   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &URemoteControlPreset::OnObjectPropertyChanged)
2475   Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddUObject(this, &URemoteControlPreset::OnObjectTransacted)
2478   Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddUObject(this, &URemoteControlPreset::OnPreObjectPropertyChanged)
2480   Если (GEngine)
2482     Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &URemoteControlPreset::OnActorDeleted)
2485   Вызывает FEditorDelegates::PostPIEStarted.AddUObject(this, &URemoteControlPreset::OnPieEvent)
2486   Вызывает FEditorDelegates::EndPIE.AddUObject(this, &URemoteControlPreset::OnPieEvent)
2488   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &URemoteControlPreset::OnReplaceObjects)
2490   Вызывает FEditorDelegates::MapChange.AddUObject(this, &URemoteControlPreset::OnMapChange)
2492   Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddUObject(this, &URemoteControlPreset::OnPackageReloaded)
2495 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddUObject(this, &URemoteControlPreset::OnMapLoadFinished)
2497 Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &URemoteControlPreset::OnBeginFrame)
2498 Вызывает FCoreDelegates::OnEndFrame.AddUObject(this, &URemoteControlPreset::OnEndFrame)
```

<a id="sym-892309"></a>

## URemoteControlPreset::UnregisterDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2501 · function

```
void URemoteControlPreset::UnregisterDelegates()
```

AST · строки 2501–2536

```
2503 Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
2504 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
2506 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
2508 Ветка препроцессора — #if WITH_EDITOR
2509   Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
2511   Перебор — for (TWeakObjectPtr<UBlueprint> Blueprint : BlueprintsWithRegisteredDelegates)
2513     Если (Blueprint.IsValid())
2515       Вызывает Blueprint->OnCompiled().RemoveAll(this)
2519   Вызывает FEditorDelegates::MapChange.RemoveAll(this)
2522   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
2524   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
2525   Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
2527   Если (GEngine)
2529     Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
2532   Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
2533   Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.RemoveAll(this)
2534   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-892310"></a>

## URemoteControlPreset::OnActorDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2539 · function

```
void URemoteControlPreset::OnActorDeleted(AActor * Actor)
```

AST · строки 2539–2557

```
2541 Объявляет — UWorld* World = Actor->GetWorld();
2543 Объявляет — TSet<URemoteControlBinding*> ModifiedBindings;
2545 Если (World && !World->IsPreviewWorld())
2547   Цикл — for (auto It = Bindings.CreateIterator(); It; ++It)
2549     Объявляет — UObject* ResolvedObject = *It ? (*It)->Resolve() : nullptr;
2550     Если (ResolvedObject && (Actor == ResolvedObject || Actor == ResolvedObject->GetTypedOuter<AActor>()))
2553       Вызывает PerFrameBindingsToClean.Add(*It)
```

<a id="sym-892311"></a>

## URemoteControlPreset::OnPieEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2559 · function

```
void URemoteControlPreset::OnPieEvent(bool)
```

AST · строки 2559–2576

```
2561 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([PresetPtr = TWeakObjectPtr<URemoteControlPreset>{ this }]() { if (PresetPtr.IsValid() && PresetPtr->Registry) { for (TSharedPtr<FRemoteControlEntity> Entity : PresetPtr->Registry->GetExposedEntities<FRemoteControlEntity>()) { if (Entity->GetStruct() == FRemoteControlProperty::StaticStruct()) { StaticCastSharedPtr<FRemoteControlProperty>(Entity)->FieldPathInfo.Resolve(Entity->GetBoundObject()); } PresetPtr->PerFrameUpdatedEntities.Add(Entity->GetId()); } } }))
```

<a id="sym-892312"></a>

## URemoteControlPreset::OnPieEvent::__anon37723ca60f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2562 · function

```
URemoteControlPreset::OnPieEvent::__anon37723ca60f02()
```

Лямбда AST · строки 2562–2575

```
2561 Захват лямбды — [PresetPtr = TWeakObjectPtr<URemoteControlPreset>{ this }]
2563 Если (PresetPtr.IsValid() && PresetPtr->Registry)
2565   Перебор — for (TSharedPtr<FRemoteControlEntity> Entity : PresetPtr->Registry->GetExposedEntities<FRemoteControlEntity>())
2567     Если (Entity->GetStruct() == FRemoteControlProperty::StaticStruct())
2569       Вызывает StaticCastSharedPtr<FRemoteControlProperty>(Entity)->FieldPathInfo.Resolve(Entity->GetBoundObject())
2572     Вызывает PresetPtr->PerFrameUpdatedEntities.Add(Entity->GetId())
```

<a id="sym-892313"></a>

## URemoteControlPreset::OnReplaceObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2578 · function

```
void URemoteControlPreset::OnReplaceObjects(const TMap<UObject *,UObject * > & ReplacementObjectMap)
```

AST · строки 2578–2625

```
2580 Объявляет — TSet<URemoteControlBinding*> ModifiedBindings;
2582 Перебор — for (URemoteControlBinding* Binding : Bindings)
2584   Если (!Binding)
2586     Переходит к следующей итерации — continue;
2589   Объявляет — UObject* NewObject = nullptr;
2590   Объявляет — UObject* ResolvedBinding = Binding->Resolve();
2593   Если (!NewObject)
2595     Если (UObject* Replacement = ReplacementObjectMap.FindRef(ResolvedBinding))
2597       Записывает в NewObject значение Replacement
2601   Если (NewObject)
2603     Вызывает ModifiedBindings.Add(Binding)
2604     Вызывает Modify()
2605     Вызывает Binding->Modify()
2606     Вызывает Binding->SetBoundObject(NewObject)
2610 Перебор — for (const TSharedPtr<FRemoteControlField>& Entity : Registry->GetExposedEntities<FRemoteControlField>())
2612   Перебор — for (TWeakObjectPtr<URemoteControlBinding> Binding : Entity->Bindings)
2614     Если (!Binding.IsValid())
2616       Переходит к следующей итерации — continue;
2619     Если (ModifiedBindings.Contains(Binding.Get()) || ReplacementObjectMap.FindKey(Binding->Resolve()))
2621       Вызывает PerFrameUpdatedEntities.Add(Entity->GetId())
```

<a id="sym-892314"></a>

## URemoteControlPreset::OnMapChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2627 · function

```
void URemoteControlPreset::OnMapChange(uint32)
```

AST · строки 2627–2638

```
2630 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([PresetPtr = TWeakObjectPtr<URemoteControlPreset>{this}]() { if (PresetPtr.IsValid() && PresetPtr->Registry) { Algo::Transform(PresetPtr->Registry->GetExposedEntities(), PresetPtr->PerFrameUpdatedEntities, [](const TSharedPtr<FRemoteControlEntity>& Entity) { return Entity->GetId(); }); Algo::Transform(PresetPtr->Registry->GetExposedEntities<FRemoteControlProperty>(), PresetPtr->PerFrameModifiedProperties, [](const TSharedPtr<FRemoteControlProperty>& RCProp) { return RCProp->GetId(); }); } }))
```

<a id="sym-892315"></a>

## URemoteControlPreset::OnMapChange::__anon37723ca61002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2631 · function

```
URemoteControlPreset::OnMapChange::__anon37723ca61002()
```

Лямбда AST · строки 2631–2637

```
2630 Захват лямбды — [PresetPtr = TWeakObjectPtr<URemoteControlPreset>{this}]
2632 Если (PresetPtr.IsValid() && PresetPtr->Registry)
2634   Вызывает Algo::Transform(PresetPtr->Registry->GetExposedEntities(), PresetPtr->PerFrameUpdatedEntities, [](const TSharedPtr<FRemoteControlEntity>& Entity) { return Entity->GetId(); })
2635   Вызывает Algo::Transform(PresetPtr->Registry->GetExposedEntities<FRemoteControlProperty>(), PresetPtr->PerFrameModifiedProperties, [](const TSharedPtr<FRemoteControlProperty>& RCProp) { return RCProp->GetId(); })
```

<a id="sym-892316"></a>

## URemoteControlPreset::OnMapChange::__anon37723ca61002::__anon37723ca61102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2634 · function

```
URemoteControlPreset::OnMapChange::__anon37723ca61002::__anon37723ca61102(const TSharedPtr<FRemoteControlEntity>& Entity)
```

Лямбда AST · строки 2634–2634

```
2634 Захват лямбды — []
2634 Возвращает Entity->GetId()
```

<a id="sym-892317"></a>

## URemoteControlPreset::OnMapChange::__anon37723ca61002::__anon37723ca61202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2635 · function

```
URemoteControlPreset::OnMapChange::__anon37723ca61002::__anon37723ca61202(const TSharedPtr<FRemoteControlProperty>& RCProp)
```

Лямбда AST · строки 2635–2635

```
2635 Захват лямбды — []
2635 Возвращает RCProp->GetId()
```

<a id="sym-892318"></a>

## URemoteControlPreset::OnBlueprintRecompiled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2640 · function

```
void URemoteControlPreset::OnBlueprintRecompiled(UBlueprint * Blueprint)
```

AST · строки 2640–2665

```
2642 Если (!Blueprint)
2644   Завершает вызов без значения
2647 Перебор — for (TSharedPtr<FRemoteControlFunction> RCFunction : Registry->GetExposedEntities<FRemoteControlFunction>())
2649   Если (UClass* Class = RCFunction->GetSupportedBindingClass())
2651     Если (Class->ClassGeneratedBy == Blueprint)
2653       Если (UFunction* OldFunction = RCFunction->GetFunction())
2655         Объявляет — UClass* NewClass = Blueprint->GeneratedClass;
2656         Если (!!NewClass->FindFunctionByName(OldFunction->GetFName()))
2658           Вызывает RCFunction->RegenerateArguments()
2659           Вызывает PerFrameUpdatedEntities.Add(RCFunction->GetId())
```

<a id="sym-892319"></a>

## URemoteControlPreset::OnPackageReloaded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2667 · function

```
void URemoteControlPreset::OnPackageReloaded(EPackageReloadPhase Phase,FPackageReloadedEvent * Event)
```

AST · строки 2667–2695

```
2669 Если (Phase == EPackageReloadPhase::PrePackageFixup && Event)
2671   Объявляет — URemoteControlPreset* RepointedPreset = nullptr;
2672   Если (Event->GetRepointedObject<URemoteControlPreset>(this, RepointedPreset) && RepointedPreset)
2674     Записывает в RepointedPreset->OnEntityExposedDelegate значение OnEntityExposedDelegate
2675     Записывает в RepointedPreset->OnEntityUnexposedDelegate значение OnEntityUnexposedDelegate
2676     Записывает в RepointedPreset->OnEntitiesUpdatedDelegate значение OnEntitiesUpdatedDelegate
2677     Записывает в RepointedPreset->OnPropertyChangedDelegate значение OnPropertyChangedDelegate
2678     Записывает в RepointedPreset->OnPropertyExposedDelegate значение OnPropertyExposedDelegate
2679     Записывает в RepointedPreset->OnPropertyUnexposedDelegate значение OnPropertyUnexposedDelegate
2680     Записывает в RepointedPreset->OnPresetFieldRenamed значение OnPresetFieldRenamed
2681     Записывает в RepointedPreset->OnMetadataModifiedDelegate значение OnMetadataModifiedDelegate
2682     Записывает в RepointedPreset->OnActorPropertyModifiedDelegate значение OnActorPropertyModifiedDelegate
2683     Записывает в RepointedPreset->OnPresetLayoutModifiedDelegate значение OnPresetLayoutModifiedDelegate
2685     Объявляет — TSet<FGuid> PropertiesToUpdate;
2686     Перебор — for (const TSharedPtr<FRemoteControlEntity>& Entity : RepointedPreset->Registry->GetExposedEntities<FRemoteControlEntity>())
2688       Вызывает PropertiesToUpdate.Add(Entity->GetId())
2691     Вызывает RepointedPreset->OnMetadataModifiedDelegate.Broadcast(RepointedPreset)
2692     Вызывает RepointedPreset->OnEntitiesUpdatedDelegate.Broadcast(RepointedPreset, PropertiesToUpdate)
```

<a id="sym-892320"></a>

## URemoteControlPreset::CleanUpBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2697 · function

```
void URemoteControlPreset::CleanUpBindings()
```

AST · строки 2697–2730

```
2699 Объявляет — TSet<URemoteControlBinding*> BindingsToDelete;
2702 Перебор — for (URemoteControlBinding* Binding : PerFrameBindingsToClean)
2704   Если (Binding)
2706     Если (Binding->PruneDeletedObjects())
2708       Вызывает BindingsToDelete.Add(Binding)
2713 Перебор — for (TSharedPtr<FRemoteControlEntity> Entity : Registry->GetExposedEntities<FRemoteControlEntity>())
2715   Если (Entity)
2717     Цикл — for (auto It = Entity->Bindings.CreateIterator(); It; ++It)
2721       Если (PerFrameBindingsToClean.Contains(It->Get()))
2723         Вызывает PerFrameUpdatedEntities.Add(Entity->GetId())
2729 Вызывает PerFrameBindingsToClean.Reset()
```

<a id="sym-892321"></a>

## URemoteControlPreset::OnMapLoadFinished

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2733 · function

```
void URemoteControlPreset::OnMapLoadFinished(UWorld * LoadedWorld)
```

AST · строки 2733–2740

```
2735 Если (Registry)
2737   Вызывает Algo::Transform(Registry->GetExposedEntities(), PerFrameUpdatedEntities, [](const TSharedPtr<FRemoteControlEntity>& Entity) { return Entity->GetId(); })
2738   Вызывает Algo::Transform(Registry->GetExposedEntities<FRemoteControlProperty>(), PerFrameModifiedProperties, [](const TSharedPtr<FRemoteControlProperty>& RCProp) { return RCProp->GetId(); })
```

<a id="sym-892322"></a>

## URemoteControlPreset::OnMapLoadFinished::__anon37723ca61302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2737 · function

```
URemoteControlPreset::OnMapLoadFinished::__anon37723ca61302(const TSharedPtr<FRemoteControlEntity>& Entity)
```

Лямбда AST · строки 2737–2737

```
2737 Захват лямбды — []
2737 Возвращает Entity->GetId()
```

<a id="sym-892323"></a>

## URemoteControlPreset::OnMapLoadFinished::__anon37723ca61402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2738 · function

```
URemoteControlPreset::OnMapLoadFinished::__anon37723ca61402(const TSharedPtr<FRemoteControlProperty>& RCProp)
```

Лямбда AST · строки 2738–2738

```
2738 Захват лямбды — []
2738 Возвращает RCProp->GetId()
```

<a id="sym-892324"></a>

## URemoteControlPreset::OnBeginFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2742 · function

```
void URemoteControlPreset::OnBeginFrame()
```

AST · строки 2742–2759

```
2744 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URemoteControlPreset::OnBeginFrame)
2745 Операция — PropertyChangeWatchFrameCounter++
2747 Если (PropertyChangeWatchFrameCounter == CVarRemoteControlFramesBetweenPropertyWatch.GetValueOnGameThread() - 1)
2749   Записывает в PropertyChangeWatchFrameCounter значение 0
2750   Перебор — for (TPair<FGuid, FRCPropertyWatcher>& Entry : PropertyWatchers)
2752     Вызывает Entry.Value.CheckForChange()
2756 Ветка препроцессора — #if WITH_EDITOR
2757   Вызывает CleanUpBindings()
```

<a id="sym-892325"></a>

## URemoteControlPreset::OnEndFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2761 · function

```
void URemoteControlPreset::OnEndFrame()
```

AST · строки 2761–2775

```
2763 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URemoteControlPreset::OnEndFrame)
2764 Если (PerFrameUpdatedEntities.Num())
2766   Вызывает OnEntitiesUpdatedDelegate.Broadcast(this, PerFrameUpdatedEntities)
2767   Вызывает PerFrameUpdatedEntities.Empty()
2770 Если (PerFrameModifiedProperties.Num())
2772   Вызывает OnPropertyChangedDelegate.Broadcast(this, PerFrameModifiedProperties)
2773   Вызывает PerFrameModifiedProperties.Empty()
```

<a id="sym-892326"></a>

## URemoteControlPreset::FRCPropertyWatcher::FRCPropertyWatcher

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2777 · function

```
URemoteControlPreset::FRCPropertyWatcher::FRCPropertyWatcher(const TSharedPtr<FRemoteControlProperty> & InWatchedProperty,FSimpleDelegate && InOnWatchedValueChanged)
```

Границы Ctags · строки 2777–2785

```
2781 Если (TOptional<FRCFieldResolvedData> ResolvedData = GetWatchedPropertyResolvedData())
2783   Вызывает SetLastFrameValue(*ResolvedData)
```

<a id="sym-892327"></a>

## URemoteControlPreset::FRCPropertyWatcher::CheckForChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2787 · function

```
void URemoteControlPreset::FRCPropertyWatcher::CheckForChange()
```

Границы Ctags · строки 2787–2806

```
2789 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCPropertyWatcher::CheckForChange)
2790 Если (TOptional<FRCFieldResolvedData> ResolvedData = GetWatchedPropertyResolvedData())
2792   Если (!LastFrameValue.Num())
2794     Вызывает SetLastFrameValue(*ResolvedData)
2796   Иначе
2796     Если (ensure(ResolvedData->Field && ResolvedData->ContainerAddress))
2798       Объявляет — const void* NewValueAddress = ResolvedData->Field->ContainerPtrToValuePtr<void>(ResolvedData->ContainerAddress);
2799       Если (NewValueAddress && (ResolvedData->Field->GetSize() != LastFrameValue.Num() || !ResolvedData->Field->Identical(LastFrameValue.GetData(), NewValueAddress)))
2801         Вызывает SetLastFrameValue(*ResolvedData)
2802         Вызывает OnWatchedValueChanged.ExecuteIfBound()
```

<a id="sym-892328"></a>

## URemoteControlPreset::FRCPropertyWatcher::GetWatchedPropertyResolvedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2808 · function

```
TOptional<FRCFieldResolvedData> URemoteControlPreset::FRCPropertyWatcher::GetWatchedPropertyResolvedData() const
```

Границы Ctags · строки 2808–2831

```
2810 Объявляет — TOptional<FRCFieldResolvedData> ResolvedData;
2812 Если (TSharedPtr<FRemoteControlProperty> RCProperty = WatchedProperty.Pin())
2814   Если (!RCProperty->FieldPathInfo.IsResolved())
2817     Объявляет — TArray<UObject*> Objects = RCProperty->GetBoundObjects();
2818     Если (Objects.Num() != 0)
2820       Вызывает RCProperty->FieldPathInfo.Resolve(Objects[0])
2824   Если (RCProperty->FieldPathInfo.IsResolved())
2826     Записывает в ResolvedData значение RCProperty->FieldPathInfo.GetResolvedData()
2830 Возвращает ResolvedData
```

<a id="sym-892329"></a>

## URemoteControlPreset::FRCPropertyWatcher::SetLastFrameValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2833 · function

```
void URemoteControlPreset::FRCPropertyWatcher::SetLastFrameValue(const FRCFieldResolvedData & ResolvedData)
```

Границы Ctags · строки 2833–2843

```
2835 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCPropertyWatcher::SetLastFrameValue)
2836 Вызывает checkSlow(ResolvedData.Field)
2837 Вызывает checkSlow(ResolvedData.ContainerAddress)
2839 Объявляет — const void* NewValueAddress = ResolvedData.Field->ContainerPtrToValuePtr<void>(ResolvedData.ContainerAddress);
2840 Вызывает LastFrameValue.SetNumUninitialized(ResolvedData.Field->GetSize())
2841 Вызывает ResolvedData.Field->InitializeValue(LastFrameValue.GetData())
2842 Вызывает ResolvedData.Field->CopyCompleteValue(LastFrameValue.GetData(), NewValueAddress)
```

<a id="sym-892330"></a>

## URemoteControlPreset::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2845 · function

```
void URemoteControlPreset::UpdateEntityUsage()
```

AST · строки 2845–2863

```
2847 Объявляет — TMap<FGuid, TSet<UObject*>> EntityToBehavior;
2849 Если (ControllerContainer)
2851   Перебор — for (URCVirtualPropertyBase* VirtualProperty : ControllerContainer->VirtualProperties)
2853     Вызывает VirtualProperty->UpdateEntityUsage(this, EntityToBehavior)
2857 Вызывает BoundEntityIds.Empty(EntityToBehavior.Num())
2859 Перебор — for (const TPair<FGuid, TSet<UObject*>>& EntityPair : EntityToBehavior)
2861   Вызывает BoundEntityIds.Add(EntityPair.Key, EntityPair.Value.Num())
```

<a id="sym-892331"></a>

## URemoteControlPreset::IsEntityBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2865 · function

```
bool URemoteControlPreset::IsEntityBound(const FGuid & InEntityGuid) const
```

AST · строки 2865–2873

```
2867 Если (InEntityGuid.IsValid())
2869   Возвращает BoundEntityIds.FindRef(InEntityGuid) > 0
2872 Возвращает false
```

<a id="sym-892332"></a>

## URemoteControlPreset::GetEntityBoundCount

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2875 · function

```
int32 URemoteControlPreset::GetEntityBoundCount(const FGuid & InEntityGuid) const
```

AST · строки 2875–2883

```
2877 Если (InEntityGuid.IsValid())
2879   Возвращает BoundEntityIds.FindRef(InEntityGuid)
2882 Возвращает 0
```

<a id="sym-892333"></a>

## URemoteControlPreset::GetNextControllerDisplayIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPreset.cpp, строка 2885 · function

```
int32 URemoteControlPreset::GetNextControllerDisplayIndex() const
```

AST · строки 2885–2903

```
2887 Объявляет — int32 HighestDisplayIndex = INDEX_NONE;
2889 Если (ControllerContainer)
2891   Перебор — for (const FRCVirtualPropertyCategory& Category : ControllerContainer->Categories)
2893     Записывает в HighestDisplayIndex значение FMath::Max(HighestDisplayIndex, Category.DisplayIndex)
2896   Перебор — for (URCVirtualPropertyBase* Controller : ControllerContainer->VirtualProperties)
2898     Записывает в HighestDisplayIndex значение FMath::Max(HighestDisplayIndex, Controller->DisplayIndex)
2902 Возвращает HighestDisplayIndex + 1
```

<a id="sym-892334"></a>

## ARemoteControlPresetActor::ARemoteControlPresetActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetActor.cpp, строка 5 · function

```
ARemoteControlPresetActor::ARemoteControlPresetActor()
```

AST · строки 5–18

```
7 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent0"))
8 Вызывает check(RootComponent)
10 Ветка препроцессора — #if WITH_EDITOR
11   Записывает в RootComponent->bVisualizeComponent значение true
14 Вызывает RootComponent->SetMobility(EComponentMobility::Static)
16 Вызывает SetHidden(true)
17 Вызывает SetCanBeDamaged(false)
```

<a id="sym-892335"></a>

## RCPresetRebindingManager::GetRelevantClassesForObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 29 · function

```
TArray<UClass * > RCPresetRebindingManager::GetRelevantClassesForObject(const TArray<UClass * > & InClasses,UObject * InObject)
```

AST · строки 29–32

```
31 Возвращает InClasses.FilterByPredicate([&InObject](UClass* InClass) { return InClass && InObject->IsA(InClass); })
```

<a id="sym-892336"></a>

## RCPresetRebindingManager::GetRelevantClassesForObject::__anon785389530102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 31 · function

```
RCPresetRebindingManager::GetRelevantClassesForObject::__anon785389530102(UClass* InClass)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [&InObject]
31 Возвращает InClass && InObject->IsA(InClass)
```

<a id="sym-892337"></a>

## RCPresetRebindingManager::GetLevelObjectsGroupedByClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 38 · function

```
TMap<UClass *,TArray<UObject * >> RCPresetRebindingManager::GetLevelObjectsGroupedByClass(const TArray<UClass * > & RelevantClasses,UWorld * PresetWorld)
```

AST · строки 38–72

```
40 Объявляет — TMap<UClass*, TArray<UObject*>> ObjectMap;
42 Объявляет — auto AddRelevantClassesForObject = [&ObjectMap, &RelevantClasses, PresetWorld] (UObject* Object) { if (!Object || (Object->IsA<AActor>() && !UE::RemoteControlBinding::IsValidActorForRebinding(CastChecked<AActor>(Object), PresetWorld)) || (Object->IsA<UActorComponent>() && !UE::RemoteControlBinding::IsValidSubObjectForRebinding(Object, PresetWorld))) { return; } for (UClass* Class : GetRelevantClassesForObject(RelevantClasses, Object)) { ObjectMap.FindOrAdd(Class).Add(Object); } };
57 Если (PresetWorld)
59   Цикл — for (TActorIterator<AActor> It(PresetWorld, AActor::StaticClass(), EActorIteratorFlags::SkipPendingKill); It; ++It)
61     Вызывает AddRelevantClassesForObject(*It)
65 Объявляет — const EObjectFlags ExcludeFlags = RF_ClassDefaultObject | RF_ArchetypeObject | RF_Transient;
66 Цикл — for (TObjectIterator<UActorComponent> It(ExcludeFlags, true, EInternalObjectFlags::Garbage); It; ++It)
68   Вызывает AddRelevantClassesForObject(*It)
71 Возвращает ObjectMap
```

<a id="sym-892338"></a>

## RCPresetRebindingManager::GetLevelObjectsGroupedByClass::__anon785389530202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 43 · function

```
RCPresetRebindingManager::GetLevelObjectsGroupedByClass::__anon785389530202(UObject* Object)
```

Лямбда AST · строки 43–55

```
42 Захват лямбды — [&ObjectMap, &RelevantClasses, PresetWorld]
44 Если (!Object || (Object->IsA<AActor>() && !UE::RemoteControlBinding::IsValidActorForRebinding(CastChecked<AActor>(Object), PresetWorld)) || (Object->IsA<UActorComponent>() && !UE::RemoteControlBinding::IsValidSubObjectForRebinding(Object, PresetWorld)))
48   Завершает вызов без значения
51 Перебор — for (UClass* Class : GetRelevantClassesForObject(RelevantClasses, Object))
53   Вызывает ObjectMap.FindOrAdd(Class).Add(Object)
```

<a id="sym-892339"></a>

## RCPresetRebindingManager::GetActorsOfClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 74 · function

```
bool RCPresetRebindingManager::GetActorsOfClass(UWorld * PresetWorld,UClass * InTargetClass,TArray<AActor * > & OutActors)
```

AST · строки 74–113

```
76 Объявляет — auto WasGeneratedBySameBlueprintClass = [InTargetClass](UObject* Object) { UBlueprintGeneratedClass* IteratedClass = Cast<UBlueprintGeneratedClass>(Object->GetClass()); UBlueprintGeneratedClass* TargetClass = Cast<UBlueprintGeneratedClass>(InTargetClass); // At the moment, only allow for ndisplay configs because I'm unsure of the repercussions of enabling this change for all BP generated classes. static const FName NDisplayGeneratedClass = "DisplayClusterBlueprintGeneratedClass"; #if WITH_EDITOR return IteratedClass && TargetClass && InTargetClass->GetClass()->GetFName() == NDisplayGeneratedClass && IteratedClass->ClassGeneratedBy && TargetClass->ClassGeneratedBy && IteratedClass->ClassGeneratedBy->GetClass() == TargetClass->ClassGeneratedBy->GetClass(); #else return false; #endif };
94 Объявляет — auto IsObjectOfClass = [&](UObject* Object) { return Object && UE::RemoteControlBinding::IsValidActorForRebinding(CastChecked<AActor>(Object), PresetWorld) && (Object->IsA(InTargetClass) || WasGeneratedBySameBlueprintClass(Object)); };
101 Если (PresetWorld)
103   Цикл — for (TActorIterator<AActor> It(PresetWorld, AActor::StaticClass(), EActorIteratorFlags::SkipPendingKill); It; ++It)
105     Если (IsObjectOfClass(*It))
107       Вызывает OutActors.Add(*It)
112 Возвращает OutActors.Num() != 0
```

<a id="sym-892340"></a>

## RCPresetRebindingManager::GetActorsOfClass::__anon785389530302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 77 · function

```
RCPresetRebindingManager::GetActorsOfClass::__anon785389530302(UObject* Object)
```

Лямбда AST · строки 77–92

```
76 Захват лямбды — [InTargetClass]
78 Объявляет — UBlueprintGeneratedClass* IteratedClass = Cast<UBlueprintGeneratedClass>(Object->GetClass());
79 Объявляет — UBlueprintGeneratedClass* TargetClass = Cast<UBlueprintGeneratedClass>(InTargetClass);
82 Объявляет — static const FName NDisplayGeneratedClass = "DisplayClusterBlueprintGeneratedClass";
84 Ветка препроцессора — #if WITH_EDITOR
85   Возвращает IteratedClass && TargetClass && InTargetClass->GetClass()->GetFName() == NDisplayGeneratedClass && IteratedClass->ClassGeneratedBy && TargetClass->ClassGeneratedBy && IteratedClass->ClassGeneratedBy->GetClass() == TargetClass->ClassGeneratedBy->GetClass()
89   Ветка препроцессора — #else
90     Возвращает false
```

<a id="sym-892341"></a>

## RCPresetRebindingManager::GetActorsOfClass::__anon785389530402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 95 · function

```
RCPresetRebindingManager::GetActorsOfClass::__anon785389530402(UObject* Object)
```

Лямбда AST · строки 95–99

```
94 Захват лямбды — [&]
96 Возвращает Object && UE::RemoteControlBinding::IsValidActorForRebinding(CastChecked<AActor>(Object), PresetWorld) && (Object->IsA(InTargetClass) || WasGeneratedBySameBlueprintClass(Object))
```

<a id="sym-892342"></a>

## RCPresetRebindingManager::CreateInitialBoundObjectMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 115 · function

```
TMap<UClass *,TMap<uint32,TSet<UObject * >>> RCPresetRebindingManager::CreateInitialBoundObjectMap(TConstArrayView<TSharedPtr<FRemoteControlEntity>> BoundEntities)
```

AST · строки 115–130

```
117 Объявляет — TMap<UClass*, TMap<uint32, TSet<UObject*>>> BoundObjectMap;
118 Перебор — for (const TSharedPtr<FRemoteControlEntity>& BoundEntity : BoundEntities)
120   Если (UClass* SupportedClass = BoundEntity->GetSupportedBindingClass())
122     Объявляет — TMap<uint32, TSet<UObject*>>& BoundObjectsBySupportedOwnerClass = BoundObjectMap.FindOrAdd(SupportedClass);
123     Перебор — for (UObject* BoundObject : BoundEntity->GetBoundObjects())
125       Вызывает BoundObjectsBySupportedOwnerClass.FindOrAdd(BoundEntity->GetUnderlyingEntityIdentifier()).Add(BoundObject)
129 Возвращает BoundObjectMap
```

<a id="sym-892343"></a>

## FDefaultRebindingPolicy::FindMatch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 133 · function

```
UObject * FDefaultRebindingPolicy::FindMatch(const FFindBindingForEntityArgs & Args)
```

AST · строки 133–147

```
135 Объявляет — UObject* const* Match = nullptr;
137 Если (const TSet<UObject*>* ObjectsBoundToEntity = Args.ExistingEntityMatches.Find(Args.Entity->GetUnderlyingEntityIdentifier()))
139   Записывает в Match значение Args.PotentialMatches.FindByPredicate([ObjectsBoundToEntity](UObject* InObject) { return !ObjectsBoundToEntity->Contains(InObject); })
141 Иначе
141   Если (Args.PotentialMatches.Num())
143     Записывает в Match значение &Args.PotentialMatches[0]
146 Возвращает Match ? *Match : nullptr
```

<a id="sym-892344"></a>

## FDefaultRebindingPolicy::FindMatch::__anon785389530502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 139 · function

```
FDefaultRebindingPolicy::FindMatch::__anon785389530502(UObject* InObject)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [ObjectsBoundToEntity]
139 Возвращает !ObjectsBoundToEntity->Contains(InObject)
```

<a id="sym-892345"></a>

## FNameBasedRebindingPolicy::FindMatch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 149 · function

```
UObject * FNameBasedRebindingPolicy::FindMatch(const FFindBindingForEntityArgs & Args)
```

AST · строки 149–178

```
151 Объявляет — UObject* const* Match = nullptr;
154 Если (Args.Entity->GetBindings().Num() && Args.Entity->GetBindings()[0].IsValid())
156   Объявляет — const TSet<UObject*>* ObjectsBoundToEntity = Args.ExistingEntityMatches.Find(Args.Entity->GetUnderlyingEntityIdentifier());
159   Объявляет — int32 LastCharIndex = Args.Entity->GetBindings()[0]->Name.FindLastCharByPredicate([](TCHAR InChar) { return FChar::IsAlpha(InChar); } );
160   Если (LastCharIndex != INDEX_NONE && LastCharIndex >0)
162     Объявляет — FStringView NameWithoutDigits = FStringView{ Args.Entity->GetBindings()[0]->Name };
163     Вызывает NameWithoutDigits.LeftInline(LastCharIndex)
164     Записывает в Match значение Args.PotentialMatches.FindByPredicate( [ObjectsBoundToEntity, &NameWithoutDigits](UObject* InObject) { if (ObjectsBoundToEntity) { return !ObjectsBoundToEntity->Contains(InObject) && InObject->GetName().StartsWith(NameWithoutDigits.GetData()); } return InObject->GetName().StartsWith(NameWithoutDigits.GetData()); })
177 Возвращает Match ? *Match : FDefaultRebindingPolicy::FindMatch(Args)
```

<a id="sym-892346"></a>

## FNameBasedRebindingPolicy::FindMatch::__anon785389530602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 159 · function

```
FNameBasedRebindingPolicy::FindMatch::__anon785389530602(TCHAR InChar)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает FChar::IsAlpha(InChar)
```

<a id="sym-892347"></a>

## FNameBasedRebindingPolicy::FindMatch::__anon785389530702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 166 · function

```
FNameBasedRebindingPolicy::FindMatch::__anon785389530702(UObject* InObject)
```

Лямбда AST · строки 166–173

```
165 Захват лямбды — [ObjectsBoundToEntity, &NameWithoutDigits]
167 Если (ObjectsBoundToEntity)
169   Возвращает !ObjectsBoundToEntity->Contains(InObject) && InObject->GetName().StartsWith(NameWithoutDigits.GetData())
172 Возвращает InObject->GetName().StartsWith(NameWithoutDigits.GetData())
```

<a id="sym-892348"></a>

## FRemoteControlPresetRebindingManager::Rebind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 180 · function

```
void FRemoteControlPresetRebindingManager::Rebind(URemoteControlPreset * Preset)
```

AST · строки 180–190

```
182 Если (CVarRemoteControlRebindingUseLegacyAlgo.GetValueOnAnyThread() == 1)
184   Вызывает Rebind_Legacy(Preset)
186 Иначе
188   Вызывает Rebind_NewAlgo(Preset)
```

<a id="sym-892349"></a>

## FRemoteControlPresetRebindingManager::Rebind_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 191 · function

```
void FRemoteControlPresetRebindingManager::Rebind_Legacy(URemoteControlPreset * Preset)
```

AST · строки 191–236

```
193 Вызывает check(Preset)
195 Вызывает Context.Reset()
197 Вызывает ReinitializeBindings(Preset)
199 Объявляет — TArray<TWeakPtr<FRemoteControlEntity>> WeakExposedEntities = Preset->GetExposedEntities<FRemoteControlEntity>();
201 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> ExposedEntities;
202 Вызывает ExposedEntities.Reserve(WeakExposedEntities.Num())
204 Вызывает Algo::TransformIf(WeakExposedEntities, ExposedEntities, [](const TWeakPtr<FRemoteControlEntity>& InWeakEntity){ return InWeakEntity.IsValid(); }, [](const TWeakPtr<FRemoteControlEntity>& InWeakEntity){ return InWeakEntity.Pin(); } )
209 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> BoundEntities = ExposedEntities.FilterByPredicate([](const TSharedPtr<FRemoteControlEntity>& InEntity) { return InEntity->IsBound(); });
210 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> UnboundProperties = ExposedEntities.FilterByPredicate([](const TSharedPtr<FRemoteControlEntity>& InEntity) { return !InEntity->IsBound(); });
214 Записывает в Context.BoundObjectsBySupportedOwnerClass значение RCPresetRebindingManager::CreateInitialBoundObjectMap(BoundEntities)
215 Объявляет — TMap<UClass*, TArray<TSharedPtr<FRemoteControlEntity>>> EntitiesGroupedBySupportedOwnerClass = GroupByEntitySupportedOwnerClass(UnboundProperties);
218 Объявляет — TArray<UClass*> EntitiesOwnerClasses;
219 Вызывает EntitiesGroupedBySupportedOwnerClass.GenerateKeyArray(EntitiesOwnerClasses)
220 Объявляет — constexpr bool bAllowPIE = false;
221 Записывает в Context.ObjectsGroupedByRelevantClass значение RCPresetRebindingManager::GetLevelObjectsGroupedByClass(EntitiesOwnerClasses, Preset->GetWorld(bAllowPIE))
223 Перебор — for (TPair<UClass*, TArray<TSharedPtr<FRemoteControlEntity>>>& Entry : EntitiesGroupedBySupportedOwnerClass)
225   Если (Entry.Key->IsChildOf<AActor>())
227     Вызывает RebindEntitiesForActorClass_Legacy(Preset, Entry.Key, Entry.Value)
231 Перебор — for (TPair<UClass*, TArray<TSharedPtr<FRemoteControlEntity>>>& Entry : EntitiesGroupedBySupportedOwnerClass)
234   Вызывает RebindEntitiesForClass_Legacy(Entry.Key, Entry.Value)
```

<a id="sym-892350"></a>

## FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 205 · function

```
FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530802(const TWeakPtr<FRemoteControlEntity>& InWeakEntity)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — []
205 Возвращает InWeakEntity.IsValid()
```

<a id="sym-892351"></a>

## FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 206 · function

```
FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530902(const TWeakPtr<FRemoteControlEntity>& InWeakEntity)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Возвращает InWeakEntity.Pin()
```

<a id="sym-892352"></a>

## FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 209 · function

```
FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530a02(const TSharedPtr<FRemoteControlEntity>& InEntity)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает InEntity->IsBound()
```

<a id="sym-892353"></a>

## FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 210 · function

```
FRemoteControlPresetRebindingManager::Rebind_Legacy::__anon785389530b02(const TSharedPtr<FRemoteControlEntity>& InEntity)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает !InEntity->IsBound()
```

<a id="sym-892354"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 238 · function

```
void FRemoteControlPresetRebindingManager::Rebind_NewAlgo(URemoteControlPreset * Preset)
```

AST · строки 238–558

```
240 Вызывает check(Preset)
243 Объявляет — TArray<URemoteControlLevelDependantBinding*> ValidBindings;
244 Объявляет — TArray<URemoteControlLevelDependantBinding*> InvalidBindings;
246 Объявляет — auto ClassifyBindings = [&ValidBindings, &InvalidBindings, Preset] () { ValidBindings.Reset(); InvalidBindings.Reset(); for (URemoteControlBinding* Binding : Preset->Bindings) { if (URemoteControlLevelDependantBinding* LevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(Binding)) { if (LevelDependantBinding->Resolve()) { ValidBindings.Add(LevelDependantBinding); } else { InvalidBindings.Add(LevelDependantBinding); } } } };
267 Вызывает ClassifyBindings()
268 Объявляет — const bool bAllContextsEmpty = Algo::AllOf(InvalidBindings, [](URemoteControlLevelDependantBinding* Binding) { return Binding->BindingContext.IsEmpty(); });
269 Если (bAllContextsEmpty)
271   Вызывает Rebind_Legacy(Preset)
272   Завершает вызов без значения
277 Перебор — for (URemoteControlLevelDependantBinding* ValidBinding : ValidBindings)
279   Объявляет — UObject* ResolvedObject = ValidBinding->Resolve();
280   Если (AActor* ResolvedActor = Cast<AActor>(ResolvedObject))
282     Вызывает RebindAllEntitiesUnderSameActor(Preset, ValidBinding, ResolvedActor)
284   Иначе
286     Вызывает RebindAllEntitiesUnderSameActor(Preset, ValidBinding, ResolvedObject->GetTypedOuter<AActor>())
291 Вызывает ClassifyBindings()
294 Объявляет — TSet<TPair<AActor*, UObject*>> BoundObjects;
295 Перебор — for (URemoteControlLevelDependantBinding* ValidBinding : ValidBindings)
297   Объявляет — const bool bTargetingActor = !ValidBinding->BindingContext.OwnerActorName.IsNone() && ValidBinding->BindingContext.ComponentName.IsNone();
298   Объявляет — const bool bTargetingComponent = !ValidBinding->BindingContext.OwnerActorName.IsNone() && !ValidBinding->BindingContext.ComponentName.IsNone();
300   Если (bTargetingActor)
302     Вызывает BoundObjects.Add(TPair<AActor*, UObject*>{ Cast<AActor>(ValidBinding->Resolve()), nullptr })
304   Иначе
304     Если (bTargetingComponent)
306       Объявляет — UObject* Object = ValidBinding->Resolve();
307       Объявляет — AActor* Actor = Object->GetTypedOuter<AActor>();
308       Вызывает BoundObjects.Add(TPair<AActor*, UObject*>{ Actor, Object })
312 Объявляет — auto FindByName = [](const TArray<AActor*>& PotentialMatches, FName TargetName) -> UObject* { for (UObject* Object : PotentialMatches) { // Attempt finding by name. if (Object->GetFName() == TargetName) { return Object; } } return nullptr; };
325 Объявляет — auto TryRebindPair = [&](URemoteControlBinding* InBindingToRebind, AActor* InActor, UObject* InSubObject) { TPair<AActor*, UObject*> Pair = TPair<AActor*, UObject*> { InActor, InSubObject }; if (!BoundObjects.Contains(Pair)) { BoundObjects.Add(Pair); InBindingToRebind->Modify(); if (InSubObject) { InBindingToRebind->SetBoundObject(InSubObject); } else { InBindingToRebind->SetBoundObject(InActor); } return true; } return false; };
345 Объявляет — auto GetSubObjectBasedOnName = [](URemoteControlLevelDependantBinding* InBinding, UObject* InOwnerObject) -> UObject* { FString SubObjectPath = InBinding->BindingContext.ComponentName.ToString(); if (InBinding->BindingContext.HasValidSubObjectPath()) { SubObjectPath = InBinding->BindingContext.SubObjectPath; } UObject* TargetSubObject = FindObject<UObject>(InOwnerObject, *SubObjectPath); if (TargetSubObject && TargetSubObject->GetClass()->IsChildOf(InBinding->BindingContext.SupportedClass.LoadSynchronous())) { return TargetSubObject; } return nullptr; };
361 Объявляет — auto RebindComponentBasedOnClass = [&](URemoteControlLevelDependantBinding* InBinding, AActor* InActorMatch) { if (UClass* SupportedClass = InBinding->BindingContext.SupportedClass.LoadSynchronous()) { if (SupportedClass->IsChildOf(UActorComponent::StaticClass())) { TArray<UActorComponent*> Components; Cast<AActor>(InActorMatch)->GetComponents(InBinding->BindingContext.SupportedClass.LoadSynchronous(), Components); UE_LOGF(LogRemoteControl, Verbose, "Potential Subobject candidates:"); for (UActorComponent* Component : Components) { UE_LOGF(LogRemoteControl, Verbose, "\t%ls", *Component->GetName()); if (TryRebindPair(InBinding, Component->GetOwner(), Component)) { UE_LOGF(LogRemoteControl, Verbose, "Found a matching subobject (%ls) with a matching class (%ls) on actor %ls", *Component->GetName(), *Component->GetClass()->GetName(), *InActorMatch->GetName()); return true; } } } } UE_LOGF(LogRemoteControl, Verbose, "Could not find an object to rebind using the binding class."); return false; };
388 Объявляет — auto RebindUsingActorName = [&](URemoteControlLevelDependantBinding* BindingToRebind, const TArray<AActor*>& ObjectsWithSupportedClass) { if (UObject* Match = FindByName(ObjectsWithSupportedClass, BindingToRebind->BindingContext.OwnerActorName)) { return TryRebindPair(BindingToRebind, Cast<AActor>(Match), nullptr); } return false; };
397 Объявляет — auto RebindUsingClass = [&](URemoteControlLevelDependantBinding* BindingToRebind, const TArray<AActor*>& ObjectsWithSupportedClass) { for (UObject* PotentialMatch : ObjectsWithSupportedClass) { if (TryRebindPair(BindingToRebind, Cast<AActor>(PotentialMatch), nullptr)) { return true; } } return false; };
409 Объявляет — auto TryRebindSubObject = [&](URemoteControlLevelDependantBinding* BindingToRebind, UObject* PotentialMatch) { UE_LOGF(LogRemoteControl, Verbose, "Attempting to find subobject %ls on object %ls.", *BindingToRebind->BindingContext.ComponentName.ToString(), *PotentialMatch->GetName()); if (UObject* TargetSubObject = GetSubObjectBasedOnName(BindingToRebind, PotentialMatch)) { UE_LOGF(LogRemoteControl, Verbose, "Found a matching subobject (%ls) with a matching name on actor %ls", *TargetSubObject->GetName(), *PotentialMatch->GetName()); return TryRebindPair(BindingToRebind, TargetSubObject->GetTypedOuter<AActor>(), TargetSubObject); } else { UE_LOGF(LogRemoteControl, Verbose, "Could not find a subobject using its name, trying to find one with a matching class (%ls)", *BindingToRebind->BindingContext.OwnerActorClass->GetClass()->GetName()); return RebindComponentBasedOnClass(BindingToRebind, Cast<AActor>(PotentialMatch)); } };
425 Объявляет — auto FindSubObjectToRebind = [&](URemoteControlLevelDependantBinding* InvalidBinding, const TArray<AActor*>& ObjectsWithSupportedClass) { if (UObject* Match = FindByName(ObjectsWithSupportedClass, InvalidBinding->BindingContext.OwnerActorName)) { UE_LOGF(LogRemoteControl, Verbose, "Found owner with a matching Owner Actor Name. (%ls)", *Match->GetName()); return TryRebindSubObject(InvalidBinding, Match); } else { // Could not find an actor with the same name as the initial binding, rely only on class instead. UE_LOGF(LogRemoteControl, Verbose, "Could not find an actor with the same name, defaulting to the first actor that supports the binding."); for (UObject* Object : ObjectsWithSupportedClass) { if (TryRebindSubObject(InvalidBinding, Object)) { return true; } } return false; } };
448 Объявляет — auto GetPotentialActors = [&](URemoteControlLevelDependantBinding* InvalidBinding, TArray<AActor*>& OutObjectsWithSupportedClass)-> bool { UClass* OwnerClass = InvalidBinding->BindingContext.OwnerActorClass.LoadSynchronous(); constexpr bool bAllowPIE = false; return RCPresetRebindingManager::GetActorsOfClass(Preset->GetWorld(bAllowPIE), OwnerClass, OutObjectsWithSupportedClass); };
455 Объявляет — auto Rebind = [&](URemoteControlLevelDependantBinding* InvalidBinding) { const FRemoteControlInitialBindingContext& BindingContext = InvalidBinding->BindingContext; TArray<AActor*> ObjectsWithSupportedClass; if (GetPotentialActors(InvalidBinding, ObjectsWithSupportedClass)) { UE_LOGF(LogRemoteControl, Verbose, "Potential Actor Matches: "); for (AActor* Actor : ObjectsWithSupportedClass) { #if WITH_EDITOR UE_LOGF(LogRemoteControl, Verbose, "\t%ls (%ls)", *Actor->GetActorLabel(), *Actor->GetName()); #else UE_LOGF(LogRemoteControl, Verbose, "\t%ls", *Actor->GetName()); #endif } if (BindingContext.HasValidSubObjectPath() || BindingContext.HasValidComponentName()) { return FindSubObjectToRebind(InvalidBinding, ObjectsWithSupportedClass); } else { if (!RebindUsingActorName(InvalidBinding, ObjectsWithSupportedClass)) { return RebindUsingClass(InvalidBinding, ObjectsWithSupportedClass); } else { return true; } } } return false; };
492 Объявляет — auto TryNDisplayRebind = [&](URemoteControlLevelDependantBinding* InvalidBinding) { UE_LOGF(LogRemoteControl, Verbose, "Binding did not contain a full component path, checking if it's a ndisplay actor."); if (UBlueprintGeneratedClass* BPClass = Cast <UBlueprintGeneratedClass>(InvalidBinding->BindingContext.OwnerActorClass.Get())) { if (BPClass->GetSuperStruct() && BPClass->GetSuperStruct()->GetName() == TEXT("DisplayClusterRootActor")) { UE_LOGF(LogRemoteControl, Verbose, "Binding was on a ndisplay actor."); TArray<AActor*> ObjectsWithSupportedClass; if (!GetPotentialActors(InvalidBinding, ObjectsWithSupportedClass)) { UE_LOGF(LogRemoteControl, Verbose, "No potential ndisplay actor to rebind to."); return; } // We manually get the path from the last bound object since it was not saved. // We are looking for a path like DisplayClusterConfigurationData_0.DisplayClusterConfigurationCluster_0.Node_1.VP_1 // We will then combine this with display cluster root actors in the scene to attempt finding a matching object. FString LastObjectPath = InvalidBinding->GetLastBoundObjectPath().ToString(); if (LastObjectPath.IsEmpty()) { UE_LOGF(LogRemoteControl, Verbose, "Could not find the last bound object path on the binding."); return; } const int32 ConfigDataIndex = LastObjectPath.Find(TEXT("DisplayClusterConfigurationData")); if (ConfigDataIndex == INDEX_NONE) { return; } FString SubObjectSubPath = LastObjectPath.RightChop(ConfigDataIndex); for (AActor* Actor : ObjectsWithSupportedClass) { if (UObject* SubObject = FindObject<UObject>(Actor, *SubObjectSubPath)) { UE_LOGF(LogRemoteControl, Verbose, "Found object %ls that contains subobject %ls", *Actor->GetName(), *SubObjectSubPath); TryRebindPair(InvalidBinding, Actor, SubObject); } } } } };
538 Вызывает UE_LOGF(LogRemoteControl, Verbose, "============================== Rebinding All for preset %ls ===============================", *Preset->GetName())
540 Перебор — for (URemoteControlLevelDependantBinding* InvalidBinding : InvalidBindings)
542   Вызывает UE_LOGF(LogRemoteControl, Verbose, "Rebinding Invalid Binding")
543   Вызывает UE_LOGF(LogRemoteControl, Verbose, "\tOwnerActorName: %ls", *InvalidBinding->BindingContext.OwnerActorName.ToString())
544   Вызывает UE_LOGF(LogRemoteControl, Verbose, "\tOwnerActorClass: %ls", *InvalidBinding->BindingContext.OwnerActorClass.ToString())
545   Вызывает UE_LOGF(LogRemoteControl, Verbose, "\tSupportedClass: %ls", *InvalidBinding->BindingContext.SupportedClass.ToString())
546   Вызывает UE_LOGF(LogRemoteControl, Verbose, "\tComponentName: %ls", *InvalidBinding->BindingContext.ComponentName.ToString())
547   Вызывает UE_LOGF(LogRemoteControl, Verbose, "\tSubObjectPath: %ls", *InvalidBinding->BindingContext.SubObjectPath)
549   Если (!Rebind(InvalidBinding))
551     Вызывает TryNDisplayRebind(InvalidBinding)
554   Вызывает UE_LOGF(LogRemoteControl, Verbose, "===================================================================")
557 Вызывает Preset->RemoveUnusedBindings()
```

<a id="sym-892355"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 247 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530c02()
```

Лямбда AST · строки 247–265

```
246 Захват лямбды — [&ValidBindings, &InvalidBindings, Preset]
248 Вызывает ValidBindings.Reset()
249 Вызывает InvalidBindings.Reset()
251 Перебор — for (URemoteControlBinding* Binding : Preset->Bindings)
253   Если (URemoteControlLevelDependantBinding* LevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(Binding))
255     Если (LevelDependantBinding->Resolve())
257       Вызывает ValidBindings.Add(LevelDependantBinding)
259     Иначе
261       Вызывает InvalidBindings.Add(LevelDependantBinding)
```

<a id="sym-892356"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 268 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530d02(URemoteControlLevelDependantBinding* Binding)
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — []
268 Возвращает Binding->BindingContext.IsEmpty()
```

<a id="sym-892357"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 313 · function

```
UObject * FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530e02(const TArray<AActor*>& PotentialMatches, FName TargetName)
```

Лямбда AST · строки 313–323

```
312 Захват лямбды — []
314 Перебор — for (UObject* Object : PotentialMatches)
317   Если (Object->GetFName() == TargetName)
319     Возвращает Object
322 Возвращает nullptr
```

<a id="sym-892358"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 326 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389530f02(URemoteControlBinding* InBindingToRebind, AActor* InActor, UObject* InSubObject)
```

Лямбда AST · строки 326–343

```
325 Захват лямбды — [&]
327 Объявляет — TPair<AActor*, UObject*> Pair = TPair<AActor*, UObject*> { InActor, InSubObject };
328 Если (!BoundObjects.Contains(Pair))
330   Вызывает BoundObjects.Add(Pair)
331   Вызывает InBindingToRebind->Modify()
332   Если (InSubObject)
334     Вызывает InBindingToRebind->SetBoundObject(InSubObject)
336   Иначе
338     Вызывает InBindingToRebind->SetBoundObject(InActor)
340   Возвращает true
342 Возвращает false
```

<a id="sym-892359"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 346 · function

```
UObject * FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531002(URemoteControlLevelDependantBinding* InBinding, UObject* InOwnerObject)
```

Лямбда AST · строки 346–359

```
345 Захват лямбды — []
347 Объявляет — FString SubObjectPath = InBinding->BindingContext.ComponentName.ToString();
348 Если (InBinding->BindingContext.HasValidSubObjectPath())
350   Записывает в SubObjectPath значение InBinding->BindingContext.SubObjectPath
353 Объявляет — UObject* TargetSubObject = FindObject<UObject>(InOwnerObject, *SubObjectPath);
354 Если (TargetSubObject && TargetSubObject->GetClass()->IsChildOf(InBinding->BindingContext.SupportedClass.LoadSynchronous()))
356   Возвращает TargetSubObject
358 Возвращает nullptr
```

<a id="sym-892360"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 362 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531102(URemoteControlLevelDependantBinding* InBinding, AActor* InActorMatch)
```

Лямбда AST · строки 362–386

```
361 Захват лямбды — [&]
363 Если (UClass* SupportedClass = InBinding->BindingContext.SupportedClass.LoadSynchronous())
365   Если (SupportedClass->IsChildOf(UActorComponent::StaticClass()))
367     Объявляет — TArray<UActorComponent*> Components;
368     Вызывает Cast<AActor>(InActorMatch)->GetComponents(InBinding->BindingContext.SupportedClass.LoadSynchronous(), Components)
370     Вызывает UE_LOGF(LogRemoteControl, Verbose, "Potential Subobject candidates:")
371     Перебор — for (UActorComponent* Component : Components)
373       Вызывает UE_LOGF(LogRemoteControl, Verbose, "\t%ls", *Component->GetName())
375       Если (TryRebindPair(InBinding, Component->GetOwner(), Component))
377         Вызывает UE_LOGF(LogRemoteControl, Verbose, "Found a matching subobject (%ls) with a matching class (%ls) on actor %ls", *Component->GetName(), *Component->GetClass()->GetName(), *InActorMatch->GetName())
378         Возвращает true
384 Вызывает UE_LOGF(LogRemoteControl, Verbose, "Could not find an object to rebind using the binding class.")
385 Возвращает false
```

<a id="sym-892361"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 389 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531202(URemoteControlLevelDependantBinding* BindingToRebind, const TArray<AActor*>& ObjectsWithSupportedClass)
```

Лямбда AST · строки 389–395

```
388 Захват лямбды — [&]
390 Если (UObject* Match = FindByName(ObjectsWithSupportedClass, BindingToRebind->BindingContext.OwnerActorName))
392   Возвращает TryRebindPair(BindingToRebind, Cast<AActor>(Match), nullptr)
394 Возвращает false
```

<a id="sym-892362"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 398 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531302(URemoteControlLevelDependantBinding* BindingToRebind, const TArray<AActor*>& ObjectsWithSupportedClass)
```

Лямбда AST · строки 398–407

```
397 Захват лямбды — [&]
399 Перебор — for (UObject* PotentialMatch : ObjectsWithSupportedClass)
401   Если (TryRebindPair(BindingToRebind, Cast<AActor>(PotentialMatch), nullptr))
403     Возвращает true
406 Возвращает false
```

<a id="sym-892363"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 410 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531402(URemoteControlLevelDependantBinding* BindingToRebind, UObject* PotentialMatch)
```

Лямбда AST · строки 410–423

```
409 Захват лямбды — [&]
411 Вызывает UE_LOGF(LogRemoteControl, Verbose, "Attempting to find subobject %ls on object %ls.", *BindingToRebind->BindingContext.ComponentName.ToString(), *PotentialMatch->GetName())
413 Если (UObject* TargetSubObject = GetSubObjectBasedOnName(BindingToRebind, PotentialMatch))
415   Вызывает UE_LOGF(LogRemoteControl, Verbose, "Found a matching subobject (%ls) with a matching name on actor %ls", *TargetSubObject->GetName(), *PotentialMatch->GetName())
416   Возвращает TryRebindPair(BindingToRebind, TargetSubObject->GetTypedOuter<AActor>(), TargetSubObject)
418 Иначе
420   Вызывает UE_LOGF(LogRemoteControl, Verbose, "Could not find a subobject using its name, trying to find one with a matching class (%ls)", *BindingToRebind->BindingContext.OwnerActorClass->GetClass()->GetName())
421   Возвращает RebindComponentBasedOnClass(BindingToRebind, Cast<AActor>(PotentialMatch))
```

<a id="sym-892364"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 426 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531502(URemoteControlLevelDependantBinding* InvalidBinding, const TArray<AActor*>& ObjectsWithSupportedClass)
```

Лямбда AST · строки 426–446

```
425 Захват лямбды — [&]
427 Если (UObject* Match = FindByName(ObjectsWithSupportedClass, InvalidBinding->BindingContext.OwnerActorName))
429   Вызывает UE_LOGF(LogRemoteControl, Verbose, "Found owner with a matching Owner Actor Name. (%ls)", *Match->GetName())
430   Возвращает TryRebindSubObject(InvalidBinding, Match)
432 Иначе
435   Вызывает UE_LOGF(LogRemoteControl, Verbose, "Could not find an actor with the same name, defaulting to the first actor that supports the binding.")
436   Перебор — for (UObject* Object : ObjectsWithSupportedClass)
438     Если (TryRebindSubObject(InvalidBinding, Object))
440       Возвращает true
444   Возвращает false
```

<a id="sym-892365"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 449 · function

```
bool FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531602(URemoteControlLevelDependantBinding* InvalidBinding, TArray<AActor*>& OutObjectsWithSupportedClass)
```

Лямбда AST · строки 449–453

```
448 Захват лямбды — [&]
450 Объявляет — UClass* OwnerClass = InvalidBinding->BindingContext.OwnerActorClass.LoadSynchronous();
451 Объявляет — constexpr bool bAllowPIE = false;
452 Возвращает RCPresetRebindingManager::GetActorsOfClass(Preset->GetWorld(bAllowPIE), OwnerClass, OutObjectsWithSupportedClass)
```

<a id="sym-892366"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 456 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531702(URemoteControlLevelDependantBinding* InvalidBinding)
```

Лямбда AST · строки 456–490

```
455 Захват лямбды — [&]
457 Объявляет — const FRemoteControlInitialBindingContext& BindingContext = InvalidBinding->BindingContext;
458 Объявляет — TArray<AActor*> ObjectsWithSupportedClass;
460 Если (GetPotentialActors(InvalidBinding, ObjectsWithSupportedClass))
462   Вызывает UE_LOGF(LogRemoteControl, Verbose, "Potential Actor Matches: ")
463   Перебор — for (AActor* Actor : ObjectsWithSupportedClass)
465     Ветка препроцессора — #if WITH_EDITOR
466       Вызывает UE_LOGF(LogRemoteControl, Verbose, "\t%ls (%ls)", *Actor->GetActorLabel(), *Actor->GetName())
467       Ветка препроцессора — #else
468         Вызывает UE_LOGF(LogRemoteControl, Verbose, "\t%ls", *Actor->GetName())
473   Если (BindingContext.HasValidSubObjectPath() || BindingContext.HasValidComponentName())
475     Возвращает FindSubObjectToRebind(InvalidBinding, ObjectsWithSupportedClass)
477   Иначе
479     Если (!RebindUsingActorName(InvalidBinding, ObjectsWithSupportedClass))
481       Возвращает RebindUsingClass(InvalidBinding, ObjectsWithSupportedClass)
483     Иначе
485       Возвращает true
489 Возвращает false
```

<a id="sym-892367"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 493 · function

```
FRemoteControlPresetRebindingManager::Rebind_NewAlgo::__anon785389531802(URemoteControlLevelDependantBinding* InvalidBinding)
```

Лямбда AST · строки 493–536

```
492 Захват лямбды — [&]
494 Вызывает UE_LOGF(LogRemoteControl, Verbose, "Binding did not contain a full component path, checking if it's a ndisplay actor.")
495 Если (UBlueprintGeneratedClass* BPClass = Cast <UBlueprintGeneratedClass>(InvalidBinding->BindingContext.OwnerActorClass.Get()))
497   Если (BPClass->GetSuperStruct() && BPClass->GetSuperStruct()->GetName() == TEXT("DisplayClusterRootActor"))
499     Вызывает UE_LOGF(LogRemoteControl, Verbose, "Binding was on a ndisplay actor.")
500     Объявляет — TArray<AActor*> ObjectsWithSupportedClass;
501     Если (!GetPotentialActors(InvalidBinding, ObjectsWithSupportedClass))
503       Вызывает UE_LOGF(LogRemoteControl, Verbose, "No potential ndisplay actor to rebind to.")
504       Завершает вызов без значения
510     Объявляет — FString LastObjectPath = InvalidBinding->GetLastBoundObjectPath().ToString();
511     Если (LastObjectPath.IsEmpty())
513       Вызывает UE_LOGF(LogRemoteControl, Verbose, "Could not find the last bound object path on the binding.")
514       Завершает вызов без значения
517     Объявляет — const int32 ConfigDataIndex = LastObjectPath.Find(TEXT("DisplayClusterConfigurationData"));
519     Если (ConfigDataIndex == INDEX_NONE)
521       Завершает вызов без значения
524     Объявляет — FString SubObjectSubPath = LastObjectPath.RightChop(ConfigDataIndex);
526     Перебор — for (AActor* Actor : ObjectsWithSupportedClass)
528       Если (UObject* SubObject = FindObject<UObject>(Actor, *SubObjectSubPath))
530         Вызывает UE_LOGF(LogRemoteControl, Verbose, "Found object %ls that contains subobject %ls", *Actor->GetName(), *SubObjectSubPath)
531         Вызывает TryRebindPair(InvalidBinding, Actor, SubObject)
```

<a id="sym-892368"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 560 · function

```
TArray<FGuid> FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor(URemoteControlPreset * Preset,URemoteControlBinding * InitialBinding,AActor * NewActor)
```

AST · строки 560–632

```
562 Вызывает check(Preset && InitialBinding && NewActor)
564 Объявляет — TArray<FGuid> ReboundEntityIds;
566 Объявляет — URemoteControlLevelDependantBinding* InitialLevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(InitialBinding);
567 Если (!InitialLevelDependantBinding)
569   Возвращает ReboundEntityIds
572 Объявляет — TArray<URemoteControlLevelDependantBinding*> BindingsToRebind;
575 Перебор — for (URemoteControlBinding* Binding : Preset->Bindings)
577   Если (URemoteControlLevelDependantBinding* LevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(Binding))
580     Если (LevelDependantBinding->BindingContext.OwnerActorClass == InitialLevelDependantBinding->BindingContext.OwnerActorClass && LevelDependantBinding->BindingContext.OwnerActorName == InitialLevelDependantBinding->BindingContext.OwnerActorName)
583       Вызывает BindingsToRebind.Add(LevelDependantBinding)
589 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> EntitiesToRebind;
590 Перебор — for (const TWeakPtr<FRemoteControlEntity>& WeakEntity : Preset->GetExposedEntities<FRemoteControlEntity>())
592   Объявляет — TSharedPtr<FRemoteControlEntity> RCEntity = WeakEntity.Pin();
593   Если (RCEntity && RCEntity->GetBindings().Num())
595     Если (BindingsToRebind.Contains(RCEntity->GetBindings()[0].Get()))
597       Вызывает EntitiesToRebind.Add(RCEntity)
602 Вызывает ReboundEntityIds.Reserve(EntitiesToRebind.Num())
603 Вызывает Algo::Transform(EntitiesToRebind, ReboundEntityIds, [](const TSharedPtr<FRemoteControlEntity>& RCEntityPtr) { return RCEntityPtr->GetId(); })
606 Перебор — for (const TSharedPtr<FRemoteControlEntity>& EntityToRebind : EntitiesToRebind)
608   Объявляет — URemoteControlLevelDependantBinding* EntityBinding = Cast<URemoteControlLevelDependantBinding>(EntityToRebind->GetBindings()[0].Get());
610   Объявляет — UObject* RebindTarget = NewActor;
613   Если (!EntityBinding->BindingContext.ComponentName.IsNone())
615     Если (UObject* ResolvedComponent = StaticFindObject(UObject::StaticClass(), NewActor, *EntityBinding->Name, EFindObjectFlags::None))
617       Записывает в RebindTarget значение ResolvedComponent
621   Вызывает EntityToRebind->BindObject(RebindTarget)
623   Если (Preset->GetExposedEntityType(EntityToRebind->GetId()) == FRemoteControlProperty::StaticStruct())
625     Вызывает StaticCastSharedPtr<FRemoteControlProperty>(EntityToRebind)->EnableEditCondition()
629 Вызывает Preset->RemoveUnusedBindings()
631 Возвращает ReboundEntityIds
```

<a id="sym-892369"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor::__anon785389531902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 603 · function

```
FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor::__anon785389531902(const TSharedPtr<FRemoteControlEntity>& RCEntityPtr)
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — []
603 Возвращает RCEntityPtr->GetId()
```

<a id="sym-892370"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 634 · function

```
TArray<FGuid> FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy(URemoteControlPreset * Preset,const TSharedPtr<FRemoteControlEntity> & Entity,AActor * NewActor)
```

AST · строки 634–747

```
636 Вызывает check(Preset && Entity && NewActor)
638 Объявляет — TArray<FGuid> ReboundEntities;
640 Объявляет — TMap<FName, TSet<URemoteControlBinding*>> ActorsToBindings;
641 Вызывает ActorsToBindings.Reserve(Preset->Bindings.Num())
643 Объявляет — auto GetBindingLastLevel = [](URemoteControlBinding* Binding) -> FSoftObjectPath { FSoftObjectPath LevelPath; if (Binding && Binding->IsA<URemoteControlLevelDependantBinding>()) { LevelPath = CastChecked<URemoteControlLevelDependantBinding>(Binding)->LevelWithLastSuccessfulResolve.ToSoftObjectPath(); } return LevelPath; };
653 Объявляет — auto GetBindingActorName = [](URemoteControlBinding* Binding) -> FName { FName ActorName; if (Binding && Binding->IsA<URemoteControlLevelDependantBinding>()) { URemoteControlLevelDependantBinding* LDBinding = CastChecked<URemoteControlLevelDependantBinding>(Binding); FString Path = LDBinding->BoundObjectMapByPath.FindRef(LDBinding->LevelWithLastSuccessfulResolve.ToSoftObjectPath()).ToString(); static const TCHAR* PersistentLevel = TEXT("PersistentLevel."); const int32 PersistentLevelStringLength = 16; int32 Position = Path.Find(PersistentLevel); if (Position != INDEX_NONE) { int32 DotPosition = Path.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, Position + PersistentLevelStringLength); if (DotPosition != INDEX_NONE) { ActorName = *Path.Mid(Position + PersistentLevelStringLength, DotPosition - (Position + PersistentLevelStringLength)); } } } return ActorName; };
679 Объявляет — FName InitialBindingActorName;
680 Объявляет — FSoftObjectPath InitialBindingLastLevel;
682 Объявляет — const TArray<TWeakObjectPtr<URemoteControlBinding>>& EntityBindings = Entity->GetBindings();
683 Если (EntityBindings.Num())
685   Записывает в InitialBindingLastLevel значение GetBindingLastLevel(EntityBindings[0].Get())
686   Записывает в InitialBindingActorName значение GetBindingActorName(EntityBindings[0].Get())
689 Объявляет — TMap<URemoteControlBinding*, FString> BindingToComponentName;
692 Перебор — for (URemoteControlBinding* Binding : Preset->Bindings)
694   Объявляет — FSoftObjectPath BindingItLastLevel = GetBindingLastLevel(Binding);
695   Объявляет — FName BindingItActorName = GetBindingActorName(Binding);
698   Если (BindingItActorName == InitialBindingActorName && BindingItLastLevel == InitialBindingLastLevel)
700     Вызывает BindingToComponentName.Add(Binding, BindingItActorName.ToString())
705 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> EntitiesToRebind;
706 Перебор — for (const TWeakPtr<FRemoteControlEntity>& WeakEntity : Preset->GetExposedEntities<FRemoteControlEntity>())
708   Объявляет — TSharedPtr<FRemoteControlEntity> RCEntity = WeakEntity.Pin();
709   Если (RCEntity && RCEntity->GetBindings().Num())
711     Если (BindingToComponentName.Contains(RCEntity->GetBindings()[0].Get()))
713       Вызывает EntitiesToRebind.Add(RCEntity)
719 Перебор — for (const TSharedPtr<FRemoteControlEntity>& EntityToRebind : EntitiesToRebind)
721   Объявляет — URemoteControlBinding* EntityBinding = EntityToRebind->GetBindings()[0].Get();
722   Объявляет — FString ActorName = BindingToComponentName.FindChecked(EntityBinding);
724   Объявляет — UObject* RebindTarget = NewActor;
727   Если (ActorName != EntityBinding->Name)
729     Если (UObject* ResolvedComponent = StaticFindObject(UObject::StaticClass(), NewActor, *EntityBinding->Name, EFindObjectFlags::None))
731       Записывает в RebindTarget значение ResolvedComponent
735   Вызывает EntityToRebind->BindObject(RebindTarget)
736   Вызывает ReboundEntities.Add(EntityToRebind->GetId())
738   Если (Preset->GetExposedEntityType(EntityToRebind->GetId()) == FRemoteControlProperty::StaticStruct())
740     Вызывает StaticCastSharedPtr<FRemoteControlProperty>(EntityToRebind)->EnableEditCondition()
744 Вызывает Preset->RemoveUnusedBindings()
746 Возвращает ReboundEntities
```

<a id="sym-892371"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy::__anon785389531a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 644 · function

```
FSoftObjectPath FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy::__anon785389531a02(URemoteControlBinding* Binding)
```

Лямбда AST · строки 644–651

```
643 Захват лямбды — []
645 Объявляет — FSoftObjectPath LevelPath;
646 Если (Binding && Binding->IsA<URemoteControlLevelDependantBinding>())
648   Записывает в LevelPath значение CastChecked<URemoteControlLevelDependantBinding>(Binding)->LevelWithLastSuccessfulResolve.ToSoftObjectPath()
650 Возвращает LevelPath
```

<a id="sym-892372"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy::__anon785389531b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 654 · function

```
FName FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy::__anon785389531b02(URemoteControlBinding* Binding)
```

Лямбда AST · строки 654–676

```
653 Захват лямбды — []
655 Объявляет — FName ActorName;
656 Если (Binding && Binding->IsA<URemoteControlLevelDependantBinding>())
658   Объявляет — URemoteControlLevelDependantBinding* LDBinding = CastChecked<URemoteControlLevelDependantBinding>(Binding);
659   Объявляет — FString Path = LDBinding->BoundObjectMapByPath.FindRef(LDBinding->LevelWithLastSuccessfulResolve.ToSoftObjectPath()).ToString();
660   Объявляет — static const TCHAR* PersistentLevel = TEXT("PersistentLevel.");
661   Объявляет — const int32 PersistentLevelStringLength = 16;
663   Объявляет — int32 Position = Path.Find(PersistentLevel);
665   Если (Position != INDEX_NONE)
667     Объявляет — int32 DotPosition = Path.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, Position + PersistentLevelStringLength);
668     Если (DotPosition != INDEX_NONE)
670       Записывает в ActorName значение *Path.Mid(Position + PersistentLevelStringLength, DotPosition - (Position + PersistentLevelStringLength))
675 Возвращает ActorName
```

<a id="sym-892373"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 749 · function

```
TArray<FGuid> FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor(URemoteControlPreset * Preset,const TSharedPtr<FRemoteControlEntity> & Entity,AActor * NewActor,bool bUseRebindingContext)
```

AST · строки 749–767

```
751 Вызывает check(Preset && Entity && NewActor)
752 Объявляет — TArray<FGuid> ReboundEntityIds;
754 Если (Entity->GetBindings().Num())
756   Если (bUseRebindingContext)
758     Записывает в ReboundEntityIds значение RebindAllEntitiesUnderSameActor(Preset, Entity->GetBindings()[0].Get(), NewActor)
760   Иначе
762     Записывает в ReboundEntityIds значение RebindAllEntitiesUnderSameActor_Legacy(Preset, Entity, NewActor)
766 Возвращает ReboundEntityIds
```

<a id="sym-892374"></a>

## FRemoteControlPresetRebindingManager::GroupByEntitySupportedOwnerClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 769 · function

```
TMap<UClass *,TArray<TSharedPtr<FRemoteControlEntity>>> FRemoteControlPresetRebindingManager::GroupByEntitySupportedOwnerClass(TConstArrayView<TSharedPtr<FRemoteControlEntity>> Entities) const
```

AST · строки 769–777

```
771 Объявляет — TMap<UClass*, TArray<TSharedPtr<FRemoteControlEntity>>> GroupedEntities;
772 Перебор — for (const TSharedPtr<FRemoteControlEntity>& RCEntity : Entities)
774   Вызывает GroupedEntities.FindOrAdd(RCEntity->GetSupportedBindingClass()).Add(RCEntity)
776 Возвращает GroupedEntities
```

<a id="sym-892375"></a>

## FRemoteControlPresetRebindingManager::ReinitializeBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 779 · function

```
void FRemoteControlPresetRebindingManager::ReinitializeBindings(URemoteControlPreset * Preset) const
```

AST · строки 779–791

```
781 Если (ensure(Preset))
783   Перебор — for (URemoteControlBinding* Binding : Preset->Bindings)
785     Если (URemoteControlLevelDependantBinding* LevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(Binding))
787       Вызывает LevelDependantBinding->InitializeForNewLevel()
```

<a id="sym-892376"></a>

## FRemoteControlPresetRebindingManager::RebindEntitiesForClass_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 793 · function

```
void FRemoteControlPresetRebindingManager::RebindEntitiesForClass_Legacy(UClass * Class,const TArray<TSharedPtr<FRemoteControlEntity>> & UnboundEntities)
```

AST · строки 793–814

```
797 Объявляет — TMap<uint32, TSet<UObject*>> MatchedProperties = Context.BoundObjectsBySupportedOwnerClass.FindOrAdd(Class);
798 Вызывает MatchedProperties.Reserve(MatchedProperties.Num() + UnboundEntities.Num())
800 Если (const TArray<UObject*>* ObjectsToConsider = Context.ObjectsGroupedByRelevantClass.Find(Class))
802   Перебор — for (const TSharedPtr<FRemoteControlEntity>& RCEntity : UnboundEntities)
804     Если (!RCEntity->IsBound())
806       Если (UObject* Match = FDefaultRebindingPolicy::FindMatch({RCEntity, *ObjectsToConsider, MatchedProperties}))
808         Вызывает MatchedProperties.FindOrAdd(RCEntity->GetUnderlyingEntityIdentifier()).Add(Match)
809         Вызывает RCEntity->BindObject(Match)
```

<a id="sym-892377"></a>

## FRemoteControlPresetRebindingManager::RebindEntitiesForActorClass_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.cpp, строка 816 · function

```
void FRemoteControlPresetRebindingManager::RebindEntitiesForActorClass_Legacy(URemoteControlPreset * Preset,UClass * Class,const TArray<TSharedPtr<FRemoteControlEntity>> & UnboundEntities)
```

AST · строки 816–843

```
818 Объявляет — TSet<FGuid> BoundProperties;
819 Объявляет — TSet<AActor*> BoundActors;
821 Если (const TArray<UObject*>* ObjectsToConsider = Context.ObjectsGroupedByRelevantClass.Find(Class))
823   Перебор — for (const TSharedPtr<FRemoteControlEntity>& RCEntity : UnboundEntities)
825     Если (!BoundProperties.Contains(RCEntity->GetId()))
827       Перебор — for (UObject* ObjToConsider : *ObjectsToConsider)
829         Если (AActor* ActorToConsider = Cast<AActor>(ObjToConsider))
831           Если (!BoundActors.Contains(ActorToConsider))
833             Объявляет — constexpr bool bUseRebindingContext = false;
834             Вызывает BoundProperties.Append(RebindAllEntitiesUnderSameActor(Preset, RCEntity, ActorToConsider, bUseRebindingContext))
835             Вызывает BoundActors.Add(ActorToConsider)
836             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-892378"></a>

## FDefaultRebindingPolicy::FindMatch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 21 · prototype

```
UObject * FDefaultRebindingPolicy::FindMatch(const FFindBindingForEntityArgs & Args)
```

[Разбор связанной реализации](symbols-0893.md#sym-892343)

<a id="sym-892379"></a>

## FNameBasedRebindingPolicy::FindMatch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 33 · prototype

```
UObject * FNameBasedRebindingPolicy::FindMatch(const FFindBindingForEntityArgs & Args)
```

[Разбор связанной реализации](symbols-0893.md#sym-892345)

<a id="sym-892380"></a>

## FRemoteControlPresetRebindingManager::FRemoteControlPresetRebindingManager

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 51 · prototype

```
FRemoteControlPresetRebindingManager::FRemoteControlPresetRebindingManager()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892381"></a>

## FRemoteControlPresetRebindingManager::FRemoteControlPresetRebindingManager

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 53 · function

```
FRemoteControlPresetRebindingManager::FRemoteControlPresetRebindingManager(FRebindingOptions InRebindingOptions)
```

AST · строки 53–56

```
54 Инициализирует — : RebindingOptions(MoveTemp(InRebindingOptions))
55 Пустое тело функции.
```

<a id="sym-892382"></a>

## FRemoteControlPresetRebindingManager::Rebind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 63 · prototype

```
void FRemoteControlPresetRebindingManager::Rebind(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0893.md#sym-892348)

Комментарий исходника

```
Attempt rebinding a Preset's entities by first trying to find objects with the same name
in the current map, then by searching for objects that support the underlying entity.
@Note: Set RemoteControl.UseLegacyRebinding to 1 in order to use the legacy algorthm.
```

<a id="sym-892383"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 69 · prototype

```
TArray<FGuid> FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor(URemoteControlPreset * Preset,const TSharedPtr<FRemoteControlEntity> & Entity,AActor * NewActor,bool bUseRebindingContext)
```

[Разбор связанной реализации](symbols-0893.md#sym-892373)

Комментарий исходника

```
Given a RC Entity, rebind all entities with the same owner to a new actor
@return the unique identifiers of the rc entities that were rebound.
```

<a id="sym-892384"></a>

## FRemoteControlPresetRebindingManager::Rebind_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 72 · prototype

```
void FRemoteControlPresetRebindingManager::Rebind_Legacy(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0893.md#sym-892349)

<a id="sym-892385"></a>

## FRemoteControlPresetRebindingManager::Rebind_NewAlgo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 73 · prototype

```
void FRemoteControlPresetRebindingManager::Rebind_NewAlgo(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0893.md#sym-892354)

<a id="sym-892386"></a>

## FRemoteControlPresetRebindingManager::GroupByEntitySupportedOwnerClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 76 · prototype

```
TMap<UClass *,TArray<TSharedPtr<FRemoteControlEntity>>> FRemoteControlPresetRebindingManager::GroupByEntitySupportedOwnerClass(TConstArrayView<TSharedPtr<FRemoteControlEntity>> Entities) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892374)

Комментарий исходника

```
Group RC Entities by the entity's supported owner class.
```

<a id="sym-892387"></a>

## FRemoteControlPresetRebindingManager::ReinitializeBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 82 · prototype

```
void FRemoteControlPresetRebindingManager::ReinitializeBindings(URemoteControlPreset * Preset) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892375)

Комментарий исходника

```
Attempt to rebind the existing bindings by trying to find an object of the same name in the new level.
Especially useful for a duplicated level.
```

<a id="sym-892388"></a>

## FRemoteControlPresetRebindingManager::RebindEntitiesForClass_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 85 · prototype

```
void FRemoteControlPresetRebindingManager::RebindEntitiesForClass_Legacy(UClass * Class,const TArray<TSharedPtr<FRemoteControlEntity>> & UnboundEntities)
```

[Разбор связанной реализации](symbols-0893.md#sym-892376)

Комментарий исходника

```
Attempt to rebind all unbound entities.
```

<a id="sym-892389"></a>

## FRemoteControlPresetRebindingManager::RebindEntitiesForActorClass_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 87 · prototype

```
void FRemoteControlPresetRebindingManager::RebindEntitiesForActorClass_Legacy(URemoteControlPreset * Preset,UClass * Class,const TArray<TSharedPtr<FRemoteControlEntity>> & UnboundEntities)
```

[Разбор связанной реализации](symbols-0893.md#sym-892377)

<a id="sym-892390"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 89 · prototype

```
TArray<FGuid> FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor(URemoteControlPreset * Preset,URemoteControlBinding * InitialBinding,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0893.md#sym-892368)

<a id="sym-892391"></a>

## FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 90 · prototype

```
TArray<FGuid> FRemoteControlPresetRebindingManager::RebindAllEntitiesUnderSameActor_Legacy(URemoteControlPreset * Preset,const TSharedPtr<FRemoteControlEntity> & Entity,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0893.md#sym-892370)

<a id="sym-892392"></a>

## FRemoteControlPresetRebindingManager::FRebindingContext::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPresetRebindingManager.h, строка 94 · function

```
void FRemoteControlPresetRebindingManager::FRebindingContext::Reset()
```

AST · строки 94–98

```
96 Вызывает ObjectsGroupedByRelevantClass.Reset()
97 Вызывает BoundObjectsBySupportedOwnerClass.Reset()
```

<a id="sym-892393"></a>

## __anon2ae561640111::IsArrayLike

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 29 · function

```
bool __anon2ae561640111::IsArrayLike(const FProperty * Property)
```

AST · строки 29–34

```
31 Возвращает (Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>() || Property->IsA<FMapProperty>())
```

<a id="sym-892394"></a>

## __anon2ae561640111::GetContainerInnerProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 37 · function

```
FProperty * __anon2ae561640111::GetContainerInnerProperty(const FProperty * Property)
```

AST · строки 37–53

```
39 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
41   Возвращает ArrayProperty->Inner
43 Иначе
43   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
45     Возвращает SetProperty->ElementProp
47   Иначе
47     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
49       Возвращает MapProperty->ValueProp
52 Возвращает nullptr
```

<a id="sym-892395"></a>

## __anon2ae561640111::AddPropertyToWriter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 57 · function

```
void __anon2ae561640111::AddPropertyToWriter(FCborWriter & OutWriter,const FString InPropName,const ValueType & InValue)
```

AST · строки 57–61

```
59 Вызывает OutWriter.WriteValue(InPropName)
60 Вызывает OutWriter.WriteValue(InValue)
```

<a id="sym-892396"></a>

## __anon2ae561640111::GetPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 67 · function

```
bool __anon2ae561640111::GetPropertyValue(const FRemoteControlPropertyHandle & PropertyHandle,ValueType & OutValue)
```

AST · строки 67–158

```
69 Объявляет — FRCFieldPathInfo RCFieldPathInfo(PropertyHandle.GetFieldPath());
70 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = PropertyHandle.GetRCProperty();
71 Объявляет — const FProperty* Property = PropertyHandle.GetProperty();
73 Если (!ensure(RCProperty.IsValid()))
75   Возвращает false
78 Если (!ensure(Property))
80   Возвращает false
83 Объявляет — TArray<UObject*> Objects = RCProperty->GetBoundObjects();
84 Если (!ensure(Objects.Num() && RCFieldPathInfo.Resolve(Objects[0])))
86   Возвращает false
89 Объявляет — int32 ArrayIndex = PropertyHandle.GetIndexInArray();
90 Объявляет — void* ContainerAddress = RCFieldPathInfo.GetResolvedData().ContainerAddress;
91 Если (const FProperty* ParentProperty = PropertyHandle.GetParentProperty())
93   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ParentProperty))
95     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, ContainerAddress);
97     Если (!ensure(ArrayHelper.IsValidIndex(ArrayIndex)))
99       Возвращает false
102     Объявляет — const PropertyType* InnerProperty = CastField<PropertyType>(ArrayProperty->Inner);
103     Если (!ensure(InnerProperty))
105       Возвращает false
108     Записывает в OutValue значение InnerProperty->GetPropertyValue(ArrayHelper.GetRawPtr(ArrayIndex))
109     Возвращает true
111   Иначе
111     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(ParentProperty))
113       Объявляет — FScriptSetHelper_InContainer SetHelper(SetProperty, ContainerAddress);
115       Если (!ensure(SetHelper.IsValidIndex(ArrayIndex)))
117         Возвращает false
120       Объявляет — const PropertyType* ElementProp = CastField<PropertyType>(SetProperty->ElementProp);
121       Если (!ensure(ElementProp))
123         Возвращает false
126       Записывает в OutValue значение ElementProp->GetPropertyValue(SetHelper.GetElementPtr(ArrayIndex))
127       Возвращает true
129     Иначе
129       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(ParentProperty))
131         Объявляет — FScriptMapHelper_InContainer MapHelper(MapProperty, ContainerAddress);
133         Если (!ensure(MapHelper.IsValidIndex(ArrayIndex)))
135           Возвращает false
138         Объявляет — const PropertyType* ValueProp = CastField<PropertyType>(MapProperty->ValueProp);
139         Если (!ensure(ValueProp))
141           Возвращает false
144         Записывает в OutValue значение ValueProp->GetPropertyValue(MapHelper.GetValuePtr(ArrayIndex))
145         Возвращает true
150 Объявляет — const PropertyType* PrimitiveProperty = CastField<PropertyType>(Property);
151 Если (!ensure(PrimitiveProperty))
153   Возвращает false
156 Записывает в OutValue значение PrimitiveProperty->GetPropertyValue_InContainer(ContainerAddress, ArrayIndex)
157 Возвращает true
```

<a id="sym-892397"></a>

## __anon2ae561640111::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 161 · function

```
void __anon2ae561640111::WritePropertyValue(FCborWriter & InCborWriter,const InValueType & InValue)
```

Передаёт управление InCborWriter.WriteValue с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает InCborWriter.WriteValue(InValue)
```

<a id="sym-892398"></a>

## __anon2ae561640111::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 167 · function

```
void __anon2ae561640111::WritePropertyValue(FCborWriter & InCborWriter,UObject * const & InValue)
```

AST · строки 167–170

```
169 Вызывает InCborWriter.WriteValue(InValue ? InValue->GetPathName() : FString())
```

<a id="sym-892399"></a>

## __anon2ae561640111::SetPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 178 · function

```
bool __anon2ae561640111::SetPropertyValue(const FRemoteControlPropertyHandle & PropertyHandle,const ValueType & Value)
```

AST · строки 178–233

```
180 Объявляет — FRCFieldPathInfo RCFieldPathInfo(PropertyHandle.GetFieldPath());
181 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = PropertyHandle.GetRCProperty();
182 Если (!ensure(RCProperty.IsValid()))
184   Возвращает false
187 Объявляет — FProperty* Property = PropertyHandle.GetProperty();
188 Объявляет — const FProperty* ParentProperty = PropertyHandle.GetParentProperty();
189 Если (!ensure(Property))
191   Возвращает false
195 Объявляет — TArray<uint8> ApiBuffer;
196 Объявляет — FMemoryWriter MemoryWriter(ApiBuffer);
197 Объявляет — FMemoryReader MemoryReader(ApiBuffer);
198 Объявляет — FCborWriter CborWriter(&MemoryWriter);
201 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
203 Если (ParentProperty && IsArrayLike(ParentProperty))
205   Вызывает CborWriter.WriteValue(ParentProperty->GetName())
207 Иначе
209   Вызывает CborWriter.WriteValue(Property->GetName())
212 Вызывает WritePropertyValue(CborWriter, Value)
213 Вызывает CborWriter.WriteContainerEnd()
216 Объявляет — FCborStructDeserializerBackend CborStructDeserializerBackend(MemoryReader);
219 Объявляет — FRCObjectReference ObjectRef;
220 Записывает в ObjectRef.Property значение Property
221 Записывает в ObjectRef.Access значение PropertyHandle.ShouldGenerateTransaction() ? ERCAccess::WRITE_TRANSACTION_ACCESS : ERCAccess::WRITE_ACCESS
222 Записывает в ObjectRef.PropertyPathInfo значение RCFieldPathInfo
224 Объявляет — bool bSuccess = true;
225 Перебор — for (UObject* Object : RCProperty->GetBoundObjects())
227   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
229   Обновляет bSuccess операцией &= с IRemoteControlModule::Get().SetObjectProperties(ObjectRef, CborStructDeserializerBackend, ERCPayloadType::Cbor, ApiBuffer)
232 Возвращает bSuccess
```

<a id="sym-892400"></a>

## __anon2ae561640111::SetStructPropertyValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 241 · function

```
bool __anon2ae561640111::SetStructPropertyValues(const FRemoteControlPropertyHandle & InPropertyHandle,const TMap<FString,InValueType> & InPropNameToValues)
```

AST · строки 241–298

```
243 Объявляет — FRCFieldPathInfo RCFieldPathInfo(InPropertyHandle.GetFieldPath());
244 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = InPropertyHandle.GetRCProperty();
245 Если (!ensure(RCProperty.IsValid()))
247   Возвращает false
250 Объявляет — FProperty* Property = InPropertyHandle.GetProperty();
251 Если (!ensure(Property))
253   Возвращает false
256 Если (!ensure(Property->IsA<FStructProperty>()))
258   Возвращает false
261 Объявляет — TArray<uint8> ApiBuffer;
262 Объявляет — FMemoryWriter MemoryWriter(ApiBuffer);
263 Объявляет — FMemoryReader MemoryReader(ApiBuffer);
264 Объявляет — FCborWriter CborWriter(&MemoryWriter);
267 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1)
268 Вызывает CborWriter.WriteValue(Property->GetName())
271 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1)
272 Перебор — for (const TPair<FString, InValueType>& PropToValue : InPropNameToValues)
274   Вызывает AddPropertyToWriter(CborWriter, PropToValue.Key, PropToValue.Value)
277 Вызывает CborWriter.WriteContainerEnd()
280 Вызывает CborWriter.WriteContainerEnd()
282 Объявляет — FCborStructDeserializerBackend CborStructDeserializerBackend(MemoryReader);
284 Объявляет — FRCObjectReference ObjectRef;
285 Записывает в ObjectRef.Property значение Property
286 Записывает в ObjectRef.Access значение InPropertyHandle.ShouldGenerateTransaction() ? ERCAccess::WRITE_TRANSACTION_ACCESS : ERCAccess::WRITE_ACCESS
287 Записывает в ObjectRef.PropertyPathInfo значение RCFieldPathInfo
289 Объявляет — bool bSuccess = true;
290 Перебор — for (UObject* Object : RCProperty->GetBoundObjects())
292   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
294   Обновляет bSuccess операцией &= с IRemoteControlModule::Get().SetObjectProperties(ObjectRef, CborStructDeserializerBackend, ERCPayloadType::Cbor, ApiBuffer)
297 Возвращает bSuccess
```

<a id="sym-892401"></a>

## IRemoteControlPropertyHandle::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 301 · function

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandle::GetPropertyHandle(FName PresetName,FGuid PropertyId)
```

AST · строки 301–318

```
304 Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(PresetName);
305 Если (Preset == nullptr)
307   Возвращает nullptr
311 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(PropertyId).Pin();
312 Если (!RCProperty.IsValid())
314   Возвращает nullptr
317 Возвращает RCProperty->GetPropertyHandle()
```

<a id="sym-892402"></a>

## IRemoteControlPropertyHandle::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 320 · function

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandle::GetPropertyHandle(FName PresetName,FName PropertyLabel)
```

AST · строки 320–337

```
323 Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(PresetName);
324 Если (Preset == nullptr)
326   Возвращает nullptr
330 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(Preset->GetExposedEntityId(PropertyLabel)).Pin();
331 Если (!RCProperty.IsValid())
333   Возвращает nullptr
336 Возвращает RCProperty->GetPropertyHandle()
```

<a id="sym-892403"></a>

## FRemoteControlPropertyHandle::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 339 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetPropertyHandle(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty,const FString & InParentFieldPath,int32 InArrayIndex)
```

AST · строки 339–414

```
341 Объявляет — TSharedPtr<IRemoteControlPropertyHandle> PropertyHandle;
343 Если (FRemoteControlPropertyHandleArray::Supports(InProperty, InArrayIndex))
345   Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleArray>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
347 Иначе
347   Если (FRemoteControlPropertyHandleInt::Supports(InProperty))
349     Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleInt>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
351   Иначе
351     Если (FRemoteControlPropertyHandleFloat::Supports(InProperty))
353       Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleFloat>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
355     Иначе
355       Если (FRemoteControlPropertyHandleDouble::Supports(InProperty))
357         Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleDouble>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
359       Иначе
359         Если (FRemoteControlPropertyHandleBool::Supports(InProperty))
361           Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleBool>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
363         Иначе
363           Если (FRemoteControlPropertyHandleByte::Supports(InProperty))
365             Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleByte>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
367           Иначе
367             Если (FRemoteControlPropertyHandleString::Supports(InProperty))
369               Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleString>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
371             Иначе
371               Если (FRemoteControlPropertyHandleName::Supports(InProperty))
373                 Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleName>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
375               Иначе
375                 Если (FRemoteControlPropertyHandleText::Supports(InProperty))
377                   Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleText>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
379                 Иначе
379                   Если (FRemoteControlPropertyHandleVector::Supports(InProperty))
381                     Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleVector>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
383                   Иначе
383                     Если (FRemoteControlPropertyHandleRotator::Supports(InProperty))
385                       Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleRotator>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
387                     Иначе
387                       Если (FRemoteControlPropertyHandleColor::Supports(InProperty))
389                         Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleColor>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
391                       Иначе
391                         Если (FRemoteControlPropertyHandleLinearColor::Supports(InProperty))
393                           Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleLinearColor>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
395                         Иначе
395                           Если (FRemoteControlPropertyHandleSet::Supports(InProperty))
397                             Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleSet>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
399                           Иначе
399                             Если (FRemoteControlPropertyHandleMap::Supports(InProperty))
401                               Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleMap>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
403                             Иначе
403                               Если (FRemoteControlPropertyHandleObject::Supports(InProperty))
405                                 Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandleObject>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
407                               Иначе
410                                 Записывает в PropertyHandle значение MakeShared<FRemoteControlPropertyHandle>(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
413 Возвращает PropertyHandle
```

<a id="sym-892404"></a>

## FRemoteControlPropertyHandle::IsPropertyTypeOf

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 416 · function

```
bool FRemoteControlPropertyHandle::IsPropertyTypeOf(FFieldClass * ClassType) const
```

AST · строки 416–424

```
418 Если (const FProperty* Proeprty = GetProperty())
420   Возвращает Proeprty->IsA(ClassType)
423 Возвращает false
```

<a id="sym-892405"></a>

## FRemoteControlPropertyHandle::GetContainerAddress

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 426 · function

```
void * FRemoteControlPropertyHandle::GetContainerAddress(int32 OwnerIndex) const
```

AST · строки 426–435

```
428 Объявляет — TArray<void*> ContainerAddresses = GetContainerAddresses();
429 Если (ContainerAddresses.IsValidIndex(OwnerIndex))
431   Возвращает ContainerAddresses[OwnerIndex]
434 Возвращает nullptr
```

<a id="sym-892406"></a>

## FRemoteControlPropertyHandle::GetContainerAddresses

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 437 · function

```
TArray<void * > FRemoteControlPropertyHandle::GetContainerAddresses() const
```

AST · строки 437–459

```
439 Объявляет — TArray<void*> ContainerAddresses;
441 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = GetRCProperty();
442 Если (!ensure(RCProperty.IsValid()))
444   Возвращает ContainerAddresses
447 Объявляет — FRCFieldPathInfo RCFieldPathInfo(FieldPath);
448 Объявляет — TArray<UObject*> Objects = RCProperty->GetBoundObjects();
449 Вызывает ContainerAddresses.Reserve(Objects.Num())
451 Перебор — for (UObject* Owner : Objects)
453   Вызывает RCFieldPathInfo.Resolve(Owner)
455   Вызывает ContainerAddresses.Add(RCFieldPathInfo.GetResolvedData().ContainerAddress)
458 Возвращает ContainerAddresses
```

<a id="sym-892407"></a>

## IMPLEMENT_PROPERTY_ACCESSOR_STR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 466 · function

```
FString IMPLEMENT_PROPERTY_ACCESSOR_STR(FText)
```

Границы Ctags · строки 466–534

```
498 Объявляет — const FProperty* Property = GetProperty();
499 Объявляет — const FProperty* ParentProperty = GetParentProperty();
501 Если (!ensure(Property))
503   Возвращает nullptr
506 Если (ParentProperty)
508   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ParentProperty))
510     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, InContainerAddress);
511     Возвращает ArrayHelper.IsValidIndex(ArrayIndex) ? ArrayHelper.GetRawPtr(ArrayIndex) : nullptr
513   Иначе
513     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(ParentProperty))
515       Объявляет — FScriptSetHelper_InContainer SetHelper(SetProperty, InContainerAddress);
516       Если (!ensure(SetHelper.IsValidIndex(ArrayIndex)))
518         Возвращает nullptr
520       Возвращает SetHelper.GetElementPtr(ArrayIndex)
522     Иначе
522       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(ParentProperty))
524         Объявляет — FScriptMapHelper_InContainer MapHelper(MapProperty, InContainerAddress);
525         Если (!ensure(MapHelper.IsValidIndex(ArrayIndex)))
527           Возвращает nullptr
529         Возвращает MapHelper.GetValuePtr(ArrayIndex)
533 Возвращает Property->ContainerPtrToValuePtr<void>(InContainerAddress, ArrayIndex)
```

<a id="sym-892408"></a>

## FRemoteControlPropertyHandle::FRemoteControlPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 536 · function

```
FRemoteControlPropertyHandle::FRemoteControlPropertyHandle(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty,const FString & InParentFieldPath,int32 InArrayIndex)
```

AST · строки 536–582

```
537 Инициализирует — : RCPropertyPtr(InRCProperty) , PropertyPtr(InProperty) , ParentPropertyPtr(InParentProperty) , ParentFieldPath(InParentFieldPath) , ArrayIndex(InArrayIndex) , bGenerateTransaction(false)
545 Объявляет — FString ThisFieldPath = InProperty->GetName();
546 Если (InParentProperty == nullptr || InParentProperty->ArrayDim != 1)
548   Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InProperty->GetOwnerUObject()))
550     Записывает в FieldPath значение InRCProperty->FieldPathInfo.ToString()
552   Иначе
554     Записывает в FieldPath значение ThisFieldPath
557 Иначе
559   Объявляет — const FString& ParentFullPath = GetParentFieldPath();
560   Если (IsArrayLike(InParentProperty))
562     Записывает в FieldPath значение FString::Printf(TEXT("%s[%d]"), *ParentFullPath, InArrayIndex)
564   Иначе
564     Если (const FStructProperty* ParentStructProperty = CastField<FStructProperty>(InParentProperty))
566       Записывает в FieldPath значение FString::Printf(TEXT("%s.%s"), *ParentFullPath, *ThisFieldPath)
568     Иначе
570       Вызывает ensure(false)
574 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
576   Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
579     Вызывает Children.Add(GetPropertyHandle(InRCProperty, *It, InProperty, FieldPath, InArrayIndex))
```

<a id="sym-892409"></a>

## FRemoteControlPropertyHandle::GetChildHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 584 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetChildHandle(FName ChildName,bool bRecurse) const
```

AST · строки 584–607

```
587 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
589   Объявляет — const TSharedPtr<IRemoteControlPropertyHandle>& ChildNode = Children[ChildIndex];
591   Если (ChildNode->GetProperty() && ChildNode->GetProperty()->GetFName() == ChildName)
593     Возвращает ChildNode
595   Иначе
595     Если (bRecurse)
597       Объявляет — TSharedPtr<IRemoteControlPropertyHandle> PropertyHandle = ChildNode->GetChildHandle(ChildName, bRecurse);
599       Если (PropertyHandle.IsValid())
601         Возвращает PropertyHandle
606 Возвращает nullptr
```

<a id="sym-892410"></a>

## FRemoteControlPropertyHandle::GetChildHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 609 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetChildHandle(int32 Index) const
```

AST · строки 609–617

```
611 Если (Children.IsValidIndex(Index))
613   Возвращает Children[Index]
616 Возвращает nullptr
```

<a id="sym-892411"></a>

## FRemoteControlPropertyHandle::GetChildHandleByFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 619 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetChildHandleByFieldPath(const FString & InFieldPath)
```

AST · строки 619–696

```
621 Объявляет — FProperty* ExposedProperty = GetProperty();
622 Если (!ensure(ExposedProperty))
624   Возвращает nullptr
627 Объявляет — TSharedPtr<FRemoteControlProperty> RCProperty = GetRCProperty();
628 Если (!ensure(RCProperty))
630   Возвращает nullptr
634 Если (InFieldPath.IsEmpty() || FieldPath == *InFieldPath)
636   Возвращает nullptr
640 Объявляет — FRCFieldPathInfo FieldPathInfo(InFieldPath);
641 Объявляет — int32 SegmentsNum = FieldPathInfo.Segments.Num();
642 Если (!ensure(SegmentsNum > 0))
644   Возвращает nullptr
647 Объявляет — TArray<UObject*> Objects = RCProperty->GetBoundObjects();
648 Если (!Objects.Num() || !FieldPathInfo.Resolve(Objects[0]))
650   Возвращает nullptr
653 Объявляет — const FRCFieldPathSegment& Segment = FieldPathInfo.Segments[SegmentsNum - 1];
654 Объявляет — FProperty* SegmentProperty = Segment.ResolvedData.Field;
657 Если (IsArrayLike(SegmentProperty) && Segment.ArrayIndex != INDEX_NONE)
659   Объявляет — FString ParentPath = FieldPathInfo.ToString();
660   Объявляет — int32 OpenBracketIndex;
661   Если (!ensure(ParentPath.FindLastChar('[', OpenBracketIndex)))
663     Возвращает nullptr
665   Записывает в ParentPath значение ParentPath.Left(OpenBracketIndex)
667   Объявляет — FProperty* ChildProperty = GetContainerInnerProperty(SegmentProperty);
668   Если (!ensure(ChildProperty))
670     Возвращает nullptr
673   Возвращает FRemoteControlPropertyHandle::GetPropertyHandle(RCProperty, ChildProperty, SegmentProperty, ParentPath, Segment.ArrayIndex)
676 Иначе
678   Если (!ensure(SegmentsNum > 1))
680     Возвращает nullptr
683   Объявляет — const FRCFieldPathSegment& ParentSegment = FieldPathInfo.Segments[SegmentsNum - 2];
685   Объявляет — const FString ParentPath = FieldPathInfo.ToString(SegmentsNum - 1).LeftChop(1);
687   Если (FProperty* ParentProperty = IsArrayLike(ParentSegment.ResolvedData.Field) ? CastField<FStructProperty>(GetContainerInnerProperty(ParentSegment.ResolvedData.Field)) : CastField<FStructProperty>(ParentSegment.ResolvedData.Field))
691     Возвращает FRemoteControlPropertyHandle::GetPropertyHandle(RCProperty, SegmentProperty, ParentProperty, ParentPath, SegmentProperty->ArrayDim != 1 ? -1 : 0)
695 Возвращает nullptr
```

<a id="sym-892412"></a>

## FRemoteControlPropertyHandle::GetRCProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 698 · function

```
TSharedPtr<FRemoteControlProperty> FRemoteControlPropertyHandle::GetRCProperty() const
```

Возвращает результат RCPropertyPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает RCPropertyPtr.Pin()
```

<a id="sym-892413"></a>

## IMPLEMENT_PROPERTY_VALUE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 709 · function

```
FRemoteControlPropertyHandleInt IMPLEMENT_PROPERTY_VALUE(FRemoteControlPropertyHandleFloat)
```

Границы Ctags · строки 709–738

```
725 Если (InProperty == nullptr)
727   Возвращает false
730 Возвращает InProperty->IsA<FInt8Property>() || InProperty->IsA<FInt16Property>() || InProperty->IsA<FIntProperty>() || InProperty->IsA<FInt64Property>() || InProperty->IsA<FUInt16Property>() || InProperty->IsA<FUInt32Property>() || InProperty->IsA<FUInt64Property>()
```

<a id="sym-892414"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 740 · function

```
bool FRemoteControlPropertyHandleInt::GetValue(int8 & OutValue) const
```

AST · строки 740–743

```
742 Возвращает GetPropertyValue<FInt8Property>(*this, OutValue)
```

<a id="sym-892415"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 745 · function

```
bool FRemoteControlPropertyHandleInt::SetValue(int8 InValue)
```

AST · строки 745–748

```
747 Возвращает SetPropertyValue(*this, (int64)InValue)
```

<a id="sym-892416"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 750 · function

```
bool FRemoteControlPropertyHandleInt::GetValue(int16 & OutValue) const
```

AST · строки 750–753

```
752 Возвращает GetPropertyValue<FInt16Property>(*this, OutValue)
```

<a id="sym-892417"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 755 · function

```
bool FRemoteControlPropertyHandleInt::SetValue(int16 InValue)
```

AST · строки 755–758

```
757 Возвращает SetPropertyValue(*this, (int64)InValue)
```

<a id="sym-892418"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 760 · function

```
bool FRemoteControlPropertyHandleInt::GetValue(int32 & OutValue) const
```

AST · строки 760–763

```
762 Возвращает GetPropertyValue<FIntProperty>(*this, OutValue)
```

<a id="sym-892419"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 765 · function

```
bool FRemoteControlPropertyHandleInt::SetValue(int32 InValue)
```

AST · строки 765–768

```
767 Возвращает SetPropertyValue(*this, (int64)InValue)
```

<a id="sym-892420"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 770 · function

```
bool FRemoteControlPropertyHandleInt::GetValue(int64 & OutValue) const
```

AST · строки 770–773

```
772 Возвращает GetPropertyValue<FInt64Property>(*this, OutValue)
```

<a id="sym-892421"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 775 · function

```
bool FRemoteControlPropertyHandleInt::SetValue(int64 InValue)
```

AST · строки 775–778

```
777 Возвращает SetPropertyValue(*this, (int64)InValue)
```

<a id="sym-892422"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 780 · function

```
bool FRemoteControlPropertyHandleInt::GetValue(uint16 & OutValue) const
```

AST · строки 780–783

```
782 Возвращает GetPropertyValue<FUInt16Property>(*this, OutValue)
```

<a id="sym-892423"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 785 · function

```
bool FRemoteControlPropertyHandleInt::SetValue(uint16 InValue)
```

AST · строки 785–788

```
787 Возвращает SetPropertyValue(*this, (int64)InValue)
```

<a id="sym-892424"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 790 · function

```
bool FRemoteControlPropertyHandleInt::GetValue(uint32 & OutValue) const
```

AST · строки 790–793

```
792 Возвращает GetPropertyValue<FUInt32Property>(*this, OutValue)
```

<a id="sym-892425"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 795 · function

```
bool FRemoteControlPropertyHandleInt::SetValue(uint32 InValue)
```

AST · строки 795–798

```
797 Возвращает SetPropertyValue(*this, (int64)InValue)
```

<a id="sym-892426"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 800 · function

```
bool FRemoteControlPropertyHandleInt::GetValue(uint64 & OutValue) const
```

AST · строки 800–803

```
802 Возвращает GetPropertyValue<FUInt64Property>(*this, OutValue)
```

<a id="sym-892427"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 805 · function

```
bool FRemoteControlPropertyHandleInt::SetValue(uint64 InValue)
```

AST · строки 805–808

```
807 Возвращает SetPropertyValue(*this, (int64)InValue)
```

<a id="sym-892428"></a>

## FRemoteControlPropertyHandleArray::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 810 · function

```
bool FRemoteControlPropertyHandleArray::Supports(const FProperty * InProperty,int32 InArrayIndex)
```

AST · строки 810–819

```
812 Если (InProperty == nullptr)
814   Возвращает false
818 Возвращает ((InProperty && InProperty->ArrayDim != 1 && InArrayIndex == -1) || CastField<const FArrayProperty>(InProperty))
```

<a id="sym-892429"></a>

## FRemoteControlPropertyHandleArray::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 821 · function

```
int32 FRemoteControlPropertyHandleArray::GetNumElements() const
```

AST · строки 821–848

```
823 Объявляет — const FProperty* Property = GetProperty();
824 Если (!ensure(Property))
826   Возвращает 0
829 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
832   Объявляет — TArray<void*> ContainerAddresses = GetContainerAddresses();
833   Если (!ensure(ContainerAddresses.Num() == 1))
835     Возвращает 0
838   Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, ContainerAddresses[0]);
839   Возвращает ArrayHelper.Num()
841 Иначе
841   Если (Property->ArrayDim != 1)
843     Возвращает Property->ArrayDim
846 Вызывает ensure(false)
847 Возвращает 0
```

<a id="sym-892430"></a>

## FRemoteControlPropertyHandleArray::AsArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 850 · function

```
TSharedPtr<IRemoteControlPropertyHandleArray> FRemoteControlPropertyHandleArray::AsArray()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает SharedThis(this)
```

<a id="sym-892431"></a>

## FRemoteControlPropertyHandleArray::GetElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 855 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandleArray::GetElement(int32 Index)
```

AST · строки 855–894

```
857 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = GetRCProperty();
858 Если (!ensure(RCProperty.IsValid()))
860   Возвращает nullptr
863 Объявляет — FProperty* Property = GetProperty();
864 Если (!ensure(Property))
866   Возвращает nullptr
869 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
872   Объявляет — TArray<void*> ContainerAddresses = GetContainerAddresses();
873   Если (!ensure(ContainerAddresses.Num() == 1))
875     Возвращает nullptr
878   Объявляет — const FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, ContainerAddresses[0]);
879   Если (ArrayHelper.IsValidIndex(Index))
881     Возвращает GetPropertyHandle(RCProperty, ArrayProperty->Inner, Property, FieldPath, Index)
885 Иначе
885   Если (Property->ArrayDim != 1)
887     Если (Index <= Property->ArrayDim && Index >= 0)
889       Возвращает GetPropertyHandle(RCProperty, Property, Property, FieldPath, Index)
893 Возвращает nullptr
```

<a id="sym-892432"></a>

## FRemoteControlPropertyHandleSet::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 896 · function

```
bool FRemoteControlPropertyHandleSet::Supports(const FProperty * InProperty)
```

AST · строки 896–899

```
898 Возвращает CastField<const FSetProperty>(InProperty) != nullptr
```

<a id="sym-892433"></a>

## FRemoteControlPropertyHandleSet::AsSet

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 901 · function

```
TSharedPtr<IRemoteControlPropertyHandleSet> FRemoteControlPropertyHandleSet::AsSet()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает SharedThis(this)
```

<a id="sym-892434"></a>

## FRemoteControlPropertyHandleSet::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 906 · function

```
int32 FRemoteControlPropertyHandleSet::GetNumElements()
```

AST · строки 906–930

```
909 Объявляет — TArray<void*> ContainerAddresses = GetContainerAddresses();
910 Если (!ensure(ContainerAddresses.Num() == 1))
912   Возвращает 0
915 Объявляет — FProperty* Property = GetProperty();
916 Если (!ensure(Property))
918   Возвращает 0
921 Объявляет — const FSetProperty* SetProperty = CastField<FSetProperty>(Property);
922 Если (!ensure(SetProperty))
924   Возвращает 0
927 Объявляет — FScriptSetHelper_InContainer SetHelper(SetProperty, ContainerAddresses[0]);
929 Возвращает SetHelper.Num()
```

<a id="sym-892435"></a>

## FRemoteControlPropertyHandleSet::FindElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 932 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandleSet::FindElement(const void * ElementToFind)
```

AST · строки 932–967

```
935 Объявляет — TArray<void*> ContainerAddresses = GetContainerAddresses();
936 Если (!ensure(ContainerAddresses.Num() == 1))
938   Возвращает nullptr
941 Объявляет — FProperty* Property = GetProperty();
942 Если (!ensure(Property))
944   Возвращает nullptr
948 Объявляет — const FSetProperty* SetProperty = CastField<FSetProperty>(Property);
949 Если (!ensure(SetProperty))
951   Возвращает nullptr
953 Объявляет — const FScriptSetHelper_InContainer SetHelper(SetProperty, ContainerAddresses[0]);
954 Объявляет — int32 ElementIndex = SetHelper.FindElementIndex(ElementToFind);
955 Если (SetHelper.IsValidIndex(ElementIndex))
957   Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = GetRCProperty();
958   Если (!ensure(RCProperty.IsValid()))
960     Возвращает nullptr
963   Возвращает GetPropertyHandle(RCProperty, SetProperty->ElementProp, Property, FieldPath, ElementIndex)
966 Возвращает nullptr
```

<a id="sym-892436"></a>

## FRemoteControlPropertyHandleMap::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 969 · function

```
bool FRemoteControlPropertyHandleMap::Supports(const FProperty * InProperty)
```

AST · строки 969–972

```
971 Возвращает CastField<const FMapProperty>(InProperty) != nullptr
```

<a id="sym-892437"></a>

## FRemoteControlPropertyHandleMap::AsMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 974 · function

```
TSharedPtr<IRemoteControlPropertyHandleMap> FRemoteControlPropertyHandleMap::AsMap()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает SharedThis(this)
```

<a id="sym-892438"></a>

## FRemoteControlPropertyHandleMap::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 979 · function

```
int32 FRemoteControlPropertyHandleMap::GetNumElements()
```

AST · строки 979–1002

```
982 Объявляет — TArray<void*> ContainerAddresses = GetContainerAddresses();
983 Если (!ensure(ContainerAddresses.Num() == 1))
985   Возвращает 0
988 Объявляет — FProperty* Property = GetProperty();
989 Если (!ensure(Property))
991   Возвращает 0
994 Объявляет — const FMapProperty* MapProperty = CastField<FMapProperty>(Property);
995 Если (!ensure(MapProperty))
997   Возвращает 0
1000 Объявляет — FScriptMapHelper_InContainer MapHelper(MapProperty, ContainerAddresses[0]);
1001 Возвращает MapHelper.Num()
```

<a id="sym-892439"></a>

## FRemoteControlPropertyHandleMap::Find

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1004 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandleMap::Find(const void * KeyPtr)
```

AST · строки 1004–1039

```
1007 Объявляет — TArray<void*> ContainerAddresses = GetContainerAddresses();
1008 Если (!ensure(ContainerAddresses.Num() == 1))
1010   Возвращает nullptr
1013 Объявляет — FProperty* Property = GetProperty();
1014 Если (!ensure(Property))
1016   Возвращает nullptr
1019 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = GetRCProperty();
1020 Если (!ensure(RCProperty.IsValid()))
1022   Возвращает nullptr
1025 Объявляет — const FMapProperty* MapProperty = CastField<FMapProperty>(Property);
1026 Если (!ensure(MapProperty))
1028   Возвращает nullptr
1031 Объявляет — FScriptMapHelper_InContainer MapHelper(MapProperty, ContainerAddresses[0]);
1032 Объявляет — int32 ElementIndex = MapHelper.FindMapIndexWithKey(KeyPtr);
1033 Если (MapHelper.IsValidIndex(ElementIndex))
1035   Возвращает GetPropertyHandle(RCProperty, MapProperty->ValueProp, Property, FieldPath, ElementIndex)
1038 Возвращает nullptr
```

<a id="sym-892440"></a>

## FRemoteControlPropertyHandleString::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1041 · function

```
bool FRemoteControlPropertyHandleString::Supports(const FProperty * InProperty)
```

AST · строки 1041–1049

```
1043 Если (InProperty == nullptr)
1045   Возвращает false
1048 Возвращает InProperty->IsA(FStrProperty::StaticClass())
```

<a id="sym-892441"></a>

## FRemoteControlPropertyHandleString::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1051 · function

```
bool FRemoteControlPropertyHandleString::GetValue(FString & OutValue) const
```

AST · строки 1051–1054

```
1053 Возвращает GetPropertyValue<FStrProperty>(*this, OutValue)
```

<a id="sym-892442"></a>

## FRemoteControlPropertyHandleString::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1056 · function

```
bool FRemoteControlPropertyHandleString::SetValue(const FString & InValue)
```

Возвращает результат SetPropertyValue с аргументами *this, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1056–1059

```
1058 Возвращает SetPropertyValue(*this, InValue)
```

<a id="sym-892443"></a>

## FRemoteControlPropertyHandleString::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1061 · function

```
bool FRemoteControlPropertyHandleString::SetValue(const TCHAR * InValue)
```

AST · строки 1061–1064

```
1063 Возвращает SetPropertyValue(*this, FString(InValue))
```

<a id="sym-892444"></a>

## FRemoteControlPropertyHandleString::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1066 · function

```
bool FRemoteControlPropertyHandleString::GetValue(FName & OutValue) const
```

AST · строки 1066–1077

```
1068 Объявляет — FString OutString;
1070 Если (GetPropertyValue<FStrProperty>(*this, OutString))
1072   Записывает в OutValue значение *OutString
1073   Возвращает true
1076 Возвращает false
```

<a id="sym-892445"></a>

## FRemoteControlPropertyHandleString::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1079 · function

```
bool FRemoteControlPropertyHandleString::SetValue(const FName & InValue)
```

AST · строки 1079–1082

```
1081 Возвращает SetPropertyValue(*this, InValue.ToString())
```

<a id="sym-892446"></a>

## FRemoteControlPropertyHandleName::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1084 · function

```
bool FRemoteControlPropertyHandleName::Supports(const FProperty * InProperty)
```

AST · строки 1084–1092

```
1086 Если (InProperty == nullptr)
1088   Возвращает false
1091 Возвращает InProperty->IsA(FNameProperty::StaticClass()) && InProperty->GetFName() != NAME_InitialState
```

<a id="sym-892447"></a>

## FRemoteControlPropertyHandleName::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1094 · function

```
bool FRemoteControlPropertyHandleName::GetValue(FString & OutValue) const
```

AST · строки 1094–1105

```
1096 Объявляет — FName OutName;
1098 Если (GetPropertyValue<FNameProperty>(*this, OutName))
1100   Записывает в OutValue значение OutName.ToString()
1101   Возвращает true
1104 Возвращает false
```

<a id="sym-892448"></a>

## FRemoteControlPropertyHandleName::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1107 · function

```
bool FRemoteControlPropertyHandleName::SetValue(const FString & InValue)
```

Возвращает результат SetPropertyValue с аргументами *this, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1110

```
1109 Возвращает SetPropertyValue(*this, InValue)
```

<a id="sym-892449"></a>

## FRemoteControlPropertyHandleName::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1112 · function

```
bool FRemoteControlPropertyHandleName::SetValue(const TCHAR * InValue)
```

AST · строки 1112–1115

```
1114 Возвращает SetPropertyValue(*this, FString(InValue))
```

<a id="sym-892450"></a>

## FRemoteControlPropertyHandleName::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1117 · function

```
bool FRemoteControlPropertyHandleName::GetValue(FName & OutValue) const
```

AST · строки 1117–1120

```
1119 Возвращает GetPropertyValue<FNameProperty>(*this, OutValue)
```

<a id="sym-892451"></a>

## FRemoteControlPropertyHandleName::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1122 · function

```
bool FRemoteControlPropertyHandleName::SetValue(const FName & InValue)
```

AST · строки 1122–1125

```
1124 Возвращает SetPropertyValue(*this, InValue.ToString())
```

<a id="sym-892452"></a>

## FRemoteControlPropertyHandleFloat::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1127 · function

```
bool FRemoteControlPropertyHandleFloat::Supports(const FProperty * InProperty)
```

AST · строки 1127–1135

```
1129 Если (InProperty == nullptr)
1131   Возвращает false
1134 Возвращает InProperty->IsA(FFloatProperty::StaticClass())
```

<a id="sym-892453"></a>

## FRemoteControlPropertyHandleFloat::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1137 · function

```
bool FRemoteControlPropertyHandleFloat::GetValue(float & OutValue) const
```

AST · строки 1137–1140

```
1139 Возвращает GetPropertyValue<FFloatProperty>(*this, OutValue)
```

<a id="sym-892454"></a>

## FRemoteControlPropertyHandleFloat::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1142 · function

```
bool FRemoteControlPropertyHandleFloat::SetValue(float InValue)
```

Возвращает результат SetPropertyValue с аргументами *this, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1142–1145

```
1144 Возвращает SetPropertyValue(*this, InValue)
```

<a id="sym-892455"></a>

## FRemoteControlPropertyHandleDouble::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1147 · function

```
bool FRemoteControlPropertyHandleDouble::Supports(const FProperty * InProperty)
```

AST · строки 1147–1155

```
1149 Если (InProperty == nullptr)
1151   Возвращает false
1154 Возвращает InProperty->IsA(FDoubleProperty::StaticClass())
```

<a id="sym-892456"></a>

## FRemoteControlPropertyHandleDouble::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1157 · function

```
bool FRemoteControlPropertyHandleDouble::GetValue(double & OutValue) const
```

AST · строки 1157–1160

```
1159 Возвращает GetPropertyValue<FDoubleProperty>(*this, OutValue)
```

<a id="sym-892457"></a>

## FRemoteControlPropertyHandleDouble::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1162 · function

```
bool FRemoteControlPropertyHandleDouble::SetValue(double InValue)
```

Возвращает результат SetPropertyValue с аргументами *this, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1162–1165

```
1164 Возвращает SetPropertyValue(*this, InValue)
```

<a id="sym-892458"></a>

## FRemoteControlPropertyHandleBool::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1167 · function

```
bool FRemoteControlPropertyHandleBool::Supports(const FProperty * InProperty)
```

AST · строки 1167–1175

```
1169 Если (InProperty == nullptr)
1171   Возвращает false
1174 Возвращает InProperty->IsA(FBoolProperty::StaticClass())
```

<a id="sym-892459"></a>

## FRemoteControlPropertyHandleBool::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1177 · function

```
bool FRemoteControlPropertyHandleBool::GetValue(bool & OutValue) const
```

AST · строки 1177–1180

```
1179 Возвращает GetPropertyValue<FBoolProperty>(*this, OutValue)
```

<a id="sym-892460"></a>

## FRemoteControlPropertyHandleBool::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1182 · function

```
bool FRemoteControlPropertyHandleBool::SetValue(bool InValue)
```

Возвращает результат SetPropertyValue с аргументами *this, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает SetPropertyValue(*this, InValue)
```

<a id="sym-892461"></a>

## FRemoteControlPropertyHandleByte::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1187 · function

```
bool FRemoteControlPropertyHandleByte::Supports(const FProperty * InProperty)
```

AST · строки 1187–1195

```
1189 Если (InProperty == nullptr)
1191   Возвращает false
1194 Возвращает InProperty->IsA<FByteProperty>() || InProperty->IsA<FEnumProperty>()
```

<a id="sym-892462"></a>

## FRemoteControlPropertyHandleByte::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1197 · function

```
bool FRemoteControlPropertyHandleByte::GetValue(uint8 & OutValue) const
```

AST · строки 1197–1235

```
1199 Объявляет — FProperty* Property = GetProperty();
1200 Если (!ensure(Property))
1202   Возвращает false
1205 Если (Property->IsA<FByteProperty>())
1207   Возвращает GetPropertyValue<FByteProperty>(*this, OutValue)
1209 Иначе
1209   Если (Property->IsA<FEnumProperty>())
1211     Объявляет — void* FirstContainerAddress = GetContainerAddress();
1212     Если (!ensure(FirstContainerAddress))
1214       Возвращает false
1217     Объявляет — void* ValueData = GetValuePtr(FirstContainerAddress);
1218     Если (!ensure(ValueData))
1220       Возвращает false
1223     Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
1224     Если (!ensure(EnumProperty))
1226       Возвращает false
1229     Записывает в OutValue значение EnumProperty->GetUnderlyingProperty()->GetUnsignedIntPropertyValue(ValueData)
1231     Возвращает true
1234 Возвращает false
```

<a id="sym-892463"></a>

## FRemoteControlPropertyHandleByte::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1237 · function

```
bool FRemoteControlPropertyHandleByte::SetValue(uint8 InValue)
```

AST · строки 1237–1262

```
1239 Объявляет — FProperty* Property = GetProperty();
1240 Если (!ensure(Property))
1242   Возвращает false
1245 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
1247   Возвращает SetPropertyValue(*this, EnumProperty->GetEnum()->GetNameStringByValue(int64(InValue)))
1249 Иначе
1249   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
1251     Если (ByteProperty->IsEnum())
1253       Возвращает SetPropertyValue(*this, ByteProperty->Enum->GetNameStringByValue(int64(InValue)))
1255     Иначе
1257       Возвращает SetPropertyValue(*this, (int64)InValue)
1261 Возвращает false
```

<a id="sym-892464"></a>

## FRemoteControlPropertyHandleText::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1264 · function

```
bool FRemoteControlPropertyHandleText::Supports(const FProperty * InProperty)
```

AST · строки 1264–1273

```
1266 Если (InProperty == nullptr)
1268   Возвращает false
1272 Возвращает InProperty->IsA(FTextProperty::StaticClass())
```

<a id="sym-892465"></a>

## FRemoteControlPropertyHandleText::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1275 · function

```
bool FRemoteControlPropertyHandleText::GetValue(FText & OutValue) const
```

AST · строки 1275–1278

```
1277 Возвращает GetPropertyValue<FTextProperty>(*this, OutValue)
```

<a id="sym-892466"></a>

## FRemoteControlPropertyHandleText::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1280 · function

```
bool FRemoteControlPropertyHandleText::SetValue(const FText & InValue)
```

AST · строки 1280–1286

```
1282 Объявляет — FString TextValueString;
1283 Вызывает FTextStringHelper::WriteToBuffer(TextValueString, InValue)
1284 Вызывает SetPropertyValue(*this, TextValueString)
1285 Возвращает true
```

<a id="sym-892467"></a>

## FRemoteControlPropertyHandleText::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1288 · function

```
bool FRemoteControlPropertyHandleText::SetValue(const FString & InValue)
```

AST · строки 1288–1292

```
1290 Вызывает SetPropertyValue(*this, InValue)
1291 Возвращает true
```

<a id="sym-892468"></a>

## FRemoteControlPropertyHandleText::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1294 · function

```
bool FRemoteControlPropertyHandleText::SetValue(const TCHAR * InValue)
```

AST · строки 1294–1298

```
1296 Вызывает SetPropertyValue(*this, FString(InValue))
1297 Возвращает true
```

<a id="sym-892469"></a>

## FRemoteControlPropertyHandleVector::FRemoteControlPropertyHandleVector

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1300 · function

```
FRemoteControlPropertyHandleVector::FRemoteControlPropertyHandleVector(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty,const FString & InParentFieldPath,int32 InArrayIndex)
```

AST · строки 1300–1321

```
1301 Инициализирует — : FRemoteControlPropertyHandle(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
1303 Объявляет — int32 NumChildren = GetNumChildren();
1305 Объявляет — const bool bRecurse = false;
1307 Вызывает VectorComponents.Add(GetChildHandle("X", bRecurse))
1309 Вызывает VectorComponents.Add(GetChildHandle("Y", bRecurse))
1311 Если (NumChildren > 2)
1314   Вызывает VectorComponents.Add(GetChildHandle("Z", bRecurse))
1316 Если (NumChildren > 3)
1319   Вызывает VectorComponents.Add(GetChildHandle("W", bRecurse))
```

<a id="sym-892470"></a>

## FRemoteControlPropertyHandleVector::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1323 · function

```
bool FRemoteControlPropertyHandleVector::Supports(const FProperty * InProperty)
```

AST · строки 1323–1344

```
1325 Если (InProperty == nullptr)
1327   Возвращает false
1330 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(InProperty);
1332 Объявляет — bool bSupported = false;
1333 Если (StructProp && StructProp->Struct)
1335   Объявляет — FName StructName = StructProp->Struct->GetFName();
1337   Записывает в bSupported значение StructName == NAME_Vector || StructName == NAME_Vector2D || StructName == NAME_Vector4 || StructName == NAME_Quat
1343 Возвращает bSupported
```

<a id="sym-892471"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1346 · function

```
bool FRemoteControlPropertyHandleVector::GetValue(FVector & OutValue) const
```

AST · строки 1346–1367

```
1348 Если (!ensure(VectorComponents.Num() != 3 || AreComponentsValid()))
1350   Возвращает false
1354 Объявляет — bool ResX = VectorComponents[0].Pin()->GetValue(OutValue.X);
1355 Объявляет — bool ResY = VectorComponents[1].Pin()->GetValue(OutValue.Y);
1356 Объявляет — bool ResZ = VectorComponents[2].Pin()->GetValue(OutValue.Z);
1358 Если (ResX == false || ResY == false || ResZ == false)
1361   Возвращает false
1363 Иначе
1365   Возвращает true
```

<a id="sym-892472"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1369 · function

```
bool FRemoteControlPropertyHandleVector::SetValue(FVector InValue)
```

AST · строки 1369–1387

```
1371 Если (!ensure(VectorComponents.Num() != 3 || AreComponentsValid()))
1373   Возвращает false
1377 Объявляет — bool ResX = VectorComponents[0].Pin()->SetValue(InValue.X);
1378 Объявляет — bool ResY = VectorComponents[1].Pin()->SetValue(InValue.Y);
1379 Объявляет — bool ResZ = VectorComponents[2].Pin()->SetValue(InValue.Z);
1381 Если (ResX == false || ResY == false || ResZ == false)
1383   Возвращает false
1386 Возвращает true
```

<a id="sym-892473"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1389 · function

```
bool FRemoteControlPropertyHandleVector::GetValue(FVector2D & OutValue) const
```

AST · строки 1389–1409

```
1391 Если (!ensure(VectorComponents.Num() != 2 || AreComponentsValid()))
1393   Возвращает false
1397 Объявляет — bool ResX = VectorComponents[0].Pin()->GetValue(OutValue.X);
1398 Объявляет — bool ResY = VectorComponents[1].Pin()->GetValue(OutValue.Y);
1400 Если (ResX == false || ResY == false)
1403   Возвращает false
1405 Иначе
1407   Возвращает true
```

<a id="sym-892474"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1411 · function

```
bool FRemoteControlPropertyHandleVector::SetValue(FVector2D InValue)
```

AST · строки 1411–1428

```
1413 Если (!ensure(VectorComponents.Num() != 2 || AreComponentsValid()))
1415   Возвращает false
1419 Объявляет — bool ResX = VectorComponents[0].Pin()->SetValue(InValue.X);
1420 Объявляет — bool ResY = VectorComponents[1].Pin()->SetValue(InValue.Y);
1422 Если (ResX == false || ResY == false)
1424   Возвращает false
1427 Возвращает true
```

<a id="sym-892475"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1430 · function

```
bool FRemoteControlPropertyHandleVector::GetValue(FVector4 & OutValue) const
```

AST · строки 1430–1452

```
1432 Если (!ensure(VectorComponents.Num() != 4 || AreComponentsValid()))
1434   Возвращает false
1438 Объявляет — bool ResX = VectorComponents[0].Pin()->GetValue(OutValue.X);
1439 Объявляет — bool ResY = VectorComponents[1].Pin()->GetValue(OutValue.Y);
1440 Объявляет — bool ResZ = VectorComponents[2].Pin()->GetValue(OutValue.Z);
1441 Объявляет — bool ResW = VectorComponents[3].Pin()->GetValue(OutValue.W);
1443 Если (ResX == false || ResY == false || ResZ == false || ResW == false)
1446   Возвращает false
1448 Иначе
1450   Возвращает true
```

<a id="sym-892476"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1454 · function

```
bool FRemoteControlPropertyHandleVector::SetValue(FVector4 InValue)
```

AST · строки 1454–1473

```
1456 Если (!ensure(VectorComponents.Num() != 4 || AreComponentsValid()))
1458   Возвращает false
1462 Объявляет — bool ResX = VectorComponents[0].Pin()->SetValue(InValue.X);
1463 Объявляет — bool ResY = VectorComponents[1].Pin()->SetValue(InValue.Y);
1464 Объявляет — bool ResZ = VectorComponents[2].Pin()->SetValue(InValue.Z);
1465 Объявляет — bool ResW = VectorComponents[3].Pin()->SetValue(InValue.W);
1467 Если (ResX == false || ResY == false || ResZ == false || ResW == false)
1469   Возвращает false
1472 Возвращает true
```

<a id="sym-892477"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1475 · function

```
bool FRemoteControlPropertyHandleVector::GetValue(FQuat & OutValue) const
```

AST · строки 1475–1488

```
1477 Объявляет — FVector4 VectorProxy;
1478 Объявляет — bool Res = GetValue(VectorProxy);
1479 Если (Res == true)
1481   Записывает в OutValue.X значение VectorProxy.X
1482   Записывает в OutValue.Y значение VectorProxy.Y
1483   Записывает в OutValue.Z значение VectorProxy.Z
1484   Записывает в OutValue.W значение VectorProxy.W
1487 Возвращает Res
```

<a id="sym-892478"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1490 · function

```
bool FRemoteControlPropertyHandleVector::SetValue(FQuat InValue)
```

AST · строки 1490–1499

```
1492 Объявляет — FVector4 VectorProxy;
1493 Записывает в VectorProxy.X значение InValue.X
1494 Записывает в VectorProxy.Y значение InValue.Y
1495 Записывает в VectorProxy.Z значение InValue.Z
1496 Записывает в VectorProxy.W значение InValue.W
1498 Возвращает SetValue(VectorProxy)
```

<a id="sym-892479"></a>

## FRemoteControlPropertyHandleVector::SetX

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1501 · function

```
bool FRemoteControlPropertyHandleVector::SetX(float InValue)
```

AST · строки 1501–1509

```
1503 Если (ensure(VectorComponents.IsValidIndex(0) && VectorComponents[0].Pin().IsValid()))
1505   Возвращает VectorComponents[0].Pin()->SetValue(InValue)
1508 Возвращает false
```

<a id="sym-892480"></a>

## FRemoteControlPropertyHandleVector::SetY

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1511 · function

```
bool FRemoteControlPropertyHandleVector::SetY(float InValue)
```

AST · строки 1511–1519

```
1513 Если (ensure(VectorComponents.IsValidIndex(1) && VectorComponents[1].Pin().IsValid()))
1515   Возвращает VectorComponents[1].Pin()->SetValue(InValue)
1518 Возвращает false
```

<a id="sym-892481"></a>

## FRemoteControlPropertyHandleVector::SetZ

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1521 · function

```
bool FRemoteControlPropertyHandleVector::SetZ(float InValue)
```

AST · строки 1521–1529

```
1523 Если (ensure(VectorComponents.IsValidIndex(2) && VectorComponents[2].Pin().IsValid()))
1525   Возвращает VectorComponents[2].Pin()->SetValue(InValue)
1528 Возвращает false
```

<a id="sym-892482"></a>

## FRemoteControlPropertyHandleVector::SetW

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1531 · function

```
bool FRemoteControlPropertyHandleVector::SetW(float InValue)
```

AST · строки 1531–1539

```
1533 Если (ensure(VectorComponents.IsValidIndex(3) && VectorComponents[3].Pin().IsValid()))
1535   Возвращает VectorComponents[3].Pin()->SetValue(InValue)
1538 Возвращает false
```

<a id="sym-892483"></a>

## FRemoteControlPropertyHandleVector::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1541 · function

```
bool FRemoteControlPropertyHandleVector::AreComponentsValid() const
```

AST · строки 1541–1552

```
1543 Перебор — for (TWeakPtr<IRemoteControlPropertyHandle> VectorComponentPtr : VectorComponents)
1545   Если (!VectorComponentPtr.Pin().IsValid())
1547     Возвращает false
1551 Возвращает true
```

<a id="sym-892484"></a>

## FRemoteControlPropertyHandleRotator::FRemoteControlPropertyHandleRotator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1554 · function

```
FRemoteControlPropertyHandleRotator::FRemoteControlPropertyHandleRotator(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty,const FString & InParentFieldPath,int32 InArrayIndex)
```

AST · строки 1554–1562

```
1555 Инициализирует — : FRemoteControlPropertyHandle(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
1557 Объявляет — const bool bRecurse = false;
1559 Записывает в RollValue значение GetChildHandle("Roll", bRecurse)
1560 Записывает в PitchValue значение GetChildHandle("Pitch", bRecurse)
1561 Записывает в YawValue значение GetChildHandle("Yaw", bRecurse)
```

<a id="sym-892485"></a>

## FRemoteControlPropertyHandleRotator::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1564 · function

```
bool FRemoteControlPropertyHandleRotator::Supports(const FProperty * InProperty)
```

AST · строки 1564–1573

```
1566 Если (InProperty == nullptr)
1568   Возвращает false
1571 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(InProperty);
1572 Возвращает StructProp && StructProp->Struct->GetFName() == NAME_Rotator
```

<a id="sym-892486"></a>

## FRemoteControlPropertyHandleRotator::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1575 · function

```
bool FRemoteControlPropertyHandleRotator::GetValue(FRotator & OutValue) const
```

AST · строки 1575–1593

```
1577 Если (!ensure(AreComponentsValid()))
1579   Возвращает false
1583 Объявляет — bool ResR = RollValue.Pin()->GetValue(OutValue.Roll);
1584 Объявляет — bool ResP = PitchValue.Pin()->GetValue(OutValue.Pitch);
1585 Объявляет — bool ResY = YawValue.Pin()->GetValue(OutValue.Yaw);
1587 Если (ResR == false || ResP == false || ResY == false)
1589   Возвращает false
1592 Возвращает true
```

<a id="sym-892487"></a>

## FRemoteControlPropertyHandleRotator::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1595 · function

```
bool FRemoteControlPropertyHandleRotator::SetValue(FRotator InValue)
```

AST · строки 1595–1622

```
1597 Если (!ensure(AreComponentsValid()))
1599   Возвращает false
1602 Объявляет — const FProperty* RollProperty = RollValue.Pin()->GetProperty();
1603 Объявляет — const FProperty* PitchProperty = PitchValue.Pin()->GetProperty();
1604 Объявляет — const FProperty* YawProperty = YawValue.Pin()->GetProperty();
1605 Если (!(RollProperty && PitchProperty && YawProperty))
1607   Возвращает false
1610 Объявляет — TMap<FString, double> PropertyToValues;
1611 Вызывает PropertyToValues.Add(PitchProperty->GetName(), InValue.Pitch)
1612 Вызывает PropertyToValues.Add(YawProperty->GetName(), InValue.Yaw)
1613 Вызывает PropertyToValues.Add(RollProperty->GetName(), InValue.Roll)
1615 Объявляет — bool Res = SetStructPropertyValues(*this, MoveTemp(PropertyToValues));
1616 Если (Res == false)
1618   Возвращает false
1621 Возвращает true
```

<a id="sym-892488"></a>

## FRemoteControlPropertyHandleRotator::SetRoll

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1624 · function

```
bool FRemoteControlPropertyHandleRotator::SetRoll(float InValue)
```

AST · строки 1624–1632

```
1626 Если (ensure(RollValue.Pin().IsValid()))
1628   Возвращает RollValue.Pin()->SetValue(InValue)
1631 Возвращает false
```

<a id="sym-892489"></a>

## FRemoteControlPropertyHandleRotator::SetPitch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1634 · function

```
bool FRemoteControlPropertyHandleRotator::SetPitch(float InValue)
```

AST · строки 1634–1642

```
1636 Если (ensure(PitchValue.Pin().IsValid()))
1638   Возвращает PitchValue.Pin()->SetValue(InValue)
1641 Возвращает false
```

<a id="sym-892490"></a>

## FRemoteControlPropertyHandleRotator::SetYaw

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1644 · function

```
bool FRemoteControlPropertyHandleRotator::SetYaw(float InValue)
```

AST · строки 1644–1652

```
1646 Если (ensure(YawValue.Pin().IsValid()))
1648   Возвращает YawValue.Pin()->SetValue(InValue)
1651 Возвращает false
```

<a id="sym-892491"></a>

## FRemoteControlPropertyHandleRotator::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1654 · function

```
bool FRemoteControlPropertyHandleRotator::AreComponentsValid() const
```

AST · строки 1654–1657

```
1656 Возвращает RollValue.Pin().IsValid() && PitchValue.Pin().IsValid() && YawValue.Pin().IsValid()
```

<a id="sym-892492"></a>

## FRemoteControlPropertyHandleColor::FRemoteControlPropertyHandleColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1659 · function

```
FRemoteControlPropertyHandleColor::FRemoteControlPropertyHandleColor(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty,const FString & InParentFieldPath,int32 InArrayIndex)
```

AST · строки 1659–1668

```
1660 Инициализирует — : FRemoteControlPropertyHandle(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
1662 Объявляет — constexpr bool bRecurse = false;
1664 Вызывает ColorComponents.Add(GetChildHandle("R", bRecurse))
1665 Вызывает ColorComponents.Add(GetChildHandle("G", bRecurse))
1666 Вызывает ColorComponents.Add(GetChildHandle("B", bRecurse))
1667 Вызывает ColorComponents.Add(GetChildHandle("A", bRecurse))
```

<a id="sym-892493"></a>

## FRemoteControlPropertyHandleColor::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1670 · function

```
bool FRemoteControlPropertyHandleColor::Supports(const FProperty * InProperty)
```

AST · строки 1670–1687

```
1672 Если (!InProperty)
1674   Возвращает false
1677 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(InProperty);
1679 Объявляет — bool bSupported = false;
1680 Если (StructProp && StructProp->Struct)
1682   Объявляет — const FName StructName = StructProp->Struct->GetFName();
1683   Записывает в bSupported значение StructName == NAME_Color
1686 Возвращает bSupported
```

<a id="sym-892494"></a>

## FRemoteControlPropertyHandleColor::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1689 · function

```
bool FRemoteControlPropertyHandleColor::GetValue(FColor & OutValue) const
```

AST · строки 1689–1702

```
1691 Если (!ensure(ColorComponents.Num() == 4 && AreComponentsValid()))
1693   Возвращает false
1696 Объявляет — const bool ResR = ColorComponents[0].Pin()->GetValue(OutValue.R);
1697 Объявляет — const bool ResG = ColorComponents[1].Pin()->GetValue(OutValue.G);
1698 Объявляет — const bool ResB = ColorComponents[2].Pin()->GetValue(OutValue.B);
1699 Объявляет — const bool ResA = ColorComponents[3].Pin()->GetValue(OutValue.A);
1701 Возвращает ResR && ResG && ResB && ResA
```

<a id="sym-892495"></a>

## FRemoteControlPropertyHandleColor::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1704 · function

```
bool FRemoteControlPropertyHandleColor::SetValue(FColor InValue)
```

AST · строки 1704–1717

```
1706 Если (!ensure(ColorComponents.Num() == 4 && AreComponentsValid()))
1708   Возвращает false
1711 Объявляет — const bool ResR = ColorComponents[0].Pin()->SetValue(InValue.R);
1712 Объявляет — const bool ResG = ColorComponents[1].Pin()->SetValue(InValue.G);
1713 Объявляет — const bool ResB = ColorComponents[2].Pin()->SetValue(InValue.B);
1714 Объявляет — const bool ResA = ColorComponents[3].Pin()->SetValue(InValue.A);
1716 Возвращает ResR && ResG && ResB && ResA
```

<a id="sym-892496"></a>

## FRemoteControlPropertyHandleColor::SetR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1719 · function

```
bool FRemoteControlPropertyHandleColor::SetR(uint8 InValue)
```

AST · строки 1719–1727

```
1721 Если (ensure(ColorComponents.IsValidIndex(0) && ColorComponents[0].Pin().IsValid()))
1723   Возвращает ColorComponents[0].Pin()->SetValue(InValue)
1726 Возвращает false
```

<a id="sym-892497"></a>

## FRemoteControlPropertyHandleColor::SetG

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1729 · function

```
bool FRemoteControlPropertyHandleColor::SetG(uint8 InValue)
```

AST · строки 1729–1737

```
1731 Если (ensure(ColorComponents.IsValidIndex(1) && ColorComponents[1].Pin().IsValid()))
1733   Возвращает ColorComponents[1].Pin()->SetValue(InValue)
1736 Возвращает false
```

<a id="sym-892498"></a>

## FRemoteControlPropertyHandleColor::SetB

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1739 · function

```
bool FRemoteControlPropertyHandleColor::SetB(uint8 InValue)
```

AST · строки 1739–1747

```
1741 Если (ensure(ColorComponents.IsValidIndex(2) && ColorComponents[2].Pin().IsValid()))
1743   Возвращает ColorComponents[2].Pin()->SetValue(InValue)
1746 Возвращает false
```

<a id="sym-892499"></a>

## FRemoteControlPropertyHandleColor::SetA

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1749 · function

```
bool FRemoteControlPropertyHandleColor::SetA(uint8 InValue)
```

AST · строки 1749–1757

```
1751 Если (ensure(ColorComponents.IsValidIndex(3) && ColorComponents[3].Pin().IsValid()))
1753   Возвращает ColorComponents[3].Pin()->SetValue(InValue)
1756 Возвращает false
```

<a id="sym-892500"></a>

## FRemoteControlPropertyHandleColor::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1759 · function

```
bool FRemoteControlPropertyHandleColor::AreComponentsValid() const
```

AST · строки 1759–1765

```
1761 Возвращает Algo::AllOf(ColorComponents, [](const TWeakPtr<IRemoteControlPropertyHandle> ColorComponentPtr) { return ColorComponentPtr.Pin().IsValid(); })
```

<a id="sym-892501"></a>

## FRemoteControlPropertyHandleColor::AreComponentsValid::__anon2ae561640202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1762 · function

```
FRemoteControlPropertyHandleColor::AreComponentsValid::__anon2ae561640202(const TWeakPtr<IRemoteControlPropertyHandle> ColorComponentPtr)
```

Лямбда AST · строки 1762–1764

```
1761 Захват лямбды — []
1763 Возвращает ColorComponentPtr.Pin().IsValid()
```

<a id="sym-892502"></a>

## FRemoteControlPropertyHandleLinearColor::FRemoteControlPropertyHandleLinearColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1767 · function

```
FRemoteControlPropertyHandleLinearColor::FRemoteControlPropertyHandleLinearColor(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty,const FString & InParentFieldPath,int32 InArrayIndex)
```

AST · строки 1767–1776

```
1768 Инициализирует — : FRemoteControlPropertyHandle(InRCProperty, InProperty, InParentProperty, InParentFieldPath, InArrayIndex)
1770 Объявляет — constexpr bool bRecurse = false;
1772 Вызывает ColorComponents.Add(GetChildHandle("R", bRecurse))
1773 Вызывает ColorComponents.Add(GetChildHandle("G", bRecurse))
1774 Вызывает ColorComponents.Add(GetChildHandle("B", bRecurse))
1775 Вызывает ColorComponents.Add(GetChildHandle("A", bRecurse))
```

<a id="sym-892503"></a>

## FRemoteControlPropertyHandleLinearColor::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1778 · function

```
bool FRemoteControlPropertyHandleLinearColor::Supports(const FProperty * InProperty)
```

AST · строки 1778–1795

```
1780 Если (!InProperty)
1782   Возвращает false
1785 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(InProperty);
1787 Объявляет — bool bSupported = false;
1788 Если (StructProp && StructProp->Struct)
1790   Объявляет — const FName StructName = StructProp->Struct->GetFName();
1791   Записывает в bSupported значение StructName == NAME_LinearColor
1794 Возвращает bSupported
```

<a id="sym-892504"></a>

## FRemoteControlPropertyHandleLinearColor::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1797 · function

```
bool FRemoteControlPropertyHandleLinearColor::GetValue(FLinearColor & OutValue) const
```

AST · строки 1797–1810

```
1799 Если (!ensure(ColorComponents.Num() == 4 && AreComponentsValid()))
1801   Возвращает false
1804 Объявляет — const bool ResR = ColorComponents[0].Pin()->GetValue(OutValue.R);
1805 Объявляет — const bool ResG = ColorComponents[1].Pin()->GetValue(OutValue.G);
1806 Объявляет — const bool ResB = ColorComponents[2].Pin()->GetValue(OutValue.B);
1807 Объявляет — const bool ResA = ColorComponents[3].Pin()->GetValue(OutValue.A);
1809 Возвращает ResR && ResG && ResB && ResA
```

<a id="sym-892505"></a>

## FRemoteControlPropertyHandleLinearColor::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1812 · function

```
bool FRemoteControlPropertyHandleLinearColor::SetValue(FLinearColor InValue)
```

AST · строки 1812–1825

```
1814 Если (!ensure(ColorComponents.Num() == 4 && AreComponentsValid()))
1816   Возвращает false
1819 Объявляет — const bool ResR = ColorComponents[0].Pin()->SetValue(InValue.R);
1820 Объявляет — const bool ResG = ColorComponents[1].Pin()->SetValue(InValue.G);
1821 Объявляет — const bool ResB = ColorComponents[2].Pin()->SetValue(InValue.B);
1822 Объявляет — const bool ResA = ColorComponents[3].Pin()->SetValue(InValue.A);
1824 Возвращает ResR && ResG && ResB && ResA
```

<a id="sym-892506"></a>

## FRemoteControlPropertyHandleLinearColor::SetR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1827 · function

```
bool FRemoteControlPropertyHandleLinearColor::SetR(float InValue)
```

AST · строки 1827–1835

```
1829 Если (ensure(ColorComponents.IsValidIndex(0) && ColorComponents[0].Pin().IsValid()))
1831   Возвращает ColorComponents[0].Pin()->SetValue(InValue)
1834 Возвращает false
```

<a id="sym-892507"></a>

## FRemoteControlPropertyHandleLinearColor::SetG

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1837 · function

```
bool FRemoteControlPropertyHandleLinearColor::SetG(float InValue)
```

AST · строки 1837–1845

```
1839 Если (ensure(ColorComponents.IsValidIndex(1) && ColorComponents[1].Pin().IsValid()))
1841   Возвращает ColorComponents[1].Pin()->SetValue(InValue)
1844 Возвращает false
```

<a id="sym-892508"></a>

## FRemoteControlPropertyHandleLinearColor::SetB

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1847 · function

```
bool FRemoteControlPropertyHandleLinearColor::SetB(float InValue)
```

AST · строки 1847–1855

```
1849 Если (ensure(ColorComponents.IsValidIndex(2) && ColorComponents[2].Pin().IsValid()))
1851   Возвращает ColorComponents[2].Pin()->SetValue(InValue)
1854 Возвращает false
```

<a id="sym-892509"></a>

## FRemoteControlPropertyHandleLinearColor::SetA

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1857 · function

```
bool FRemoteControlPropertyHandleLinearColor::SetA(float InValue)
```

AST · строки 1857–1865

```
1859 Если (ensure(ColorComponents.IsValidIndex(3) && ColorComponents[3].Pin().IsValid()))
1861   Возвращает ColorComponents[3].Pin()->SetValue(InValue)
1864 Возвращает false
```

<a id="sym-892510"></a>

## FRemoteControlPropertyHandleLinearColor::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1867 · function

```
bool FRemoteControlPropertyHandleLinearColor::AreComponentsValid() const
```

AST · строки 1867–1873

```
1869 Возвращает Algo::AllOf(ColorComponents, [](const TWeakPtr<IRemoteControlPropertyHandle> ColorComponentPtr) { return ColorComponentPtr.Pin().IsValid(); })
```

<a id="sym-892511"></a>

## FRemoteControlPropertyHandleLinearColor::AreComponentsValid::__anon2ae561640302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1870 · function

```
FRemoteControlPropertyHandleLinearColor::AreComponentsValid::__anon2ae561640302(const TWeakPtr<IRemoteControlPropertyHandle> ColorComponentPtr)
```

Лямбда AST · строки 1870–1872

```
1869 Захват лямбды — []
1871 Возвращает ColorComponentPtr.Pin().IsValid()
```

<a id="sym-892512"></a>

## FRemoteControlPropertyHandleObject::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1875 · function

```
bool FRemoteControlPropertyHandleObject::SetValue(UObject * InValue)
```

AST · строки 1875–1882

```
1877 Если (!InValue)
1879   Возвращает false
1881 Возвращает SetPropertyValue(*this, InValue)
```

<a id="sym-892513"></a>

## FRemoteControlPropertyHandleObject::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1884 · function

```
bool FRemoteControlPropertyHandleObject::GetValue(UObject * & OutValue) const
```

AST · строки 1884–1887

```
1886 Возвращает GetPropertyValue<FObjectProperty>(*this, OutValue)
```

<a id="sym-892514"></a>

## FRemoteControlPropertyHandleObject::SetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1889 · function

```
bool FRemoteControlPropertyHandleObject::SetValueInArray(UObject * InValue,int32 InIndex)
```

AST · строки 1889–1899

```
1893 Если (InValue->IsA(UMaterialInterface::StaticClass()))
1895   Возвращает SetMaterialValue(InValue, InIndex)
1898 Возвращает false
```

<a id="sym-892515"></a>

## FRemoteControlPropertyHandleObject::GetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1901 · function

```
bool FRemoteControlPropertyHandleObject::GetValueInArray(UObject * & OutValue,int32 InIndex) const
```

AST · строки 1901–1926

```
1903 Если (InIndex < 0)
1905   Возвращает false
1908 Если (const TSharedPtr<FRemoteControlProperty>& RemoteControlPropertyPtr = GetRCProperty())
1910   Если (const TSharedPtr<IRemoteControlPropertyHandle>& PropertyHandle = RemoteControlPropertyPtr->GetPropertyHandle())
1912     Если (const TSharedPtr<IRemoteControlPropertyHandleArray>& PropertyHandleArray = PropertyHandle->AsArray())
1914       Если (InIndex < PropertyHandleArray->GetNumElements())
1916         Если (const TSharedPtr<IRemoteControlPropertyHandle>& ElementPropertyHandle = PropertyHandleArray->GetElement(InIndex))
1918           Возвращает ElementPropertyHandle->GetValue(OutValue)
1925 Возвращает false
```

<a id="sym-892516"></a>

## FRemoteControlPropertyHandleObject::SetMaterialValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1928 · function

```
bool FRemoteControlPropertyHandleObject::SetMaterialValue(UObject * InValue,int32 InIndex) const
```

AST · строки 1928–1958

```
1930 Если (!InValue || InIndex < 0)
1932   Возвращает false
1935 Если (!InValue->IsA(UMaterialInterface::StaticClass()))
1937   Возвращает false
1940 Объявляет — bool bSuccess = false;
1942 Если (const TSharedPtr<FRemoteControlProperty>& RemoteControlPropertyPtr = GetRCProperty())
1944   Перебор — for (UObject* Object : RemoteControlPropertyPtr->GetBoundObjects())
1946     Если (UMeshComponent* MaterialOwnerComponent = Cast<UMeshComponent>(Object))
1948       Если (MaterialOwnerComponent->GetMaterials().IsValidIndex(InIndex))
1950         Вызывает MaterialOwnerComponent->SetMaterial(InIndex, Cast<UMaterialInterface>(InValue))
1951         Записывает в bSuccess значение true
1957 Возвращает bSuccess
```

<a id="sym-892517"></a>

## FRemoteControlPropertyHandleObject::Supports

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.cpp, строка 1960 · function

```
bool FRemoteControlPropertyHandleObject::Supports(const FProperty * InProperty)
```

AST · строки 1960–1973

```
1962 Если (!InProperty)
1964   Возвращает false
1967 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
1969   Возвращает true
1972 Возвращает false
```

<a id="sym-892518"></a>

## FRemoteControlPropertyHandle::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 24 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetPropertyHandle(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty=nullptr,const FString & InParentFieldPath=FString (),int32 InArrayIndex=0)
```

[Разбор связанной реализации](symbols-0893.md#sym-892403)

Комментарий исходника

```
Gets a property handle for the specified property type

@param InRCProperty		Remote control property.
@param InProperty		Property being edited.
@param InParentProperty	Parent property being edited.
@param InParentFieldPath	Parent path from UObject to Field
@param InArrayIndex		Array index of the property
```

<a id="sym-892519"></a>

## FRemoteControlPropertyHandle::FRemoteControlPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 27 · prototype

```
FRemoteControlPropertyHandle::FRemoteControlPropertyHandle(const TSharedPtr<FRemoteControlProperty> & InRCProperty,FProperty * InProperty,FProperty * InParentProperty=nullptr,const FString & InParentFieldPath=FString (),int32 InArrayIndex=0)
```

[Разбор связанной реализации](symbols-0893.md#sym-892408)

<a id="sym-892520"></a>

## FRemoteControlPropertyHandle::IsPropertyTypeOf

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 35 · prototype

```
bool FRemoteControlPropertyHandle::IsPropertyTypeOf(FFieldClass * ClassType) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892404)

Комментарий исходника

```
Returns whether or not a property is of a specific subclass of FProperty

@param ClassType	The class type to check
@param true if the property is a ClassType
```

<a id="sym-892521"></a>

## FRemoteControlPropertyHandle::GetValuePtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 43 · prototype

```
void * FRemoteControlPropertyHandle::GetValuePtr(void * InContainerAddress) const
```

Комментарий исходника

```
Gets the value pointer with the appropriate type for the property set

@param InContainerAddress value container address	
@return The location of the property value
```

<a id="sym-892522"></a>

## FRemoteControlPropertyHandle::GetContainerAddress

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 51 · prototype

```
void * FRemoteControlPropertyHandle::GetContainerAddress(int32 OwnerIndex=0) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892405)

Комментарий исходника

```
Gets the Container address for the property

@param OwnerIndex index of the Owning object, default 0
@return The container pointer
```

<a id="sym-892523"></a>

## FRemoteControlPropertyHandle::GetContainerAddresses

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 56 · prototype

```
TArray<void * > FRemoteControlPropertyHandle::GetContainerAddresses() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892406)

Комментарий исходника

```
Gets properties container pointer array.
```

<a id="sym-892524"></a>

## FRemoteControlPropertyHandle::DECLARE_PROPERTY_ACCESSOR_STR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 65 · function

```
FString FRemoteControlPropertyHandle::DECLARE_PROPERTY_ACCESSOR_STR(FText)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 65–95

```
95 Возвращает false
```

<a id="sym-892525"></a>

## FRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 97 · function

```
bool FRemoteControlPropertyHandle::SetValue(UObject * InValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-892526"></a>

## FRemoteControlPropertyHandle::SetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 98 · function

```
bool FRemoteControlPropertyHandle::SetValueInArray(UObject * InValue,int32 InIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-892527"></a>

## FRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 99 · function

```
bool FRemoteControlPropertyHandle::GetValue(UObject * & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-892528"></a>

## FRemoteControlPropertyHandle::GetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 100 · function

```
bool FRemoteControlPropertyHandle::GetValueInArray(UObject * & OutValue,int32 InIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-892529"></a>

## FRemoteControlPropertyHandle::GetChildHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 102 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetChildHandle(FName ChildName,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892409)

<a id="sym-892530"></a>

## FRemoteControlPropertyHandle::GetChildHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 103 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetChildHandle(int32 Index) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892410)

<a id="sym-892531"></a>

## FRemoteControlPropertyHandle::GetNumChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 104 · function

```
int32 FRemoteControlPropertyHandle::GetNumChildren() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает Children.Num()
```

<a id="sym-892532"></a>

## FRemoteControlPropertyHandle::GetChildHandleByFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 105 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandle::GetChildHandleByFieldPath(const FString & InFieldPath)
```

[Разбор связанной реализации](symbols-0893.md#sym-892411)

<a id="sym-892533"></a>

## FRemoteControlPropertyHandle::AsArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 107 · function

```
TSharedPtr<IRemoteControlPropertyHandleArray> FRemoteControlPropertyHandle::AsArray()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 107–107

```
107 Возвращает nullptr
```

<a id="sym-892534"></a>

## FRemoteControlPropertyHandle::AsSet

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 108 · function

```
TSharedPtr<IRemoteControlPropertyHandleSet> FRemoteControlPropertyHandle::AsSet()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 108–108

```
108 Возвращает nullptr
```

<a id="sym-892535"></a>

## FRemoteControlPropertyHandle::AsMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 109 · function

```
TSharedPtr<IRemoteControlPropertyHandleMap> FRemoteControlPropertyHandle::AsMap()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 109–109

```
109 Возвращает nullptr
```

<a id="sym-892536"></a>

## FRemoteControlPropertyHandle::GetRCProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 111 · prototype

```
TSharedPtr<FRemoteControlProperty> FRemoteControlPropertyHandle::GetRCProperty() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892412)

<a id="sym-892537"></a>

## FRemoteControlPropertyHandle::GetIndexInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 112 · function

```
int32 FRemoteControlPropertyHandle::GetIndexInArray() const
```

AST · строки 112–112

```
112 Возвращает ArrayIndex
```

<a id="sym-892538"></a>

## FRemoteControlPropertyHandle::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 114 · function

```
FProperty * FRemoteControlPropertyHandle::GetProperty() const
```

Возвращает результат PropertyPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает PropertyPtr.Get()
```

<a id="sym-892539"></a>

## FRemoteControlPropertyHandle::GetParentProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 115 · function

```
FProperty * FRemoteControlPropertyHandle::GetParentProperty() const
```

Возвращает результат ParentPropertyPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает ParentPropertyPtr.Get()
```

<a id="sym-892540"></a>

## FRemoteControlPropertyHandle::GetFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 116 · function

```
const FString & FRemoteControlPropertyHandle::GetFieldPath() const
```

Границы Ctags · строки 116–116

```
116 Возвращает FieldPath
```

<a id="sym-892541"></a>

## FRemoteControlPropertyHandle::GetParentFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 117 · function

```
const FString & FRemoteControlPropertyHandle::GetParentFieldPath() const
```

Границы Ctags · строки 117–117

```
117 Возвращает ParentFieldPath
```

<a id="sym-892542"></a>

## FRemoteControlPropertyHandle::ShouldGenerateTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 119 · function

```
bool FRemoteControlPropertyHandle::ShouldGenerateTransaction() const
```

AST · строки 119–119

```
119 Возвращает bGenerateTransaction
```

<a id="sym-892543"></a>

## FRemoteControlPropertyHandle::SetGenerateTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 120 · function

```
void FRemoteControlPropertyHandle::SetGenerateTransaction(bool bInGenerateTransaction)
```

Выполняет присваивание bGenerateTransaction из bInGenerateTransaction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в bGenerateTransaction значение bInGenerateTransaction
```

<a id="sym-892544"></a>

## FRemoteControlPropertyHandleInt::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 159 · prototype

```
FRemoteControlPropertyHandleInt::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleInt)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892545"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 169 · prototype

```
bool FRemoteControlPropertyHandleInt::GetValue(int8 & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892414)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892546"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 170 · prototype

```
bool FRemoteControlPropertyHandleInt::SetValue(int8 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892415)

<a id="sym-892547"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 172 · prototype

```
bool FRemoteControlPropertyHandleInt::GetValue(int16 & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892416)

<a id="sym-892548"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 173 · prototype

```
bool FRemoteControlPropertyHandleInt::SetValue(int16 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892417)

<a id="sym-892549"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 175 · prototype

```
bool FRemoteControlPropertyHandleInt::GetValue(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892418)

<a id="sym-892550"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 176 · prototype

```
bool FRemoteControlPropertyHandleInt::SetValue(int32 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892419)

<a id="sym-892551"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 178 · prototype

```
bool FRemoteControlPropertyHandleInt::GetValue(int64 & OutValues) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892420)

<a id="sym-892552"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 179 · prototype

```
bool FRemoteControlPropertyHandleInt::SetValue(int64 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892421)

<a id="sym-892553"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 181 · prototype

```
bool FRemoteControlPropertyHandleInt::GetValue(uint16 & OutValues) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892422)

<a id="sym-892554"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 182 · prototype

```
bool FRemoteControlPropertyHandleInt::SetValue(uint16 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892423)

<a id="sym-892555"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 184 · prototype

```
bool FRemoteControlPropertyHandleInt::GetValue(uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892424)

<a id="sym-892556"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 185 · prototype

```
bool FRemoteControlPropertyHandleInt::SetValue(uint32 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892425)

<a id="sym-892557"></a>

## FRemoteControlPropertyHandleInt::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 187 · prototype

```
bool FRemoteControlPropertyHandleInt::GetValue(uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892426)

<a id="sym-892558"></a>

## FRemoteControlPropertyHandleInt::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 188 · prototype

```
bool FRemoteControlPropertyHandleInt::SetValue(uint64 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892427)

<a id="sym-892559"></a>

## FRemoteControlPropertyHandleFloat::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 198 · prototype

```
FRemoteControlPropertyHandleFloat::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleFloat)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892560"></a>

## FRemoteControlPropertyHandleFloat::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 208 · prototype

```
bool FRemoteControlPropertyHandleFloat::GetValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892453)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892561"></a>

## FRemoteControlPropertyHandleFloat::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 209 · prototype

```
bool FRemoteControlPropertyHandleFloat::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892454)

<a id="sym-892562"></a>

## FRemoteControlPropertyHandleDouble::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 219 · prototype

```
FRemoteControlPropertyHandleDouble::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleDouble)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892563"></a>

## FRemoteControlPropertyHandleDouble::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 229 · prototype

```
bool FRemoteControlPropertyHandleDouble::GetValue(double & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892456)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892564"></a>

## FRemoteControlPropertyHandleDouble::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 230 · prototype

```
bool FRemoteControlPropertyHandleDouble::SetValue(double InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892457)

<a id="sym-892565"></a>

## FRemoteControlPropertyHandleBool::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 240 · prototype

```
FRemoteControlPropertyHandleBool::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleBool)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892566"></a>

## FRemoteControlPropertyHandleBool::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 250 · prototype

```
bool FRemoteControlPropertyHandleBool::GetValue(bool & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892459)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892567"></a>

## FRemoteControlPropertyHandleBool::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 251 · prototype

```
bool FRemoteControlPropertyHandleBool::SetValue(bool InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892460)

<a id="sym-892568"></a>

## FRemoteControlPropertyHandleByte::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 261 · prototype

```
FRemoteControlPropertyHandleByte::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleByte)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892569"></a>

## FRemoteControlPropertyHandleByte::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 271 · prototype

```
bool FRemoteControlPropertyHandleByte::GetValue(uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892462)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892570"></a>

## FRemoteControlPropertyHandleByte::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 272 · prototype

```
bool FRemoteControlPropertyHandleByte::SetValue(uint8 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892463)

<a id="sym-892571"></a>

## FRemoteControlPropertyHandleString::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 282 · prototype

```
FRemoteControlPropertyHandleString::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleString)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892572"></a>

## FRemoteControlPropertyHandleString::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 292 · prototype

```
bool FRemoteControlPropertyHandleString::GetValue(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892441)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892573"></a>

## FRemoteControlPropertyHandleString::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 293 · prototype

```
bool FRemoteControlPropertyHandleString::SetValue(const FString & InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892442)

<a id="sym-892574"></a>

## FRemoteControlPropertyHandleString::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 294 · prototype

```
bool FRemoteControlPropertyHandleString::SetValue(const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892443)

<a id="sym-892575"></a>

## FRemoteControlPropertyHandleString::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 296 · prototype

```
bool FRemoteControlPropertyHandleString::GetValue(FName & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892444)

<a id="sym-892576"></a>

## FRemoteControlPropertyHandleString::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 297 · prototype

```
bool FRemoteControlPropertyHandleString::SetValue(const FName & InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892445)

<a id="sym-892577"></a>

## FRemoteControlPropertyHandleName::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 307 · prototype

```
FRemoteControlPropertyHandleName::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleName)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892578"></a>

## FRemoteControlPropertyHandleName::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 317 · prototype

```
bool FRemoteControlPropertyHandleName::GetValue(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892447)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892579"></a>

## FRemoteControlPropertyHandleName::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 318 · prototype

```
bool FRemoteControlPropertyHandleName::SetValue(const FString & InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892448)

<a id="sym-892580"></a>

## FRemoteControlPropertyHandleName::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 319 · prototype

```
bool FRemoteControlPropertyHandleName::SetValue(const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892449)

<a id="sym-892581"></a>

## FRemoteControlPropertyHandleName::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 321 · prototype

```
bool FRemoteControlPropertyHandleName::GetValue(FName & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892450)

<a id="sym-892582"></a>

## FRemoteControlPropertyHandleName::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 322 · prototype

```
bool FRemoteControlPropertyHandleName::SetValue(const FName & InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892451)

<a id="sym-892583"></a>

## FRemoteControlPropertyHandleText::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 332 · prototype

```
FRemoteControlPropertyHandleText::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleText)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892584"></a>

## FRemoteControlPropertyHandleText::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 342 · prototype

```
bool FRemoteControlPropertyHandleText::GetValue(FText & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892465)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892585"></a>

## FRemoteControlPropertyHandleText::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 343 · prototype

```
bool FRemoteControlPropertyHandleText::SetValue(const FText & InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892466)

<a id="sym-892586"></a>

## FRemoteControlPropertyHandleText::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 345 · prototype

```
bool FRemoteControlPropertyHandleText::SetValue(const FString & InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892467)

<a id="sym-892587"></a>

## FRemoteControlPropertyHandleText::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 346 · prototype

```
bool FRemoteControlPropertyHandleText::SetValue(const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892468)

<a id="sym-892588"></a>

## FRemoteControlPropertyHandleVector::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 356 · prototype

```
FRemoteControlPropertyHandleVector::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleVector)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892589"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 366 · prototype

```
bool FRemoteControlPropertyHandleVector::GetValue(FVector & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892471)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892590"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 367 · prototype

```
bool FRemoteControlPropertyHandleVector::SetValue(FVector InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892472)

<a id="sym-892591"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 369 · prototype

```
bool FRemoteControlPropertyHandleVector::GetValue(FVector2D & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892473)

<a id="sym-892592"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 370 · prototype

```
bool FRemoteControlPropertyHandleVector::SetValue(FVector2D InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892474)

<a id="sym-892593"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 372 · prototype

```
bool FRemoteControlPropertyHandleVector::GetValue(FVector4 & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892475)

<a id="sym-892594"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 373 · prototype

```
bool FRemoteControlPropertyHandleVector::SetValue(FVector4 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892476)

<a id="sym-892595"></a>

## FRemoteControlPropertyHandleVector::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 375 · prototype

```
bool FRemoteControlPropertyHandleVector::GetValue(FQuat & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892477)

<a id="sym-892596"></a>

## FRemoteControlPropertyHandleVector::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 376 · prototype

```
bool FRemoteControlPropertyHandleVector::SetValue(FQuat InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892478)

<a id="sym-892597"></a>

## FRemoteControlPropertyHandleVector::SetX

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 380 · prototype

```
bool FRemoteControlPropertyHandleVector::SetX(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892479)

Комментарий исходника

```
Set X value of the vector
```

<a id="sym-892598"></a>

## FRemoteControlPropertyHandleVector::SetY

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 383 · prototype

```
bool FRemoteControlPropertyHandleVector::SetY(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892480)

Комментарий исходника

```
Set Y value of the vector
```

<a id="sym-892599"></a>

## FRemoteControlPropertyHandleVector::SetZ

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 386 · prototype

```
bool FRemoteControlPropertyHandleVector::SetZ(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892481)

Комментарий исходника

```
Set Z value of the vector
```

<a id="sym-892600"></a>

## FRemoteControlPropertyHandleVector::SetW

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 389 · prototype

```
bool FRemoteControlPropertyHandleVector::SetW(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892482)

Комментарий исходника

```
Set W value of the vector
```

<a id="sym-892601"></a>

## FRemoteControlPropertyHandleVector::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 392 · prototype

```
bool FRemoteControlPropertyHandleVector::AreComponentsValid() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892483)

Комментарий исходника

```
Check if all vector components are valid
```

<a id="sym-892602"></a>

## FRemoteControlPropertyHandleRotator::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 405 · prototype

```
FRemoteControlPropertyHandleRotator::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleRotator)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892603"></a>

## FRemoteControlPropertyHandleRotator::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 415 · prototype

```
bool FRemoteControlPropertyHandleRotator::GetValue(FRotator & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892486)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892604"></a>

## FRemoteControlPropertyHandleRotator::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 416 · prototype

```
bool FRemoteControlPropertyHandleRotator::SetValue(FRotator InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892487)

<a id="sym-892605"></a>

## FRemoteControlPropertyHandleRotator::SetRoll

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 420 · prototype

```
bool FRemoteControlPropertyHandleRotator::SetRoll(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892488)

Комментарий исходника

```
Set roll value of the rotator
```

<a id="sym-892606"></a>

## FRemoteControlPropertyHandleRotator::SetPitch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 423 · prototype

```
bool FRemoteControlPropertyHandleRotator::SetPitch(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892489)

Комментарий исходника

```
Set pitch value of the rotator
```

<a id="sym-892607"></a>

## FRemoteControlPropertyHandleRotator::SetYaw

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 426 · prototype

```
bool FRemoteControlPropertyHandleRotator::SetYaw(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892490)

Комментарий исходника

```
Set yaw value of the rotator
```

<a id="sym-892608"></a>

## FRemoteControlPropertyHandleRotator::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 429 · prototype

```
bool FRemoteControlPropertyHandleRotator::AreComponentsValid() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892491)

Комментарий исходника

```
Check if all rotator components are valid
```

<a id="sym-892609"></a>

## FRemoteControlPropertyHandleArray::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 448 · prototype

```
FRemoteControlPropertyHandleArray::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleArray)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892610"></a>

## FRemoteControlPropertyHandleArray::AsArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 459 · prototype

```
TSharedPtr<IRemoteControlPropertyHandleArray> FRemoteControlPropertyHandleArray::AsArray()
```

[Разбор связанной реализации](symbols-0893.md#sym-892430)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892611"></a>

## FRemoteControlPropertyHandleArray::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 463 · prototype

```
int32 FRemoteControlPropertyHandleArray::GetNumElements() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892429)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandleArray Interface
```

<a id="sym-892612"></a>

## FRemoteControlPropertyHandleArray::GetElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 464 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandleArray::GetElement(int32 Index)
```

[Разбор связанной реализации](symbols-0893.md#sym-892431)

<a id="sym-892613"></a>

## FRemoteControlPropertyHandleSet::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 474 · prototype

```
FRemoteControlPropertyHandleSet::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleSet)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892614"></a>

## FRemoteControlPropertyHandleSet::AsSet

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 484 · prototype

```
TSharedPtr<IRemoteControlPropertyHandleSet> FRemoteControlPropertyHandleSet::AsSet()
```

[Разбор связанной реализации](symbols-0893.md#sym-892433)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandleSet Interface
```

<a id="sym-892615"></a>

## FRemoteControlPropertyHandleSet::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 488 · prototype

```
int32 FRemoteControlPropertyHandleSet::GetNumElements()
```

[Разбор связанной реализации](symbols-0893.md#sym-892434)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandleSet Interface
```

<a id="sym-892616"></a>

## FRemoteControlPropertyHandleSet::FindElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 489 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandleSet::FindElement(const void * ElementToFind)
```

[Разбор связанной реализации](symbols-0893.md#sym-892435)

<a id="sym-892617"></a>

## FRemoteControlPropertyHandleMap::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 499 · prototype

```
FRemoteControlPropertyHandleMap::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleMap)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892618"></a>

## FRemoteControlPropertyHandleMap::AsMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 509 · prototype

```
TSharedPtr<IRemoteControlPropertyHandleMap> FRemoteControlPropertyHandleMap::AsMap()
```

[Разбор связанной реализации](symbols-0893.md#sym-892437)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandleMap Interface
```

<a id="sym-892619"></a>

## FRemoteControlPropertyHandleMap::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 513 · prototype

```
int32 FRemoteControlPropertyHandleMap::GetNumElements()
```

[Разбор связанной реализации](symbols-0893.md#sym-892438)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandleMap Interface
```

<a id="sym-892620"></a>

## FRemoteControlPropertyHandleMap::Find

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 514 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlPropertyHandleMap::Find(const void * KeyPtr)
```

[Разбор связанной реализации](symbols-0893.md#sym-892439)

<a id="sym-892621"></a>

## FRemoteControlPropertyHandleColor::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 524 · prototype

```
FRemoteControlPropertyHandleColor::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleColor)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892622"></a>

## FRemoteControlPropertyHandleColor::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 534 · prototype

```
bool FRemoteControlPropertyHandleColor::GetValue(FColor & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892494)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892623"></a>

## FRemoteControlPropertyHandleColor::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 535 · prototype

```
bool FRemoteControlPropertyHandleColor::SetValue(FColor InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892495)

<a id="sym-892624"></a>

## FRemoteControlPropertyHandleColor::SetR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 539 · prototype

```
bool FRemoteControlPropertyHandleColor::SetR(uint8 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892496)

Комментарий исходника

```
Set R value of the color
```

<a id="sym-892625"></a>

## FRemoteControlPropertyHandleColor::SetG

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 542 · prototype

```
bool FRemoteControlPropertyHandleColor::SetG(uint8 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892497)

Комментарий исходника

```
Set G value of the color
```

<a id="sym-892626"></a>

## FRemoteControlPropertyHandleColor::SetB

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 545 · prototype

```
bool FRemoteControlPropertyHandleColor::SetB(uint8 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892498)

Комментарий исходника

```
Set B value of the color
```

<a id="sym-892627"></a>

## FRemoteControlPropertyHandleColor::SetA

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 548 · prototype

```
bool FRemoteControlPropertyHandleColor::SetA(uint8 InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892499)

Комментарий исходника

```
Set A value of the color
```

<a id="sym-892628"></a>

## FRemoteControlPropertyHandleColor::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 551 · prototype

```
bool FRemoteControlPropertyHandleColor::AreComponentsValid() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892500)

Комментарий исходника

```
Check if all color components are valid
```

<a id="sym-892629"></a>

## FRemoteControlPropertyHandleLinearColor::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 564 · prototype

```
FRemoteControlPropertyHandleLinearColor::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleLinearColor)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892630"></a>

## FRemoteControlPropertyHandleLinearColor::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 574 · prototype

```
bool FRemoteControlPropertyHandleLinearColor::GetValue(FLinearColor & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892504)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892631"></a>

## FRemoteControlPropertyHandleLinearColor::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 575 · prototype

```
bool FRemoteControlPropertyHandleLinearColor::SetValue(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892505)

<a id="sym-892632"></a>

## FRemoteControlPropertyHandleLinearColor::SetR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 579 · prototype

```
bool FRemoteControlPropertyHandleLinearColor::SetR(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892506)

Комментарий исходника

```
Set R value of the linear color
```

<a id="sym-892633"></a>

## FRemoteControlPropertyHandleLinearColor::SetG

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 582 · prototype

```
bool FRemoteControlPropertyHandleLinearColor::SetG(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892507)

Комментарий исходника

```
Set G value of the linear color
```

<a id="sym-892634"></a>

## FRemoteControlPropertyHandleLinearColor::SetB

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 585 · prototype

```
bool FRemoteControlPropertyHandleLinearColor::SetB(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892508)

Комментарий исходника

```
Set B value of the linear color
```

<a id="sym-892635"></a>

## FRemoteControlPropertyHandleLinearColor::SetA

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 588 · prototype

```
bool FRemoteControlPropertyHandleLinearColor::SetA(float InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892509)

Комментарий исходника

```
Set A value of the linear color
```

<a id="sym-892636"></a>

## FRemoteControlPropertyHandleLinearColor::AreComponentsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 591 · prototype

```
bool FRemoteControlPropertyHandleLinearColor::AreComponentsValid() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892510)

Комментарий исходника

```
Check if all color components are valid
```

<a id="sym-892637"></a>

## FRemoteControlPropertyHandleObject::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 604 · prototype

```
FRemoteControlPropertyHandleObject::DECLARE_PROPERTY_ACCESSOR_CONSTRUCTOR(FRemoteControlPropertyHandleObject)
```

[Одноимённые определения макроса](macros.md#macro-356)

<a id="sym-892638"></a>

## FRemoteControlPropertyHandleObject::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 614 · prototype

```
bool FRemoteControlPropertyHandleObject::SetValue(UObject * InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892512)

Комментарий исходника

```
~ Begin IRemoteControlPropertyHandle Interface
```

<a id="sym-892639"></a>

## FRemoteControlPropertyHandleObject::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 615 · prototype

```
bool FRemoteControlPropertyHandleObject::GetValue(UObject * & OutValue) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892513)

<a id="sym-892640"></a>

## FRemoteControlPropertyHandleObject::SetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 618 · prototype

```
bool FRemoteControlPropertyHandleObject::SetValueInArray(UObject * InValue,int32 InIndex)
```

[Разбор связанной реализации](symbols-0893.md#sym-892514)

Комментарий исходника

```
This is currently used for the specific case in which we are setting a material inside the override materials of e.g. a Static Mesh
```

<a id="sym-892641"></a>

## FRemoteControlPropertyHandleObject::GetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 619 · prototype

```
bool FRemoteControlPropertyHandleObject::GetValueInArray(UObject * & OutValue,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892515)

<a id="sym-892642"></a>

## FRemoteControlPropertyHandleObject::SetMaterialValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyHandle.h, строка 623 · prototype

```
bool FRemoteControlPropertyHandleObject::SetMaterialValue(UObject * InValue,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892516)

Комментарий исходника

```
Set a Material value using the handled Object
```

<a id="sym-892643"></a>

## RCPropIdUtils::GetObjectRef

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 19 · function

```
bool RCPropIdUtils::GetObjectRef(const TSharedPtr<FRemoteControlProperty> & Field,const ERCAccess Access,FRCObjectReference & OutObjectRef)
```

AST · строки 19–37

```
21 Если (!Field.IsValid())
23   Возвращает false
25 Если (UObject* FieldBoundObject = Field->GetBoundObject())
27   Объявляет — FRCObjectReference ObjectRef;
28   Объявляет — FString ErrorText;
29   Если (IRemoteControlModule::Get().ResolveObjectProperty(Access, FieldBoundObject, Field->FieldPathInfo, ObjectRef, &ErrorText))
31     Записывает в OutObjectRef значение ObjectRef
32     Возвращает true
34   Вызывает UE_LOGF(LogRemoteControl, Warning, "Could not resolve object property \"%ls\" in object \"%ls\": %ls", *Field->FieldName.ToString(), *FieldBoundObject->GetPathName(), *ErrorText)
36 Возвращает false
```

<a id="sym-892644"></a>

## FRCPropertyIdWrapper::FRCPropertyIdWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 40 · function

```
FRCPropertyIdWrapper::FRCPropertyIdWrapper(const TSharedRef<FRemoteControlProperty> & InRCProperty)
```

AST · строки 40–52

```
42 Записывает в EntityId значение InRCProperty->GetId()
44 Записывает в PropertyId значение InRCProperty->PropertyId
45 Если (FProperty* Property = InRCProperty->GetProperty())
47   Если (UObject* BoundObject = InRCProperty->GetBoundObject())
49     Вызывает UpdateTypes(InRCProperty, BoundObject, Property)
```

<a id="sym-892645"></a>

## FRCPropertyIdWrapper::GetEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 54 · function

```
const FGuid & FRCPropertyIdWrapper::GetEntityId() const
```

Границы Ctags · строки 54–57

```
56 Возвращает EntityId
```

<a id="sym-892646"></a>

## FRCPropertyIdWrapper::GetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 59 · function

```
FName FRCPropertyIdWrapper::GetPropertyId() const
```

AST · строки 59–62

```
61 Возвращает PropertyId
```

<a id="sym-892647"></a>

## FRCPropertyIdWrapper::SetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 64 · function

```
void FRCPropertyIdWrapper::SetPropertyId(FName InNewPropertyId)
```

Выполняет присваивание PropertyId из InNewPropertyId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в PropertyId значение InNewPropertyId
```

<a id="sym-892648"></a>

## FRCPropertyIdWrapper::GetSuperType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 69 · function

```
const FName & FRCPropertyIdWrapper::GetSuperType() const
```

Границы Ctags · строки 69–72

```
71 Возвращает SuperType
```

<a id="sym-892649"></a>

## FRCPropertyIdWrapper::GetSubType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 74 · function

```
const FName & FRCPropertyIdWrapper::GetSubType() const
```

Границы Ctags · строки 74–77

```
76 Возвращает SubType
```

<a id="sym-892650"></a>

## FRCPropertyIdWrapper::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 79 · function

```
bool FRCPropertyIdWrapper::IsValid() const
```

AST · строки 79–82

```
81 Возвращает EntityId.IsValid() && (!SuperType.IsNone() || !SubType.IsNone())
```

<a id="sym-892651"></a>

## FRCPropertyIdWrapper::IsValidPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 84 · function

```
bool FRCPropertyIdWrapper::IsValidPropertyId() const
```

Результат определяет оператор != для левого операнда PropertyId и правого операнда NAME_None.

AST · строки 84–87

```
86 Возвращает PropertyId != NAME_None
```

<a id="sym-892652"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 89 · function

```
uint32 GetTypeHash(const FRCPropertyIdWrapper & Wrapper)
```

Возвращает результат GetTypeHash с аргументами Wrapper.EntityId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает GetTypeHash(Wrapper.EntityId)
```

<a id="sym-892653"></a>

## FRCPropertyIdWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 94 · function

```
bool FRCPropertyIdWrapper::operator ==(const FGuid & WrappedId) const
```

AST · строки 94–101

```
96 Если (!IsValid())
98   Возвращает false
100 Возвращает EntityId == WrappedId
```

<a id="sym-892654"></a>

## FRCPropertyIdWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 103 · function

```
bool FRCPropertyIdWrapper::operator ==(const FRCPropertyIdWrapper & Other) const
```

AST · строки 103–110

```
105 Если (IsValid() && Other.IsValid())
107   Возвращает EntityId == Other.EntityId
109 Возвращает false
```

<a id="sym-892655"></a>

## FRCPropertyIdWrapper::UpdateTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 112 · function

```
void FRCPropertyIdWrapper::UpdateTypes(const TSharedRef<FRemoteControlProperty> & InRCProperty,UObject * InOwner,FProperty * InProperty)
```

AST · строки 112–132

```
114 Записывает в SuperType значение NAME_None
115 Записывает в SubType значение NAME_None
117 Объявляет — const TSharedPtr<IPropertyIdHandler> PropertyIdHandler = IRemoteControlModule::Get().GetPropertyIdHandlerFor(InProperty);
118 Если (!PropertyIdHandler.IsValid())
120   Завершает вызов без значения
123 Записывает в SuperType значение PropertyIdHandler->GetPropertySuperTypeName(InProperty)
124 Объявляет — const EPropertyBagPropertyType PropertyType = PropertyIdHandler->GetPropertyType(InProperty);
126 Если (PropertyType == EPropertyBagPropertyType::Enum || PropertyType == EPropertyBagPropertyType::Object || PropertyType == EPropertyBagPropertyType::Struct)
130   Записывает в SubType значение PropertyIdHandler->GetPropertySubTypeName(InProperty)
```

<a id="sym-892656"></a>

## URemoteControlPropertyIdRegistry::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 134 · function

```
void URemoteControlPropertyIdRegistry::Initialize()
```

AST · строки 134–150

```
136 Объявляет — URemoteControlPreset* SourcePreset = GetSourcePreset();
137 Если (!SourcePreset)
139   Завершает вызов без значения
142 Вызывает IdentifiedFields.Reset()
143 Перебор — for (TWeakPtr<FRemoteControlEntity> RCEntity : SourcePreset->GetExposedEntities())
145   Если (const TSharedPtr<FRemoteControlField> RCField = StaticCastSharedPtr<FRemoteControlField>(RCEntity.Pin()))
147     Вызывает AddIdentifiedField(RCField.ToSharedRef())
```

<a id="sym-892657"></a>

## URemoteControlPropertyIdRegistry::GetSourcePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 152 · function

```
URemoteControlPreset * URemoteControlPropertyIdRegistry::GetSourcePreset() const
```

AST · строки 152–155

```
154 Возвращает GetTypedOuter<URemoteControlPreset>()
```

<a id="sym-892658"></a>

## URemoteControlPropertyIdRegistry::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 158 · function

```
void URemoteControlPropertyIdRegistry::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 158–162

```
160 Вызывает UObject::PostEditChangeProperty(InPropertyChangedEvent)
161 Вызывает Initialize()
```

<a id="sym-892659"></a>

## URemoteControlPropertyIdRegistry::PerformChainReaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 165 · function

```
void URemoteControlPropertyIdRegistry::PerformChainReaction(const FRemoteControlPropertyIdArgs & InArgs)
```

AST · строки 165–260

```
167 Объявляет — URemoteControlPreset* SourcePreset = GetSourcePreset();
168 Если (!IsValid(SourcePreset))
170   Завершает вызов без значения
173 Объявляет — TSet<FGuid> TargetProperties;
175 Вызывает Algo::TransformIf(IdentifiedFields, TargetProperties, [InArgs](const FRCPropertyIdWrapper& Wrapper) { return Wrapper.IsValid() && Wrapper.GetPropertyId() == InArgs.PropertyId && Wrapper.GetSuperType() == InArgs.SuperType && Wrapper.GetSubType() == InArgs.SubType; }, [](const FRCPropertyIdWrapper& Wrapper) { return Wrapper.GetEntityId(); } )
189 Перебор — for (const FGuid& TargetProperty : TargetProperties)
191   Если (TSharedPtr<FRemoteControlProperty> TargetRCProperty = SourcePreset->GetExposedEntity<FRemoteControlProperty>(TargetProperty).Pin())
193     Объявляет — const TObjectPtr<URCVirtualPropertySelfContainer>* RealPropContainer = InArgs.RealProperties.Find(TargetRCProperty->GetId());
194     Если (!RealPropContainer)
196       Переходит к следующей итерации — continue;
199     Объявляет — TObjectPtr<URCVirtualPropertySelfContainer> VirtualProperty = InArgs.VirtualProperty;
200     Если (!VirtualProperty)
202       Переходит к следующей итерации — continue;
206     Если ((*RealPropContainer)->GetValueType() == VirtualProperty->GetValueType())
209       Если ((*RealPropContainer)->IsColorType() && VirtualProperty->IsLinearColorType())
211         Объявляет — FLinearColor LinearColor;
212         Вызывает VirtualProperty->GetValueLinearColor(LinearColor)
213         Объявляет — FColor ValueToAssign = LinearColor.ToFColor(true);
214         Вызывает (*RealPropContainer)->SetValueColor(ValueToAssign)
216       Иначе
218         Вызывает (*RealPropContainer)->UpdateValueWithProperty(InArgs.VirtualProperty)
221     Иначе
221       Если ((*RealPropContainer)->GetValueType() == EPropertyBagPropertyType::Float && VirtualProperty->GetValueType() == EPropertyBagPropertyType::Double)
225         Объявляет — double Double;
226         Вызывает VirtualProperty->GetValueDouble(Double)
227         Объявляет — float ValueToAssign = Double;
228         Вызывает (*RealPropContainer)->SetValueFloat(ValueToAssign)
232     Объявляет — FRCObjectReference ObjectRef;
233     Записывает в ObjectRef.Property значение TargetRCProperty->GetProperty()
234     Записывает в ObjectRef.Access значение ERCAccess::WRITE_ACCESS
235     Записывает в ObjectRef.PropertyPathInfo значение TargetRCProperty->FieldPathInfo.ToString()
237     Перебор — for (UObject* Object : TargetRCProperty->GetBoundObjects())
239       Если (IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef))
241         Объявляет — TArray<uint8> Buffer;
242         Объявляет — FMemoryWriter Writer(Buffer);
244         Объявляет — FCborStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
246         Объявляет — FStructSerializerPolicies Policies;
247         Записывает в Policies.MapSerialization значение EStructSerializerMapPolicies::Array
249         Вызывает (*RealPropContainer)->SerializeToBackend(SerializerBackend)
252         Объявляет — FMemoryReader Reader(Buffer);
253         Объявляет — FCborStructDeserializerBackend DeserializerBackend(Reader);
255         Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Cbor, Buffer)
```

<a id="sym-892660"></a>

## URemoteControlPropertyIdRegistry::PerformChainReaction::__anond95cbb3e0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 177 · function

```
URemoteControlPropertyIdRegistry::PerformChainReaction::__anond95cbb3e0102(const FRCPropertyIdWrapper& Wrapper)
```

Лямбда AST · строки 177–182

```
176 Захват лямбды — [InArgs]
178 Возвращает Wrapper.IsValid() && Wrapper.GetPropertyId() == InArgs.PropertyId && Wrapper.GetSuperType() == InArgs.SuperType && Wrapper.GetSubType() == InArgs.SubType
```

<a id="sym-892661"></a>

## URemoteControlPropertyIdRegistry::PerformChainReaction::__anond95cbb3e0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 184 · function

```
URemoteControlPropertyIdRegistry::PerformChainReaction::__anond95cbb3e0202(const FRCPropertyIdWrapper& Wrapper)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — []
185 Возвращает Wrapper.GetEntityId()
```

<a id="sym-892662"></a>

## URemoteControlPropertyIdRegistry::AddIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 262 · function

```
void URemoteControlPropertyIdRegistry::AddIdentifiedField(const TSharedRef<FRemoteControlField> & InFieldToIdentify)
```

AST · строки 262–281

```
264 Если (InFieldToIdentify->FieldType == EExposedFieldType::Property)
266   Если (const TSharedPtr<FRemoteControlProperty> RCProperty = StaticCastSharedRef<FRemoteControlProperty>(InFieldToIdentify))
268     Если (RCProperty->IsEditable())
270       Объявляет — FRCPropertyIdWrapper Wrapper{ RCProperty.ToSharedRef() };
271       Если (Wrapper.IsValid())
273         Ветка препроцессора — #if WITH_EDITOR
274           Вызывает Modify()
276         Вызывает IdentifiedFields.Add(MoveTemp(Wrapper))
```

<a id="sym-892663"></a>

## URemoteControlPropertyIdRegistry::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 283 · function

```
bool URemoteControlPropertyIdRegistry::IsEmpty() const
```

Возвращает результат IdentifiedFields.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает IdentifiedFields.IsEmpty()
```

<a id="sym-892664"></a>

## URemoteControlPropertyIdRegistry::UpdateIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 288 · function

```
void URemoteControlPropertyIdRegistry::UpdateIdentifiedField(const TSharedRef<FRemoteControlField> & InFieldToIdentify)
```

AST · строки 288–299

```
290 Если (InFieldToIdentify->FieldType == EExposedFieldType::Property)
292   Объявляет — const uint32 Hash = GetTypeHash(InFieldToIdentify->GetId());
293   Если (FRCPropertyIdWrapper* Wrapper = IdentifiedFields.FindByHash(Hash, InFieldToIdentify->GetId()))
295     Вызывает Wrapper->SetPropertyId(InFieldToIdentify->PropertyId)
296     Вызывает OnPropertyIdUpdated().Broadcast()
```

<a id="sym-892665"></a>

## URemoteControlPropertyIdRegistry::RemoveIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 301 · function

```
void URemoteControlPropertyIdRegistry::RemoveIdentifiedField(const FGuid & InEntityId)
```

AST · строки 301–312

```
303 Объявляет — const uint32 Hash = GetTypeHash(InEntityId);
305 Если (IdentifiedFields.ContainsByHash(Hash, InEntityId))
307   Ветка препроцессора — #if WITH_EDITOR
308     Вызывает Modify()
310   Вызывает IdentifiedFields.RemoveByHash(Hash, InEntityId)
```

<a id="sym-892666"></a>

## URemoteControlPropertyIdRegistry::GetFieldIdsNameList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 314 · function

```
TSet<FName> URemoteControlPropertyIdRegistry::GetFieldIdsNameList() const
```

AST · строки 314–325

```
316 Объявляет — TSet<FName> OutIds;
317 Перебор — for (FRCPropertyIdWrapper Field : IdentifiedFields)
319   Если (Field.IsValidPropertyId())
321     Вызывает OutIds.Add(Field.GetPropertyId())
324 Возвращает OutIds
```

<a id="sym-892667"></a>

## URemoteControlPropertyIdRegistry::GetFullPropertyIdsNamePossibilitiesList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 327 · function

```
TSet<FName> URemoteControlPropertyIdRegistry::GetFullPropertyIdsNamePossibilitiesList() const
```

AST · строки 327–339

```
329 Объявляет — TSet<FName> InitialIdsList = GetFieldIdsNameList();
330 Объявляет — TSet<FName> OutIds;
332 Перебор — for (const FName& Id : InitialIdsList)
334   Вызывает OutIds.Append(GetPossiblePropertyIds(Id))
337 Вызывает OutIds.Sort(FNameLexicalLess())
338 Возвращает OutIds
```

<a id="sym-892668"></a>

## URemoteControlPropertyIdRegistry::GetEntityIdsForPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 341 · function

```
TSet<FGuid> URemoteControlPropertyIdRegistry::GetEntityIdsForPropertyId(const FName & InPropertyId) const
```

AST · строки 341–356

```
343 Объявляет — TSet<FGuid> OutEntityIds;
344 Если (InPropertyId == NAME_None)
346   Возвращает OutEntityIds
348 Перебор — for (FRCPropertyIdWrapper Wrappers : IdentifiedFields)
350   Если (Wrappers.GetPropertyId() == InPropertyId)
352     Вызывает OutEntityIds.Add(Wrappers.GetEntityId())
355 Возвращает OutEntityIds
```

<a id="sym-892669"></a>

## URemoteControlPropertyIdRegistry::GetEntityIdsList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 358 · function

```
TSet<FGuid> URemoteControlPropertyIdRegistry::GetEntityIdsList()
```

AST · строки 358–369

```
360 Объявляет — TSet<FGuid> OutIds;
361 Перебор — for (FRCPropertyIdWrapper Field : IdentifiedFields)
363   Если (Field.IsValidPropertyId())
365     Вызывает OutIds.Add(Field.GetEntityId())
368 Возвращает OutIds
```

<a id="sym-892670"></a>

## URemoteControlPropertyIdRegistry::Contains

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 371 · function

```
bool URemoteControlPropertyIdRegistry::Contains(FName InContainerPropertyId,FName InTargetPropertyId) const
```

AST · строки 371–380

```
373 Если (InContainerPropertyId == InTargetPropertyId)
375   Возвращает true
378 Объявляет — const TSet<FName> PossibilitiesSecond = GetPossiblePropertyIds(InContainerPropertyId);
379 Возвращает PossibilitiesSecond.Contains(InTargetPropertyId)
```

<a id="sym-892671"></a>

## URemoteControlPropertyIdRegistry::GetPossiblePropertyIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 382 · function

```
TSet<FName> URemoteControlPropertyIdRegistry::GetPossiblePropertyIds(FName InPropId) const
```

AST · строки 382–403

```
384 Объявляет — TSet<FName> OutPossibleIds;
387 Вызывает OutPossibleIds.Add(InPropId)
388 Объявляет — const FString FullPropId = InPropId.ToString();
391 Объявляет — FString PossibleId;
392 Объявляет — TArray<FString> PossibleSubIds;
393 Вызывает FullPropId.ParseIntoArray(PossibleSubIds, TEXT("."))
395 Перебор — for (const FString& SubId : PossibleSubIds)
397   Вызывает PossibleId.Append(SubId)
398   Вызывает OutPossibleIds.Add(FName(PossibleId))
399   Вызывает PossibleId.AppendChar('.')
402 Возвращает OutPossibleIds
```

<a id="sym-892672"></a>

## URemoteControlPropertyIdRegistry::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlPropertyIdRegistry.cpp, строка 405 · function

```
void URemoteControlPropertyIdRegistry::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 405–429

```
407 Объявляет — bool bNeedsRehash = false;
408 Перебор — for (FRCPropertyIdWrapper& PropertyId : IdentifiedFields)
410   Если (const FGuid* FoundNewId = InEntityIdMap.Find(PropertyId.GetEntityId()))
412     Записывает в PropertyId.EntityId значение *FoundNewId
413     Записывает в bNeedsRehash значение true
417 Если (bNeedsRehash)
419   Объявляет — TSet<FRCPropertyIdWrapper> RehashedIdentifiedFields;
420   Вызывает RehashedIdentifiedFields.Reserve(IdentifiedFields.Num())
422   Перебор — for (FRCPropertyIdWrapper& Wrapper : IdentifiedFields)
424     Вызывает RehashedIdentifiedFields.Add(FRCPropertyIdWrapper(Wrapper))
427   Записывает в IdentifiedFields значение MoveTemp(RehashedIdentifiedFields)
```

<a id="sym-892673"></a>

## UE::RemoteControl::Private::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 23 · function

```
void UE::RemoteControl::Private::WritePropertyValue(FCborWriter & InCborWriter,FProperty * InProperty,const ValueType & Value,bool bWriteName=true)
```

AST · строки 23–30

```
25 Если (bWriteName)
27   Вызывает InCborWriter.WriteValue(InProperty->GetName())
29 Вызывает InCborWriter.WriteValue(Value)
```

<a id="sym-892674"></a>

## UE::RemoteControl::Private::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 35 · function

```
void UE::RemoteControl::Private::WritePropertyValue(FCborWriter & InCborWriter,FProperty * InProperty,const FName & Value,bool bWriteName)
```

AST · строки 35–42

```
37 Если (bWriteName)
39   Вызывает InCborWriter.WriteValue(InProperty->GetName())
41 Вызывает InCborWriter.WriteValue(Value.ToString())
```

<a id="sym-892675"></a>

## UE::RemoteControl::Private::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 47 · function

```
void UE::RemoteControl::Private::WritePropertyValue(FCborWriter & InCborWriter,FProperty * InProperty,const FText & Value,bool bWriteName)
```

AST · строки 47–54

```
49 Если (bWriteName)
51   Вызывает InCborWriter.WriteValue(InProperty->GetName())
53 Вызывает InCborWriter.WriteValue(Value.ToString())
```

<a id="sym-892676"></a>

## UE::RemoteControl::Private::WriteProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 58 · function

```
bool UE::RemoteControl::Private::WriteProperty(FRemoteControlProtocolEntity * Entity,FProperty * InProperty,FProperty * OuterProperty,TArray<FRemoteControlProtocolEntity::FRangeMappingData> & InRangeMappingBuffers,ProtocolValueType InProtocolValue,FCborWriter & InCborWriter,int32 InArrayIndex=0)
```

AST с фрагментами · строки 58–207

```
60 Объявляет — using namespace UE::RemoteControl;
62 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Value nested in Array/Set (except single element) or map as array or as root const bool bIsInArray = OuterProperty != nullptr && (InProperty->ArrayDim > 1 || OuterProperty->GetClass() == FArrayProperty::StaticClass() || OuterProperty->GetClass() == FSetProperty::StaticClass() || OuterProperty->GetClass() == FMapProperty::StaticClass());
71 Объявляет — bool bSuccess = false;
72 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
74   Объявляет — bool bBoolValue = false;
75   Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, BoolProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, bBoolValue, InArrayIndex)
76   Записывает в bBoolValue значение StaticCast<uint8>(bBoolValue) > 0
77   Вызывает WritePropertyValue(InCborWriter, InProperty, bBoolValue, !bIsInArray)
79 Иначе
79   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
81     Если (CastField<FFloatProperty>(InProperty))
83       Объявляет — float FloatValue = 0.f;
84       Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, FloatValue, InArrayIndex)
85       Вызывает WritePropertyValue(InCborWriter, InProperty, FloatValue, !bIsInArray)
87     Иначе
87       Если (CastField<FDoubleProperty>(InProperty))
89         Объявляет — double DoubleValue = 0.0;
90         Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, DoubleValue, InArrayIndex)
91         Вызывает WritePropertyValue(InCborWriter, InProperty, DoubleValue, !bIsInArray)
93       Иначе
93         Если (NumericProperty->IsInteger() && !NumericProperty->IsEnum())
95           Если (FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
97             Объявляет — uint8 IntValue = 0;
98             Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
99             Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
101           Иначе
101             Если (FIntProperty* IntProperty = CastField<FIntProperty>(InProperty))
103               Объявляет — int IntValue = 0;
104               Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
105               Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
107             Иначе
107               Если (FUInt32Property* UInt32Property = CastField<FUInt32Property>(InProperty))
109                 Объявляет — uint32 IntValue = 0;
110                 Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
111                 Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
113               Иначе
113                 Если (FInt16Property* Int16Property = CastField<FInt16Property>(InProperty))
115                   Объявляет — int16 IntValue = 0;
116                   Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
117                   Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
119                 Иначе
119                   Если (FUInt16Property* FInt16Property = CastField<FUInt16Property>(InProperty))
121                     Объявляет — uint16 IntValue = 0;
122                     Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
123                     Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
125                   Иначе
125                     Если (FInt64Property* Int64Property = CastField<FInt64Property>(InProperty))
127                       Объявляет — int64 IntValue = 0;
128                       Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
129                       Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
131                     Иначе
131                       Если (FUInt64Property* FInt64Property = CastField<FUInt64Property>(InProperty))
133                         Объявляет — uint64 IntValue = 0;
134                         Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
135                         Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
137                       Иначе
137                         Если (FInt8Property* Int8Property = CastField<FInt8Property>(InProperty))
139                           Объявляет — int8 IntValue = 0;
140                           Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
141                           Вызывает WritePropertyValue(InCborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
145   Иначе
145     Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
147       Если (!bIsInArray)
149         Вызывает InCborWriter.WriteValue(StructProperty->GetName())
152       Вызывает InCborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
154       Объявляет — bool bStructSuccess = true;
155       Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
157         Объявляет — TArray<FRemoteControlProtocolEntity::FRangeMappingData> RangeMappingBuffers;
158         Вызывает RangeMappingBuffers.Reserve(InRangeMappingBuffers.Num())
160         Объявляет — FProperty* InnerProperty = *It;
161         Перебор — for (const FRemoteControlProtocolEntity::FRangeMappingData& RangePair : InRangeMappingBuffers)
163           Объявляет — const uint8* DataInContainer = StructProperty->ContainerPtrToValuePtr<const uint8>(RangePair.Mapping.GetData(), InArrayIndex);
164           Объявляет — const uint8* DataInStruct = InnerProperty->ContainerPtrToValuePtr<const uint8>(DataInContainer);
165           Вызывает RangeMappingBuffers.Emplace(RangePair.Range, DataInStruct, InnerProperty->GetSize(), 1)
168         Обновляет bStructSuccess операцией &= с WriteProperty(Entity, InnerProperty, StructProperty, RangeMappingBuffers, InProtocolValue, InCborWriter, InArrayIndex)
171       Записывает в bSuccess значение bStructSuccess
172       Вызывает InCborWriter.WriteContainerEnd()
175     Иначе
175       Если (FStrProperty* StrProperty = CastField<FStrProperty>(InProperty))
177         Объявляет — FString StringValue;
178         Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, StrProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, StringValue, InArrayIndex)
179         Вызывает WritePropertyValue(InCborWriter, InProperty, StringValue, !bIsInArray)
181       Иначе
181         Если (FNameProperty* NameProperty = CastField<FNameProperty>(InProperty))
183           Объявляет — FName NameValue;
184           Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NameProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, NameValue, InArrayIndex)
185           Вызывает WritePropertyValue(InCborWriter, InProperty, NameValue, !bIsInArray)
187         Иначе
187           Если (FTextProperty* TextProperty = CastField<FTextProperty>(InProperty))
189             Объявляет — FText TextValue;
190             Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, TextProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, TextValue, InArrayIndex)
191             Вызывает WritePropertyValue(InCborWriter, InProperty, TextValue, !bIsInArray)
194 Ветка препроцессора — #if !UE_BUILD_SHIPPING && UE_BUILD_DEBUG
195   Если (!bSuccess)
197     Если (RemoteControlTypeUtilities::IsSupportedMappingType(InProperty))
199       Вызывает UE_LOGF(LogRemoteControl, Error, "Property type %ls is supported for mapping, but unhandled in EntityInterpolation::WriteProperty", *InProperty->GetClass()->GetName())
204 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bSuccess;
```

<a id="sym-892677"></a>

## UE::RemoteControl::Private::ApplyProtocolValueToProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 211 · function

```
bool UE::RemoteControl::Private::ApplyProtocolValueToProperty(FRemoteControlProtocolEntity * Entity,FProperty * InProperty,ProtocolValueType InProtocolValue,TArray<FRemoteControlProtocolEntity::FRangeMappingData> & InRangeMappingBuffers,FCborWriter & InCborWriter)
```

AST с фрагментами · строки 211–295

```
213 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS using namespace UE::RemoteControl;
217 Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
219   Объявляет — UScriptStruct* ScriptStruct = StructProperty->Struct;
221   Вызывает InCborWriter.WriteValue(StructProperty->GetName())
222   Вызывает InCborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
224   Объявляет — bool bStructSuccess = true;
225   Цикл — for (TFieldIterator<FProperty> It(ScriptStruct); It; ++It)
227     Обновляет bStructSuccess операцией &= с WriteProperty(Entity, *It, StructProperty, InRangeMappingBuffers, InProtocolValue, InCborWriter)
230   Вызывает InCborWriter.WriteContainerEnd()
232   Возвращает bStructSuccess
237 Иначе
237   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
239     Объявляет — FProperty* InnerProperty = ArrayProperty->Inner;
241     Вызывает InCborWriter.WriteValue(ArrayProperty->GetName())
242     Вызывает InCborWriter.WriteContainerStart(ECborCode::Array, -1/*Indefinite*/)
244     Объявляет — bool bArraySuccess = true;
247     Объявляет — const FRemoteControlProtocolEntity::FRangeMappingData* ElementWithSmallestNum = Algo::MinElementBy(InRangeMappingBuffers, [](const FRemoteControlProtocolEntity::FRangeMappingData& RangePair) { return RangePair.NumElements; });
253     Если (ElementWithSmallestNum == nullptr)
255       Возвращает false
258     Цикл — for (auto ArrayIndex = 0; ArrayIndex < ElementWithSmallestNum->NumElements; ++ArrayIndex)
260       Обновляет bArraySuccess операцией &= с WriteProperty(Entity, InnerProperty, ArrayProperty, InRangeMappingBuffers, InProtocolValue, InCborWriter, ArrayIndex)
263     Вызывает InCborWriter.WriteContainerEnd()
265     Возвращает bArraySuccess
269   Иначе
269     Если (FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
271       Вызывает UE_LOGF(LogRemoteControl, Warning, "MapProperty not supported")
272       Возвращает false
276     Иначе
276       Если (FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
278         Вызывает UE_LOGF(LogRemoteControl, Warning, "SetProperty not supported")
279         Возвращает false
283       Иначе
283         Если (InProperty->ArrayDim > 1)
285           Вызывает UE_LOGF(LogRemoteControl, Warning, "Static arrays not supported")
286           Возвращает false
290         Иначе
292           Возвращает WriteProperty(Entity, InProperty, nullptr, InRangeMappingBuffers, InProtocolValue, InCborWriter)
294 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-892678"></a>

## UE::RemoteControl::Private::ApplyProtocolValueToProperty::__anonc9584fc00102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 248 · function

```
UE::RemoteControl::Private::ApplyProtocolValueToProperty::__anonc9584fc00102(const FRemoteControlProtocolEntity::FRangeMappingData& RangePair)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — []
249 Возвращает RangePair.NumElements
```

<a id="sym-892679"></a>

## FRemoteControlProtocolMapping::FRemoteControlProtocolMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 299 · function

```
FRemoteControlProtocolMapping::FRemoteControlProtocolMapping(FProperty * InProperty,uint8 InRangeValueSize,const FGuid & InMappingId)
```

AST · строки 299–325

```
300 Инициализирует — : Id(InMappingId)
302 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
304   Вызывает InterpolationMappingPropertyData.AddZeroed(sizeof(bool))
306 Иначе
306   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
308     Вызывает InterpolationMappingPropertyData.AddZeroed(NumericProperty->GetElementSize())
310   Иначе
310     Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
312       Объявляет — UScriptStruct* ScriptStruct = StructProperty->Struct;
314       Вызывает InterpolationMappingPropertyData.AddZeroed(ScriptStruct->GetStructureSize())
315       Вызывает ScriptStruct->InitializeStruct(InterpolationMappingPropertyData.GetData())
317     Иначе
319       Вызывает InterpolationMappingPropertyData.AddZeroed(1)
322 Вызывает InterpolationRangePropertyData.SetNumZeroed(InRangeValueSize)
324 Записывает в BoundPropertyPath значение InProperty
```

<a id="sym-892680"></a>

## FRemoteControlProtocolMapping::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 327 · function

```
bool FRemoteControlProtocolMapping::operator ==(const FRemoteControlProtocolMapping & InProtocolMapping) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InProtocolMapping.Id.

AST · строки 327–330

```
329 Возвращает Id == InProtocolMapping.Id
```

<a id="sym-892681"></a>

## FRemoteControlProtocolMapping::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 332 · function

```
bool FRemoteControlProtocolMapping::operator ==(FGuid InProtocolMappingId) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InProtocolMappingId.

AST · строки 332–335

```
334 Возвращает Id == InProtocolMappingId
```

<a id="sym-892682"></a>

## FRemoteControlProtocolMapping::GetMappingPropertyAsStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 337 · function

```
TSharedPtr<FStructOnScope> FRemoteControlProtocolMapping::GetMappingPropertyAsStructOnScope()
```

AST · строки 337–349

```
339 Если (FStructProperty* StructProperty = CastField<FStructProperty>(BoundPropertyPath.Get()))
341   Объявляет — UScriptStruct* ScriptStruct = StructProperty->Struct;
342   Вызывает check(InterpolationMappingPropertyData.Num() && InterpolationMappingPropertyData.Num() == ScriptStruct->GetStructureSize())
344   Возвращает MakeShared<FStructOnScope>(ScriptStruct, InterpolationMappingPropertyData.GetData())
347 Вызывает ensure(false)
348 Возвращает nullptr
```

<a id="sym-892683"></a>

## FRemoteControlProtocolMapping::PropertySizeMatchesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 351 · function

```
bool FRemoteControlProtocolMapping::PropertySizeMatchesData(const TArray<uint8> & InSource,const FName & InPropertyTypeName)
```

AST · строки 351–379

```
353 Объявляет — const int32 SourceNum = InSource.Num();
354 Если (InPropertyTypeName == NAME_ByteProperty || InPropertyTypeName == NAME_BoolProperty)
357   Возвращает SourceNum == sizeof(uint8)
359 Иначе
359   Если (InPropertyTypeName == NAME_UInt16Property || InPropertyTypeName == NAME_Int16Property)
362     Возвращает SourceNum == sizeof(uint16)
364   Иначе
364     Если (InPropertyTypeName == NAME_UInt32Property || InPropertyTypeName == NAME_Int32Property || InPropertyTypeName == NAME_FloatProperty)
368       Возвращает SourceNum == sizeof(uint32)
370     Иначе
370       Если (InPropertyTypeName == NAME_UInt64Property || InPropertyTypeName == NAME_Int64Property || InPropertyTypeName == NAME_DoubleProperty)
374         Возвращает SourceNum == sizeof(uint64)
378 Возвращает false
```

<a id="sym-892684"></a>

## FRemoteControlProtocolMapping::RefreshCachedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 381 · function

```
void FRemoteControlProtocolMapping::RefreshCachedData(const FName & InRangePropertyTypeName)
```

AST · строки 381–451

```
388 Если (InRangePropertyTypeName != NAME_None)
390   Если (!PropertySizeMatchesData(InterpolationRangePropertyData, InRangePropertyTypeName))
392     Если (InRangePropertyTypeName.ToString().Contains(TEXT("Int")))
395       Если (InRangePropertyTypeName == NAME_UInt32Property)
397         Объявляет — uint32 CachedRangeValue = 0;
398         Если (InterpolationRangePropertyData.Num() == 1)
400           Объявляет — uint8* StoredRangeValue = reinterpret_cast<uint8*>(InterpolationRangePropertyData.GetData());
401           Если (StoredRangeValue != nullptr)
403             Записывает в CachedRangeValue значение static_cast<uint32>(*StoredRangeValue)
406         Иначе
406           Если (InterpolationRangePropertyData.Num() == 2)
408             Объявляет — uint16* StoredRangeValue = reinterpret_cast<uint16*>(InterpolationRangePropertyData.GetData());
409             Если (StoredRangeValue != nullptr)
411               Записывает в CachedRangeValue значение static_cast<uint32>(*StoredRangeValue)
414           Иначе
414             Если (InterpolationRangePropertyData.Num() == 8)
416               Объявляет — uint64* StoredRangeValue = reinterpret_cast<uint64*>(InterpolationRangePropertyData.GetData());
417               Если (StoredRangeValue != nullptr)
419                 Записывает в CachedRangeValue значение static_cast<uint32>(*StoredRangeValue)
423         Вызывает InterpolationRangePropertyDataCache.SetNumZeroed(sizeof(uint32))
424         Записывает в *reinterpret_cast<uint32*>(InterpolationRangePropertyDataCache.GetData()) значение CachedRangeValue
428   Иначе
430     Записывает в InterpolationRangePropertyDataCache значение InterpolationRangePropertyData
434 Объявляет — FProperty* Property = CastField<FProperty>(BoundPropertyPath.Get());
435 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
437   Объявляет — const RemoteControlPropertyUtilities::FRCPropertyVariant Src{StructProperty, InterpolationMappingPropertyData, InterpolationMappingPropertyElementNum};
438   Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{StructProperty, InterpolationMappingPropertyDataCache};
439   Вызывает RemoteControlPropertyUtilities::Deserialize<FStructProperty>(Src, Dst)
441 Иначе
441   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
443     Объявляет — const RemoteControlPropertyUtilities::FRCPropertyVariant Src{ArrayProperty, InterpolationMappingPropertyData, InterpolationMappingPropertyElementNum};
444     Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{ArrayProperty, InterpolationMappingPropertyDataCache};
445     Вызывает RemoteControlPropertyUtilities::Deserialize<FArrayProperty>(Src, Dst)
447   Иначе
449     Записывает в InterpolationMappingPropertyDataCache значение InterpolationMappingPropertyData
```

<a id="sym-892685"></a>

## FRemoteControlProtocolEntity::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 453 · function

```
void FRemoteControlProtocolEntity::Init(URemoteControlPreset * InOwner,FGuid InPropertyId)
```

AST · строки 453–457

```
455 Записывает в Owner значение InOwner
456 Записывает в PropertyId значение MoveTemp(InPropertyId)
```

<a id="sym-892686"></a>

## FRemoteControlProtocolEntity::GetRangePropertySize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 459 · function

```
uint8 FRemoteControlProtocolEntity::GetRangePropertySize() const
```

AST · строки 459–502

```
461 Если (const EName* PropertyType = GetRangePropertyName().ToEName())
463   Выбор ветви — switch (*PropertyType)
465     Ветка NAME_Int8Property
466       Возвращает sizeof(int8)
468     Ветка NAME_Int16Property
469       Возвращает sizeof(int16)
471     Ветка NAME_IntProperty
472       Возвращает sizeof(int32)
474     Ветка NAME_Int64Property
475       Возвращает sizeof(int64)
477     Ветка NAME_ByteProperty
478       Возвращает sizeof(uint8)
480     Ветка NAME_UInt16Property
481       Возвращает sizeof(uint16)
483     Ветка NAME_UInt32Property
484       Возвращает sizeof(uint32)
486     Ветка NAME_UInt64Property
487       Возвращает sizeof(uint64)
489     Ветка NAME_FloatProperty
490       Возвращает sizeof(float)
492     Ветка NAME_DoubleProperty
493       Возвращает sizeof(double)
495     Ветка default
496       Выходит из ближайшего цикла или switch — break;
500 Вызывает checkNoEntry()
501 Возвращает 0
```

<a id="sym-892687"></a>

## FRemoteControlProtocolEntity::GetRangePropertyMaxValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 504 · function

```
const FString & FRemoteControlProtocolEntity::GetRangePropertyMaxValue() const
```

Границы Ctags · строки 504–509

```
507 Объявляет — static FString Empty = "";
508 Возвращает Empty
```

<a id="sym-892688"></a>

## FRemoteControlProtocolEntity::ApplyProtocolValueToProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 511 · function

```
bool FRemoteControlProtocolEntity::ApplyProtocolValueToProperty(const double InProtocolValue)
```

AST с фрагментами · строки 511–604

```
515 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Mappings.Num() <= 1)
518 Вызывает UE_LOGF(LogRemoteControl, Warning, "Binding doesn't container any range mappings.")
519 Возвращает true
522 Объявляет — URemoteControlPreset* Preset = Owner.Get();
523 Если (!Preset)
525   Возвращает false
528 Объявляет — TSharedPtr<FRemoteControlProperty> RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(PropertyId).Pin();
529 Если (!RemoteControlProperty.IsValid())
531   Возвращает false
534 Если (!RemoteControlProperty->IsBound())
536   Вызывает UE_LOGF(LogRemoteControl, Warning, "Entity isn't bound to any objects.")
537   Возвращает true
540 Если (RemoteControlProperty->GetActiveMasks() == ERCMask::NoMask)
542   Возвращает true
545 Объявляет — FProperty* Property = RemoteControlProperty->GetProperty();
546 Если (!Property)
548   Возвращает false
551 Если (!RemoteControlTypeUtilities::IsSupportedMappingType(Property))
553   Вызывает UE_LOGF(LogRemoteControl, Warning, "Property type %ls is unsupported for mapping.", *Property->GetClass()->GetName())
554   Возвращает true
557 Объявляет — FRCObjectReference ObjectRef;
558 Записывает в ObjectRef.Property значение Property
559 Записывает в ObjectRef.Access значение ERCAccess::WRITE_ACCESS
561 Объявляет — const ERCModifyOperationFlags ModifyOperationFlags = Preset->GetModifyOperationFlagsForProtocols();
562 Если (EnumHasAnyFlags(ModifyOperationFlags, ERCModifyOperationFlags::None))
564   Записывает в ObjectRef.Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
567 Записывает в ObjectRef.PropertyPathInfo значение RemoteControlProperty->FieldPathInfo.ToString()
569 Объявляет — bool bSuccess = true;
570 Перебор — for (UObject* Object : RemoteControlProperty->GetBoundObjects())
572   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
574   Объявляет — TSharedPtr<FRCMaskingOperation> MaskingOperation = MakeShared<FRCMaskingOperation>(ObjectRef.PropertyPathInfo, Object);
575   Если (OverridenMasks == static_cast<uint8>(ERCMask::NoMask))
577     Записывает в MaskingOperation->Masks значение RemoteControlProperty->GetActiveMasks()
579   Иначе
581     Записывает в MaskingOperation->Masks значение static_cast<ERCMask>(OverridenMasks)
585   Вызывает IRemoteControlModule::Get().PerformMasking(MaskingOperation.ToSharedRef())
588   Объявляет — TArray<uint8> InterpolatedBuffer;
589   Если (GetInterpolatedPropertyBuffer(Property, InProtocolValue, InterpolatedBuffer))
591     Объявляет — constexpr ERCModifyOperation ModifyOperation = ERCModifyOperation::EQUAL;
593     Объявляет — FMemoryReader MemoryReader(InterpolatedBuffer);
594     Объявляет — FCborStructDeserializerBackend CborStructDeserializerBackend(MemoryReader);
595     Обновляет bSuccess операцией &= с IRemoteControlModule::Get().SetObjectProperties(ObjectRef, CborStructDeserializerBackend, ERCPayloadType::Cbor, InterpolatedBuffer, ModifyOperation, ModifyOperationFlags)
598     Вызывает IRemoteControlModule::Get().PerformMasking(MaskingOperation.ToSharedRef())
601 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bSuccess;
```

<a id="sym-892689"></a>

## FRemoteControlProtocolEntity::ToggleBindingStatus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 606 · function

```
ERCBindingStatus FRemoteControlProtocolEntity::ToggleBindingStatus()
```

AST · строки 606–618

```
608 Если (BindingStatus == ERCBindingStatus::Awaiting)
610   Записывает в BindingStatus значение ERCBindingStatus::Bound
612 Иначе
612   Если (BindingStatus == ERCBindingStatus::Bound || BindingStatus == ERCBindingStatus::Unassigned)
614     Записывает в BindingStatus значение ERCBindingStatus::Awaiting
617 Возвращает BindingStatus
```

<a id="sym-892690"></a>

## FRemoteControlProtocolEntity::ResetDefaultBindingState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 620 · function

```
void FRemoteControlProtocolEntity::ResetDefaultBindingState()
```

Выполняет присваивание BindingStatus из ERCBindingStatus::Unassigned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 620–623

```
622 Записывает в BindingStatus значение ERCBindingStatus::Unassigned
```

<a id="sym-892691"></a>

## FRemoteControlProtocolEntity::ClearMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 625 · function

```
void FRemoteControlProtocolEntity::ClearMask(ERCMask InMaskBit)
```

AST · строки 625–628

```
627 Обновляет OverridenMasks операцией &= с ~static_cast<uint8>(InMaskBit)
```

<a id="sym-892692"></a>

## FRemoteControlProtocolEntity::EnableMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 630 · function

```
void FRemoteControlProtocolEntity::EnableMask(ERCMask InMaskBit)
```

AST · строки 630–633

```
632 Обновляет OverridenMasks операцией |= с static_cast<uint8>(InMaskBit)
```

<a id="sym-892693"></a>

## FRemoteControlProtocolEntity::HasMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 635 · function

```
bool FRemoteControlProtocolEntity::HasMask(ERCMask InMaskBit) const
```

AST · строки 635–638

```
637 Возвращает (OverridenMasks & static_cast<uint8>(InMaskBit)) != static_cast<uint8>(ERCMask::NoMask)
```

<a id="sym-892694"></a>

## FRemoteControlProtocolEntity::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 642 · function

```
const FName FRemoteControlProtocolEntity::GetPropertyName(const FName & ForColumnName)
```

AST · строки 642–652

```
644 Вызывает RegisterProperties()
646 Если (const FName* PropertyName = ColumnsToProperties.Find(ForColumnName))
648   Возвращает *PropertyName
651 Возвращает NAME_None
```

<a id="sym-892695"></a>

## FRemoteControlProtocolEntity::GetInterpolatedPropertyBuffer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 656 · function

```
bool FRemoteControlProtocolEntity::GetInterpolatedPropertyBuffer(FProperty * InProperty,double InProtocolValue,TArray<uint8> & OutBuffer)
```

AST с фрагментами · строки 656–716

```
660 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS using namespace UE::RemoteControl;
664 Вызывает OutBuffer.Empty()
666 Объявляет — TArray<FRemoteControlProtocolEntity::FRangeMappingData> RangeMappingBuffers = GetRangeMappingBuffers();
667 Объявляет — bool bSuccess = false;
670 Объявляет — FMemoryWriter MemoryWriter(OutBuffer);
671 Объявляет — FCborWriter CborWriter(&MemoryWriter);
672 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
675 Выбор ветви — switch (*GetRangePropertyName().ToEName())
677   Ветка NAME_Int8Property
678     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<int8>(InProtocolValue), RangeMappingBuffers, CborWriter)
679     Выходит из ближайшего цикла или switch — break;
680   Ветка NAME_Int16Property
681     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<int16>(InProtocolValue), RangeMappingBuffers, CborWriter)
682     Выходит из ближайшего цикла или switch — break;
683   Ветка NAME_IntProperty
684     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<int32>(InProtocolValue), RangeMappingBuffers, CborWriter)
685     Выходит из ближайшего цикла или switch — break;
686   Ветка NAME_Int64Property
687     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<int64>(InProtocolValue), RangeMappingBuffers, CborWriter)
688     Выходит из ближайшего цикла или switch — break;
689   Ветка NAME_ByteProperty
690     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<uint8>(InProtocolValue), RangeMappingBuffers, CborWriter)
691     Выходит из ближайшего цикла или switch — break;
692   Ветка NAME_UInt16Property
693     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<uint16>(InProtocolValue), RangeMappingBuffers, CborWriter)
694     Выходит из ближайшего цикла или switch — break;
695   Ветка NAME_UInt32Property
696     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<uint32>(InProtocolValue), RangeMappingBuffers, CborWriter)
697     Выходит из ближайшего цикла или switch — break;
698   Ветка NAME_UInt64Property
699     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<uint64>(InProtocolValue), RangeMappingBuffers, CborWriter)
700     Выходит из ближайшего цикла или switch — break;
701   Ветка NAME_FloatProperty
702     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<float>(InProtocolValue), RangeMappingBuffers, CborWriter)
703     Выходит из ближайшего цикла или switch — break;
704   Ветка NAME_DoubleProperty
705     Записывает в bSuccess значение Private::ApplyProtocolValueToProperty(this, InProperty, static_cast<double>(InProtocolValue), RangeMappingBuffers, CborWriter)
706     Выходит из ближайшего цикла или switch — break;
707   Ветка default
708     Вызывает checkNoEntry()
711 Вызывает CborWriter.WriteContainerEnd()
713 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bSuccess;
```

<a id="sym-892696"></a>

## FRemoteControlProtocolEntity::GetRangeMappingBuffers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 718 · function

```
TArray<FRemoteControlProtocolEntity::FRangeMappingData> FRemoteControlProtocolEntity::GetRangeMappingBuffers()
```

AST · строки 718–738

```
720 Объявляет — TArray<FRemoteControlProtocolEntity::FRangeMappingData> RangeMappingBuffers;
721 Вызывает RangeMappingBuffers.Reserve(Mappings.Num())
723 Перебор — for (FRemoteControlProtocolMapping& Mapping : Mappings)
725   Если (Mapping.InterpolationMappingPropertyDataCache.Num() == 0 || Mapping.InterpolationRangePropertyDataCache.Num() == 0)
728     Вызывает Mapping.RefreshCachedData(GetRangePropertyName())
731   Вызывает RangeMappingBuffers.Emplace( Mapping.InterpolationRangePropertyDataCache, Mapping.InterpolationMappingPropertyDataCache, Mapping.InterpolationMappingPropertyElementNum)
737 Возвращает RangeMappingBuffers
```

<a id="sym-892697"></a>

## FRemoteControlProtocolBinding::FRemoteControlProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 741 · function

```
FRemoteControlProtocolBinding::FRemoteControlProtocolBinding(const FName InProtocolName,const FGuid & InPropertyId,TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InRemoteControlProtocolEntityPtr,const FGuid & InBindingId)
```

AST · строки 741–746

```
742 Инициализирует — : Id(InBindingId) , ProtocolName(InProtocolName) , PropertyId(InPropertyId) , RemoteControlProtocolEntityPtr(InRemoteControlProtocolEntityPtr)
746 Пустое тело функции.
```

<a id="sym-892698"></a>

## FRemoteControlProtocolBinding::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 748 · function

```
bool FRemoteControlProtocolBinding::operator ==(const FRemoteControlProtocolBinding & InProtocolBinding) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InProtocolBinding.Id.

AST · строки 748–751

```
750 Возвращает Id == InProtocolBinding.Id
```

<a id="sym-892699"></a>

## FRemoteControlProtocolBinding::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 753 · function

```
bool FRemoteControlProtocolBinding::operator ==(FGuid InProtocolBindingId) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InProtocolBindingId.

AST · строки 753–756

```
755 Возвращает Id == InProtocolBindingId
```

<a id="sym-892700"></a>

## FRemoteControlProtocolBinding::RemoveMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 758 · function

```
int32 FRemoteControlProtocolBinding::RemoveMapping(const FGuid & InMappingId)
```

AST · строки 758–766

```
760 Если (FRemoteControlProtocolEntity* ProtocolEntity = GetRemoteControlProtocolEntity())
762   Возвращает ProtocolEntity->Mappings.RemoveByHash(GetTypeHash(InMappingId), InMappingId)
765 Возвращает ensure(0)
```

<a id="sym-892701"></a>

## FRemoteControlProtocolBinding::ClearMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 768 · function

```
void FRemoteControlProtocolBinding::ClearMappings()
```

AST · строки 768–777

```
770 Если (FRemoteControlProtocolEntity* ProtocolEntity = GetRemoteControlProtocolEntity())
772   Вызывает ProtocolEntity->Mappings.Empty()
773   Завершает вызов без значения
776 Вызывает ensure(false)
```

<a id="sym-892702"></a>

## FRemoteControlProtocolBinding::AddMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 779 · function

```
void FRemoteControlProtocolBinding::AddMapping(const FRemoteControlProtocolMapping & InMappingsData)
```

AST · строки 779–788

```
781 Если (FRemoteControlProtocolEntity* ProtocolEntity = GetRemoteControlProtocolEntity())
783   Вызывает ProtocolEntity->Mappings.Add(InMappingsData)
784   Завершает вызов без значения
787 Вызывает ensure(false)
```

<a id="sym-892703"></a>

## FRemoteControlProtocolBinding::ForEachMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 790 · function

```
void FRemoteControlProtocolBinding::ForEachMapping(FGetProtocolMappingCallback InCallback)
```

AST · строки 790–799

```
792 Если (FRemoteControlProtocolEntity* ProtocolEntity = GetRemoteControlProtocolEntity())
794   Перебор — for (FRemoteControlProtocolMapping& Mapping : ProtocolEntity->Mappings)
796     Вызывает InCallback(Mapping)
```

<a id="sym-892704"></a>

## FRemoteControlProtocolBinding::SetPropertyDataToMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 801 · function

```
bool FRemoteControlProtocolBinding::SetPropertyDataToMapping(const FGuid & InMappingId,const void * InPropertyValuePtr)
```

AST · строки 801–810

```
803 Если (FRemoteControlProtocolMapping* Mapping = FindMapping(InMappingId))
805   Вызывает FMemory::Memcpy(Mapping->InterpolationMappingPropertyData.GetData(), InPropertyValuePtr, Mapping->InterpolationMappingPropertyData.Num())
806   Возвращает true
809 Возвращает false
```

<a id="sym-892705"></a>

## FRemoteControlProtocolBinding::FindMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 812 · function

```
FRemoteControlProtocolMapping * FRemoteControlProtocolBinding::FindMapping(const FGuid & InMappingId)
```

AST · строки 812–821

```
814 Если (FRemoteControlProtocolEntity* ProtocolEntity = GetRemoteControlProtocolEntity())
816   Возвращает ProtocolEntity->Mappings.FindByHash(GetTypeHash(InMappingId), InMappingId)
819 Вызывает ensure(false)
820 Возвращает nullptr
```

<a id="sym-892706"></a>

## FRemoteControlProtocolBinding::GetStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 823 · function

```
TSharedPtr<FStructOnScope> FRemoteControlProtocolBinding::GetStructOnScope() const
```

AST · строки 823–826

```
825 Возвращает RemoteControlProtocolEntityPtr
```

<a id="sym-892707"></a>

## FRemoteControlProtocolBinding::AddStructReferencedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 828 · function

```
void FRemoteControlProtocolBinding::AddStructReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 828–837

```
831 Если (RemoteControlProtocolEntityPtr.IsValid() && RemoteControlProtocolEntityPtr->IsValid())
834   Объявляет — const UScriptStruct* EntityType = CastChecked<UScriptStruct>(RemoteControlProtocolEntityPtr->GetStruct());
835   Вызывает InCollector.AddPropertyReferencesWithStructARO(EntityType, RemoteControlProtocolEntityPtr->Get())
```

<a id="sym-892708"></a>

## FRemoteControlProtocolBinding::GetRemoteControlProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 839 · function

```
FRemoteControlProtocolEntity * FRemoteControlProtocolBinding::GetRemoteControlProtocolEntity()
```

AST · строки 839–846

```
841 Если (RemoteControlProtocolEntityPtr.IsValid())
843   Возвращает RemoteControlProtocolEntityPtr->Get()
845 Возвращает nullptr
```

<a id="sym-892709"></a>

## FRemoteControlProtocolBinding::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 848 · function

```
bool FRemoteControlProtocolBinding::Serialize(FArchive & Ar)
```

AST · строки 848–856

```
850 Если (Ar.IsLoading() || Ar.IsSaving())
852   Операция — Ar << *this
855 Возвращает true
```

<a id="sym-892710"></a>

## operator <<

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 858 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteControlProtocolBinding & InProtocolBinding)
```

Границы Ctags · строки 858–881

```
860 Объявляет — UScriptStruct* ScriptStruct = FRemoteControlProtocolBinding::StaticStruct();
862 Вызывает ScriptStruct->SerializeTaggedProperties(Ar, (uint8*)&InProtocolBinding, ScriptStruct, nullptr)
865 Если (Ar.IsLoading())
867   Записывает в InProtocolBinding.RemoteControlProtocolEntityPtr значение MakeShared<TStructOnScope<FRemoteControlProtocolEntity>>()
868   Операция — Ar << *InProtocolBinding.RemoteControlProtocolEntityPtr
870 Иначе
870   Если (Ar.IsSaving())
872     Объявляет — TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> EntityPtr = InProtocolBinding.RemoteControlProtocolEntityPtr;
874     Если (FRemoteControlProtocolEntity* ProtocolEntity = InProtocolBinding.GetRemoteControlProtocolEntity())
876       Операция — Ar << *EntityPtr
880 Возвращает Ar
```

<a id="sym-892711"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 883 · function

```
uint32 GetTypeHash(const FRemoteControlProtocolMapping & InProtocolMapping)
```

Возвращает результат GetTypeHash с аргументами InProtocolMapping.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает GetTypeHash(InProtocolMapping.Id)
```

<a id="sym-892712"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolBinding.cpp, строка 888 · function

```
uint32 GetTypeHash(const FRemoteControlProtocolBinding & InProtocolBinding)
```

Возвращает результат GetTypeHash с аргументами InProtocolBinding.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–891

```
890 Возвращает GetTypeHash(InProtocolBinding.Id)
```

<a id="sym-892713"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::ContainerPtrMapToValuePtrMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 19 · function

```
TArray<FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType,ValueType>> UE::RemoteControl::ProtocolEntityInterpolator::Internal::ContainerPtrMapToValuePtrMap(PropertyType * InProperty,FProperty * Outer,TArray<FRemoteControlProtocolEntity::FRangeMappingData> & InRangeMappingBuffers,int32 InArrayIndex)
```

AST · строки 19–57

```
21 Объявляет — TArray<FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType, ValueType>> ValueMap;
22 Вызывает ValueMap.Reserve(InRangeMappingBuffers.Num())
24 Объявляет — int32 MappingIndex = 0;
25 Перебор — for (FRemoteControlProtocolEntity::FRangeMappingData& RangePair : InRangeMappingBuffers)
27   Объявляет — FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType, ValueType> TypedPair;
28   Записывает в TypedPair.Range значение *reinterpret_cast<RangeValueType*>(RangePair.Range.GetData())
31   Если (Outer)
33     Если (Outer->GetClass() == FArrayProperty::StaticClass())
35       Объявляет — FScriptArrayHelper Helper(CastField<FArrayProperty>(Outer), RangePair.Mapping.GetData());
36       Записывает в TypedPair.Mapping значение *reinterpret_cast<ValueType*>(Helper.GetRawPtr(InArrayIndex))
38     Иначе
40       Записывает в TypedPair.Mapping значение *InProperty->template ContainerPtrToValuePtr<ValueType>(RangePair.Mapping.GetData(), InArrayIndex)
43   Иначе
45     Объявляет — TArray<uint8> Buffer;
46     Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Src{ InProperty, RangePair.Mapping };
47     Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{ InProperty, Buffer };
48     Вызывает RemoteControlPropertyUtilities::Deserialize<PropertyType>(Src, Dst)
49     Записывает в TypedPair.Mapping значение *Dst.GetPropertyValue<ValueType>()
52   Вызывает ValueMap.Add(TypedPair)
53   Операция — MappingIndex++
56 Возвращает ValueMap
```

<a id="sym-892714"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 61 · function

```
T UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp(const T & A,const T & B,const U & Alpha)
```

Возвращает результат FMath::Lerp с аргументами A, B, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FMath::Lerp(A, B, Alpha)
```

<a id="sym-892715"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 68 · function

```
bool UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp(const bool & A,const bool & B,const float & Alpha)
```

AST · строки 68–71

```
70 Возвращает Alpha >= 0.5f ? B : A
```

<a id="sym-892716"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 75 · function

```
FString UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp(const FString & A,const FString & B,const float & Alpha)
```

AST · строки 75–78

```
77 Возвращает Alpha >= 0.5f ? B : A
```

<a id="sym-892717"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 82 · function

```
FName UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp(const FName & A,const FName & B,const float & Alpha)
```

AST · строки 82–85

```
84 Возвращает Alpha >= 0.5f ? B : A
```

<a id="sym-892718"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 89 · function

```
FText UE::RemoteControl::ProtocolEntityInterpolator::Internal::Lerp(const FText & A,const FText & B,const float & Alpha)
```

AST · строки 89–92

```
91 Возвращает Alpha >= 0.5f ? B : A
```

<a id="sym-892719"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::InterpolateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 96 · function

```
bool UE::RemoteControl::ProtocolEntityInterpolator::Internal::InterpolateValue(PropertyType * InProperty,FProperty * InOuter,TArray<FRemoteControlProtocolEntity::FRangeMappingData> & InRangeMappingBuffers,RangeValueType InProtocolValue,ValueType & OutResultValue,int32 InArrayIndex=0)
```

AST · строки 96–153

```
98 Объявляет — TArray<FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType, ValueType>> ValueMap = ContainerPtrMapToValuePtrMap<ValueType, PropertyType, RangeValueType>(InProperty, InOuter, InRangeMappingBuffers, InArrayIndex);
101 Вызывает Algo::SortBy(ValueMap, [](const FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType, ValueType>& Item) -> RangeValueType { return Item.Range; })
106 Если (ValueMap.IsEmpty())
108   Возвращает false
112 Объявляет — RangeValueType ClampProtocolValue = FMath::Clamp(InProtocolValue, ValueMap[0].Range, ValueMap.Last().Range);
114 Объявляет — FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType*, ValueType*> RangeMin{ nullptr, nullptr };
115 Объявляет — FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType*, ValueType*> RangeMax{ nullptr, nullptr };
117 Цикл — for (int32 RangeIdx = 0; RangeIdx < ValueMap.Num(); ++RangeIdx)
119   Объявляет — FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType, ValueType>& Range = ValueMap[RangeIdx];
120   Если (ClampProtocolValue > Range.Range || RangeMin.Mapping == nullptr)
122     Записывает в RangeMin.Range значение &Range.Range
123     Записывает в RangeMin.Mapping значение &Range.Mapping
125   Иначе
125     Если (ClampProtocolValue <= Range.Range)
127       Записывает в RangeMax.Range значение &Range.Range
128       Записывает в RangeMax.Mapping значение &Range.Mapping
130       Выходит из ближайшего цикла или switch — break;
134 Если (RangeMax.Mapping == nullptr || RangeMin.Mapping == nullptr)
136   Возвращает ensure(false)
138 Если (RangeMax.Range == nullptr || RangeMin.Range == nullptr)
140   Возвращает ensure(false)
142 Иначе
142   Если (*RangeMax.Range == *RangeMin.Range)
144     Вызывает UE_LOGF(LogRemoteControl, Warning, "Range input values are the same.")
145     Возвращает true
148 Объявляет — const float Alpha = static_cast<float>(ClampProtocolValue - *RangeMin.Range) / static_cast<float>(*RangeMax.Range - *RangeMin.Range);
150 Записывает в OutResultValue значение Lerp(*RangeMin.Mapping, *RangeMax.Mapping, Alpha)
152 Возвращает true
```

<a id="sym-892720"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::Internal::InterpolateValue::__anon2baaf46a0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 102 · function

```
RangeValueType UE::RemoteControl::ProtocolEntityInterpolator::Internal::InterpolateValue::__anon2baaf46a0102(const FRemoteControlProtocolEntity::TRangeMappingData<RangeValueType, ValueType>& Item)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — []
103 Возвращает Item.Range
```

<a id="sym-892721"></a>

## UE::RemoteControl::ProtocolEntityInterpolator::InterpolateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityInterpolator.h, строка 158 · function

```
bool UE::RemoteControl::ProtocolEntityInterpolator::InterpolateValue(FRemoteControlProtocolEntity * InEntity,PropertyType * InProperty,FProperty * InOuter,TArray<FRemoteControlProtocolEntity::FRangeMappingData> & InRangeMappingBuffers,double InProtocolValue,ValueType & OutResultValue,int32 InArrayIndex=0)
```

AST · строки 158–188

```
161 Выбор ветви — switch (*InEntity->GetRangePropertyName().ToEName())
163   Ветка NAME_DoubleProperty
164     Возвращает Internal::InterpolateValue<double>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
165   Ветка NAME_FloatProperty
166     Возвращает Internal::InterpolateValue<float>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
167   Ветка NAME_Int8Property
168     Возвращает Internal::InterpolateValue<int8>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
169   Ветка NAME_Int16Property
170     Возвращает Internal::InterpolateValue<int16>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
171   Ветка NAME_IntProperty
172     Возвращает Internal::InterpolateValue<int32>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
173   Ветка NAME_Int64Property
174     Возвращает Internal::InterpolateValue<int64>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
175   Ветка NAME_ByteProperty
176     Возвращает Internal::InterpolateValue<uint8>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
177   Ветка NAME_UInt16Property
178     Возвращает Internal::InterpolateValue<uint16>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
179   Ветка NAME_UInt32Property
180     Возвращает Internal::InterpolateValue<uint32>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
181   Ветка NAME_UInt64Property
182     Возвращает Internal::InterpolateValue<uint64>(InProperty, InOuter, InRangeMappingBuffers, InProtocolValue, OutResultValue, InArrayIndex)
183   Ветка default
184     Вызывает checkNoEntry()
187 Возвращает false
```

<a id="sym-892722"></a>

## UE::RemoteControl::ProtocolEntityProcessor::Cbor::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 40 · function

```
void UE::RemoteControl::ProtocolEntityProcessor::Cbor::WritePropertyValue(FCborWriter & CborWriter,FProperty * InProperty,const ValueType & Value,bool bWriteName=true)
```

AST · строки 40–48

```
42 Если (bWriteName)
44   Вызывает CborWriter.WriteValue(InProperty->GetName())
47 Вызывает CborWriter.WriteValue(Value)
```

<a id="sym-892723"></a>

## UE::RemoteControl::ProtocolEntityProcessor::Cbor::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 52 · function

```
void UE::RemoteControl::ProtocolEntityProcessor::Cbor::WritePropertyValue(FCborWriter & CborWriter,FProperty * InProperty,const FName & Value,bool bWriteName)
```

AST · строки 52–59

```
54 Если (bWriteName)
56   Вызывает CborWriter.WriteValue(InProperty->GetName())
58 Вызывает CborWriter.WriteValue(Value.ToString())
```

<a id="sym-892724"></a>

## UE::RemoteControl::ProtocolEntityProcessor::Cbor::WritePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 63 · function

```
void UE::RemoteControl::ProtocolEntityProcessor::Cbor::WritePropertyValue(FCborWriter & CborWriter,FProperty * InProperty,const FText & Value,bool bWriteName)
```

AST · строки 63–70

```
65 Если (bWriteName)
67   Вызывает CborWriter.WriteValue(InProperty->GetName())
69 Вызывает CborWriter.WriteValue(Value.ToString())
```

<a id="sym-892725"></a>

## UE::RemoteControl::ProtocolEntityProcessor::Masking::IsInMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 77 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::Masking::IsInMask(const FName & PropertyName,ERCMask Mask)
```

AST · строки 77–137

```
79 Если ( std::is_same_v<VectorType, FVector> || std::is_same_v<VectorType, FIntVector>)
83   Объявляет — static const FName X = "X";
84   Объявляет — static const FName Y = "Y";
85   Объявляет — static const FName Z = "Z";
87   Возвращает (EnumHasAnyFlags(Mask, ERCMask::MaskA) && PropertyName == X) || (EnumHasAnyFlags(Mask, ERCMask::MaskB) && PropertyName == Y) || (EnumHasAnyFlags(Mask, ERCMask::MaskC) && PropertyName == Z)
92 Иначе
92   Если ( std::is_same_v<VectorType, FVector4> || std::is_same_v<VectorType, FIntVector4>)
96     Объявляет — static const FName X = "X";
97     Объявляет — static const FName Y = "Y";
98     Объявляет — static const FName Z = "Z";
99     Объявляет — static const FName W = "W";
101     Возвращает (EnumHasAnyFlags(Mask, ERCMask::MaskA) && PropertyName == X) || (EnumHasAnyFlags(Mask, ERCMask::MaskB) && PropertyName == Y) || (EnumHasAnyFlags(Mask, ERCMask::MaskC) && PropertyName == Z) || (EnumHasAnyFlags(Mask, ERCMask::MaskD) && PropertyName == W)
107   Иначе
107     Если ( std::is_same_v<VectorType, FColor> || std::is_same_v<VectorType, FLinearColor>)
111       Объявляет — static const FName R = "R";
112       Объявляет — static const FName G = "G";
113       Объявляет — static const FName B = "B";
114       Объявляет — static const FName A = "A";
116       Возвращает (EnumHasAnyFlags(Mask, ERCMask::MaskA) && PropertyName == R) || (EnumHasAnyFlags(Mask, ERCMask::MaskB) && PropertyName == G) || (EnumHasAnyFlags(Mask, ERCMask::MaskC) && PropertyName == B) || (EnumHasAnyFlags(Mask, ERCMask::MaskD) && PropertyName == A)
122     Иначе
122       Если (std::is_same_v<VectorType, FRotator>)
124         Объявляет — static const FName Roll = "Roll";
125         Объявляет — static const FName Pitch = "Pitch";
126         Объявляет — static const FName Yaw = "Yaw";
128         Возвращает (EnumHasAnyFlags(Mask, ERCMask::MaskA) && PropertyName == Roll) || (EnumHasAnyFlags(Mask, ERCMask::MaskB) && PropertyName == Pitch) || (EnumHasAnyFlags(Mask, ERCMask::MaskC) && PropertyName == Yaw)
133       Иначе
135         Возвращает false
```

<a id="sym-892726"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteInterpolatedPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 145 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteInterpolatedPropertyValue(FRemoteControlProtocolEntity * Entity,FProperty * InProperty,FProperty * OuterProperty,TArray<FRemoteControlProtocolEntity::FRangeMappingData> & InRangeMappingBuffers,ProtocolValueType InProtocolValue,FCborWriter & CborWriter,int32 InArrayIndex=0)
```

AST · строки 145–294

```
155 Объявляет — const bool bIsInArray = OuterProperty != nullptr && (InProperty->ArrayDim > 1 || OuterProperty->GetClass() == FArrayProperty::StaticClass() || OuterProperty->GetClass() == FSetProperty::StaticClass() || OuterProperty->GetClass() == FMapProperty::StaticClass());
162 Объявляет — bool bSuccess = false;
163 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
165   Объявляет — bool bBoolValue = false;
166   Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, BoolProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, bBoolValue, InArrayIndex)
167   Записывает в bBoolValue значение StaticCast<uint8>(bBoolValue) > 0
168   Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, bBoolValue, !bIsInArray)
170 Иначе
170   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
172     Если (CastField<FFloatProperty>(InProperty))
174       Объявляет — float FloatValue = 0.f;
175       Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, FloatValue, InArrayIndex)
176       Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, FloatValue, !bIsInArray)
178     Иначе
178       Если (CastField<FDoubleProperty>(InProperty))
180         Объявляет — double DoubleValue = 0.0;
181         Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, DoubleValue, InArrayIndex)
182         Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, DoubleValue, !bIsInArray)
184       Иначе
184         Если (NumericProperty->IsInteger() && !NumericProperty->IsEnum())
186           Если (FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
188             Объявляет — uint8 IntValue = 0;
189             Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
190             Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
192           Иначе
192             Если (FIntProperty* IntProperty = CastField<FIntProperty>(InProperty))
194               Объявляет — int IntValue = 0;
195               Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
196               Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
198             Иначе
198               Если (FUInt32Property* UInt32Property = CastField<FUInt32Property>(InProperty))
200                 Объявляет — uint32 IntValue = 0;
201                 Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
202                 Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
204               Иначе
204                 Если (FInt16Property* Int16Property = CastField<FInt16Property>(InProperty))
206                   Объявляет — int16 IntValue = 0;
207                   Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
208                   Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
210                 Иначе
210                   Если (FUInt16Property* FInt16Property = CastField<FUInt16Property>(InProperty))
212                     Объявляет — uint16 IntValue = 0;
213                     Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
214                     Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
216                   Иначе
216                     Если (FInt64Property* Int64Property = CastField<FInt64Property>(InProperty))
218                       Объявляет — int64 IntValue = 0;
219                       Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
220                       Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
222                     Иначе
222                       Если (FUInt64Property* FInt64Property = CastField<FUInt64Property>(InProperty))
224                         Объявляет — uint64 IntValue = 0;
225                         Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
226                         Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
228                       Иначе
228                         Если (FInt8Property* Int8Property = CastField<FInt8Property>(InProperty))
230                           Объявляет — int8 IntValue = 0;
231                           Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NumericProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, IntValue, InArrayIndex)
232                           Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, static_cast<int64>(IntValue), !bIsInArray)
236   Иначе
236     Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
238       Если (!bIsInArray)
240         Вызывает CborWriter.WriteValue(StructProperty->GetName())
243       Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
245       Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
247         Объявляет — TArray<FRemoteControlProtocolEntity::FRangeMappingData> RangeMappingBuffers;
248         Вызывает RangeMappingBuffers.Reserve(InRangeMappingBuffers.Num())
250         Объявляет — FProperty* InnerProperty = *It;
251         Перебор — for (const FRemoteControlProtocolEntity::FRangeMappingData& RangePair : InRangeMappingBuffers)
253           Объявляет — const uint8* DataInContainer = StructProperty->ContainerPtrToValuePtr<const uint8>(RangePair.Mapping.GetData(), InArrayIndex);
254           Объявляет — const uint8* DataInStruct = InnerProperty->ContainerPtrToValuePtr<const uint8>(DataInContainer);
255           Вызывает RangeMappingBuffers.Emplace(RangePair.Range, DataInStruct, InnerProperty->GetSize(), 1)
258         Обновляет bSuccess операцией &= с WriteInterpolatedPropertyValue(Entity, InnerProperty, StructProperty, RangeMappingBuffers, InProtocolValue, CborWriter, InArrayIndex)
261       Вызывает CborWriter.WriteContainerEnd()
264     Иначе
264       Если (FStrProperty* StrProperty = CastField<FStrProperty>(InProperty))
266         Объявляет — FString StringValue;
267         Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, StrProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, StringValue, InArrayIndex)
268         Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, StringValue, !bIsInArray)
270       Иначе
270         Если (FNameProperty* NameProperty = CastField<FNameProperty>(InProperty))
272           Объявляет — FName NameValue;
273           Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, NameProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, NameValue, InArrayIndex)
274           Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, NameValue, !bIsInArray)
276         Иначе
276           Если (FTextProperty* TextProperty = CastField<FTextProperty>(InProperty))
278             Объявляет — FText TextValue;
279             Записывает в bSuccess значение ProtocolEntityInterpolator::InterpolateValue(Entity, TextProperty, OuterProperty, InRangeMappingBuffers, InProtocolValue, TextValue, InArrayIndex)
280             Вызывает Cbor::WritePropertyValue(CborWriter, InProperty, TextValue, !bIsInArray)
283 Ветка препроцессора — #if !UE_BUILD_SHIPPING && UE_BUILD_DEBUG
284   Если (!bSuccess)
286     Если (RemoteControlTypeUtilities::IsSupportedMappingType(InProperty))
288       Вызывает UE_LOGF(LogRemoteControl, Error, "Property type %ls is supported for mapping, but unhandled in ProtocolEntityProcessor::WriteInterpolatedPropertyValue", *InProperty->GetClass()->GetName())
293 Возвращает bSuccess
```

<a id="sym-892727"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteUnchangedPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 297 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteUnchangedPropertyValue(const FRCObjectReference & ObjectRef,FProperty * Property,FProperty * OuterProperty,FCborWriter & CborWriter,int32 InArrayIndex=0)
```

AST · строки 297–460

```
304 Если (!Property || !OuterProperty)
306   Возвращает false
310 Объявляет — void* Outer = [&OuterProperty, &ObjectRef]() -> void* { if (OuterProperty->GetOwner<UClass>()) { return OuterProperty->ContainerPtrToValuePtr<void>(ObjectRef.Object.Get()); } else { FProperty* OwnerProperty = OuterProperty->GetOwnerProperty(); if (OwnerProperty && OwnerProperty != OuterProperty) { return OuterProperty->ContainerPtrToValuePtr<void>(OwnerProperty); } } return nullptr; }();
327 Если (!Outer)
329   Возвращает false
333 Объявляет — const bool bIsInArray = OuterProperty != nullptr && (Property->ArrayDim > 1 || OuterProperty->GetClass() == FArrayProperty::StaticClass() || OuterProperty->GetClass() == FSetProperty::StaticClass() || OuterProperty->GetClass() == FMapProperty::StaticClass());
339 Объявляет — bool bSuccess = false;
340 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
342   Объявляет — const bool* ValuePtr = Property->ContainerPtrToValuePtr<bool>(Outer);
343   Объявляет — const bool bBoolValue = ValuePtr ? *ValuePtr : false;
344   Вызывает Cbor::WritePropertyValue(CborWriter, Property, bBoolValue, !bIsInArray)
346 Иначе
346   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
348     Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
350       Объявляет — const float* ValuePtr = Property->ContainerPtrToValuePtr<float>(Outer);
351       Объявляет — const float FloatValue = ValuePtr ? *ValuePtr : 0.f;
352       Вызывает Cbor::WritePropertyValue(CborWriter, Property, FloatValue, !bIsInArray)
354     Иначе
354       Если (FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
356         Объявляет — const double* ValuePtr = Property->ContainerPtrToValuePtr<double>(Outer);
357         Объявляет — const double DoubleValue = ValuePtr ? *ValuePtr : 0.0;
358         Вызывает Cbor::WritePropertyValue(CborWriter, Property, DoubleValue, !bIsInArray)
360       Иначе
360         Если (NumericProperty->IsInteger() && !NumericProperty->IsEnum())
362           Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
364             Объявляет — const uint8* ValuePtr = Property->ContainerPtrToValuePtr<uint8>(Outer);
365             Объявляет — const uint8 ByteValue = ValuePtr ? *ValuePtr : 0;
366             Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(ByteValue), !bIsInArray)
368           Иначе
368             Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property))
370               Объявляет — const int32* ValuePtr = Property->ContainerPtrToValuePtr<int32>(Outer);
371               Объявляет — const int32 IntValue = ValuePtr ? *ValuePtr : 0;
372               Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(IntValue), !bIsInArray)
374             Иначе
374               Если (FUInt32Property* UInt32Property = CastField<FUInt32Property>(Property))
376                 Объявляет — const uint32* ValuePtr = Property->ContainerPtrToValuePtr<uint32>(Outer);
377                 Объявляет — const uint32 IntValue = ValuePtr ? *ValuePtr : 0;
378                 Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(IntValue), !bIsInArray)
380               Иначе
380                 Если (FInt16Property* Int16Property = CastField<FInt16Property>(Property))
382                   Объявляет — const int16* ValuePtr = Property->ContainerPtrToValuePtr<int16>(Outer);
383                   Объявляет — const int16 IntValue = ValuePtr ? *ValuePtr : 0;
384                   Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(IntValue), !bIsInArray)
386                 Иначе
386                   Если (FUInt16Property* FInt16Property = CastField<FUInt16Property>(Property))
388                     Объявляет — const uint16* ValuePtr = Property->ContainerPtrToValuePtr<uint16>(Outer);
389                     Объявляет — const uint16 IntValue = ValuePtr ? *ValuePtr : 0;
390                     Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(IntValue), !bIsInArray)
392                   Иначе
392                     Если (FInt64Property* Int64Property = CastField<FInt64Property>(Property))
394                       Объявляет — const int64* ValuePtr = Property->ContainerPtrToValuePtr<int64>(Outer);
395                       Объявляет — const int64 IntValue = ValuePtr ? *ValuePtr : 0;
396                       Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(IntValue), !bIsInArray)
398                     Иначе
398                       Если (FUInt64Property* FInt64Property = CastField<FUInt64Property>(Property))
400                         Объявляет — const uint64* ValuePtr = Property->ContainerPtrToValuePtr<uint64>(Outer);
401                         Объявляет — const uint64 IntValue = ValuePtr ? *ValuePtr : 0;
402                         Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(IntValue), !bIsInArray)
404                       Иначе
404                         Если (FInt8Property* Int8Property = CastField<FInt8Property>(Property))
406                           Объявляет — const int8* ValuePtr = Property->ContainerPtrToValuePtr<int8>(Outer);
407                           Объявляет — int8 IntValue = ValuePtr ? *ValuePtr : 0;
408                           Вызывает Cbor::WritePropertyValue(CborWriter, Property, static_cast<int64>(IntValue), !bIsInArray)
412   Иначе
412     Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
414       Если (!bIsInArray)
416         Вызывает CborWriter.WriteValue(StructProperty->GetName())
419       Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
421       Объявляет — bool bStructSuccess = true;
422       Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
424         Обновляет bSuccess операцией &= с WriteUnchangedPropertyValue(ObjectRef, *It, StructProperty, CborWriter, InArrayIndex)
427       Вызывает CborWriter.WriteContainerEnd()
430     Иначе
430       Если (FStrProperty* StrProperty = CastField<FStrProperty>(Property))
432         Объявляет — const FString* ValuePtr = Property->ContainerPtrToValuePtr<FString>(Outer);
433         Объявляет — const FString StringValue = ValuePtr ? *ValuePtr : TEXT("");
434         Вызывает Cbor::WritePropertyValue(CborWriter, Property, StringValue, !bIsInArray)
436       Иначе
436         Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
438           Объявляет — const FName* ValuePtr = Property->ContainerPtrToValuePtr<FName>(Outer);
439           Объявляет — const FName NameValue = ValuePtr ? *ValuePtr : NAME_None;
440           Вызывает Cbor::WritePropertyValue(CborWriter, Property, NameValue, !bIsInArray)
442         Иначе
442           Если (FTextProperty* TextProperty = CastField<FTextProperty>(Property))
444             Объявляет — const FText* ValuePtr = Property->ContainerPtrToValuePtr<FText>(Outer);
445             Объявляет — const FText TextValue = ValuePtr ? *ValuePtr : FText();
446             Вызывает Cbor::WritePropertyValue(CborWriter, Property, TextValue, !bIsInArray)
449 Ветка препроцессора — #if !UE_BUILD_SHIPPING && UE_BUILD_DEBUG
450   Если (!bSuccess)
452     Если (RemoteControlTypeUtilities::IsSupportedMappingType(Property))
454       Вызывает UE_LOGF(LogRemoteControl, Error, "Property type %ls is supported for mapping, but unhandled in ProtocolEntityProcessor::WriteUnchangedPropertyValue", *Property->GetClass()->GetName())
459 Возвращает bSuccess
```

<a id="sym-892728"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteUnchangedPropertyValue::__anon0726c0c20102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 311 · function

```
void * UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteUnchangedPropertyValue::__anon0726c0c20102()
```

Лямбда AST · строки 311–326

```
310 Захват лямбды — [&OuterProperty, &ObjectRef]
312 Если (OuterProperty->GetOwner<UClass>())
314   Возвращает OuterProperty->ContainerPtrToValuePtr<void>(ObjectRef.Object.Get())
316 Иначе
318   Объявляет — FProperty* OwnerProperty = OuterProperty->GetOwnerProperty();
319   Если (OwnerProperty && OwnerProperty != OuterProperty)
321     Возвращает OuterProperty->ContainerPtrToValuePtr<void>(OwnerProperty)
325 Возвращает nullptr
```

<a id="sym-892729"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteMaskedStructProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 464 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteMaskedStructProperty(const FRCObjectReference & ObjectRef,FStructProperty * StructProperty,const Types::FRCPropertyData & PropertyData,FCborWriter & CborWriter)
```

AST · строки 464–504

```
470 Объявляет — using namespace UE::RemoteControl;
472 Если (!StructProperty)
474   Возвращает false
477 Объявляет — bool bSuccess = true;
478 Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
480   Объявляет — const FName& PropertyName = (*It)->GetFName();
483   Объявляет — const TTuple<FRemoteControlProtocolEntity*, double>* EntityToValuePtr = Algo::FindByPredicate(PropertyData.EntityToValueMap, [&PropertyName, &PropertyData](const TTuple<FRemoteControlProtocolEntity*, double>& EntityToValuePair) { const ERCMask Mask = EntityToValuePair.Key->GetOverridenMask(); return Masking::IsInMask<VectorType>(PropertyName, Mask); });
490   Если (EntityToValuePtr)
493     Объявляет — TArray<FRemoteControlProtocolEntity::FRangeMappingData> RangeMappingBuffers = EntityToValuePtr->Key->GetRangeMappingBuffers();
494     Обновляет bSuccess операцией &= с WriteInterpolatedPropertyValue(EntityToValuePtr->Key, (*It), StructProperty, RangeMappingBuffers, EntityToValuePtr->Value, CborWriter)
496   Иначе
499     Обновляет bSuccess операцией &= с WriteUnchangedPropertyValue(ObjectRef, (*It), StructProperty, CborWriter)
503 Возвращает true
```

<a id="sym-892730"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteMaskedStructProperty::__anon0726c0c20202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 485 · function

```
UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteMaskedStructProperty::__anon0726c0c20202(const TTuple<FRemoteControlProtocolEntity*, double>& EntityToValuePair)
```

Лямбда AST · строки 485–488

```
484 Захват лямбды — [&PropertyName, &PropertyData]
486 Объявляет — const ERCMask Mask = EntityToValuePair.Key->GetOverridenMask();
487 Возвращает Masking::IsInMask<VectorType>(PropertyName, Mask)
```

<a id="sym-892731"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 507 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::WriteProperty(const FRCObjectReference & ObjectRef,FProperty * Property,FProperty * OuterProperty,const Types::FRCPropertyData & PropertyData,FCborWriter & CborWriter,int32 ArrayIndex=0)
```

AST · строки 507–559

```
509 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(OuterProperty);
510 Объявляет — const bool bIsMaskedStructProperty = StructProperty && DoesScriptStructSupportMasking(StructProperty->Struct);
512 Объявляет — bool bSuccess = true;
513 Если (bIsMaskedStructProperty)
515   Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
517     Записывает в bSuccess значение WriteMaskedStructProperty<FVector>(ObjectRef, StructProperty, PropertyData, CborWriter)
519   Иначе
519     Если (StructProperty->Struct == TBaseStructure<FRotator>::Get())
521       Записывает в bSuccess значение WriteMaskedStructProperty<FRotator>(ObjectRef, StructProperty, PropertyData, CborWriter)
523     Иначе
523       Если (StructProperty->Struct == TBaseStructure<FColor>::Get())
525         Записывает в bSuccess значение WriteMaskedStructProperty<FColor>(ObjectRef, StructProperty, PropertyData, CborWriter)
527       Иначе
527         Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
529           Записывает в bSuccess значение WriteMaskedStructProperty<FLinearColor>(ObjectRef, StructProperty, PropertyData, CborWriter)
531         Иначе
531           Если (StructProperty->Struct == TBaseStructure<FIntVector>::Get())
533             Записывает в bSuccess значение WriteMaskedStructProperty<FIntVector>(ObjectRef, StructProperty, PropertyData, CborWriter)
535           Иначе
535             Если (StructProperty->Struct == TBaseStructure<FVector4>::Get())
537               Записывает в bSuccess значение WriteMaskedStructProperty<FVector4>(ObjectRef, StructProperty, PropertyData, CborWriter)
539             Иначе
539               Если (StructProperty->Struct == TBaseStructure<FIntVector4>::Get())
541                 Записывает в bSuccess значение WriteMaskedStructProperty<FIntVector4>(ObjectRef, StructProperty, PropertyData, CborWriter)
543               Иначе
545                 Вызывает ensureMsgf(0, TEXT("Struct type %s should but does not support masking. Cannot process remote control for struct."), *StructProperty->Struct->GetName())
548 Иначе
550   Перебор — for (const TTuple<FRemoteControlProtocolEntity*, double>& EntityToValuePair : PropertyData.EntityToValueMap)
552     Объявляет — TArray<FRemoteControlProtocolEntity::FRangeMappingData> RangeMappingBuffers = EntityToValuePair.Key->GetRangeMappingBuffers();
554     Обновляет bSuccess операцией &= с WriteInterpolatedPropertyValue(EntityToValuePair.Key, Property, OuterProperty, RangeMappingBuffers, EntityToValuePair.Value, CborWriter, ArrayIndex)
558 Возвращает bSuccess
```

<a id="sym-892732"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::BuildPropertyToDataMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 562 · function

```
TMap<FGuid,Types::FRCPropertyData> UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::BuildPropertyToDataMap(const TMap<TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>,double> & EntityToValueMap)
```

AST · строки 562–602

```
564 Объявляет — TMap<FGuid, Types::FRCPropertyData> PropertyToDataMap;
565 Перебор — for (const TTuple<TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>, double>& EntityToValuePair : EntityToValueMap)
567   Если (EntityToValuePair.Key.IsValid() && EntityToValuePair.Key->IsValid())
569     Объявляет — FRemoteControlProtocolEntity* Entity = EntityToValuePair.Key->CastChecked<FRemoteControlProtocolEntity>();
570     Объявляет — const FGuid& PropertyId = Entity->GetPropertyId();
572     Объявляет — Types::FRCPropertyData& PropertyData = PropertyToDataMap.FindOrAdd(Entity->GetPropertyId());
573     Если (!PropertyData.Preset)
575       Записывает в PropertyData.Preset значение Entity->GetOwner().Get()
579     Если (!PropertyData.Preset)
581       Вызывает PropertyToDataMap.Remove(PropertyId)
582       Переходит к следующей итерации — continue;
585     Если (!PropertyData.Property.IsValid())
587       Записывает в PropertyData.Property значение PropertyData.Preset->GetExposedEntity<FRemoteControlProperty>(PropertyId).Pin()
591     Если (!PropertyData.Property)
593       Вызывает PropertyToDataMap.Remove(PropertyId)
594       Переходит к следующей итерации — continue;
597     Вызывает PropertyData.EntityToValueMap.Add(EntityToValuePair.Key->CastChecked<FRemoteControlProtocolEntity>(), EntityToValuePair.Value)
601 Возвращает PropertyToDataMap
```

<a id="sym-892733"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::SerializeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 605 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::SerializeProperty(const FRCObjectReference & ObjectRef,const Types::FRCPropertyData & PropertyData,TArray<uint8> & OutCborBuffer)
```

AST · строки 605–698

```
607 Объявляет — using namespace UE::RemoteControl;
609 Если (PropertyData.EntityToValueMap.IsEmpty())
611   Возвращает false
614 Объявляет — bool bSuccess = true;
616 Объявляет — FMemoryWriter MemoryWriter(OutCborBuffer);
617 Объявляет — FCborWriter CborWriter(&MemoryWriter);
619 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
621 Объявляет — FProperty* Property = PropertyData.Property->GetProperty();
624 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
626   Вызывает CborWriter.WriteValue(StructProperty->GetName())
627   Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
629   Объявляет — bool bStructSuccess = true;
630   Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
632     Обновляет bSuccess операцией &= с WriteProperty(ObjectRef, *It, StructProperty, PropertyData, CborWriter)
635   Вызывает CborWriter.WriteContainerEnd()
640 Иначе
640   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
642     Вызывает CborWriter.WriteValue(ArrayProperty->GetName())
643     Вызывает CborWriter.WriteContainerStart(ECborCode::Array, -1/*Indefinite*/)
645     Вызывает check(!PropertyData.EntityToValueMap.IsEmpty())
647     Объявляет — FProperty* InnerProperty = ArrayProperty->Inner;
648     Объявляет — TArray<FRemoteControlProtocolEntity::FRangeMappingData> RangeMappingBuffers = PropertyData.EntityToValueMap.begin()->Key->GetRangeMappingBuffers();
651     Объявляет — const FRemoteControlProtocolEntity::FRangeMappingData* ElementWithSmallestNum = Algo::MinElementBy(RangeMappingBuffers, [](const FRemoteControlProtocolEntity::FRangeMappingData& RangePair) { return RangePair.NumElements; });
657     Если (ElementWithSmallestNum)
659       Цикл — for (auto ArrayIndex = 0; ArrayIndex < ElementWithSmallestNum->NumElements; ++ArrayIndex)
661         Обновляет bSuccess операцией &= с WriteProperty(ObjectRef, InnerProperty, ArrayProperty, PropertyData, CborWriter, ArrayIndex)
665     Вызывает CborWriter.WriteContainerEnd()
669   Иначе
669     Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
671       Вызывает UE_LOGF(LogRemoteControl, Warning, "MapProperty not supported")
672       Записывает в bSuccess значение false
676     Иначе
676       Если (FSetProperty* SetProperty = CastField<FSetProperty>(Property))
678         Вызывает UE_LOGF(LogRemoteControl, Warning, "SetProperty not supported")
679         Записывает в bSuccess значение false
683       Иначе
683         Если (Property->ArrayDim > 1)
685           Вызывает UE_LOGF(LogRemoteControl, Warning, "Static arrays not supported")
686           Записывает в bSuccess значение false
690         Иначе
692           Записывает в bSuccess значение WriteProperty(ObjectRef, Property, nullptr, PropertyData, CborWriter)
695 Вызывает CborWriter.WriteContainerEnd()
697 Возвращает bSuccess
```

<a id="sym-892734"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::SerializeProperty::__anon0726c0c20302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 652 · function

```
UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::SerializeProperty::__anon0726c0c20302(const FRemoteControlProtocolEntity::FRangeMappingData& RangePair)
```

Лямбда AST · строки 652–654

```
651 Захват лямбды — []
653 Возвращает RangePair.NumElements
```

<a id="sym-892735"></a>

## UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::CompareSwapProtocolValuesForProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 701 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::PropertyWriter::CompareSwapProtocolValuesForProperty(const Types::FRCPropertyData & PropertyData)
```

AST · строки 701–715

```
703 Объявляет — bool bEqual = true;
704 Перебор — for (const TTuple<FRemoteControlProtocolEntity*, double>& EntityToValuePair : PropertyData.EntityToValueMap)
706   Вызывает check(EntityToValuePair.Key)
707   Если (!FMath::IsNearlyEqual(EntityToValuePair.Key->ProtocolValue, EntityToValuePair.Value))
709     Записывает в bEqual значение false
710     Записывает в EntityToValuePair.Key->ProtocolValue значение EntityToValuePair.Value
714 Возвращает bEqual
```

<a id="sym-892736"></a>

## UE::RemoteControl::ProtocolEntityProcessor::DoesScriptStructSupportMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 718 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::DoesScriptStructSupportMasking(const UScriptStruct * InStruct)
```

AST · строки 718–734

```
720 Если (InStruct)
723   Возвращает InStruct == TBaseStructure<FVector>::Get() || InStruct == TBaseStructure<FRotator>::Get() || InStruct == TBaseStructure<FColor>::Get() || InStruct == TBaseStructure<FLinearColor>::Get() || InStruct == TBaseStructure<FIntVector>::Get() || InStruct == TBaseStructure<FVector4>::Get() || InStruct == TBaseStructure<FIntVector4>::Get()
733 Возвращает false
```

<a id="sym-892737"></a>

## UE::RemoteControl::ProtocolEntityProcessor::DoesPropertySupportMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 736 · function

```
bool UE::RemoteControl::ProtocolEntityProcessor::DoesPropertySupportMasking(const FProperty * Property)
```

AST · строки 736–740

```
738 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
739 Возвращает StructProperty ? DoesScriptStructSupportMasking(StructProperty->Struct) : false
```

<a id="sym-892738"></a>

## UE::RemoteControl::ProtocolEntityProcessor::ProcessEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlProtocolEntityProcessor.cpp, строка 742 · function

```
void UE::RemoteControl::ProtocolEntityProcessor::ProcessEntities(const TMap<TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>,double> & EntityToValueMap)
```

AST · строки 742–831

```
744 Объявляет — using namespace PropertyWriter;
745 Объявляет — using namespace Types;
747 Объявляет — const TMap<FGuid, FRCPropertyData> PropertyToDataMap = BuildPropertyToDataMap(EntityToValueMap);
749 Если (PropertyToDataMap.IsEmpty())
751   Завершает вызов без значения
755 Объявляет — TArray<AActor*> ChangedActors;
756 Перебор — for (const TTuple<FGuid, FRCPropertyData>& PropertyToDataPair : PropertyToDataMap)
758   Объявляет — const URemoteControlPreset* Preset = PropertyToDataPair.Value.Preset;
759   Объявляет — const TSharedPtr<FRemoteControlProperty>& RemoteControlProperty = PropertyToDataPair.Value.Property;
760   Если (!PropertyToDataPair.Value.Property->IsBound())
762     Вызывает UE_LOGF(LogRemoteControl, Warning, "Entity isn't bound to any objects.")
763     Переходит к следующей итерации — continue;
766   Объявляет — FProperty* Property = RemoteControlProperty->GetProperty();
767   Если (!Property)
769     Переходит к следующей итерации — continue;
772   Если (!RemoteControlTypeUtilities::IsSupportedMappingType(Property))
774     Вызывает UE_LOGF(LogRemoteControl, Warning, "Property type %ls is unsupported for mapping.", *Property->GetClass()->GetName())
775     Переходит к следующей итерации — continue;
778   Если (CompareSwapProtocolValuesForProperty(PropertyToDataPair.Value))
780     Переходит к следующей итерации — continue;
783   Объявляет — FRCObjectReference ObjectRef;
784   Записывает в ObjectRef.Property значение Property
785   Записывает в ObjectRef.Access значение ERCAccess::WRITE_ACCESS
786   Записывает в ObjectRef.PropertyPathInfo значение RemoteControlProperty->FieldPathInfo.ToString()
788   Объявляет — const ERCModifyOperationFlags ModifyOperationFlags = Preset->GetModifyOperationFlagsForProtocols();
789   Если (EnumHasAnyFlags(ModifyOperationFlags, ERCModifyOperationFlags::None))
791     Записывает в ObjectRef.Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
794   Объявляет — bool bSuccess = true;
795   Перебор — for (UObject* BoundObject : RemoteControlProperty->GetBoundObjects())
798     Если (!IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, BoundObject, ObjectRef.PropertyPathInfo, ObjectRef))
800       Переходит к следующей итерации — continue;
804     Если (AActor* Actor = Cast<AActor>(BoundObject))
806       Вызывает ChangedActors.AddUnique(Actor)
808     Иначе
808       Если (AActor* ParentActor = BoundObject->GetTypedOuter<AActor>())
810         Вызывает ChangedActors.AddUnique(ParentActor)
813     Объявляет — TArray<uint8> CborBuffer;
814     Если (SerializeProperty(ObjectRef, PropertyToDataPair.Value, CborBuffer))
816       Объявляет — constexpr ERCModifyOperation ModifyOperation = ERCModifyOperation::EQUAL;
818       Объявляет — FMemoryReader MemoryReader(CborBuffer);
819       Объявляет — FCborStructDeserializerBackend CborStructDeserializerBackend(MemoryReader);
820       Обновляет bSuccess операцией &= с IRemoteControlModule::Get().SetObjectProperties(ObjectRef, CborStructDeserializerBackend, ERCPayloadType::Cbor, CborBuffer, ModifyOperation, ModifyOperationFlags)
826 Перебор — for (AActor* Actor : ChangedActors)
828   Вызывает Actor->UpdateComponentTransforms()
829   Вызывает Actor->MarkComponentsRenderStateDirty()
```

<a id="sym-892739"></a>

## FRCTransactionListenerHelper::FRCTransactionListenerHelper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerHelper.h, строка 14 · prototype

```
FRCTransactionListenerHelper::FRCTransactionListenerHelper()
```

Явное объявление · строки 14–14

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-892740"></a>

## FRCTransactionListenerHelper::FRCTransactionListenerHelper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerHelper.h, строка 25 · function

```
FRCTransactionListenerHelper::FRCTransactionListenerHelper(ERCTransaction::Type InType,const FGuid & PresetGuid,TMulticastDelegate<void (CallbackTypeArgs...)> & InDelegateToBroadcast,CallbackTypeArgs...InOrderedArgs)
```

AST · строки 25–33

```
27 Ветка препроцессора — #if WITH_EDITOR
28   Если (!IRemoteControlModule::Get().IsPresetTransient(PresetGuid))
30     Вызывает FRCTransactionListenerManager<CallbackTypeArgs...>::CreateListenerAndRegister(InType, InDelegateToBroadcast, Forward<CallbackTypeArgs>(InOrderedArgs)...)
```

<a id="sym-892741"></a>

## FRCTransactionListenerManager::FRCTransactionListener::FRCTransactionListener

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 39 · prototype

```
FRCTransactionListenerManager::FRCTransactionListener::FRCTransactionListener()
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-892742"></a>

## FRCTransactionListenerManager::FRCTransactionListener::FRCTransactionListener

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 49 · function

```
FRCTransactionListenerManager::FRCTransactionListener::FRCTransactionListener(ERCTransaction::Type InType,TMulticastDelegate<void (ListenerCallbackArgs...)> & InDelegateToBroadcast,ListenerCallbackArgs &&...InArgs)
```

AST · строки 49–55

```
49 Инициализирует — : Type(InType)
51 Вызывает OnUndoRedoDelegate.AddLambda([&InDelegateToBroadcast, InArgs...]() { InDelegateToBroadcast.Broadcast(InArgs...); })
```

<a id="sym-892743"></a>

## FRCTransactionListenerManager::FRCTransactionListener::FRCTransactionListener::__anon068b485f0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 52 · function

```
FRCTransactionListenerManager::FRCTransactionListener::FRCTransactionListener::__anon068b485f0102()
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&InDelegateToBroadcast, InArgs...]
53 Вызывает InDelegateToBroadcast.Broadcast(InArgs...)
```

<a id="sym-892744"></a>

## FRCTransactionListenerManager::FRCTransactionListener::OnUndoRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 61 · function

```
const TMulticastDelegate<void ()> & FRCTransactionListenerManager::FRCTransactionListener::OnUndoRedo()
```

Границы Ctags · строки 61–64

```
63 Возвращает OnUndoRedoDelegate
```

<a id="sym-892745"></a>

## FRCTransactionListenerManager::CreateListenerAndRegister

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 84 · function

```
void FRCTransactionListenerManager::CreateListenerAndRegister(ERCTransaction::Type InType,TMulticastDelegate<void (CallbackArgs...)> & InDelegateToBroadcast,CallbackArgs &&...InOrderedArgs)
```

AST · строки 84–88

```
86 Объявляет — FRCTransactionListener<CallbackArgs...> Listener = FRCTransactionListener<CallbackArgs...>(InType, InDelegateToBroadcast, Forward<CallbackArgs>(InOrderedArgs)...);
87 Вызывает Get().Register(Listener)
```

<a id="sym-892746"></a>

## FRCTransactionListenerManager::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 96 · function

```
FRCTransactionListenerManager<CallbackArgs...> & FRCTransactionListenerManager::Get()
```

Границы Ctags · строки 96–103

```
98 Если (!Instance.IsValid())
100   Записывает в Instance значение TUniquePtr<FRCTransactionListenerManager<CallbackArgs...>>(new FRCTransactionListenerManager<CallbackArgs...>())
102 Возвращает *(Instance.Get())
```

<a id="sym-892747"></a>

## FRCTransactionListenerManager::~FRCTransactionListenerManager

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 110 · function

```
FRCTransactionListenerManager::~FRCTransactionListenerManager()
```

AST · строки 110–123

```
112 Ветка препроцессора — #if WITH_EDITOR
113   Если (GEditor)
115     Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
117     Вызывает TransBuffer->OnTransactionStateChanged().RemoveAll(this)
118     Вызывает TransBuffer->OnUndo().RemoveAll(this)
119     Вызывает TransBuffer->OnRedo().RemoveAll(this)
120     Вызывает TransBuffer->OnUndoBufferChanged().RemoveAll(this)
```

<a id="sym-892748"></a>

## FRCTransactionListenerManager::Register

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 131 · function

```
void FRCTransactionListenerManager::Register(FRCTransactionListener<CallbackArgs...> & Listener)
```

Передаёт управление PendingListeners.Add с аргументами Listener. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает PendingListeners.Add(Listener)
```

<a id="sym-892749"></a>

## FRCTransactionListenerManager::FRCTransactionListenerManager

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 139 · function

```
FRCTransactionListenerManager::FRCTransactionListenerManager()
```

AST · строки 139–152

```
141 Ветка препроцессора — #if WITH_EDITOR
142   Если (GEditor)
144     Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
146     Вызывает TransBuffer->OnTransactionStateChanged().AddRaw(this, &FRCTransactionListenerManager::OnTransactionChanged)
147     Вызывает TransBuffer->OnUndo().AddRaw(this, &FRCTransactionListenerManager::OnUndo)
148     Вызывает TransBuffer->OnRedo().AddRaw(this, &FRCTransactionListenerManager::OnRedo)
149     Вызывает TransBuffer->OnUndoBufferChanged().AddRaw(this, &FRCTransactionListenerManager::OnUndoBufferChanged)
```

<a id="sym-892750"></a>

## FRCTransactionListenerManager::ExecuteAllListeners

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 159 · function

```
void FRCTransactionListenerManager::ExecuteAllListeners(TArray<FRCTransactionListener<CallbackArgs...>> & InListeners,ERCTransaction::Type InTransactionType)
```

AST · строки 159–168

```
161 Перебор — for (FRCTransactionListener<CallbackArgs...>& InListener : InListeners)
163   Если (InListener.Type == InTransactionType)
165     Вызывает InListener.OnUndoRedo().Broadcast()
```

<a id="sym-892751"></a>

## FRCTransactionListenerManager::OnUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 175 · function

```
void FRCTransactionListenerManager::OnUndo(const FTransactionContext & InTransactionContext,bool bSucceeded)
```

AST · строки 175–186

```
177 Если (!bSucceeded)
179   Завершает вызов без значения
181 Если (TArray<FRCTransactionListener<CallbackArgs...>>* FoundListeners = Listeners.Find( InTransactionContext.TransactionId))
184   Вызывает ExecuteAllListeners(*FoundListeners, ERCTransaction::Undo)
```

<a id="sym-892752"></a>

## FRCTransactionListenerManager::OnRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 193 · function

```
void FRCTransactionListenerManager::OnRedo(const FTransactionContext & InTransactionContext,bool bSucceeded)
```

AST · строки 193–204

```
195 Если (!bSucceeded)
197   Завершает вызов без значения
199 Если (TArray<FRCTransactionListener<CallbackArgs...>>* FoundListeners = Listeners.Find( InTransactionContext.TransactionId))
202   Вызывает ExecuteAllListeners(*FoundListeners, ERCTransaction::Redo)
```

<a id="sym-892753"></a>

## FRCTransactionListenerManager::OnUndoBufferChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 209 · function

```
void FRCTransactionListenerManager::OnUndoBufferChanged()
```

Передаёт управление DeleteUnusedCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает DeleteUnusedCallbacks()
```

<a id="sym-892754"></a>

## FRCTransactionListenerManager::DeleteUnusedCallbacks

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 217 · function

```
void FRCTransactionListenerManager::DeleteUnusedCallbacks()
```

AST · строки 217–241

```
219 Ветка препроцессора — #if WITH_EDITOR
220   Если (GEditor)
222     Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
223     Объявляет — TArray<FGuid> Keys;
224     Вызывает Listeners.GetKeys(Keys)
225     Перебор — for (FGuid Key : Keys)
227       Если (!TransBuffer->UndoBuffer.ContainsByPredicate([Key](TSharedPtr<FTransaction> InTransaction) { return InTransaction->GetId() == Key; }))
232         Вызывает Listeners.Remove(Key)
236   Если (PendingListeners.Num() == 0 && Listeners.Num() == 0)
238     Вызывает Instance.Reset()
```

<a id="sym-892755"></a>

## FRCTransactionListenerManager::DeleteUnusedCallbacks::__anon068b485f0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 228 · function

```
FRCTransactionListenerManager::DeleteUnusedCallbacks::__anon068b485f0202(TSharedPtr<FTransaction> InTransaction)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [Key]
229 Возвращает InTransaction->GetId() == Key
```

<a id="sym-892756"></a>

## FRCTransactionListenerManager::OnTransactionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 248 · function

```
void FRCTransactionListenerManager::OnTransactionChanged(const FTransactionContext & InTransactionContext,ETransactionStateEventType InTransactionState)
```

AST · строки 248–264

```
250 Если (InTransactionState == ETransactionStateEventType::TransactionStarted)
252   Вызывает PendingListeners.Reset()
254 Иначе
254   Если (InTransactionState == ETransactionStateEventType::TransactionFinalized && !Listeners.Contains(InTransactionContext.TransactionId))
257     Если (!PendingListeners.IsEmpty())
259       Вызывает Listeners.FindOrAdd(InTransactionContext.TransactionId).Append(PendingListeners)
260       Вызывает PendingListeners.Empty()
262     Вызывает DeleteUnusedCallbacks()
```

<a id="sym-892757"></a>

## FRCTransactionListenerManager::Instance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlTransactionListenerManager.h, строка 273 · prototype

```
TUniquePtr<FRCTransactionListenerManager<CallbackArgs...>> FRCTransactionListenerManager::Instance(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-892758"></a>

## FPropertyMapStructDeserializerBackendWrapper::ReadProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.cpp, строка 6 · function

```
bool FPropertyMapStructDeserializerBackendWrapper::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 6–20

```
8 Если (InnerBackend.ReadProperty(Property, Outer, Data, ArrayIndex))
10   Объявляет — FReadPropertyData ReadPropertyData;
11   Записывает в ReadPropertyData.Property значение Property
12   Записывает в ReadPropertyData.Data значение Property->ContainerPtrToValuePtr<void>(Data, ArrayIndex)
14   Вызывает ReadProperties.Add(ReadPropertyData)
16   Возвращает true
19 Возвращает false
```

<a id="sym-892759"></a>

## FPropertyMapStructDeserializerBackendWrapper::FPropertyMapStructDeserializerBackendWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 26 · function

```
FPropertyMapStructDeserializerBackendWrapper::FPropertyMapStructDeserializerBackendWrapper(IStructDeserializerBackend & InnerBackend)
```

AST · строки 26–28

```
27 Инициализирует — : InnerBackend(InnerBackend)
28 Пустое тело функции.
```

<a id="sym-892760"></a>

## FPropertyMapStructDeserializerBackendWrapper::GetCurrentPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 32 · function

```
const FString & FPropertyMapStructDeserializerBackendWrapper::GetCurrentPropertyName() const
```

Возвращает результат InnerBackend.GetCurrentPropertyName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает InnerBackend.GetCurrentPropertyName()
```

<a id="sym-892761"></a>

## FPropertyMapStructDeserializerBackendWrapper::GetDebugString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 33 · function

```
FString FPropertyMapStructDeserializerBackendWrapper::GetDebugString() const
```

Возвращает результат InnerBackend.GetDebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает InnerBackend.GetDebugString()
```

<a id="sym-892762"></a>

## FPropertyMapStructDeserializerBackendWrapper::GetLastErrorMessage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 34 · function

```
const FString & FPropertyMapStructDeserializerBackendWrapper::GetLastErrorMessage() const
```

Возвращает результат InnerBackend.GetLastErrorMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–34

```
34 Возвращает InnerBackend.GetLastErrorMessage()
```

<a id="sym-892763"></a>

## FPropertyMapStructDeserializerBackendWrapper::GetNextToken

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 35 · function

```
bool FPropertyMapStructDeserializerBackendWrapper::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

Возвращает результат InnerBackend.GetNextToken с аргументами OutToken. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает InnerBackend.GetNextToken(OutToken)
```

<a id="sym-892764"></a>

## FPropertyMapStructDeserializerBackendWrapper::SkipArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 36 · function

```
void FPropertyMapStructDeserializerBackendWrapper::SkipArray()
```

Передаёт управление InnerBackend.SkipArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает InnerBackend.SkipArray()
```

<a id="sym-892765"></a>

## FPropertyMapStructDeserializerBackendWrapper::SkipStructure

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 37 · function

```
void FPropertyMapStructDeserializerBackendWrapper::SkipStructure()
```

Передаёт управление InnerBackend.SkipStructure без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает InnerBackend.SkipStructure()
```

<a id="sym-892766"></a>

## FPropertyMapStructDeserializerBackendWrapper::ReadProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 38 · prototype

```
bool FPropertyMapStructDeserializerBackendWrapper::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0893.md#sym-892758)

<a id="sym-892767"></a>

## FPropertyMapStructDeserializerBackendWrapper::GetReadProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Serialization/PropertyMapStructDeserializerBackendWrapper.h, строка 41 · function

```
const TArray<FReadPropertyData> & FPropertyMapStructDeserializerBackendWrapper::GetReadProperties() const
```

Границы Ctags · строки 41–41

```
41 Возвращает ReadProperties
```

<a id="sym-892768"></a>

## URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITestData.h, строка 31 · function

```
const FName URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами URemoteControlDeltaAPITestObject, Int32WithSetterValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32WithSetterValue)
```

<a id="sym-892769"></a>

## URemoteControlDeltaAPITestObject::GetFloatWithSetterValuePropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITestData.h, строка 36 · function

```
const FName URemoteControlDeltaAPITestObject::GetFloatWithSetterValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами URemoteControlDeltaAPITestObject, FloatWithSetterValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatWithSetterValue)
```

<a id="sym-892770"></a>

## URemoteControlDeltaAPITestObject::GetInt32WithSetterValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITestData.h, строка 42 · function

```
int32 URemoteControlDeltaAPITestObject::GetInt32WithSetterValue()
```

AST · строки 42–42

```
42 Возвращает Int32WithSetterValue
```

<a id="sym-892771"></a>

## URemoteControlDeltaAPITestObject::SetInt32WithSetterValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITestData.h, строка 45 · function

```
void URemoteControlDeltaAPITestObject::SetInt32WithSetterValue(const int32 NewValue)
```

Выполняет присваивание Int32WithSetterValue из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в Int32WithSetterValue значение NewValue
```

<a id="sym-892772"></a>

## URemoteControlDeltaAPITestObject::GetFloatWithSetterValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITestData.h, строка 71 · function

```
float URemoteControlDeltaAPITestObject::GetFloatWithSetterValue()
```

AST · строки 71–71

```
71 Возвращает FloatWithSetterValue
```

<a id="sym-892773"></a>

## URemoteControlDeltaAPITestObject::SetFloatWithSetterValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITestData.h, строка 72 · prototype

```
void URemoteControlDeltaAPITestObject::SetFloatWithSetterValue(const float & InValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892774)

<a id="sym-892774"></a>

## URemoteControlDeltaAPITestObject::SetFloatWithSetterValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITestData.h, строка 75 · function

```
void URemoteControlDeltaAPITestObject::SetFloatWithSetterValue(const float & InValue)
```

Выполняет присваивание FloatWithSetterValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в FloatWithSetterValue значение InValue
```

<a id="sym-892775"></a>

## SerializeBufferFromJsonString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 27 · prototype

```
void SerializeBufferFromJsonString(const FString & JsonString)
```

Комментарий исходника

```
Fill out JsonBuffer with data from a string containing JSON data.
```

<a id="sym-892776"></a>

## SerializeElementAndReset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 30 · prototype

```
void SerializeElementAndReset(FProperty * Property)
```

Комментарий исходника

```
Fill out JsonBuffer with data for the given property using the data stored in TestObject.
```

<a id="sym-892777"></a>

## ResetTestObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 33 · prototype

```
void ResetTestObject()
```

Комментарий исходника

```
Reset all values in TestObject to their defaults.
```

<a id="sym-892778"></a>

## ApplyOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 42 · prototype

```
void ApplyOperation(FProperty * Property,ERCModifyOperation Operation,bool bIncludeInterceptPayload=true)
```

Комментарий исходника

```
Apply an operation to a property by calling IRemoteControlModule::SetObjectProperties.

@param Property The property to modify on TestObject.
@param Operation The operation to apply to the property.
@param bIncludeInterceptPayload If true, JsonBuffer will be passed as the InPayload argument of SetObjectProperties. Otherwise, an empty array will be passed.
```

<a id="sym-892779"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 44 · function

```
END_DEFINE_SPEC(FRemoteControlDeltaAPISpec)
```

Границы Ctags · строки 44–50

```
48 Вызывает JsonBuffer.SetNumUninitialized(JsonString.GetAllocatedSize())
49 Вызывает FMemory::Memcpy(JsonBuffer.GetData(), JsonString.GetCharArray().GetData(), JsonString.GetAllocatedSize())
```

<a id="sym-892780"></a>

## FRemoteControlDeltaAPISpec::SerializeElementAndReset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 52 · function

```
void FRemoteControlDeltaAPISpec::SerializeElementAndReset(FProperty * Property)
```

AST · строки 52–58

```
54 Вызывает FStructSerializer::SerializeElement(TestObject, Property, INDEX_NONE, SerializerBackend, FStructSerializerPolicies())
57 Вызывает ResetTestObject()
```

<a id="sym-892781"></a>

## FRemoteControlDeltaAPISpec::ResetTestObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 60 · function

```
void FRemoteControlDeltaAPISpec::ResetTestObject()
```

AST · строки 60–70

```
62 Записывает в TestObject->Int32Value значение URemoteControlDeltaAPITestObject::Int32ValueDefault
63 Записывает в TestObject->FloatValue значение URemoteControlDeltaAPITestObject::FloatValueDefault
64 Записывает в TestObject->VectorValue значение URemoteControlDeltaAPITestObject::VectorValueDefault
65 Записывает в TestObject->ColorValue значение URemoteControlDeltaAPITestObject::ColorValueDefault
66 Вызывает TestObject->SetInt32WithSetterValue(URemoteControlDeltaAPITestObject::Int32ValueDefault)
67 Вызывает TestObject->SetFloatWithSetterValue(URemoteControlDeltaAPITestObject::FloatValueDefault)
69 Записывает в TestObject->StructValue.ColorValue значение FRemoteControlDeltaAPITestStruct::ColorValueDefault
```

<a id="sym-892782"></a>

## FRemoteControlDeltaAPISpec::ApplyOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 72 · function

```
void FRemoteControlDeltaAPISpec::ApplyOperation(FProperty * Property,ERCModifyOperation Operation,bool bIncludeInterceptPayload)
```

AST · строки 72–78

```
74 Объявляет — const FRCFieldPathInfo FieldPath(Property);
75 Объявляет — FRCObjectReference ObjectRef;
76 Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::WRITE_ACCESS, TestObject, FieldPath, ObjectRef)
77 Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Json, bIncludeInterceptPayload ? JsonBuffer : TArray<uint8>(), Operation)
```

<a id="sym-892783"></a>

## FRemoteControlDeltaAPISpec::Define

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 80 · function

```
void FRemoteControlDeltaAPISpec::Define()
```

AST · строки 80–599

```
82 Вызывает BeforeEach([this] { TestObject = NewObject<URemoteControlDeltaAPITestObject>(); JsonBuffer.Empty(); Writer.Reset(); Writer.Seek(0); Reader.Reset(); Reader.Seek(0); SerializerBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default); DeserializerBackend = FJsonStructDeserializerBackend(Reader); })
98 Вызывает Describe("Add", [this] { It("should add integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 AddedValue = 42; TestObject->Int32Value = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue); }); It("should add floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float AddedValue = 0.6f; TestObject->FloatValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault + AddedValue); }); It("should add vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector AddedValue = FVector(-20.f, 0.7f, 101.f); TestObject->VectorValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault + AddedValue); }); It("should add colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor AddedValue = FLinearColor(0.4f, 0.1f, 0.2f, 0.8f); TestObject->ColorValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault + AddedValue); }); It("should add a partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"Y\": 12.3 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X); TestEqual("Combined Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y + 12.3f); TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z); }); It("should add property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 AddedValue = 12; TestObject->SetInt32WithSetterValue(AddedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue); }); It("should add property with a getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetFloatWithSetterValuePropertyName()); const float AddedValue = 4.0f; TestObject->SetFloatWithSetterValue(AddedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->GetFloatWithSetterValue(), URemoteControlDeltaAPITestObject::FloatValueDefault + AddedValue); }); It("should add property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 AddedValue = 12; TestObject->SetInt32WithSetterValue(AddedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue); }); It("should add nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor AddedValue = FLinearColor(0.2f, 0.5f, 0.1f, 0.3f); TestObject->StructValue.ColorValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault + AddedValue); }); It("should add a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"G\": 0.2 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R); TestEqual("Combined G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G + 0.2f); TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B); TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A); }); })
230 Вызывает Describe("Subtract", [this] { It("should subtract integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 SubtractedValue = 42; TestObject->Int32Value = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue); }); It("should subtract floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float SubtractedValue = 0.6f; TestObject->FloatValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault - SubtractedValue); }); It("should subtract vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector SubtractedValue = FVector(-20.f, 0.7f, 101.f); TestObject->VectorValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault - SubtractedValue); }); It("should subtract colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor SubtractedValue = FLinearColor(0.4f, 0.1f, 0.2f, 0.8f); TestObject->ColorValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault - SubtractedValue); }); It("should subtract a partial struct's elements only from the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"Z\": 6.7 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X); TestEqual("Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y); TestEqual("Combined Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z - 6.7f); }); It("should subtract property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 SubtractedValue = 27; TestObject->SetInt32WithSetterValue(SubtractedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue); }); It("should subtract property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 SubtractedValue = 27; TestObject->SetInt32WithSetterValue(SubtractedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue); }); It("should subtract nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor SubtractedValue = FLinearColor(0.2f, 0.5f, 0.1f, 0.3f); TestObject->StructValue.ColorValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault - SubtractedValue); }); It("should subtract a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"B\": 0.7 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R); TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G); TestEqual("Combined B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B - 0.7f); TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A); }); })
349 Вызывает Describe("Multiply", [this] { It("should multiply integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 Multiplier = 2; TestObject->Int32Value = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier); }); It("should multiply floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float Multiplier = 3.f; TestObject->FloatValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault * Multiplier); }); It("should multiply vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector Multiplier = FVector(-0.5f, 0.2f, 3.f); TestObject->VectorValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault * Multiplier); }); It("should multiply colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor Multiplier = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->ColorValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault * Multiplier); }); It("should multiply a partial struct's elements only for the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"X\": 3.2 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X * 3.2f); TestEqual("Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y); TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z); }); It("should multiply property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Multiplier = 6; TestObject->SetInt32WithSetterValue(Multiplier); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier); }); It("should multiply property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Multiplier = 6; TestObject->SetInt32WithSetterValue(Multiplier); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier); }); It("should multiply nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor Multiplier = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->StructValue.ColorValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault * Multiplier); }); It("should multiply a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"R\": 2.5 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined r value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R * 2.5f); TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G); TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B); TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A); }); })
468 Вызывает Describe("Divide", [this] { It("should divide integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 Divisor = 2; TestObject->Int32Value = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor); }); It("should ignore divisions by zero", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 Divisor = 0; TestObject->Int32Value = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Unaffected value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault); }); It("should divide floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float Divisor = 3.f; TestObject->FloatValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault / Divisor); }); It("should divide vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector Divisor = FVector(-0.5f, 0.2f, 3.f); TestObject->VectorValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault / Divisor); }); It("should divide colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor Divisor = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->ColorValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault / Divisor); }); It("should divide a partial struct's elements only for the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"Y\": 2.2 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X); TestEqual("Combined Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y / 2.2f); TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z); }); It("should multiply property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Divisor = 4; TestObject->SetInt32WithSetterValue(Divisor); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor); }); It("should multiply property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Divisor = 4; TestObject->SetInt32WithSetterValue(Divisor); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor); }); It("should divide nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor Divisor = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->StructValue.ColorValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault / Divisor); }); It("should divide a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"A\": 1.7 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R); TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G); TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B); TestEqual("Combined A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A / 1.7f); }); })
```

<a id="sym-892784"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 83 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850102
```

Лямбда AST · строки 83–96

```
82 Захват лямбды — [this]
84 Записывает в TestObject значение NewObject<URemoteControlDeltaAPITestObject>()
86 Вызывает JsonBuffer.Empty()
88 Вызывает Writer.Reset()
89 Вызывает Writer.Seek(0)
91 Вызывает Reader.Reset()
92 Вызывает Reader.Seek(0)
94 Записывает в SerializerBackend значение FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default)
95 Записывает в DeserializerBackend значение FJsonStructDeserializerBackend(Reader)
```

<a id="sym-892785"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 99 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202
```

Лямбда AST · строки 99–228

```
98 Захват лямбды — [this]
100 Вызывает It("should add integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 AddedValue = 42; TestObject->Int32Value = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue); })
113 Вызывает It("should add floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float AddedValue = 0.6f; TestObject->FloatValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault + AddedValue); })
126 Вызывает It("should add vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector AddedValue = FVector(-20.f, 0.7f, 101.f); TestObject->VectorValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault + AddedValue); })
139 Вызывает It("should add colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor AddedValue = FLinearColor(0.4f, 0.1f, 0.2f, 0.8f); TestObject->ColorValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault + AddedValue); })
152 Вызывает It("should add a partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"Y\": 12.3 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X); TestEqual("Combined Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y + 12.3f); TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z); })
164 Вызывает It("should add property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 AddedValue = 12; TestObject->SetInt32WithSetterValue(AddedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue); })
177 Вызывает It("should add property with a getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetFloatWithSetterValuePropertyName()); const float AddedValue = 4.0f; TestObject->SetFloatWithSetterValue(AddedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->GetFloatWithSetterValue(), URemoteControlDeltaAPITestObject::FloatValueDefault + AddedValue); })
190 Вызывает It("should add property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 AddedValue = 12; TestObject->SetInt32WithSetterValue(AddedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue); })
203 Вызывает It("should add nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor AddedValue = FLinearColor(0.2f, 0.5f, 0.1f, 0.3f); TestObject->StructValue.ColorValue = AddedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault + AddedValue); })
216 Вызывает It("should add a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"G\": 0.2 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::ADD); TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R); TestEqual("Combined G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G + 0.2f); TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B); TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A); })
```

<a id="sym-892786"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 101 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850302
```

Лямбда AST · строки 101–111

```
100 Захват лямбды — [this]
102 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value));
104 Объявляет — const int32 AddedValue = 42;
105 Записывает в TestObject->Int32Value значение AddedValue
107 Вызывает SerializeElementAndReset(ValueProperty)
108 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
110 Вызывает TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue)
```

<a id="sym-892787"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 114 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850402
```

Лямбда AST · строки 114–124

```
113 Захват лямбды — [this]
115 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue));
117 Объявляет — const float AddedValue = 0.6f;
118 Записывает в TestObject->FloatValue значение AddedValue
120 Вызывает SerializeElementAndReset(ValueProperty)
121 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
123 Вызывает TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault + AddedValue)
```

<a id="sym-892788"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 127 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850502
```

Лямбда AST · строки 127–137

```
126 Захват лямбды — [this]
128 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
130 Объявляет — const FVector AddedValue = FVector(-20.f, 0.7f, 101.f);
131 Записывает в TestObject->VectorValue значение AddedValue
133 Вызывает SerializeElementAndReset(ValueProperty)
134 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
136 Вызывает TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault + AddedValue)
```

<a id="sym-892789"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 140 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850602
```

Лямбда AST · строки 140–150

```
139 Захват лямбды — [this]
141 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue));
143 Объявляет — const FLinearColor AddedValue = FLinearColor(0.4f, 0.1f, 0.2f, 0.8f);
144 Записывает в TestObject->ColorValue значение AddedValue
146 Вызывает SerializeElementAndReset(ValueProperty)
147 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
149 Вызывает TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault + AddedValue)
```

<a id="sym-892790"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 153 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850702
```

Лямбда AST · строки 153–162

```
152 Захват лямбды — [this]
154 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
156 Вызывает SerializeBufferFromJsonString("{ \"VectorValue\": { \"Y\": 12.3 } }")
157 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
159 Вызывает TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X)
160 Вызывает TestEqual("Combined Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y + 12.3f)
161 Вызывает TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z)
```

<a id="sym-892791"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 165 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850802
```

Лямбда AST · строки 165–175

```
164 Захват лямбды — [this]
166 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
168 Объявляет — const int32 AddedValue = 12;
169 Вызывает TestObject->SetInt32WithSetterValue(AddedValue)
171 Вызывает SerializeElementAndReset(ValueProperty)
172 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
174 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue)
```

<a id="sym-892792"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 178 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850902
```

Лямбда AST · строки 178–188

```
177 Захват лямбды — [this]
179 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetFloatWithSetterValuePropertyName());
181 Объявляет — const float AddedValue = 4.0f;
182 Вызывает TestObject->SetFloatWithSetterValue(AddedValue)
184 Вызывает SerializeElementAndReset(ValueProperty)
185 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
187 Вызывает TestEqual("Combined value", TestObject->GetFloatWithSetterValue(), URemoteControlDeltaAPITestObject::FloatValueDefault + AddedValue)
```

<a id="sym-892793"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 191 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850a02
```

Лямбда AST · строки 191–201

```
190 Захват лямбды — [this]
192 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
194 Объявляет — const int32 AddedValue = 12;
195 Вызывает TestObject->SetInt32WithSetterValue(AddedValue)
197 Вызывает SerializeElementAndReset(ValueProperty)
198 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD, false)
200 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault + AddedValue)
```

<a id="sym-892794"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 204 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850b02
```

Лямбда AST · строки 204–214

```
203 Захват лямбды — [this]
205 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
207 Объявляет — const FLinearColor AddedValue = FLinearColor(0.2f, 0.5f, 0.1f, 0.3f);
208 Записывает в TestObject->StructValue.ColorValue значение AddedValue
210 Вызывает SerializeElementAndReset(ValueProperty)
211 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
213 Вызывает TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault + AddedValue)
```

<a id="sym-892795"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 217 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850202::__anon2708fe850c02
```

Лямбда AST · строки 217–227

```
216 Захват лямбды — [this]
218 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
220 Вызывает SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"G\": 0.2 } } }")
221 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::ADD)
223 Вызывает TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R)
224 Вызывает TestEqual("Combined G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G + 0.2f)
225 Вызывает TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B)
226 Вызывает TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A)
```

<a id="sym-892796"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 231 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02
```

Лямбда AST · строки 231–347

```
230 Захват лямбды — [this]
232 Вызывает It("should subtract integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 SubtractedValue = 42; TestObject->Int32Value = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue); })
245 Вызывает It("should subtract floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float SubtractedValue = 0.6f; TestObject->FloatValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault - SubtractedValue); })
258 Вызывает It("should subtract vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector SubtractedValue = FVector(-20.f, 0.7f, 101.f); TestObject->VectorValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault - SubtractedValue); })
271 Вызывает It("should subtract colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor SubtractedValue = FLinearColor(0.4f, 0.1f, 0.2f, 0.8f); TestObject->ColorValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault - SubtractedValue); })
284 Вызывает It("should subtract a partial struct's elements only from the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"Z\": 6.7 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X); TestEqual("Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y); TestEqual("Combined Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z - 6.7f); })
296 Вызывает It("should subtract property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 SubtractedValue = 27; TestObject->SetInt32WithSetterValue(SubtractedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue); })
309 Вызывает It("should subtract property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 SubtractedValue = 27; TestObject->SetInt32WithSetterValue(SubtractedValue); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue); })
322 Вызывает It("should subtract nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor SubtractedValue = FLinearColor(0.2f, 0.5f, 0.1f, 0.3f); TestObject->StructValue.ColorValue = SubtractedValue; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault - SubtractedValue); })
335 Вызывает It("should subtract a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"B\": 0.7 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT); TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R); TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G); TestEqual("Combined B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B - 0.7f); TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A); })
```

<a id="sym-892797"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe850e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 233 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe850e02
```

Лямбда AST · строки 233–243

```
232 Захват лямбды — [this]
234 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value));
236 Объявляет — const int32 SubtractedValue = 42;
237 Записывает в TestObject->Int32Value значение SubtractedValue
239 Вызывает SerializeElementAndReset(ValueProperty)
240 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
242 Вызывает TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue)
```

<a id="sym-892798"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe850f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 246 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe850f02
```

Лямбда AST · строки 246–256

```
245 Захват лямбды — [this]
247 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue));
249 Объявляет — const float SubtractedValue = 0.6f;
250 Записывает в TestObject->FloatValue значение SubtractedValue
252 Вызывает SerializeElementAndReset(ValueProperty)
253 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
255 Вызывает TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault - SubtractedValue)
```

<a id="sym-892799"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 259 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851002
```

Лямбда AST · строки 259–269

```
258 Захват лямбды — [this]
260 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
262 Объявляет — const FVector SubtractedValue = FVector(-20.f, 0.7f, 101.f);
263 Записывает в TestObject->VectorValue значение SubtractedValue
265 Вызывает SerializeElementAndReset(ValueProperty)
266 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
268 Вызывает TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault - SubtractedValue)
```

<a id="sym-892800"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 272 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851102
```

Лямбда AST · строки 272–282

```
271 Захват лямбды — [this]
273 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue));
275 Объявляет — const FLinearColor SubtractedValue = FLinearColor(0.4f, 0.1f, 0.2f, 0.8f);
276 Записывает в TestObject->ColorValue значение SubtractedValue
278 Вызывает SerializeElementAndReset(ValueProperty)
279 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
281 Вызывает TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault - SubtractedValue)
```

<a id="sym-892801"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 285 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851202
```

Лямбда AST · строки 285–294

```
284 Захват лямбды — [this]
286 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
288 Вызывает SerializeBufferFromJsonString("{ \"VectorValue\": { \"Z\": 6.7 } }")
289 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
291 Вызывает TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X)
292 Вызывает TestEqual("Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y)
293 Вызывает TestEqual("Combined Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z - 6.7f)
```

<a id="sym-892802"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 297 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851302
```

Лямбда AST · строки 297–307

```
296 Захват лямбды — [this]
298 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
300 Объявляет — const int32 SubtractedValue = 27;
301 Вызывает TestObject->SetInt32WithSetterValue(SubtractedValue)
303 Вызывает SerializeElementAndReset(ValueProperty)
304 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
306 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue)
```

<a id="sym-892803"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 310 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851402
```

Лямбда AST · строки 310–320

```
309 Захват лямбды — [this]
311 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
313 Объявляет — const int32 SubtractedValue = 27;
314 Вызывает TestObject->SetInt32WithSetterValue(SubtractedValue)
316 Вызывает SerializeElementAndReset(ValueProperty)
317 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT, false)
319 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault - SubtractedValue)
```

<a id="sym-892804"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 323 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851502
```

Лямбда AST · строки 323–333

```
322 Захват лямбды — [this]
324 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
326 Объявляет — const FLinearColor SubtractedValue = FLinearColor(0.2f, 0.5f, 0.1f, 0.3f);
327 Записывает в TestObject->StructValue.ColorValue значение SubtractedValue
329 Вызывает SerializeElementAndReset(ValueProperty)
330 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
332 Вызывает TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault - SubtractedValue)
```

<a id="sym-892805"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 336 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe850d02::__anon2708fe851602
```

Лямбда AST · строки 336–346

```
335 Захват лямбды — [this]
337 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
339 Вызывает SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"B\": 0.7 } } }")
340 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::SUBTRACT)
342 Вызывает TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R)
343 Вызывает TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G)
344 Вызывает TestEqual("Combined B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B - 0.7f)
345 Вызывает TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A)
```

<a id="sym-892806"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 350 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702
```

Лямбда AST · строки 350–466

```
349 Захват лямбды — [this]
351 Вызывает It("should multiply integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 Multiplier = 2; TestObject->Int32Value = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier); })
364 Вызывает It("should multiply floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float Multiplier = 3.f; TestObject->FloatValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault * Multiplier); })
377 Вызывает It("should multiply vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector Multiplier = FVector(-0.5f, 0.2f, 3.f); TestObject->VectorValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault * Multiplier); })
390 Вызывает It("should multiply colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor Multiplier = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->ColorValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault * Multiplier); })
403 Вызывает It("should multiply a partial struct's elements only for the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"X\": 3.2 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X * 3.2f); TestEqual("Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y); TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z); })
415 Вызывает It("should multiply property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Multiplier = 6; TestObject->SetInt32WithSetterValue(Multiplier); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier); })
428 Вызывает It("should multiply property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Multiplier = 6; TestObject->SetInt32WithSetterValue(Multiplier); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier); })
441 Вызывает It("should multiply nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor Multiplier = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->StructValue.ColorValue = Multiplier; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault * Multiplier); })
454 Вызывает It("should multiply a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"R\": 2.5 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY); TestEqual("Combined r value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R * 2.5f); TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G); TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B); TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A); })
```

<a id="sym-892807"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 352 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851802
```

Лямбда AST · строки 352–362

```
351 Захват лямбды — [this]
353 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value));
355 Объявляет — const int32 Multiplier = 2;
356 Записывает в TestObject->Int32Value значение Multiplier
358 Вызывает SerializeElementAndReset(ValueProperty)
359 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
361 Вызывает TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier)
```

<a id="sym-892808"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 365 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851902
```

Лямбда AST · строки 365–375

```
364 Захват лямбды — [this]
366 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue));
368 Объявляет — const float Multiplier = 3.f;
369 Записывает в TestObject->FloatValue значение Multiplier
371 Вызывает SerializeElementAndReset(ValueProperty)
372 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
374 Вызывает TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault * Multiplier)
```

<a id="sym-892809"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 378 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851a02
```

Лямбда AST · строки 378–388

```
377 Захват лямбды — [this]
379 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
381 Объявляет — const FVector Multiplier = FVector(-0.5f, 0.2f, 3.f);
382 Записывает в TestObject->VectorValue значение Multiplier
384 Вызывает SerializeElementAndReset(ValueProperty)
385 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
387 Вызывает TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault * Multiplier)
```

<a id="sym-892810"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 391 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851b02
```

Лямбда AST · строки 391–401

```
390 Захват лямбды — [this]
392 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue));
394 Объявляет — const FLinearColor Multiplier = FLinearColor(2.f, 0.8f, 1.6f, 1.3f);
395 Записывает в TestObject->ColorValue значение Multiplier
397 Вызывает SerializeElementAndReset(ValueProperty)
398 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
400 Вызывает TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault * Multiplier)
```

<a id="sym-892811"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 404 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851c02
```

Лямбда AST · строки 404–413

```
403 Захват лямбды — [this]
405 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
407 Вызывает SerializeBufferFromJsonString("{ \"VectorValue\": { \"X\": 3.2 } }")
408 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
410 Вызывает TestEqual("Combined X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X * 3.2f)
411 Вызывает TestEqual("Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y)
412 Вызывает TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z)
```

<a id="sym-892812"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 416 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851d02
```

Лямбда AST · строки 416–426

```
415 Захват лямбды — [this]
417 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
419 Объявляет — const int32 Multiplier = 6;
420 Вызывает TestObject->SetInt32WithSetterValue(Multiplier)
422 Вызывает SerializeElementAndReset(ValueProperty)
423 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
425 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier)
```

<a id="sym-892813"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 429 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851e02
```

Лямбда AST · строки 429–439

```
428 Захват лямбды — [this]
430 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
432 Объявляет — const int32 Multiplier = 6;
433 Вызывает TestObject->SetInt32WithSetterValue(Multiplier)
435 Вызывает SerializeElementAndReset(ValueProperty)
436 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY, false)
438 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault * Multiplier)
```

<a id="sym-892814"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 442 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe851f02
```

Лямбда AST · строки 442–452

```
441 Захват лямбды — [this]
443 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
445 Объявляет — const FLinearColor Multiplier = FLinearColor(2.f, 0.8f, 1.6f, 1.3f);
446 Записывает в TestObject->StructValue.ColorValue значение Multiplier
448 Вызывает SerializeElementAndReset(ValueProperty)
449 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
451 Вызывает TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault * Multiplier)
```

<a id="sym-892815"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe852002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 455 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe851702::__anon2708fe852002
```

Лямбда AST · строки 455–465

```
454 Захват лямбды — [this]
456 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
458 Вызывает SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"R\": 2.5 } } }")
459 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::MULTIPLY)
461 Вызывает TestEqual("Combined r value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R * 2.5f)
462 Вызывает TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G)
463 Вызывает TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B)
464 Вызывает TestEqual("A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A)
```

<a id="sym-892816"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 469 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102
```

Лямбда AST · строки 469–598

```
468 Захват лямбды — [this]
470 Вызывает It("should divide integers", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 Divisor = 2; TestObject->Int32Value = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor); })
483 Вызывает It("should ignore divisions by zero", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value)); const int32 Divisor = 0; TestObject->Int32Value = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Unaffected value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault); })
496 Вызывает It("should divide floats", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue)); const float Divisor = 3.f; TestObject->FloatValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault / Divisor); })
509 Вызывает It("should divide vectors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); const FVector Divisor = FVector(-0.5f, 0.2f, 3.f); TestObject->VectorValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault / Divisor); })
522 Вызывает It("should divide colors", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue)); const FLinearColor Divisor = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->ColorValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault / Divisor); })
535 Вызывает It("should divide a partial struct's elements only for the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue)); SerializeBufferFromJsonString("{ \"VectorValue\": { \"Y\": 2.2 } }"); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X); TestEqual("Combined Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y / 2.2f); TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z); })
547 Вызывает It("should multiply property with a blueprint getter/setter", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Divisor = 4; TestObject->SetInt32WithSetterValue(Divisor); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor); })
560 Вызывает It("should multiply property with a blueprint getter/setter and no intercept payload", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName()); const int32 Divisor = 4; TestObject->SetInt32WithSetterValue(Divisor); SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE, false); TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor); })
573 Вызывает It("should divide nested struct values", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); const FLinearColor Divisor = FLinearColor(2.f, 0.8f, 1.6f, 1.3f); TestObject->StructValue.ColorValue = Divisor; SerializeElementAndReset(ValueProperty); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault / Divisor); })
586 Вызывает It("should divide a nested partial struct's elements only to the provided field", [this] { FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue)); SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"A\": 1.7 } } }"); ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE); TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R); TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G); TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B); TestEqual("Combined A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A / 1.7f); })
```

<a id="sym-892817"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 471 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852202
```

Лямбда AST · строки 471–481

```
470 Захват лямбды — [this]
472 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value));
474 Объявляет — const int32 Divisor = 2;
475 Записывает в TestObject->Int32Value значение Divisor
477 Вызывает SerializeElementAndReset(ValueProperty)
478 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
480 Вызывает TestEqual("Combined value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor)
```

<a id="sym-892818"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 484 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852302
```

Лямбда AST · строки 484–494

```
483 Захват лямбды — [this]
485 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, Int32Value));
487 Объявляет — const int32 Divisor = 0;
488 Записывает в TestObject->Int32Value значение Divisor
490 Вызывает SerializeElementAndReset(ValueProperty)
491 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
493 Вызывает TestEqual("Unaffected value", TestObject->Int32Value, URemoteControlDeltaAPITestObject::Int32ValueDefault)
```

<a id="sym-892819"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 497 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852402
```

Лямбда AST · строки 497–507

```
496 Захват лямбды — [this]
498 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, FloatValue));
500 Объявляет — const float Divisor = 3.f;
501 Записывает в TestObject->FloatValue значение Divisor
503 Вызывает SerializeElementAndReset(ValueProperty)
504 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
506 Вызывает TestEqual("Combined value", TestObject->FloatValue, URemoteControlDeltaAPITestObject::FloatValueDefault / Divisor)
```

<a id="sym-892820"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 510 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852502
```

Лямбда AST · строки 510–520

```
509 Захват лямбды — [this]
511 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
513 Объявляет — const FVector Divisor = FVector(-0.5f, 0.2f, 3.f);
514 Записывает в TestObject->VectorValue значение Divisor
516 Вызывает SerializeElementAndReset(ValueProperty)
517 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
519 Вызывает TestEqual("Combined value", TestObject->VectorValue, URemoteControlDeltaAPITestObject::VectorValueDefault / Divisor)
```

<a id="sym-892821"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 523 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852602
```

Лямбда AST · строки 523–533

```
522 Захват лямбды — [this]
524 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, ColorValue));
526 Объявляет — const FLinearColor Divisor = FLinearColor(2.f, 0.8f, 1.6f, 1.3f);
527 Записывает в TestObject->ColorValue значение Divisor
529 Вызывает SerializeElementAndReset(ValueProperty)
530 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
532 Вызывает TestEqual("Combined value", TestObject->ColorValue, URemoteControlDeltaAPITestObject::ColorValueDefault / Divisor)
```

<a id="sym-892822"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 536 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852702
```

Лямбда AST · строки 536–545

```
535 Захват лямбды — [this]
537 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, VectorValue));
539 Вызывает SerializeBufferFromJsonString("{ \"VectorValue\": { \"Y\": 2.2 } }")
540 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
542 Вызывает TestEqual("X value", TestObject->VectorValue.X, URemoteControlDeltaAPITestObject::VectorValueDefault.X)
543 Вызывает TestEqual("Combined Y value", TestObject->VectorValue.Y, URemoteControlDeltaAPITestObject::VectorValueDefault.Y / 2.2f)
544 Вызывает TestEqual("Z value", TestObject->VectorValue.Z, URemoteControlDeltaAPITestObject::VectorValueDefault.Z)
```

<a id="sym-892823"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 548 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852802
```

Лямбда AST · строки 548–558

```
547 Захват лямбды — [this]
549 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
551 Объявляет — const int32 Divisor = 4;
552 Вызывает TestObject->SetInt32WithSetterValue(Divisor)
554 Вызывает SerializeElementAndReset(ValueProperty)
555 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
557 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor)
```

<a id="sym-892824"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 561 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852902
```

Лямбда AST · строки 561–571

```
560 Захват лямбды — [this]
562 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), URemoteControlDeltaAPITestObject::GetInt32WithSetterValuePropertyName());
564 Объявляет — const int32 Divisor = 4;
565 Вызывает TestObject->SetInt32WithSetterValue(Divisor)
567 Вызывает SerializeElementAndReset(ValueProperty)
568 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE, false)
570 Вызывает TestEqual("Combined value", TestObject->GetInt32WithSetterValue(), URemoteControlDeltaAPITestObject::Int32ValueDefault / Divisor)
```

<a id="sym-892825"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 574 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852a02
```

Лямбда AST · строки 574–584

```
573 Захват лямбды — [this]
575 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
577 Объявляет — const FLinearColor Divisor = FLinearColor(2.f, 0.8f, 1.6f, 1.3f);
578 Записывает в TestObject->StructValue.ColorValue значение Divisor
580 Вызывает SerializeElementAndReset(ValueProperty)
581 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
583 Вызывает TestEqual("Combined value", TestObject->StructValue.ColorValue, FRemoteControlDeltaAPITestStruct::ColorValueDefault / Divisor)
```

<a id="sym-892826"></a>

## FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlDeltaAPITests.spec.cpp, строка 587 · function

```
FRemoteControlDeltaAPISpec::Define::__anon2708fe852102::__anon2708fe852b02
```

Лямбда AST · строки 587–597

```
586 Захват лямбды — [this]
588 Объявляет — FProperty* ValueProperty = FindFProperty<FProperty>(URemoteControlDeltaAPITestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlDeltaAPITestObject, StructValue));
590 Вызывает SerializeBufferFromJsonString("{ \"StructValue\": { \"ColorValue\": { \"A\": 1.7 } } }")
591 Вызывает ApplyOperation(ValueProperty, ERCModifyOperation::DIVIDE)
593 Вызывает TestEqual("R value", TestObject->StructValue.ColorValue.R, FRemoteControlDeltaAPITestStruct::ColorValueDefault.R)
594 Вызывает TestEqual("G value", TestObject->StructValue.ColorValue.G, FRemoteControlDeltaAPITestStruct::ColorValueDefault.G)
595 Вызывает TestEqual("B value", TestObject->StructValue.ColorValue.B, FRemoteControlDeltaAPITestStruct::ColorValueDefault.B)
596 Вызывает TestEqual("Combined A value", TestObject->StructValue.ColorValue.A, FRemoteControlDeltaAPITestStruct::ColorValueDefault.A / 1.7f)
```

<a id="sym-892827"></a>

## UE::RemoteControl::Test::Private::ForEachInterceptionProcessor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 9 · function

```
bool UE::RemoteControl::Test::Private::ForEachInterceptionProcessor(TFunctionRef<void (IRemoteControlInterceptionFeatureProcessor *)> InFunction)
```

AST · строки 9–27

```
11 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
12 Объявляет — const FName ProcessorFeatureName = IRemoteControlInterceptionFeatureProcessor::GetName();
13 Объявляет — const int32 NumProcessors = ModularFeatures.GetModularFeatureImplementationCount(ProcessorFeatureName);
15 Цикл — for (int32 ProcessorIdx = 0; ProcessorIdx < NumProcessors; ++ProcessorIdx)
17   Объявляет — IRemoteControlInterceptionFeatureProcessor* const Processor = static_cast<IRemoteControlInterceptionFeatureProcessor*>( ModularFeatures.GetModularFeatureImplementation(ProcessorFeatureName, ProcessorIdx));
20   Если (Processor)
22     Вызывает InFunction(Processor)
26 Возвращает NumProcessors > 0
```

<a id="sym-892828"></a>

## FRemoteControlInterceptionForwardInterceptor::SetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 30 · function

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::SetObjectProperties(FRCIPropertiesMetadata & InObjectProperties)
```

AST · строки 30–38

```
32 Объявляет — using namespace UE::RemoteControl::Test::Private;
33 Объявляет — const bool bForwarded = ForEachInterceptionProcessor([&InObjectProperties](IRemoteControlInterceptionFeatureProcessor* InProcessor) { InProcessor->SetObjectProperties(InObjectProperties); });
37 Возвращает bForwarded ? ERCIResponse::Intercept : ERCIResponse::Apply
```

<a id="sym-892829"></a>

## FRemoteControlInterceptionForwardInterceptor::SetObjectProperties::__anonf210ec2d0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 34 · function

```
FRemoteControlInterceptionForwardInterceptor::SetObjectProperties::__anonf210ec2d0102(IRemoteControlInterceptionFeatureProcessor* InProcessor)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&InObjectProperties]
35 Вызывает InProcessor->SetObjectProperties(InObjectProperties)
```

<a id="sym-892830"></a>

## FRemoteControlInterceptionForwardInterceptor::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 40 · function

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::ResetObjectProperties(FRCIObjectMetadata & InObject)
```

AST · строки 40–48

```
42 Объявляет — using namespace UE::RemoteControl::Test::Private;
43 Объявляет — const bool bForwarded = ForEachInterceptionProcessor([&InObject](IRemoteControlInterceptionFeatureProcessor* InProcessor) { InProcessor->ResetObjectProperties(InObject); });
47 Возвращает bForwarded ? ERCIResponse::Intercept : ERCIResponse::Apply
```

<a id="sym-892831"></a>

## FRemoteControlInterceptionForwardInterceptor::ResetObjectProperties::__anonf210ec2d0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 44 · function

```
FRemoteControlInterceptionForwardInterceptor::ResetObjectProperties::__anonf210ec2d0202(IRemoteControlInterceptionFeatureProcessor* InProcessor)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&InObject]
45 Вызывает InProcessor->ResetObjectProperties(InObject)
```

<a id="sym-892832"></a>

## FRemoteControlInterceptionForwardInterceptor::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 50 · function

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::InvokeCall(FRCIFunctionMetadata & InFunction)
```

AST · строки 50–58

```
52 Объявляет — using namespace UE::RemoteControl::Test::Private;
53 Объявляет — const bool bForwarded = ForEachInterceptionProcessor([&InFunction](IRemoteControlInterceptionFeatureProcessor* InProcessor) { InProcessor->InvokeCall(InFunction); });
57 Возвращает bForwarded ? ERCIResponse::Intercept : ERCIResponse::Apply
```

<a id="sym-892833"></a>

## FRemoteControlInterceptionForwardInterceptor::InvokeCall::__anonf210ec2d0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 54 · function

```
FRemoteControlInterceptionForwardInterceptor::InvokeCall::__anonf210ec2d0302(IRemoteControlInterceptionFeatureProcessor* InProcessor)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&InFunction]
55 Вызывает InProcessor->InvokeCall(InFunction)
```

<a id="sym-892834"></a>

## FRemoteControlInterceptionForwardInterceptor::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 60 · function

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::SetPresetController(FRCIControllerMetadata & InController)
```

AST · строки 60–68

```
62 Объявляет — using namespace UE::RemoteControl::Test::Private;
63 Объявляет — const bool bForwarded = ForEachInterceptionProcessor([&InController](IRemoteControlInterceptionFeatureProcessor* InProcessor) { InProcessor->SetPresetController(InController); });
67 Возвращает bForwarded ? ERCIResponse::Intercept : ERCIResponse::Apply
```

<a id="sym-892835"></a>

## FRemoteControlInterceptionForwardInterceptor::SetPresetController::__anonf210ec2d0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.cpp, строка 64 · function

```
FRemoteControlInterceptionForwardInterceptor::SetPresetController::__anonf210ec2d0402(IRemoteControlInterceptionFeatureProcessor* InProcessor)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&InController]
65 Вызывает InProcessor->SetPresetController(InController)
```

<a id="sym-892836"></a>

## FRemoteControlInterceptionForwardInterceptor::FRemoteControlInterceptionForwardInterceptor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.h, строка 13 · prototype

```
FRemoteControlInterceptionForwardInterceptor::FRemoteControlInterceptionForwardInterceptor()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892837"></a>

## FRemoteControlInterceptionForwardInterceptor::~FRemoteControlInterceptionForwardInterceptor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.h, строка 14 · prototype

```
FRemoteControlInterceptionForwardInterceptor::~FRemoteControlInterceptionForwardInterceptor()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892838"></a>

## FRemoteControlInterceptionForwardInterceptor::SetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.h, строка 18 · prototype

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::SetObjectProperties(FRCIPropertiesMetadata & InObjectProperties)
```

[Разбор связанной реализации](symbols-0893.md#sym-892828)

Комментарий исходника

```
~ Begin IRemoteControlInterceptionCommands
```

<a id="sym-892839"></a>

## FRemoteControlInterceptionForwardInterceptor::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.h, строка 19 · prototype

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::ResetObjectProperties(FRCIObjectMetadata & InObject)
```

[Разбор связанной реализации](symbols-0893.md#sym-892830)

<a id="sym-892840"></a>

## FRemoteControlInterceptionForwardInterceptor::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.h, строка 20 · prototype

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::InvokeCall(FRCIFunctionMetadata & InFunction)
```

[Разбор связанной реализации](symbols-0893.md#sym-892832)

<a id="sym-892841"></a>

## FRemoteControlInterceptionForwardInterceptor::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionForwardInterceptor.h, строка 21 · prototype

```
ERCIResponse FRemoteControlInterceptionForwardInterceptor::SetPresetController(FRCIControllerMetadata & InController)
```

[Разбор связанной реализации](symbols-0893.md#sym-892834)

<a id="sym-892842"></a>

## FRemoteControlInterceptionTest::FRemoteControlInterceptionTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 27 · prototype

```
FRemoteControlInterceptionTest::FRemoteControlInterceptionTest()
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-892843"></a>

## FRemoteControlInterceptionTest::FRemoteControlInterceptionTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 29 · function

```
FRemoteControlInterceptionTest::FRemoteControlInterceptionTest(FAutomationTestBase * InTest)
```

AST · строки 29–64

```
30 Инициализирует — : Test(InTest)
33 Записывает в Preset значение TStrongObjectPtr<URemoteControlPreset>(NewObject<URemoteControlPreset>())
34 Записывает в RemoteControlInterceptionTestObject значение TStrongObjectPtr<URemoteControlInterceptionTestObject>{ NewObject<URemoteControlInterceptionTestObject>() }
37 Записывает в CustomStructProperty значение FindFProperty<FProperty>(URemoteControlInterceptionTestObject::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlInterceptionTestObject, CustomStruct))
38 Записывает в Int32ValueProperty значение FindFProperty<FProperty>(FRemoteControlInterceptionTestStruct::StaticStruct(), GET_MEMBER_NAME_CHECKED(FRemoteControlInterceptionTestStruct, Int32Value))
39 Объявляет — const FString Int32ValuePropertyFullPath = FString::Printf(TEXT("%s.%s"), *CustomStructProperty->GetName(), *Int32ValueProperty->GetName());
40 Записывает в Int32ValuePropertyRCProp значение Preset->ExposeProperty(RemoteControlInterceptionTestObject.Get(), FRCFieldPathInfo{ Int32ValuePropertyFullPath }).Pin()
43 Объявляет — static const FName ValueWithSetterName(TEXT("ValueWithSetter"));
44 Записывает в ValueWithSetterProperty значение FindFProperty<FProperty>(URemoteControlInterceptionTestObject::StaticClass(), ValueWithSetterName)
45 Вызывает check(ValueWithSetterProperty)
46 Записывает в ValueWithSetterRCProp значение Preset->ExposeProperty(RemoteControlInterceptionTestObject.Get(), FRCFieldPathInfo{ ValueWithSetterProperty->GetName() }).Pin()
49 Объявляет — UClass* TestObjectClass = RemoteControlInterceptionTestObject->StaticClass();
50 Объявляет — UFunction* TestFunctionClass = TestObjectClass->FindFunctionByName("TestFunction");
51 Записывает в TestFunctionRC значение Preset->ExposeFunction(RemoteControlInterceptionTestObject.Get(), TestFunctionClass).Pin()
54 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение FRemoteControlInterceptionTestStruct::Int32ValueDefault
57 Записывает в FeatureInterceptor значение MakeUnique<FRemoteControlInterceptionForwardInterceptor>()
58 Записывает в FeatureProcessor значение MakeUnique<FRemoteControlInterceptionProcessor>()
61 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
62 Вызывает ModularFeatures.RegisterModularFeature(IRemoteControlInterceptionFeatureInterceptor::GetName(), FeatureInterceptor.Get())
63 Вызывает ModularFeatures.RegisterModularFeature(IRemoteControlInterceptionFeatureProcessor::GetName(), FeatureProcessor.Get())
```

<a id="sym-892844"></a>

## FRemoteControlInterceptionTest::~FRemoteControlInterceptionTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 66 · function

```
FRemoteControlInterceptionTest::~FRemoteControlInterceptionTest()
```

AST · строки 66–72

```
69 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
70 Вызывает ModularFeatures.UnregisterModularFeature(IRemoteControlInterceptionFeatureInterceptor::GetName(), FeatureInterceptor.Get())
71 Вызывает ModularFeatures.UnregisterModularFeature(IRemoteControlInterceptionFeatureProcessor::GetName(), FeatureProcessor.Get())
```

<a id="sym-892845"></a>

## FRemoteControlInterceptionTest::TestCPPApi

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 74 · function

```
void FRemoteControlInterceptionTest::TestCPPApi()
```

AST · строки 74–105

```
77 Объявляет — TArray<uint8> ApiBuffer;
78 Объявляет — FMemoryWriter MemoryWriter(ApiBuffer);
79 Объявляет — FMemoryReader MemoryReader(ApiBuffer);
80 Объявляет — FCborWriter CborWriter(&MemoryWriter);
83 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
84 Вызывает CborWriter.WriteValue(Int32ValuePropertyRCProp->GetProperty()->GetName())
85 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение Int32ValueTest
86 Вызывает CborWriter.WriteValue((int64)RemoteControlInterceptionTestObject->CustomStruct.Int32Value)
87 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение FRemoteControlInterceptionTestStruct::Int32ValueDefault
88 Вызывает CborWriter.WriteContainerEnd()
91 Объявляет — FCborStructDeserializerBackend CborStructDeserializerBackend(MemoryReader);
94 Объявляет — FRCObjectReference ObjectRef;
95 Записывает в ObjectRef.Property значение Int32ValuePropertyRCProp->GetProperty()
96 Записывает в ObjectRef.Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
97 Записывает в ObjectRef.PropertyPathInfo значение Int32ValuePropertyRCProp->FieldPathInfo.ToString()
99 Перебор — for (UObject* Object : Int32ValuePropertyRCProp->GetBoundObjects())
101   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
103   Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, CborStructDeserializerBackend, ERCPayloadType::Cbor, ApiBuffer)
```

<a id="sym-892846"></a>

## FRemoteControlInterceptionTest::TestCbor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 107 · function

```
void FRemoteControlInterceptionTest::TestCbor()
```

AST · строки 107–134

```
110 Объявляет — TArray<uint8> CborBuffer;
111 Объявляет — FMemoryReader Reader(CborBuffer);
112 Объявляет — FMemoryWriter Writer(CborBuffer);
115 Объявляет — FCborStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
116 Объявляет — FCborStructDeserializerBackend DeserializerBackend(Reader);
118 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение Int32ValueTest
119 Вызывает FStructSerializer::SerializeElement(&RemoteControlInterceptionTestObject->CustomStruct, Int32ValueProperty, INDEX_NONE, SerializerBackend, FStructSerializerPolicies())
120 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение FRemoteControlInterceptionTestStruct::Int32ValueDefault
123 Объявляет — FRCObjectReference ObjectRef;
124 Записывает в ObjectRef.Property значение Int32ValuePropertyRCProp->GetProperty()
125 Записывает в ObjectRef.Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
126 Записывает в ObjectRef.PropertyPathInfo значение Int32ValuePropertyRCProp->FieldPathInfo.ToString()
128 Перебор — for (UObject* Object : Int32ValuePropertyRCProp->GetBoundObjects())
130   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
132   Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Cbor, CborBuffer)
```

<a id="sym-892847"></a>

## FRemoteControlInterceptionTest::TestJson

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 136 · function

```
void FRemoteControlInterceptionTest::TestJson()
```

AST · строки 136–164

```
139 Объявляет — TArray<uint8> JsonBuffer;
140 Объявляет — FMemoryReader Reader(JsonBuffer);
141 Объявляет — FMemoryWriter Writer(JsonBuffer);
144 Объявляет — FJsonStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
145 Объявляет — FJsonStructDeserializerBackend DeserializerBackend(Reader);
148 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение Int32ValueTest
149 Вызывает FStructSerializer::SerializeElement(&RemoteControlInterceptionTestObject->CustomStruct, Int32ValueProperty, INDEX_NONE, SerializerBackend, FStructSerializerPolicies())
150 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение FRemoteControlInterceptionTestStruct::Int32ValueDefault
153 Объявляет — FRCObjectReference ObjectRef;
154 Записывает в ObjectRef.Property значение Int32ValuePropertyRCProp->GetProperty()
155 Записывает в ObjectRef.Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
156 Записывает в ObjectRef.PropertyPathInfo значение Int32ValuePropertyRCProp->FieldPathInfo.ToString()
158 Перебор — for (UObject* Object : Int32ValuePropertyRCProp->GetBoundObjects())
160   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
162   Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Json, JsonBuffer)
```

<a id="sym-892848"></a>

## FRemoteControlInterceptionTest::TestValueWithSetter_Json

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 166 · function

```
void FRemoteControlInterceptionTest::TestValueWithSetter_Json()
```

AST · строки 166–197

```
169 Объявляет — TArray<uint8> JsonBuffer;
170 Объявляет — FMemoryReader Reader(JsonBuffer);
171 Объявляет — FMemoryWriter Writer(JsonBuffer);
174 Объявляет — FJsonStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
175 Объявляет — FJsonStructDeserializerBackend DeserializerBackend(Reader);
178 Объявляет — const FString TestValue = TEXT("ValueWithSetter_TestValue");
179 Объявляет — const FString DefaultValue = RemoteControlInterceptionTestObject->GetValueWithSetter();
180 Вызывает RemoteControlInterceptionTestObject->SetValueWithSetter(TestValue)
181 Вызывает FStructSerializer::SerializeElement(RemoteControlInterceptionTestObject.Get(), ValueWithSetterProperty, INDEX_NONE, SerializerBackend, FStructSerializerPolicies())
182 Вызывает RemoteControlInterceptionTestObject->SetValueWithSetter(DefaultValue)
185 Объявляет — FRCObjectReference ObjectRef;
186 Записывает в ObjectRef.Property значение ValueWithSetterRCProp->GetProperty()
187 Записывает в ObjectRef.Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
188 Записывает в ObjectRef.PropertyPathInfo значение ValueWithSetterRCProp->FieldPathInfo.ToString()
190 Перебор — for (UObject* Object : ValueWithSetterRCProp->GetBoundObjects())
192   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
193   Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Json, JsonBuffer)
196 Вызывает Test->TestEqual(TEXT("Property value with setter different than expected"), RemoteControlInterceptionTestObject->GetValueWithSetter(), TestValue)
```

<a id="sym-892849"></a>

## FRemoteControlInterceptionTest::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 199 · function

```
void FRemoteControlInterceptionTest::ResetObjectProperties()
```

AST · строки 199–218

```
202 Записывает в RemoteControlInterceptionTestObject->CustomStruct.Int32Value значение Int32ValueTest
205 Объявляет — FRCObjectReference ObjectRef;
206 Записывает в ObjectRef.Property значение Int32ValuePropertyRCProp->GetProperty()
207 Записывает в ObjectRef.Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
208 Записывает в ObjectRef.PropertyPathInfo значение Int32ValuePropertyRCProp->FieldPathInfo.ToString()
210 Перебор — for (UObject* Object : Int32ValuePropertyRCProp->GetBoundObjects())
212   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef)
214   Вызывает IRemoteControlModule::Get().ResetObjectProperties(ObjectRef, true)
217 Вызывает Test->TestNotEqual(TEXT("The property value should be applied only after interception"), Int32ValueTest, RemoteControlInterceptionTestObject->CustomStruct.Int32Value)
```

<a id="sym-892850"></a>

## FRemoteControlInterceptionTest::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 220 · function

```
void FRemoteControlInterceptionTest::InvokeCall()
```

AST · строки 220–339

```
222 Если (!TestFunctionRC.IsValid())
224   Вызывает Test->AddError(TEXT("TestFunctionRC not valid"))
225   Завершает вызов без значения
228 Объявляет — constexpr auto InStructName = TEXT("InStruct");
229 Объявляет — constexpr auto InTestFactorName = TEXT("InTestFactor");
230 Объявляет — const FName Int32ValueStructName = GET_MEMBER_NAME_CHECKED(FRemoteControlInterceptionFunctionParamStruct, Int32Value);
231 Объявляет — const FName IntArrayStructName = GET_MEMBER_NAME_CHECKED(FRemoteControlInterceptionFunctionParamStruct, IntArray);
232 Объявляет — const FName IntStringStructName = GET_MEMBER_NAME_CHECKED(FRemoteControlInterceptionFunctionParamStruct, IntString);
235 Объявляет — FRemoteControlInterceptionFunctionParamStruct FunctionParamStruct;
236 Записывает в FunctionParamStruct.Int32Value значение 14
237 Вызывает FunctionParamStruct.IntArray.Add(1)
238 Вызывает FunctionParamStruct.IntArray.Add(2)
239 Вызывает FunctionParamStruct.IntArray.Add(3)
240 Записывает в FunctionParamStruct.IntString значение FString::FromInt(FunctionParamStruct.Int32Value)
241 Объявляет — constexpr int32 TestFactorInt = 3;
244 Записывает в RemoteControlInterceptionTestObject->FunctionParamStruct значение FunctionParamStruct
247 Объявляет — FStructOnScope FunctionArgs{ TestFunctionRC->GetFunction() };
248 Цикл — for (TFieldIterator<FProperty> It(TestFunctionRC->GetFunction()); It; ++It)
250   Если (It->HasAnyPropertyFlags(CPF_Parm) && !It->HasAnyPropertyFlags(CPF_ReturnParm))
252     Объявляет — const FProperty* Property = *It;
253     Объявляет — void* const ValueAddress = Property->ContainerPtrToValuePtr<void>(FunctionArgs.GetStructMemory());
254     Объявляет — const FName PropertyName = Property->NamePrivate;
257     Если (PropertyName == InStructName)
259       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
261         Вызывает StructProperty->InitializeValue_InContainer(FunctionArgs.GetStructMemory())
263         Цикл — for (TFieldIterator<FProperty> StructIt(StructProperty->Struct); StructIt; ++StructIt)
265           Объявляет — const FProperty* InnerStructProperty = *StructIt;
266           Объявляет — const FName StructPropertyName = InnerStructProperty->NamePrivate;
267           Объявляет — void* InnerStructValueAddress = InnerStructProperty->ContainerPtrToValuePtr<void>(ValueAddress, 0);
270           Если (StructPropertyName == Int32ValueStructName)
272             Если (const FNumericProperty* StructNumericProperty = CastField<FNumericProperty>(InnerStructProperty))
274               Вызывает StructNumericProperty->CopyCompleteValue(InnerStructValueAddress, &FunctionParamStruct.Int32Value)
279           Иначе
279             Если (StructPropertyName == IntArrayStructName)
281               Если (const FArrayProperty* StructArrayProperty = CastField<FArrayProperty>(InnerStructProperty))
283                 Если (const FNumericProperty* ArrayNumericProperty = CastField<FNumericProperty>(StructArrayProperty->Inner))
285                   Объявляет — FScriptArrayHelper ScriptArrayHelper(StructArrayProperty, StructArrayProperty->ContainerPtrToValuePtr<void>(ValueAddress));
287                   Перебор — for (const int32 IntValue : FunctionParamStruct.IntArray)
289                     Объявляет — const int32 Index = ScriptArrayHelper.AddValue();
290                     Объявляет — void* ArrayElementValuePtr = ScriptArrayHelper.GetRawPtr(Index);
291                     Вызывает ArrayNumericProperty->CopyCompleteValue(ArrayElementValuePtr, &IntValue)
296             Иначе
296               Если (StructPropertyName == IntStringStructName)
298                 Если (const FStrProperty* StructStringProperty = CastField<FStrProperty>(InnerStructProperty))
300                   Вызывает StructStringProperty->SetPropertyValue(InnerStructValueAddress, FunctionParamStruct.IntString)
307     Иначе
307       Если (PropertyName == InTestFactorName)
309         Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
311           Вызывает NumericProperty->CopyCompleteValue(ValueAddress, &TestFactorInt)
318 Объявляет — TArray<uint8> JsonBuffer;
319 Объявляет — FMemoryWriter Writer(JsonBuffer);
322 Объявляет — FJsonStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
323 Вызывает FStructSerializer::Serialize(FunctionArgs.GetStructMemory(), *const_cast<UStruct*>(FunctionArgs.GetStruct()), SerializerBackend)
325 Объявляет — FRCCallReference CallRef;
326 Записывает в CallRef.Object значение RemoteControlInterceptionTestObject.Get()
327 Записывает в CallRef.Function значение TestFunctionRC->GetFunction()
329 Объявляет — FRCCall Call;
330 Записывает в Call.CallRef значение MoveTemp(CallRef)
331 Записывает в Call.TransactionMode значение ERCTransactionMode::AUTOMATIC
332 Записывает в Call.ParamStruct значение FStructOnScope(FunctionArgs.GetStruct(), FunctionArgs.GetStructMemory())
334 Объявляет — const bool bSuccess = IRemoteControlModule::Get().InvokeCall(Call, ERCPayloadType::Json, JsonBuffer);
335 Вызывает Test->TestTrue(TEXT("InvokeCall should return true"), bSuccess)
337 Вызывает Test->TestEqual(TEXT("The property value should be applied after interception"), FunctionParamStruct.Int32Value * TestFactorInt, RemoteControlInterceptionTestObject->FunctionParamStruct.Int32Value)
338 Вызывает Test->TestEqual(TEXT("The property value should be applied after interception"), FunctionParamStruct.IntArray[2] * TestFactorInt, RemoteControlInterceptionTestObject->FunctionParamStruct.IntArray[2])
```

<a id="sym-892851"></a>

## FRemoteControlPresetInterceptionTest::RunTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTest.cpp, строка 359 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRemoteControlPresetInterceptionTest,"Plugins.RemoteControl.Interception",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FRemoteControlPresetInterceptionTest::RunTest(const FString & Parameters)
```

AST · строки 359–371

```
361 Объявляет — FRemoteControlInterceptionTest RemoteControlInterceptionTest(this);
363 Вызывает RemoteControlInterceptionTest.TestCPPApi()
364 Вызывает RemoteControlInterceptionTest.TestCbor()
365 Вызывает RemoteControlInterceptionTest.TestJson()
366 Вызывает RemoteControlInterceptionTest.ResetObjectProperties()
367 Вызывает RemoteControlInterceptionTest.InvokeCall()
368 Вызывает RemoteControlInterceptionTest.TestValueWithSetter_Json()
370 Возвращает true
```

<a id="sym-892852"></a>

## URemoteControlInterceptionTestObject::TestFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTestData.h, строка 47 · function

```
FRemoteControlInterceptionFunctionParamStruct URemoteControlInterceptionTestObject::TestFunction(const FRemoteControlInterceptionFunctionParamStruct & InStruct,int32 InTestFactor)
```

AST · строки 47–68

```
49 Объявляет — FRemoteControlInterceptionFunctionParamStruct Copy = InStruct;
51 Обновляет Copy.Int32Value операцией *= с InTestFactor
53 Перебор — for (int32& IntValue : Copy.IntArray)
55   Обновляет IntValue операцией *= с InTestFactor
58 Объявляет — int32 StringInt = 0;
59 Вызывает LexFromString(StringInt, *Copy.IntString)
61 Обновляет StringInt операцией *= с InTestFactor
63 Записывает в Copy.IntString значение FString::FromInt(StringInt)
65 Записывает в FunctionParamStruct значение Copy
67 Возвращает Copy
```

<a id="sym-892853"></a>

## URemoteControlInterceptionTestObject::SetValueWithSetter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTestData.h, строка 70 · function

```
void URemoteControlInterceptionTestObject::SetValueWithSetter(const FString & InString)
```

Выполняет присваивание ValueWithSetter из InString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в ValueWithSetter значение InString
```

<a id="sym-892854"></a>

## URemoteControlInterceptionTestObject::GetValueWithSetter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlInterceptionTestData.h, строка 75 · function

```
const FString & URemoteControlInterceptionTestObject::GetValueWithSetter() const
```

Границы Ctags · строки 75–78

```
77 Возвращает ValueWithSetter
```

<a id="sym-892855"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTestData.h, строка 52 · function

```
bool operator ==(const FRemoteControlTestStructInner & A,const FRemoteControlTestStructInner & B)
```

Результат определяет оператор == для левого операнда A.Id и правого операнда B.Id.

AST · строки 52–55

```
54 Возвращает A.Id == B.Id
```

<a id="sym-892856"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTestData.h, строка 57 · function

```
uint32 GetTypeHash(const FRemoteControlTestStructInner & Inner)
```

Возвращает результат GetTypeHash с аргументами Inner.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GetTypeHash(Inner.Id)
```

<a id="sym-892857"></a>

## URemoteControlAPITestObject::URemoteControlAPITestObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTestData.h, строка 87 · function

```
URemoteControlAPITestObject::URemoteControlAPITestObject()
```

AST · строки 87–99

```
89 Цикл — for (int8 i = 0; i < 3; i++)
91   Записывает в CStyleIntArray[i] значение i+1
92   Вызывает IntArray.Add(i+1)
93   Вызывает IntSet.Add(i+1)
94   Вызывает IntMap.Add(i, i+1)
97 Вызывает StringColorMap.Add(TEXT("mykey"), FColor{1,2,3,4})
98 Записывает в StaticMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>("StaticMeshComponentStructTest")
```

<a id="sym-892858"></a>

## RemoteControlAPIIntegrationTest::TestIntPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 19 · function

```
void RemoteControlAPIIntegrationTest::TestIntPropertyHandle(FAutomationTestBase & Test)
```

AST · строки 19–118

```
22 Объявляет — const FProperty* Int8ValueProperty = GET_TEST_PROP(Int8Value);
23 Объявляет — const FProperty* Int16ValueProperty = GET_TEST_PROP(Int16Value);
24 Объявляет — const FProperty* Int32ValueProperty = GET_TEST_PROP(Int32Value);
27 Объявляет — const TCHAR* PresetName = TEXT("IntPresetName");
28 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>(GetTransientPackage(), PresetName) };
29 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
32 Объявляет — constexpr int8 DefaultInt8Value = 29;
33 Объявляет — constexpr int16 DefaultInt16Value = 1487;
34 Объявляет — constexpr int32 DefaultInt32Value = 439062;
35 Записывает в TestObject->Int8Value значение DefaultInt8Value
36 Записывает в TestObject->Int16Value значение DefaultInt16Value
37 Записывает в TestObject->Int32Value значение DefaultInt32Value
40 Объявляет — const FName RCInt8ValueLabel = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ Int8ValueProperty->GetName() }).Pin()->GetLabel();
41 Объявляет — const FName RCInt16ValueLabel = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ Int16ValueProperty->GetName() }).Pin()->GetLabel();
42 Объявляет — const FName RCInt32ValueLabel = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ Int32ValueProperty->GetName() }).Pin()->GetLabel();
46 Вызывает IRemoteControlModule::Get().RegisterEmbeddedPreset(Preset.Get())
48 Объявляет — URemoteControlPreset* ResolvedPreset = IRemoteControlModule::Get().ResolvePreset(PresetName);
49 Если (!ResolvedPreset)
51   Вызывает Test.AddError(TEXT("ResolvedPreset not valid"))
52   Завершает вызов без значения
56 Объявляет — const TSharedPtr<FRemoteControlProperty> RCInt8Value = ResolvedPreset->GetExposedEntity<FRemoteControlProperty>(ResolvedPreset->GetExposedEntityId(RCInt8ValueLabel)).Pin();
57 Объявляет — const TSharedPtr<FRemoteControlProperty> RCInt16Value = ResolvedPreset->GetExposedEntity<FRemoteControlProperty>(ResolvedPreset->GetExposedEntityId(RCInt16ValueLabel)).Pin();
58 Объявляет — const TSharedPtr<FRemoteControlProperty> RCInt32Value = ResolvedPreset->GetExposedEntity<FRemoteControlProperty>(ResolvedPreset->GetExposedEntityId(RCInt32ValueLabel)).Pin();
59 Если (!RCInt8Value.IsValid())
61   Вызывает Test.AddError(TEXT("RCInt8Value not valid"))
62   Завершает вызов без значения
64 Если (!RCInt16Value.IsValid())
66   Вызывает Test.AddError(TEXT("RCInt16Value not valid"))
67   Завершает вызов без значения
69 Если (!RCInt32Value.IsValid())
71   Вызывает Test.AddError(TEXT("RCInt32Value not valid"))
72   Завершает вызов без значения
76 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> Int8PropertyHandle = RCInt8Value->GetPropertyHandle();
77 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> Int16PropertyHandle = RCInt16Value->GetPropertyHandle();
78 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> Int32PropertyHandle = RCInt32Value->GetPropertyHandle();
79 Если (!Int8PropertyHandle.IsValid())
81   Вызывает Test.AddError(TEXT("Int8PropertyHandle not valid"))
82   Завершает вызов без значения
84 Если (!Int16PropertyHandle.IsValid())
86   Вызывает Test.AddError(TEXT("Int16PropertyHandle not valid"))
87   Завершает вызов без значения
89 Если (!Int32PropertyHandle.IsValid())
91   Вызывает Test.AddError(TEXT("Int32PropertyHandle not valid"))
92   Завершает вызов без значения
96 Объявляет — int8 GetInt8Value = 0;
97 Объявляет — int16 GetInt16Value = 0;
98 Объявляет — int32 GetInt32Value = 0;
99 Вызывает Int8PropertyHandle->GetValue(GetInt8Value)
100 Вызывает Int16PropertyHandle->GetValue(GetInt16Value)
101 Вызывает Int32PropertyHandle->GetValue(GetInt32Value)
102 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->Int8Value, GetInt8Value)
103 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->Int16Value, GetInt16Value)
104 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->Int32Value, GetInt32Value)
107 Объявляет — constexpr int8 SetInt8Value = 18;
108 Объявляет — constexpr int16 SetInt16Value = -1369;
109 Объявляет — constexpr int32 SetInt32Value = -6870989;
110 Вызывает Int8PropertyHandle->SetValue(SetInt8Value)
111 Вызывает Int16PropertyHandle->SetValue(SetInt16Value)
112 Вызывает Int32PropertyHandle->SetValue(SetInt32Value)
113 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->Int8Value, SetInt8Value)
114 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->Int16Value, SetInt16Value)
115 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->Int32Value, SetInt32Value)
117 Вызывает IRemoteControlModule::Get().UnregisterEmbeddedPreset(PresetName)
```

<a id="sym-892859"></a>

## RemoteControlAPIIntegrationTest::TestCreatePropertyHandleStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 120 · function

```
void RemoteControlAPIIntegrationTest::TestCreatePropertyHandleStruct(FAutomationTestBase & Test)
```

AST · строки 120–214

```
123 Объявляет — const TCHAR* PresetName = TEXT("StructPresetName");
124 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>(GetTransientPackage(), PresetName) };
125 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
128 Объявляет — const FProperty* RemoteControlTestStructOuter = GET_TEST_PROP(RemoteControlTestStructOuter);
129 Объявляет — const FGuid StructOuterPropertyId = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ RemoteControlTestStructOuter->GetName() }).Pin()->GetId();
133 Вызывает IRemoteControlModule::Get().RegisterEmbeddedPreset(Preset.Get())
135 Объявляет — URemoteControlPreset* ResolvedPreset = IRemoteControlModule::Get().ResolvePreset(PresetName);
136 Если (!ResolvedPreset)
138   Вызывает Test.AddError(TEXT("ResolvedPreset not valid"))
139   Завершает вызов без значения
143 Объявляет — const TSharedPtr<FRemoteControlProperty> StructProp = ResolvedPreset->GetExposedEntity<FRemoteControlProperty>(StructOuterPropertyId).Pin();
146 Объявляет — TSharedPtr<IRemoteControlPropertyHandle> StructOuterPropertyHandle = StructProp->GetPropertyHandle();
147 Если (!StructOuterPropertyHandle.IsValid())
149   Вызывает Test.AddError(TEXT("StructOuterPropertyHandle not valid"))
150   Завершает вызов без значения
152 Объявляет — TSharedPtr<IRemoteControlPropertyHandle> RemoteControlTestStructInnerPropertyHandle = StructOuterPropertyHandle->GetChildHandle(3);
153 Если (!RemoteControlTestStructInnerPropertyHandle.IsValid())
155   Вызывает Test.AddError(TEXT("RemoteControlTestStructInnerPropertyHandle not valid"))
156   Завершает вызов без значения
160 Объявляет — int32 NumChildren = StructOuterPropertyHandle->GetNumChildren();
161 Вызывает Test.TestEqual(TEXT("Num children should be equal 4"), NumChildren, 4)
162 Записывает в NumChildren значение RemoteControlTestStructInnerPropertyHandle->GetNumChildren()
163 Вызывает Test.TestEqual(TEXT("Num children should be equal 3"), NumChildren, 3)
168 Объявляет — TSharedPtr<IRemoteControlPropertyHandle> OuterTestInt8ValuePropertyHandle = StructOuterPropertyHandle->GetChildHandle(0);
169 Вызывает Test.TestTrue(TEXT("The PropertyHandle must be valid."), OuterTestInt8ValuePropertyHandle.IsValid())
173 Объявляет — const int8 TestInt8Value = 41;
174 Записывает в TestObject->RemoteControlTestStructOuter.Int8Value значение TestInt8Value
176 Объявляет — int8 ComparedTestInt8Value = 0;
177 Вызывает OuterTestInt8ValuePropertyHandle->GetValue(ComparedTestInt8Value)
178 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->RemoteControlTestStructOuter.Int8Value, ComparedTestInt8Value)
183 Объявляет — const int8 TestInt8Value = -54;
184 Вызывает OuterTestInt8ValuePropertyHandle->SetValue(TestInt8Value)
185 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->RemoteControlTestStructOuter.Int8Value, TestInt8Value)
192 Объявляет — TSharedPtr<IRemoteControlPropertyHandle> InnerTestInt8ValuePropertyHandle = RemoteControlTestStructInnerPropertyHandle->GetChildHandle(0);
193 Вызывает Test.TestTrue(TEXT("The PropertyHandle must be valid."), InnerTestInt8ValuePropertyHandle.IsValid())
197 Объявляет — const int8 TestInt8Value = 51;
198 Записывает в TestObject->RemoteControlTestStructOuter.RemoteControlTestStructInner.Int8Value значение TestInt8Value
200 Объявляет — int8 ComparedTestInt8Value = 0;
201 Вызывает InnerTestInt8ValuePropertyHandle->GetValue(ComparedTestInt8Value)
202 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->RemoteControlTestStructOuter.RemoteControlTestStructInner.Int8Value, ComparedTestInt8Value)
207 Объявляет — const int8 TestInt8Value = -54;
208 Вызывает InnerTestInt8ValuePropertyHandle->SetValue(TestInt8Value)
209 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->RemoteControlTestStructOuter.RemoteControlTestStructInner.Int8Value, TestInt8Value)
213 Вызывает IRemoteControlModule::Get().UnregisterEmbeddedPreset(PresetName)
```

<a id="sym-892860"></a>

## RemoteControlAPIIntegrationTest::TestCreatePropertyHandleArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 216 · function

```
void RemoteControlAPIIntegrationTest::TestCreatePropertyHandleArray(FAutomationTestBase & Test)
```

AST · строки 216–322

```
219 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
220 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
222 Объявляет — const FProperty* CStyleIntArray = GET_TEST_PROP(CStyleIntArray);
223 Объявляет — const FProperty* IntArray = GET_TEST_PROP(IntArray);
224 Объявляет — const FProperty* StructOuterArray = GET_TEST_PROP(StructOuterArray);
227 Объявляет — const TSharedPtr<FRemoteControlProperty> CStyleIntArrayProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ CStyleIntArray->GetName() }).Pin();
228 Объявляет — const TSharedPtr<FRemoteControlProperty> IntArrayProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ IntArray->GetName() }).Pin();
229 Объявляет — const TSharedPtr<FRemoteControlProperty> StructOuterArrayProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ StructOuterArray->GetName() }).Pin();
230 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), CStyleIntArrayProp.Get())
231 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), IntArrayProp.Get())
232 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), StructOuterArrayProp.Get())
236 Объявляет — const int32 CStyleIntArrayValue_0 = 174073;
237 Записывает в TestObject->CStyleIntArray[0] значение CStyleIntArrayValue_0
240 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> CStyleIntArrayPropertyHandle = CStyleIntArrayProp->GetPropertyHandle();
241 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), CStyleIntArrayPropertyHandle.Get())
243 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleArray> CStyleIntArrayPropertyHandleArray = CStyleIntArrayPropertyHandle->AsArray();
244 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), CStyleIntArrayPropertyHandleArray.Get())
246 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> CStyleIntArrayPropertyHandle_0 = CStyleIntArrayPropertyHandleArray->GetElement(0);
247 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), CStyleIntArrayPropertyHandle_0.Get())
250 Объявляет — int32 CStyleIntArrayValueTestGet_0 = 0;
251 Вызывает CStyleIntArrayPropertyHandle_0->GetValue(CStyleIntArrayValueTestGet_0)
252 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->CStyleIntArray[0], CStyleIntArrayValueTestGet_0)
255 Объявляет — const int32 CStyleIntArrayValueTestSet_0 = -98747;
256 Вызывает CStyleIntArrayPropertyHandle_0->SetValue(CStyleIntArrayValueTestSet_0)
257 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->CStyleIntArray[0], CStyleIntArrayValueTestSet_0)
262 Объявляет — const int32 IntArrayValue_0 = 74073;
263 Вызывает TestObject->IntArray.Add(IntArrayValue_0)
266 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> IntArrayPropertyHandle = IntArrayProp->GetPropertyHandle();
267 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), IntArrayPropertyHandle.Get())
269 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleArray> IntArrayPropertyHandleArray = IntArrayPropertyHandle->AsArray();
270 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), IntArrayPropertyHandleArray.Get())
272 Объявляет — const int32 NumElements = IntArrayPropertyHandleArray->GetNumElements();
273 Вызывает Test.TestEqual(TEXT("Num elements should be the same"), NumElements, TestObject->IntArray.Num())
275 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> IntArrayPropertyHandle_0 = IntArrayPropertyHandleArray->GetElement(TestObject->IntArray.Num() - 1);
276 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), IntArrayPropertyHandle_0.Get())
279 Объявляет — int32 IntArrayValueTestGet_0 = 0;
280 Вызывает IntArrayPropertyHandle_0->GetValue(IntArrayValueTestGet_0)
281 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->IntArray[TestObject->IntArray.Num() - 1], IntArrayValueTestGet_0)
284 Объявляет — const int32 IntArrayValueTestSet_0 = -98747;
285 Вызывает IntArrayPropertyHandle_0->SetValue(IntArrayValueTestSet_0)
286 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->IntArray[TestObject->IntArray.Num() - 1], IntArrayValueTestSet_0)
291 Объявляет — int32 Int32Value = 74073;
292 Объявляет — FRemoteControlTestStructOuter StructOuter;
293 Записывает в StructOuter.Int32Value значение Int32Value
294 Вызывает TestObject->StructOuterArray.Add(StructOuter)
297 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructOuterArrayPropertyHandle = StructOuterArrayProp->GetPropertyHandle();
298 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), StructOuterArrayPropertyHandle.Get())
300 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleArray> StructOuterArrayPropertyHandleArray = StructOuterArrayPropertyHandle->AsArray();
301 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), StructOuterArrayPropertyHandleArray.Get())
303 Объявляет — const int32 NumElements = StructOuterArrayPropertyHandleArray->GetNumElements();
304 Вызывает Test.TestEqual(TEXT("Num elements should be the same"), NumElements, TestObject->StructOuterArray.Num())
306 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructOuterPropertyHandle_0 = StructOuterArrayPropertyHandleArray->GetElement(TestObject->StructOuterArray.Num() - 1);
307 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), StructOuterPropertyHandle_0.Get())
309 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> Int32PropertyHandle = StructOuterPropertyHandle_0->GetChildHandle(2);
310 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), Int32PropertyHandle.Get())
313 Объявляет — int32 GetInt32Value = 0;
314 Вызывает Int32PropertyHandle->GetValue(GetInt32Value)
315 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->StructOuterArray[TestObject->StructOuterArray.Num() - 1].Int32Value, GetInt32Value)
318 Объявляет — const int32 SetInt32Value = -98747;
319 Вызывает Int32PropertyHandle->SetValue(SetInt32Value)
320 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->StructOuterArray[TestObject->StructOuterArray.Num() - 1].Int32Value, SetInt32Value)
```

<a id="sym-892861"></a>

## RemoteControlAPIIntegrationTest::TestCreatePropertyHandleSet

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 324 · function

```
void RemoteControlAPIIntegrationTest::TestCreatePropertyHandleSet(FAutomationTestBase & Test)
```

AST · строки 324–360

```
327 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
328 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
331 Объявляет — int32 TestIntSetValueAndIndex = 1234;
332 Вызывает TestObject->IntSet.Add(TestIntSetValueAndIndex)
334 Объявляет — const FProperty* IntSetProperty = GET_TEST_PROP(IntSet);
337 Объявляет — const TSharedPtr<FRemoteControlProperty> RCIntSetProperty = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ IntSetProperty->GetName() }).Pin();
338 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCIntSetProperty.Get())
341 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> SetPropertyHandle = RCIntSetProperty->GetPropertyHandle();
342 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), SetPropertyHandle.Get())
344 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleSet> SetPropertyHandleAsSet = SetPropertyHandle->AsSet();
345 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), SetPropertyHandleAsSet.Get())
347 Объявляет — const int32 NumElements = SetPropertyHandleAsSet->GetNumElements();
348 Вызывает Test.TestEqual(TEXT("Num set value should be the same"), TestObject->IntSet.Num(), NumElements)
350 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> FoundPropertyHandleFromSet = SetPropertyHandleAsSet->FindElement(&TestIntSetValueAndIndex);
351 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), FoundPropertyHandleFromSet.Get())
353 Объявляет — int32 GetIntSetValueAndIndex = 0;
354 Вызывает FoundPropertyHandleFromSet->GetValue(GetIntSetValueAndIndex)
355 Вызывает Test.TestEqual(TEXT("Api value should be the same as a object set value"), TestIntSetValueAndIndex, GetIntSetValueAndIndex)
357 Объявляет — const int32 SetIntSetValueAndIndex = -1234567;
358 Вызывает FoundPropertyHandleFromSet->SetValue(SetIntSetValueAndIndex)
359 Вызывает Test.TestEqual(TEXT("Api value should be the same as a object set value"), SetIntSetValueAndIndex, *TestObject->IntSet.FindByHash(GetTypeHash(SetIntSetValueAndIndex), SetIntSetValueAndIndex))
```

<a id="sym-892862"></a>

## RemoteControlAPIIntegrationTest::TestCreatePropertyHandleMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 362 · function

```
void RemoteControlAPIIntegrationTest::TestCreatePropertyHandleMap(FAutomationTestBase & Test)
```

AST · строки 362–398

```
365 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
366 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
369 Объявляет — const int32 TestIntMapValueAndIndex = 1234;
370 Вызывает TestObject->IntMap.Add(TestIntMapValueAndIndex, TestIntMapValueAndIndex)
372 Объявляет — const FProperty* IntMapProperty = GET_TEST_PROP(IntMap);
375 Объявляет — const TSharedPtr<FRemoteControlProperty> RCIntMapProperty = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ IntMapProperty->GetName() }).Pin();
376 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCIntMapProperty.Get())
379 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> MapPropertyHandle = RCIntMapProperty->GetPropertyHandle();
380 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), MapPropertyHandle.Get())
382 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleMap> MapPropertyHandleAsMap = MapPropertyHandle->AsMap();
383 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), MapPropertyHandleAsMap.Get())
385 Объявляет — const int32 NumElements = MapPropertyHandleAsMap->GetNumElements();
386 Вызывает Test.TestEqual(TEXT("Num set value should be the same"), TestObject->IntMap.Num(), NumElements)
388 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> FoundPropertyHandleFromMap = MapPropertyHandleAsMap->Find(&TestIntMapValueAndIndex);
389 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), FoundPropertyHandleFromMap.Get())
391 Объявляет — int32 GetIntMapValueAndIndex = 0;
392 Вызывает FoundPropertyHandleFromMap->GetValue(GetIntMapValueAndIndex)
393 Вызывает Test.TestEqual(TEXT("Api value should be the same as a object set value"), TestIntMapValueAndIndex, GetIntMapValueAndIndex)
395 Объявляет — const int32 SetIntMapValueAndIndex = -1234567;
396 Вызывает FoundPropertyHandleFromMap->SetValue(SetIntMapValueAndIndex)
397 Вызывает Test.TestEqual(TEXT("Api value should be the same as a object set value"), SetIntMapValueAndIndex, *TestObject->IntMap.Find(TestIntMapValueAndIndex))
```

<a id="sym-892863"></a>

## RemoteControlAPIIntegrationTest::TestStringProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 400 · function

```
void RemoteControlAPIIntegrationTest::TestStringProperty(FAutomationTestBase & Test)
```

AST · строки 400–430

```
403 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
404 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
406 Объявляет — const FProperty* StringProperty = GET_TEST_PROP(StringValue);
408 Объявляет — const TSharedPtr<FRemoteControlProperty> RCStringProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ StringProperty->GetName() }).Pin();
409 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCStringProp.Get())
412 Объявляет — const FString StringPropertyTestValue = TEXT("StringPropertyTestValue");
413 Объявляет — const TCHAR* CharArrayValue = TEXT("CharArrayValue");
414 Объявляет — const FString StringPropertyDefaultValue = TEXT("StringPropertyDefaultValue");
415 Записывает в TestObject->StringValue значение StringPropertyDefaultValue
418 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StringHandle = RCStringProp->GetPropertyHandle();
419 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), StringHandle.Get())
421 Объявляет — FString StringValueFromAPI = TEXT("");
422 Вызывает StringHandle->GetValue(StringValueFromAPI)
423 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), StringValueFromAPI, TestObject->StringValue)
425 Вызывает StringHandle->SetValue(StringPropertyTestValue)
426 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), StringPropertyTestValue, TestObject->StringValue)
428 Вызывает StringHandle->SetValue(CharArrayValue)
429 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), FString(CharArrayValue), TestObject->StringValue)
```

<a id="sym-892864"></a>

## RemoteControlAPIIntegrationTest::TestNameProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 432 · function

```
void RemoteControlAPIIntegrationTest::TestNameProperty(FAutomationTestBase & Test)
```

AST · строки 432–462

```
435 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
436 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
438 Объявляет — const FProperty* NameProperty = GET_TEST_PROP(NameValue);
440 Объявляет — const TSharedPtr<FRemoteControlProperty> RCNameProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ NameProperty->GetName() }).Pin();
441 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCNameProp.Get())
444 Объявляет — const FName NamePropertyTestValue = TEXT("NamePropertyTestValue");
445 Объявляет — const FName NamePropertyDefaultValue = TEXT("NamePropertyDefaultValue");
446 Объявляет — const TCHAR* CharArrayValue = TEXT("CharArrayValue");
447 Записывает в TestObject->NameValue значение NamePropertyDefaultValue
450 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> NameHandle = RCNameProp->GetPropertyHandle();
451 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), NameHandle.Get())
453 Объявляет — FName NameValueFromAPI = TEXT("");
454 Вызывает NameHandle->GetValue(NameValueFromAPI)
455 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), NameValueFromAPI, TestObject->NameValue)
457 Вызывает NameHandle->SetValue(NamePropertyTestValue)
458 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), NamePropertyTestValue, TestObject->NameValue)
460 Вызывает NameHandle->SetValue(CharArrayValue)
461 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), FName(CharArrayValue), TestObject->NameValue)
```

<a id="sym-892865"></a>

## RemoteControlAPIIntegrationTest::TestFloatProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 464 · function

```
void RemoteControlAPIIntegrationTest::TestFloatProperty(FAutomationTestBase & Test)
```

AST · строки 464–490

```
467 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
468 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
470 Объявляет — const FProperty* FloatProperty = GET_TEST_PROP(FloatValue);
472 Объявляет — const TSharedPtr<FRemoteControlProperty> RCFloatProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ FloatProperty->GetName() }).Pin();
473 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCFloatProp.Get())
476 Объявляет — const float FloatPropertyTestValue = 14.f;
477 Объявляет — const float FloatPropertyDefaultValue = -1.f;
478 Записывает в TestObject->FloatValue значение FloatPropertyDefaultValue
481 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> FloatHandle = RCFloatProp->GetPropertyHandle();
482 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), FloatHandle.Get())
484 Объявляет — float FloatValueFromAPI = 0.f;
485 Вызывает FloatHandle->GetValue(FloatValueFromAPI)
486 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), FloatValueFromAPI, TestObject->FloatValue)
488 Вызывает FloatHandle->SetValue(FloatPropertyTestValue)
489 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), FloatPropertyTestValue, TestObject->FloatValue)
```

<a id="sym-892866"></a>

## RemoteControlAPIIntegrationTest::TestDoubleProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 492 · function

```
void RemoteControlAPIIntegrationTest::TestDoubleProperty(FAutomationTestBase & Test)
```

AST · строки 492–518

```
495 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
496 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
498 Объявляет — const FProperty* DoubleProperty = GET_TEST_PROP(DoubleValue);
500 Объявляет — const TSharedPtr<FRemoteControlProperty> RCDoubleProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ DoubleProperty->GetName() }).Pin();
501 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCDoubleProp.Get())
504 Объявляет — const double DoublePropertyTestValue = 151.14;
505 Объявляет — const double DoublePropertyDefaultValue = -3.0;
506 Записывает в TestObject->DoubleValue значение DoublePropertyDefaultValue
509 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> DoubleHandle = RCDoubleProp->GetPropertyHandle();
510 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), DoubleHandle.Get())
512 Объявляет — double DoubleValueFromAPI = 0.0;
513 Вызывает DoubleHandle->GetValue(DoubleValueFromAPI)
514 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), DoubleValueFromAPI, TestObject->DoubleValue)
516 Вызывает DoubleHandle->SetValue(DoublePropertyTestValue)
517 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), DoublePropertyTestValue, TestObject->DoubleValue)
```

<a id="sym-892867"></a>

## RemoteControlAPIIntegrationTest::TestBoolProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 520 · function

```
void RemoteControlAPIIntegrationTest::TestBoolProperty(FAutomationTestBase & Test)
```

AST · строки 520–547

```
523 Объявляет — const FName PresetName = TEXT("BoolPresetName");
524 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>(GetTransientPackage(), PresetName) };
525 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
527 Объявляет — const FProperty* BoolProperty = GET_TEST_PROP(bValue);
529 Объявляет — const TSharedPtr<FRemoteControlProperty> RCBoolProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ BoolProperty->GetName() }).Pin();
530 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCBoolProp.Get())
533 Объявляет — const bool BoolPropertyTestValue = false;
534 Объявляет — const bool BoolPropertyDefaultValue = true;
535 Записывает в TestObject->bValue значение BoolPropertyDefaultValue
538 Объявляет — TSharedPtr<IRemoteControlPropertyHandle> BoolHandle = RCBoolProp->GetPropertyHandle();
539 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), BoolHandle.Get())
541 Объявляет — bool bValueFromAPI = false;
542 Вызывает BoolHandle->GetValue(bValueFromAPI)
543 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), bValueFromAPI, TestObject->bValue)
545 Вызывает BoolHandle->SetValue(BoolPropertyTestValue)
546 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), BoolPropertyTestValue, TestObject->bValue)
```

<a id="sym-892868"></a>

## RemoteControlAPIIntegrationTest::TestByteProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 549 · function

```
void RemoteControlAPIIntegrationTest::TestByteProperty(FAutomationTestBase & Test)
```

AST · строки 549–608

```
552 Объявляет — const FName PresetName = TEXT("BytePresetName");
553 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>(GetTransientPackage(), PresetName) };
554 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
556 Объявляет — const FProperty* ByteProperty = GET_TEST_PROP(ByteValue);
557 Объявляет — const FProperty* EnumByteProperty = GET_TEST_PROP(RemoteControlEnumByteValue);
558 Объявляет — const FProperty* EnumProperty = GET_TEST_PROP(RemoteControlEnumValue);
560 Объявляет — const TSharedPtr<FRemoteControlProperty> RCByteProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ ByteProperty->GetName() }).Pin();
561 Объявляет — const TSharedPtr<FRemoteControlProperty> RCEnumByteProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ EnumByteProperty->GetName() }).Pin();
562 Объявляет — const TSharedPtr<FRemoteControlProperty> RCEnumProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ EnumProperty->GetName() }).Pin();
563 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCByteProp.Get())
564 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCEnumByteProp.Get())
565 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCEnumProp.Get())
568 Объявляет — const uint8 BytePropertyTestValue = 134;
569 Объявляет — const uint8 BytePropertyDefaultValue = 0;
570 Записывает в TestObject->ByteValue значение BytePropertyDefaultValue
573 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> ByteHandle = RCByteProp->GetPropertyHandle();
574 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> EnumByteHandle = RCEnumByteProp->GetPropertyHandle();
575 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> EnumHandle = RCEnumProp->GetPropertyHandle();
576 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), ByteHandle.Get())
577 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), EnumByteHandle.Get())
578 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), EnumHandle.Get())
580 Объявляет — uint8 ByteValueFromAPI = 0;
581 Вызывает ByteHandle->GetValue(ByteValueFromAPI)
582 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), ByteValueFromAPI, TestObject->ByteValue)
584 Вызывает ByteHandle->SetValue(BytePropertyTestValue)
585 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), BytePropertyTestValue, TestObject->ByteValue)
587 Объявляет — ERemoteControlEnum::Type EnumBytePropertyTestValue = ERemoteControlEnum::E_Three;
588 Объявляет — ERemoteControlEnum::Type EnumBytePropertyDefaultValue = ERemoteControlEnum::E_Two;
589 Записывает в TestObject->RemoteControlEnumByteValue значение EnumBytePropertyDefaultValue
591 Объявляет — uint8 EnumByteValueFromAPI = 0;
592 Вызывает EnumByteHandle->GetValue(EnumByteValueFromAPI)
593 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), static_cast<ERemoteControlEnum::Type>(EnumByteValueFromAPI), TestObject->RemoteControlEnumByteValue)
595 Вызывает EnumByteHandle->SetValue(static_cast<uint8>(EnumBytePropertyTestValue))
596 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), EnumBytePropertyTestValue, TestObject->RemoteControlEnumByteValue)
598 Объявляет — const ERemoteControlEnumClass EnumPropertyTestValue = ERemoteControlEnumClass::E_Three;
599 Объявляет — const ERemoteControlEnumClass EnumPropertyDefaultValue = ERemoteControlEnumClass::E_Two;
600 Записывает в TestObject->RemoteControlEnumValue значение EnumPropertyDefaultValue
602 Объявляет — uint8 EnumValueFromAPI = 0;
603 Вызывает EnumHandle->GetValue(EnumValueFromAPI)
604 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), static_cast<ERemoteControlEnumClass>(EnumValueFromAPI), TestObject->RemoteControlEnumValue)
606 Вызывает EnumHandle->SetValue(static_cast<uint8>(EnumPropertyTestValue))
607 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), EnumPropertyTestValue, TestObject->RemoteControlEnumValue)
```

<a id="sym-892869"></a>

## RemoteControlAPIIntegrationTest::TestTextProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 610 · function

```
void RemoteControlAPIIntegrationTest::TestTextProperty(FAutomationTestBase & Test)
```

AST · строки 610–644

```
613 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
614 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
616 Объявляет — const FProperty* TextProperty = GET_TEST_PROP(TextValue);
618 Объявляет — const TSharedPtr<FRemoteControlProperty> RCTextProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ TextProperty->GetName() }).Pin();
619 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCTextProp.Get())
622 Объявляет — const FText TextPropertyTestValue = FText::FromString(TEXT("TextPropertyTestValue"));
623 Объявляет — const TCHAR* CharArrayValue = TEXT("CharArrayValue");
624 Объявляет — const FString StringValue = TEXT("StringValue");
625 Объявляет — const FText TextPropertyDefaultValue = FText::FromString(TEXT("TextPropertyDefaultValue"));
626 Записывает в TestObject->TextValue значение TextPropertyDefaultValue
629 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> TextHandle = RCTextProp->GetPropertyHandle();
630 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), TextHandle.Get())
632 Объявляет — FText TextValueFromAPI;
633 Вызывает TextHandle->GetValue(TextValueFromAPI)
634 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), TextValueFromAPI.EqualTo(TestObject->TextValue))
636 Вызывает TextHandle->SetValue(TextPropertyTestValue)
637 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), TextPropertyTestValue.EqualTo(TestObject->TextValue))
639 Вызывает TextHandle->SetValue(CharArrayValue)
640 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), FText::FromString(CharArrayValue).EqualTo(TestObject->TextValue))
642 Вызывает TextHandle->SetValue(StringValue)
643 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), FText::FromString(StringValue).EqualTo(TestObject->TextValue))
```

<a id="sym-892870"></a>

## RemoteControlAPIIntegrationTest::TestVectorProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 646 · function

```
void RemoteControlAPIIntegrationTest::TestVectorProperty(FAutomationTestBase & Test)
```

AST · строки 646–672

```
649 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
650 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
652 Объявляет — const FProperty* VectorProperty = GET_TEST_PROP(VectorValue);
654 Объявляет — TSharedPtr<FRemoteControlProperty> RCVectorProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ VectorProperty->GetName() }).Pin();
655 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCVectorProp.Get())
658 Объявляет — const FVector VectorPropertyTestValue(-1, -2, -3);
659 Объявляет — const FVector VectorPropertyDefaultValue(4, 5, 6);
660 Записывает в TestObject->VectorValue значение VectorPropertyDefaultValue
663 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> VectorHandle = RCVectorProp->GetPropertyHandle();
664 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), VectorHandle.Get())
666 Объявляет — FVector VectorValueFromAPI;
667 Вызывает VectorHandle->GetValue(VectorValueFromAPI)
668 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), VectorValueFromAPI.Equals(TestObject->VectorValue))
670 Вызывает VectorHandle->SetValue(VectorPropertyTestValue)
671 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), VectorPropertyTestValue.Equals(TestObject->VectorValue))
```

<a id="sym-892871"></a>

## RemoteControlAPIIntegrationTest::TestRotatorProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 674 · function

```
void RemoteControlAPIIntegrationTest::TestRotatorProperty(FAutomationTestBase & Test)
```

AST · строки 674–700

```
677 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
678 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
680 Объявляет — const FProperty* RotatorProperty = GET_TEST_PROP(RotatorValue);
682 Объявляет — const TSharedPtr<FRemoteControlProperty> RCRotatorProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ RotatorProperty->GetName() }).Pin();
683 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCRotatorProp.Get())
686 Объявляет — const FRotator RotatorPropertyTestValue(-1, -2, -3);
687 Объявляет — const FRotator RotatorPropertyDefaultValue(4, 5, 6);
688 Записывает в TestObject->RotatorValue значение RotatorPropertyDefaultValue
691 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> RotatorHandle = RCRotatorProp->GetPropertyHandle();
692 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RotatorHandle.Get())
694 Объявляет — FRotator RotatorValueFromAPI;
695 Вызывает RotatorHandle->GetValue(RotatorValueFromAPI)
696 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), RotatorValueFromAPI.Equals(TestObject->RotatorValue))
698 Вызывает RotatorHandle->SetValue(RotatorPropertyTestValue)
699 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), RotatorPropertyTestValue.Equals(TestObject->RotatorValue))
```

<a id="sym-892872"></a>

## RemoteControlAPIIntegrationTest::TestColorProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 702 · function

```
void RemoteControlAPIIntegrationTest::TestColorProperty(FAutomationTestBase & Test)
```

AST · строки 702–728

```
705 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
706 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
708 Объявляет — const FProperty* ColorProperty = GET_TEST_PROP(ColorValue);
710 Объявляет — const TSharedPtr<FRemoteControlProperty> RCColorProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ ColorProperty->GetName() }).Pin();
711 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCColorProp.Get())
714 Объявляет — const FColor ColorPropertyTestValue(8, 140, 20);
715 Объявляет — const FColor ColorPropertyDefaultValue(4, 5, 6);
716 Записывает в TestObject->ColorValue значение ColorPropertyDefaultValue
719 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> ColorHandle = RCColorProp->GetPropertyHandle();
720 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), ColorHandle.Get())
722 Объявляет — FColor ColorValueFromAPI;
723 Вызывает ColorHandle->GetValue(ColorValueFromAPI)
724 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), ColorValueFromAPI == TestObject->ColorValue)
726 Вызывает ColorHandle->SetValue(ColorPropertyTestValue)
727 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), ColorPropertyTestValue == TestObject->ColorValue)
```

<a id="sym-892873"></a>

## RemoteControlAPIIntegrationTest::TestLinearColorProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 730 · function

```
void RemoteControlAPIIntegrationTest::TestLinearColorProperty(FAutomationTestBase & Test)
```

AST · строки 730–756

```
733 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
734 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
736 Объявляет — const FProperty* LinearColorProperty = GET_TEST_PROP(LinearColorValue);
738 Объявляет — const TSharedPtr<FRemoteControlProperty> RCLinearColorProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ LinearColorProperty->GetName() }).Pin();
739 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCLinearColorProp.Get())
742 Объявляет — const FLinearColor LinearColorPropertyTestValue(0.84f, 0.12f, 0.2f);
743 Объявляет — const FLinearColor LinearColorPropertyDefaultValue(0.42f, 0.5f, 0.6f);
744 Записывает в TestObject->LinearColorValue значение LinearColorPropertyDefaultValue
747 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> LinearColorHandle = RCLinearColorProp->GetPropertyHandle();
748 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), LinearColorHandle.Get())
750 Объявляет — FLinearColor LinearColorValueFromAPI;
751 Вызывает LinearColorHandle->GetValue(LinearColorValueFromAPI)
752 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), LinearColorValueFromAPI == TestObject->LinearColorValue)
754 Вызывает LinearColorHandle->SetValue(LinearColorPropertyTestValue)
755 Вызывает Test.TestTrue(TEXT("Value in UObject should be the same as a value from Property Handle."), LinearColorPropertyTestValue == TestObject->LinearColorValue)
```

<a id="sym-892874"></a>

## RemoteControlAPIIntegrationTest::TestComplexPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 758 · function

```
void RemoteControlAPIIntegrationTest::TestComplexPath(FAutomationTestBase & Test)
```

AST · строки 758–870

```
761 Объявляет — const TCHAR* PresetName = TEXT("TestComplexPath");
762 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>(GetTransientPackage(), PresetName) };
763 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
766 Объявляет — constexpr int32 Int32ValueTest = 14923;
767 Объявляет — constexpr int32 StructOuterMapIndex = 468;
769 Объявляет — FRemoteControlTestStructInner RemoteControlTestStructInner;
770 Записывает в RemoteControlTestStructInner.InnerSimple.Int32Value значение Int32ValueTest
772 Объявляет — FRemoteControlTestStructOuter RemoteControlTestStructOuter;
773 Вызывает RemoteControlTestStructOuter.StructInnerSet.Add(RemoteControlTestStructInner)
775 Вызывает TestObject->StructOuterMap.Add(StructOuterMapIndex, RemoteControlTestStructOuter)
778 Объявляет — const FProperty* StructOuterMapProp = GET_TEST_PROP(StructOuterMap);
779 Объявляет — const FGuid StructOuterMapPropId = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ StructOuterMapProp->GetName() }).Pin()->GetId();
784 Вызывает IRemoteControlModule::Get().RegisterEmbeddedPreset(Preset.Get())
785 Объявляет — URemoteControlPreset* ResolvedPreset = IRemoteControlModule::Get().ResolvePreset(PresetName);
786 Если (!ResolvedPreset)
788   Вызывает Test.AddError(TEXT("ResolvedPreset not valid"))
789   Завершает вызов без значения
793 Объявляет — const TSharedPtr<FRemoteControlProperty> StructOuterMapProperty = ResolvedPreset->GetExposedEntity<FRemoteControlProperty>(StructOuterMapPropId).Pin();
794 Если (!StructOuterMapProperty.IsValid())
796   Вызывает Test.AddError(TEXT("StructOuterMapProperty not valid"))
797   Завершает вызов без значения
800 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructOuterMapPropertyHandle = StructOuterMapProperty->GetPropertyHandle();
801 Если (!StructOuterMapPropertyHandle.IsValid())
803   Вызывает Test.AddError(TEXT("StructOuterMapPropertyHandle not valid"))
804   Завершает вызов без значения
807 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleMap> StructOuterMapPropertyHandleAsMap = StructOuterMapPropertyHandle->AsMap();
808 Если (!StructOuterMapPropertyHandleAsMap.IsValid())
810   Вызывает Test.AddError(TEXT("StructOuterMapPropertyHandleAsMap not valid"))
811   Завершает вызов без значения
814 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructOuterPropertyHandle = StructOuterMapPropertyHandleAsMap->Find(&StructOuterMapIndex);
815 Если (!StructOuterPropertyHandle.IsValid())
817   Вызывает Test.AddError(TEXT("StructOuterPropertyHandle not valid"))
818   Завершает вызов без значения
821 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructInnerSetPropertyHandle = StructOuterPropertyHandle->GetChildHandle(1);
822 Если (!StructInnerSetPropertyHandle.IsValid())
824   Вызывает Test.AddError(TEXT("StructInnerSetPropertyHandle not valid"))
825   Завершает вызов без значения
828 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleSet> StructInnerSetPropertyHandleAsSet = StructInnerSetPropertyHandle->AsSet();
829 Если (!StructInnerSetPropertyHandleAsSet.IsValid())
831   Вызывает Test.AddError(TEXT("StructInnerSetPropertyHandleAsSet not valid"))
832   Завершает вызов без значения
835 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructInnerPropertyHandle = StructInnerSetPropertyHandleAsSet->FindElement(&RemoteControlTestStructInner);
836 Если (!StructInnerPropertyHandle.IsValid())
838   Вызывает Test.AddError(TEXT("StructInnerropertyHandle not valid"))
839   Завершает вызов без значения
842 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructInnerSimpleHandle = StructInnerPropertyHandle->GetChildHandle(1);
843 Если (!StructInnerSimpleHandle.IsValid())
845   Вызывает Test.AddError(TEXT("StructInnerSimpleHandle not valid"))
846   Завершает вызов без значения
849 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> Int32ValueHandle = StructInnerSimpleHandle->GetChildHandle(0);
850 Если (!Int32ValueHandle.IsValid())
852   Вызывает Test.AddError(TEXT("Int32ValueHandle not valid"))
853   Завершает вызов без значения
856 Объявляет — int32 GetInt32Value = 0;
857 Вызывает Int32ValueHandle->GetValue(GetInt32Value)
858 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), RemoteControlTestStructInner.InnerSimple.Int32Value, GetInt32Value)
860 Объявляет — int32 SetInt32Value = 0;
861 Вызывает Int32ValueHandle->SetValue(SetInt32Value)
862 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject ->StructOuterMap.Find(StructOuterMapIndex) ->StructInnerSet.FindByHash(GetTypeHash(RemoteControlTestStructInner), RemoteControlTestStructInner) ->InnerSimple.Int32Value, SetInt32Value)
869 Вызывает IRemoteControlModule::Get().UnregisterEmbeddedPreset(PresetName)
```

<a id="sym-892875"></a>

## RemoteControlAPIIntegrationTest::TestGetPropertyHandleByFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 872 · function

```
void RemoteControlAPIIntegrationTest::TestGetPropertyHandleByFieldPath(FAutomationTestBase & Test)
```

AST · строки 872–988

```
875 Объявляет — const TCHAR* PresetName = TEXT("TestComplexPath");
877 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>(GetTransientPackage(), PresetName) };
878 Вызывает check(Preset)
880 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
881 Вызывает check(TestObject)
883 Вызывает IRemoteControlModule::Get().RegisterEmbeddedPreset(Preset.Get())
886 Объявляет — constexpr int32 Int32ValueTest = 14923;
888 Объявляет — FRemoteControlTestStructInner RemoteControlTestStructInner;
889 Записывает в RemoteControlTestStructInner.InnerSimple.Int32Value значение Int32ValueTest
891 Объявляет — FRemoteControlTestStructOuter RemoteControlTestStructOuter;
892 Вызывает RemoteControlTestStructOuter.StructInnerSet.Add(RemoteControlTestStructInner)
894 Вызывает TestObject->StructOuterMap.Add(1, RemoteControlTestStructOuter)
895 Вызывает TestObject->StructOuterMap.Add(2, RemoteControlTestStructOuter)
898 Объявляет — const FProperty* StructOuterMapProp = GET_TEST_PROP(StructOuterMap);
899 Объявляет — const FProperty* ArrayOfVectorsProp = GET_TEST_PROP(ArrayOfVectors);
900 Объявляет — const FProperty* IntMapProp = GET_TEST_PROP(IntMap);
901 Объявляет — const FGuid StructOuterMapPropId = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ StructOuterMapProp->GetName() }).Pin()->GetId();
902 Объявляет — const FName ArrayOfVectorsPropLabel = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ ArrayOfVectorsProp->GetName() }).Pin()->GetLabel();
903 Объявляет — const FName IntMapLabel = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ IntMapProp->GetName() }).Pin()->GetLabel();
905 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructOuterMapPropertyHandle = IRemoteControlPropertyHandle::GetPropertyHandle(PresetName, StructOuterMapPropId);
906 Если (!Test.TestValid(TEXT("Property handle is valid"), StructOuterMapPropertyHandle))
908   Завершает вызов без значения
911 Вызывает Test.TestFalse(TEXT("Child property handle should nullptr if the path same as a parent path"), StructOuterMapPropertyHandle->GetChildHandleByFieldPath(TEXT("StructOuterMap")).IsValid())
912 Вызывает Test.TestFalse(TEXT("Child property handle should nullptr if the field path is wrong"), StructOuterMapPropertyHandle->GetChildHandleByFieldPath(TEXT("StructOuterMap_Wrong_Path")).IsValid())
914 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleMap> StructOuterMapPropertyHandleAsMap = StructOuterMapPropertyHandle->AsMap();
915 Если (!Test.TestValid(TEXT("StructOuterMapPropertyHandleAsMap is valid"), StructOuterMapPropertyHandleAsMap))
917   Завершает вызов без значения
920 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> StructOuterPropertyHandle_0 = StructOuterMapPropertyHandle->GetChildHandleByFieldPath(TEXT("StructOuterMap[1]"));
921 Вызывает Test.TestValid(TEXT("Property handle is valid"), StructOuterPropertyHandle_0)
922 Вызывает Test.TestNotNull(TEXT("Property handle should be valid"), CastField<FMapProperty>(StructOuterPropertyHandle_0->GetParentProperty()))
923 Вызывает Test.TestTrue(TEXT("Index should be 1"), StructOuterPropertyHandle_0->GetIndexInArray() == 1)
925 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> IntPropertyHandle = StructOuterMapPropertyHandle->GetChildHandleByFieldPath(TEXT("StructOuterMap[1].StructInnerSet[0].InnerSimple.Int32Value"));
926 Вызывает Test.TestValid(TEXT("Property handle is valid"), IntPropertyHandle)
929 Объявляет — int32 GetInt32Value = 0;
930 Вызывает IntPropertyHandle->GetValue(GetInt32Value)
931 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), RemoteControlTestStructInner.InnerSimple.Int32Value, GetInt32Value)
936 Объявляет — const FVector TestVector_0(1.f, 2.f, 3.f);
937 Объявляет — const FVector TestVector_1(1.f, 2.f, 3.f);
938 Вызывает TestObject->ArrayOfVectors.Add(TestVector_0)
939 Вызывает TestObject->ArrayOfVectors.Add(TestVector_1)
940 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> ArrayOfVectorsPropertyHandle = IRemoteControlPropertyHandle::GetPropertyHandle(PresetName, ArrayOfVectorsPropLabel);
941 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> ArrayOfVectorsPropertyHandle_O_X = ArrayOfVectorsPropertyHandle->GetChildHandleByFieldPath(TEXT("ArrayOfVectors[0].X"));
942 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> ArrayOfVectorsPropertyHandle_1_X = ArrayOfVectorsPropertyHandle->GetChildHandleByFieldPath(TEXT("ArrayOfVectors[1].X"));
943 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> ArrayOfVectorsPropertyHandle_O = ArrayOfVectorsPropertyHandle->GetChildHandleByFieldPath(TEXT("ArrayOfVectors[0]"));
944 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> IntMap_PropertyHandle = IRemoteControlPropertyHandle::GetPropertyHandle(PresetName, IntMapLabel);
945 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> IntMap_PropertyHandle_O = IntMap_PropertyHandle->GetChildHandleByFieldPath(TEXT("IntMap[1]"));
946 Вызывает Test.TestTrue(TEXT("Property handle is valid"), ArrayOfVectorsPropertyHandle.IsValid())
947 Вызывает Test.TestTrue(TEXT("Property handle is valid"), ArrayOfVectorsPropertyHandle_O_X.IsValid())
948 Вызывает Test.TestTrue(TEXT("Property handle is valid"), ArrayOfVectorsPropertyHandle_1_X.IsValid())
949 Вызывает Test.TestTrue(TEXT("Property handle is valid"), ArrayOfVectorsPropertyHandle_O.IsValid())
950 Вызывает Test.TestTrue(TEXT("Property handle is valid"), IntMap_PropertyHandle.IsValid())
951 Вызывает Test.TestTrue(TEXT("Property handle is valid"), IntMap_PropertyHandle_O.IsValid())
954 Объявляет — FVector TestGetVector(0.f);
955 Вызывает ArrayOfVectorsPropertyHandle_O->GetValue(TestGetVector)
956 Вызывает Test.TestTrue(TEXT("Property handle is valid"), TestGetVector.Equals(TestObject->ArrayOfVectors[0]))
960 Объявляет — FVector::FReal GetFloatValue = 0;
961 Вызывает ArrayOfVectorsPropertyHandle_O_X->GetValue(GetFloatValue)
962 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestVector_0.X, GetFloatValue)
964 Объявляет — FVector::FReal SetFloatValue = 0;
965 Вызывает ArrayOfVectorsPropertyHandle_O_X->SetValue(SetFloatValue)
966 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->ArrayOfVectors[0].X, SetFloatValue)
969 Объявляет — FVector::FReal GetFloatValue = 0;
970 Вызывает ArrayOfVectorsPropertyHandle_1_X->GetValue(GetFloatValue)
971 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestVector_1.X, GetFloatValue)
973 Объявляет — FVector::FReal SetFloatValue = 0;
974 Вызывает ArrayOfVectorsPropertyHandle_1_X->SetValue(SetFloatValue)
975 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->ArrayOfVectors[1].X, SetFloatValue)
979 Объявляет — int32 GetIntValue = 0;
980 Вызывает IntMap_PropertyHandle_O->GetValue(GetIntValue)
981 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), *TestObject->IntMap.Find(1), GetIntValue)
983 Объявляет — int32 SetIntValue = -2456;
984 Вызывает IntMap_PropertyHandle_O->SetValue(SetIntValue)
985 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), *TestObject->IntMap.Find(1), SetIntValue)
987 Вызывает IRemoteControlModule::Get().UnregisterEmbeddedPreset(PresetName)
```

<a id="sym-892876"></a>

## RemoteControlAPIIntegrationTest::TestStructInObjectProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 990 · function

```
void RemoteControlAPIIntegrationTest::TestStructInObjectProperty(FAutomationTestBase & Test)
```

AST · строки 990–1054

```
993 Объявляет — const TCHAR* PresetName = TEXT("TestComplexPath");
995 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>(GetTransientPackage(), PresetName) };
996 Вызывает check(Preset)
998 Объявляет — TStrongObjectPtr<URemoteControlAPITestObject> TestObject{ NewObject<URemoteControlAPITestObject>() };
999 Вызывает check(TestObject)
1001 Вызывает IRemoteControlModule::Get().RegisterEmbeddedPreset(Preset.Get())
1004 Записывает в TestObject->StaticMeshComponent->BodyInstance.LinearDamping значение 5.0
1006 Объявляет — const FProperty* LinearProperty = FBodyInstance::StaticStruct()->FindPropertyByName(PROP_NAME(FBodyInstance, LinearDamping));
1007 Если (!LinearProperty)
1009   Вызывает Test.AddError(TEXT("LinearProperty was not valid"))
1010   Завершает вызов без значения
1013 Объявляет — FRemoteControlPresetExposeArgs ExposeArgs;
1014 Записывает в ExposeArgs.Label значение "LinearDamping"
1015 Объявляет — TWeakPtr<FRemoteControlProperty> LinearDampingRC = Preset->ExposeProperty(TestObject->StaticMeshComponent, FRCFieldPathInfo{ "BodyInstance." + LinearProperty->GetName() }, ExposeArgs);
1019 Объявляет — URemoteControlPreset* ResolvedPreset = IRemoteControlModule::Get().ResolvePreset(PresetName);
1020 Если (!ResolvedPreset)
1022   Вызывает Test.AddError(TEXT("ResolvedPreset not valid"))
1023   Завершает вызов без значения
1027 Объявляет — const TSharedPtr<FRemoteControlProperty> RCLinearDampingProperty = ResolvedPreset->GetExposedEntity<FRemoteControlProperty>(ResolvedPreset->GetExposedEntityId(*LinearProperty->GetName())).Pin();
1028 Если (!RCLinearDampingProperty.IsValid())
1030   Вызывает Test.AddError(TEXT("RCLinearDampingProperty not valid"))
1031   Завершает вызов без значения
1035 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle> RCLinearDampingPropertyHandle = RCLinearDampingProperty->GetPropertyHandle();
1036 Если (!RCLinearDampingPropertyHandle.IsValid())
1038   Вызывает Test.AddError(TEXT("RCLinearDampingPropertyHandle not valid"))
1039   Завершает вызов без значения
1043 Объявляет — float LinearDampingValue = 0.0;
1044 Вызывает RCLinearDampingPropertyHandle->GetValue(LinearDampingValue)
1045 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->StaticMeshComponent->BodyInstance.LinearDamping, LinearDampingValue)
1048 Объявляет — constexpr float SetLinearDampingValue = 100.0;
1049 Вызывает RCLinearDampingPropertyHandle->SetValue(SetLinearDampingValue)
1050 Вызывает Test.TestEqual(TEXT("Value in UObject should be the same as a value from Property Handle."), TestObject->StaticMeshComponent->BodyInstance.LinearDamping, SetLinearDampingValue)
1053 Вызывает IRemoteControlModule::Get().UnregisterEmbeddedPreset(Preset.Get())
```

<a id="sym-892877"></a>

## FRemoteControlAPIIntegrationTest::Define

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1058 · function

```
DEFINE_SPEC (FRemoteControlAPIIntegrationTest,"Plugins.RemoteControl.PropertyHandle",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FRemoteControlAPIIntegrationTest::Define()
```

AST · строки 1058–1118

```
1061 Вызывает It("IntPropertyHandle", [this]() { RemoteControlAPIIntegrationTest::TestIntPropertyHandle(*this); })
1064 Вызывает It("CreatePropertyHandleStruct", [this]() { RemoteControlAPIIntegrationTest::TestCreatePropertyHandleStruct(*this); })
1067 Вызывает It("CreatePropertyHandleArray", [this]() { RemoteControlAPIIntegrationTest::TestCreatePropertyHandleArray(*this); })
1070 Вызывает It("CreatePropertyHandleSet", [this]() { RemoteControlAPIIntegrationTest::TestCreatePropertyHandleSet(*this); })
1073 Вызывает It("CreatePropertyHandleMap", [this]() { RemoteControlAPIIntegrationTest::TestCreatePropertyHandleMap(*this); })
1076 Вызывает It("FloatProperty", [this]() { RemoteControlAPIIntegrationTest::TestFloatProperty(*this); })
1079 Вызывает It("DoubleProperty", [this]() { RemoteControlAPIIntegrationTest::TestDoubleProperty(*this); })
1082 Вызывает It("StringProperty", [this]() { RemoteControlAPIIntegrationTest::TestStringProperty(*this); })
1085 Вызывает It("NameProperty", [this]() { RemoteControlAPIIntegrationTest::TestNameProperty(*this); })
1088 Вызывает It("BoolProperty", [this]() { RemoteControlAPIIntegrationTest::TestBoolProperty(*this); })
1091 Вызывает It("ByteProperty", [this]() { RemoteControlAPIIntegrationTest::TestByteProperty(*this); })
1094 Вызывает It("TextProperty", [this]() { RemoteControlAPIIntegrationTest::TestTextProperty(*this); })
1097 Вызывает It("VectorProperty", [this]() { RemoteControlAPIIntegrationTest::TestVectorProperty(*this); })
1100 Вызывает It("RotatorProperty", [this]() { RemoteControlAPIIntegrationTest::TestRotatorProperty(*this); })
1103 Вызывает It("ColorProperty", [this]() { RemoteControlAPIIntegrationTest::TestColorProperty(*this); })
1106 Вызывает It("LinearColorProperty", [this]() { RemoteControlAPIIntegrationTest::TestLinearColorProperty(*this); })
1109 Вызывает It("ComplexPath", [this]() { RemoteControlAPIIntegrationTest::TestComplexPath(*this); })
1112 Вызывает It("GetPropertyHandleByFieldPath", [this]() { RemoteControlAPIIntegrationTest::TestGetPropertyHandleByFieldPath(*this); })
1115 Вызывает It("StructInObjectProperty", [this]() { RemoteControlAPIIntegrationTest::TestStructInObjectProperty(*this); })
```

<a id="sym-892878"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1061 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790102()
```

Лямбда AST · строки 1061–1063

```
1061 Захват лямбды — [this]
1062 Вызывает RemoteControlAPIIntegrationTest::TestIntPropertyHandle(*this)
```

<a id="sym-892879"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1064 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790202()
```

Лямбда AST · строки 1064–1066

```
1064 Захват лямбды — [this]
1065 Вызывает RemoteControlAPIIntegrationTest::TestCreatePropertyHandleStruct(*this)
```

<a id="sym-892880"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1067 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790302()
```

Лямбда AST · строки 1067–1069

```
1067 Захват лямбды — [this]
1068 Вызывает RemoteControlAPIIntegrationTest::TestCreatePropertyHandleArray(*this)
```

<a id="sym-892881"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1070 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790402()
```

Лямбда AST · строки 1070–1072

```
1070 Захват лямбды — [this]
1071 Вызывает RemoteControlAPIIntegrationTest::TestCreatePropertyHandleSet(*this)
```

<a id="sym-892882"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1073 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790502()
```

Лямбда AST · строки 1073–1075

```
1073 Захват лямбды — [this]
1074 Вызывает RemoteControlAPIIntegrationTest::TestCreatePropertyHandleMap(*this)
```

<a id="sym-892883"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1076 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790602()
```

Лямбда AST · строки 1076–1078

```
1076 Захват лямбды — [this]
1077 Вызывает RemoteControlAPIIntegrationTest::TestFloatProperty(*this)
```

<a id="sym-892884"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1079 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790702()
```

Лямбда AST · строки 1079–1081

```
1079 Захват лямбды — [this]
1080 Вызывает RemoteControlAPIIntegrationTest::TestDoubleProperty(*this)
```

<a id="sym-892885"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1082 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790802()
```

Лямбда AST · строки 1082–1084

```
1082 Захват лямбды — [this]
1083 Вызывает RemoteControlAPIIntegrationTest::TestStringProperty(*this)
```

<a id="sym-892886"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1085 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790902()
```

Лямбда AST · строки 1085–1087

```
1085 Захват лямбды — [this]
1086 Вызывает RemoteControlAPIIntegrationTest::TestNameProperty(*this)
```

<a id="sym-892887"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1088 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790a02()
```

Лямбда AST · строки 1088–1090

```
1088 Захват лямбды — [this]
1089 Вызывает RemoteControlAPIIntegrationTest::TestBoolProperty(*this)
```

<a id="sym-892888"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1091 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790b02()
```

Лямбда AST · строки 1091–1093

```
1091 Захват лямбды — [this]
1092 Вызывает RemoteControlAPIIntegrationTest::TestByteProperty(*this)
```

<a id="sym-892889"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1094 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790c02()
```

Лямбда AST · строки 1094–1096

```
1094 Захват лямбды — [this]
1095 Вызывает RemoteControlAPIIntegrationTest::TestTextProperty(*this)
```

<a id="sym-892890"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1097 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790d02()
```

Лямбда AST · строки 1097–1099

```
1097 Захват лямбды — [this]
1098 Вызывает RemoteControlAPIIntegrationTest::TestVectorProperty(*this)
```

<a id="sym-892891"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1100 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790e02()
```

Лямбда AST · строки 1100–1102

```
1100 Захват лямбды — [this]
1101 Вызывает RemoteControlAPIIntegrationTest::TestRotatorProperty(*this)
```

<a id="sym-892892"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1103 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0790f02()
```

Лямбда AST · строки 1103–1105

```
1103 Захват лямбды — [this]
1104 Вызывает RemoteControlAPIIntegrationTest::TestColorProperty(*this)
```

<a id="sym-892893"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1106 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791002()
```

Лямбда AST · строки 1106–1108

```
1106 Захват лямбды — [this]
1107 Вызывает RemoteControlAPIIntegrationTest::TestLinearColorProperty(*this)
```

<a id="sym-892894"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1109 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791102()
```

Лямбда AST · строки 1109–1111

```
1109 Захват лямбды — [this]
1110 Вызывает RemoteControlAPIIntegrationTest::TestComplexPath(*this)
```

<a id="sym-892895"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1112 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791202()
```

Лямбда AST · строки 1112–1114

```
1112 Захват лямбды — [this]
1113 Вызывает RemoteControlAPIIntegrationTest::TestGetPropertyHandleByFieldPath(*this)
```

<a id="sym-892896"></a>

## FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlPropertyHandleTests.cpp, строка 1115 · function

```
FRemoteControlAPIIntegrationTest::Define::__anon6ebcf0791302()
```

Лямбда AST · строки 1115–1117

```
1115 Захват лямбды — [this]
1116 Вызывает RemoteControlAPIIntegrationTest::TestStructInObjectProperty(*this)
```

<a id="sym-892897"></a>

## FRemoteControlTestInnerStruct::FRemoteControlTestInnerStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlTestData.h, строка 40 · function

```
FRemoteControlTestInnerStruct::FRemoteControlTestInnerStruct()
```

AST · строки 40–49

```
42 Вызывает FloatArray.Add(10.0f)
43 Вызывает FloatArray.Add(104.01f)
44 Вызывает FloatArray.Add(-9.04f)
48 Вызывает ArrayOfVectors.Add({1.0f, 1.0f, 1.0f})
```

<a id="sym-892898"></a>

## FRemoteControlTestInnerStruct::FRemoteControlTestInnerStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlTestData.h, строка 51 · function

```
FRemoteControlTestInnerStruct::FRemoteControlTestInnerStruct(uint8 Index)
```

AST · строки 51–54

```
52 Инициализирует — : Color(FColor(Index, Index, Index, Index))
53 Пустое тело функции.
```

<a id="sym-892899"></a>

## URemoteControlTestObject::URemoteControlTestObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlTestData.h, строка 72 · function

```
URemoteControlTestObject::URemoteControlTestObject()
```

AST · строки 72–85

```
74 Цикл — for (int8 i = 0; i < 3; i++)
76   Записывает в CStyleIntArray[i] значение i+1
77   Вызывает IntArray.Add(i+1)
78   Вызывает FloatArray.Add((float)i+1)
79   Вызывает IntSet.Add(i+1)
80   Вызывает IntMap.Add(i, i+1)
81   Вызывает IntInnerStructMap.Add((int32)i, FRemoteControlTestInnerStruct((uint8)i))
84 Вызывает StringColorMap.Add(TEXT("mykey"), FColor{1,2,3,4})
```

<a id="sym-892900"></a>

## RemoteControlTest::ValidateExposePropertyTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlTests.cpp, строка 18 · function

```
void RemoteControlTest::ValidateExposePropertyTest(FAutomationTestBase & Test,URemoteControlPreset * Preset,URemoteControlTestObject * TestObject,FProperty * Property,FRemoteControlProperty RCProp)
```

AST · строки 18–46

```
20 Вызывает Test.TestTrue(TEXT("IsExposed returns true."), Preset->IsExposed(RCProp.GetId()))
21 Объявляет — TSharedPtr<FRemoteControlProperty> FetchedProperty = Preset->GetExposedEntity<FRemoteControlProperty>(RCProp.GetId()).Pin();
22 Вызывает Test.TestTrue(TEXT("Preset::GetProperty returns a valid property."), FetchedProperty.IsValid())
23 Если (!FetchedProperty)
25   Завершает вызов без значения
28 Если (!((*FetchedProperty) == RCProp))
30   Вызывает Test.AddError(TEXT("Preset::GetProperty returns the same property."))
33 Вызывает Test.TestTrue(Property->GetName() + TEXT(" must resolve correctly."), RCProp.FieldPathInfo.Resolve(TestObject))
34 Объявляет — FRCFieldResolvedData ResolvedData = RCProp.FieldPathInfo.GetResolvedData();
35 Вызывает Test.TestTrue(TEXT("Resolved data is valid"), ResolvedData.ContainerAddress && ResolvedData.Field && ResolvedData.Struct)
37 Вызывает Test.TestTrue(TEXT("Resolved property must be valid"), !!RCProp.GetProperty())
38 Вызывает Test.TestTrue(TEXT("Resolved property's owner objects must be valid"), RCProp.GetBoundObjects().Num() > 0)
40 Вызывает Test.TestEqual(TEXT("Resolved property must be equal to the original property."), Property, RCProp.GetProperty())
42 Если (RCProp.GetBoundObjects().Num())
44   Вызывает Test.TestEqual(TEXT("Resolved property's owner objects must be valid"), TestObject, Cast<URemoteControlTestObject>(RCProp.GetBoundObjects()[0]))
```

<a id="sym-892901"></a>

## RemoteControlTest::TestExpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlTests.cpp, строка 48 · function

```
void RemoteControlTest::TestExpose(FAutomationTestBase & Test,FProperty * Property)
```

AST · строки 48–63

```
51 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
52 Объявляет — TStrongObjectPtr<URemoteControlTestObject> TestObject{ NewObject<URemoteControlTestObject>() };
55 Объявляет — TSharedPtr<FRemoteControlProperty> RCProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{Property->GetName()}).Pin();
56 Вызывает Test.TestNotNull(TEXT("The exposed property must be valid."), RCProp.Get())
58 Если (RCProp)
61   Вызывает ValidateExposePropertyTest(Test, Preset.Get(), TestObject.Get(), Property, *RCProp)
```

<a id="sym-892902"></a>

## RemoteControlTest::TestExposeContainerElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlTests.cpp, строка 65 · function

```
void RemoteControlTest::TestExposeContainerElement(FAutomationTestBase & Test,FProperty * Property,FString PropertyPath,bool bCleanDuplicates=false)
```

AST · строки 65–81

```
68 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
69 Объявляет — TStrongObjectPtr<URemoteControlTestObject> TestObject{ NewObject<URemoteControlTestObject>() };
72 Если (TSharedPtr<FRemoteControlProperty> RCProp = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{ PropertyPath, bCleanDuplicates }).Pin())
75   Вызывает ValidateExposePropertyTest(Test, Preset.Get(), TestObject.Get(), Property, *RCProp)
77 Иначе
79   Вызывает Test.AddError(TEXT("Could not expose property"))
```

<a id="sym-892903"></a>

## FRemoteControlPresetIntegrationTest::RunTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Tests/RemoteControlTests.cpp, строка 85 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRemoteControlPresetIntegrationTest,"Plugins.RemoteControl.Expose",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FRemoteControlPresetIntegrationTest::RunTest(const FString & Parameters)
```

AST · строки 85–134

```
88 Вызывает RemoteControlTest::TestExpose(*this, GET_TEST_PROP(CStyleIntArray))
89 Вызывает RemoteControlTest::TestExpose(*this, GET_TEST_PROP(IntArray))
90 Вызывает RemoteControlTest::TestExpose(*this, GET_TEST_PROP(IntSet))
91 Вызывает RemoteControlTest::TestExpose(*this, GET_TEST_PROP(IntMap))
94 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(CStyleIntArray), GET_TEST_PROP(CStyleIntArray)->GetName() + TEXT("[0]"))
95 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(IntArray), GET_TEST_PROP(IntArray)->GetName() + TEXT("[0]"))
96 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(IntSet), GET_TEST_PROP(IntSet)->GetName() + TEXT("[0]"))
97 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(IntMap), GET_TEST_PROP(IntMap)->GetName() + TEXT("[0]"))
100 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(CStyleIntArray), FString::Printf(TEXT("%s.%s[0]"), *GET_TEST_PROP(CStyleIntArray)->GetName(), *GET_TEST_PROP(CStyleIntArray)->GetName()), true)
101 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(IntArray), FString::Printf(TEXT("%s.%s[0]"), *GET_TEST_PROP(IntArray)->GetName(), *GET_TEST_PROP(IntArray)->GetName()), true)
102 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(IntSet), FString::Printf(TEXT("%s.%s[0]"), *GET_TEST_PROP(IntSet)->GetName(), *GET_TEST_PROP(IntSet)->GetName()), true)
103 Вызывает RemoteControlTest::TestExposeContainerElement(*this, GET_TEST_PROP(IntMap), FString::Printf(TEXT("%s.%s_Value[0]"), *GET_TEST_PROP(IntMap)->GetName(), *GET_TEST_PROP(IntMap)->GetName()), true)
106 Объявляет — FStructSerializerPolicies Policies;
107 Записывает в Policies.MapSerialization значение EStructSerializerMapPolicies::Array
109 Объявляет — FStructDeserializerPolicies DeserializerPolicies;
110 Записывает в DeserializerPolicies.MissingFields значение EStructDeserializerErrorPolicies::Warning
111 Записывает в DeserializerPolicies.MapPolicies значение EStructDeserializerMapPolicies::Array
113 Объявляет — TArray<uint8> Buffer;
114 Объявляет — FMemoryReader Reader(Buffer);
115 Объявляет — FMemoryWriter Writer(Buffer);
117 Объявляет — FCborStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
118 Объявляет — FCborStructDeserializerBackend DeserializerBackend(Reader);
120 Объявляет — FRemoteControlTestInnerStruct TestStruct;
121 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FRemoteControlTestInnerStruct, ArrayOfVectors);
122 Объявляет — FProperty* Property = FindFProperty<FProperty>(FRemoteControlTestInnerStruct::StaticStruct(), Member);
123 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
125 Объявляет — auto o = Buffer;
128 Объявляет — FProperty* RProperty = TBaseStructure<FColor>::Get()->FindPropertyByName(TEXT("R"));
130 Вызывает RemoteControlTest::TestExposeContainerElement(*this, RProperty, FString::Printf(TEXT("%s.%s_Value[0].Color.R"), *GET_TEST_PROP(IntInnerStructMap)->GetName(), *GET_TEST_PROP(IntInnerStructMap)->GetName()), true)
132 Вызывает RemoteControlTest::TestExposeContainerElement(*this, RProperty, FString::Printf(TEXT("%s[\"mykey\"].R"), *GET_TEST_PROP(StringColorMap)->GetName()))
133 Возвращает true
```

<a id="sym-892904"></a>

## FRCResetToDefaultArgs::FRCResetToDefaultArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 26 · function

```
FRCResetToDefaultArgs::FRCResetToDefaultArgs()
```

AST · строки 26–31

```
27 Инициализирует — : Property(nullptr) , Path(TEXT("")) , ArrayIndex(0) , bCreateTransaction(false)
31 Пустое тело функции.
```

<a id="sym-892905"></a>

## FRCResetToDefaultArgs::FRCResetToDefaultArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 33 · prototype

```
FRCResetToDefaultArgs::FRCResetToDefaultArgs(const FRCResetToDefaultArgs &)
```

Реализация для этой записи пока не установлена.

<a id="sym-892906"></a>

## FRCResetToDefaultArgs::operator =

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 34 · prototype

```
FRCResetToDefaultArgs & FRCResetToDefaultArgs::operator =(const FRCResetToDefaultArgs &)
```

Реализация для этой записи пока не установлена.

<a id="sym-892907"></a>

## IRCDefaultValueFactory::~IRCDefaultValueFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 45 · function

```
IRCDefaultValueFactory::~IRCDefaultValueFactory()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-892908"></a>

## IRCDefaultValueFactory::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 52 · prototype

```
bool IRCDefaultValueFactory::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892909"></a>

## IRCDefaultValueFactory::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 59 · prototype

```
void IRCDefaultValueFactory::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892910"></a>

## IRCDefaultValueFactory::SupportsClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 66 · prototype

```
bool IRCDefaultValueFactory::SupportsClass(const UClass * InObjectClass) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892911"></a>

## IRCDefaultValueFactory::SupportsProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRCDefaultValueFactory.h, строка 73 · prototype

```
bool IRCDefaultValueFactory::SupportsProperty(const FProperty * InProperty) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892912"></a>

## FRCMaskingOperation::FRCMaskingOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 15 · function

```
FRCMaskingOperation::FRCMaskingOperation()
```

AST · строки 15–17

```
16 Инициализирует — : ModifyOperationFlags(ERCModifyOperationFlags::None)
17 Пустое тело функции.
```

<a id="sym-892913"></a>

## FRCMaskingOperation::FRCMaskingOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 19 · function

```
FRCMaskingOperation::FRCMaskingOperation(FRCFieldPathInfo InPathInfo,UObject * InObject,const ERCModifyOperationFlags InModifyOperationFlag=ERCModifyOperationFlags::None)
```

AST · строки 19–25

```
20 Инициализирует — : OperationId(FGuid::NewGuid()) , ObjectRef(ERCAccess::NO_ACCESS, InObject, InPathInfo) , ModifyOperationFlags(InModifyOperationFlag)
24 Вызывает check(InObject)
```

<a id="sym-892914"></a>

## FRCMaskingOperation::FRCMaskingOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 27 · function

```
FRCMaskingOperation::FRCMaskingOperation(const FRCObjectReference & InObjectRef,const ERCModifyOperationFlags InModifyOperationFlag=ERCModifyOperationFlags::None)
```

AST · строки 27–32

```
28 Инициализирует — : OperationId(FGuid::NewGuid()) , ObjectRef(InObjectRef) , ModifyOperationFlags(InModifyOperationFlag)
31 Пустое тело функции.
```

<a id="sym-892915"></a>

## FRCMaskingOperation::HasMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 34 · function

```
bool FRCMaskingOperation::HasMask(ERCMask InMaskBit) const
```

AST · строки 34–37

```
36 Возвращает (Masks & InMaskBit) != ERCMask::NoMask
```

<a id="sym-892916"></a>

## FRCMaskingOperation::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 39 · function

```
bool FRCMaskingOperation::IsValid() const
```

AST · строки 39–42

```
41 Возвращает OperationId.IsValid() && ObjectRef.IsValid()
```

<a id="sym-892917"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 44 · function

```
bool operator ==(const FRCMaskingOperation & LHS,const FRCMaskingOperation & RHS)
```

AST · строки 44–47

```
46 Возвращает LHS.OperationId == RHS.OperationId && LHS.ObjectRef == RHS.ObjectRef
```

<a id="sym-892918"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 49 · function

```
uint32 GetTypeHash(const FRCMaskingOperation & MaskingOperation)
```

AST · строки 49–52

```
51 Возвращает HashCombine(GetTypeHash(MaskingOperation.OperationId), GetTypeHash(MaskingOperation.ObjectRef))
```

<a id="sym-892919"></a>

## FRCMaskingOperation::FRCMaskingOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 72 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRCMaskingOperation::FRCMaskingOperation(const FRCMaskingOperation &)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892920"></a>

## FRCMaskingOperation::FRCMaskingOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 73 · prototype

```
FRCMaskingOperation::FRCMaskingOperation(FRCMaskingOperation &&)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892921"></a>

## IRemoteControlMaskingFactory::~IRemoteControlMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 86 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IRemoteControlMaskingFactory::~IRemoteControlMaskingFactory()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-892922"></a>

## IRemoteControlMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 95 · function

```
void IRemoteControlMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

Границы Ctags · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-892923"></a>

## IRemoteControlMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 101 · prototype

```
void IRemoteControlMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892924"></a>

## IRemoteControlMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 108 · prototype

```
bool IRemoteControlMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892925"></a>

## IRemoteControlMaskingFactory::IRemoteControlMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 111 · prototype

```
IRemoteControlMaskingFactory::IRemoteControlMaskingFactory()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892926"></a>

## IRemoteControlMaskingFactory::IRemoteControlMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 112 · prototype

```
IRemoteControlMaskingFactory::IRemoteControlMaskingFactory(const IRemoteControlMaskingFactory &)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892927"></a>

## IRemoteControlMaskingFactory::IRemoteControlMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/Factories/IRemoteControlMaskingFactory.h, строка 113 · prototype

```
IRemoteControlMaskingFactory::IRemoteControlMaskingFactory(IRemoteControlMaskingFactory &&)
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892928"></a>

## IPropertyIdHandler::~IPropertyIdHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IPropertyIdHandler.h, строка 17 · prototype

```
IPropertyIdHandler::~IPropertyIdHandler()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892929"></a>

## IPropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IPropertyIdHandler.h, строка 20 · prototype

```
bool IPropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892930"></a>

## IPropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IPropertyIdHandler.h, строка 23 · prototype

```
EPropertyBagPropertyType IPropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892931"></a>

## IPropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IPropertyIdHandler.h, строка 29 · prototype

```
FName IPropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892932"></a>

## IPropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IPropertyIdHandler.h, строка 35 · prototype

```
FName IPropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892933"></a>

## IPropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IPropertyIdHandler.h, строка 38 · prototype

```
UObject * IPropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892934"></a>

## IPropertyIdHandler::GetPropertyInsideContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IPropertyIdHandler.h, строка 41 · function

```
const FProperty * IPropertyIdHandler::GetPropertyInsideContainer(const FProperty * InProperty) const
```

AST · строки 41–56

```
43 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
45   Возвращает ArrayProperty->Inner
47 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
49   Возвращает MapProperty->ValueProp
51 Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
53   Возвращает SetProperty->ElementProp
55 Возвращает InProperty
```

<a id="sym-892935"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteControl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-892936"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 36 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FString,FEntityMetadataInitializer,URemoteControlPreset *,const FGuid &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FEntityMetadataInitializer,URemoteControlPreset *,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-892937"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 41 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostPropertyModifiedRemotely,const FRCObjectReference &)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostPropertyModifiedRemotely,const FRCObjectReference &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-892938"></a>

## FRCCallReference::FRCCallReference

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 57 · function

```
FRCCallReference::FRCCallReference()
```

AST · строки 57–61

```
58 Инициализирует — : Object(nullptr) , Function(nullptr) , PropertyWithSetter(nullptr)
61 Пустое тело функции.
```

<a id="sym-892939"></a>

## FRCCallReference::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 63 · function

```
bool FRCCallReference::IsValid() const
```

AST · строки 63–67

```
66 Возвращает Object.IsValid() && (Function.IsValid() || PropertyWithSetter.IsValid())
```

<a id="sym-892940"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 73 · function

```
uint32 GetTypeHash(const FRCCallReference & CallRef)
```

AST · строки 73–84

```
75 Если (!CallRef.IsValid())
77   Возвращает 0
80 Возвращает HashCombine(GetTypeHash(CallRef.Object), CallRef.PropertyWithSetter.IsValid() ? GetTypeHash(CallRef.PropertyWithSetter) : GetTypeHash(CallRef.Function))
```

<a id="sym-892941"></a>

## FRCCall::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 100 · function

```
bool FRCCall::IsValid() const
```

AST · строки 100–103

```
102 Возвращает CallRef.IsValid() && (ParamStruct.IsValid() || !ParamData.IsEmpty())
```

<a id="sym-892942"></a>

## FRCObjectReference::FRCObjectReference

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 175 · prototype

```
FRCObjectReference::FRCObjectReference()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-892943"></a>

## FRCObjectReference::FRCObjectReference

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 177 · function

```
FRCObjectReference::FRCObjectReference(ERCAccess InAccessType,UObject * InObject)
```

AST · строки 177–184

```
178 Инициализирует — : Access(InAccessType) , Object(InObject)
181 Вызывает check(InObject)
182 Записывает в ContainerType значение InObject->GetClass()
183 Записывает в ContainerAdress значение static_cast<void*>(InObject)
```

<a id="sym-892944"></a>

## FRCObjectReference::FRCObjectReference

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 186 · function

```
FRCObjectReference::FRCObjectReference(ERCAccess InAccessType,UObject * InObject,FRCFieldPathInfo InPathInfo)
```

AST · строки 186–197

```
187 Инициализирует — : Access(InAccessType) , Object(InObject) , PropertyPathInfo(MoveTemp(InPathInfo))
191 Вызывает check(InObject)
192 Вызывает PropertyPathInfo.Resolve(InObject)
193 Записывает в Property значение PropertyPathInfo.GetResolvedData().Field
194 Записывает в ContainerAdress значение PropertyPathInfo.GetResolvedData().ContainerAddress
195 Записывает в ContainerType значение PropertyPathInfo.GetResolvedData().Struct
196 Записывает в PropertyPathInfo значение MoveTemp(PropertyPathInfo)
```

<a id="sym-892945"></a>

## FRCObjectReference::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 199 · function

```
bool FRCObjectReference::IsValid() const
```

AST · строки 199–202

```
201 Возвращает Object.IsValid() && ContainerType.IsValid() && ContainerAdress != nullptr
```

<a id="sym-892946"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 204 · function

```
bool operator ==(const FRCObjectReference & LHS,const FRCObjectReference & RHS)
```

AST · строки 204–207

```
206 Возвращает LHS.Object == RHS.Object && LHS.Property == RHS.Property && LHS.ContainerAdress == RHS.ContainerAdress
```

<a id="sym-892947"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 209 · function

```
uint32 GetTypeHash(const FRCObjectReference & ObjectReference)
```

AST · строки 209–212

```
211 Возвращает HashCombine(GetTypeHash(ObjectReference.Object), ObjectReference.PropertyPathInfo.PathHash)
```

<a id="sym-892948"></a>

## IRemoteControlModule::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 245 · function

```
IRemoteControlModule & IRemoteControlModule::Get()
```

Границы Ctags · строки 245–249

```
247 Объявляет — static const FName ModuleName = "RemoteControl";
248 Возвращает FModuleManager::LoadModuleChecked<IRemoteControlModule>(ModuleName)
```

<a id="sym-892949"></a>

## IRemoteControlModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 252 · prototype

```
IRemoteControlModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPresetRegistered,FName)
```

Явное объявление · строки 252–252

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetRegistered,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-892950"></a>

## IRemoteControlModule::OnPresetRegistered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 254 · prototype

```
FOnPresetRegistered & IRemoteControlModule::OnPresetRegistered()
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892951"></a>

## IRemoteControlModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 257 · prototype

```
IRemoteControlModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPresetUnregistered,FName)
```

Явное объявление · строки 257–257

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetUnregistered,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-892952"></a>

## IRemoteControlModule::OnPresetUnregistered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 259 · prototype

```
FOnPresetUnregistered & IRemoteControlModule::OnPresetUnregistered()
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892953"></a>

## IRemoteControlModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 262 · prototype

```
IRemoteControlModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnError,const FString &,ELogVerbosity::Type)
```

Явное объявление · строки 262–262

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnError,const FString &,ELogVerbosity::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-892954"></a>

## IRemoteControlModule::OnError

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 263 · prototype

```
FOnError & IRemoteControlModule::OnError()
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892955"></a>

## IRemoteControlModule::BroadcastError

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 266 · function

```
void IRemoteControlModule::BroadcastError(const FString & Message,ELogVerbosity::Type Verbosity=ELogVerbosity::Error)
```

AST · строки 266–269

```
268 Вызывает Get().OnError().Broadcast(Message, Verbosity)
```

<a id="sym-892956"></a>

## IRemoteControlModule::RegisterPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 276 · prototype

```
bool IRemoteControlModule::RegisterPreset(FName Name,URemoteControlPreset * Preset)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892957"></a>

## IRemoteControlModule::UnregisterPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 280 · prototype

```
void IRemoteControlModule::UnregisterPreset(FName Name)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892958"></a>

## IRemoteControlModule::RegisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 287 · prototype

```
bool IRemoteControlModule::RegisterEmbeddedPreset(URemoteControlPreset * Preset,bool bReplaceExisting=false)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892959"></a>

## IRemoteControlModule::UnregisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 292 · prototype

```
void IRemoteControlModule::UnregisterEmbeddedPreset(FName Name)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892960"></a>

## IRemoteControlModule::UnregisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 293 · prototype

```
void IRemoteControlModule::UnregisterEmbeddedPreset(URemoteControlPreset * Preset)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892961"></a>

## IRemoteControlModule::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 300 · prototype

```
bool IRemoteControlModule::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892962"></a>

## IRemoteControlModule::HasDefaultValueCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 307 · prototype

```
bool IRemoteControlModule::HasDefaultValueCustomization(const UObject * InObject,const FProperty * InProperty) const
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892963"></a>

## IRemoteControlModule::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 314 · prototype

```
void IRemoteControlModule::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892964"></a>

## IRemoteControlModule::PerformMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 322 · prototype

```
void IRemoteControlModule::PerformMasking(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892965"></a>

## IRemoteControlModule::RegisterMaskingFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 328 · prototype

```
void IRemoteControlModule::RegisterMaskingFactoryForType(UScriptStruct * RemoteControlPropertyType,const TSharedPtr<IRemoteControlMaskingFactory> & InMaskingFactory)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892966"></a>

## IRemoteControlModule::UnregisterMaskingFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 334 · prototype

```
void IRemoteControlModule::UnregisterMaskingFactoryForType(UScriptStruct * RemoteControlPropertyType)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892967"></a>

## IRemoteControlModule::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 339 · prototype

```
bool IRemoteControlModule::SupportsMasking(const UScriptStruct * InStruct) const
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892968"></a>

## IRemoteControlModule::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 344 · prototype

```
bool IRemoteControlModule::SupportsMasking(const FProperty * InProperty) const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892969"></a>

## IRemoteControlModule::ResolveCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 357 · prototype

```
bool IRemoteControlModule::ResolveCall(const FString & ObjectPath,const FString & FunctionName,FRCCallReference & OutCallRef,FString * OutErrorText=nullptr)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892970"></a>

## IRemoteControlModule::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 368 · prototype

```
bool IRemoteControlModule::InvokeCall(FRCCall & InCall,ERCPayloadType InPayloadType=ERCPayloadType::Json,const TArray<uint8> & InInterceptPayload=TArray<uint8> ())
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892971"></a>

## IRemoteControlModule::ResolveObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 379 · prototype

```
bool IRemoteControlModule::ResolveObject(ERCAccess AccessType,const FString & ObjectPath,const FString & PropertyName,FRCObjectReference & OutObjectRef,FString * OutErrorText=nullptr)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892972"></a>

## IRemoteControlModule::ResolveObjectProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 390 · prototype

```
bool IRemoteControlModule::ResolveObjectProperty(ERCAccess AccessType,UObject * Object,FRCFieldPathInfo PropertyPath,FRCObjectReference & OutObjectRef,FString * OutErrorText=nullptr)
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892973"></a>

## IRemoteControlModule::GetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 398 · prototype

```
bool IRemoteControlModule::GetObjectProperties(const FRCObjectReference & ObjectAccess,IStructSerializerBackend & Backend)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892974"></a>

## IRemoteControlModule::SetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 410 · prototype

```
bool IRemoteControlModule::SetObjectProperties(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType=ERCPayloadType::Json,const TArray<uint8> & InInterceptPayload=TArray<uint8> (),ERCModifyOperation Operation=ERCModifyOperation::EQUAL,const ERCModifyOperationFlags ModifyOperationFlags=ERCModifyOperationFlags::None)
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892975"></a>

## IRemoteControlModule::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 418 · prototype

```
bool IRemoteControlModule::ResetObjectProperties(const FRCObjectReference & ObjectAccess,const bool bAllowIntercept=false)
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892976"></a>

## IRemoteControlModule::AppendToObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 428 · prototype

```
bool IRemoteControlModule::AppendToObjectArrayProperty(const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType=ERCPayloadType::Json,const TArray<uint8> & InInterceptPayload=TArray<uint8> ())
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892977"></a>

## IRemoteControlModule::InsertToObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 439 · prototype

```
bool IRemoteControlModule::InsertToObjectArrayProperty(int32 Index,const FRCObjectReference & ObjectAccess,IStructDeserializerBackend & Backend,ERCPayloadType InPayloadType=ERCPayloadType::Json,const TArray<uint8> & InInterceptPayload=TArray<uint8> ())
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892978"></a>

## IRemoteControlModule::RemoveFromObjectArrayProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 447 · prototype

```
bool IRemoteControlModule::RemoveFromObjectArrayProperty(int32 Index,const FRCObjectReference & ObjectAccess)
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892979"></a>

## IRemoteControlModule::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 458 · prototype

```
bool IRemoteControlModule::SetPresetController(const FName PresetName,const FName ControllerName,IStructDeserializerBackend & Backend,const TArray<uint8> & InPayload,const bool bAllowIntercept)
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892980"></a>

## IRemoteControlModule::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 469 · prototype

```
bool IRemoteControlModule::SetPresetController(const FName PresetName,class URCVirtualPropertyBase * Controller,IStructDeserializerBackend & Backend,const TArray<uint8> & InPayload,const bool bAllowIntercept)
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892981"></a>

## IRemoteControlModule::ResolvePresetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 477 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<struct FExposedFunction> IRemoteControlModule::ResolvePresetFunction(const FResolvePresetFieldArgs & Args) const
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892982"></a>

## IRemoteControlModule::ResolvePresetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 486 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<struct FExposedProperty> IRemoteControlModule::ResolvePresetProperty(const FResolvePresetFieldArgs & Args) const
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892983"></a>

## IRemoteControlModule::ResolvePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 494 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS URemoteControlPreset * IRemoteControlModule::ResolvePreset(FName PresetName) const
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892984"></a>

## IRemoteControlModule::ResolvePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 501 · prototype

```
URemoteControlPreset * IRemoteControlModule::ResolvePreset(const FGuid & PresetId) const
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892985"></a>

## IRemoteControlModule::CreateTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 508 · prototype

```
URemoteControlPreset * IRemoteControlModule::CreateTransientPreset()
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892986"></a>

## IRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 515 · prototype

```
bool IRemoteControlModule::DestroyTransientPreset(FName PresetName)
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892987"></a>

## IRemoteControlModule::DestroyTransientPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 522 · prototype

```
bool IRemoteControlModule::DestroyTransientPreset(const FGuid & PresetId)
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892988"></a>

## IRemoteControlModule::IsPresetTransient

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 529 · prototype

```
bool IRemoteControlModule::IsPresetTransient(FName PresetName) const
```

Явное объявление · строки 529–529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892989"></a>

## IRemoteControlModule::IsPresetTransient

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 536 · prototype

```
bool IRemoteControlModule::IsPresetTransient(const FGuid & PresetId) const
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892990"></a>

## IRemoteControlModule::GetPresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 541 · prototype

```
void IRemoteControlModule::GetPresets(TArray<TSoftObjectPtr<URemoteControlPreset>> & OutPresets) const
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892991"></a>

## IRemoteControlModule::GetPresetAssets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 547 · prototype

```
void IRemoteControlModule::GetPresetAssets(TArray<FAssetData> & OutPresetAssets,bool bIncludeTransient=true) const
```

Явное объявление · строки 547–547

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892992"></a>

## IRemoteControlModule::GetEmbeddedPresets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 552 · prototype

```
void IRemoteControlModule::GetEmbeddedPresets(TArray<TWeakObjectPtr<URemoteControlPreset>> & OutEmbeddedPresets) const
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892993"></a>

## IRemoteControlModule::GetDefaultMetadataInitializers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 557 · prototype

```
const TMap<FName,FEntityMetadataInitializer> & IRemoteControlModule::GetDefaultMetadataInitializers() const
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892994"></a>

## IRemoteControlModule::RegisterDefaultEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 566 · prototype

```
bool IRemoteControlModule::RegisterDefaultEntityMetadata(FName MetadataKey,FEntityMetadataInitializer MetadataInitializer)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892995"></a>

## IRemoteControlModule::UnregisterDefaultEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 572 · prototype

```
void IRemoteControlModule::UnregisterDefaultEntityMetadata(FName MetadataKey)
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892996"></a>

## IRemoteControlModule::PropertySupportsRawModificationWithoutEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 578 · prototype

```
bool IRemoteControlModule::PropertySupportsRawModificationWithoutEditor(FProperty * Property,UClass * OwnerClass=nullptr) const
```

Явное объявление · строки 578–578

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892997"></a>

## IRemoteControlModule::PropertySupportsRawModification

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 588 · prototype

```
bool IRemoteControlModule::PropertySupportsRawModification(FProperty * InProperty,const UObject * InObject,const bool bInWithEditor,FString * OutError=nullptr) const
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892998"></a>

## IRemoteControlModule::RegisterEntityFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 595 · prototype

```
void IRemoteControlModule::RegisterEntityFactory(const FName InFactoryName,const TSharedRef<IRemoteControlPropertyFactory> & InFactory)
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-892999"></a>

## IRemoteControlModule::UnregisterEntityFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 601 · prototype

```
void IRemoteControlModule::UnregisterEntityFactory(const FName InFactoryName)
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893000"></a>

## IRemoteControlModule::BeginManualEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 609 · prototype

```
FGuid IRemoteControlModule::BeginManualEditorTransaction(const FText & InDescription,uint32 TypeHash)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

