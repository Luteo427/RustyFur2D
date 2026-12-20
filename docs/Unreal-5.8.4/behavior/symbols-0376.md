# Записи 375001–376000

[По модулям](README.md) · [Предыдущий том](symbols-0375.md) · [Следующий том](symbols-0377.md)

<a id="sym-375001"></a>

## UNiagaraSystem::GetTargetCompiledScript::__anon857f16da0602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 618 · function

```
UNiagaraSystem::GetTargetCompiledScript::__anon857f16da0602(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 618–618

```
617 Захват лямбды — [&ScriptDataKey]
618 Возвращает EmitterHandle.GetId() == ScriptDataKey.EmitterHandleId
```

<a id="sym-375002"></a>

## UNiagaraSystem::GetScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 641 · function

```
TSharedPtr<const FNiagaraScriptRuntimeData> UNiagaraSystem::GetScriptRuntimeData(const FNiagaraScriptDataKey & ScriptDataKey) const
```

AST · строки 641–676

```
643 Объявляет — const TSharedPtr<FNiagaraScriptRuntimeData>* ScriptRuntimeDataPtr = ScriptRuntimeDataMap.Find(ScriptDataKey);
644 Если (ScriptRuntimeDataPtr != nullptr)
646   Возвращает *ScriptRuntimeDataPtr
649 Ветка препроцессора — #if WITH_EDITORONLY_DATA
650   Объявляет — TSharedPtr<FNiagaraScriptRuntimeData> ScriptRuntimeData;
652   Объявляет — TSharedPtr<const FNiagaraScriptRuntimeCompiledDataHandle> ScriptRuntimeCompiledDataHandle = CreateScriptRuntimeCompiledDataHandle(ScriptDataKey);
653   Если (ScriptRuntimeCompiledDataHandle.IsValid())
655     Объявляет — UNiagaraScript* TargetCompiledScript = GetTargetCompiledScript(ScriptDataKey);
656     Если (TargetCompiledScript != nullptr)
658       Если (TargetCompiledScript->GetVMExecutableData().DataInterfaceInfo.Num() == ScriptRuntimeCompiledDataHandle->Instance->ResolvedDataInterfaces.Num())
660         Объявляет — TSharedPtr<const FNiagaraScriptRuntimeTransientData> ScriptRuntimeTransientData = MakeShared<FNiagaraScriptRuntimeTransientData>(*TargetCompiledScript, *ScriptRuntimeCompiledDataHandle->Instance);
661         Записывает в ScriptRuntimeData значение MakeShared<FNiagaraScriptRuntimeData>(ScriptRuntimeCompiledDataHandle.ToSharedRef(), ScriptRuntimeTransientData.ToSharedRef())
663       Иначе
665         Вызывает UE_LOGF(LogNiagara, Log, "Could not create script runtime data for script %ls due to compiled DI count %i and resolved DI count %i difference.", *TargetCompiledScript->GetPathName(), TargetCompiledScript->GetVMExecutableData().DataInterfaceInfo.Num(), ScriptRuntimeCompiledDataHandle->Instance->ResolvedDataInterfaces.Num())
671   Вызывает ScriptRuntimeDataMap.Add(ScriptDataKey, ScriptRuntimeData)
672   Возвращает ScriptRuntimeData
673   Ветка препроцессора — #else
674     Возвращает TSharedPtr<FNiagaraScriptRuntimeData>()
```

<a id="sym-375003"></a>

## UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::FEditorRuntimeCompiledDataHandleDeleter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 679 · function

```
UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::FEditorRuntimeCompiledDataHandleDeleter(const UNiagaraSystem * System)
```

Границы Ctags · строки 679–682

```
681 Пустое тело функции.
```

<a id="sym-375004"></a>

## UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::operator ()

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 684 · function

```
void UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::operator ()(FNiagaraScriptRuntimeCompiledDataHandle * ObjectToDelete) const
```

Границы Ctags · строки 684–696

```
686 Объявляет — FObjectKey OwnerEditorReferenceKey = ObjectToDelete->OwnerEditorReferenceKey;
687 Объявляет — FNiagaraScriptDataKey OwnerScriptDataKey = ObjectToDelete->OwnerScriptDataKey;
689 Операция — delete ObjectToDelete
691 Объявляет — const UNiagaraSystem* System = SystemWeak.Get();
692 Если (System != nullptr)
694   Вызывает System->NotifyScriptRuntimeCompiledDataHandleDeleted(OwnerEditorReferenceKey, OwnerScriptDataKey)
```

<a id="sym-375005"></a>

## UNiagaraSystem::NotifyScriptRuntimeCompiledDataHandleDeleted

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 698 · function

```
void UNiagaraSystem::NotifyScriptRuntimeCompiledDataHandleDeleted(const FObjectKey & OwnerEditorReferenceKey,const FNiagaraScriptDataKey & OwnerScriptDataKey) const
```

AST · строки 698–717

```
700 Объявляет — TArray<FNiagaraScriptDataKey>* StaleRuntimeCompiledDataHandleUsage = StaleRuntimeCompiledDataUsageMap.Find(OwnerEditorReferenceKey);
701 Если (StaleRuntimeCompiledDataHandleUsage != nullptr)
703   Вызывает StaleRuntimeCompiledDataHandleUsage->Remove(OwnerScriptDataKey)
704   Если (StaleRuntimeCompiledDataHandleUsage->Num() == 0)
706     Вызывает StaleRuntimeCompiledDataUsageMap.Remove(OwnerEditorReferenceKey)
708     Объявляет — int32 StaleDataIndex = StaleRuntimeCompiledDataForEditor.IndexOfByPredicate([&OwnerEditorReferenceKey] (const UNiagaraScriptRuntimeCompiledDataEditorReference* StaleData) { return FObjectKey(StaleData) == OwnerEditorReferenceKey; });
710     Если (StaleDataIndex != INDEX_NONE)
712       Вызывает StaleRuntimeCompiledDataForEditor[StaleDataIndex]->ScriptRuntimeCompiledDataMap.Empty()
713       Вызывает StaleRuntimeCompiledDataForEditor.RemoveAt(StaleDataIndex)
```

<a id="sym-375006"></a>

## UNiagaraSystem::NotifyScriptRuntimeCompiledDataHandleDeleted::__anon857f16da0702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 709 · function

```
UNiagaraSystem::NotifyScriptRuntimeCompiledDataHandleDeleted::__anon857f16da0702(const UNiagaraScriptRuntimeCompiledDataEditorReference* StaleData)
```

Лямбда AST · строки 709–709

```
708 Захват лямбды — [&OwnerEditorReferenceKey]
709 Возвращает FObjectKey(StaleData) == OwnerEditorReferenceKey
```

<a id="sym-375007"></a>

## UNiagaraSystem::CreateScriptRuntimeCompiledDataHandle

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 720 · function

```
TSharedPtr<const FNiagaraScriptRuntimeCompiledDataHandle> UNiagaraSystem::CreateScriptRuntimeCompiledDataHandle(const FNiagaraScriptDataKey & ScriptDataKey) const
```

AST · строки 720–744

```
722 Если (ScriptRuntimeCookedDataMap.Num() > 0)
724   Объявляет — const FNiagaraScriptRuntimeCookedData* ScriptRuntimeCookedData = ScriptRuntimeCookedDataMap.Find(ScriptDataKey);
725   Возвращает ScriptRuntimeCookedData != nullptr ? MakeShared<FNiagaraScriptRuntimeCompiledDataHandle>(ScriptRuntimeCookedData->CookedScriptRuntimeCompiledData) : TSharedPtr<const FNiagaraScriptRuntimeCompiledDataHandle>()
730 Ветка препроцессора — #if WITH_EDITORONLY_DATA
731   Если (ScriptRuntimeCompiledDataForEditor != nullptr)
733     Объявляет — const FNiagaraScriptRuntimeCompiledData* ScriptRuntimeCompiledData = ScriptRuntimeCompiledDataForEditor->ScriptRuntimeCompiledDataMap.Find(ScriptDataKey);
734     Если (ScriptRuntimeCompiledData != nullptr)
736       Объявляет — FNiagaraScriptRuntimeCompiledDataHandle* ScriptRuntimeCompiledDataHandle = new FNiagaraScriptRuntimeCompiledDataHandle(FObjectKey(ScriptRuntimeCompiledDataForEditor), ScriptDataKey, *ScriptRuntimeCompiledData);
738       Возвращает MakeShareable(ScriptRuntimeCompiledDataHandle, FEditorRuntimeCompiledDataHandleDeleter(this))
743 Возвращает TSharedPtr<const FNiagaraScriptRuntimeCompiledDataHandle>()
```

<a id="sym-375008"></a>

## UNiagaraSystem::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 746 · function

```
bool UNiagaraSystem::UsesCollection(const UNiagaraParameterCollection * Collection) const
```

AST · строки 746–775

```
748 Если (SystemSpawnScript->UsesCollection(Collection) || SystemUpdateScript->UsesCollection(Collection))
751   Возвращает true
754 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
756   Если (EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Standard)
758     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
759     Если (EmitterData && EmitterData->UsesCollection(Collection))
761       Возвращает true
764   Иначе
766     Объявляет — UNiagaraStatelessEmitter* Emitter = EmitterHandle.GetStatelessEmitter();
767     Если (Emitter && Emitter->UsesCollection(Collection))
769       Возвращает true
774 Возвращает false
```

<a id="sym-375009"></a>

## UNiagaraSystem::GetLargeWorldCoordinateTileUpdateMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 777 · function

```
ENiagaraLwcTileUpdateMode UNiagaraSystem::GetLargeWorldCoordinateTileUpdateMode() const
```

AST · строки 777–780

```
779 Возвращает LargeWorldCoordinateTileUpdateMode.Get(GetDefault<UNiagaraSettings>()->LargeWorldCoordinateTileUpdateMode)
```

<a id="sym-375010"></a>

## UNiagaraSystem::UpdateSystemAfterLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 806 · function

```
void UNiagaraSystem::UpdateSystemAfterLoad()
```

AST · строки 806–995

```
809 Если (bFullyLoaded)
811   Завершает вызов без значения
813 Записывает в bFullyLoaded значение true
816 Если (SystemSpawnScript)
818   Вызывает SystemSpawnScript->ConditionalPostLoad()
820 Если (SystemUpdateScript)
822   Вызывает SystemUpdateScript->ConditionalPostLoad()
825 Ветка препроцессора — #if WITH_EDITORONLY_DATA
826   Если (SystemSpawnScript && SystemUpdateScript && !GetOutermost()->bIsCookedForEditor && ensure(SystemSpawnScript->GetLatestSource() != nullptr))
828     Вызывает ensure(SystemSpawnScript->GetLatestSource() == SystemUpdateScript->GetLatestSource())
829     Вызывает SystemSpawnScript->GetLatestSource()->OnChanged().AddUObject(this, &UNiagaraSystem::GraphSourceChanged)
833 Перебор — for (FNiagaraEmitterHandle& EmitterHandle : EmitterHandles)
835   Если (EmitterHandle.GetInstance().Emitter)
837     Вызывает EmitterHandle.GetInstance().Emitter->UpdateEmitterAfterLoad()
841 Ветка препроцессора — #if WITH_EDITORONLY_DATA
844   Объявляет — const bool bIsDedicatedServer = !GIsClient && GIsServer;
845   Объявляет — const bool bTargetRequiresAvData = WillNeedAudioVisualData();
846   Если (bIsDedicatedServer || !bTargetRequiresAvData)
848     Записывает в bAllowValidation значение false
849     Вызывает ResetToEmptySystem()
850     Завершает вызов без значения
853   Объявляет — TArray<UNiagaraScript*> AllSystemScripts;
854   Если (!GetOutermost()->bIsCookedForEditor)
856     Объявляет — UNiagaraScriptSourceBase* SystemScriptSource;
857     Если (SystemSpawnScript == nullptr)
859       Записывает в SystemSpawnScript значение NewObject<UNiagaraScript>(this, "SystemSpawnScript", RF_Transactional)
860       Вызывает SystemSpawnScript->SetUsage(ENiagaraScriptUsage::SystemSpawnScript)
861       Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
862       Записывает в SystemScriptSource значение NiagaraModule.GetEditorOnlyDataUtilities().CreateDefaultScriptSource(this)
863       Вызывает SystemSpawnScript->SetLatestSource(SystemScriptSource)
865     Иначе
867       Записывает в SystemScriptSource значение SystemSpawnScript->GetLatestSource()
869     Вызывает AllSystemScripts.Add(SystemSpawnScript)
871     Если (SystemUpdateScript == nullptr)
873       Записывает в SystemUpdateScript значение NewObject<UNiagaraScript>(this, "SystemUpdateScript", RF_Transactional)
874       Вызывает SystemUpdateScript->SetUsage(ENiagaraScriptUsage::SystemUpdateScript)
875       Вызывает SystemUpdateScript->SetLatestSource(SystemScriptSource)
877     Вызывает AllSystemScripts.Add(SystemUpdateScript)
880     Вызывает PostLoadDefinitionsSubscriptions( MakeWeakObjectPtr(this), [](UObject* ObjectOwner) -> TArray<INiagaraParameterDefinitionsSubscriber*> { TArray<INiagaraParameterDefinitionsSubscriber*> OutArray; if (UNiagaraSystem* Owner = Cast<UNiagaraSystem>(ObjectOwner)) { OutArray.Add(Owner); } return OutArray; } )
893     Если (UNiagaraEmitter::GetForceCompileOnLoad())
895       Вызывает ForceGraphToRecompileOnNextCheck()
896       Вызывает UE_LOGF(LogNiagara, Log, "System %ls being rebuilt because UNiagaraEmitter::GetForceCompileOnLoad() == true.", *GetPathName())
899     Если (EmitterCompiledData.Num() == 0 || EmitterCompiledData[0]->DataSetCompiledData.Variables.Num() == 0)
901       Вызывает InitEmitterCompiledData()
904     Если (SystemCompiledData.InstanceParamStore.ReadParameterVariables().Num() == 0 ||SystemCompiledData.DataSetCompiledData.Variables.Num() == 0)
906       Вызывает InitSystemCompiledData()
909     Вызывает ResolveRequiresScripts()
913 Если ( FPlatformProperties::RequiresCookedData() )
915   Записывает в bIsValidCached значение IsValidInternal()
916   Записывает в bIsReadyToRunCached значение IsReadyToRunInternal()
919 Вызывает ResolveScalabilitySettings()
921 Вызывает ComputeEmittersExecutionOrder()
923 Вызывает ComputeRenderersDrawOrder()
925 Вызывает CacheFromCompiledData()
928 Вызывает UpdateDITickFlags()
929 Вызывает UpdateHasGPUEmitters()
932 Если (PoolPrimeSize > 0 && MaxPoolSize > 0)
934   Вызывает FNiagaraWorldManager::PrimePoolForAllWorlds(this)
937 Ветка препроцессора — #if WITH_EDITORONLY_DATA
939   Записывает в RequestCompileStatus значение ERequestCompileStatus::None
940   Если (GetOutermost()->HasAnyPackageFlags(EPackageFlags::PKG_Cooked) == false)
942     Объявляет — bool bSystemScriptsAreSynchronized = true;
943     Перебор — for (UNiagaraScript* SystemScript : AllSystemScripts)
945       Обновляет bSystemScriptsAreSynchronized операцией &= с SystemScript->AreScriptAndSourceSynchronized()
948     Объявляет — bool bEmitterScriptsAreSynchronized = true;
949     Перебор — for (FNiagaraEmitterHandle& EmitterHandle : EmitterHandles)
951       Если (EmitterHandle.GetIsEnabled() && EmitterHandle.GetEmitterData() && !EmitterHandle.GetEmitterData()->AreAllScriptAndSourcesSynchronized())
953         Записывает в bEmitterScriptsAreSynchronized значение false
957     Если (bSystemScriptsAreSynchronized == false && GEnableVerboseNiagaraChangeIdLogging)
959       Вызывает UE_LOGF(LogNiagara, Log, "System %ls being compiled because there were changes to a system script Change ID.", *GetPathName())
962     Если (bEmitterScriptsAreSynchronized == false && GEnableVerboseNiagaraChangeIdLogging)
964       Вызывает UE_LOGF(LogNiagara, Log, "System %ls being compiled because there were changes to an emitter script Change ID.", *GetPathName())
967     Если (bSystemScriptsAreSynchronized == false || bEmitterScriptsAreSynchronized == false)
969       Записывает в RequestCompileStatus значение ERequestCompileStatus::RequestPendingOnDemand
971       Если (NiagaraSystemPrivate::GMarkPackageDirtyWhenNotSynchronized && IsRunningCommandlet())
975         Вызывает Modify()
978       Объявляет — const bool CompileOnLoad = !GNiagaraOnDemandCompileEnabled || (!GIsEditor && GNiagaraOnDemandCompileEnabled == 1);
980       Если (CompileOnLoad)
982         Вызывает RequestCompile(false)
987   Если (bUpdateTagsAfterLoad)
989     Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
991       Вызывает AssetRegistry->AssetUpdateTags(this, EAssetRegistryTagsCaller::FullUpdate)
```

<a id="sym-375011"></a>

## UNiagaraSystem::UpdateSystemAfterLoad::__anon857f16da0802

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 883 · function

```
TArray<INiagaraParameterDefinitionsSubscriber * > UNiagaraSystem::UpdateSystemAfterLoad::__anon857f16da0802(UObject* ObjectOwner)
```

Лямбда AST · строки 883–890

```
882 Захват лямбды — []
884 Объявляет — TArray<INiagaraParameterDefinitionsSubscriber*> OutArray;
885 Если (UNiagaraSystem* Owner = Cast<UNiagaraSystem>(ObjectOwner))
887   Вызывает OutArray.Add(Owner)
889 Возвращает OutArray
```

<a id="sym-375012"></a>

## UNiagaraSystem::GraphSourceChanged

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 999 · function

```
void UNiagaraSystem::GraphSourceChanged()
```

Передаёт управление InvalidateCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 999–1002

```
1001 Вызывает InvalidateCachedData()
```

<a id="sym-375013"></a>

## UNiagaraSystem::UsesScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1004 · function

```
bool UNiagaraSystem::UsesScript(const UNiagaraScript * Script) const
```

AST · строки 1004–1023

```
1006 Вызывает EnsureFullyLoaded()
1007 Если (SystemSpawnScript == Script || SystemUpdateScript == Script)
1010   Возвращает true
1013 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
1015   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
1016   Если (EmitterData && EmitterData->UsesScript(Script))
1018     Возвращает true
1022 Возвращает false
```

<a id="sym-375014"></a>

## UNiagaraSystem::ReportAnalyticsData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1025 · function

```
void UNiagaraSystem::ReportAnalyticsData(bool bIsCooking)
```

AST · строки 1025–1143

```
1027 Если (FEngineAnalytics::IsAvailable() && IsAsset() && (bIsCooking == false || GNiagaraReportOnCook))
1029   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1030   Вызывает Attributes.Emplace(TEXT("FromCook"), bIsCooking)
1031   Вызывает Attributes.Emplace(TEXT("EmitterCount"), EmitterHandles.Num())
1032   Вызывает Attributes.Emplace(TEXT("UserParameterCount"), GetExposedParameters().Num())
1033   Вызывает Attributes.Emplace(TEXT("IsNiagaraAsset"), NiagaraAnalytics::IsPluginAsset(this))
1034   Вызывает Attributes.Emplace(TEXT("AssetPathHash"), GetTypeHash(GetPathName()))
1037   Объявляет — TSet<UNiagaraDataInterface*> DataInterfaces;
1038   Объявляет — TArray<FString> DataInterfaceClasses;
1039   Вызывает FNiagaraDataInterfaceUtilities::ForEachDataInterface(this, [&](const FNiagaraDataInterfaceUtilities::FDataInterfaceUsageContext& UsageContext) -> bool { if (UsageContext.DataInterface && !DataInterfaces.Contains(UsageContext.DataInterface)) { DataInterfaces.Add(UsageContext.DataInterface); if (NiagaraAnalytics::IsPluginClass(UsageContext.DataInterface->GetClass())) { DataInterfaceClasses.AddUnique(UsageContext.DataInterface->GetClass()->GetName()); } } return true; })
1052   Вызывает DataInterfaceClasses.Sort()
1053   Вызывает Attributes.Emplace(TEXT("DataInterfaceCount"), DataInterfaces.Num())
1054   Вызывает Attributes.Emplace(TEXT("ExposedDataInterfaceCount"), GetExposedParameters().GetDataInterfaces().Num())
1055   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("DataInterfaces"), DataInterfaceClasses))
1058   Объявляет — int32 GpuCount = 0;
1059   Объявляет — int32 DisabledEmitters = 0;
1060   Объявляет — int32 StatelessEmitters = 0;
1061   Объявляет — int32 RendererCount = 0;
1062   Объявляет — int32 CustomRendererCount = 0;
1063   Объявляет — int32 DisabledRendererCount = 0;
1064   Объявляет — int32 ParentEmitterCount = 0;
1065   Объявляет — int32 ScratchPadCount = ScratchPadScripts.Num();
1066   Объявляет — TArray<FString> ParentEmitters;
1067   Объявляет — FNiagaraScriptSourceAnalytics ScriptAnalytics;
1068   Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
1070     Если (!Handle.GetIsEnabled())
1072       Операция — DisabledEmitters++
1074     Если (Handle.GetEmitterMode() == ENiagaraEmitterMode::Stateless)
1076       Операция — StatelessEmitters++
1078     Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetInstance().GetEmitterData())
1080       Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
1082         Операция — GpuCount++
1085       Если (EmitterData->GraphSource && Handle.GetIsEnabled())
1087         Вызывает EmitterData->GraphSource->ReportAnalyticsData(ScriptAnalytics)
1088         Вызывает EmitterData->ForEachRenderer([&](UNiagaraRendererProperties* Renderer) { RendererCount++; if (Renderer && !Renderer->GetIsEnabled()) { DisabledRendererCount++; } if (Renderer && !NiagaraAnalytics::IsPluginClass(Renderer->GetClass())) { CustomRendererCount++; } })
1100         Обновляет ScratchPadCount операцией += с EmitterData->ScratchPads->Scripts.Num()
1102         Если (EmitterData->GetParent().GetEmitterData())
1104           Операция — ParentEmitterCount++
1105           Если (NiagaraAnalytics::IsPluginAsset(EmitterData->GetParent().Emitter))
1107             Объявляет — FNiagaraAssetVersion AssetVersion = EmitterData->GetParent().GetEmitterData()->Version;
1108             Вызывает ParentEmitters.AddUnique(FString::Format(TEXT("{0}:{1}.{2}"), {GetPathNameSafe(EmitterData->GetParent().Emitter->GetPackage()), AssetVersion.MajorVersion, AssetVersion.MinorVersion}))
1114   Вызывает ParentEmitters.Sort()
1115   Вызывает Attributes.Emplace(TEXT("TotalEmitters"), EmitterHandles.Num())
1116   Вызывает Attributes.Emplace(TEXT("ActiveGpuEmitters"), GpuCount)
1117   Вызывает Attributes.Emplace(TEXT("StatelessEmitters"), StatelessEmitters)
1118   Вызывает Attributes.Emplace(TEXT("DisabledEmitters"), DisabledEmitters)
1119   Вызывает Attributes.Emplace(TEXT("RendererCount"), RendererCount)
1120   Вызывает Attributes.Emplace(TEXT("CustomRendererCount"), CustomRendererCount)
1121   Вызывает Attributes.Emplace(TEXT("DisabledRendererCount"), DisabledRendererCount)
1122   Вызывает Attributes.Emplace(TEXT("ScratchPadCount"), ScratchPadCount)
1123   Вызывает Attributes.Emplace(TEXT("ParentEmitterCount"), ParentEmitterCount)
1124   Вызывает Attributes.Emplace(TEXT("ParentEmitters"), ParentEmitters)
1125   Вызывает Attributes.Emplace(TEXT("UsesEffectType"), GetEffectType() != nullptr)
1126   Вызывает Attributes.Emplace(TEXT("OverrideScalabilitySettings"), GetOverrideScalabilitySettings())
1127   Вызывает Attributes.Emplace(TEXT("UsesWarmup"), NeedsWarmup())
1130   Объявляет — UNiagaraScriptSourceBase* SystemScriptSource = SystemSpawnScript->GetLatestSource();
1131   Если (SystemSpawnScript && SystemScriptSource)
1133     Вызывает SystemScriptSource->ReportAnalyticsData(ScriptAnalytics)
1135   Объявляет — TArray<FString> UsedModules = ScriptAnalytics.UsedNiagaraModules.Array();
1136   Вызывает UsedModules.Sort()
1137   Вызывает Attributes.Emplace(TEXT("Script.ActiveModules"), ScriptAnalytics.ActiveModules)
1138   Вызывает Attributes.Emplace(TEXT("Script.DisabledModules"), ScriptAnalytics.DisabledModules)
1139   Вызывает Attributes.Emplace(TEXT("Script.UsedNiagaraModules"), UsedModules)
1141   Вызывает NiagaraAnalytics::RecordEvent(TEXT("System.Content"), Attributes)
```

<a id="sym-375015"></a>

## UNiagaraSystem::ReportAnalyticsData::__anon857f16da0902

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1040 · function

```
bool UNiagaraSystem::ReportAnalyticsData::__anon857f16da0902(const FNiagaraDataInterfaceUtilities::FDataInterfaceUsageContext& UsageContext)
```

Лямбда AST · строки 1040–1051

```
1039 Захват лямбды — [&]
1041 Если (UsageContext.DataInterface && !DataInterfaces.Contains(UsageContext.DataInterface))
1043   Вызывает DataInterfaces.Add(UsageContext.DataInterface)
1045   Если (NiagaraAnalytics::IsPluginClass(UsageContext.DataInterface->GetClass()))
1047     Вызывает DataInterfaceClasses.AddUnique(UsageContext.DataInterface->GetClass()->GetName())
1050 Возвращает true
```

<a id="sym-375016"></a>

## UNiagaraSystem::ReportAnalyticsData::__anon857f16da0a02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1089 · function

```
UNiagaraSystem::ReportAnalyticsData::__anon857f16da0a02(UNiagaraRendererProperties* Renderer)
```

Лямбда AST · строки 1089–1099

```
1088 Захват лямбды — [&]
1090 Операция — RendererCount++
1091 Если (Renderer && !Renderer->GetIsEnabled())
1093   Операция — DisabledRendererCount++
1095 Если (Renderer && !NiagaraAnalytics::IsPluginClass(Renderer->GetClass()))
1097   Операция — CustomRendererCount++
```

<a id="sym-375017"></a>

## UNiagaraSystem::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1145 · function

```
bool UNiagaraSystem::UsesEmitter(UNiagaraEmitterBase * Emitter) const
```

AST · строки 1145–1159

```
1147 Если (!Emitter)
1149   Возвращает false
1151 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
1153   Если (EmitterHandle.UsesEmitter(*Emitter))
1155     Возвращает true
1158 Возвращает false
```

<a id="sym-375018"></a>

## UNiagaraSystem::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1161 · function

```
bool UNiagaraSystem::UsesEmitter(const FVersionedNiagaraEmitter & VersionedEmitter) const
```

AST · строки 1161–1175

```
1163 Если (!VersionedEmitter.Emitter)
1165   Возвращает false
1167 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
1169   Если (EmitterHandle.UsesEmitter(VersionedEmitter))
1171     Возвращает true
1174 Возвращает false
```

<a id="sym-375019"></a>

## UNiagaraSystem::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1177 · function

```
bool UNiagaraSystem::UsesEmitter(const FVersionedNiagaraEmitterBase & VersionedEmitter) const
```

AST · строки 1177–1191

```
1179 Если (!VersionedEmitter.Emitter)
1181   Возвращает false
1183 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
1185   Если (EmitterHandle.UsesEmitter(VersionedEmitter))
1187     Возвращает true
1190 Возвращает false
```

<a id="sym-375020"></a>

## UNiagaraSystem::RequestCompileForEmitter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1193 · function

```
void UNiagaraSystem::RequestCompileForEmitter(const FVersionedNiagaraEmitter & InEmitter)
```

AST · строки 1193–1203

```
1195 Цикл — for (TObjectIterator<UNiagaraSystem> It; It; ++It)
1197   Объявляет — UNiagaraSystem* Sys = *It;
1198   Если (Sys && Sys->UsesEmitter(InEmitter))
1200     Вызывает Sys->RequestCompile(false)
```

<a id="sym-375021"></a>

## UNiagaraSystem::RecomputeExecutionOrderForEmitter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1205 · function

```
void UNiagaraSystem::RecomputeExecutionOrderForEmitter(const FVersionedNiagaraEmitter & InEmitter)
```

AST · строки 1205–1215

```
1207 Цикл — for (TObjectIterator<UNiagaraSystem> It; It; ++It)
1209   Объявляет — UNiagaraSystem* Sys = *It;
1210   Если (Sys && Sys->UsesEmitter(InEmitter))
1212     Вызывает Sys->ComputeEmittersExecutionOrder()
```

<a id="sym-375022"></a>

## UNiagaraSystem::RecomputeExecutionOrderForDataInterface

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1217 · function

```
void UNiagaraSystem::RecomputeExecutionOrderForDataInterface(class UNiagaraDataInterface * DataInterface)
```

AST · строки 1217–1234

```
1219 Если (UNiagaraEmitter* Emitter = DataInterface->GetTypedOuter<UNiagaraEmitter>())
1221   Вызывает RecomputeExecutionOrderForEmitter(FVersionedNiagaraEmitter(Emitter, Emitter->GetExposedVersion().VersionGuid))
1223 Иначе
1226   Цикл — for (TObjectIterator<UNiagaraSystem> It; It; ++It)
1228     Если ( UNiagaraSystem* Sys = *It )
1230       Вызывает Sys->ComputeEmittersExecutionOrder()
```

<a id="sym-375023"></a>

## UNiagaraSystem::GetPerformanceStateScopeMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1236 · function

```
ENiagaraPerformanceStateScopeMode UNiagaraSystem::GetPerformanceStateScopeMode() const
```

AST · строки 1236–1239

```
1238 Возвращает ENiagaraPerformanceStateScopeMode::Basic
```

<a id="sym-375024"></a>

## UNiagaraSystem::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1243 · function

```
void UNiagaraSystem::Serialize(FArchive & Ar)
```

AST · строки 1243–1305

```
1245 Вызывает Ar.UsingCustomVersion(FNiagaraCustomVersion::GUID)
1246 Если (Ar.CustomVer(FNiagaraCustomVersion::GUID) < FNiagaraCustomVersion::ChangeSystemDeterministicDefault)
1248   Записывает в bDeterminism значение true
1253 Объявляет — TArray<FVersionedNiagaraEmitter> TempVersionedEmitterStore;
1254 Если (NiagaraSystemPrivate::GCleanStatelessEmitterHandles && Ar.IsSaving() && Ar.IsCooking() && Ar.CookingTarget() && !Ar.CookingTarget()->HasEditorOnlyData())
1256   Вызывает TempVersionedEmitterStore.AddDefaulted(EmitterHandles.Num())
1257   Цикл — for (int32 i=0; i < EmitterHandles.Num(); ++i)
1259     Объявляет — FNiagaraEmitterHandle& Handle = EmitterHandles[i];
1260     Записывает в TempVersionedEmitterStore[i] значение Handle.GetInstance()
1261     Если ( Handle.GetEmitterMode() == ENiagaraEmitterMode::Stateless )
1263       Вызывает Handle.SetInstance(FVersionedNiagaraEmitter())
1268 Вызывает Super::Serialize(Ar)
1270 Если (TempVersionedEmitterStore.Num() > 0)
1272   Цикл — for (int32 i=0; i < EmitterHandles.Num(); ++i)
1274     Вызывает EmitterHandles[i].SetInstance(TempVersionedEmitterStore[i])
1276   Вызывает TempVersionedEmitterStore.Empty()
1279 Если (Ar.CustomVer(FNiagaraCustomVersion::GUID) >= FNiagaraCustomVersion::ChangeEmitterCompiledDataToSharedRefs)
1281   Объявляет — UScriptStruct* NiagaraEmitterCompiledDataStruct = FNiagaraEmitterCompiledData::StaticStruct();
1283   Объявляет — int32 EmitterCompiledDataNum = 0;
1284   Если (Ar.IsSaving())
1286     Записывает в EmitterCompiledDataNum значение EmitterCompiledData.Num()
1288   Операция — Ar << EmitterCompiledDataNum
1290   Если (Ar.IsLoading())
1293     Вызывает EmitterCompiledData.Reset()
1295   Цикл — for (int32 EmitterIndex = 0; EmitterIndex < EmitterCompiledDataNum; ++EmitterIndex)
1297     Если (Ar.IsLoading())
1299       Вызывает EmitterCompiledData.Add(MakeShared<FNiagaraEmitterCompiledData>())
1302     Вызывает NiagaraEmitterCompiledDataStruct->SerializeTaggedProperties(Ar, (uint8*)&ConstCastSharedRef<FNiagaraEmitterCompiledData>(EmitterCompiledData[EmitterIndex]).Get(), NiagaraEmitterCompiledDataStruct, nullptr)
```

<a id="sym-375025"></a>

## UNiagaraSystem::SetWarmupTime

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1307 · function

```
void UNiagaraSystem::SetWarmupTime(float InWarmupTime)
```

AST · строки 1307–1311

```
1309 Записывает в WarmupTime значение InWarmupTime
1310 Вызывает ResolveWarmupTickCount()
```

<a id="sym-375026"></a>

## UNiagaraSystem::SetWarmupTickDelta

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1313 · function

```
void UNiagaraSystem::SetWarmupTickDelta(float InWarmupTickDelta)
```

AST · строки 1313–1317

```
1315 Записывает в WarmupTickDelta значение InWarmupTickDelta
1316 Вызывает ResolveWarmupTickCount()
```

<a id="sym-375027"></a>

## UNiagaraSystem::ResolveWarmupTickCount

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1319 · function

```
void UNiagaraSystem::ResolveWarmupTickCount()
```

AST · строки 1319–1332

```
1322 Если (FMath::IsNearlyZero(WarmupTickDelta))
1324   Записывает в WarmupTickDelta значение 0.0f
1325   Записывает в WarmupTickCount значение 0
1327 Иначе
1329   Записывает в WarmupTickCount значение FMath::FloorToInt(WarmupTime / WarmupTickDelta)
1330   Записывает в WarmupTime значение WarmupTickDelta * WarmupTickCount
```

<a id="sym-375028"></a>

## UNiagaraSystem::PostRename

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1335 · function

```
void UNiagaraSystem::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 1335–1352

```
1337 Вызывает Super::PostRename(OldOuter, OldName)
1339 Ветка препроцессора — #if STATS
1340   Вызывает UpdateStatID()
1341   Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
1343     Если (UNiagaraEmitter* Emitter = Handle.GetInstance().Emitter)
1345       Вызывает Emitter->UpdateStatID()
1350   Объявляет — FNiagaraSystemUpdateContext UpdateCtx(this, true);
```

<a id="sym-375029"></a>

## UNiagaraSystem::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1354 · function

```
void UNiagaraSystem::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 1354–1371

```
1356 Вызывает Super::PreEditChange(PropertyThatWillChange)
1358 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraSystem, EffectType))
1360   Вызывает UpdateContext.SetDestroyOnAdd(true)
1361   Вызывает UpdateContext.Add(this, false)
```

<a id="sym-375030"></a>

## UNiagaraSystem::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1373 · function

```
void UNiagaraSystem::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1373–1415

```
1375 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1377 Если (PropertyChangedEvent.Property != nullptr)
1379   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraSystem, WarmupTickCount))
1382     Записывает в WarmupTime значение WarmupTickCount * WarmupTickDelta
1383     Вызывает ResolveWarmupTickCount()
1385   Иначе
1385     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraSystem, WarmupTime))
1387       Вызывает ResolveWarmupTickCount()
1389     Иначе
1389       Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraSystem, WarmupTickDelta))
1391         Вызывает ResolveWarmupTickCount()
1394 Иначе
1398   Вызывает ExposedParameters.PostGenericEditChange()
1401 Вызывает UpdateDITickFlags()
1402 Вызывает UpdateHasGPUEmitters()
1403 Вызывает ResolveScalabilitySettings()
1404 Вызывает OnScalabilityChanged().Broadcast()
1406 Вызывает UpdateContext.CommitUpdate()
1408 Объявляет — static FName SkipReset = TEXT("SkipSystemResetOnChange");
1409 Объявляет — bool bPropertyHasSkip = PropertyChangedEvent.Property && PropertyChangedEvent.Property->HasMetaData(SkipReset);
1410 Объявляет — bool bMemberHasSkip = PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->HasMetaData(SkipReset);
1411 Если (!bPropertyHasSkip && !bMemberHasSkip)
1413   Вызывает OnSystemPostEditChangeDelegate.Broadcast(this)
```

<a id="sym-375031"></a>

## UNiagaraSystem::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1418 · function

```
void UNiagaraSystem::PostLoad()
```

AST · строки 1418–1591

```
1420 Вызывает Super::PostLoad()
1422 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1425   Если (GNiagaraObjectNeedsLoadMode > 0)
1427     Объявляет — TArray<UObject*> ObjectReferences;
1428     Вызывает FReferenceFinder(ObjectReferences, this, false, true, true, true).FindReferences(this)
1430     Перебор — for (UObject* Dependency : ObjectReferences)
1432       Если (Dependency->HasAnyFlags(RF_NeedLoad))
1434         Вызывает UE_LOGF(LogNiagara, Log, "NiagaraSystem::PostLoad() - SubObject(%ls) RF_NeedLoad", *GetFullNameSafe(Dependency))
1437       Если (GNiagaraObjectNeedsLoadMode == 2)
1439         Вызывает Dependency->ConditionalPreload()
1447 Объявляет — static bool bLoadChecked = false;
1448 Если ( !bLoadChecked )
1451   Если ( ensure(IsInGameThread()) )
1453     Записывает в bLoadChecked значение true
1454     Вызывает FModuleManager::LoadModuleChecked<INiagaraModule>("Niagara")
1458 Вызывает ExposedParameters.PostLoad(this)
1459 Вызывает ExposedParameters.SanityCheckData()
1461 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1462   Вызывает EditorOnlyAddedParameters.PostLoad(this)
1463   Вызывает EditorOnlyAddedParameters.SanityCheckData()
1466 Вызывает SystemCompiledData.InstanceParamStore.PostLoad(this)
1468 Если (GIsEditor)
1470   Вызывает SetFlags(RF_Transactional)
1476 Объявляет — UPackage* PackageOuter = Cast<UPackage>(GetOuter());
1477 Если (PackageOuter != nullptr && HasAnyFlags(RF_Public | RF_Standalone))
1479   Объявляет — TArray<UObject*> ObjectsInPackage;
1480   Вызывает GetObjectsWithPackage(PackageOuter, ObjectsInPackage)
1481   Перебор — for (UObject* ObjectInPackage : ObjectsInPackage)
1483     Объявляет — UNiagaraEmitterBase* Emitter = Cast<UNiagaraEmitterBase>(ObjectInPackage);
1484     Если (Emitter != nullptr)
1486       Вызывает Emitter->ConditionalPostLoad()
1487       Вызывает Emitter->ClearFlags(RF_Standalone | RF_Public)
1492 Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
1493 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1494   Если (NiagaraVer < FNiagaraCustomVersion::PlatformScalingRefactor)
1496     Цикл — for (int32 DL = 0; DL < ScalabilityOverrides_DEPRECATED.Num(); ++DL)
1498       Объявляет — FNiagaraSystemScalabilityOverride& LegacyOverride = ScalabilityOverrides_DEPRECATED[DL];
1499       Объявляет — FNiagaraSystemScalabilityOverride& NewOverride = SystemScalabilityOverrides.Overrides.AddDefaulted_GetRef();
1500       Записывает в NewOverride значение LegacyOverride
1501       Записывает в NewOverride.Platforms значение FNiagaraPlatformSet(FNiagaraPlatformSet::CreateQualityLevelMask(DL))
1506 Если (NiagaraVer < FNiagaraCustomVersion::InitialOwnerVelocityFromActor)
1508   Записывает в bInitialOwnerVelocityFromActor значение false
1511 Перебор — for (FNiagaraSystemScalabilityOverride& Override : SystemScalabilityOverrides.Overrides)
1513   Вызывает Override.PostLoad(NiagaraVer)
1516 Ветка препроцессора — #if UE_EDITOR
1517   Вызывает ExposedParameters.RecreateRedirections()
1520 Перебор — for (FNiagaraEmitterHandle& EmitterHandle : EmitterHandles)
1522   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1523     Вызывает EmitterHandle.ConditionalPostLoad(NiagaraVer)
1524     Ветка препроцессора — #else
1525       Если (UNiagaraEmitterBase* NiagaraEmitter = EmitterHandle.GetEmitterBase())
1527         Вызывает NiagaraEmitter->ConditionalPostLoad()
1532 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1533   Вызывает FixupPositionUserParameters()
1535   Если (EditorData == nullptr)
1537     Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
1538     Записывает в EditorData значение NiagaraModule.GetEditorOnlyDataUtilities().CreateDefaultEditorData(this)
1540   Иначе
1542     Вызывает EditorData->PostLoadFromOwner(this)
1545   Если (EditorParameters == nullptr)
1547     Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
1548     Записывает в EditorParameters значение NiagaraModule.GetEditorOnlyDataUtilities().CreateDefaultEditorParameters(this)
1551   Если (bExposeToLibrary_DEPRECATED)
1553     Записывает в LibraryVisibility значение ENiagaraScriptLibraryVisibility::Unexposed
1556   Если (MessageKeyToMessageMap_DEPRECATED.IsEmpty() == false)
1558     Вызывает MessageStore.SetMessages(MessageKeyToMessageMap_DEPRECATED)
1559     Вызывает MessageKeyToMessageMap_DEPRECATED.Empty()
1564 Вызывает PostLoadScriptRuntimeData()
1567 Объявляет — auto ApplyPlatformSetRedirects = [](FNiagaraPlatformSet& PlatformSet) { PlatformSet.ApplyRedirects(); };
1571 Вызывает ForEachPlatformSet(ApplyPlatformSetRedirects)
1573 Ветка препроцессора — #if !WITH_EDITOR
1576   Вызывает UpdateSystemAfterLoad()
1579 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1580   Если (NiagaraVer < FNiagaraCustomVersion::UserAssetTagStorageInMetaData && AssetTags_DEPRECATED.Num() > 0)
1582     Вызывает INiagaraModule::Get().GetEditorOnlyDataUtilities().MoveUserAssetTagsToMetaData(this)
1586 Объявляет — const FNiagaraReadinessSettings& CurrentReadinessSettings = GetReadinessSettings();
1587 Если (CurrentReadinessSettings.PSOPrecacheSettings.bCacheOnLoad)
1589   Вызывает PrecacheAssetPSOs()
```

<a id="sym-375032"></a>

## UNiagaraSystem::PostLoad::__anon857f16da0b02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1568 · function

```
UNiagaraSystem::PostLoad::__anon857f16da0b02(FNiagaraPlatformSet& PlatformSet)
```

Лямбда AST · строки 1568–1570

```
1567 Захват лямбды — []
1569 Вызывает PlatformSet.ApplyRedirects()
```

<a id="sym-375033"></a>

## UNiagaraSystem::PostDuplicate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1593 · function

```
void UNiagaraSystem::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1593–1601

```
1595 Вызывает Super::PostDuplicate(bDuplicateForPIE)
1596 Ветка препроцессора — #if WITH_EDITOR
1599   Вызывает EnsureFullyLoaded()
```

<a id="sym-375034"></a>

## UNiagaraSystem::GetResourceSizeEx

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1603 · function

```
void UNiagaraSystem::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 1603–1631

```
1605 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
1607 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SystemScalabilityOverrides.Overrides.GetAllocatedSize())
1608 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(EmitterHandles.GetAllocatedSize())
1609 Если (const UScriptStruct* Struct = FVersionedNiagaraEmitterData::StaticStruct())
1611   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Struct->GetStructureSize() * EmitterHandles.Num())
1613 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(EmitterCompiledData.GetAllocatedSize())
1614 Если (const UScriptStruct* Struct = FNiagaraEmitterCompiledData::StaticStruct())
1616   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Struct->GetStructureSize() * EmitterCompiledData.Num())
1618 Если (const UScriptStruct* Struct = FNiagaraSystemCompiledData::StaticStruct())
1620   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Struct->GetStructureSize())
1622 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(EmitterExecutionOrder.GetAllocatedSize())
1623 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(RendererPostTickOrder.GetAllocatedSize())
1624 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(RendererCompletionOrder.GetAllocatedSize())
1625 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(RendererDrawOrder.GetAllocatedSize())
1626 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(EmitterExecutionStateAccessors.GetAllocatedSize())
1627 Если (StaticBuffers != nullptr)
1629   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(StaticBuffers->GetCpuFloatBuffer().Num() * sizeof(float))
```

<a id="sym-375035"></a>

## UNiagaraSystem::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1635 · function

```
void UNiagaraSystem::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 1635–1641

```
1637 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
1638 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraScratchPadContainer::StaticClass()))
1639 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/NiagaraEditor.NiagaraSystemEditorData")))
1640 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/NiagaraEditor.NiagaraEditorParametersAdapter")))
```

<a id="sym-375036"></a>

## UNiagaraSystem::PrecacheAssetPSOs

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1644 · function

```
void UNiagaraSystem::PrecacheAssetPSOs()
```

AST · строки 1644–1679

```
1646 Если (HasLaunchedPSOPrecaching() || (!IsComponentPSOPrecachingEnabled() && !IsResourcePSOPrecachingEnabled()))
1648   Завершает вызов без значения
1652 Объявляет — FNiagaraEmitterInstance* EmitterInstance = nullptr;
1654 Объявляет — FMaterialInterfacePSOPrecacheParamsList MaterialInterfacePSOPrecacheParamsList;
1655 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
1657   Если (!EmitterHandle.GetIsEnabled())
1659     Переходит к следующей итерации — continue;
1662   Вызывает EmitterHandle.ForEachEnabledRendererWithIndex( [&](const UNiagaraRendererProperties* Properties, int32 EmitterIndex) { Properties->CollectPSOPrecacheData(EmitterInstance, MaterialInterfacePSOPrecacheParamsList); } )
1670 Если (bRenderCustomDepth)
1672   Перебор — for (FMaterialInterfacePSOPrecacheParams& PrecacheParams : MaterialInterfacePSOPrecacheParamsList)
1674     Записывает в PrecacheParams.PSOPrecacheParams.bRenderCustomDepth значение bRenderCustomDepth
1678 Вызывает LaunchPSOPrecachingInternal(MaterialInterfacePSOPrecacheParamsList)
```

<a id="sym-375037"></a>

## UNiagaraSystem::PrecacheAssetPSOs::__anon857f16da0c02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1664 · function

```
UNiagaraSystem::PrecacheAssetPSOs::__anon857f16da0c02(const UNiagaraRendererProperties* Properties, int32 EmitterIndex)
```

Лямбда AST · строки 1664–1666

```
1663 Захват лямбды — [&]
1665 Вызывает Properties->CollectPSOPrecacheData(EmitterInstance, MaterialInterfacePSOPrecacheParamsList)
```

<a id="sym-375038"></a>

## UNiagaraSystem::GetEditorData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1683 · function

```
UNiagaraEditorDataBase * UNiagaraSystem::GetEditorData()
```

AST · строки 1683–1686

```
1685 Возвращает EditorData
```

<a id="sym-375039"></a>

## UNiagaraSystem::GetEditorData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1688 · function

```
const UNiagaraEditorDataBase * UNiagaraSystem::GetEditorData() const
```

AST · строки 1688–1691

```
1690 Возвращает EditorData
```

<a id="sym-375040"></a>

## UNiagaraSystem::GetEditorParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1693 · function

```
UNiagaraEditorParametersAdapterBase * UNiagaraSystem::GetEditorParameters()
```

AST · строки 1693–1696

```
1695 Возвращает EditorParameters
```

<a id="sym-375041"></a>

## UNiagaraSystem::ReferencesInstanceEmitter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1698 · function

```
bool UNiagaraSystem::ReferencesInstanceEmitter(const FVersionedNiagaraEmitter & Emitter) const
```

AST · строки 1698–1713

```
1700 Если (Emitter.Emitter == nullptr)
1702   Возвращает false
1705 Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
1707   Если (Emitter == Handle.GetInstance())
1709     Возвращает true
1712 Возвращает false
```

<a id="sym-375042"></a>

## UNiagaraSystem::GetEmitterHandles

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1716 · function

```
TArray<FNiagaraEmitterHandle> & UNiagaraSystem::GetEmitterHandles()
```

Границы Ctags · строки 1716–1719

```
1718 Возвращает EmitterHandles
```

<a id="sym-375043"></a>

## UNiagaraSystem::GetEmitterHandles

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1721 · function

```
const TArray<FNiagaraEmitterHandle> & UNiagaraSystem::GetEmitterHandles() const
```

Границы Ctags · строки 1721–1724

```
1723 Возвращает EmitterHandles
```

<a id="sym-375044"></a>

## UNiagaraSystem::AllowScalabilityForLocalPlayerFX

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1726 · function

```
bool UNiagaraSystem::AllowScalabilityForLocalPlayerFX() const
```

AST · строки 1726–1729

```
1728 Возвращает bAllowCullingForLocalPlayers
```

<a id="sym-375045"></a>

## UNiagaraSystem::IsReadyToRunInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1731 · function

```
bool UNiagaraSystem::IsReadyToRunInternal() const
```

AST · строки 1731–1806

```
1734 Если (!FApp::CanEverRender())
1736   Возвращает false
1739 Вызывает EnsureFullyLoaded()
1740 Если (!SystemSpawnScript || !SystemUpdateScript)
1742   Если (FPlatformProperties::RequiresCookedData())
1744     Вызывает UE_LOGF(LogNiagara, Warning, "%ls IsReadyToRunInternal() failed due to missing SystemScript.  Spawn[%ls] Update[%ls]", *GetFullName(), SystemSpawnScript ? *SystemSpawnScript->GetName() : TEXT("<none>"), SystemUpdateScript ? *SystemUpdateScript->GetName() : TEXT("<none>"))
1750   Возвращает false
1753 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1754   Если (HasOutstandingCompilationRequests())
1756     Возвращает false
1762   Если (EmitterHandles.Num() != EmitterCompiledData.Num())
1764     Возвращает false
1768 Если (SystemSpawnScript->IsScriptCompilationPending(false) || SystemUpdateScript->IsScriptCompilationPending(false))
1771   Возвращает false
1774 Объявляет — const int32 EmitterCount = EmitterHandles.Num();
1775 Цикл — for (int32 EmitterIt = 0; EmitterIt < EmitterCount; ++EmitterIt)
1777   Объявляет — const FNiagaraEmitterHandle& Handle = EmitterHandles[EmitterIt];
1778   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
1779   Если (EmitterData && !EmitterData->IsReadyToRun())
1781     Если (FPlatformProperties::RequiresCookedData())
1783       Вызывает UE_LOGF(LogNiagara, Warning, "%ls IsReadyToRunInternal() failed due to Emitter not being ready to run.  Emitter #%d - %ls", *GetFullName(), EmitterIt, Handle.GetInstance().Emitter ? *Handle.GetInstance().Emitter->GetUniqueEmitterName() : TEXT("<none>"))
1789     Возвращает false
1795 Если (SystemSpawnScript->GetVMExecutableData().Attributes != SystemUpdateScript->GetVMExecutableData().Attributes)
1797   Если (FPlatformProperties::RequiresCookedData())
1799     Вызывает UE_LOGF(LogNiagara, Warning, "%ls IsReadyToRunInternal() failed due to mismatch between System spawn and update script attributes.", *GetFullName())
1802   Возвращает false
1805 Возвращает true
```

<a id="sym-375046"></a>

## UNiagaraSystem::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1808 · function

```
bool UNiagaraSystem::IsReadyToRun() const
```

AST · строки 1808–1819

```
1810 Объявляет — const FNiagaraReadinessSettings& CurrentReadinessSettings = GetReadinessSettings();
1811 Если (CurrentReadinessSettings.PSOPrecacheSettings.DelayMode == ENiagaraSystemPSOPrecachingDelayMode::DelayActivation)
1813   Если (PSOPrecacheCompletionEvent.IsValid() && !PSOPrecacheCompletionEvent->IsComplete())
1815     Возвращает false
1818 Возвращает FPlatformProperties::RequiresCookedData() ? bIsReadyToRunCached : IsReadyToRunInternal()
```

<a id="sym-375047"></a>

## UNiagaraSystem::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1821 · function

```
void UNiagaraSystem::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 1821–1826

```
1823 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1824 Вызывает Super::GetAssetRegistryTags(OutTags)
1825 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-375048"></a>

## UNiagaraSystem::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1828 · function

```
void UNiagaraSystem::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1828–2055

```
1830 Если (!bFullyLoaded && !HasAnyFlags(RF_ClassDefaultObject))
1834   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1835     Записывает в bUpdateTagsAfterLoad значение true
1837   Вызывает Super::GetAssetRegistryTags(Context)
1838   Завершает вызов без значения
1841 Ветка препроцессора — #if WITH_EDITOR
1842   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_HasGPUEmitter, HasAnyGPUEmitters() ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1844   Объявляет — const float BoundsSize = float(FixedBounds.GetSize().GetMax());
1845   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_FixedBoundsSize, bFixedBounds ? FString::Printf(TEXT("%.2f"), BoundsSize) : FString(TEXT("None")), FAssetRegistryTag::TT_Numerical))
1847   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_NumEmitters, LexToString(EmitterHandles.Num()), FAssetRegistryTag::TT_Numerical))
1849   Объявляет — uint32 GPUSimsMissingFixedBounds = 0;
1852   Объявляет — uint32 NumActiveEmitters = 0;
1853   Объявляет — uint32 NumActiveRenderers = 0;
1854   Объявляет — uint32 NumActiveStatelessEmitters = 0;
1855   Объявляет — TArray<const UNiagaraRendererProperties*> ActiveRenderers;
1856   Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
1858     Если (!Handle.GetIsEnabled())
1860       Переходит к следующей итерации — continue;
1863     Операция — ++NumActiveEmitters
1865     Выбор ветви — switch ( Handle.GetEmitterMode() )
1867       Ветка ENiagaraEmitterMode::Standard
1869         Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
1872           Если (bFixedBounds == false && EmitterData->CalculateBoundsMode == ENiagaraEmitterCalculateBoundMode::Dynamic && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
1874             Операция — GPUSimsMissingFixedBounds++
1877           Перебор — for (const UNiagaraRendererProperties* Props : EmitterData->GetRenderers())
1879             Если (Props)
1881               Операция — NumActiveRenderers++
1882               Вызывает ActiveRenderers.Add(Props)
1886         Выходит из ближайшего цикла или switch — break;
1889       Ветка ENiagaraEmitterMode::Stateless
1891         Если (UNiagaraStatelessEmitter* StatelessEmitter = Handle.GetStatelessEmitter())
1893           Операция — ++NumActiveStatelessEmitters
1895           Перебор — for (const UNiagaraRendererProperties* Props : StatelessEmitter->GetRenderers())
1897             Если (Props)
1899               Операция — NumActiveRenderers++
1900               Вызывает ActiveRenderers.Add(Props)
1904         Выходит из ближайшего цикла или switch — break;
1907       Ветка default
1908         Вызывает checkNoEntry()
1909         Выходит из ближайшего цикла или switch — break;
1913   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_ActiveEmitters, LexToString(NumActiveEmitters), FAssetRegistryTag::TT_Numerical))
1914   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_ActiveRenderers, LexToString(NumActiveRenderers), FAssetRegistryTag::TT_Numerical))
1915   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_ActiveStatelessEmitters, LexToString(NumActiveStatelessEmitters), FAssetRegistryTag::TT_Numerical))
1916   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_GPUSimsMissingFixedBounds, LexToString(GPUSimsMissingFixedBounds), FAssetRegistryTag::TT_Numerical))
1917   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_EffectType, EffectType != nullptr ? EffectType->GetName() : FString(TEXT("None")), FAssetRegistryTag::TT_Alphabetical))
1918   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_WarmupTime, LexToString(WarmupTime), FAssetRegistryTag::TT_Numerical))
1919   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_HasOverrideScalabilityForSystem, bOverrideScalabilitySettings ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1920   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_HasDIsWithPostSimulateTick, bHasDIsWithPostSimulateTick ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1921   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_NeedsSortedSignificanceCull, bNeedsSortedSignificanceCull ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1924   Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
1925   Если (Settings)
1927     Объявляет — int32 NumQualityLevels = Settings->QualityLevels.Num();
1928     Объявляет — TArray<int32> QualityLevelsNumActive;
1929     Вызывает QualityLevelsNumActive.AddZeroed(NumQualityLevels)
1931     Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
1933       Если (!Handle.GetIsEnabled())
1935         Переходит к следующей итерации — continue;
1938       Цикл — for (int32 i = 0; i < NumQualityLevels; i++)
1940         Если ( Handle.IsEnabledOnEffectQualityLevel(i) )
1942           Операция — QualityLevelsNumActive[i]++
1947     Цикл — for (int32 i = 0; i < NumQualityLevels; i++)
1949       Объявляет — FString QualityLevelKey = Settings->QualityLevels[i].ToString() + TEXT("Emitters");
1950       Вызывает Context.AddTag(FAssetRegistryTag(*QualityLevelKey, LexToString(QualityLevelsNumActive[i]), FAssetRegistryTag::TT_Numerical))
1955   Объявляет — TMap<FName, uint32> NumericKeys;
1956   Объявляет — TMap<FName, FString> StringKeys;
1960   Объявляет — TArray<UClass*> RendererClasses;
1961   Вызывает GetDerivedClasses(UNiagaraRendererProperties::StaticClass(), RendererClasses)
1963   Перебор — for (UClass* RendererClass : RendererClasses)
1965     Объявляет — const UNiagaraRendererProperties* PropDefault = RendererClass->GetDefaultObject< UNiagaraRendererProperties>();
1966     Если (PropDefault)
1968       Вызывает PropDefault->GetAssetTagsForContext(this, FGuid(), ActiveRenderers, NumericKeys, StringKeys)
1975   Объявляет — TArray<const UNiagaraDataInterface*> DataInterfaces;
1976   Объявляет — auto AddDIs = [&](UNiagaraScript* Script) { if (Script) { for (FNiagaraScriptDataInterfaceCompileInfo& Info : Script->GetVMExecutableData().DataInterfaceInfo) { UNiagaraDataInterface* DefaultDataInterface = Info.GetDefaultDataInterface(); DataInterfaces.AddUnique(DefaultDataInterface); } } };
1988   Вызывает AddDIs(SystemSpawnScript)
1989   Вызывает AddDIs(SystemUpdateScript)
1990   Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
1992     Если (Handle.GetIsEnabled())
1994       Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
1996         Объявляет — TArray<UNiagaraScript*> Scripts;
1997         Вызывает EmitterData->GetScripts(Scripts)
1998         Перебор — for (UNiagaraScript* Script : Scripts)
2000           Вызывает AddDIs(Script)
2006   Объявляет — TArray<UClass*> DIClasses;
2007   Вызывает GetDerivedClasses(UNiagaraDataInterface::StaticClass(), DIClasses)
2009   Перебор — for (UClass* DIClass : DIClasses)
2011     Объявляет — const UNiagaraDataInterface* PropDefault = DIClass->GetDefaultObject< UNiagaraDataInterface>();
2012     Если (PropDefault)
2014       Вызывает PropDefault->GetAssetTagsForContext(this, FGuid(), DataInterfaces, NumericKeys, StringKeys)
2017   Вызывает Context.AddTag(FAssetRegistryTag(NiagaraSystemPrivate::NAME_ActiveDIs, LexToString(DataInterfaces.Num()), FAssetRegistryTag::TT_Numerical))
2022   Объявляет — auto NumericIter = NumericKeys.CreateConstIterator();
2023   Цикл с условием — while (NumericIter)
2026     Вызывает Context.AddTag(FAssetRegistryTag(NumericIter.Key(), LexToString(NumericIter.Value()), FAssetRegistryTag::TT_Numerical))
2027     Операция — ++NumericIter
2030   Объявляет — auto StringIter = StringKeys.CreateConstIterator();
2031   Цикл с условием — while (StringIter)
2034     Вызывает Context.AddTag(FAssetRegistryTag(StringIter.Key(), LexToString(StringIter.Value()), FAssetRegistryTag::TT_Alphabetical))
2035     Операция — ++StringIter
2051   Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
2052   Вызывает Context.AddTag(NiagaraModule.GetEditorOnlyDataUtilities().CreateClassUsageAssetRegistryTag(this))
2054 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-375049"></a>

## UNiagaraSystem::GetAssetRegistryTags::__anon857f16da0d02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 1977 · function

```
UNiagaraSystem::GetAssetRegistryTags::__anon857f16da0d02(UNiagaraScript* Script)
```

Лямбда AST · строки 1977–1986

```
1976 Захват лямбды — [&]
1978 Если (Script)
1980   Перебор — for (FNiagaraScriptDataInterfaceCompileInfo& Info : Script->GetVMExecutableData().DataInterfaceInfo)
1982     Объявляет — UNiagaraDataInterface* DefaultDataInterface = Info.GetDefaultDataInterface();
1983     Вызывает DataInterfaces.AddUnique(DefaultDataInterface)
```

<a id="sym-375050"></a>

## UNiagaraSystem::GetAssetRegistryTagMetadata

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2058 · function

```
void UNiagaraSystem::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 2058–2128

```
2060 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
2062 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_ActiveEmitters, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("ActiveEmitters", "Active Emitters")) .SetTooltip(LOCTEXT("ActiveEmittersTooltip", "The number of active emitters in the system")) )
2068 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_ActiveRenderers, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("ActiveRenderers", "Active Renderers")) )
2073 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_ActiveStatelessEmitters, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("ActiveStatelessEmitters", "Active Lightweight Emitters")) )
2078 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_GPUSimsMissingFixedBounds, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("GPUSimsMissingFixedBounds", "GPU Sims Missing Fixed Bounds")) )
2083 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_EffectType, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("EffectType", "Effect Type")) )
2088 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_WarmupTime, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("WarmupTime", "Warmup Time")) )
2093 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_HasOverrideScalabilityForSystem, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("HasOverrideScalabilityForSystem", "Has Override Scalability For System")) )
2098 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_HasDIsWithPostSimulateTick, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("HasDIsWithPostSimulateTick", "Has DIs With Post Simulate Tick")) )
2103 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_NeedsSortedSignificanceCull, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("NeedsSortedSignificanceCull", "Needs Sorted Significance Cull")) )
2108 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_ActiveDIs, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("ActiveDIs", "Active DIs")) )
2113 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_HasGPUEmitter, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("HasGPUEmitter", "Has GPU Emitter")) )
2118 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_FixedBoundsSize, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("FixedBoundsSize", "Fixed Bounds Size")) )
2123 Вызывает OutMetadata.Add( NiagaraSystemPrivate::NAME_NumEmitters, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("NumEmitters", "Num Emitters")) )
```

<a id="sym-375051"></a>

## UNiagaraSystem::HasOutstandingCompilationRequests

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2130 · function

```
bool UNiagaraSystem::HasOutstandingCompilationRequests(bool bIncludingGPUShaders) const
```

AST · строки 2130–2165

```
2132 Если (NeedsRequestCompile())
2134   Возвращает true
2137 Если (ActiveCompilations.Num() > 0)
2139   Возвращает true
2144 Если (bIncludingGPUShaders)
2146   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
2148     Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData())
2150       Если (const UNiagaraScript* GPUComputeScript = EmitterData->GetGPUComputeScript())
2152         Если (const FNiagaraShaderScript* ShaderScript = GPUComputeScript->GetRenderThreadScript())
2154           Если (!ShaderScript->IsCompilationFinished())
2156             Возвращает true
2164 Возвращает false
```

<a id="sym-375052"></a>

## UNiagaraSystem::CompileRequestsShouldBlockGC

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2167 · function

```
bool UNiagaraSystem::CompileRequestsShouldBlockGC() const
```

AST · строки 2167–2178

```
2169 Перебор — for (const TUniquePtr<FNiagaraActiveCompilation>& ActiveCompilation : ActiveCompilations)
2171   Если (ActiveCompilation && ActiveCompilation->BlocksGarbageCollection())
2173     Возвращает true
2177 Возвращает false
```

<a id="sym-375053"></a>

## UNiagaraSystem::ComputeEmitterPriority

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2182 · function

```
bool UNiagaraSystem::ComputeEmitterPriority(int32 EmitterIdx,TArray<int32,TInlineAllocator<32>> & EmitterPriorities,const TBitArray<TInlineAllocator<32>> & EmitterDependencyGraph)
```

AST · строки 2182–2226

```
2185 Записывает в EmitterPriorities[EmitterIdx] значение 0
2187 Объявляет — int32 MaxPriority = 0;
2191 Объявляет — const int32 NumEmitters = EmitterHandles.Num();
2192 Объявляет — int32 DepStartIndex = EmitterIdx * NumEmitters;
2193 Объявляет — TConstSetBitIterator<TInlineAllocator<32>> DepIt(EmitterDependencyGraph, DepStartIndex);
2194 Цикл с условием — while (DepIt.GetIndex() < DepStartIndex + NumEmitters)
2196   Объявляет — int32 OtherEmitterIdx = DepIt.GetIndex() - DepStartIndex;
2199   Вызывает checkSlow(OtherEmitterIdx != EmitterIdx)
2201   Если (EmitterPriorities[OtherEmitterIdx] == 0)
2204     Возвращает false
2207   Если (EmitterPriorities[OtherEmitterIdx] < 0)
2210     Если (!ComputeEmitterPriority(OtherEmitterIdx, EmitterPriorities, EmitterDependencyGraph))
2212       Возвращает false
2216   Если (MaxPriority < EmitterPriorities[OtherEmitterIdx])
2218     Записывает в MaxPriority значение EmitterPriorities[OtherEmitterIdx]
2221   Операция — ++DepIt
2224 Записывает в EmitterPriorities[EmitterIdx] значение MaxPriority + 1
2225 Возвращает true
```

<a id="sym-375054"></a>

## UNiagaraSystem::FindEventDependencies

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2228 · function

```
void UNiagaraSystem::FindEventDependencies(FVersionedNiagaraEmitterData * EmitterData,TArray<FVersionedNiagaraEmitter> & Dependencies)
```

AST · строки 2228–2257

```
2230 Если (!EmitterData)
2232   Завершает вызов без значения
2235 Объявляет — const TArray<FNiagaraEventScriptProperties>& EventHandlers = EmitterData->GetEventHandlers();
2236 Перебор — for (const FNiagaraEventScriptProperties& Handler : EventHandlers)
2239   Если (!Handler.SourceEmitterID.IsValid())
2241     Переходит к следующей итерации — continue;
2245   Объявляет — FString SourceEmitterIDName = Handler.SourceEmitterID.ToString();
2246   Цикл — for (int EmitterIdx = 0; EmitterIdx < EmitterHandles.Num(); ++EmitterIdx)
2248     Объявляет — FName EmitterIDName = EmitterHandles[EmitterIdx].GetIdName();
2249     Если (EmitterIDName.ToString() == SourceEmitterIDName)
2252       Вызывает Dependencies.Add(EmitterHandles[EmitterIdx].GetInstance())
2253       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-375055"></a>

## UNiagaraSystem::FindDataInterfaceDependencies

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2259 · function

```
void UNiagaraSystem::FindDataInterfaceDependencies(const FGuid & EmitterHandleId,const UNiagaraScript * Script,TArray<FVersionedNiagaraEmitter> & Dependencies)
```

AST · строки 2259–2274

```
2261 Объявляет — const FNiagaraScriptRuntimeData* ScriptRuntimeData = GetScriptRuntimeData(FNiagaraScriptDataKey(EmitterHandleId, Script->GetUsage(), Script->GetUsageId())).Get();
2262 Если (ScriptRuntimeData == nullptr)
2264   Завершает вызов без значения
2267 Перебор — for (UNiagaraDataInterface* DataInterface : ScriptRuntimeData->GetExecutionReadyParameterStore()->GetDataInterfaces())
2269   Если (DataInterface != nullptr)
2271     Вызывает DataInterface->GetEmitterDependencies(this, Dependencies)
```

<a id="sym-375056"></a>

## UNiagaraSystem::ComputeEmittersExecutionOrder

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2280 · function

```
void UNiagaraSystem::ComputeEmittersExecutionOrder()
```

AST · строки 2280–2453

```
2282 Объявляет — const int32 NumEmitters = EmitterHandles.Num();
2284 Объявляет — TArray<int32, TInlineAllocator<32>> EmitterPriorities;
2285 Объявляет — TBitArray<TInlineAllocator<32>> EmitterDependencyGraph;
2287 Вызывает EmitterExecutionOrder.SetNum(NumEmitters)
2288 Вызывает EmitterPriorities.SetNum(NumEmitters)
2289 Вызывает EmitterDependencyGraph.Init(false, NumEmitters * NumEmitters)
2291 Объявляет — TArray<FVersionedNiagaraEmitter> EmitterDependencies;
2292 Вызывает EmitterDependencies.Reserve(3 * NumEmitters)
2294 Вызывает RendererPostTickOrder.Reset()
2295 Вызывает RendererCompletionOrder.Reset()
2297 Объявляет — bool bHasEmitterDependencies = false;
2298 Объявляет — uint32 SystemRendererIndex = 0;
2299 Цикл — for (int32 EmitterIdx = 0; EmitterIdx < NumEmitters; ++EmitterIdx)
2301   Объявляет — const FNiagaraEmitterHandle& EmitterHandle = EmitterHandles[EmitterIdx];
2303   Записывает в EmitterExecutionOrder[EmitterIdx].bStartNewOverlapGroup значение false
2304   Записывает в EmitterExecutionOrder[EmitterIdx].EmitterIndex значение EmitterIdx
2305   Записывает в EmitterPriorities[EmitterIdx] значение -1
2307   Если (!EmitterHandle.GetIsEnabled())
2309     Переходит к следующей итерации — continue;
2312   Вызывает EmitterDependencies.SetNum(0, EAllowShrinking::No)
2314   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
2315   Если (EmitterData)
2317     Перебор — for (const FNiagaraDataInterfaceEmitterBinding& EmitterBinding : EmitterData->EmitterDependencies)
2319       Объявляет — const FNiagaraEmitterHandle* ResolvedHandle = EmitterBinding.ResolveHandle(this, &EmitterHandle);
2320       Если (ResolvedHandle)
2322         Вызывает EmitterDependencies.Add(ResolvedHandle->GetInstance())
2326     Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim && EmitterData->GetGPUComputeScript())
2329       Вызывает FindDataInterfaceDependencies(EmitterHandle.GetId(), EmitterData->GetGPUComputeScript(), EmitterDependencies)
2331     Иначе
2335       Вызывает FindDataInterfaceDependencies(EmitterHandle.GetId(), EmitterData->SpawnScriptProps.Script, EmitterDependencies)
2336       Вызывает FindDataInterfaceDependencies(EmitterHandle.GetId(), EmitterData->UpdateScriptProps.Script, EmitterDependencies)
2337       Вызывает FindEventDependencies(EmitterData, EmitterDependencies)
2344     Цикл — for (int32 DepIdx = 0; DepIdx < EmitterDependencies.Num(); ++DepIdx)
2346       Цикл — for (int32 OtherEmitterIdx = 0; OtherEmitterIdx < NumEmitters; ++OtherEmitterIdx)
2348         Если (EmitterDependencies[DepIdx] == EmitterHandles[OtherEmitterIdx].GetInstance())
2350           Объявляет — const bool HasSourceEmitter = EmitterHandles[EmitterIdx].GetInstance().Emitter != nullptr;
2351           Объявляет — const bool HasDependentEmitter = EmitterHandles[OtherEmitterIdx].GetInstance().Emitter != nullptr;
2354           Если (HasSourceEmitter && !HasDependentEmitter)
2356             Вызывает UE_LOGF(LogNiagara, Error, "Emitter[%ls] depends on Emitter[%ls] which is not available (has scalability removed it during a cook?).", *EmitterHandles[EmitterIdx].GetName().ToString(), *EmitterHandles[OtherEmitterIdx].GetName().ToString())
2362           Если (EmitterIdx != OtherEmitterIdx)
2364             Вызывает EmitterDependencyGraph.SetRange(EmitterIdx * NumEmitters + OtherEmitterIdx, 1, true)
2365             Записывает в bHasEmitterDependencies значение true
2367           Выходит из ближайшего цикла или switch — break;
2374   Вызывает EmitterHandle.ForEachEnabledRendererWithIndex( [&](const UNiagaraRendererProperties* RendererProperties, int32 RendererIndex) { FNiagaraRendererExecutionIndex ExecutionIndex; ExecutionIndex.EmitterIndex = EmitterIdx; ExecutionIndex.EmitterRendererIndex = RendererIndex; ExecutionIndex.SystemRendererIndex = SystemRendererIndex; if (RendererProperties->NeedsSystemPostTick()) { RendererPostTickOrder.Add(ExecutionIndex); } if (RendererProperties->NeedsSystemCompletion()) { RendererCompletionOrder.Add(ExecutionIndex); } ++SystemRendererIndex; } )
2395 Если (bHasEmitterDependencies)
2397   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < NumEmitters; ++EmitterIdx)
2399     Если (EmitterPriorities[EmitterIdx] < 0)
2401       Если (!ComputeEmitterPriority(EmitterIdx, EmitterPriorities, EmitterDependencyGraph))
2403         Ветка препроцессора — #if WITH_EDITORONLY_DATA
2404           Объявляет — FName EmitterName = EmitterHandles[EmitterIdx].GetName();
2405           Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("CircularDependencyError", "Found circular dependency involving emitter '{0}' in system '{1}'. The execution order will be undefined."), FText::FromName(EmitterName), FText::FromString(GetName()));
2406           Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
2407           Объявляет — bool bAllowDismissal = true;
2408           Объявляет — UNiagaraMessageDataBase* ComputeEmitterExecutionOrderMessage = NiagaraModule.GetEditorOnlyDataUtilities().CreateWarningMessage( this, LOCTEXT("ComputeEmitterOrderError", "Error computing emitter execution order"), ErrorMessage, "Resolve Data Interfaces", bAllowDismissal);
2414           Вызывает MessageStore.AddMessage(ComputeEmitterExecutionOrderMessageId, ComputeEmitterExecutionOrderMessage)
2415           Если (MessageStore.IsMessageDismissed(ComputeEmitterExecutionOrderMessageId) == false)
2417             Вызывает UE_LOGF(LogNiagara, Log, "%ls", *ErrorMessage.ToString())
2420         Выходит из ближайшего цикла или switch — break;
2426   Вызывает Algo::StableSort(EmitterExecutionOrder, [&EmitterPriorities](FNiagaraEmitterExecutionIndex IdxA, FNiagaraEmitterExecutionIndex IdxB) { return EmitterPriorities[IdxA.EmitterIndex] < EmitterPriorities[IdxB.EmitterIndex]; })
2432   Объявляет — int32 PrevIdx = EmitterExecutionOrder[0].EmitterIndex;
2433   Цикл — for (int32 i = 1; i < EmitterExecutionOrder.Num(); ++i)
2435     Объявляет — int32 CurrentIdx = EmitterExecutionOrder[i].EmitterIndex;
2437     Вызывает checkSlow(EmitterPriorities[PrevIdx] <= EmitterPriorities[CurrentIdx])
2438     Если (EmitterPriorities[PrevIdx] != EmitterPriorities[CurrentIdx])
2440       Записывает в EmitterExecutionOrder[i].bStartNewOverlapGroup значение true
2442     Записывает в PrevIdx значение CurrentIdx
2448 Вызывает EmitterExecutionOrder.SetNum(Algo::StableRemoveIf(EmitterExecutionOrder, [this](FNiagaraEmitterExecutionIndex EmitterExecIdx) { const FNiagaraEmitterHandle& EmitterHandle = EmitterHandles[EmitterExecIdx.EmitterIndex]; return EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless ? EmitterHandle.GetStatelessEmitter() == nullptr : EmitterHandle.GetInstance().Emitter == nullptr; }))
```

<a id="sym-375057"></a>

## UNiagaraSystem::ComputeEmittersExecutionOrder::__anon857f16da0e02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2376 · function

```
UNiagaraSystem::ComputeEmittersExecutionOrder::__anon857f16da0e02(const UNiagaraRendererProperties* RendererProperties, int32 RendererIndex)
```

Лямбда AST · строки 2376–2391

```
2375 Захват лямбды — [&]
2377 Объявляет — FNiagaraRendererExecutionIndex ExecutionIndex;
2378 Записывает в ExecutionIndex.EmitterIndex значение EmitterIdx
2379 Записывает в ExecutionIndex.EmitterRendererIndex значение RendererIndex
2380 Записывает в ExecutionIndex.SystemRendererIndex значение SystemRendererIndex
2382 Если (RendererProperties->NeedsSystemPostTick())
2384   Вызывает RendererPostTickOrder.Add(ExecutionIndex)
2386 Если (RendererProperties->NeedsSystemCompletion())
2388   Вызывает RendererCompletionOrder.Add(ExecutionIndex)
2390 Операция — ++SystemRendererIndex
```

<a id="sym-375058"></a>

## UNiagaraSystem::ComputeEmittersExecutionOrder::__anon857f16da0f02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2426 · function

```
UNiagaraSystem::ComputeEmittersExecutionOrder::__anon857f16da0f02(FNiagaraEmitterExecutionIndex IdxA, FNiagaraEmitterExecutionIndex IdxB)
```

Лямбда AST · строки 2426–2426

```
2426 Захват лямбды — [&EmitterPriorities]
2426 Возвращает EmitterPriorities[IdxA.EmitterIndex] < EmitterPriorities[IdxB.EmitterIndex]
```

<a id="sym-375059"></a>

## UNiagaraSystem::ComputeEmittersExecutionOrder::__anon857f16da1002

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2449 · function

```
UNiagaraSystem::ComputeEmittersExecutionOrder::__anon857f16da1002(FNiagaraEmitterExecutionIndex EmitterExecIdx)
```

Лямбда AST · строки 2449–2452

```
2448 Захват лямбды — [this]
2450 Объявляет — const FNiagaraEmitterHandle& EmitterHandle = EmitterHandles[EmitterExecIdx.EmitterIndex];
2451 Возвращает EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless ? EmitterHandle.GetStatelessEmitter() == nullptr : EmitterHandle.GetInstance().Emitter == nullptr
```

<a id="sym-375060"></a>

## UNiagaraSystem::ComputeRenderersDrawOrder

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2455 · function

```
void UNiagaraSystem::ComputeRenderersDrawOrder()
```

AST · строки 2455–2489

```
2457 Операция — struct FSortInfo { FSortInfo(int32 InSortHint, int32 InRendererIdx) : SortHint(InSortHint), RendererIdx(InRendererIdx) {} int32 SortHint; int32 RendererIdx; }
2463 Объявляет — TArray<FSortInfo, TInlineAllocator<8>> RendererSortInfo;
2465 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : EmitterHandles)
2467   Если (!EmitterHandle.GetIsEnabled())
2469     Переходит к следующей итерации — continue;
2472   Вызывает EmitterHandle.ForEachEnabledRendererWithIndex( [&](const UNiagaraRendererProperties* Properties, int32 EmitterIndex) { RendererSortInfo.Emplace(Properties->SortOrderHint, RendererSortInfo.Num()); } )
2481 Вызывает RendererSortInfo.Sort([](const FSortInfo& A, const FSortInfo& B) { return A.SortHint < B.SortHint; })
2483 Вызывает RendererDrawOrder.Reset(RendererSortInfo.Num())
2485 Перебор — for (const FSortInfo& SortInfo : RendererSortInfo)
2487   Вызывает RendererDrawOrder.Add(SortInfo.RendererIdx)
```

<a id="sym-375061"></a>

## UNiagaraSystem::ComputeRenderersDrawOrder::FSortInfo::FSortInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2459 · function

```
UNiagaraSystem::ComputeRenderersDrawOrder::FSortInfo::FSortInfo(int32 InSortHint,int32 InRendererIdx)
```

AST · строки 2459–2459

```
2459 Инициализирует — : SortHint(InSortHint), RendererIdx(InRendererIdx)
2459 Пустое тело функции.
```

<a id="sym-375062"></a>

## UNiagaraSystem::ComputeRenderersDrawOrder::__anon857f16da1102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2474 · function

```
UNiagaraSystem::ComputeRenderersDrawOrder::__anon857f16da1102(const UNiagaraRendererProperties* Properties, int32 EmitterIndex)
```

Лямбда AST · строки 2474–2476

```
2473 Захват лямбды — [&]
2475 Вызывает RendererSortInfo.Emplace(Properties->SortOrderHint, RendererSortInfo.Num())
```

<a id="sym-375063"></a>

## UNiagaraSystem::ComputeRenderersDrawOrder::__anon857f16da1202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2481 · function

```
UNiagaraSystem::ComputeRenderersDrawOrder::__anon857f16da1202(const FSortInfo& A, const FSortInfo& B)
```

Лямбда AST · строки 2481–2481

```
2481 Захват лямбды — []
2481 Возвращает A.SortHint < B.SortHint
```

<a id="sym-375064"></a>

## UNiagaraSystem::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2491 · function

```
void UNiagaraSystem::CacheFromCompiledData()
```

AST · строки 2491–2636

```
2493 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2494 Объявляет — const FNiagaraDataSetCompiledData& SystemDataSet = SystemCompiledData.DataSetCompiledData;
2495 Объявляет — const UNiagaraSettings* NiagaraSettings = GetDefault<UNiagaraSettings>();
2497 Записывает в bNeedsAsyncOptimize значение true
2500 Вызывает StaticBuffers.Reset(new FNiagaraSystemStaticBuffers())
2503 Объявляет — static const FName NAME_System_ExecutionState = "System.ExecutionState";
2504 Вызывает SystemExecutionStateAccessor.Init(SystemDataSet, NAME_System_ExecutionState)
2507 Вызывает EmitterSpawnInfoAccessors.Reset()
2508 Вызывает EmitterExecutionStateAccessors.Reset()
2509 Вызывает EmitterSpawnInfoAccessors.SetNum(GetNumEmitters())
2512 Вызывает MaxDeltaTime.Reset()
2514 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2516   Если (FNiagaraSystemStateData* SystemStateData = SystemStateDataStruct.GetMutablePtr<FNiagaraSystemStateData>())
2518     Если (SystemStateData->ScriptResolver)
2520       Вызывает SystemStateData->ScriptResolver->ResolveData(*SystemStateData)
2525 Объявляет — FGraphEventArray PSOPrecacheEvents;
2527 Объявляет — FNameBuilder ExecutionStateNameBuilder;
2529 Цикл — for (int32 i=0; i < EmitterHandles.Num(); ++i)
2531   Объявляет — FNiagaraEmitterHandle& EmitterHandle = EmitterHandles[i];
2532   Объявляет — FNiagaraDataSetAccessor<ENiagaraExecutionState>& EmitterExecutionState = EmitterExecutionStateAccessors.AddDefaulted_GetRef();
2533   Если (!EmitterHandle.GetIsEnabled())
2535     Переходит к следующей итерации — continue;
2538   Если (EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Standard)
2540     Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData())
2543       Вызывает ExecutionStateNameBuilder.Reset()
2544       Операция — ExecutionStateNameBuilder << EmitterHandle.GetInstance().Emitter->GetUniqueEmitterName()
2545       Операция — ExecutionStateNameBuilder << TEXT(".ExecutionState")
2546       Объявляет — const FName ExecutionStateName(ExecutionStateNameBuilder);
2548       Вызывает EmitterExecutionState.Init(SystemDataSet, ExecutionStateName)
2551       Объявляет — const FNiagaraDataSetCompiledData* DataSetCompiledData = nullptr;
2552       Если (EmitterCompiledData.IsValidIndex(i))
2554         Перебор — for (const FName& SpawnName : EmitterCompiledData[i]->SpawnAttributes)
2556           Вызывает EmitterSpawnInfoAccessors[i].Emplace(SystemDataSet, SpawnName)
2559         Записывает в DataSetCompiledData значение &EmitterCompiledData[i]->DataSetCompiledData
2561         Если (NiagaraSettings->bLimitDeltaTime)
2563           Записывает в MaxDeltaTime значение MaxDeltaTime.IsSet() ? FMath::Min(MaxDeltaTime.GetValue(), NiagaraSettings->MaxDeltaTimePerTick) : NiagaraSettings->MaxDeltaTimePerTick
2566       Вызывает EmitterHandle.GetInstance().Emitter->ConditionalPostLoad()
2567       Вызывает EmitterData->CacheFromCompiledData(DataSetCompiledData, *EmitterHandle.GetInstance().Emitter, EmitterHandle.GetId())
2569       Вызывает PSOPrecacheEvents.Append(EmitterData->PrecacheComputePSOs(*EmitterHandle.GetInstance().Emitter))
2573   Иначе
2575     Вызывает ensure(EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless)
2576     Если (UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle.GetStatelessEmitter())
2578       Вызывает StatelessEmitter->CacheFromCompiledData()
2585 Если (PSOPrecacheEvents.Num() > 0)
2587   Вызывает DECLARE_CYCLE_STAT(TEXT("FNullGraphTask.NiagaraPSOPrecacheCompletion"), STAT_FNullGraphTask_NiagaraPSOPrecacheCompletion, STATGROUP_TaskGraphTasks)
2588   Записывает в PSOPrecacheCompletionEvent значение TGraphTask<FNullGraphTask>::CreateTask(&PSOPrecacheEvents, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(GET_STATID(STAT_FNullGraphTask_NiagaraPSOPrecacheCompletion), ENamedThreads::AnyThread)
2591   Объявляет — FGraphEventArray CompleteTaskPrereqs({ PSOPrecacheCompletionEvent });
2592   Вызывает TGraphTask<FNiagaraSystemNullCompletionTask>::CreateTask(&CompleteTaskPrereqs, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(this, &PSOPrecacheCompletionEvent)
2596 Объявляет — TMap<UNiagaraDataInterface*, FStaticBuffersCachingFlags> DataInterfaceToStaticCachingFlagsMap;
2597 Вызывает ForEachScriptWithOwningContext([this, &DataInterfaceToStaticCachingFlagsMap](const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script) { if (Script == nullptr) { return; } FVersionedNiagaraEmitterData* EmitterData = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetEmitterData() : nullptr; FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid(); bool bUsedByCPU = EmitterData == nullptr || EmitterData->SimTarget == ENiagaraSimTarget::CPUSim; bool bUsedByGPU = EmitterData != nullptr && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim; const FNiagaraScriptRuntimeData* ScriptRuntimeData = GetScriptRuntimeData(FNiagaraScriptDataKey(EmitterHandleId, Script->GetUsage(), Script->GetUsageId())).Get(); if (ScriptRuntimeData == nullptr) { return; } for (const FNiagaraScriptResolvedDataInterfaceInfo& DataInterfaceData : ScriptRuntimeData->GetResolvedDataInterfaces()) { if (UNiagaraDataInterface* DataInterface = DataInterfaceData.ResolvedDataInterface) { FStaticBuffersCachingFlags& CachingFlagsForDataInterface = DataInterfaceToStaticCachingFlagsMap.FindOrAdd(DataInterface); CachingFlagsForDataInterface.bIsUsedByCpu |= bUsedByCPU; CachingFlagsForDataInterface.bIsUsedByGpu |= bUsedByGPU; CachingFlagsForDataInterface.bIsExternalDataInterface |= DataInterfaceData.ResolvedVariable.IsInExternalNamespace(); } } })
2627 Перебор — for (const TPair<UNiagaraDataInterface*, FStaticBuffersCachingFlags>& DataInterfaceStaticCachingFlagsPair : DataInterfaceToStaticCachingFlagsMap)
2629   Объявляет — UNiagaraDataInterface* DataInterface = DataInterfaceStaticCachingFlagsPair.Key;
2630   Объявляет — const FStaticBuffersCachingFlags& StaticCachingFlags = DataInterfaceStaticCachingFlagsPair.Value;
2631   Вызывает DataInterface->CacheStaticBuffers(*StaticBuffers.Get(), StaticCachingFlags.bIsExternalDataInterface, StaticCachingFlags.bIsUsedByCpu, StaticCachingFlags.bIsUsedByGpu)
2635 Вызывает StaticBuffers->Finalize()
```

<a id="sym-375065"></a>

## UNiagaraSystem::CacheFromCompiledData::__anon857f16da1302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2598 · function

```
UNiagaraSystem::CacheFromCompiledData::__anon857f16da1302(const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script)
```

Лямбда AST · строки 2598–2625

```
2597 Захват лямбды — [this, &DataInterfaceToStaticCachingFlagsMap]
2599 Если (Script == nullptr)
2601   Завершает вызов без значения
2604 Объявляет — FVersionedNiagaraEmitterData* EmitterData = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetEmitterData() : nullptr;
2605 Объявляет — FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid();
2606 Объявляет — bool bUsedByCPU = EmitterData == nullptr || EmitterData->SimTarget == ENiagaraSimTarget::CPUSim;
2607 Объявляет — bool bUsedByGPU = EmitterData != nullptr && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim;
2609 Объявляет — const FNiagaraScriptRuntimeData* ScriptRuntimeData = GetScriptRuntimeData(FNiagaraScriptDataKey(EmitterHandleId, Script->GetUsage(), Script->GetUsageId())).Get();
2610 Если (ScriptRuntimeData == nullptr)
2612   Завершает вызов без значения
2615 Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& DataInterfaceData : ScriptRuntimeData->GetResolvedDataInterfaces())
2617   Если (UNiagaraDataInterface* DataInterface = DataInterfaceData.ResolvedDataInterface)
2619     Объявляет — FStaticBuffersCachingFlags& CachingFlagsForDataInterface = DataInterfaceToStaticCachingFlagsMap.FindOrAdd(DataInterface);
2620     Обновляет CachingFlagsForDataInterface.bIsUsedByCpu операцией |= с bUsedByCPU
2621     Обновляет CachingFlagsForDataInterface.bIsUsedByGpu операцией |= с bUsedByGPU
2622     Обновляет CachingFlagsForDataInterface.bIsExternalDataInterface операцией |= с DataInterfaceData.ResolvedVariable.IsInExternalNamespace()
```

<a id="sym-375066"></a>

## UNiagaraSystem::GetFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2638 · function

```
FBox UNiagaraSystem::GetFixedBounds() const
```

AST · строки 2638–2641

```
2640 Возвращает FixedBounds
```

<a id="sym-375067"></a>

## UNiagaraSystem::InitScriptCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2647 · function

```
void UNiagaraSystem::InitScriptCompiledData()
```

AST · строки 2647–2743

```
2649 Объявляет — UNiagaraScriptRuntimeCompiledDataEditorReference* OldScriptRuntimeCompiledData = ScriptRuntimeCompiledDataForEditor;
2650 Если (OldScriptRuntimeCompiledData != nullptr)
2652   Объявляет — TArray<FNiagaraScriptDataKey> ScriptsInUse;
2653   Перебор — for (TPair<FNiagaraScriptDataKey, TSharedPtr<FNiagaraScriptRuntimeData>>& ScriptKeyRuntimeDataPair : ScriptRuntimeDataMap)
2655     Если (ScriptKeyRuntimeDataPair.Value.IsValid())
2657       Вызывает ScriptsInUse.Add(ScriptKeyRuntimeDataPair.Key)
2661   Если (ScriptsInUse.Num() > 0)
2663     Вызывает StaleRuntimeCompiledDataForEditor.Add(OldScriptRuntimeCompiledData)
2664     Вызывает StaleRuntimeCompiledDataUsageMap.Add(FObjectKey(OldScriptRuntimeCompiledData)).Append(ScriptsInUse)
2667   Записывает в ScriptRuntimeCompiledDataForEditor значение nullptr
2668   Вызывает ScriptRuntimeDataMap.Empty()
2671 Записывает в ScriptRuntimeCompiledDataForEditor значение NewObject<UNiagaraScriptRuntimeCompiledDataEditorReference>(this)
2673 Объявляет — TArray<FText> ErrorMessages;
2674 Вызывает FNiagaraResolveDIHelpers::ResolveDIs(this, ScriptRuntimeCompiledDataForEditor->ScriptRuntimeCompiledDataMap, ErrorMessages)
2675 Если (ErrorMessages.Num() > 0)
2677   Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
2678   Объявляет — bool bAllowDismissal = true;
2679   Объявляет — UNiagaraMessageDataBase* ResolveDIsMessage = NiagaraModule.GetEditorOnlyDataUtilities().CreateWarningMessage( this, LOCTEXT("ResolveDIsError", "Resolving data interfaces generated errors"), FText::Join(FText::FromString("\n"), ErrorMessages), "Resolve Data Interfaces", bAllowDismissal);
2685   Вызывает MessageStore.AddMessage(ResolveDIsMessageId, ResolveDIsMessage)
2686   Если (MessageStore.IsMessageDismissed(ResolveDIsMessageId) == false)
2688     Вызывает UE_LOGF(LogNiagara, Warning, "Issues reported while resolving data interfaces for system %ls", *this->GetPathName())
2689     Перебор — for (const FText& ErrorMessage : ErrorMessages)
2691       Вызывает UE_LOGF(LogNiagara, Warning, "%ls", *ErrorMessage.ToString())
2695 Иначе
2697   Вызывает MessageStore.RemoveMessage(ResolveDIsMessageId)
2703 Вызывает ForEachScriptWithOwningContext( [&](const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script) { if (Script == nullptr || Script->GetCachedDefaultUObjects().Num() == 0) { return; } const FNiagaraParameterStore& InstanceParamStore = GetSystemCompiledData().InstanceParamStore; FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid(); FNiagaraScriptDataKey ScriptDataKey = FNiagaraScriptDataKey(EmitterHandleId, Script->GetUsage(), Script->GetUsageId()); FNiagaraScriptRuntimeCompiledData& ScriptRuntimeCompiledData = ScriptRuntimeCompiledDataForEditor->ScriptRuntimeCompiledDataMap.FindOrAdd(ScriptDataKey); ScriptRuntimeCompiledData.ResolvedUObjects.Empty(Script->GetCachedDefaultUObjects().Num()); for (const FNiagaraScriptUObjectCompileInfo& DefaultInfo : Script->GetCachedDefaultUObjects()) { const FNiagaraVariableBase ReadVariable(DefaultInfo.Variable.GetType(), DefaultInfo.RegisteredParameterMapRead); const bool bIsUserVariable = ReadVariable.IsInNameSpace(FNiagaraConstants::UserNamespaceString); for (const FName WriteName : DefaultInfo.RegisteredParameterMapWrites) { FNiagaraResolvedUObjectInfo& ResolvedInfo = ScriptRuntimeCompiledData.ResolvedUObjects.AddDefaulted_GetRef(); const FNiagaraVariableBase WriteVariable(DefaultInfo.Variable.GetType(), WriteName); ResolvedInfo.ReadVariableName = ReadVariable.GetName(); ResolvedInfo.ResolvedVariable = WriteVariable; if (bIsUserVariable) { ResolvedInfo.Object = InstanceParamStore.GetUObject(ReadVariable); } else { ResolvedInfo.Object = DefaultInfo.Object; } } } ScriptRuntimeCompiledData.ResolvedUObjects.Shrink(); })
```

<a id="sym-375068"></a>

## UNiagaraSystem::InitScriptCompiledData::__anon857f16da1402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2705 · function

```
UNiagaraSystem::InitScriptCompiledData::__anon857f16da1402(const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script)
```

Лямбда AST · строки 2705–2741

```
2704 Захват лямбды — [&]
2706 Если (Script == nullptr || Script->GetCachedDefaultUObjects().Num() == 0)
2708   Завершает вызов без значения
2711 Объявляет — const FNiagaraParameterStore& InstanceParamStore = GetSystemCompiledData().InstanceParamStore;
2713 Объявляет — FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid();
2714 Объявляет — FNiagaraScriptDataKey ScriptDataKey = FNiagaraScriptDataKey(EmitterHandleId, Script->GetUsage(), Script->GetUsageId());
2715 Объявляет — FNiagaraScriptRuntimeCompiledData& ScriptRuntimeCompiledData = ScriptRuntimeCompiledDataForEditor->ScriptRuntimeCompiledDataMap.FindOrAdd(ScriptDataKey);
2716 Вызывает ScriptRuntimeCompiledData.ResolvedUObjects.Empty(Script->GetCachedDefaultUObjects().Num())
2718 Перебор — for (const FNiagaraScriptUObjectCompileInfo& DefaultInfo : Script->GetCachedDefaultUObjects())
2720   Объявляет — const FNiagaraVariableBase ReadVariable(DefaultInfo.Variable.GetType(), DefaultInfo.RegisteredParameterMapRead);
2721   Объявляет — const bool bIsUserVariable = ReadVariable.IsInNameSpace(FNiagaraConstants::UserNamespaceString);
2723   Перебор — for (const FName WriteName : DefaultInfo.RegisteredParameterMapWrites)
2725     Объявляет — FNiagaraResolvedUObjectInfo& ResolvedInfo = ScriptRuntimeCompiledData.ResolvedUObjects.AddDefaulted_GetRef();
2726     Объявляет — const FNiagaraVariableBase WriteVariable(DefaultInfo.Variable.GetType(), WriteName);
2727     Записывает в ResolvedInfo.ReadVariableName значение ReadVariable.GetName()
2728     Записывает в ResolvedInfo.ResolvedVariable значение WriteVariable
2729     Если (bIsUserVariable)
2731       Записывает в ResolvedInfo.Object значение InstanceParamStore.GetUObject(ReadVariable)
2733     Иначе
2735       Записывает в ResolvedInfo.Object значение DefaultInfo.Object
2740 Вызывает ScriptRuntimeCompiledData.ResolvedUObjects.Shrink()
```

<a id="sym-375069"></a>

## UNiagaraSystem::InvalidateScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2745 · function

```
void UNiagaraSystem::InvalidateScriptRuntimeData()
```

Передаёт управление ScriptRuntimeDataMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2745–2748

```
2747 Вызывает ScriptRuntimeDataMap.Empty()
```

<a id="sym-375070"></a>

## UNiagaraSystem::PreSaveScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2750 · function

```
void UNiagaraSystem::PreSaveScriptRuntimeData(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 2750–2788

```
2752 Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
2753 Вызывает ForEachScriptWithOwningContext([this, &ObjectSaveContext, &TargetPlatform](const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script) { if (Script == nullptr) { return; } FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid(); FNiagaraScriptDataKey ScriptDataKey = FNiagaraScriptDataKey(EmitterHandleId, Script->GetUsage(), Script->GetUsageId()); const FNiagaraScriptRuntimeCompiledData* ScriptRuntimeCompiledData = ScriptRuntimeCompiledDataForEditor != nullptr ? ScriptRuntimeCompiledDataForEditor->ScriptRuntimeCompiledDataMap.Find(ScriptDataKey) : nullptr; if (ScriptRuntimeCompiledData == nullptr) { return; } if (ScriptRuntimeCompiledData->ValidateWithScript(*Script) == false) { Script->InvalidateCompileResults(TEXT("Failed to validate script compiled data during presave.")); return; } if (TargetPlatform != nullptr && TargetPlatform->RequiresCookedData()) { FNiagaraScriptRuntimeCookedData& ScriptCookedRuntimeData = ScriptRuntimeCookedDataMap.FindOrAdd(ScriptDataKey); ScriptCookedRuntimeData.Init(*Script, *ScriptRuntimeCompiledData); } })
2784 Если (TargetPlatform != nullptr && TargetPlatform->RequiresCookedData() == false)
2786   Вызывает ScriptRuntimeCookedDataMap.Empty()
```

<a id="sym-375071"></a>

## UNiagaraSystem::PreSaveScriptRuntimeData::__anon857f16da1502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2754 · function

```
UNiagaraSystem::PreSaveScriptRuntimeData::__anon857f16da1502(const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script)
```

Лямбда AST · строки 2754–2781

```
2753 Захват лямбды — [this, &ObjectSaveContext, &TargetPlatform]
2755 Если (Script == nullptr)
2757   Завершает вызов без значения
2760 Объявляет — FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid();
2761 Объявляет — FNiagaraScriptDataKey ScriptDataKey = FNiagaraScriptDataKey(EmitterHandleId, Script->GetUsage(), Script->GetUsageId());
2762 Объявляет — const FNiagaraScriptRuntimeCompiledData* ScriptRuntimeCompiledData = ScriptRuntimeCompiledDataForEditor != nullptr ? ScriptRuntimeCompiledDataForEditor->ScriptRuntimeCompiledDataMap.Find(ScriptDataKey) : nullptr;
2764 Если (ScriptRuntimeCompiledData == nullptr)
2766   Завершает вызов без значения
2770 Если (ScriptRuntimeCompiledData->ValidateWithScript(*Script) == false)
2772   Вызывает Script->InvalidateCompileResults(TEXT("Failed to validate script compiled data during presave."))
2773   Завершает вызов без значения
2776 Если (TargetPlatform != nullptr && TargetPlatform->RequiresCookedData())
2778   Объявляет — FNiagaraScriptRuntimeCookedData& ScriptCookedRuntimeData = ScriptRuntimeCookedDataMap.FindOrAdd(ScriptDataKey);
2779   Вызывает ScriptCookedRuntimeData.Init(*Script, *ScriptRuntimeCompiledData)
```

<a id="sym-375072"></a>

## UNiagaraSystem::UpdatePostCompileDIInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2792 · function

```
void UNiagaraSystem::UpdatePostCompileDIInfo()
```

AST с фрагментами · строки 2792–2853

```
2794 Записывает в bNeedsGPUContextInitForDataInterfaces значение false
2796 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
2798   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
2799   Если (EmitterHandle.GetIsEnabled() == false || EmitterData == nullptr)
2801     Переходит к следующей итерации — continue;
2803   Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
2805     Объявляет — UNiagaraScript* GPUScript = EmitterData->GetGPUComputeScript();
2806     Если (GPUScript)
2808       Объявляет — FNiagaraVMExecutableData& VMData = GPUScript->GetVMExecutableData();
2809       Если (VMData.IsValid() && VMData.bNeedsGPUContextInit)
2811         Записывает в bNeedsGPUContextInitForDataInterfaces значение true
2817 Объявляет — TSet<UNiagaraDataInterface*> ResolvedDataInterfaces;
2818 Если (ScriptRuntimeCookedDataMap.Num() > 0)
2820   Перебор — for (const TPair<FNiagaraScriptDataKey, FNiagaraScriptRuntimeCookedData>& ScriptRuntimeCookedDataPair : ScriptRuntimeCookedDataMap)
2822     Объявляет — const FNiagaraScriptRuntimeCookedData& ScriptRuntimeCookedData = ScriptRuntimeCookedDataPair.Value;
2823     Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDIInfo : ScriptRuntimeCookedData.CookedScriptRuntimeCompiledData.ResolvedDataInterfaces)
2825       Если (ResolvedDIInfo.ResolvedDataInterface)
2827         Вызывает ResolvedDataInterfaces.Add(ResolvedDIInfo.ResolvedDataInterface)
2832 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2833   Объявляет — else if (ScriptRuntimeCompiledDataForEditor != nullptr)
2835   Перебор — for (const TPair<FNiagaraScriptDataKey, FNiagaraScriptRuntimeCompiledData>& ScriptRuntimeCompiledDataPair : ScriptRuntimeCompiledDataForEditor->ScriptRuntimeCompiledDataMap)
2837     Объявляет — const FNiagaraScriptRuntimeCompiledData& ScriptRuntimeCompiledData = ScriptRuntimeCompiledDataPair.Value;
2838     Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDIInfo : ScriptRuntimeCompiledData.ResolvedDataInterfaces)
2840       Если (ResolvedDIInfo.ResolvedDataInterface)
2842         Вызывает ResolvedDataInterfaces.Add(ResolvedDIInfo.ResolvedDataInterface)
2849 Перебор — for (UNiagaraDataInterface* ResolvedDataInterface : ResolvedDataInterfaces)
2851   Вызывает ResolvedDataInterface->PostCompile(*this)
```

<a id="sym-375073"></a>

## UNiagaraSystem::UpdateDITickFlags

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2855 · function

```
void UNiagaraSystem::UpdateDITickFlags()
```

AST · строки 2855–2876

```
2857 Записывает в bHasDIsWithPostSimulateTick значение false
2858 Записывает в bAllDIsPostSimulateCanOverlapFrames значение true
2859 Записывает в bAllDIsPostStageCanOverlapTickGroups значение true
2861 Вызывает ForEachScriptWithRuntimeData([&](const UNiagaraScript* Script, const FNiagaraScriptRuntimeData* ScriptRuntimeData) { for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDataInterfaceData : ScriptRuntimeData->GetResolvedDataInterfaces()) { if(const UNiagaraDataInterface* ResolvedDataInterface = ResolvedDataInterfaceData.ResolvedDataInterface) { if (ResolvedDataInterface->HasPostSimulateTick()) { bHasDIsWithPostSimulateTick |= true; bAllDIsPostSimulateCanOverlapFrames &= ResolvedDataInterface->PostSimulateCanOverlapFrames(); } bAllDIsPostStageCanOverlapTickGroups &= ResolvedDataInterface->PostStageCanOverlapTickGroups(); } } })
```

<a id="sym-375074"></a>

## UNiagaraSystem::UpdateDITickFlags::__anon857f16da1602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2862 · function

```
UNiagaraSystem::UpdateDITickFlags::__anon857f16da1602(const UNiagaraScript* Script, const FNiagaraScriptRuntimeData* ScriptRuntimeData)
```

Лямбда AST · строки 2862–2875

```
2861 Захват лямбды — [&]
2863 Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDataInterfaceData : ScriptRuntimeData->GetResolvedDataInterfaces())
2865   Если (const UNiagaraDataInterface* ResolvedDataInterface = ResolvedDataInterfaceData.ResolvedDataInterface)
2867     Если (ResolvedDataInterface->HasPostSimulateTick())
2869       Обновляет bHasDIsWithPostSimulateTick операцией |= с true
2870       Обновляет bAllDIsPostSimulateCanOverlapFrames операцией &= с ResolvedDataInterface->PostSimulateCanOverlapFrames()
2872     Обновляет bAllDIsPostStageCanOverlapTickGroups операцией &= с ResolvedDataInterface->PostStageCanOverlapTickGroups()
```

<a id="sym-375075"></a>

## UNiagaraSystem::UpdateHasGPUEmitters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2878 · function

```
void UNiagaraSystem::UpdateHasGPUEmitters()
```

AST · строки 2878–2891

```
2880 Записывает в bHasAnyGPUEmitters значение 0
2881 Перебор — for (FNiagaraEmitterHandle& Handle : EmitterHandles)
2883   Если (Handle.GetIsEnabled())
2885     Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
2887       Обновляет bHasAnyGPUEmitters операцией |= с EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-375076"></a>

## UNiagaraSystem::PostLoadScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2893 · function

```
void UNiagaraSystem::PostLoadScriptRuntimeData()
```

AST · строки 2893–2930

```
2895 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2896   Вызывает ScriptRuntimeCookedDataMap.Empty()
2897   Ветка препроцессора — #else
2898     Вызывает ScriptRuntimeDataMap.Empty()
2899     Вызывает ForEachScriptWithOwningContext([this](const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script) { if (Script == nullptr) { return; } FNiagaraScriptDataKey ScriptDataKey = FNiagaraScriptDataKey(OwningEmitterHandle, *Script); FNiagaraScriptRuntimeCookedData* ScriptCookedRuntimeData = ScriptRuntimeCookedDataMap.Find(ScriptDataKey); if (ScriptCookedRuntimeData == nullptr) { return; } Script->ConditionalPostLoad(); ScriptCookedRuntimeData->CookedExecutionParameterStore.PostLoad(this); if (ScriptCookedRuntimeData->ValidateWithScript(*Script) == false) { Script->GetVMExecutableData().Reset(); return; } Script->RapidIterationParameters.Bind(&ScriptCookedRuntimeData->CookedExecutionParameterStore, &ScriptCookedRuntimeData->CookedRapidIterationBindings); ScriptCookedRuntimeData->CookedExecutionParameterStore.bInitialized = true; TSharedRef<FNiagaraScriptRuntimeCompiledDataHandle> RuntimeCompiledDataHandle = MakeShared<FNiagaraScriptRuntimeCompiledDataHandle>(ScriptCookedRuntimeData->CookedScriptRuntimeCompiledData); TSharedRef<FNiagaraScriptRuntimeTransientData> RuntimeTransientData = MakeShared<FNiagaraScriptRuntimeTransientData>(*Script, ScriptCookedRuntimeData->CookedScriptRuntimeCompiledData, ScriptCookedRuntimeData->CookedExecutionParameterStore); ScriptRuntimeDataMap.Add(ScriptDataKey, MakeShared<FNiagaraScriptRuntimeData>(RuntimeCompiledDataHandle, RuntimeTransientData)); })
```

<a id="sym-375077"></a>

## UNiagaraSystem::OnCompiledDataInterfaceChanged

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2934 · function

```
void UNiagaraSystem::OnCompiledDataInterfaceChanged()
```

AST · строки 2934–2940

```
2937 Вызывает InvalidateScriptRuntimeData()
2938 Вызывает UpdatePostCompileDIInfo()
2939 Вызывает UpdateDITickFlags()
```

<a id="sym-375078"></a>

## UNiagaraSystem::OnCompiledUObjectChanged

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2942 · function

```
void UNiagaraSystem::OnCompiledUObjectChanged()
```

Передаёт управление InvalidateScriptRuntimeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2942–2945

```
2944 Вызывает InvalidateScriptRuntimeData()
```

<a id="sym-375079"></a>

## UNiagaraSystem::IsValidInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2949 · function

```
bool UNiagaraSystem::IsValidInternal() const
```

AST · строки 2949–2982

```
2951 Если (!SystemSpawnScript || !SystemUpdateScript)
2953   Возвращает false
2956 Если ((!SystemSpawnScript->IsScriptCompilationPending(false) && !SystemSpawnScript->DidScriptCompilationSucceed(false)) || (!SystemUpdateScript->IsScriptCompilationPending(false) && !SystemUpdateScript->DidScriptCompilationSucceed(false)))
2959   Возвращает false
2962 Если (EmitterHandles.Num() == 0)
2964   Возвращает false
2967 Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
2969   Если (Handle.GetIsEnabled())
2971     Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
2973       Если (!EmitterData->IsValid() && EmitterData->IsAllowedByScalability())
2975         Возвращает false
2981 Возвращает true
```

<a id="sym-375080"></a>

## UNiagaraSystem::EnsureFullyLoaded

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2984 · function

```
void UNiagaraSystem::EnsureFullyLoaded() const
```

AST · строки 2984–2988

```
2986 Объявляет — UNiagaraSystem* System = const_cast<UNiagaraSystem*>(this);
2987 Вызывает System->UpdateSystemAfterLoad()
```

<a id="sym-375081"></a>

## UNiagaraSystem::CanObtainEmitterAttribute

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2990 · function

```
bool UNiagaraSystem::CanObtainEmitterAttribute(const FNiagaraVariableBase & InVarWithUniqueNameNamespace,FNiagaraTypeDefinition & OutBoundType) const
```

Возвращает результат CanObtainSystemAttribute с аргументами InVarWithUniqueNameNamespace, OutBoundType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2990–2993

```
2992 Возвращает CanObtainSystemAttribute(InVarWithUniqueNameNamespace, OutBoundType)
```

<a id="sym-375082"></a>

## UNiagaraSystem::CanObtainSystemAttribute

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 2995 · function

```
bool UNiagaraSystem::CanObtainSystemAttribute(const FNiagaraVariableBase & InVar,FNiagaraTypeDefinition & OutBoundType) const
```

AST · строки 2995–3010

```
2997 Если (SystemSpawnScript)
2999   Записывает в OutBoundType значение InVar.GetType()
3000   Объявляет — bool bContainsAttribute = SystemSpawnScript->GetVMExecutableData().Attributes.ContainsByPredicate(FNiagaraVariableMatch(OutBoundType, InVar.GetName()));
3001   Если (!bContainsAttribute && InVar.GetType() == FNiagaraTypeDefinition::GetPositionDef())
3004     Записывает в OutBoundType значение FNiagaraTypeDefinition::GetVec3Def()
3005     Записывает в bContainsAttribute значение SystemSpawnScript->GetVMExecutableData().Attributes.ContainsByPredicate(FNiagaraVariableMatch(OutBoundType, InVar.GetName()))
3007   Возвращает bContainsAttribute
3009 Возвращает false
```

<a id="sym-375083"></a>

## UNiagaraSystem::CanObtainUserVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3012 · function

```
bool UNiagaraSystem::CanObtainUserVariable(const FNiagaraVariableBase & InVar) const
```

AST · строки 3012–3015

```
3014 Возвращает ExposedParameters.IndexOf(InVar) != INDEX_NONE
```

<a id="sym-375084"></a>

## UNiagaraSystem::AddEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3019 · function

```
FNiagaraEmitterHandle UNiagaraSystem::AddEmitterHandle(UNiagaraEmitter & InEmitter,FName EmitterName,FGuid EmitterVersion)
```

AST · строки 3019–3032

```
3021 Объявляет — UNiagaraEmitter* NewEmitter = UNiagaraEmitter::CreateWithParentAndOwner(FVersionedNiagaraEmitter(&InEmitter, EmitterVersion), this, EmitterName, ~(RF_Public | RF_Standalone));
3022 Объявляет — FNiagaraEmitterHandle EmitterHandle(*NewEmitter, EmitterVersion);
3023 Если (InEmitter.bIsInheritable == false)
3025   Вызывает NewEmitter->DisableVersioning(EmitterVersion)
3026   Записывает в NewEmitter->TemplateAssetDescription значение FText()
3027   Вызывает NewEmitter->GetLatestEmitterData()->RemoveParent()
3029 Вызывает EmitterHandles.Add(EmitterHandle)
3030 Вызывает InvalidateCachedData()
3031 Возвращает EmitterHandle
```

<a id="sym-375085"></a>

## UNiagaraSystem::AddEmitterHandleDirect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3034 · function

```
void UNiagaraSystem::AddEmitterHandleDirect(FNiagaraEmitterHandle & EmitterHandle)
```

AST · строки 3034–3038

```
3036 Вызывает EmitterHandles.Add(EmitterHandle)
3037 Вызывает InvalidateCachedData()
```

<a id="sym-375086"></a>

## UNiagaraSystem::DuplicateEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3040 · function

```
FNiagaraEmitterHandle UNiagaraSystem::DuplicateEmitterHandle(const FNiagaraEmitterHandle & EmitterHandleToDuplicate,FName EmitterName)
```

AST · строки 3040–3060

```
3042 Объявляет — UNiagaraEmitter* DuplicateEmitter = EmitterHandleToDuplicate.GetInstance().Emitter ? UNiagaraEmitter::CreateAsDuplicate(*EmitterHandleToDuplicate.GetInstance().Emitter, EmitterName, *this) : nullptr;
3043 Объявляет — UNiagaraStatelessEmitter* DuplicateStatelessEmitter = EmitterHandleToDuplicate.GetStatelessEmitter() ? EmitterHandleToDuplicate.GetStatelessEmitter()->CreateAsDuplicate(EmitterName, *this) : nullptr;
3044 Если (DuplicateEmitter)
3046   Вызывает EmitterHandles.Emplace(*DuplicateEmitter, EmitterHandleToDuplicate.GetInstance().Version)
3048 Иначе
3050   Вызывает check(DuplicateStatelessEmitter)
3051   Вызывает EmitterHandles.Emplace(*DuplicateStatelessEmitter)
3054 Объявляет — FNiagaraEmitterHandle& NewHandle = EmitterHandles.Last();
3055 Вызывает NewHandle.SetIsEnabled(EmitterHandleToDuplicate.GetIsEnabled(), *this, false)
3056 Вызывает NewHandle.SetStatelessEmitter(DuplicateStatelessEmitter)
3057 Вызывает NewHandle.SetEmitterMode(*this, EmitterHandleToDuplicate.GetEmitterMode())
3058 Вызывает InvalidateCachedData()
3059 Возвращает NewHandle
```

<a id="sym-375087"></a>

## UNiagaraSystem::RemoveEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3062 · function

```
void UNiagaraSystem::RemoveEmitterHandle(const FNiagaraEmitterHandle & EmitterHandleToDelete)
```

AST · строки 3062–3067

```
3064 Объявляет — auto RemovePredicate = [&](const FNiagaraEmitterHandle& EmitterHandle) { return EmitterHandle.GetId() == EmitterHandleToDelete.GetId(); };
3065 Вызывает EmitterHandles.RemoveAll(RemovePredicate)
3066 Вызывает InvalidateCachedData()
```

<a id="sym-375088"></a>

## UNiagaraSystem::RemoveEmitterHandle::__anon857f16da1702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3064 · function

```
UNiagaraSystem::RemoveEmitterHandle::__anon857f16da1702(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 3064–3064

```
3064 Захват лямбды — [&]
3064 Возвращает EmitterHandle.GetId() == EmitterHandleToDelete.GetId()
```

<a id="sym-375089"></a>

## UNiagaraSystem::RemoveEmitterHandlesById

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3069 · function

```
void UNiagaraSystem::RemoveEmitterHandlesById(const TSet<FGuid> & HandlesToRemove)
```

AST · строки 3069–3083

```
3071 Цикл — for (auto It=EmitterHandles.CreateIterator(); It; ++It)
3073   Объявляет — const FNiagaraEmitterHandle& EmitterHandle = *It;
3074   Если (!HandlesToRemove.Contains(EmitterHandle.GetId()))
3076     Переходит к следующей итерации — continue;
3078   Вызывает It.RemoveCurrent()
3081 Вызывает InitEmitterCompiledData()
3082 Вызывает InvalidateCachedData()
```

<a id="sym-375090"></a>

## UNiagaraSystem::GetSystemSpawnScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3086 · function

```
UNiagaraScript * UNiagaraSystem::GetSystemSpawnScript()
```

AST · строки 3086–3089

```
3088 Возвращает SystemSpawnScript
```

<a id="sym-375091"></a>

## UNiagaraSystem::GetSystemUpdateScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3091 · function

```
UNiagaraScript * UNiagaraSystem::GetSystemUpdateScript()
```

AST · строки 3091–3094

```
3093 Возвращает SystemUpdateScript
```

<a id="sym-375092"></a>

## UNiagaraSystem::GetSystemSpawnScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3096 · function

```
const UNiagaraScript * UNiagaraSystem::GetSystemSpawnScript() const
```

AST · строки 3096–3099

```
3098 Возвращает SystemSpawnScript
```

<a id="sym-375093"></a>

## UNiagaraSystem::GetSystemUpdateScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3101 · function

```
const UNiagaraScript * UNiagaraSystem::GetSystemUpdateScript() const
```

AST · строки 3101–3104

```
3103 Возвращает SystemUpdateScript
```

<a id="sym-375094"></a>

## UNiagaraSystem::GetSystemStateData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3106 · function

```
const FNiagaraSystemStateData & UNiagaraSystem::GetSystemStateData() const
```

Границы Ctags · строки 3106–3111

```
3108 Объявляет — static const FNiagaraSystemStateData DefaultSystemStateData;
3109 Объявляет — const FNiagaraSystemStateData* SystemStateData = SystemStateDataStruct.GetPtr<const FNiagaraSystemStateData>();
3110 Возвращает SystemStateData ? *SystemStateData : DefaultSystemStateData
```

<a id="sym-375095"></a>

## UNiagaraSystem::GetSystemStateModeString

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3113 · function

```
const TCHAR * UNiagaraSystem::GetSystemStateModeString() const
```

AST · строки 3113–3121

```
3115 Объявляет — const FNiagaraSystemStateData& SystemStateData = GetSystemStateData();
3116 Если ( SystemStateData.bRunUpdateScript == false )
3118   Возвращает SystemStateData.bRunSpawnScript ? TEXT("[Fast-U]") : TEXT("[Fast-SU]")
3120 Возвращает nullptr
```

<a id="sym-375096"></a>

## UNiagaraSystem::KillAllActiveCompilations

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3125 · function

```
void UNiagaraSystem::KillAllActiveCompilations()
```

AST · строки 3125–3133

```
3127 Вызывает InvalidateActiveCompiles()
3128 Перебор — for (TUniquePtr<FNiagaraActiveCompilation>& ActiveCompilation : ActiveCompilations)
3130   Вызывает ActiveCompilation->Abort()
3132 Вызывает ActiveCompilations.Empty()
```

<a id="sym-375097"></a>

## UNiagaraSystem::GetIsolateEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3135 · function

```
bool UNiagaraSystem::GetIsolateEnabled() const
```

AST · строки 3135–3138

```
3137 Возвращает bIsolateEnabled
```

<a id="sym-375098"></a>

## UNiagaraSystem::SetIsolateEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3140 · function

```
void UNiagaraSystem::SetIsolateEnabled(bool bIsolate)
```

Выполняет присваивание bIsolateEnabled из bIsolate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3140–3143

```
3142 Записывает в bIsolateEnabled значение bIsolate
```

<a id="sym-375099"></a>

## UNiagaraSystem::OnSystemCompiled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3145 · function

```
UNiagaraSystem::FOnSystemCompiled & UNiagaraSystem::OnSystemCompiled()
```

Границы Ctags · строки 3145–3148

```
3147 Возвращает OnSystemCompiledDelegate
```

<a id="sym-375100"></a>

## UNiagaraSystem::OnSystemPostEditChange

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3150 · function

```
UNiagaraSystem::FOnSystemPostEditChange & UNiagaraSystem::OnSystemPostEditChange()
```

Границы Ctags · строки 3150–3153

```
3152 Возвращает OnSystemPostEditChangeDelegate
```

<a id="sym-375101"></a>

## UNiagaraSystem::OnScalabilityChanged

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3155 · function

```
UNiagaraSystem::FOnScalabilityChanged & UNiagaraSystem::OnScalabilityChanged()
```

Границы Ctags · строки 3155–3158

```
3157 Возвращает OnScalabilityChangedDelegate
```

<a id="sym-375102"></a>

## UNiagaraSystem::ForceGraphToRecompileOnNextCheck

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3160 · function

```
void UNiagaraSystem::ForceGraphToRecompileOnNextCheck()
```

AST · строки 3160–3173

```
3162 Вызывает check(SystemSpawnScript->GetLatestSource() == SystemUpdateScript->GetLatestSource())
3163 Вызывает SystemSpawnScript->GetLatestSource()->ForceGraphToRecompileOnNextCheck()
3165 Перебор — for (FNiagaraEmitterHandle Handle : EmitterHandles)
3167   Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
3169     Объявляет — UNiagaraScriptSourceBase* GraphSource = EmitterData->GraphSource;
3170     Вызывает GraphSource->ForceGraphToRecompileOnNextCheck()
```

<a id="sym-375103"></a>

## UNiagaraSystem::SetCompileForEdit

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3175 · function

```
void UNiagaraSystem::SetCompileForEdit(bool bNewCompileForEdit)
```

AST · строки 3175–3182

```
3177 Если (bNewCompileForEdit != bCompileForEdit)
3179   Записывает в bCompileForEdit значение bNewCompileForEdit
3180   Записывает в RequestCompileStatus значение ERequestCompileStatus::RequestPending
```

<a id="sym-375104"></a>

## UNiagaraSystem::WaitForCompilationComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3184 · function

```
void UNiagaraSystem::WaitForCompilationComplete(bool bIncludingGPUShaders,bool bShowProgress)
```

AST с фрагментами · строки 3184–3259

```
3186 Вызывает LLM_SCOPE(ELLMTag::Niagara)
3187 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForNiagaraCompilation)
3188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_ON_CHANNEL(*GetPathName(), NiagaraChannel)
3189 Фрагмент с неоднозначным синтаксисом — COOK_STAT(FScopedDurationTimer DurationTimer(NiagaraScriptCookStats::NiagaraSystemWaitForCompilationCompleteTime))
3189 Операция — ;
3191 Если (NeedsRequestCompile())
3193   Вызывает RequestCompile(false)
3197 Объявляет — TArray<FNiagaraShaderScript*, TInlineAllocator<16>> GPUScripts;
3198 Если (bIncludingGPUShaders)
3200   Перебор — for (FNiagaraEmitterHandle& EmitterHandle : EmitterHandles)
3202     Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData())
3204       Если (UNiagaraScript* GPUComputeScript = EmitterData->GetGPUComputeScript())
3206         Если (FNiagaraShaderScript* ShaderScript = GPUComputeScript->GetRenderThreadScript())
3208           Если (!ShaderScript->IsCompilationFinished())
3209             Вызывает GPUScripts.Add(ShaderScript)
3216 Объявляет — const int32 TotalCompiles = ActiveCompilations.Num() + GPUScripts.Num();
3217 Объявляет — FScopedSlowTask Progress(float(TotalCompiles), LOCTEXT("WaitingForCompile", "Waiting for compilation to complete"));
3218 Если (bShowProgress && TotalCompiles > 0)
3220   Вызывает Progress.MakeDialog()
3223 Объявляет — double StartTime = FPlatformTime::Seconds();
3224 Объявляет — double TimeLogThreshold = GNiagaraCompileWaitLoggingThreshold;
3225 Объявляет — uint32 NumLogIterations = GNiagaraCompileWaitLoggingTerminationCap;
3227 Цикл с условием — while (!ActiveCompilations.IsEmpty())
3229   Если (QueryCompileComplete(true))
3232     Вызывает Progress.EnterProgressFrame()
3235   Если (GIsAutomationTesting)
3237     Объявляет — double CurrentTime = FPlatformTime::Seconds();
3238     Объявляет — double DeltaTimeSinceLastLog = CurrentTime - StartTime;
3239     Если (DeltaTimeSinceLastLog > TimeLogThreshold)
3241       Записывает в StartTime значение CurrentTime
3242       Вызывает UE_LOGF(LogNiagara, Log, "Waiting for %f seconds > %ls", (float)DeltaTimeSinceLastLog, *GetPathNameSafe(this))
3243       Операция — NumLogIterations--
3246     Если (NumLogIterations == 0)
3248       Вызывает UE_LOGF(LogNiagara, Warning, "Timed out for compiling > %ls", *GetPathNameSafe(this))
3249       Выходит из ближайшего цикла или switch — break;
3254 Перебор — for (FNiagaraShaderScript* ShaderScript : GPUScripts)
3256   Вызывает Progress.EnterProgressFrame()
3257   Вызывает ShaderScript->FinishCompilation()
```

<a id="sym-375105"></a>

## UNiagaraSystem::WaitForCompilationComplete_SkipPendingOnDemand

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3261 · function

```
void UNiagaraSystem::WaitForCompilationComplete_SkipPendingOnDemand(bool bIncludingGPUShaders,bool bShowProgress)
```

AST · строки 3261–3267

```
3263 Если (RequestCompileStatus != ERequestCompileStatus::RequestPendingOnDemand)
3265   Вызывает WaitForCompilationComplete(bIncludingGPUShaders, bShowProgress)
```

<a id="sym-375106"></a>

## UNiagaraSystem::InvalidateActiveCompiles

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3269 · function

```
void UNiagaraSystem::InvalidateActiveCompiles()
```

AST · строки 3269–3275

```
3271 Перебор — for (TUniquePtr<FNiagaraActiveCompilation>& ActiveCompilation : ActiveCompilations)
3273   Вызывает ActiveCompilation->Invalidate()
```

<a id="sym-375107"></a>

## UNiagaraSystem::HasActiveCompilations

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3277 · function

```
bool UNiagaraSystem::HasActiveCompilations() const
```

AST · строки 3277–3280

```
3279 Возвращает !ActiveCompilations.IsEmpty()
```

<a id="sym-375108"></a>

## UNiagaraSystem::PollForCompilationComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3282 · function

```
bool UNiagaraSystem::PollForCompilationComplete(bool bFlushRequestCompile)
```

AST · строки 3282–3290

```
3284 Если (NeedsRequestCompile() && bFlushRequestCompile)
3286   Вызывает RequestCompile(false)
3289 Возвращает QueryCompileComplete(false)
```

<a id="sym-375109"></a>

## UNiagaraSystem::EvaluateCompileResultDependencies

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3292 · function

```
void UNiagaraSystem::EvaluateCompileResultDependencies() const
```

AST · строки 3292–3530

```
3294 Операция — struct FScriptCompileResultValidationInfo { UNiagaraEmitter* Emitter = nullptr; FNiagaraVMExecutableData* CompileResults = nullptr; TArray<int32> ParentIndices; bool bCompileResultStatusDirty = false; void ReEvaluateCompileStatus() { // Early out for invalid existing compile statuses. if (CompileResults->LastCompileStatus == ENiagaraScriptCompileStatus::NCS_BeingCreated) { ensureMsgf(false, TEXT("Encountered \"Being Created\" Compile Status when evaluating compile dependencies after compile! Compilation should be complete!")); return; } else if (CompileResults->LastCompileStatus == ENiagaraScriptCompileStatus::NCS_Dirty) { ensureMsgf(false, TEXT("Encountered \"Dirty\" Compile Status when evaluating compile dependencies after compile! Compilation should be complete!")); return; } // Tally warnings and errors. int32 NumErrors = 0; int32 NumWarnings = 0; for (const FNiagaraCompileEvent& Event : CompileResults->LastCompileEvents) { if (Event.Severity == FNiagaraCompileEventSeverity::Error) { NumErrors++; } else if (Event.Severity == FNiagaraCompileEventSeverity::Warning) { NumWarnings++; } } // Set last compile status based on error and warning count. if (NumErrors > 0) { CompileResults->LastCompileStatus = ENiagaraScriptCompileStatus::NCS_Error; } else if (NumWarnings > 0) { CompileResults->LastCompileStatus = ENiagaraScriptCompileStatus::NCS_UpToDateWithWarnings; } else { CompileResults->LastCompileStatus = ENiagaraScriptCompileStatus::NCS_UpToDate; } }; }
3347 Объявляет — TArray<FScriptCompileResultValidationInfo> ScriptCompilesToValidate;
3350 Объявляет — auto AddCompiledScriptForValidation = [&ScriptCompilesToValidate](UNiagaraScript* InScript, const TArray<int32>& InParentIndices, UNiagaraEmitter* InEmitter = nullptr)->int32 { FScriptCompileResultValidationInfo ValidationInfo = FScriptCompileResultValidationInfo(); ValidationInfo.CompileResults = &InScript->GetVMExecutableData(); TArray<FNiagaraCompileEvent>& CompileEvents = ValidationInfo.CompileResults->LastCompileEvents; for (int32 Idx = CompileEvents.Num() - 1; Idx > -1; --Idx) { const FNiagaraCompileEvent& Event = CompileEvents[Idx]; if (Event.Source == FNiagaraCompileEventSource::ScriptDependency) { CompileEvents.RemoveAt(Idx); ValidationInfo.bCompileResultStatusDirty = true; } } ValidationInfo.Emitter = InEmitter; ValidationInfo.ParentIndices = InParentIndices; return ScriptCompilesToValidate.Add(ValidationInfo); };
3370 Объявляет — int32 SystemSpawnScriptIdx = AddCompiledScriptForValidation(SystemSpawnScript, TArray<int32>());
3371 Объявляет — TArray<int32> SystemSpawnVisitOrder;
3372 Вызывает SystemSpawnVisitOrder.Add(SystemSpawnScriptIdx)
3374 Объявляет — int32 SystemUpdateScriptIdx = AddCompiledScriptForValidation(SystemUpdateScript, SystemSpawnVisitOrder);
3375 Объявляет — TArray<int32> SystemUpdateVisitOrder;
3376 Вызывает SystemUpdateVisitOrder.Add(SystemSpawnScriptIdx)
3377 Вызывает SystemUpdateVisitOrder.Add(SystemUpdateScriptIdx)
3390 Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
3392   Если (Handle.GetIsEnabled() && Handle.GetEmitterData())
3394     Объявляет — UNiagaraEmitter* Emitter = Handle.GetInstance().Emitter;
3395     Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
3397     Объявляет — const int32 EmitterSpawnScriptIdx = AddCompiledScriptForValidation(EmitterData->EmitterSpawnScriptProps.Script, SystemSpawnVisitOrder, Emitter);
3398     Объявляет — TArray<int32> EmitterSpawnVisitOrder = SystemSpawnVisitOrder;
3399     Объявляет — TArray<int32> EmitterUpdateVisitOrder = SystemUpdateVisitOrder;
3400     Вызывает EmitterSpawnVisitOrder.Add(EmitterSpawnScriptIdx)
3401     Вызывает EmitterUpdateVisitOrder.Add(EmitterSpawnScriptIdx)
3403     Объявляет — const int32 EmitterUpdateScriptIdx = AddCompiledScriptForValidation(EmitterData->EmitterUpdateScriptProps.Script, EmitterUpdateVisitOrder, Emitter);
3404     Вызывает EmitterUpdateVisitOrder.Add(EmitterUpdateScriptIdx)
3406     Объявляет — TArray<int32> ParticleSpawnVisitOrder = EmitterUpdateVisitOrder;
3407     Объявляет — TArray<int32> ParticleUpdateVisitOrder = ParticleSpawnVisitOrder;
3408     Объявляет — const int32 ParticleSpawnScriptIdx = AddCompiledScriptForValidation(EmitterData->SpawnScriptProps.Script, ParticleSpawnVisitOrder, Emitter);
3409     Вызывает ParticleSpawnVisitOrder.Add(ParticleSpawnScriptIdx)
3410     Вызывает ParticleUpdateVisitOrder.Add(ParticleSpawnScriptIdx)
3412     Объявляет — const int32 ParticleUpdateScriptIdx = AddCompiledScriptForValidation(EmitterData->UpdateScriptProps.Script, ParticleUpdateVisitOrder, Emitter);
3413     Вызывает ParticleUpdateVisitOrder.Add(ParticleUpdateScriptIdx)
3416     Если (EmitterData->UsesInterpolatedSpawning())
3418       Вызывает ParticleSpawnVisitOrder.Add(ParticleUpdateScriptIdx)
3421     Объявляет — const TArray<FNiagaraEventScriptProperties>& EventHandlerScriptProps = EmitterData->GetEventHandlers();
3422     Цикл — for (int32 i = 0; i < EventHandlerScriptProps.Num(); i++)
3424       Если (EventHandlerScriptProps[i].Script)
3426         Если (EventHandlerScriptProps[i].ExecutionMode == EScriptExecutionMode::SpawnedParticles)
3428           Вызывает AddCompiledScriptForValidation(EventHandlerScriptProps[i].Script, ParticleSpawnVisitOrder, Emitter)
3431         Иначе
3433           Вызывает AddCompiledScriptForValidation(EventHandlerScriptProps[i].Script, ParticleUpdateVisitOrder, Emitter)
3439     Объявляет — const TArray<UNiagaraSimulationStageBase*>& SimulationStages = EmitterData->GetSimulationStages();
3440     Объявляет — TArray<UNiagaraSimulationStageBase*> NonSpawnStages;
3441     Цикл — for (int32 i = 0; i < SimulationStages.Num(); i++)
3443       Если (SimulationStages[i] && SimulationStages[i]->Script)
3445         Если (SimulationStages[i]->bEnabled == false)
3447           Переходит к следующей итерации — continue;
3450         Объявляет — UNiagaraSimulationStageGeneric* GenericSimStage = Cast<UNiagaraSimulationStageGeneric>(SimulationStages[i]);
3451         Если (GenericSimStage && GenericSimStage->ExecuteBehavior == ENiagaraSimStageExecuteBehavior::OnSimulationReset)
3453           Объявляет — int32 LastSpawnStageIdx = AddCompiledScriptForValidation(SimulationStages[i]->Script, ParticleSpawnVisitOrder, Emitter);
3454           Вызывает ParticleSpawnVisitOrder.Add(LastSpawnStageIdx)
3455           Вызывает ParticleUpdateVisitOrder.Add(LastSpawnStageIdx)
3457         Иначе
3459           Вызывает NonSpawnStages.Add(SimulationStages[i])
3465     Цикл — for (int32 i = 0; i < NonSpawnStages.Num(); i++)
3467       Объявляет — int32 LastStageIdx = AddCompiledScriptForValidation(NonSpawnStages[i]->Script, ParticleUpdateVisitOrder, Emitter);
3468       Вызывает ParticleUpdateVisitOrder.Add(LastStageIdx)
3471     Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
3473       Вызывает AddCompiledScriptForValidation(EmitterData->GetGPUComputeScript(), ParticleUpdateVisitOrder, Emitter)
3479 Перебор — for (FScriptCompileResultValidationInfo& ValidationInfo : ScriptCompilesToValidate)
3481   Перебор — for (const FNiagaraCompileDependency& Dependency : ValidationInfo.CompileResults->ExternalDependencies)
3483     Объявляет — FNiagaraVariableBase TestVar = Dependency.DependentVariable;
3484     Вызывает ensure(TestVar.GetName() != NAME_None)
3485     Если (ValidationInfo.Emitter && Dependency.bDependentVariableFromCustomIterationNamespace == false)
3487       Объявляет — FName NewName = GetEmitterVariableAliasName(TestVar, ValidationInfo.Emitter);
3488       Вызывает TestVar.SetName(NewName)
3491     Объявляет — auto TestVarNameAndAssignableTypeMatchPred = [&TestVar](const FNiagaraVariableBase& ComparisonVar)->bool { return TestVar.GetName() == ComparisonVar.GetName() && FNiagaraUtilities::AreTypesAssignable(TestVar.GetType(), ComparisonVar.GetType()); };
3495     Объявляет — bool bDependencyMet = false;
3496     Перебор — for (const int32 TestIndex : ValidationInfo.ParentIndices)
3498       Если (ScriptCompilesToValidate.IsValidIndex(TestIndex) == false)
3500         Вызывает ensureMsgf(false, TEXT("Encountered invalid index into script compiles to validate when evaluating fail if not set dependencies!"))
3503       Объявляет — const FScriptCompileResultValidationInfo& TestInfo = ScriptCompilesToValidate[TestIndex];
3504       Если (TestVar.GetType().IsStatic() && TestInfo.CompileResults->StaticVariablesWritten.ContainsByPredicate(TestVarNameAndAssignableTypeMatchPred))
3506         Записывает в bDependencyMet значение true
3507         Выходит из ближайшего цикла или switch — break;
3509       Иначе
3509         Если (TestInfo.CompileResults->AttributesWritten.ContainsByPredicate(TestVarNameAndAssignableTypeMatchPred))
3511           Записывает в bDependencyMet значение true
3512           Выходит из ближайшего цикла или switch — break;
3515     Если (!bDependencyMet)
3517       Объявляет — FNiagaraCompileEvent LinkerErrorEvent( FNiagaraCVarUtilities::GetCompileEventSeverityForFailIfNotSet(), Dependency.LinkerErrorMessage, FString(), Dependency.NodeGuid, Dependency.PinGuid, Dependency.StackGuids, FNiagaraCompileEventSource::ScriptDependency);
3519       Вызывает ValidationInfo.CompileResults->LastCompileEvents.Add(LinkerErrorEvent)
3520       Записывает в ValidationInfo.bCompileResultStatusDirty значение true
3525   Если (ValidationInfo.bCompileResultStatusDirty)
3527     Вызывает ValidationInfo.ReEvaluateCompileStatus()
```

<a id="sym-375110"></a>

## UNiagaraSystem::EvaluateCompileResultDependencies::FScriptCompileResultValidationInfo::ReEvaluateCompileStatus

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3301 · function

```
void UNiagaraSystem::EvaluateCompileResultDependencies::FScriptCompileResultValidationInfo::ReEvaluateCompileStatus()
```

AST · строки 3301–3344

```
3304 Если (CompileResults->LastCompileStatus == ENiagaraScriptCompileStatus::NCS_BeingCreated)
3306   Вызывает ensureMsgf(false, TEXT("Encountered \"Being Created\" Compile Status when evaluating compile dependencies after compile! Compilation should be complete!"))
3307   Завершает вызов без значения
3309 Иначе
3309   Если (CompileResults->LastCompileStatus == ENiagaraScriptCompileStatus::NCS_Dirty)
3311     Вызывает ensureMsgf(false, TEXT("Encountered \"Dirty\" Compile Status when evaluating compile dependencies after compile! Compilation should be complete!"))
3312     Завершает вызов без значения
3316 Объявляет — int32 NumErrors = 0;
3317 Объявляет — int32 NumWarnings = 0;
3319 Перебор — for (const FNiagaraCompileEvent& Event : CompileResults->LastCompileEvents)
3321   Если (Event.Severity == FNiagaraCompileEventSeverity::Error)
3323     Операция — NumErrors++
3325   Иначе
3325     Если (Event.Severity == FNiagaraCompileEventSeverity::Warning)
3327       Операция — NumWarnings++
3332 Если (NumErrors > 0)
3334   Записывает в CompileResults->LastCompileStatus значение ENiagaraScriptCompileStatus::NCS_Error
3336 Иначе
3336   Если (NumWarnings > 0)
3338     Записывает в CompileResults->LastCompileStatus значение ENiagaraScriptCompileStatus::NCS_UpToDateWithWarnings
3340   Иначе
3342     Записывает в CompileResults->LastCompileStatus значение ENiagaraScriptCompileStatus::NCS_UpToDate
```

<a id="sym-375111"></a>

## UNiagaraSystem::EvaluateCompileResultDependencies::__anon857f16da1802

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3351 · function

```
int32 UNiagaraSystem::EvaluateCompileResultDependencies::__anon857f16da1802(UNiagaraScript* InScript, const TArray<int32>& InParentIndices, UNiagaraEmitter* InEmitter = nullptr)
```

Лямбда AST · строки 3351–3368

```
3350 Захват лямбды — [&ScriptCompilesToValidate]
3352 Объявляет — FScriptCompileResultValidationInfo ValidationInfo = FScriptCompileResultValidationInfo();
3353 Записывает в ValidationInfo.CompileResults значение &InScript->GetVMExecutableData()
3354 Объявляет — TArray<FNiagaraCompileEvent>& CompileEvents = ValidationInfo.CompileResults->LastCompileEvents;
3355 Цикл — for (int32 Idx = CompileEvents.Num() - 1; Idx > -1; --Idx)
3357   Объявляет — const FNiagaraCompileEvent& Event = CompileEvents[Idx];
3358   Если (Event.Source == FNiagaraCompileEventSource::ScriptDependency)
3360     Вызывает CompileEvents.RemoveAt(Idx)
3361     Записывает в ValidationInfo.bCompileResultStatusDirty значение true
3365 Записывает в ValidationInfo.Emitter значение InEmitter
3366 Записывает в ValidationInfo.ParentIndices значение InParentIndices
3367 Возвращает ScriptCompilesToValidate.Add(ValidationInfo)
```

<a id="sym-375112"></a>

## UNiagaraSystem::EvaluateCompileResultDependencies::__anon857f16da1902

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3491 · function

```
bool UNiagaraSystem::EvaluateCompileResultDependencies::__anon857f16da1902(const FNiagaraVariableBase& ComparisonVar)
```

Лямбда AST · строки 3491–3493

```
3491 Захват лямбды — [&TestVar]
3492 Возвращает TestVar.GetName() == ComparisonVar.GetName() && FNiagaraUtilities::AreTypesAssignable(TestVar.GetType(), ComparisonVar.GetType())
```

<a id="sym-375113"></a>

## UNiagaraSystem::QueryCompileComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3532 · function

```
bool UNiagaraSystem::QueryCompileComplete(bool bWait)
```

AST · строки 3532–3630

```
3534 Вызывает check(IsInGameThread())
3536 Если (ActiveCompilations.IsEmpty() || bCompilationReentrantGuard)
3538   Возвращает false
3541 Объявляет — TGuardValue<bool> ReentrantGuard(bCompilationReentrantGuard, true);
3543 Объявляет — FNiagaraQueryCompilationOptions Options;
3544 Записывает в Options.System значение this
3545 Записывает в Options.bWait значение bWait
3546 Записывает в Options.MaxWaitDuration значение 0.125
3548 Объявляет — const bool bCompileComplete = ActiveCompilations[0]->QueryCompileComplete(Options);
3551 Если (!bCompileComplete)
3553   Возвращает false
3558 Объявляет — TUniquePtr<FNiagaraActiveCompilation> CurrentCompilation = MoveTemp(ActiveCompilations[0]);
3559 Вызывает ActiveCompilations.RemoveAt(0)
3562 Если (!CurrentCompilation->ShouldApply())
3564   Возвращает true
3569 Объявляет — const bool ResultsConsistent = CurrentCompilation->ValidateConsistentResults(Options);
3570 Если (!ResultsConsistent && !CurrentCompilation->WasForced())
3572   Вызывает ForceGraphToRecompileOnNextCheck()
3573   Записывает в RequestCompileStatus значение ERequestCompileStatus::RequestPendingForcedRetry
3574   Возвращает true
3577 Вызывает CurrentCompilation->Apply(Options)
3580 Если (FNiagaraCVarUtilities::GetShouldEmitMessagesForFailIfNotSet())
3582   Вызывает EvaluateCompileResultDependencies()
3587 Объявляет — const bool bDoPostCompile = !bWait || ActiveCompilations.IsEmpty();
3589 Если (bDoPostCompile)
3591   Перебор — for (FNiagaraEmitterHandle Handle : EmitterHandles)
3593     Если (Handle.GetInstance().Emitter)
3595       Если (Handle.GetIsEnabled())
3597         Вызывает Handle.GetInstance().Emitter->OnPostCompile(Handle.GetInstance().Version)
3599       Иначе
3599         Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
3601           Вызывает EmitterData->InvalidateCompileResults()
3607 Вызывает InitEmitterCompiledData()
3608 Вызывает InitSystemCompiledData()
3609 Вызывает InitScriptCompiledData()
3611 Вызывает InvalidateScriptRuntimeData()
3613 Вызывает UpdatePostCompileDIInfo()
3614 Вызывает ComputeEmittersExecutionOrder()
3615 Вызывает ComputeRenderersDrawOrder()
3616 Вызывает CacheFromCompiledData()
3617 Вызывает UpdateHasGPUEmitters()
3618 Вызывает UpdateDITickFlags()
3619 Вызывает ResolveScalabilitySettings()
3620 Вызывает ResolveRequiresScripts()
3622 Вызывает CurrentCompilation->ReportResults(Options)
3624 Если (bDoPostCompile)
3626   Вызывает BroadcastOnSystemCompiled()
3629 Возвращает true
```

<a id="sym-375114"></a>

## UNiagaraSystem::BroadcastOnSystemCompiled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3632 · function

```
void UNiagaraSystem::BroadcastOnSystemCompiled()
```

AST · строки 3632–3638

```
3634 Вызывает OnSystemCompiled().Broadcast(this)
3635 Ветка препроцессора — #if WITH_EDITOR
3636   Вызывает IAssetRegistry::GetChecked().AssetTagsFinalized(*this)
```

<a id="sym-375115"></a>

## UNiagaraSystem::InitEmitterVariableAliasNames

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3640 · function

```
void UNiagaraSystem::InitEmitterVariableAliasNames(FNiagaraEmitterCompiledData & EmitterCompiledDataToInit,const UNiagaraEmitter * InAssociatedEmitter)
```

AST · строки 3640–3649

```
3642 Вызывает EmitterCompiledDataToInit.EmitterSpawnIntervalVar.SetName(GetEmitterVariableAliasName(SYS_PARAM_EMITTER_SPAWN_INTERVAL, InAssociatedEmitter))
3643 Вызывает EmitterCompiledDataToInit.EmitterInterpSpawnStartDTVar.SetName(GetEmitterVariableAliasName(SYS_PARAM_EMITTER_INTERP_SPAWN_START_DT, InAssociatedEmitter))
3644 Вызывает EmitterCompiledDataToInit.EmitterAgeVar.SetName(GetEmitterVariableAliasName(SYS_PARAM_EMITTER_AGE, InAssociatedEmitter))
3645 Вызывает EmitterCompiledDataToInit.EmitterSpawnGroupVar.SetName(GetEmitterVariableAliasName(SYS_PARAM_EMITTER_SPAWN_GROUP, InAssociatedEmitter))
3646 Вызывает EmitterCompiledDataToInit.EmitterRandomSeedVar.SetName(GetEmitterVariableAliasName(SYS_PARAM_EMITTER_RANDOM_SEED, InAssociatedEmitter))
3647 Вызывает EmitterCompiledDataToInit.EmitterInstanceSeedVar.SetName(GetEmitterVariableAliasName(SYS_PARAM_ENGINE_EMITTER_INSTANCE_SEED, InAssociatedEmitter))
3648 Вызывает EmitterCompiledDataToInit.EmitterTotalSpawnedParticlesVar.SetName(GetEmitterVariableAliasName(SYS_PARAM_ENGINE_EMITTER_TOTAL_SPAWNED_PARTICLES, InAssociatedEmitter))
```

<a id="sym-375116"></a>

## UNiagaraSystem::GetEmitterVariableAliasName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3651 · function

```
const FName UNiagaraSystem::GetEmitterVariableAliasName(const FNiagaraVariableBase & InEmitterVar,const UNiagaraEmitter * InEmitter) const
```

AST · строки 3651–3654

```
3653 Возвращает FName(*InEmitterVar.GetName().ToString().Replace(TEXT("Emitter."), *(InEmitter->GetUniqueEmitterName() + TEXT("."))))
```

<a id="sym-375117"></a>

## UNiagaraSystem::InitEmitterDataSetCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3656 · function

```
void UNiagaraSystem::InitEmitterDataSetCompiledData(FNiagaraDataSetCompiledData & DataSetToInit,const FNiagaraEmitterHandle & InAssociatedEmitterHandle)
```

AST · строки 3656–3667

```
3658 Вызывает DataSetToInit.Empty()
3659 Объявляет — const FVersionedNiagaraEmitterData* AssociatedEmitterData = InAssociatedEmitterHandle.GetEmitterData();
3660 Вызывает AssociatedEmitterData->GatherCompiledParticleAttributes(DataSetToInit.Variables)
3662 Записывает в DataSetToInit.bRequiresPersistentIDs значение AssociatedEmitterData->RequiresPersistentIDs() || DataSetToInit.Variables.Contains(SYS_PARAM_PARTICLES_ID)
3663 Записывает в DataSetToInit.ID значение FNiagaraDataSetID(InAssociatedEmitterHandle.GetIdName(), ENiagaraDataSetType::ParticleData)
3664 Записывает в DataSetToInit.SimTarget значение AssociatedEmitterData->SimTarget
3666 Вызывает DataSetToInit.BuildLayout()
```

<a id="sym-375118"></a>

## UNiagaraSystem::PrepareRapidIterationParametersForCompilation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3669 · function

```
void UNiagaraSystem::PrepareRapidIterationParametersForCompilation()
```

AST · строки 3669–3772

```
3672 Объявляет — TArray<UNiagaraScript*> Scripts;
3673 Объявляет — TMap<UNiagaraScript*, FVersionedNiagaraEmitter> ScriptToEmitterMap;
3674 Цикл — for (int32 i = 0; i < GetEmitterHandles().Num(); i++)
3676   Объявляет — const FNiagaraEmitterHandle& Handle = GetEmitterHandle(i);
3677   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
3678   Если (Handle.GetIsEnabled() && EmitterData)
3680     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
3681     Вызывает EmitterData->GetScripts(EmitterScripts, false, true)
3683     Цикл — for (int32 ScriptIdx = 0; ScriptIdx < EmitterScripts.Num(); ScriptIdx++)
3685       Если (EmitterScripts[ScriptIdx])
3687         Вызывает Scripts.AddUnique(EmitterScripts[ScriptIdx])
3688         Вызывает ScriptToEmitterMap.Add(EmitterScripts[ScriptIdx], Handle.GetInstance())
3693 Объявляет — TArray<TTuple<UNiagaraScript*, FVersionedNiagaraEmitter>> ScriptsToIterate;
3694 Перебор — for (const auto& Entry : ScriptToEmitterMap)
3696   Вызывает ScriptsToIterate.Add(Entry)
3699 Объявляет — TMap<UNiagaraScript*, UNiagaraScript*> ScriptDependencyMap;
3700 Цикл — for (int Index = 0; Index < ScriptsToIterate.Num(); Index++)
3702   Объявляет — TTuple<UNiagaraScript*, FVersionedNiagaraEmitter> ScriptEmitterPair = ScriptsToIterate[Index];
3703   Объявляет — UNiagaraScript* CompiledScript = ScriptEmitterPair.Key;
3704   Объявляет — FVersionedNiagaraEmitter VersionedEmitter = ScriptEmitterPair.Value;
3706   Если (UNiagaraScript::IsEquivalentUsage(CompiledScript->GetUsage(), ENiagaraScriptUsage::EmitterSpawnScript))
3708     Вызывает Scripts.AddUnique(SystemSpawnScript)
3709     Вызывает ScriptDependencyMap.Add(CompiledScript, SystemSpawnScript)
3710     Если (!ScriptToEmitterMap.Contains(SystemSpawnScript))
3712       Вызывает ScriptToEmitterMap.Add(SystemSpawnScript.Get())
3713       Вызывает ScriptsToIterate.Emplace(SystemSpawnScript, FVersionedNiagaraEmitter())
3717   Если (UNiagaraScript::IsEquivalentUsage(CompiledScript->GetUsage(), ENiagaraScriptUsage::EmitterUpdateScript))
3719     Вызывает Scripts.AddUnique(SystemUpdateScript)
3720     Вызывает ScriptDependencyMap.Add(CompiledScript, SystemUpdateScript)
3721     Если (!ScriptToEmitterMap.Contains(SystemUpdateScript))
3723       Вызывает ScriptToEmitterMap.Add(SystemUpdateScript.Get())
3724       Вызывает ScriptsToIterate.Emplace(SystemUpdateScript, FVersionedNiagaraEmitter())
3728   Объявляет — FVersionedNiagaraEmitterData* EmitterData = VersionedEmitter.GetEmitterData();
3729   Если (UNiagaraScript::IsEquivalentUsage(CompiledScript->GetUsage(), ENiagaraScriptUsage::ParticleSpawnScript))
3731     Если (EmitterData && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
3733       Объявляет — UNiagaraScript* ComputeScript = EmitterData->GetGPUComputeScript();
3735       Вызывает Scripts.AddUnique(ComputeScript)
3736       Вызывает ScriptDependencyMap.Add(CompiledScript, ComputeScript)
3737       Если (!ScriptToEmitterMap.Contains(ComputeScript))
3739         Вызывает ScriptToEmitterMap.Add(ComputeScript, VersionedEmitter)
3740         Вызывает ScriptsToIterate.Emplace(ComputeScript, VersionedEmitter)
3745   Если (UNiagaraScript::IsEquivalentUsage(CompiledScript->GetUsage(), ENiagaraScriptUsage::ParticleUpdateScript))
3747     Если (EmitterData && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
3749       Объявляет — UNiagaraScript* ComputeScript = EmitterData->GetGPUComputeScript();
3751       Вызывает Scripts.AddUnique(ComputeScript)
3752       Вызывает ScriptDependencyMap.Add(CompiledScript, ComputeScript)
3753       Если (!ScriptToEmitterMap.Contains(ComputeScript))
3755         Вызывает ScriptToEmitterMap.Add(ComputeScript, VersionedEmitter)
3756         Вызывает ScriptsToIterate.Emplace(ComputeScript, VersionedEmitter)
3759     Иначе
3759       Если (EmitterData && EmitterData->UsesInterpolatedSpawning())
3761         Вызывает Scripts.AddUnique(EmitterData->SpawnScriptProps.Script)
3762         Вызывает ScriptDependencyMap.Add(CompiledScript, EmitterData->SpawnScriptProps.Script)
3763         Если (!ScriptToEmitterMap.Contains(EmitterData->SpawnScriptProps.Script))
3765           Вызывает ScriptToEmitterMap.Add(EmitterData->SpawnScriptProps.Script, VersionedEmitter)
3766           Вызывает ScriptsToIterate.Emplace(EmitterData->SpawnScriptProps.Script, VersionedEmitter)
3771 Вызывает FNiagaraUtilities::PrepareRapidIterationParameters(Scripts, ScriptDependencyMap, ScriptToEmitterMap)
```

<a id="sym-375119"></a>

## UNiagaraSystem::GetCachedTraversalData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3775 · function

```
const TSharedPtr<FNiagaraGraphCachedDataBase,ESPMode::ThreadSafe> & UNiagaraSystem::GetCachedTraversalData() const
```

Границы Ctags · строки 3775–3783

```
3777 Если (CachedTraversalData.IsValid() && CachedTraversalData->IsValidForSystem(this))
3778   Возвращает CachedTraversalData
3780 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::Get().LoadModuleChecked<INiagaraModule>(TEXT("Niagara"));
3781 Записывает в CachedTraversalData значение NiagaraModule.CacheGraphTraversal(this, FGuid())
3782 Возвращает CachedTraversalData
```

<a id="sym-375120"></a>

## UNiagaraSystem::InvalidateCachedData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3785 · function

```
void UNiagaraSystem::InvalidateCachedData()
```

Передаёт управление CachedTraversalData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3785–3788

```
3787 Вызывает CachedTraversalData.Reset()
```

<a id="sym-375121"></a>

## UNiagaraSystem::RequestCompile

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3790 · function

```
bool UNiagaraSystem::RequestCompile(bool bForce,FNiagaraSystemUpdateContext * OptionalUpdateContext,const ITargetPlatform * TargetPlatform)
```

AST с фрагментами · строки 3790–3881

```
3792 Вызывает check(IsInGameThread())
3793 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNiagaraSystem::RequestCompile)
3795 Если (RequestCompileStatus == ERequestCompileStatus::RequestPendingForcedRetry)
3797   Записывает в bForce значение true
3800 Записывает в RequestCompileStatus значение ERequestCompileStatus::None
3803 Объявляет — const bool bIsDedicatedServer = !GIsClient && GIsServer;
3804 Если (bIsDedicatedServer)
3806   Возвращает false
3809 Если (!AllowShaderCompiling() || GetOutermost()->bIsCookedForEditor)
3811   Возвращает false
3814 Если (bForce)
3816   Вызывает ForceGraphToRecompileOnNextCheck()
3819   Если (IsShaderDevelopmentModeEnabled())
3821     Вызывает FlushShaderFileCache()
3826 Если (RootPackageHasAnyFlags(PKG_FilterEditorOnly))
3828   Возвращает false
3831 Если (bCompilationReentrantGuard)
3833   Возвращает false
3837 Цикл — for (int i = ActiveCompilations.Num() - 1; i >= 1; i--)
3839   Вызывает ActiveCompilations[i]->Abort()
3840   Вызывает ActiveCompilations.RemoveAt(i)
3843 Вызывает SCOPE_CYCLE_COUNTER(STAT_Niagara_System_CompileScript)
3845 Объявляет — bool bLaunchedCompilations = false;
3849 Объявляет — TGuardValue<bool> ReentrantGuard(bCompilationReentrantGuard, true);
3851 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = NiagaraScriptCookStats::UsageStats.TimeSyncWork())
3851 Операция — ;
3852 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
3854 Объявляет — TUniquePtr<FNiagaraActiveCompilation>& CurrentCompilation = ActiveCompilations.Emplace_GetRef( FNiagaraActiveCompilation::CreateCompilation());
3857 Объявляет — FNiagaraCompilationOptions Options;
3858 Записывает в Options.System значение this
3859 Записывает в Options.TargetPlatform значение TargetPlatform
3860 Записывает в Options.bForced значение bForce
3862 Записывает в bLaunchedCompilations значение CurrentCompilation->Launch(Options)
3866 Если (!bLaunchedCompilations && ActiveCompilations.Num() == 1)
3868   Вызывает PollForCompilationComplete()
3871 Если (OptionalUpdateContext)
3873   Вызывает OptionalUpdateContext->Add(this, true)
3875 Иначе
3877   Объявляет — FNiagaraSystemUpdateContext UpdateCtx(this, true);
3880 Возвращает bLaunchedCompilations
```

<a id="sym-375122"></a>

## UNiagaraSystem::InitEmitterCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3883 · function

```
void UNiagaraSystem::InitEmitterCompiledData()
```

AST · строки 3883–3950

```
3885 Вызывает EmitterCompiledData.Empty()
3886 Если (SystemSpawnScript->GetVMExecutableData().IsValid() && SystemUpdateScript->GetVMExecutableData().IsValid())
3888   Объявляет — TArray<TSharedRef<FNiagaraEmitterCompiledData>> NewEmitterCompiledData;
3889   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterHandles.Num(); ++EmitterIdx)
3891     Вызывает NewEmitterCompiledData.Add(MakeShared<FNiagaraEmitterCompiledData>())
3894   Объявляет — FNiagaraTypeDefinition SpawnInfoDef = FNiagaraTypeDefinition(FNiagaraSpawnInfo::StaticStruct());
3896   Перебор — for (const FNiagaraVariableBase& Var : SystemSpawnScript->GetVMExecutableData().Attributes)
3898     Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterHandles.Num(); ++EmitterIdx)
3900       Объявляет — UNiagaraEmitter* Emitter = EmitterHandles[EmitterIdx].GetInstance().Emitter;
3901       Если (Emitter)
3903         Объявляет — FString EmitterName = Emitter->GetUniqueEmitterName() + TEXT(".");
3904         Если (Var.GetType() == SpawnInfoDef && Var.GetName().ToString().StartsWith(EmitterName))
3906           Вызывает NewEmitterCompiledData[EmitterIdx]->SpawnAttributes.AddUnique(Var.GetName())
3912   Перебор — for (const FNiagaraVariableBase& Var : SystemUpdateScript->GetVMExecutableData().Attributes)
3914     Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterHandles.Num(); ++EmitterIdx)
3916       Объявляет — UNiagaraEmitter* Emitter = EmitterHandles[EmitterIdx].GetInstance().Emitter;
3917       Если (Emitter)
3919         Объявляет — FString EmitterName = Emitter->GetUniqueEmitterName() + TEXT(".");
3920         Если (Var.GetType() == SpawnInfoDef && Var.GetName().ToString().StartsWith(EmitterName))
3922           Вызывает NewEmitterCompiledData[EmitterIdx]->SpawnAttributes.AddUnique(Var.GetName())
3928   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterHandles.Num(); ++EmitterIdx)
3930     Объявляет — const FNiagaraEmitterHandle& EmitterHandle = EmitterHandles[EmitterIdx];
3931     Если (!EmitterHandle.GetIsEnabled() || EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless)
3933       Переходит к следующей итерации — continue;
3936     Объявляет — const UNiagaraEmitter* Emitter = EmitterHandle.GetInstance().Emitter;
3937     Объявляет — FNiagaraDataSetCompiledData& EmitterDataSetCompiledData = NewEmitterCompiledData[EmitterIdx]->DataSetCompiledData;
3938     Если (ensureMsgf(Emitter != nullptr, TEXT("Failed to get Emitter Instance from Emitter Handle in post compile, please investigate.")))
3940       Вызывает InitEmitterVariableAliasNames(NewEmitterCompiledData[EmitterIdx].Get(), Emitter)
3941       Вызывает InitEmitterDataSetCompiledData(EmitterDataSetCompiledData, EmitterHandle)
3945   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterHandles.Num(); ++EmitterIdx)
3947     Вызывает EmitterCompiledData.Add(NewEmitterCompiledData[EmitterIdx])
```

<a id="sym-375123"></a>

## UNiagaraSystem::InitSystemCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3952 · function

```
void UNiagaraSystem::InitSystemCompiledData()
```

AST · строки 3952–4018

```
3954 Вызывает SystemCompiledData.InstanceParamStore.Empty()
3956 Вызывает ExposedParameters.CopyParametersTo(SystemCompiledData.InstanceParamStore, false, FNiagaraParameterStore::EDataInterfaceCopyMethod::Reference)
3959 Объявляет — auto CreateDataSetCompiledData = [&](FNiagaraDataSetCompiledData& CompiledData, TConstStridedView<FNiagaraVariableBase> Vars) { CompiledData.Empty(); CompiledData.Variables.Reset(Vars.Num()); for (const FNiagaraVariableBase& Var : Vars) { CompiledData.Variables.AddUnique(Var); } CompiledData.bRequiresPersistentIDs = false; CompiledData.ID = FNiagaraDataSetID(); CompiledData.SimTarget = ENiagaraSimTarget::CPUSim; CompiledData.BuildLayout(); };
3976 Объявляет — const FNiagaraVMExecutableData& SystemSpawnScriptData = GetSystemSpawnScript()->GetVMExecutableData();
3977 Объявляет — const FNiagaraVMExecutableData& SystemUpdateScriptData = GetSystemUpdateScript()->GetVMExecutableData();
3979 Вызывает CreateDataSetCompiledData(SystemCompiledData.DataSetCompiledData, MakeStridedView(SystemUpdateScriptData.Attributes))
3981 Объявляет — const FNiagaraParameters* EngineParamsSpawn = SystemSpawnScriptData.DataSetToParameters.Find(TEXT("Engine"));
3982 Вызывает CreateDataSetCompiledData(SystemCompiledData.SpawnInstanceParamsDataSetCompiledData, EngineParamsSpawn ? MakeConstStridedViewOfBase<FNiagaraVariableBase, FNiagaraVariable>(EngineParamsSpawn->Parameters) : MakeConstStridedView<FNiagaraVariableBase>(0, nullptr, 0))
3983 Объявляет — const FNiagaraParameters* EngineParamsUpdate = SystemUpdateScriptData.DataSetToParameters.Find(TEXT("Engine"));
3984 Вызывает CreateDataSetCompiledData(SystemCompiledData.UpdateInstanceParamsDataSetCompiledData, EngineParamsUpdate ? MakeConstStridedViewOfBase<FNiagaraVariableBase, FNiagaraVariable>(EngineParamsUpdate->Parameters) : MakeConstStridedView<FNiagaraVariableBase>(0, nullptr, 0))
3989 Вызывает SystemCompiledData.SpawnInstanceGlobalBinding.Build<FNiagaraGlobalParameters>(SystemCompiledData.SpawnInstanceParamsDataSetCompiledData)
3990 Вызывает SystemCompiledData.SpawnInstanceSystemBinding.Build<FNiagaraSystemParameters>(SystemCompiledData.SpawnInstanceParamsDataSetCompiledData)
3991 Вызывает SystemCompiledData.SpawnInstanceOwnerBinding.Build<FNiagaraOwnerParameters>(SystemCompiledData.SpawnInstanceParamsDataSetCompiledData)
3993 Вызывает SystemCompiledData.UpdateInstanceGlobalBinding.Build<FNiagaraGlobalParameters>(SystemCompiledData.UpdateInstanceParamsDataSetCompiledData)
3994 Вызывает SystemCompiledData.UpdateInstanceSystemBinding.Build<FNiagaraSystemParameters>(SystemCompiledData.UpdateInstanceParamsDataSetCompiledData)
3995 Вызывает SystemCompiledData.UpdateInstanceOwnerBinding.Build<FNiagaraOwnerParameters>(SystemCompiledData.UpdateInstanceParamsDataSetCompiledData)
3997 Объявляет — const int32 EmitterCount = EmitterHandles.Num();
3999 Вызывает SystemCompiledData.SpawnInstanceEmitterBindings.SetNum(EmitterHandles.Num())
4000 Вызывает SystemCompiledData.UpdateInstanceEmitterBindings.SetNum(EmitterHandles.Num())
4002 Объявляет — const FString EmitterNamespace = TEXT("Emitter");
4003 Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterCount; ++EmitterIdx)
4005   Объявляет — const FNiagaraEmitterHandle& PerEmitterHandle = EmitterHandles[EmitterIdx];
4006   Объявляет — const UNiagaraEmitter* Emitter = PerEmitterHandle.GetInstance().Emitter;
4008   Если (Emitter != nullptr)
4011     Объявляет — const FString EmitterName = Emitter->GetUniqueEmitterName();
4013     Вызывает SystemCompiledData.SpawnInstanceEmitterBindings[EmitterIdx].Build<FNiagaraEmitterParameters>(SystemCompiledData.SpawnInstanceParamsDataSetCompiledData, EmitterNamespace, EmitterName)
4014     Вызывает SystemCompiledData.UpdateInstanceEmitterBindings[EmitterIdx].Build<FNiagaraEmitterParameters>(SystemCompiledData.UpdateInstanceParamsDataSetCompiledData, EmitterNamespace, EmitterName)
```

<a id="sym-375124"></a>

## UNiagaraSystem::InitSystemCompiledData::__anon857f16da1a02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 3960 · function

```
UNiagaraSystem::InitSystemCompiledData::__anon857f16da1a02(FNiagaraDataSetCompiledData& CompiledData, TConstStridedView<FNiagaraVariableBase> Vars)
```

Лямбда AST · строки 3960–3974

```
3959 Захват лямбды — [&]
3961 Вызывает CompiledData.Empty()
3963 Вызывает CompiledData.Variables.Reset(Vars.Num())
3964 Перебор — for (const FNiagaraVariableBase& Var : Vars)
3966   Вызывает CompiledData.Variables.AddUnique(Var)
3969 Записывает в CompiledData.bRequiresPersistentIDs значение false
3970 Записывает в CompiledData.ID значение FNiagaraDataSetID()
3971 Записывает в CompiledData.SimTarget значение ENiagaraSimTarget::CPUSim
3973 Вызывает CompiledData.BuildLayout()
```

<a id="sym-375125"></a>

## UNiagaraSystem::ResetToEmptySystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4020 · function

```
void UNiagaraSystem::ResetToEmptySystem()
```

AST · строки 4020–4054

```
4022 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4023   Вызывает KillAllActiveCompilations()
4028 Записывает в bFullyLoaded значение true
4030 Записывает в EffectType значение nullptr
4031 Вызывает EmitterHandles.Empty()
4032 Вызывает ParameterCollectionOverrides.Empty()
4033 Записывает в SystemSpawnScript значение nullptr
4034 Записывает в SystemUpdateScript значение nullptr
4035 Вызывает EmitterCompiledData.Empty()
4036 Записывает в SystemCompiledData значение FNiagaraSystemCompiledData()
4037 Вызывает EmitterExecutionOrder.Empty()
4038 Вызывает RendererPostTickOrder.Empty()
4039 Вызывает RendererCompletionOrder.Empty()
4047 Вызывает ForEachScript([&](UNiagaraScript* Script) { if (Script) { Script->InvalidateCompileResults(TEXT("Parent system ResetToEmptySystem")); } })
```

<a id="sym-375126"></a>

## UNiagaraSystem::ResetToEmptySystem::__anon857f16da1b02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4048 · function

```
UNiagaraSystem::ResetToEmptySystem::__anon857f16da1b02(UNiagaraScript* Script)
```

Лямбда AST · строки 4048–4053

```
4047 Захват лямбды — [&]
4049 Если (Script)
4051   Вызывает Script->InvalidateCompileResults(TEXT("Parent system ResetToEmptySystem"))
```

<a id="sym-375127"></a>

## UNiagaraSystem::GetStatID

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4058 · function

```
TStatId UNiagaraSystem::GetStatID(bool bGameThread,bool bConcurrent) const
```

AST · строки 4058–4091

```
4060 Ветка препроцессора — #if STATS
4061   Если (!StatID_GT.IsValidStat())
4063     Вызывает GenerateStatID()
4066   Если (bGameThread)
4068     Если (bConcurrent)
4070       Возвращает StatID_GT_CNC
4072     Иначе
4074       Возвращает StatID_GT
4077   Иначе
4079     Если (bConcurrent)
4081       Возвращает StatID_RT_CNC
4083     Иначе
4085       Возвращает StatID_RT
4088   Ветка препроцессора — #else
4089     Возвращает static_cast<const UObjectBaseUtility*>(this)->GetStatID()
```

<a id="sym-375128"></a>

## UNiagaraSystem::AddToInstanceCountStat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4093 · function

```
void UNiagaraSystem::AddToInstanceCountStat(int32 NumInstances,bool bSolo) const
```

AST · строки 4093–4113

```
4095 Ветка препроцессора — #if STATS
4096   Если (!StatID_GT.IsValidStat())
4098     Вызывает GenerateStatID()
4101   Если (FThreadStats::IsCollectingData())
4103     Если (bSolo)
4105       Вызывает FThreadStats::AddMessage(StatID_InstanceCountSolo.GetName(), EStatOperation::Add, int64(NumInstances))
4107     Иначе
4109       Вызывает FThreadStats::AddMessage(StatID_InstanceCount.GetName(), EStatOperation::Add, int64(NumInstances))
```

<a id="sym-375129"></a>

## UNiagaraSystem::UpdateStatID

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4115 · function

```
void UNiagaraSystem::UpdateStatID() const
```

AST · строки 4115–4123

```
4117 Ветка препроцессора — #if STATS
4118   Если (StatID_GT.IsValidStat())
4120     Вызывает GenerateStatID()
```

<a id="sym-375130"></a>

## UNiagaraSystem::GenerateStatID

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4125 · function

```
void UNiagaraSystem::GenerateStatID() const
```

AST · строки 4125–4137

```
4127 Ветка препроцессора — #if STATS
4128   Записывает в StatID_GT значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraSystems>(GetPathName() + TEXT(" [GT]"))
4129   Записывает в StatID_GT_CNC значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraSystems>(GetPathName() + TEXT(" [GT_CNC]"))
4130   Записывает в StatID_RT значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraSystems>(GetPathName() + TEXT(" [RT]"))
4131   Записывает в StatID_RT_CNC значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraSystems>(GetPathName() + TEXT(" [RT_CNC]"))
4133   Записывает в StatID_InstanceCount значение FDynamicStats::CreateStatIdInt64<FStatGroup_STATGROUP_NiagaraSystemCounts>(GetPathName())
4134   Записывает в StatID_InstanceCountSolo значение FDynamicStats::CreateStatIdInt64<FStatGroup_STATGROUP_NiagaraSystemCounts>(GetPathName() + TEXT(" [SOLO]"))
```

<a id="sym-375131"></a>

## UNiagaraSystem::GetEffectType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4139 · function

```
UNiagaraEffectType * UNiagaraSystem::GetEffectType() const
```

AST · строки 4139–4142

```
4141 Возвращает EffectType
```

<a id="sym-375132"></a>

## UNiagaraSystem::GetCurrentOverrideSettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4144 · function

```
const FNiagaraSystemScalabilityOverride & UNiagaraSystem::GetCurrentOverrideSettings() const
```

Границы Ctags · строки 4144–4159

```
4146 Если (bOverrideScalabilitySettings)
4148   Перебор — for (const FNiagaraSystemScalabilityOverride& Override : SystemScalabilityOverrides.Overrides)
4150     Если (Override.Platforms.IsActive())
4152       Возвращает Override
4157 Объявляет — static FNiagaraSystemScalabilityOverride Dummy;
4158 Возвращает Dummy
```

<a id="sym-375133"></a>

## UNiagaraSystem::GetReadinessSettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4161 · function

```
const FNiagaraReadinessSettings & UNiagaraSystem::GetReadinessSettings() const
```

Границы Ctags · строки 4161–4174

```
4163 Если (UNiagaraEffectType* FXType = GetEffectType())
4165   Если (const FNiagaraReadinessSettingsProfile* SettingsProfile = FXType->FindReadinessSettingsProfile())
4167     Возвращает SettingsProfile->Get()
4171 Объявляет — static FNiagaraReadinessSettings Fallback;
4172 Записывает в Fallback.PSOPrecacheSettings значение GetDefault<UNiagaraSettings>()->DefaultPSOPrecacheSettings
4173 Возвращает Fallback
```

<a id="sym-375134"></a>

## UNiagaraSystem::SetEffectType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4177 · function

```
void UNiagaraSystem::SetEffectType(UNiagaraEffectType * InEffectType)
```

AST · строки 4177–4187

```
4179 Если (InEffectType != EffectType)
4181   Вызывает Modify()
4182   Записывает в EffectType значение InEffectType
4183   Вызывает ResolveScalabilitySettings()
4184   Объявляет — FNiagaraSystemUpdateContext UpdateCtx;
4185   Вызывает UpdateCtx.Add(this, true)
```

<a id="sym-375135"></a>

## UNiagaraSystem::GatherStaticVariables

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4190 · function

```
void UNiagaraSystem::GatherStaticVariables(TArray<FNiagaraVariable> & OutVars,TArray<FNiagaraVariable> & OutEmitterVars) const
```

AST · строки 4190–4215

```
4192 Объявляет — TArray<UNiagaraScript*> ScriptsToProcess;
4193 Вызывает ScriptsToProcess.Reserve(2 * (EmitterHandles.Num() + 1))
4194 Вызывает ScriptsToProcess.Add(SystemSpawnScript)
4195 Вызывает ScriptsToProcess.Add(SystemUpdateScript)
4197 Цикл — for (int32 i = 0; i < EmitterHandles.Num(); i++)
4199   Объявляет — const FNiagaraEmitterHandle& Handle = EmitterHandles[i];
4200   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
4201   Если (EmitterData && Handle.GetIsEnabled())
4203     Вызывает ScriptsToProcess.Add(EmitterData->EmitterSpawnScriptProps.Script)
4204     Вызывает ScriptsToProcess.Add(EmitterData->EmitterUpdateScriptProps.Script)
4208 Перебор — for (const UNiagaraScript* ScriptToProcess : ScriptsToProcess)
4210   Если (ScriptToProcess)
4212     Вызывает ScriptToProcess->GatherScriptStaticVariables(OutEmitterVars)
```

<a id="sym-375136"></a>

## UNiagaraSystem::ResolveRequiresScripts

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4218 · function

```
void UNiagaraSystem::ResolveRequiresScripts()
```

AST · строки 4218–4233

```
4220 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4221   Вызывает SystemStateDataStruct.Reset()
4222   Если (bAllowSystemStateFastPath)
4224     Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
4225     Объявляет — const INiagaraEditorOnlyDataUtilities& EditorOnlyDataUtilities = NiagaraModule.GetEditorOnlyDataUtilities();
4226     Объявляет — TOptional<FNiagaraSystemStateData> SystemStateData = EditorOnlyDataUtilities.GetSystemStateData(*this);
4227     Если (SystemStateData.IsSet())
4229       Записывает в SystemStateDataStruct значение FInstancedStruct::Make(SystemStateData.GetValue())
```

<a id="sym-375137"></a>

## UNiagaraSystem::ResolveScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4235 · function

```
void UNiagaraSystem::ResolveScalabilitySettings()
```

AST · строки 4235–4334

```
4237 Вызывает CurrentScalabilitySettings.Clear()
4238 Если (UNiagaraEffectType* ActualEffectType = GetEffectType())
4240   Записывает в CurrentScalabilitySettings значение ActualEffectType->GetActiveSystemScalabilitySettings()
4241   Записывает в bAllowCullingForLocalPlayers значение ActualEffectType->bAllowCullingForLocalPlayers
4244 Если (bOverrideScalabilitySettings)
4246   Перебор — for (FNiagaraSystemScalabilityOverride& Override : SystemScalabilityOverrides.Overrides)
4248     Если (Override.Platforms.IsActive())
4250       Если (Override.bOverrideDistanceSettings)
4252         Записывает в CurrentScalabilitySettings.bCullByDistance значение Override.bCullByDistance
4253         Записывает в CurrentScalabilitySettings.MaxDistance значение Override.MaxDistance
4256       Если (Override.bOverrideInstanceCountSettings)
4258         Записывает в CurrentScalabilitySettings.bCullMaxInstanceCount значение Override.bCullMaxInstanceCount
4259         Записывает в CurrentScalabilitySettings.MaxInstances значение Override.MaxInstances
4262       Если (Override.bOverridePerSystemInstanceCountSettings)
4264         Записывает в CurrentScalabilitySettings.bCullPerSystemMaxInstanceCount значение Override.bCullPerSystemMaxInstanceCount
4265         Записывает в CurrentScalabilitySettings.MaxSystemInstances значение Override.MaxSystemInstances
4268       Если (Override.bOverrideVisibilitySettings)
4270         Записывает в CurrentScalabilitySettings.VisibilityCulling.bCullWhenNotRendered значение Override.VisibilityCulling.bCullWhenNotRendered
4271         Записывает в CurrentScalabilitySettings.VisibilityCulling.bCullByViewFrustum значение Override.VisibilityCulling.bCullByViewFrustum
4272         Записывает в CurrentScalabilitySettings.VisibilityCulling.bAllowPreCullingByViewFrustum значение Override.VisibilityCulling.bAllowPreCullingByViewFrustum
4273         Записывает в CurrentScalabilitySettings.VisibilityCulling.MaxTimeWithoutRender значение Override.VisibilityCulling.MaxTimeWithoutRender
4274         Записывает в CurrentScalabilitySettings.VisibilityCulling.MaxTimeOutsideViewFrustum значение Override.VisibilityCulling.MaxTimeOutsideViewFrustum
4277       Если (Override.bOverrideGlobalBudgetScalingSettings)
4279         Записывает в CurrentScalabilitySettings.BudgetScaling значение Override.BudgetScaling
4282       Если (Override.bOverrideCullProxySettings)
4284         Записывает в CurrentScalabilitySettings.CullProxyMode значение Override.CullProxyMode
4285         Записывает в CurrentScalabilitySettings.MaxSystemProxies значение Override.MaxSystemProxies
4288       Выходит из ближайшего цикла или switch — break;
4292   Если (bOverrideAllowCullingForLocalPlayers)
4294     Записывает в bAllowCullingForLocalPlayers значение bAllowCullingForLocalPlayersOverride
4298 Записывает в CurrentScalabilitySettings.MaxDistance значение FMath::Max(GNiagaraScalabiltiyMinumumMaxDistance, CurrentScalabilitySettings.MaxDistance)
4301 Записывает в bNeedsSortedSignificanceCull значение false
4303 Если (CurrentScalabilitySettings.bCullMaxInstanceCount || CurrentScalabilitySettings.bCullPerSystemMaxInstanceCount || CurrentScalabilitySettings.CullProxyMode != ENiagaraCullProxyMode::None)
4305   Записывает в bNeedsSortedSignificanceCull значение true
4307 Иначе
4310   Объявляет — auto ScriptUsesSigIndex = [&](UNiagaraScript* Script) { if (Script && bNeedsSortedSignificanceCull == false)//Skip if we've already found one using it. { bNeedsSortedSignificanceCull = Script->GetVMExecutableData().bReadsSignificanceIndex; } };
4317   Вызывает ForEachScript(ScriptUsesSigIndex)
4321 Записывает в MaxEmitterImportance значение ENiagaraEmitterImportance::Low
4322 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetEmitterHandles())
4324   Если (EmitterHandle.GetIsEnabled())
4326     Если (FVersionedNiagaraEmitterData* Data = EmitterHandle.GetEmitterData())
4328       Записывает в MaxEmitterImportance значение MaxEmitterImportance < Data->Importance ? MaxEmitterImportance : Data->Importance
4333 Вызывает FNiagaraWorldManager::RequestInvalidateCachedSystemScalabilityDataForAllWorlds()
```

<a id="sym-375138"></a>

## UNiagaraSystem::ResolveScalabilitySettings::__anon857f16da1c02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4311 · function

```
UNiagaraSystem::ResolveScalabilitySettings::__anon857f16da1c02(UNiagaraScript* Script)
```

Лямбда AST · строки 4311–4316

```
4310 Захват лямбды — [&]
4312 Если (Script && bNeedsSortedSignificanceCull == false)
4314   Записывает в bNeedsSortedSignificanceCull значение Script->GetVMExecutableData().bReadsSignificanceIndex
```

<a id="sym-375139"></a>

## UNiagaraSystem::IsAllowedByScalability

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4336 · function

```
bool UNiagaraSystem::IsAllowedByScalability() const
```

Возвращает результат Platforms.IsActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4336–4339

```
4338 Возвращает Platforms.IsActive()
```

<a id="sym-375140"></a>

## UNiagaraSystem::UpdateScalability

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4341 · function

```
void UNiagaraSystem::UpdateScalability()
```

AST · строки 4341–4372

```
4343 Вызывает CacheFromCompiledData()
4345 Вызывает ResolveScalabilitySettings()
4347 Перебор — for (FNiagaraEmitterHandle& Handle : EmitterHandles)
4349   Если (UNiagaraEmitter* Emitter = Handle.GetInstance().Emitter)
4351     Вызывает Emitter->UpdateScalability()
4355 Ветка препроцессора — #if WITH_EDITOR
4356   Вызывает OnScalabilityChangedDelegate.Broadcast()
4361 Объявляет — FNiagaraSystemUpdateContext UpdateCtx;
4362 Вызывает UpdateCtx.SetDestroyOnAdd(true)
4363 Вызывает UpdateCtx.SetOnlyActive(true)
4364 Вызывает UpdateCtx.Add(this, true)
4368 Если (PoolPrimeSize > 0 && MaxPoolSize > 0)
4370   Вызывает FNiagaraWorldManager::PrimePoolForAllWorlds(this)
```

<a id="sym-375141"></a>

## UNiagaraSystem::GetCullProxyMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4374 · function

```
ENiagaraCullProxyMode UNiagaraSystem::GetCullProxyMode() const
```

AST · строки 4374–4377

```
4376 Возвращает GetScalabilitySettings().CullProxyMode
```

<a id="sym-375142"></a>

## UNiagaraSystem::GetCrashReporterTag

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4379 · function

```
const FString & UNiagaraSystem::GetCrashReporterTag() const
```

Границы Ctags · строки 4379–4386

```
4381 Если (CrashReporterTag.IsEmpty())
4383   Записывает в CrashReporterTag значение FString::Printf(TEXT("| System: %s |"), *GetFullName())
4385 Возвращает CrashReporterTag
```

<a id="sym-375143"></a>

## FNiagaraEmitterCompiledData::FNiagaraEmitterCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4388 · function

```
FNiagaraEmitterCompiledData::FNiagaraEmitterCompiledData()
```

AST · строки 4388–4397

```
4390 Записывает в EmitterSpawnIntervalVar значение SYS_PARAM_EMITTER_SPAWN_INTERVAL
4391 Записывает в EmitterInterpSpawnStartDTVar значение SYS_PARAM_EMITTER_INTERP_SPAWN_START_DT
4392 Записывает в EmitterAgeVar значение SYS_PARAM_EMITTER_AGE
4393 Записывает в EmitterSpawnGroupVar значение SYS_PARAM_EMITTER_SPAWN_GROUP
4394 Записывает в EmitterRandomSeedVar значение SYS_PARAM_EMITTER_RANDOM_SEED
4395 Записывает в EmitterInstanceSeedVar значение SYS_PARAM_ENGINE_EMITTER_INSTANCE_SEED
4396 Записывает в EmitterTotalSpawnedParticlesVar значение SYS_PARAM_ENGINE_EMITTER_TOTAL_SPAWNED_PARTICLES
```

<a id="sym-375144"></a>

## UNiagaraSystem::FixupPositionUserParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4400 · function

```
void UNiagaraSystem::FixupPositionUserParameters()
```

AST · строки 4400–4474

```
4402 Объявляет — TArray<FNiagaraVariable> UserParameters;
4403 Вызывает ExposedParameters.GetUserParameters(UserParameters)
4404 Записывает в UserParameters значение UserParameters.FilterByPredicate([](const FNiagaraVariable& Var) { return Var.GetType() == FNiagaraTypeDefinition::GetVec3Def(); })
4406 Если (UserParameters.Num() == 0)
4408   Завершает вызов без значения
4410 Перебор — for (FNiagaraVariable& UserParameter : UserParameters)
4412   Вызывает ExposedParameters.MakeUserVariable(UserParameter)
4415 Объявляет — TSet<FNiagaraVariable> LinkedPositionInputs;
4416 Вызывает ForEachScript([&UserParameters, &LinkedPositionInputs](UNiagaraScript* Script) { if (Script) { Script->ConditionalPostLoad(); if (UNiagaraScriptSourceBase* LatestSource = Script->GetLatestSource()) { LatestSource->GetLinkedPositionTypeInputs(UserParameters, LinkedPositionInputs); } } })
4429 Перебор — for (FNiagaraEmitterHandle& EmitterHandle : EmitterHandles)
4431   Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData())
4433     Перебор — for (UNiagaraRendererProperties* Renderer : EmitterData->GetRenderers())
4435       Перебор — for (const FNiagaraVariableAttributeBinding* AttributeBinding : Renderer->GetAttributeBindings())
4437         Если (AttributeBinding == nullptr)
4439           Переходит к следующей итерации — continue;
4441         Если (AttributeBinding->GetBindingSourceMode() == ExplicitUser && AttributeBinding->GetType() == FNiagaraTypeDefinition::GetPositionDef())
4443           Перебор — for (FNiagaraVariable UserParam : UserParameters)
4445             Если (UserParam.GetName() == AttributeBinding->GetParamMapBindableVariable().GetName() && !LinkedPositionInputs.Contains(UserParam))
4447               Вызывает LinkedPositionInputs.Add(UserParam)
4448               Выходит из ближайшего цикла или switch — break;
4459 Перебор — for (const FNiagaraVariable& LinkedParameter : LinkedPositionInputs)
4463   Вызывает ForEachScript([&LinkedParameter](UNiagaraScript* Script) { if (Script && Script->GetLatestSource() != nullptr) { Script->GetLatestSource()->ChangedLinkedInputTypes(LinkedParameter, FNiagaraTypeDefinition::GetPositionDef()); } })
4471   Вызывает ExposedParameters.ConvertParameterType(LinkedParameter, FNiagaraTypeDefinition::GetPositionDef())
4472   Вызывает UE_LOGF(LogNiagara, Log, "Converted parameter %ls from vec3 to position type in asset %ls", *LinkedParameter.GetName().ToString(), *GetPathName())
```

<a id="sym-375145"></a>

## UNiagaraSystem::FixupPositionUserParameters::__anon857f16da1d02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4404 · function

```
UNiagaraSystem::FixupPositionUserParameters::__anon857f16da1d02(const FNiagaraVariable& Var)
```

Лямбда AST · строки 4404–4404

```
4404 Захват лямбды — []
4404 Возвращает Var.GetType() == FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-375146"></a>

## UNiagaraSystem::FixupPositionUserParameters::__anon857f16da1e02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4417 · function

```
UNiagaraSystem::FixupPositionUserParameters::__anon857f16da1e02(UNiagaraScript* Script)
```

Лямбда AST · строки 4417–4426

```
4416 Захват лямбды — [&UserParameters, &LinkedPositionInputs]
4418 Если (Script)
4420   Вызывает Script->ConditionalPostLoad()
4421   Если (UNiagaraScriptSourceBase* LatestSource = Script->GetLatestSource())
4423     Вызывает LatestSource->GetLinkedPositionTypeInputs(UserParameters, LinkedPositionInputs)
```

<a id="sym-375147"></a>

## UNiagaraSystem::FixupPositionUserParameters::__anon857f16da1f02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4464 · function

```
UNiagaraSystem::FixupPositionUserParameters::__anon857f16da1f02(UNiagaraScript* Script)
```

Лямбда AST · строки 4464–4469

```
4463 Захват лямбды — [&LinkedParameter]
4465 Если (Script && Script->GetLatestSource() != nullptr)
4467   Вызывает Script->GetLatestSource()->ChangedLinkedInputTypes(LinkedParameter, FNiagaraTypeDefinition::GetPositionDef())
```

<a id="sym-375148"></a>

## FNiagaraParameterDataSetBindingCollection::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4476 · function

```
void FNiagaraParameterDataSetBindingCollection::BuildInternal(const TArray<FNiagaraVariable> & ParameterVars,const FNiagaraDataSetCompiledData & DataSet,const FString & NamespaceBase,const FString & NamespaceReplacement)
```

AST · строки 4476–4525

```
4479 Вызывает FloatOffsets.Empty()
4480 Вызывает Int32Offsets.Empty()
4482 Объявляет — const bool DoNameReplacement = !NamespaceBase.IsEmpty() && !NamespaceReplacement.IsEmpty();
4484 Объявляет — int32 ParameterOffset = 0;
4485 Перебор — for (FNiagaraVariable Var : ParameterVars)
4487   Если (DoNameReplacement)
4489     Объявляет — const FString ParamName = Var.GetName().ToString().Replace(*NamespaceBase, *NamespaceReplacement);
4490     Вызывает Var.SetName(*ParamName)
4493   Объявляет — int32 VariableIndex = DataSet.Variables.IndexOfByKey(Var);
4495   Если (DataSet.VariableLayouts.IsValidIndex(VariableIndex))
4497     Объявляет — const FNiagaraVariableLayoutInfo& Layout = DataSet.VariableLayouts[VariableIndex];
4498     Объявляет — int32 NumFloats = 0;
4499     Объявляет — int32 NumInts = 0;
4501     Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumFloatComponents(); ++CompIdx)
4503       Объявляет — int32 ParamOffset = ParameterOffset + Layout.LayoutInfo.GetFloatComponentByteOffset(CompIdx);
4504       Объявляет — int32 DataSetOffset = Layout.GetFloatComponentStart() + NumFloats++;
4505       Объявляет — auto& Binding = FloatOffsets.AddDefaulted_GetRef();
4506       Записывает в Binding.ParameterOffset значение ParamOffset
4507       Записывает в Binding.DataSetComponentOffset значение DataSetOffset
4509     Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumInt32Components(); ++CompIdx)
4511       Объявляет — int32 ParamOffset = ParameterOffset + Layout.LayoutInfo.GetInt32ComponentByteOffset(CompIdx);
4512       Объявляет — int32 DataSetOffset = Layout.GetInt32ComponentStart() + NumInts++;
4513       Объявляет — auto& Binding = Int32Offsets.AddDefaulted_GetRef();
4514       Записывает в Binding.ParameterOffset значение ParamOffset
4515       Записывает в Binding.DataSetComponentOffset значение DataSetOffset
4519   Объявляет — const int32 ParameterSize = Var.GetSizeInBytes();
4520   Обновляет ParameterOffset операцией += с ParameterSize
4523 Вызывает FloatOffsets.Shrink()
4524 Вызывает Int32Offsets.Shrink()
```

<a id="sym-375149"></a>

## UNiagaraSystem::GetBakerSettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4527 · function

```
UNiagaraBakerSettings * UNiagaraSystem::GetBakerSettings()
```

AST · строки 4527–4536

```
4529 Если ( BakerSettings == nullptr )
4531   Вызывает Modify()
4532   Записывает в BakerSettings значение NewObject<UNiagaraBakerSettings>(this, "BakerSettings", RF_Transactional)
4535 Возвращает BakerSettings
```

<a id="sym-375150"></a>

## UNiagaraSystem::SetBakerGeneratedSettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4538 · function

```
void UNiagaraSystem::SetBakerGeneratedSettings(UNiagaraBakerSettings * Settings)
```

AST · строки 4538–4546

```
4540 Если (BakerGeneratedSettings != Settings)
4542   Вызывает Modify()
4543   Записывает в BakerGeneratedSettings значение Settings
4544   Вызывает PostEditChange()
```

<a id="sym-375151"></a>

## FNiagaraEmitterCompiledData::GetGPUCaptureDataSetCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4551 · function

```
const FNiagaraDataSetCompiledData & FNiagaraEmitterCompiledData::GetGPUCaptureDataSetCompiledData() const
```

Границы Ctags · строки 4551–4563

```
4553 Если (GPUCaptureDataSetCompiledData.Variables.Num() == 0)
4555   Объявляет — static FName GPUCaptureDataSetName = TEXT("GPU Capture Dataset");
4556   Записывает в GPUCaptureDataSetCompiledData.ID значение FNiagaraDataSetID(GPUCaptureDataSetName, ENiagaraDataSetType::ParticleData)
4557   Записывает в GPUCaptureDataSetCompiledData.Variables значение DataSetCompiledData.Variables
4558   Записывает в GPUCaptureDataSetCompiledData.SimTarget значение ENiagaraSimTarget::CPUSim
4559   Вызывает GPUCaptureDataSetCompiledData.BuildLayout()
4562 Возвращает GPUCaptureDataSetCompiledData
```

<a id="sym-375152"></a>

## UNiagaraSystem::AppendToClassSchema

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4579 · function

```
void UNiagaraSystem::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 4579–4587

```
4581 Вызывает Super::AppendToClassSchema(Context)
4586 Вызывает UNiagaraScript::BuildClassSchema(Context)
```

<a id="sym-375153"></a>

## NiagaraSystemPrivate::FCookDependency::TryLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4596 · function

```
bool NiagaraSystemPrivate::FCookDependency::TryLoad(FCbFieldViewIterator & ArgField)
```

AST · строки 4596–4606

```
4598 Объявляет — const int32 ShaderFormatCount = (ArgField++).AsInt32();
4599 Вызывает ShaderFormatNames.Reset(ShaderFormatCount)
4600 Цикл — for (int32 i = 0; i < ShaderFormatCount; ++i)
4602   Вызывает ShaderFormatNames.Emplace((ArgField++).AsString())
4605 Возвращает true
```

<a id="sym-375154"></a>

## NiagaraSystemPrivate::FCookDependency::Save

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4608 · function

```
void NiagaraSystemPrivate::FCookDependency::Save(FCbWriter & Writer)
```

AST · строки 4608–4616

```
4610 Объявляет — const int32 ShaderFormatCount = ShaderFormatNames.Num();
4611 Операция — Writer << ShaderFormatCount
4612 Цикл — for (int32 i = 0; i < ShaderFormatCount; ++i)
4614   Операция — Writer << ShaderFormatNames[i].ToString()
```

<a id="sym-375155"></a>

## NiagaraSystemPrivate::HashDependenciesForCook

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4618 · function

```
void NiagaraSystemPrivate::HashDependenciesForCook(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

AST · строки 4618–4656

```
4620 Объявляет — FCbFieldViewIterator ArgField(Args);
4622 Объявляет — FCookDependency CookDependency;
4623 Объявляет — const int32 ArgsVersion = (ArgField++).AsInt32();
4624 Объявляет — bool bDependenciesValid = false;
4625 Если (ArgsVersion == CookDependenciesArgsVersion)
4627   Если (CookDependency.TryLoad(ArgField))
4629     Записывает в bDependenciesValid значение true
4633 Если (!bDependenciesValid)
4635   Вызывает Context.LogError(FString::Printf(TEXT("Unsupported arguments version %d."), ArgsVersion))
4636   Завершает вызов без значения
4639 Если (!CookDependency.ShaderFormatNames.IsEmpty())
4641   Объявляет — FShaderKeyGenerator KeyGen([&Context](const void* Data, uint64 Size) { Context.Update(Data, Size); });
4643   Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
4644   Перебор — for (const FName& ShaderFormat : CookDependency.ShaderFormatNames)
4646     Объявляет — const uint32 ShaderFormatVersion = TargetPlatformManager.ShaderFormatVersion(ShaderFormat);
4647     Вызывает Context.Update(&ShaderFormatVersion, sizeof(ShaderFormatVersion))
4649     Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormat);
4650     Если (ShaderPlatform != SP_NumPlatforms)
4652       Вызывает ShaderMapAppendKey(ShaderPlatform, KeyGen)
```

<a id="sym-375156"></a>

## NiagaraSystemPrivate::HashDependenciesForCook::__anon857f16da2002

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4641 · function

```
NiagaraSystemPrivate::HashDependenciesForCook::__anon857f16da2002(const void* Data, uint64 Size)
```

Лямбда AST · строки 4641–4641

```
4641 Захват лямбды — [&Context]
4641 Вызывает Context.Update(Data, Size)
```

<a id="sym-375157"></a>

## NiagaraSystemPrivate::RegisterCookDependencies

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystem.cpp, строка 4658 · function

```
void NiagaraSystemPrivate::RegisterCookDependencies(UE::Cook::FCookEventContext & CookContext,bool bIncludeGpuTarget)
```

AST · строки 4658–4680

```
4660 Объявляет — const ITargetPlatform* TargetPlatform = CookContext.GetTargetPlatform();
4662 Объявляет — FCookDependency CookDependency;
4663 Если (bIncludeGpuTarget)
4665   Вызывает TargetPlatform->GetAllTargetedShaderFormats(CookDependency.ShaderFormatNames)
4668 Вызывает CookDependency.ShaderFormatNames.Add(TEXT("VVM_1_0"))
4670 Вызывает Algo::Sort(CookDependency.ShaderFormatNames, FNameLexicalLess())
4672 Объявляет — FCbWriter Writer;
4673 Операция — Writer << CookDependenciesArgsVersion
4675 Вызывает CookDependency.Save(Writer)
4677 Вызывает CookContext.AddLoadBuildDependency( UE::Cook::FCookDependency::Function( UE_COOK_DEPENDENCY_FUNCTION_CALL(HashNiagaraSystemDependenciesForCook), Writer.Save()))
```

<a id="sym-375158"></a>

## FNiagaraSystemCollectionData::GetSystems

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemCollection.cpp, строка 11 · function

```
const TArray<TObjectPtr<UNiagaraSystem>> & FNiagaraSystemCollectionData::GetSystems() const
```

Границы Ctags · строки 11–28

```
13 Вызывает check(IsInGameThread())
14 Если (AsyncLoadHandle)
16   Вызывает AsyncLoadHandle->WaitUntilComplete()
17   Вызывает PostLoadSystems()
19 Иначе
21   Если (Systems.Num() != SystemsInternal.Num())
23     Вызывает LoadSynchronous()
27 Возвращает SystemsInternal
```

<a id="sym-375159"></a>

## FNiagaraSystemCollectionData::InitFromArray

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemCollection.cpp, строка 30 · function

```
void FNiagaraSystemCollectionData::InitFromArray(TConstArrayView<TSoftObjectPtr<UNiagaraSystem>> InSystems)
```

AST · строки 30–34

```
32 Вызывает check(Systems.Num() == 0)
33 Вызывает Systems.Append(InSystems)
```

<a id="sym-375160"></a>

## FNiagaraSystemCollectionData::LoadAsync

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemCollection.cpp, строка 36 · function

```
void FNiagaraSystemCollectionData::LoadAsync() const
```

AST · строки 36–70

```
38 Если (!IsRunningDedicatedServer())
40   Объявляет — TArray<FSoftObjectPath> Requests;
41   Перебор — for (const TSoftObjectPtr<UNiagaraSystem>& SoftSys : Systems)
43     Если (SoftSys.IsPending())
45       Вызывает Requests.Add(SoftSys.ToSoftObjectPath())
49   Если (Requests.Num() > 0)
51     Если (UAssetManager::IsInitialized())
53       Записывает в AsyncLoadHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad(Requests , FStreamableDelegate() , FStreamableManager::AsyncLoadHighPriority , false , false , TEXT("NiagaraDataChannelIsland_HandlerSystems"))
60     Иначе
62       Вызывает LoadSynchronous()
65   Иначе
67     Вызывает PostLoadSystems()
```

<a id="sym-375161"></a>

## FNiagaraSystemCollectionData::LoadSynchronous

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemCollection.cpp, строка 72 · function

```
void FNiagaraSystemCollectionData::LoadSynchronous() const
```

AST · строки 72–85

```
74 Если (!IsRunningDedicatedServer())
76   Перебор — for (const TSoftObjectPtr<UNiagaraSystem>& SoftSys : Systems)
78     Если (SoftSys.IsPending())
80       Вызывает SoftSys.ToSoftObjectPath().TryLoad()
83   Вызывает PostLoadSystems()
```

<a id="sym-375162"></a>

## FNiagaraSystemCollectionData::Release

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemCollection.cpp, строка 87 · function

```
void FNiagaraSystemCollectionData::Release()
```

AST · строки 87–92

```
89 Вызывает AsyncLoadHandle->CancelHandle()
90 Вызывает AsyncLoadHandle.Reset()
91 Вызывает SystemsInternal.Empty()
```

<a id="sym-375163"></a>

## FNiagaraSystemCollectionData::PostLoadSystems

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemCollection.cpp, строка 94 · function

```
void FNiagaraSystemCollectionData::PostLoadSystems() const
```

AST · строки 94–104

```
96 Вызывает check(IsInGameThread())
97 Вызывает SystemsInternal.Reset(Systems.Num())
98 Перебор — for (auto& SoftSys : Systems)
100   Вызывает SystemsInternal.Add(SoftSys.Get())
103 Вызывает AsyncLoadHandle.Reset()
```

<a id="sym-375164"></a>

## UNiagaraSystemCollection::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemCollection.cpp, строка 108 · function

```
void UNiagaraSystemCollection::PostLoad()
```

AST · строки 108–115

```
110 Вызывает Super::PostLoad()
111 Если (bLoadImmediately)
113   Вызывает SystemCollection.LoadAsync()
```

<a id="sym-375165"></a>

## FNiagaraEmitterStateData::PostSerialize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemEmitterState.cpp, строка 9 · function

```
void FNiagaraEmitterStateData::PostSerialize(const FArchive & Ar)
```

AST · строки 9–19

```
11 Если (Ar.IsLoading() && Ar.CustomVer(FNiagaraCustomVersion::GUID) < FNiagaraCustomVersion::EmitterStateAddLoopDelayEnabled)
13   Объявляет — const FNiagaraStatelessRangeFloat LoopDelayRange = LoopDelay.CalculateRange();
14   Если ( LoopDelayRange.ParameterOffset != INDEX_NONE || !FMath::IsNearlyZero(LoopDelayRange.Min) || !FMath::IsNearlyZero(LoopDelayRange.Max) )
16     Записывает в bLoopDelayEnabled значение true
```

<a id="sym-375166"></a>

## FNiagaraSystemGpuComputeProxy::FNiagaraSystemGpuComputeProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 13 · function

```
FNiagaraSystemGpuComputeProxy::FNiagaraSystemGpuComputeProxy(FNiagaraSystemInstance * OwnerInstance)
```

AST · строки 13–74

```
14 Инициализирует — : DebugOwnerInstance(OwnerInstance) , SystemLWCTile(OwnerInstance->GetLWCTile()) , SystemInstanceID(OwnerInstance->GetId())
18 Записывает в bRequiresGlobalDistanceField значение OwnerInstance->RequiresGlobalDistanceField()
19 Записывает в bRequiresDepthBuffer значение OwnerInstance->RequiresDepthBuffer()
20 Записывает в bRequiresEarlyViewData значение OwnerInstance->RequiresEarlyViewData()
21 Записывает в bRequiresViewUniformBuffer значение OwnerInstance->RequiresViewUniformBuffer()
22 Записывает в bRequiresRayTracingScene значение OwnerInstance->RequiresRayTracingScene()
23 Записывает в bRequiresCurrentFrameNDC значение OwnerInstance->RequiresCurrentFrameNDC()
26 Перебор — for ( auto& Emitter : OwnerInstance->GetEmitters() )
28   Если (FNiagaraComputeExecutionContext* ComputeContext = Emitter->GetGPUContext() )
30     Вызывает ComputeContexts.Emplace(ComputeContext)
32   Обновляет GpuCountBufferEstimate операцией += с Emitter->GetGpuCountBufferEstimate()
35 Перебор — for (const auto& Pair : OwnerInstance->GPUDataInterfaces)
37   Объявляет — UNiagaraDataInterface* Interface = Pair.Key.Get();
38   Если (Interface == nullptr)
40     Переходит к следующей итерации — continue;
42   Обновляет GpuCountBufferEstimate операцией += с Interface->GetGpuCountBufferEstimate()
46 Если (bRequiresGlobalDistanceField || bRequiresDepthBuffer || bRequiresRayTracingScene || bRequiresCurrentFrameNDC)
48   Записывает в ComputeTickStage значение ENiagaraGpuComputeTickStage::PostOpaqueRender
50 Иначе
50   Если (bRequiresEarlyViewData)
52     Записывает в ComputeTickStage значение ENiagaraGpuComputeTickStage::PostInitViews
54   Иначе
54     Если (bRequiresViewUniformBuffer)
56       Записывает в ComputeTickStage значение ENiagaraGpuComputeTickStage::PostOpaqueRender
58     Иначе
60       Записывает в ComputeTickStage значение ENiagaraGpuComputeTickStage::PreInitViews
64 Вызывает ENQUEUE_RENDER_COMMAND(SetStaticBuffers)( [RT_Context=this, RT_StaticBuffers=OwnerInstance->GetSystem()->GetStaticBuffers()](FRHICommandListImmediate& RHICmdList) { RT_Context->StaticFloatBuffer = RT_StaticBuffers->GetGpuFloatBuffer(); if (!RT_Context->StaticFloatBuffer.IsValid()) { RT_Context->StaticFloatBuffer = FNiagaraRenderer::GetDummyFloatBuffer(); } } )
```

<a id="sym-375167"></a>

## FNiagaraSystemGpuComputeProxy::FNiagaraSystemGpuComputeProxy::__anonfe146ca50102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 66 · function

```
FNiagaraSystemGpuComputeProxy::FNiagaraSystemGpuComputeProxy::__anonfe146ca50102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 66–72

```
65 Захват лямбды — [RT_Context=this, RT_StaticBuffers=OwnerInstance->GetSystem()->GetStaticBuffers()]
67 Записывает в RT_Context->StaticFloatBuffer значение RT_StaticBuffers->GetGpuFloatBuffer()
68 Если (!RT_Context->StaticFloatBuffer.IsValid())
70   Записывает в RT_Context->StaticFloatBuffer значение FNiagaraRenderer::GetDummyFloatBuffer()
```

<a id="sym-375168"></a>

## FNiagaraSystemGpuComputeProxy::~FNiagaraSystemGpuComputeProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 76 · function

```
FNiagaraSystemGpuComputeProxy::~FNiagaraSystemGpuComputeProxy()
```

AST · строки 76–80

```
78 Вызывает check(IsInRenderingThread())
79 Вызывает check(DebugOwnerComputeDispatchInterface == nullptr)
```

<a id="sym-375169"></a>

## FNiagaraSystemGpuComputeProxy::AddToRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 82 · function

```
void FNiagaraSystemGpuComputeProxy::AddToRenderThread(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface)
```

AST · строки 82–113

```
84 Вызывает check(IsInGameThread())
85 Вызывает check(DebugOwnerComputeDispatchInterface == nullptr)
86 Записывает в DebugOwnerComputeDispatchInterface значение ComputeDispatchInterface
88 Вызывает ENQUEUE_RENDER_COMMAND(AddProxyToComputeDispatchInterface)( [this, ComputeDispatchInterface](FRHICommandListImmediate& RHICmdList) { if (ComputeDispatchInterface) { ComputeDispatchInterface->AddGpuComputeProxy(this); } for (FNiagaraComputeExecutionContext* ComputeContext : ComputeContexts) { ComputeContext->bHasTickedThisFrame_RT = false; ComputeContext->SetCurrentNumInstances(0); ComputeContext->CurrentMaxInstances_RT = 0; ComputeContext->EmitterInstanceReadback.CPUCount = 0; ComputeContext->EmitterInstanceReadback.GPUCountOffset = INDEX_NONE; for (int i=0; i < UE_ARRAY_COUNT(ComputeContext->DataBuffers_RT); ++i) { check(ComputeContext->DataBuffers_RT[i] == nullptr); ComputeContext->DataBuffers_RT[i] = new FNiagaraDataBuffer(ComputeContext->MainDataSet); } } } )
```

<a id="sym-375170"></a>

## FNiagaraSystemGpuComputeProxy::AddToRenderThread::__anonfe146ca50202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 90 · function

```
FNiagaraSystemGpuComputeProxy::AddToRenderThread::__anonfe146ca50202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 90–111

```
89 Захват лямбды — [this, ComputeDispatchInterface]
91 Если (ComputeDispatchInterface)
93   Вызывает ComputeDispatchInterface->AddGpuComputeProxy(this)
96 Перебор — for (FNiagaraComputeExecutionContext* ComputeContext : ComputeContexts)
98   Записывает в ComputeContext->bHasTickedThisFrame_RT значение false
99   Вызывает ComputeContext->SetCurrentNumInstances(0)
100   Записывает в ComputeContext->CurrentMaxInstances_RT значение 0
102   Записывает в ComputeContext->EmitterInstanceReadback.CPUCount значение 0
103   Записывает в ComputeContext->EmitterInstanceReadback.GPUCountOffset значение INDEX_NONE
105   Цикл — for (int i=0; i < UE_ARRAY_COUNT(ComputeContext->DataBuffers_RT); ++i)
107     Вызывает check(ComputeContext->DataBuffers_RT[i] == nullptr)
108     Записывает в ComputeContext->DataBuffers_RT[i] значение new FNiagaraDataBuffer(ComputeContext->MainDataSet)
```

<a id="sym-375171"></a>

## FNiagaraSystemGpuComputeProxy::RemoveFromRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 115 · function

```
void FNiagaraSystemGpuComputeProxy::RemoveFromRenderThread(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface,bool bDeleteProxy)
```

AST · строки 115–150

```
117 Вызывает check(IsInGameThread())
118 Вызывает check(DebugOwnerComputeDispatchInterface == ComputeDispatchInterface)
119 Записывает в DebugOwnerComputeDispatchInterface значение nullptr
121 Вызывает ENQUEUE_RENDER_COMMAND(RemoveFromRenderThread)( [this, ComputeDispatchInterface, bDeleteProxy](FRHICommandListImmediate& RHICmdList) { if (ComputeDispatchInterface) { ComputeDispatchInterface->RemoveGpuComputeProxy(this); } ReleaseTicks(TNumericLimits<int32>::Max(), true); for (FNiagaraComputeExecutionContext* ComputeContext : ComputeContexts) { ComputeContext->ResetInternal(ComputeDispatchInterface); //-TODO: Can we move this inside the context??? for (int i = 0; i < UE_ARRAY_COUNT(ComputeContext->DataBuffers_RT); ++i) { check(ComputeContext->DataBuffers_RT[i]); ComputeContext->DataBuffers_RT[i]->ReleaseGPU(); ComputeContext->DataBuffers_RT[i]->Destroy(); ComputeContext->DataBuffers_RT[i] = nullptr; } } if (bDeleteProxy) { delete this; } } )
```

<a id="sym-375172"></a>

## FNiagaraSystemGpuComputeProxy::RemoveFromRenderThread::__anonfe146ca50302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 123 · function

```
FNiagaraSystemGpuComputeProxy::RemoveFromRenderThread::__anonfe146ca50302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 123–148

```
122 Захват лямбды — [this, ComputeDispatchInterface, bDeleteProxy]
124 Если (ComputeDispatchInterface)
126   Вызывает ComputeDispatchInterface->RemoveGpuComputeProxy(this)
128 Вызывает ReleaseTicks(TNumericLimits<int32>::Max(), true)
130 Перебор — for (FNiagaraComputeExecutionContext* ComputeContext : ComputeContexts)
132   Вызывает ComputeContext->ResetInternal(ComputeDispatchInterface)
135   Цикл — for (int i = 0; i < UE_ARRAY_COUNT(ComputeContext->DataBuffers_RT); ++i)
137     Вызывает check(ComputeContext->DataBuffers_RT[i])
138     Вызывает ComputeContext->DataBuffers_RT[i]->ReleaseGPU()
139     Вызывает ComputeContext->DataBuffers_RT[i]->Destroy()
140     Записывает в ComputeContext->DataBuffers_RT[i] значение nullptr
144 Если (bDeleteProxy)
146   Операция — delete this
```

<a id="sym-375173"></a>

## FNiagaraSystemGpuComputeProxy::ClearTicksFromRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 152 · function

```
void FNiagaraSystemGpuComputeProxy::ClearTicksFromRenderThread(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface)
```

AST · строки 152–163

```
154 Вызывает check(IsInGameThread())
155 Вызывает check(DebugOwnerComputeDispatchInterface == ComputeDispatchInterface)
157 Вызывает ENQUEUE_RENDER_COMMAND(ClearTicksFromProxy)( [this](FRHICommandListImmediate& RHICmdList) { ReleaseTicks(TNumericLimits<int32>::Max(), true); } )
```

<a id="sym-375174"></a>

## FNiagaraSystemGpuComputeProxy::ClearTicksFromRenderThread::__anonfe146ca50402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 159 · function

```
FNiagaraSystemGpuComputeProxy::ClearTicksFromRenderThread::__anonfe146ca50402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Вызывает ReleaseTicks(TNumericLimits<int32>::Max(), true)
```

<a id="sym-375175"></a>

## FNiagaraSystemGpuComputeProxy::QueueTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 165 · function

```
void FNiagaraSystemGpuComputeProxy::QueueTick(FNiagaraGPUSystemTick & Tick)
```

AST · строки 165–200

```
167 Вызывает check(IsInRenderingThread())
169 Если (Tick.IsValid() == false)
171   Вызывает Tick.Destroy()
172   Завершает вызов без значения
181 Вызывает PendingTicks.Add(Tick)
186 Если (Tick.DIInstanceData)
188   Объявляет — uint8* BasePointer = (uint8*)Tick.DIInstanceData->PerInstanceDataForRT;
190   Перебор — for (auto& Pair : Tick.DIInstanceData->InterfaceProxiesToOffsets)
192     Объявляет — FNiagaraDataInterfaceProxy* Proxy = Pair.Key;
195     Объявляет — uint8* InstanceDataPtr = BasePointer + Pair.Value;
196     Вызывает Proxy->ConsumePerInstanceDataFromGameThread(InstanceDataPtr, Tick.SystemInstanceID)
```

<a id="sym-375176"></a>

## FNiagaraSystemGpuComputeProxy::ReleaseTicks

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemGpuComputeProxy.cpp, строка 202 · function

```
void FNiagaraSystemGpuComputeProxy::ReleaseTicks(int32 NumTicksToRelease,bool bLastViewFamily)
```

AST · строки 202–231

```
204 Вызывает check(IsInRenderingThread())
207 Записывает в NumTicksToRelease значение FMath::Min(NumTicksToRelease, PendingTicks.Num())
208 Цикл — for ( int32 iTick=0; iTick < NumTicksToRelease; ++iTick )
210   Объявляет — FNiagaraGPUSystemTick& Tick = PendingTicks[iTick];
211   Вызывает Tick.Destroy()
213 Вызывает PendingTicks.RemoveAt(0, NumTicksToRelease, (NumTicksToRelease == PendingTicks.Num()) ? EAllowShrinking::Yes : EAllowShrinking::No)
215 Перебор — for (FNiagaraComputeExecutionContext* ComputeContext : ComputeContexts)
218   Записывает в ComputeContext->bHasTickedThisFrame_RT значение false
219   Записывает в ComputeContext->CurrentMaxInstances_RT значение 0
222   Если (bLastViewFamily)
225     Цикл — for (int i = 0; i < UE_ARRAY_COUNT(ComputeContext->DataBuffers_RT); ++i)
227       Вызывает ComputeContext->DataBuffers_RT[i]->ClearGPUInstanceCount()
```

<a id="sym-375177"></a>

## FNiagaraSystemInstance::FNiagaraSystemInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 109 · function

```
FNiagaraSystemInstance::FNiagaraSystemInstance(UWorld & InWorld,UNiagaraSystem & InSystem,FNiagaraUserRedirectionParameterStore * InOverrideParameters,USceneComponent * InAttachComponent,ENiagaraTickBehavior InTickBehavior,bool bInPooled)
```

AST с фрагментами · строки 109–179

```
111 Инициализирует — : TickBehavior(InTickBehavior) , SystemInstanceIndex(INDEX_NONE) , SignificanceIndex(INDEX_NONE) , World(&InWorld) , System(&InSystem) , OverrideParameters(InOverrideParameters) , WeakAttachComponent(InAttachComponent) , Age(0.0f) , LastRenderTime(0.0f) , TickCount(0) , RandomSeed(0) , RandomSeedOffset(0) , LODDistance(0.0f) , MaxLODDistance(FLT_MAX) #if NIAGARA_SYSTEM_CAPTURE , bWasSoloPriorToCaptureRequest(false) #endif , GlobalParameters{} , SystemParameters{} , CurrentFrameIndex(1) , ParametersValid(false) , bSolo(false) , bForceSolo(false) , bNotifyOnCompletion(false), bHasGPUEmitters(false), bDataInterfacesHaveTickPrereqs(false), bDataInterfacesHaveTickPostreqs(false) , bDataInterfacesInitialized(false) , bAlreadyBound(false) , bLODDistanceIsValid(false) , bLODDistanceIsOverridden(false) , bPooled(bInPooled) #if WITH_EDITOR , bNeedsUIResync(false) #endif , CachedDeltaSeconds(0.0f) , TimeSinceLastForceUpdateTransform(0.0f) , FixedBounds_GT(ForceInit) , FixedBounds_CNC(ForceInit) , LocalBounds(ForceInit) , RequestedExecutionState(ENiagaraExecutionState::Complete) , ActualExecutionState(ENiagaraExecutionState::Complete) , FeatureLevel(GMaxRHIFeatureLevel)
152 Объявляет — static TAtomic<uint64> IDCounter(1);
153 Записывает в ID значение IDCounter.IncrementExchange()
155 Записывает в LocalBounds значение FBox(FVector::ZeroVector, FVector::ZeroVector)
156 Если (InAttachComponent)
158   Вызывает InstanceParameters.SetOwner(InAttachComponent)
161 Если (FNiagaraGpuComputeDispatchInterface* ComputeDispatchInterface = FNiagaraGpuComputeDispatchInterface::Get(World))
163   Записывает в ComputeDispatchInterfacePtr значение StaticCastSharedRef<FNiagaraGpuComputeDispatchInterface>(ComputeDispatchInterface->AsShared())
165 Записывает в FeatureLevel значение World->GetFeatureLevel()
168 Если (!InSystem.bRequireCurrentFrameData)
170   Записывает в TickBehavior значение ENiagaraTickBehavior::ForceTickFirst
173 Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(InAttachComponent))
175   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneComponentUtils.Reset(NiagaraComponent->CreateSceneComponentUtils());
177   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-375178"></a>

## FNiagaraSystemInstance::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 181 · function

```
void FNiagaraSystemInstance::SetEmitterEnable(FName EmitterName,bool bNewEnableState)
```

AST · строки 181–196

```
183 Перебор — for (const TSharedRef<FNiagaraEmitterInstance, ESPMode::ThreadSafe>& Emitter : Emitters)
185   Если (Emitter->GetEmitterHandle().GetName() == EmitterName)
187     Вызывает Emitter->SetEmitterEnable(bNewEnableState)
188     Завершает вызов без значения
192 Если (FNiagaraUtilities::LogVerboseWarnings())
194   Вызывает UE_LOGF(LogNiagara, Warning, "SetEmitterEnable: Failed to find Emitter(%ls) System(%ls) Component(%ls)", *EmitterName.ToString(), *GetNameSafe(System), *GetFullNameSafe(GetAttachComponent()))
```

<a id="sym-375179"></a>

## FNiagaraSystemInstance::Init

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 198 · function

```
void FNiagaraSystemInstance::Init(bool bInForceSolo)
```

AST · строки 198–220

```
201 Вызывает WaitForConcurrentTickAndFinalize(true)
203 Записывает в bForceSolo значение bInForceSolo
204 Записывает в ActualExecutionState значение ENiagaraExecutionState::Inactive
205 Записывает в RequestedExecutionState значение ENiagaraExecutionState::Inactive
206 Записывает в bAlreadyBound значение false
212 Вызывает Reset(EResetMode::ReInit)
214 Ветка препроцессора — #if WITH_EDITORONLY_DATA
215   Записывает в InstanceParameters.DebugName значение *FString::Printf(TEXT("SystemInstance %p"), this)
217 Ветка препроцессора — #if WITH_EDITOR
218   Вызывает OnInitializedDelegate.Broadcast()
```

<a id="sym-375180"></a>

## FNiagaraSystemInstance::SetRequestedExecutionState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 222 · function

```
void FNiagaraSystemInstance::SetRequestedExecutionState(ENiagaraExecutionState InState)
```

AST · строки 222–239

```
225 Если (RequestedExecutionState != InState && RequestedExecutionState != ENiagaraExecutionState::Disabled)
231   Если (InState == ENiagaraExecutionState::Disabled)
234     Записывает в ActualExecutionState значение ENiagaraExecutionState::Disabled
235     Вызывает Cleanup()
237   Записывает в RequestedExecutionState значение InState
```

<a id="sym-375181"></a>

## FNiagaraSystemInstance::SetActualExecutionState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 241 · function

```
void FNiagaraSystemInstance::SetActualExecutionState(ENiagaraExecutionState InState)
```

AST · строки 241–275

```
245 Если (ActualExecutionState != InState && ActualExecutionState != ENiagaraExecutionState::Disabled)
251   Записывает в ActualExecutionState значение InState
253   Если (ActualExecutionState == ENiagaraExecutionState::Active)
257     Записывает в bNotifyOnCompletion значение true
263     Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
266       Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
267       Если (Emitter == nullptr)
269         Переходит к следующей итерации — continue;
271       Вызывает Emitter->SetExecutionState(ENiagaraExecutionState::Active)
```

<a id="sym-375182"></a>

## FNiagaraSystemInstance::Dump

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 277 · function

```
void FNiagaraSystemInstance::Dump() const
```

AST · строки 277–293

```
279 Если (GetSystemSimulation())
281   Вызывает GetSystemSimulation()->DumpInstance(this)
282   Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
285     Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
286     Если (Emitter == nullptr)
288       Переходит к следующей итерации — continue;
290     Вызывает Emitter->Dump()
```

<a id="sym-375183"></a>

## FNiagaraSystemInstance::DumpTickInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 295 · function

```
void FNiagaraSystemInstance::DumpTickInfo(FOutputDevice & Ar)
```

AST · строки 295–321

```
297 Объявляет — static const UEnum* TickingGroupEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Engine.ETickingGroup"));
299 Объявляет — FString PrereqInfo;
300 Объявляет — UActorComponent* PrereqComponent = GetPrereqComponent();
301 Если (PrereqComponent != nullptr)
303   Объявляет — ETickingGroup PrereqTG = FMath::Max(PrereqComponent->PrimaryComponentTick.TickGroup, PrereqComponent->PrimaryComponentTick.EndTickGroup);
304   Вызывает PrereqInfo.Appendf(TEXT(" PreReq(%s = %s)"), *PrereqComponent->GetFullName(), *TickingGroupEnum->GetNameStringByIndex(PrereqTG))
307 Если (bDataInterfacesHaveTickPrereqs || bDataInterfacesHaveTickPostreqs)
309   Перебор — for (TPair<TWeakObjectPtr<UNiagaraDataInterface>, int32>& Pair : DataInterfaceInstanceDataOffsets)
311     Если (UNiagaraDataInterface* Interface = Pair.Key.Get())
313       Объявляет — ETickingGroup PrereqTG = Interface->CalculateTickGroup(&DataInterfaceInstanceData[Pair.Value]);
314       Объявляет — ETickingGroup PostreqTG = Interface->CalculateFinalTickGroup(&DataInterfaceInstanceData[Pair.Value]);
315       Вызывает PrereqInfo.Appendf(TEXT(" DataInterface(%s = %s - %s)"), *Interface->GetFullName(), *TickingGroupEnum->GetNameStringByIndex(PrereqTG), *TickingGroupEnum->GetNameStringByIndex(PostreqTG))
320 Вызывает Ar.Logf(TEXT("\t\t\tInstance%s"), *PrereqInfo)
```

<a id="sym-375184"></a>

## FNiagaraSystemInstance::RequestCapture

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 324 · function

```
bool FNiagaraSystemInstance::RequestCapture(const FGuid & RequestId)
```

AST · строки 324–373

```
326 Если (IsComplete() || CurrentCapture.IsValid())
328   Возвращает false
332 Вызывает WaitForConcurrentTickAndFinalize()
333 Если (IsComplete())
335   Возвращает false
338 Вызывает UE_LOGF(LogNiagara, Warning, "Capture requested!")
340 Записывает в bWasSoloPriorToCaptureRequest значение bSolo
341 Вызывает SetSolo(true)
344 Объявляет — TSharedRef<TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>>, ESPMode::ThreadSafe> TempCaptureHolder = MakeShared<TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>>, ESPMode::ThreadSafe>();
347 Вызывает TempCaptureHolder->Add(MakeShared<FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>(NAME_None, ENiagaraScriptUsage::SystemSpawnScript, FGuid()))
348 Вызывает TempCaptureHolder->Add(MakeShared<FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>(NAME_None, ENiagaraScriptUsage::SystemUpdateScript, FGuid()))
350 Перебор — for (const FNiagaraEmitterHandle& Handle : GetSystem()->GetEmitterHandles())
352   Объявляет — TArray<UNiagaraScript*> Scripts;
353   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
354   Если (EmitterData && Handle.GetIsEnabled())
356     Вызывает EmitterData->GetScripts(Scripts, false)
358     Перебор — for (UNiagaraScript* Script : Scripts)
360       Если (Script->IsGPUScript(Script->Usage) && EmitterData->SimTarget == ENiagaraSimTarget::CPUSim)
361         Переходит к следующей итерации — continue;
362       Объявляет — TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe> DebugInfoPtr = MakeShared<FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>(Handle.GetIdName(), Script->GetUsage(), Script->GetUsageId());
363       Записывает в DebugInfoPtr->bWritten значение false
365       Вызывает TempCaptureHolder->Add(DebugInfoPtr)
369 Вызывает CapturedFrames.Add(RequestId, TempCaptureHolder)
370 Записывает в CurrentCapture значение TempCaptureHolder
371 Записывает в CurrentCaptureGuid значение MakeShared<FGuid, ESPMode::ThreadSafe>(RequestId)
372 Возвращает true
```

<a id="sym-375185"></a>

## FNiagaraSystemInstance::FinishCapture

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 375 · function

```
void FNiagaraSystemInstance::FinishCapture()
```

AST · строки 375–388

```
377 Если (!CurrentCapture.IsValid())
379   Завершает вызов без значения
383 Вызывает WaitForConcurrentTickAndFinalize()
385 Вызывает SetSolo(bWasSoloPriorToCaptureRequest)
386 Вызывает CurrentCapture.Reset()
387 Вызывает CurrentCaptureGuid.Reset()
```

<a id="sym-375186"></a>

## FNiagaraSystemInstance::QueryCaptureResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 390 · function

```
bool FNiagaraSystemInstance::QueryCaptureResults(const FGuid & RequestId,TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo,ESPMode::ThreadSafe>> & OutCaptureResults)
```

AST · строки 390–443

```
393 Вызывает WaitForConcurrentTickAndFinalize()
395 Если (CurrentCaptureGuid.IsValid() && RequestId == *CurrentCaptureGuid.Get())
397   Возвращает false
400 Объявляет — const TSharedPtr<TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>>, ESPMode::ThreadSafe>* FoundEntry = CapturedFrames.Find(RequestId);
401 Если (FoundEntry != nullptr)
403   Объявляет — TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>>* Array = FoundEntry->Get();
404   Вызывает OutCaptureResults.SetNum(Array->Num())
406   Объявляет — bool bWaitForGPU = false;
408   Цикл — for (int32 i = 0; i < FoundEntry->Get()->Num(); i++)
410     Если ((*Array)[i]->bWaitForGPU && (*Array)[i]->bWritten == false)
412       Записывает в bWaitForGPU значение true
413       Выходит из ближайшего цикла или switch — break;
417   Если (bWaitForGPU)
419     Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
422       Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
423       Если (Emitter == nullptr)
425         Переходит к следующей итерации — continue;
427       Вызывает Emitter->WaitForDebugInfo()
429     Возвращает false
434   Цикл — for (int32 i = 0; i < FoundEntry->Get()->Num(); i++)
436     Записывает в OutCaptureResults[i] значение (*Array)[i]
438   Вызывает CapturedFrames.Remove(RequestId)
439   Возвращает true
442 Возвращает false
```

<a id="sym-375187"></a>

## FNiagaraSystemInstance::GetActiveCaptureResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 445 · function

```
TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo,ESPMode::ThreadSafe>> * FNiagaraSystemInstance::GetActiveCaptureResults()
```

Возвращает результат CurrentCapture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает CurrentCapture.Get()
```

<a id="sym-375188"></a>

## FNiagaraSystemInstance::GetActiveCaptureWrite

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 450 · function

```
TSharedPtr<struct FNiagaraScriptDebuggerInfo,ESPMode::ThreadSafe> FNiagaraSystemInstance::GetActiveCaptureWrite(const FName & InHandleName,ENiagaraScriptUsage InUsage,const FGuid & InUsageId)
```

AST · строки 450–465

```
452 Если (CurrentCapture.IsValid())
454   Объявляет — TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>* FoundEntry = CurrentCapture->FindByPredicate([&](const TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>& Entry) { return Entry->HandleName == InHandleName && UNiagaraScript::IsEquivalentUsage(Entry->Usage, InUsage) && Entry->UsageId == InUsageId; });
459   Если (FoundEntry != nullptr)
461     Возвращает *FoundEntry
464 Возвращает nullptr
```

<a id="sym-375189"></a>

## FNiagaraSystemInstance::GetActiveCaptureWrite::__anonc18a7e0f0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 455 · function

```
FNiagaraSystemInstance::GetActiveCaptureWrite::__anonc18a7e0f0102(const TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe>& Entry)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [&]
456 Возвращает Entry->HandleName == InHandleName && UNiagaraScript::IsEquivalentUsage(Entry->Usage, InUsage) && Entry->UsageId == InUsageId
```

<a id="sym-375190"></a>

## FNiagaraSystemInstance::ShouldCaptureThisFrame

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 467 · function

```
bool FNiagaraSystemInstance::ShouldCaptureThisFrame() const
```

Возвращает результат CurrentCapture.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает CurrentCapture.IsValid()
```

<a id="sym-375191"></a>

## FNiagaraSystemInstance::SetSolo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 473 · function

```
void FNiagaraSystemInstance::SetSolo(bool bInSolo)
```

AST · строки 473–509

```
475 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSetSolo)
476 Если (bSolo == bInSolo)
478   Завершает вызов без значения
482 Вызывает WaitForConcurrentTickDoNotFinalize()
485 Если ( SystemSimulation.IsValid() )
487   Если (bInSolo)
489     Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> NewSoloSim = MakeShared<FNiagaraSystemSimulation, ESPMode::ThreadSafe>();
490     Вызывает NewSoloSim->Init(System, World, true, TG_MAX, FNiagaraParameterCollectionResolver(Cast<UNiagaraComponent>(GetAttachComponent()), System, World))
491     Вызывает NewSoloSim->TransferInstance(this)
493   Иначе
495     Объявляет — const ETickingGroup TickGroup = CalculateTickGroup();
496     Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> NewSim = GetWorldManager()->GetSystemSimulation(TickGroup, System);
498     Вызывает NewSim->TransferInstance(this)
502 Записывает в bSolo значение bInSolo
505 Если (FinalizeRef.IsPending())
507   Вызывает FinalizeTick_GameThread()
```

<a id="sym-375192"></a>

## FNiagaraSystemInstance::SetGpuComputeDebug

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 511 · function

```
void FNiagaraSystemInstance::SetGpuComputeDebug(bool bEnableDebug)
```

AST · строки 511–560

```
513 Ветка препроцессора — #if NIAGARA_COMPUTEDEBUG_ENABLED
514   Если (!ComputeDispatchInterfacePtr.IsValid() || !::IsValid(System))
516     Завершает вызов без значения
519   Если (bEnableDebug)
521     Объявляет — FString SystemName = System->GetName();
522     Если (USceneComponent* Owner = GetAttachComponent())
524       Вызывает SystemName.Append(TEXT("/"))
525       Если (AActor* Actor = Owner->GetTypedOuter<AActor>())
527         Вызывает SystemName.Append(GetNameSafe(Actor))
529       Иначе
531         Вызывает SystemName.Append(GetNameSafe(Owner))
535     Вызывает ENQUEUE_RENDER_COMMAND(NiagaraAddGPUSystemDebug) ( [RT_ComputeDispatchInterface=ComputeDispatchInterfacePtr.Get(), RT_InstanceID = GetId(), RT_SystemName = SystemName](FRHICommandListImmediate& RHICmdList) { if (FNiagaraGpuComputeDebug* GpuComputeDebug = RT_ComputeDispatchInterface->GetGpuComputeDebugPrivate()) { GpuComputeDebug->AddSystemInstance(RT_InstanceID, RT_SystemName); } } )
546   Иначе
548     Вызывает ENQUEUE_RENDER_COMMAND(NiagaraRemoveGPUSystemDebug) ( [RT_ComputeDispatchInterface=ComputeDispatchInterfacePtr.Get(), RT_InstanceID = GetId()](FRHICommandListImmediate& RHICmdList) { if (FNiagaraGpuComputeDebug* GpuComputeDebug = RT_ComputeDispatchInterface->GetGpuComputeDebugPrivate()) { GpuComputeDebug->RemoveSystemInstance(RT_InstanceID); } } )
```

<a id="sym-375193"></a>

## FNiagaraSystemInstance::SetGpuComputeDebug::__anonc18a7e0f0202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 538 · function

```
FNiagaraSystemInstance::SetGpuComputeDebug::__anonc18a7e0f0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 538–543

```
537 Захват лямбды — [RT_ComputeDispatchInterface=ComputeDispatchInterfacePtr.Get(), RT_InstanceID = GetId(), RT_SystemName = SystemName]
539 Если (FNiagaraGpuComputeDebug* GpuComputeDebug = RT_ComputeDispatchInterface->GetGpuComputeDebugPrivate())
541   Вызывает GpuComputeDebug->AddSystemInstance(RT_InstanceID, RT_SystemName)
```

<a id="sym-375194"></a>

## FNiagaraSystemInstance::SetGpuComputeDebug::__anonc18a7e0f0302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 551 · function

```
FNiagaraSystemInstance::SetGpuComputeDebug::__anonc18a7e0f0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 551–556

```
550 Захват лямбды — [RT_ComputeDispatchInterface=ComputeDispatchInterfacePtr.Get(), RT_InstanceID = GetId()]
552 Если (FNiagaraGpuComputeDebug* GpuComputeDebug = RT_ComputeDispatchInterface->GetGpuComputeDebugPrivate())
554   Вызывает GpuComputeDebug->RemoveSystemInstance(RT_InstanceID)
```

<a id="sym-375195"></a>

## FNiagaraSystemInstance::SetWarmupSettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 562 · function

```
void FNiagaraSystemInstance::SetWarmupSettings(int32 InWarmupTickCount,float InWarmupTickDelta)
```

AST · строки 562–566

```
564 Записывает в WarmupTickCount значение InWarmupTickCount
565 Записывает в WarmupTickDelta значение InWarmupTickDelta
```

<a id="sym-375196"></a>

## FNiagaraSystemInstance::GetPrereqComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 568 · function

```
UActorComponent * FNiagaraSystemInstance::GetPrereqComponent() const
```

AST · строки 568–580

```
570 Объявляет — UActorComponent* PrereqComponent = GetAttachComponent();
575 Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(PrereqComponent))
577   Записывает в PrereqComponent значение NiagaraComponent->GetAttachParent()
579 Возвращает PrereqComponent
```

<a id="sym-375197"></a>

## FNiagaraSystemInstance::Activate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 582 · function

```
void FNiagaraSystemInstance::Activate(EResetMode InResetMode)
```

AST · строки 582–605

```
584 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemActivate)
586 Если (::IsValid(System) && System->IsValid() && IsReadyToRun())
588   Если (GNiagaraAllowDeferredReset && SystemInstanceIndex != INDEX_NONE && FinalizeRef.IsPending() )
590     Записывает в DeferredResetMode значение InResetMode
592   Иначе
595     Вызывает WaitForConcurrentTickAndFinalize()
597     Записывает в DeferredResetMode значение EResetMode::None
598     Вызывает Reset(InResetMode)
601 Иначе
603   Вызывает SetRequestedExecutionState(ENiagaraExecutionState::Disabled)
```

<a id="sym-375198"></a>

## FNiagaraSystemInstance::Deactivate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 607 · function

```
void FNiagaraSystemInstance::Deactivate(bool bImmediate)
```

AST · строки 607–628

```
609 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemDeactivate)
612 Записывает в DeferredResetMode значение EResetMode::None
614 Если (bImmediate)
617   Вызывает WaitForConcurrentTickAndFinalize()
619   Если (!IsComplete())
621     Вызывает Complete(true)
624 Иначе
626   Вызывает SetRequestedExecutionState(ENiagaraExecutionState::Inactive)
```

<a id="sym-375199"></a>

## FNiagaraSystemInstance::AllocateSystemInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 630 · function

```
bool FNiagaraSystemInstance::AllocateSystemInstance(FNiagaraSystemInstancePtr & OutSystemInstanceAllocation,UWorld & InWorld,UNiagaraSystem & InSystem,FNiagaraUserRedirectionParameterStore * InOverrideParameters,USceneComponent * InAttachComponent,ENiagaraTickBehavior InTickBehavior,bool bInPooled)
```

AST · строки 630–635

```
633 Записывает в OutSystemInstanceAllocation значение MakeShared<FNiagaraSystemInstance, ESPMode::ThreadSafe>(InWorld, InSystem, InOverrideParameters, InAttachComponent, InTickBehavior, bInPooled)
634 Возвращает true
```

<a id="sym-375200"></a>

## FNiagaraSystemInstance::DeallocateSystemInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 637 · function

```
bool FNiagaraSystemInstance::DeallocateSystemInstance(FNiagaraSystemInstancePtr & SystemInstanceAllocation)
```

AST · строки 637–672

```
639 Если (SystemInstanceAllocation.IsValid())
641   Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> SystemSim = SystemInstanceAllocation->GetSystemSimulation();
644   Если (SystemInstanceAllocation->SystemInstanceIndex != INDEX_NONE)
646     Вызывает SystemSim->RemoveInstance(SystemInstanceAllocation.Get())
648   Вызывает SystemInstanceAllocation->UnbindParameters()
651   Если (SystemInstanceAllocation->SystemGpuComputeProxy)
653     Объявляет — FNiagaraSystemGpuComputeProxy* Proxy = SystemInstanceAllocation->SystemGpuComputeProxy.Release();
654     Вызывает Proxy->RemoveFromRenderThread(SystemInstanceAllocation->GetComputeDispatchInterface(), true)
658   Объявляет — FNiagaraWorldManager* WorldManager = SystemInstanceAllocation->GetWorldManager();
659   Вызывает check(WorldManager != nullptr)
662   Записывает в SystemInstanceAllocation->OverrideParameters значение nullptr
663   Вызывает SystemInstanceAllocation->OnPostTickDelegate.Unbind()
664   Вызывает SystemInstanceAllocation->OnCompleteDelegate.Unbind()
666   Вызывает WorldManager->DestroySystemInstance(SystemInstanceAllocation)
667   Вызывает check(SystemInstanceAllocation == nullptr)
669 Записывает в SystemInstanceAllocation значение nullptr
671 Возвращает true
```

<a id="sym-375201"></a>

## FNiagaraSystemInstance::Complete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 674 · function

```
void FNiagaraSystemInstance::Complete(bool bExternalCompletion)
```

AST · строки 674–731

```
676 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemComplete)
679 Объявляет — bool bNeedToNotifyOthers = bNotifyOnCompletion;
683 Если (SystemInstanceIndex != INDEX_NONE)
685   Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> SystemSim = GetSystemSimulation();
686   Вызывает SystemSim->RemoveInstance(this)
688   Вызывает SetActualExecutionState(ENiagaraExecutionState::Complete)
689   Вызывает SetRequestedExecutionState(ENiagaraExecutionState::Complete)
691   Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
693     Вызывает Emitter->HandleCompletion(true)
696 Иначе
698   Вызывает SetActualExecutionState(ENiagaraExecutionState::Complete)
699   Вызывает SetRequestedExecutionState(ENiagaraExecutionState::Complete)
702 Вызывает DestroyDataInterfaceInstanceData()
704 Если (SystemGpuComputeProxy)
706   Объявляет — FNiagaraSystemGpuComputeProxy* Proxy = SystemGpuComputeProxy.Release();
707   Вызывает Proxy->RemoveFromRenderThread(GetComputeDispatchInterface(), true)
710 Если (!bPooled)
712   Вызывает UnbindParameters(true)
716 Объявляет — FNiagaraWorldManager* WorldManager = GetWorldManager();
717 Если (WorldManager && WorldManager->UseTickPasses())
719   Записывает в SystemSimulation значение nullptr
722 Если (bNeedToNotifyOthers)
725   Записывает в bNotifyOnCompletion значение false
726   Если (OnCompleteDelegate.IsBound())
728     Вызывает OnCompleteDelegate.Execute(bExternalCompletion)
```

<a id="sym-375202"></a>

## FNiagaraSystemInstance::OnPooledReuse

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 733 · function

```
void FNiagaraSystemInstance::OnPooledReuse(UWorld & NewWorld)
```

AST · строки 733–746

```
735 Записывает в World значение &NewWorld
737 Записывает в WorldTransform значение FTransform()
738 Вызывает FixedBounds_GT.Init()
739 Вызывает FixedBounds_CNC.Init()
740 Вызывает PreviousLocation.Reset()
742 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
744   Вызывает Emitter->OnPooledReuse()
```

<a id="sym-375203"></a>

## FNiagaraSystemInstance::SetPaused

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 748 · function

```
void FNiagaraSystemInstance::SetPaused(bool bInPaused)
```

AST · строки 748–773

```
750 Если (bInPaused == IsPaused())
752   Завершает вызов без значения
756 Вызывает WaitForConcurrentTickAndFinalize()
758 Если (SystemInstanceIndex != INDEX_NONE)
760   Объявляет — FNiagaraSystemSimulation* SystemSim = GetSystemSimulation().Get();
761   Если (SystemSim)
763     Если (bInPaused)
765       Вызывает SystemSim->PauseInstance(this)
767     Иначе
769       Вызывает SystemSim->UnpauseInstance(this)
```

<a id="sym-375204"></a>

## FNiagaraSystemInstance::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 775 · function

```
void FNiagaraSystemInstance::Reset(EResetMode Mode)
```

AST · строки 775–922

```
777 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemReset)
778 Объявляет — FScopeCycleCounterUObject AdditionalScope(GetSystem(), GET_STATID(STAT_NiagaraSystemReset));
780 Если (Mode == EResetMode::None)
787   Завершает вызов без значения
791 Вызывает WaitForConcurrentTickAndFinalize()
793 Записывает в LastRenderTime значение static_cast<float>(World->GetTimeSeconds())
795 Вызывает SetPaused(false)
797 Если (SystemSimulation.IsValid())
799   Вызывает SystemSimulation->RemoveInstance(this)
801 Иначе
803   Записывает в Mode значение EResetMode::ReInit
807 Если (IsDisabled())
809   Записывает в Mode значение EResetMode::ReInit
814 Если (SystemGpuComputeProxy.IsValid())
816   Если (IsComplete() || (Mode != EResetMode::ResetSystem))
818     Объявляет — FNiagaraSystemGpuComputeProxy* Proxy = SystemGpuComputeProxy.Release();
819     Вызывает Proxy->RemoveFromRenderThread(GetComputeDispatchInterface(), true)
824 Записывает в LWCTile значение FVector3f::ZeroVector
825 Если (USceneComponent* AttachComponent = GetAttachComponent())
827   Записывает в WorldTransform значение AttachComponent->GetComponentToWorld()
828   Если (GetSystem()->SupportsLargeWorldCoordinates())
830     Записывает в LWCTile значение FLargeWorldRenderScalar::GetTileFor(AttachComponent->GetComponentLocation())
831     Вызывает WorldTransform.AddToTranslation(FVector(LWCTile) * -FLargeWorldRenderScalar::GetTileSize())
837 Объявляет — bool bBindParams = IsComplete();
838 Если (Mode == EResetMode::ResetSystem)
841   Вызывает ResetInternal(false)
843 Иначе
843   Если (Mode == EResetMode::ResetAll)
846     Вызывает ResetInternal(true)
847     Записывает в bBindParams значение !IsDisabled()
849   Иначе
849     Если (Mode == EResetMode::ReInit)
852       Вызывает ReInitInternal()
853       Записывает в bBindParams значение !IsDisabled()
857 Объявляет — bool bHasActiveEmitters = false;
858 Перебор — for (auto& Inst : Emitters)
860   Если (!Inst->IsComplete())
862     Записывает в bHasActiveEmitters значение true
863     Выходит из ближайшего цикла или switch — break;
867 Вызывает SetRequestedExecutionState(ENiagaraExecutionState::Active)
868 Если (bHasActiveEmitters)
870   Если (bBindParams)
872     Вызывает ResetParameters()
873     Вызывает BindParameters()
876   Вызывает SetActualExecutionState(ENiagaraExecutionState::Active)
878   Если (bBindParams)
880     Вызывает InitDataInterfaces()
884   Если (!IsComplete())
887     Если (bHasGPUEmitters && !SystemGpuComputeProxy.IsValid())
889       Вызывает SystemGpuComputeProxy.Reset(new FNiagaraSystemGpuComputeProxy(this))
890       Вызывает SystemGpuComputeProxy->AddToRenderThread(GetComputeDispatchInterface())
894     Записывает в RandomSeed значение GetSystem()->NeedsDeterminism() ? GetSystem()->GetRandomSeed() : FMath::Rand()
897     Вызывает SystemSimulation->AddInstance(this)
899     Объявляет — int32 WarmupTicks = WarmupTickCount;
900     Объявляет — float WarmupDt = WarmupTickDelta;
901     Если (WarmupTickCount == -1)
903       Записывает в WarmupTicks значение System->GetWarmupTickCount()
904       Записывает в WarmupDt значение System->GetWarmupTickDelta()
907     Если (WarmupTicks > 0 && WarmupDt > SMALL_NUMBER)
909       Вызывает AdvanceSimulation(WarmupTicks, WarmupDt)
912       Записывает в Age значение 0.0f
913       Записывает в TickCount значение 0
917 Иначе
919   Вызывает SetActualExecutionState(ENiagaraExecutionState::Complete)
920   Вызывает Complete(true)
```

<a id="sym-375205"></a>

## FNiagaraSystemInstance::ResetInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 924 · function

```
void FNiagaraSystemInstance::ResetInternal(bool bResetSimulations)
```

AST · строки 924–980

```
926 Вызывает check(SystemInstanceIndex == INDEX_NONE)
927 Вызывает ensure(!FinalizeRef.IsPending())
929 Записывает в Age значение 0
930 Записывает в TickCount значение 0
931 Записывает в CachedDeltaSeconds значение 0.0f
932 Вызывает InitSystemState()
934 Если (!bLODDistanceIsOverridden)
936   Записывает в bLODDistanceIsValid значение false
939 Записывает в TotalGPUParamSize значение 0
940 Записывает в ActiveGPUEmitterCount значение 0
941 Записывает в GPUParamIncludeInterpolation значение false
944 Если (!::IsValid(System) || IsDisabled())
946   Завершает вызов без значения
949 Ветка препроцессора — #if WITH_EDITOR
950   Вызывает check(World)
951   Если (OverrideParameters && World->WorldType == EWorldType::Editor)
953     Вызывает BindParameters()
954     Вызывает InitDataInterfaces()
958 Объявляет — bool bAllReadyToRun = IsReadyToRun();
959 Если (!bAllReadyToRun)
961   Завершает вызов без значения
964 Если (!System->IsValid())
966   Вызывает SetRequestedExecutionState(ENiagaraExecutionState::Disabled)
967   Вызывает UE_LOGF(LogNiagara, Warning, "Failed to activate Niagara System due to invalid asset! System(%ls) Component(%ls)", *System->GetName(), *GetFullNameSafe(GetAttachComponent()))
968   Завершает вызов без значения
971 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
973   Вызывает Emitter->ResetSimulation(bResetSimulations)
976 Ветка препроцессора — #if WITH_EDITOR
978   Вызывает OnResetDelegate.Broadcast()
```

<a id="sym-375206"></a>

## FNiagaraSystemInstance::CreateParameterCollectionResolver

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 982 · function

```
const FNiagaraParameterCollectionResolver FNiagaraSystemInstance::CreateParameterCollectionResolver() const
```

AST · строки 982–985

```
984 Возвращает FNiagaraParameterCollectionResolver(Cast<UNiagaraComponent>(GetAttachComponent()), System, World)
```

<a id="sym-375207"></a>

## FNiagaraSystemInstance::AdvanceSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 987 · function

```
void FNiagaraSystemInstance::AdvanceSimulation(int32 TickCountToSimulate,float TickDeltaSeconds)
```

AST · строки 987–1010

```
989 Если (TickCountToSimulate > 0 && !IsPaused())
992   Вызывает WaitForConcurrentTickAndFinalize()
993   Если (IsComplete())
995     Завершает вызов без значения
998   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemAdvanceSim)
999   Объявляет — bool bWasSolo = bSolo;
1000   Вызывает SetSolo(true)
1002   Цикл — for (int32 TickIdx = 0; TickIdx < TickCountToSimulate; ++TickIdx)
1006     Вызывает ManualTick(TickDeltaSeconds, nullptr)
1008   Вызывает SetSolo(bWasSolo)
```

<a id="sym-375208"></a>

## FNiagaraSystemInstance::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1012 · function

```
bool FNiagaraSystemInstance::IsReadyToRun() const
```

AST · строки 1012–1041

```
1015 Если (World == nullptr || World->bIsTearingDown)
1017   Возвращает false
1021 Если (!::IsValid(System) || !System->IsReadyToRun())
1023   Возвращает false
1027 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
1030   Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
1031   Если (Emitter == nullptr)
1033     Переходит к следующей итерации — continue;
1035   Если (!Emitter->IsReadyToRun())
1037     Возвращает false
1040 Возвращает true
```

<a id="sym-375209"></a>

## FNiagaraSystemInstance::ReInitInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1043 · function

```
void FNiagaraSystemInstance::ReInitInternal()
```

AST · строки 1043–1123

```
1045 Вызывает check(SystemInstanceIndex == INDEX_NONE)
1046 Вызывает ensure(!FinalizeRef.IsPending())
1048 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemReinit)
1050 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
1051 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1052 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1054 Записывает в Age значение 0
1055 Записывает в TickCount значение 0
1056 Записывает в LocalBounds значение FBox(FVector::ZeroVector, FVector::ZeroVector)
1057 Записывает в CachedDeltaSeconds значение 0.0f
1058 Записывает в bAlreadyBound значение false
1059 Записывает в bSolo значение bForceSolo
1060 Вызывает InitSystemState()
1062 Если (!::IsValid(System))
1064   Завершает вызов без значения
1068 Записывает в RequestedExecutionState значение ENiagaraExecutionState::Inactive
1069 Записывает в ActualExecutionState значение ENiagaraExecutionState::Inactive
1072 Записывает в bSolo значение bForceSolo
1074 Объявляет — bool bAllReadyToRun = IsReadyToRun();
1075 Если (!bAllReadyToRun)
1077   Завершает вызов без значения
1080 Если (!System->IsValid())
1082   Вызывает SetRequestedExecutionState(ENiagaraExecutionState::Disabled)
1083   Если ( Emitters.Num() != 0 )
1085     Вызывает UE_LOGF(LogNiagara, Warning, "Failed to activate Niagara System due to invalid asset! System(%ls) Component(%ls)", *System->GetName(), *GetFullNameSafe(GetAttachComponent()))
1087   Завершает вызов без значения
1090 Если (bSolo)
1092   Если (!SystemSimulation.IsValid())
1094     Записывает в SystemSimulation значение MakeShared<FNiagaraSystemSimulation, ESPMode::ThreadSafe>()
1095     Вызывает SystemSimulation->Init(System, World, true, TG_MAX, FNiagaraParameterCollectionResolver(Cast<UNiagaraComponent>(GetAttachComponent()), System, World))
1098 Иначе
1100   Объявляет — const ETickingGroup TickGroup = CalculateTickGroup();
1101   Записывает в SystemSimulation значение GetWorldManager()->GetSystemSimulation(TickGroup, System)
1105 Объявляет — const FNiagaraSystemCompiledData& SystemCompiledData = System->GetSystemCompiledData();
1106 Записывает в InstanceParameters значение SystemCompiledData.InstanceParamStore
1109 Вызывает Emitters.Reset()
1110 Вызывает InitEmitters()
1113 Вызывает InstanceParameters.Rebind()
1115 Вызывает TickInstanceParameters_GameThread(0.01f)
1116 Вызывает TickInstanceParameters_Concurrent()
1118 Ветка препроцессора — #if WITH_EDITOR
1120   Вызывает OnResetDelegate.Broadcast()
```

<a id="sym-375210"></a>

## FNiagaraSystemInstance::ResetParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1125 · function

```
void FNiagaraSystemInstance::ResetParameters()
```

AST · строки 1125–1145

```
1127 Если (!::IsValid(System))
1129   Завершает вызов без значения
1132 Записывает в CurrentFrameIndex значение 1
1133 Записывает в ParametersValid значение false
1135 Записывает в GlobalParameters[0] значение FNiagaraGlobalParameters()
1136 Записывает в GlobalParameters[1] значение FNiagaraGlobalParameters()
1137 Записывает в SystemParameters[0] значение FNiagaraSystemParameters()
1138 Записывает в SystemParameters[1] значение FNiagaraSystemParameters()
1139 Записывает в OwnerParameters[0] значение FNiagaraOwnerParameters()
1140 Записывает в OwnerParameters[1] значение FNiagaraOwnerParameters()
1142 Вызывает EmitterParameters.Reset(Emitters.Num() * 2)
1143 Вызывает EmitterParameters.AddDefaulted(Emitters.Num() * 2)
1144 Вызывает GatheredInstanceParameters.Init(Emitters.Num())
```

<a id="sym-375211"></a>

## FNiagaraSystemInstance::~FNiagaraSystemInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1147 · function

```
FNiagaraSystemInstance::~FNiagaraSystemInstance()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1147–1158

```
1153 Вызывает Cleanup()
```

<a id="sym-375212"></a>

## FNiagaraSystemInstance::Cleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1160 · function

```
void FNiagaraSystemInstance::Cleanup()
```

AST · строки 1160–1188

```
1163 Вызывает WaitForConcurrentTickDoNotFinalize(true)
1165 Если (SystemInstanceIndex != INDEX_NONE)
1167   Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> SystemSim = GetSystemSimulation();
1168   Вызывает SystemSim->RemoveInstance(this)
1171 Вызывает check(!FinalizeRef.IsPending())
1173 Вызывает DestroyDataInterfaceInstanceData()
1175 Если (SystemGpuComputeProxy)
1177   Объявляет — FNiagaraSystemGpuComputeProxy* Proxy = SystemGpuComputeProxy.Release();
1178   Вызывает Proxy->RemoveFromRenderThread(GetComputeDispatchInterface(), true)
1181 Вызывает UnbindParameters()
1184 Вызывает Emitters.Empty(0)
1187 Вызывает ClearEventDataSets()
```

<a id="sym-375213"></a>

## FNiagaraSystemInstance::BindParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1190 · function

```
void FNiagaraSystemInstance::BindParameters()
```

AST · строки 1190–1211

```
1192 Если (OverrideParameters != nullptr)
1194   Если (!bAlreadyBound)
1197     Вызывает OverrideParameters->Bind(&InstanceParameters)
1200 Иначе
1202   Вызывает UE_LOGF(LogNiagara, Warning, "OverrideParameters is null.  Component(%ls) System(%ls)", *GetFullNameSafe(GetAttachComponent()), *GetFullNameSafe(GetSystem()))
1205 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1207   Вызывает Emitter->BindParameters(bAlreadyBound)
1210 Записывает в bAlreadyBound значение true
```

<a id="sym-375214"></a>

## FNiagaraSystemInstance::UnbindParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1213 · function

```
void FNiagaraSystemInstance::UnbindParameters(bool bFromComplete)
```

AST · строки 1213–1235

```
1215 Если (OverrideParameters != nullptr)
1217   Если (!bFromComplete)
1220     Вызывает OverrideParameters->Unbind(&InstanceParameters)
1223   Если (SystemSimulation.IsValid() && SystemSimulation->GetIsSolo())
1225     Вызывает OverrideParameters->Unbind(&SystemSimulation->GetSpawnExecutionContext()->Parameters)
1226     Вызывает OverrideParameters->Unbind(&SystemSimulation->GetUpdateExecutionContext()->Parameters)
1230 Записывает в bAlreadyBound значение bFromComplete && bAlreadyBound
1231 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1233   Вызывает Emitter->UnbindParameters(bFromComplete)
```

<a id="sym-375215"></a>

## FNiagaraSystemInstance::RebindParameterCollection

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1237 · function

```
void FNiagaraSystemInstance::RebindParameterCollection(UNiagaraParameterCollectionInstance * OldCollection,UNiagaraParameterCollectionInstance * NewCollection)
```

AST · строки 1237–1269

```
1239 Вызывает check(OldCollection && NewCollection)
1240 Вызывает check(OldCollection->GetParent() == NewCollection->GetParent())
1242 Вызывает WaitForConcurrentTickDoNotFinalize(true)
1245 Если (ensure(IsSolo()))
1247   Объявляет — UNiagaraParameterCollection* CollectionParent = OldCollection->GetParent();
1248   Перебор — for (FNiagaraScriptExecutionContextBase* ScriptExecutionContext : { SystemSimulation->GetSpawnExecutionContext() , SystemSimulation->GetUpdateExecutionContext() })
1250     Если (ScriptExecutionContext->Script->GetCachedParameterCollectionReferences().Contains(CollectionParent))
1252       Вызывает OldCollection->GetParameterStore().Unbind(&ScriptExecutionContext->Parameters)
1253       Вызывает NewCollection->GetParameterStore().Bind(&ScriptExecutionContext->Parameters)
1258 Перебор — for (FNiagaraEmitterInstanceRef& Simulation : Emitters)
1260   Вызывает Simulation->RebindParameterCollection(OldCollection, NewCollection)
1265 Если (NewCollection->GetParameterStore().GetDataInterfaces().Num() > 0)
1267   Вызывает InitDataInterfaces()
```

<a id="sym-375216"></a>

## FNiagaraSystemInstance::BindToParameterStore

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1271 · function

```
void FNiagaraSystemInstance::BindToParameterStore(FNiagaraParameterStore & ParameterStore)
```

AST · строки 1271–1290

```
1273 Если (ParameterStore.IsEmpty())
1275   Завершает вызов без значения
1278 Если (SystemSimulation.IsValid())
1280   Вызывает SystemSimulation->GetSpawnExecutionContext()->Parameters.Bind(&ParameterStore)
1281   Вызывает SystemSimulation->GetUpdateExecutionContext()->Parameters.Bind(&ParameterStore)
1284 Вызывает InstanceParameters.Bind(&ParameterStore)
1286 Если (OverrideParameters)
1288   Вызывает OverrideParameters->Bind(&ParameterStore)
```

<a id="sym-375217"></a>

## FNiagaraSystemInstance::UnbindFromParameterStore

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1292 · function

```
void FNiagaraSystemInstance::UnbindFromParameterStore(FNiagaraParameterStore & ParameterStore)
```

AST · строки 1292–1311

```
1294 Если (ParameterStore.IsEmpty())
1296   Завершает вызов без значения
1299 Если (SystemSimulation.IsValid())
1301   Вызывает SystemSimulation->GetSpawnExecutionContext()->Parameters.Unbind(&ParameterStore)
1302   Вызывает SystemSimulation->GetUpdateExecutionContext()->Parameters.Unbind(&ParameterStore)
1305 Вызывает InstanceParameters.Unbind(&ParameterStore)
1307 Если (OverrideParameters)
1309   Вызывает OverrideParameters->Unbind(&ParameterStore)
```

<a id="sym-375218"></a>

## FNiagaraSystemInstance::GetLWCConverter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1313 · function

```
FNiagaraLWCConverter FNiagaraSystemInstance::GetLWCConverter(bool bLocalSpaceEmitter) const
```

AST · строки 1313–1320

```
1315 Если (bLocalSpaceEmitter)
1317   Возвращает FNiagaraLWCConverter()
1319 Возвращает FNiagaraLWCConverter(FVector(LWCTile) * FLargeWorldRenderScalar::GetTileSize())
```

<a id="sym-375219"></a>

## FNiagaraSystemInstance::GetLWCSimToWorld

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1322 · function

```
FTransform FNiagaraSystemInstance::GetLWCSimToWorld(bool bLocalSpaceEmitter) const
```

AST · строки 1322–1331

```
1324 Объявляет — FTransform SimToWorld;
1325 Если (bLocalSpaceEmitter)
1327   Записывает в SimToWorld значение WorldTransform
1329 Вызывает SimToWorld.AddToTranslation(FVector(LWCTile) * FLargeWorldRenderScalar::GetTileSize())
1330 Возвращает SimToWorld
```

<a id="sym-375220"></a>

## FNiagaraSystemInstance::UpdateLWCTile

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1333 · function

```
void FNiagaraSystemInstance::UpdateLWCTile(const FVector3f & InLWCTile,FNiagaraDataSet & EmitterDataSet)
```

AST · строки 1333–1400

```
1335 Объявляет — const ENiagaraLwcTileUpdateMode TileUpdateMode = System->GetLargeWorldCoordinateTileUpdateMode();
1336 Объявляет — const FVector3f TileDifference(LWCTile - InLWCTile);
1339 Объявляет — bool bResetSimulation = false;
1340 Выбор ветви — switch (TileUpdateMode)
1342   Ветка ENiagaraLwcTileUpdateMode::ResetSimulation
1343     Записывает в bResetSimulation значение true
1344     Выходит из ближайшего цикла или switch — break;
1346   Ветка ENiagaraLwcTileUpdateMode::RebaseOrResetSimulation
1347     Записывает в bResetSimulation значение TileDifference.GetAbsMax() >= GetDefault<UNiagaraSettings>()->LargeWorldCoordinateMaxTilesBeforeReset
1348     Выходит из ближайшего цикла или switch — break;
1352 Если ( bResetSimulation )
1354   Если (TickCount > 1)
1356     Вызывает UE_LOGF(LogNiagara, Warning, "NiagaraComponent(%ls - %ls) required LWC tile recache and was reset.", *GetFullNameSafe(GetAttachComponent()), *GetFullNameSafe(System))
1358   Вызывает Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
1359   Завершает вызов без значения
1363 Объявляет — const FVector LWCTileShift = FVector(TileDifference) * UE_LWC_RENDER_TILE_SIZE;
1364 Объявляет — const FVector3f TileShift(LWCTileShift);
1366 Вызывает WorldTransform.AddToTranslation(LWCTileShift)
1367 Если (PreviousLocation.IsSet())
1369   Записывает в PreviousLocation значение PreviousLocation.GetValue() + LWCTileShift
1372 Перебор — for (FNiagaraOwnerParameters& Parameters : OwnerParameters)
1374   Записывает в Parameters.EngineLocalToWorld значение Parameters.EngineLocalToWorld.ConcatTranslation(TileShift)
1375   Записывает в Parameters.EngineWorldToLocal значение Parameters.EngineLocalToWorld.Inverse()
1376   Записывает в Parameters.EngineLocalToWorldTransposed значение Parameters.EngineLocalToWorld.GetTransposed()
1377   Записывает в Parameters.EngineWorldToLocalTransposed значение Parameters.EngineWorldToLocal.GetTransposed()
1378   Записывает в Parameters.EngineLocalToWorldNoScale значение Parameters.EngineLocalToWorldNoScale.ConcatTranslation(TileShift)
1379   Записывает в Parameters.EngineWorldToLocalNoScale значение Parameters.EngineLocalToWorldNoScale.Inverse()
1380   Обновляет Parameters.EnginePosition операцией += с TileShift
1381   Записывает в Parameters.EngineLWCTile значение InLWCTile
1385 Вызывает GatheredInstanceParameters.ComponentTrans.AddToTranslation(LWCTileShift)
1388 Вызывает NiagaraLWCHelper::RebaseDataSet(TileShift, EmitterDataSet, SystemInstanceIndex)
1389 Вызывает NiagaraLWCHelper::RebaseEmitters(TileShift, Emitters, ComputeDispatchInterfacePtr.Get())
1394 Записывает в LWCTile значение InLWCTile
1396 Если (USceneComponent* Component = GetAttachComponent())
1398   Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-375221"></a>

## FNiagaraSystemInstance::GetWorldManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1402 · function

```
FNiagaraWorldManager * FNiagaraSystemInstance::GetWorldManager() const
```

AST · строки 1402–1406

```
1404 Вызывает check(World)
1405 Возвращает FNiagaraWorldManager::Get(World)
```

<a id="sym-375222"></a>

## FNiagaraSystemInstance::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1408 · function

```
bool FNiagaraSystemInstance::RequiresGlobalDistanceField() const
```

AST · строки 1408–1430

```
1410 Если (!bHasGPUEmitters)
1412   Возвращает false
1415 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1417   Если (FNiagaraComputeExecutionContext* GPUContext = Emitter->GetGPUContext())
1419     Перебор — for (UNiagaraDataInterface* DataInterface : GPUContext->CombinedParamStore.GetDataInterfaces())
1421       Если (DataInterface && DataInterface->RequiresGlobalDistanceField())
1423         Возвращает true
1429 Возвращает false
```

<a id="sym-375223"></a>

## FNiagaraSystemInstance::RequiresDepthBuffer

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1432 · function

```
bool FNiagaraSystemInstance::RequiresDepthBuffer() const
```

AST · строки 1432–1455

```
1434 Если (!bHasGPUEmitters)
1436   Возвращает false
1439 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1441   Объявляет — FNiagaraComputeExecutionContext* GPUContext = Emitter->GetGPUContext();
1442   Если (GPUContext)
1444     Перебор — for (UNiagaraDataInterface* DataInterface : GPUContext->CombinedParamStore.GetDataInterfaces())
1446       Если (DataInterface && DataInterface->RequiresDepthBuffer())
1448         Возвращает true
1454 Возвращает false
```

<a id="sym-375224"></a>

## FNiagaraSystemInstance::RequiresEarlyViewData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1457 · function

```
bool FNiagaraSystemInstance::RequiresEarlyViewData() const
```

AST · строки 1457–1480

```
1459 Если (!bHasGPUEmitters)
1461   Возвращает false
1464 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1466   Объявляет — FNiagaraComputeExecutionContext* GPUContext = Emitter->GetGPUContext();
1467   Если (GPUContext)
1469     Перебор — for (UNiagaraDataInterface* DataInterface : GPUContext->CombinedParamStore.GetDataInterfaces())
1471       Если (DataInterface && DataInterface->RequiresEarlyViewData())
1473         Возвращает true
1479 Возвращает false
```

<a id="sym-375225"></a>

## FNiagaraSystemInstance::RequiresViewUniformBuffer

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1482 · function

```
bool FNiagaraSystemInstance::RequiresViewUniformBuffer() const
```

AST · строки 1482–1498

```
1484 Если (!bHasGPUEmitters)
1486   Возвращает false
1489 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInstance : Emitters)
1491   Если (EmitterInstance->GetGPUContext() && EmitterInstance->NeedsEarlyViewUniformBuffer())
1493     Возвращает true
1497 Возвращает false
```

<a id="sym-375226"></a>

## FNiagaraSystemInstance::RequiresRayTracingScene

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1500 · function

```
bool FNiagaraSystemInstance::RequiresRayTracingScene() const
```

AST · строки 1500–1523

```
1502 Если (!bHasGPUEmitters)
1504   Возвращает false
1507 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1509   Объявляет — FNiagaraComputeExecutionContext* GPUContext = Emitter->GetGPUContext();
1510   Если (GPUContext)
1512     Перебор — for (UNiagaraDataInterface* DataInterface : GPUContext->CombinedParamStore.GetDataInterfaces())
1514       Если (DataInterface && DataInterface->RequiresRayTracingScene())
1516         Возвращает true
1522 Возвращает false
```

<a id="sym-375227"></a>

## FNiagaraSystemInstance::RequiresCurrentFrameNDC

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1525 · function

```
bool FNiagaraSystemInstance::RequiresCurrentFrameNDC() const
```

AST · строки 1525–1548

```
1527 Если (!bHasGPUEmitters)
1529   Возвращает false
1532 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1534   Объявляет — FNiagaraComputeExecutionContext* GPUContext = Emitter->GetGPUContext();
1535   Если (GPUContext)
1537     Перебор — for (UNiagaraDataInterface* DataInterface : GPUContext->CombinedParamStore.GetDataInterfaces())
1539       Если (DataInterface && DataInterface->RequiresCurrentFrameNDC())
1541         Возвращает true
1547 Возвращает false
```

<a id="sym-375228"></a>

## FNiagaraSystemInstance::GetSystemDIStageTickHandler

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1550 · function

```
FNDIStageTickHandler * FNiagaraSystemInstance::GetSystemDIStageTickHandler(ENiagaraScriptUsage Usage)
```

AST · строки 1550–1561

```
1552 Если (Usage == ENiagaraScriptUsage::SystemSpawnScript || Usage == ENiagaraScriptUsage::EmitterSpawnScript)
1554   Возвращает &SystemSpawnDIStageTickHandler
1556 Иначе
1556   Если (Usage == ENiagaraScriptUsage::SystemUpdateScript || Usage == ENiagaraScriptUsage::EmitterUpdateScript)
1558     Возвращает &SystemUpdateDIStageTickHandler
1560 Возвращает nullptr
```

<a id="sym-375229"></a>

## FNiagaraSystemInstance::InitDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1563 · function

```
void FNiagaraSystemInstance::InitDataInterfaces()
```

AST · строки 1563–1811

```
1565 Записывает в bDataInterfacesHaveTickPrereqs значение false
1566 Записывает в bDataInterfacesHaveTickPostreqs значение false
1570 Если (GetSystem() == nullptr || IsDisabled())
1572   Завершает вызов без значения
1576 Вызывает WaitForConcurrentTickAndFinalize(true)
1578 Если (OverrideParameters != nullptr)
1580   Вызывает OverrideParameters->ResolvePositions(GetLWCConverter())
1581   Вызывает OverrideParameters->Tick()
1584 Вызывает InstanceParameters.Tick()
1588 Вызывает DestroyDataInterfaceInstanceData()
1590 Если (SystemGpuComputeProxy)
1592   Вызывает SystemGpuComputeProxy->ClearTicksFromRenderThread(GetComputeDispatchInterface())
1595 Вызывает PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Spawn].Reset()
1596 Вызывает PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Update].Reset()
1598 Вызывает ResolveUserDataInterfaceBindings()
1601 Объявляет — int32 InstanceDataSize = 0;
1602 Вызывает DataInterfaceInstanceDataOffsets.Empty()
1603 Объявляет — auto CalcInstDataSize = [&](const FNiagaraParameterStore& ParamStore, bool bIsCPUScript, bool bIsGPUScript, bool bSearchInstanceParams) { const TArrayView<const FNiagaraVariableWithOffset> Params = ParamStore.ReadParameterVariables(); const TArray<UNiagaraDataInterface*>& Interfaces = ParamStore.GetDataInterfaces(); for (const FNiagaraVariableWithOffset& Var : Params) { if (Var.IsDataInterface()) { UNiagaraDataInterface* Interface = Interfaces[Var.Offset]; //In scripts that deal with multiple instances we have to manually search for this DI in the instance parameters as it's not going to be in the script's exec param store. //Otherwise we'll end up initializing pointless default DIs that just happen to be in those stores from the script.
				//They'll never be used as we bind to the per instance functions. if (bSearchInstanceParams) { if (UNiagaraDataInterface* InstParamDI = InstanceParameters.GetDataInterface(Var)) { Interface = InstParamDI; } } if (Interface) { if (int32 Size = Interface->PerInstanceDataSize()) { auto* ExistingInstanceDataOffset = DataInterfaceInstanceDataOffsets.FindByPredicate([&](auto& Pair) { return Pair.Key.Get() == Interface; }); if (!ExistingInstanceDataOffset)//Don't add instance data for interfaces we've seen before. { //UE_LOGF(LogNiagara, Log, "Adding DI %p %ls %ls", Interface, *Interface->GetClass()->GetName(), *Interface->GetPathName()); auto& NewPair = DataInterfaceInstanceDataOffsets.AddDefaulted_GetRef(); NewPair.Key = Interface; NewPair.Value = InstanceDataSize; // Assume that some of our data is going to be 16 byte aligned, so enforce that // all per-instance data is aligned that way. InstanceDataSize += Align(Size, 16); } } if (bDataInterfacesHaveTickPrereqs == false) { bDataInterfacesHaveTickPrereqs = Interface->HasTickGroupPrereqs(); } if( bDataInterfacesHaveTickPostreqs == false) { bDataInterfacesHaveTickPostreqs = Interface->HasTickGroupPostreqs(); } if (bIsGPUScript) { Interface->SetUsedWithGPUScript(true); if(FNiagaraDataInterfaceProxy* Proxy = Interface->GetProxy()) { Proxy->SetSourceDIName(Var.GetName()); } } else if (bIsCPUScript) { Interface->SetUsedWithCPUScript(true); } } } } };
1668 Вызывает CalcInstDataSize(InstanceParameters, false, false, false)
1669 Вызывает CalcInstDataSize(SystemSimulation->GetSpawnExecutionContext()->Parameters, true, false, true)
1670 Вызывает CalcInstDataSize(SystemSimulation->GetUpdateExecutionContext()->Parameters, true, false, true)
1673 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
1676   Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
1677   Если (Emitter == nullptr)
1679     Переходит к следующей итерации — continue;
1682   Если (Emitter->IsDisabled())
1684     Переходит к следующей итерации — continue;
1687   Объявляет — const bool bGPUSimulation = Emitter->GetSimTarget() == ENiagaraSimTarget::GPUComputeSim;
1689   Вызывает CalcInstDataSize(Emitter->GetSpawnExecutionContext().Parameters, !bGPUSimulation, bGPUSimulation, false)
1690   Вызывает CalcInstDataSize(Emitter->GetUpdateExecutionContext().Parameters, !bGPUSimulation, bGPUSimulation, false)
1691   Цикл — for (int32 i = 0; i < Emitter->GetEventExecutionContexts().Num(); i++)
1693     Вызывает CalcInstDataSize(Emitter->GetEventExecutionContexts()[i].Parameters, !bGPUSimulation, bGPUSimulation, false)
1696   Если (Emitter->GetGPUContext() && Emitter->GetSimTarget() == ENiagaraSimTarget::GPUComputeSim)
1698     Вызывает CalcInstDataSize(Emitter->GetGPUContext()->CombinedParamStore, !bGPUSimulation, bGPUSimulation, false)
1702   Вызывает Emitter->DirtyDataInterfaces()
1705 Вызывает DataInterfaceInstanceData.SetNumUninitialized(InstanceDataSize)
1707 Записывает в bDataInterfacesInitialized значение true
1708 Вызывает PreTickDataInterfaces.Empty()
1709 Вызывает PostTickDataInterfaces.Empty()
1711 Записывает в GPUDataInterfaceInstanceDataSize значение 0
1712 Вызывает GPUDataInterfaces.Empty()
1714 Цикл — for (int32 i=0; i < DataInterfaceInstanceDataOffsets.Num(); ++i)
1716   Объявляет — TPair<TWeakObjectPtr<UNiagaraDataInterface>, int32>& Pair = DataInterfaceInstanceDataOffsets[i];
1717   Если (UNiagaraDataInterface* Interface = Pair.Key.Get())
1719     Вызывает check(IsAligned(&DataInterfaceInstanceData[Pair.Value], 16))
1721     Если (Interface->HasPreSimulateTick())
1723       Вызывает PreTickDataInterfaces.Add(i)
1726     Если (Interface->HasPostSimulateTick())
1728       Вызывает PostTickDataInterfaces.Add(i)
1731     Если (Interface->IsUsedWithGPUScript())
1733       Объявляет — const int32 GPUDataSize = Interface->PerInstanceDataPassedToRenderThreadSize();
1734       Если (GPUDataSize > 0)
1736         Вызывает GPUDataInterfaces.Emplace(Interface, Pair.Value)
1737         Обновляет GPUDataInterfaceInstanceDataSize операцией += с Align(GPUDataSize, 16)
1742     Объявляет — bool bResult = Pair.Key->InitPerInstanceData(&DataInterfaceInstanceData[Pair.Value], this);
1743     Обновляет bDataInterfacesInitialized операцией &= с bResult
1744     Если (!bResult)
1746       Вызывает UE_LOGF(LogNiagara, Error, "Error initializing data interface \"%ls\" for system. %ls", *Interface->GetPathName(), *GetNameSafe(System))
1749   Иначе
1751     Вызывает UE_LOGF(LogNiagara, Error, "A data interface currently in use by '%ls' has been destroyed.", *GetNameSafe(System))
1752     Записывает в bDataInterfacesInitialized значение false
1756 Если (!bDataInterfacesInitialized && (!IsComplete() && !IsPendingSpawn()))
1759   Вызывает UE_LOGF(LogNiagara, Error, "Error initializing data interfaces. Completing system. %ls", *GetNameSafe(System))
1760   Вызывает Complete(true)
1761   Завершает вызов без значения
1768 Объявляет — bool bSuccess = true;
1769 Обновляет bSuccess операцией &= с SystemSimulation->GetSpawnExecutionContext()->GeneratePerInstanceDIFunctionTable(this, PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Spawn])
1770 Обновляет bSuccess операцией &= с SystemSimulation->GetUpdateExecutionContext()->GeneratePerInstanceDIFunctionTable(this, PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Update])
1772 Если (!bSuccess)
1775   Вызывает UE_LOGF(LogNiagara, Error, "Error initializing data interfaces. Completing system. %ls", *GetNameSafe(System))
1776   Вызывает Complete(true)
1777   Завершает вызов без значения
1781 Если (GetSystem()->NeedsGPUContextInitForDataInterfaces())
1783   Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
1785     Если (Emitter->IsDisabled())
1787       Переходит к следующей итерации — continue;
1790     Если (Emitter->GetGPUContext() && Emitter->GetSimTarget() == ENiagaraSimTarget::GPUComputeSim)
1792       Вызывает Emitter->GetGPUContext()->OptionalContexInit(this)
1799 Вызывает SystemSpawnDIStageTickHandler.Init(ENiagaraScriptUsage::SystemSpawnScript, System->GetScriptRuntimeData(FGuid(), ENiagaraScriptUsage::SystemSpawnScript, FGuid()).Get(), this)
1800 Вызывает SystemUpdateDIStageTickHandler.Init(ENiagaraScriptUsage::SystemUpdateScript, System->GetScriptRuntimeData(FGuid(), ENiagaraScriptUsage::SystemUpdateScript, FGuid()).Get(), this)
1801 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
1804   Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
1805   Если (Emitter == nullptr)
1807     Переходит к следующей итерации — continue;
1809   Вызывает Emitter->InitDITickLists()
```

<a id="sym-375230"></a>

## FNiagaraSystemInstance::InitDataInterfaces::__anonc18a7e0f0402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1604 · function

```
FNiagaraSystemInstance::InitDataInterfaces::__anonc18a7e0f0402(const FNiagaraParameterStore& ParamStore, bool bIsCPUScript, bool bIsGPUScript, bool bSearchInstanceParams)
```

Лямбда AST · строки 1604–1666

```
1603 Захват лямбды — [&]
1605 Объявляет — const TArrayView<const FNiagaraVariableWithOffset> Params = ParamStore.ReadParameterVariables();
1606 Объявляет — const TArray<UNiagaraDataInterface*>& Interfaces = ParamStore.GetDataInterfaces();
1607 Перебор — for (const FNiagaraVariableWithOffset& Var : Params)
1609   Если (Var.IsDataInterface())
1611     Объявляет — UNiagaraDataInterface* Interface = Interfaces[Var.Offset];
1615     Если (bSearchInstanceParams)
1617       Если (UNiagaraDataInterface* InstParamDI = InstanceParameters.GetDataInterface(Var))
1619         Записывает в Interface значение InstParamDI
1623     Если (Interface)
1625       Если (int32 Size = Interface->PerInstanceDataSize())
1627         Объявляет — auto* ExistingInstanceDataOffset = DataInterfaceInstanceDataOffsets.FindByPredicate([&](auto& Pair) { return Pair.Key.Get() == Interface; });
1628         Если (!ExistingInstanceDataOffset)
1631           Объявляет — auto& NewPair = DataInterfaceInstanceDataOffsets.AddDefaulted_GetRef();
1632           Записывает в NewPair.Key значение Interface
1633           Записывает в NewPair.Value значение InstanceDataSize
1637           Обновляет InstanceDataSize операцией += с Align(Size, 16)
1641       Если (bDataInterfacesHaveTickPrereqs == false)
1643         Записывает в bDataInterfacesHaveTickPrereqs значение Interface->HasTickGroupPrereqs()
1646       Если ( bDataInterfacesHaveTickPostreqs == false)
1648         Записывает в bDataInterfacesHaveTickPostreqs значение Interface->HasTickGroupPostreqs()
1651       Если (bIsGPUScript)
1653         Вызывает Interface->SetUsedWithGPUScript(true)
1654         Если (FNiagaraDataInterfaceProxy* Proxy = Interface->GetProxy())
1656           Вызывает Proxy->SetSourceDIName(Var.GetName())
1659       Иначе
1659         Если (bIsCPUScript)
1661           Вызывает Interface->SetUsedWithCPUScript(true)
```

<a id="sym-375231"></a>

## FNiagaraSystemInstance::InitDataInterfaces::__anonc18a7e0f0402::__anonc18a7e0f0502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1627 · function

```
FNiagaraSystemInstance::InitDataInterfaces::__anonc18a7e0f0402::__anonc18a7e0f0502(auto& Pair)
```

Лямбда AST · строки 1627–1627

```
1627 Захват лямбды — [&]
1627 Возвращает Pair.Key.Get() == Interface
```

<a id="sym-375232"></a>

## FNiagaraSystemInstance::ResolveUserDataInterfaceBindings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1813 · function

```
void FNiagaraSystemInstance::ResolveUserDataInterfaceBindings()
```

AST · строки 1813–1861

```
1815 Объявляет — const TArray<UNiagaraDataInterface*>& InstanceParameterDataInterfaces = InstanceParameters.GetDataInterfaces();
1816 Объявляет — auto ResolveUserDIs = [&InstanceParameterDataInterfaces](FNiagaraParameterStore& TargetParameterStore, const FNiagaraScriptRuntimeData* ScriptRuntimeData) { if (ScriptRuntimeData == nullptr) { return; } const TArray<UNiagaraDataInterface*>& TargetDataInterfaces = TargetParameterStore.GetDataInterfaces(); for (const FNiagaraResolvedUserDataInterfaceBinding& ResolvedUserDIBinding : ScriptRuntimeData->GetResolvedUserDataInterfaceBindings()) { if (ResolvedUserDIBinding.UserParameterStoreDataInterfaceIndex != INDEX_NONE && ResolvedUserDIBinding.UserParameterStoreDataInterfaceIndex < InstanceParameterDataInterfaces.Num() && ResolvedUserDIBinding.ScriptParameterStoreDataInterfaceIndex != INDEX_NONE && ResolvedUserDIBinding.ScriptParameterStoreDataInterfaceIndex < TargetDataInterfaces.Num()) { TargetParameterStore.SetDataInterface( InstanceParameterDataInterfaces[ResolvedUserDIBinding.UserParameterStoreDataInterfaceIndex], ResolvedUserDIBinding.ScriptParameterStoreDataInterfaceIndex); } } };
1841 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
1844   Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
1845   Если (Emitter == nullptr)
1847     Переходит к следующей итерации — continue;
1850   Вызывает ResolveUserDIs(Emitter->GetSpawnExecutionContext().Parameters, Emitter->GetSpawnExecutionContext().GetScriptRuntimeData())
1851   Вызывает ResolveUserDIs(Emitter->GetUpdateExecutionContext().Parameters, Emitter->GetUpdateExecutionContext().GetScriptRuntimeData())
1852   Если (Emitter->GetGPUContext() != nullptr)
1854     Вызывает ResolveUserDIs(Emitter->GetGPUContext()->CombinedParamStore, Emitter->GetGPUContext()->GetScriptRuntimeData())
1856   Перебор — for (FNiagaraScriptExecutionContext& EventContext : Emitter->GetEventExecutionContexts())
1858     Вызывает ResolveUserDIs(EventContext.Parameters, EventContext.GetScriptRuntimeData())
```

<a id="sym-375233"></a>

## FNiagaraSystemInstance::ResolveUserDataInterfaceBindings::__anonc18a7e0f0602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1817 · function

```
FNiagaraSystemInstance::ResolveUserDataInterfaceBindings::__anonc18a7e0f0602(FNiagaraParameterStore& TargetParameterStore, const FNiagaraScriptRuntimeData* ScriptRuntimeData)
```

Лямбда AST · строки 1817–1835

```
1816 Захват лямбды — [&InstanceParameterDataInterfaces]
1818 Если (ScriptRuntimeData == nullptr)
1820   Завершает вызов без значения
1822 Объявляет — const TArray<UNiagaraDataInterface*>& TargetDataInterfaces = TargetParameterStore.GetDataInterfaces();
1823 Перебор — for (const FNiagaraResolvedUserDataInterfaceBinding& ResolvedUserDIBinding : ScriptRuntimeData->GetResolvedUserDataInterfaceBindings())
1825   Если (ResolvedUserDIBinding.UserParameterStoreDataInterfaceIndex != INDEX_NONE && ResolvedUserDIBinding.UserParameterStoreDataInterfaceIndex < InstanceParameterDataInterfaces.Num() && ResolvedUserDIBinding.ScriptParameterStoreDataInterfaceIndex != INDEX_NONE && ResolvedUserDIBinding.ScriptParameterStoreDataInterfaceIndex < TargetDataInterfaces.Num())
1830     Вызывает TargetParameterStore.SetDataInterface( InstanceParameterDataInterfaces[ResolvedUserDIBinding.UserParameterStoreDataInterfaceIndex], ResolvedUserDIBinding.ScriptParameterStoreDataInterfaceIndex)
```

<a id="sym-375234"></a>

## FNiagaraSystemInstance::TickDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1863 · function

```
void FNiagaraSystemInstance::TickDataInterfaces(float DeltaSeconds,bool bPostSimulate)
```

AST · строки 1863–1945

```
1865 Если (!GetSystem() || IsDisabled())
1867   Завершает вызов без значения
1870 Объявляет — bool bRebindVMFuncs = false;
1871 Если (bPostSimulate)
1873   Перебор — for (int32 DIPairIndex : PostTickDataInterfaces)
1875     Объявляет — TPair<TWeakObjectPtr<UNiagaraDataInterface>, int32>& Pair = DataInterfaceInstanceDataOffsets[DIPairIndex];
1876     Если (UNiagaraDataInterface* Interface = Pair.Key.Get())
1879       Если (Interface->PerInstanceTickPostSimulate(&DataInterfaceInstanceData[Pair.Value], this, DeltaSeconds))
1882         Вызывает Interface->DestroyPerInstanceData(&DataInterfaceInstanceData[Pair.Value], this)
1883         Вызывает Interface->InitPerInstanceData(&DataInterfaceInstanceData[Pair.Value], this)
1884         Записывает в bRebindVMFuncs значение true
1889 Иначе
1891   Перебор — for (int32 DIPairIndex : PreTickDataInterfaces)
1893     Объявляет — TPair<TWeakObjectPtr<UNiagaraDataInterface>, int32>& Pair = DataInterfaceInstanceDataOffsets[DIPairIndex];
1894     Если (UNiagaraDataInterface* Interface = Pair.Key.Get())
1897       Если (Interface->PerInstanceTick(&DataInterfaceInstanceData[Pair.Value], this, DeltaSeconds))
1900         Вызывает Interface->DestroyPerInstanceData(&DataInterfaceInstanceData[Pair.Value], this)
1901         Вызывает Interface->InitPerInstanceData(&DataInterfaceInstanceData[Pair.Value], this)
1902         Записывает в bRebindVMFuncs значение true
1910 Если (bRebindVMFuncs)
1913   Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
1916     Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
1917     Если (Emitter == nullptr)
1919       Переходит к следующей итерации — continue;
1922     Если (!Emitter->IsDisabled())
1924       Вызывает Emitter->DirtyDataInterfaces()
1930   Вызывает PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Spawn].Reset()
1931   Вызывает PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Update].Reset()
1933   Объявляет — bool bSuccess = true;
1934   Обновляет bSuccess операцией &= с SystemSimulation->GetSpawnExecutionContext()->GeneratePerInstanceDIFunctionTable(this, PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Spawn])
1935   Обновляет bSuccess операцией &= с SystemSimulation->GetUpdateExecutionContext()->GeneratePerInstanceDIFunctionTable(this, PerInstanceDIFunctions[(int32)ENiagaraSystemSimulationScript::Update])
1937   Если (!bSuccess)
1940     Вызывает UE_LOGF(LogNiagara, Error, "Error rebinding VM functions after re-initializing data interface(s). Completing system. %ls", *GetNameSafe(System))
1941     Вызывает Complete(true)
```

<a id="sym-375235"></a>

## FNiagaraSystemInstance::GetLODDistance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1947 · function

```
float FNiagaraSystemInstance::GetLODDistance()
```

AST · строки 1947–1972

```
1950 Если (bLODDistanceIsValid)
1952   Возвращает LODDistance
1955 Объявляет — constexpr float DefaultLODDistance = 0.0f;
1957 Объявляет — FNiagaraWorldManager* WorldManager = GetWorldManager();
1958 Если (WorldManager == nullptr)
1960   Возвращает DefaultLODDistance
1963 Вызывает check(World)
1964 Объявляет — const FVector EffectLocation = WorldTransform.GetLocation() + (FVector(LWCTile) * FLargeWorldRenderScalar::GetTileSize());
1965 Записывает в LODDistance значение DefaultLODDistance
1968 Записывает в LODDistance значение static_cast<float>(WorldManager->GetLODDistance(EffectLocation))
1970 Записывает в bLODDistanceIsValid значение true
1971 Возвращает LODDistance
```

<a id="sym-375236"></a>

## FNiagaraSystemInstance::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 1974 · function

```
ETickingGroup FNiagaraSystemInstance::CalculateTickGroup() const
```

AST · строки 1974–2067

```
1976 Объявляет — ETickingGroup NewMinTickGroup = (ETickingGroup)0;
1977 Объявляет — ETickingGroup NewMaxTickGroup = ETickingGroup::TG_MAX;
1980 Если (GNiagaraForceLastTickGroup)
1982   Возвращает NiagaraLastTickGroup
1986 Выбор ветви — switch ( TickBehavior )
1988   Ветка default
1989   Ветка ENiagaraTickBehavior::UsePrereqs
1991     Если (UActorComponent * PrereqComponent = GetPrereqComponent())
1994       Объявляет — ETickingGroup PrereqTG = ETickingGroup(FMath::Max(PrereqComponent->PrimaryComponentTick.TickGroup, PrereqComponent->PrimaryComponentTick.EndTickGroup) + 1);
1998       Если ( USkeletalMeshComponent* PrereqSMC = Cast<USkeletalMeshComponent>(PrereqComponent) )
2000         Записывает в PrereqTG значение PrereqSMC->bBlendPhysics ? FMath::Max(PrereqTG, ETickingGroup(TG_EndPhysics + 1)) : PrereqTG
2003       Записывает в NewMinTickGroup значение FMath::Max(NewMinTickGroup, PrereqTG)
2007     Если ( bDataInterfacesHaveTickPrereqs )
2009       Перебор — for (const TPair<TWeakObjectPtr<UNiagaraDataInterface>, int32>& Pair : DataInterfaceInstanceDataOffsets)
2011         Если (UNiagaraDataInterface* Interface = Pair.Key.Get())
2013           Объявляет — ETickingGroup PrereqTG = Interface->CalculateTickGroup(&DataInterfaceInstanceData[Pair.Value]);
2014           Записывает в NewMinTickGroup значение FMath::Max(NewMinTickGroup, PrereqTG)
2018     Если ( bDataInterfacesHaveTickPostreqs )
2020       Перебор — for (const TPair<TWeakObjectPtr<UNiagaraDataInterface>, int32>& Pair : DataInterfaceInstanceDataOffsets)
2022         Если (UNiagaraDataInterface* Interface = Pair.Key.Get())
2024           Объявляет — ETickingGroup PostReq = Interface->CalculateFinalTickGroup(&DataInterfaceInstanceData[Pair.Value]);
2025           Записывает в NewMaxTickGroup значение FMath::Min(NewMaxTickGroup, PostReq)
2030     Если (NewMinTickGroup > NewMaxTickGroup)
2032       Объявляет — static UEnum* TGEnum = StaticEnum<ETickingGroup>();
2033       Вызывает UE_LOGF(LogNiagara, Warning, "Niagara Component has DIs with conflicting Tick Group Dependencies. This may lead to some incorrect behavior.\nSystem:%ls\nMinTickGroup:%ls\nMaxTickGroup:%ls" , *System->GetName() , *TGEnum->GetDisplayNameTextByValue((int32)NewMinTickGroup).ToString() , *TGEnum->GetDisplayNameTextByValue((int32)NewMaxTickGroup).ToString())
2040     Записывает в NewMinTickGroup значение FMath::Clamp(NewMinTickGroup, NiagaraFirstTickGroup, NiagaraLastTickGroup)
2041     Выходит из ближайшего цикла или switch — break;
2043   Ветка ENiagaraTickBehavior::UseComponentTickGroup
2044     Если (USceneComponent* Component = GetAttachComponent())
2046       Записывает в NewMinTickGroup значение FMath::Clamp((ETickingGroup)Component->PrimaryComponentTick.TickGroup, NiagaraFirstTickGroup, NiagaraLastTickGroup)
2048     Иначе
2050       Записывает в NewMinTickGroup значение NiagaraFirstTickGroup
2052     Выходит из ближайшего цикла или switch — break;
2054   Ветка ENiagaraTickBehavior::ForceTickFirst
2055     Записывает в NewMinTickGroup значение NiagaraFirstTickGroup
2056     Выходит из ближайшего цикла или switch — break;
2058   Ветка ENiagaraTickBehavior::ForceTickLast
2059     Записывает в NewMinTickGroup значение NiagaraLastTickGroup
2060     Выходит из ближайшего цикла или switch — break;
2066 Возвращает NewMinTickGroup
```

<a id="sym-375237"></a>

## FNiagaraSystemInstance::SetTickBehavior

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2069 · function

```
void FNiagaraSystemInstance::SetTickBehavior(ENiagaraTickBehavior NewTickBehavior)
```

AST · строки 2069–2080

```
2071 Если (!::IsValid(System) || System->bRequireCurrentFrameData)
2073   Записывает в TickBehavior значение NewTickBehavior
2075 Иначе
2078   Записывает в TickBehavior значение ENiagaraTickBehavior::ForceTickFirst
```

<a id="sym-375238"></a>

## FNiagaraSystemInstance::TickInstanceParameters_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2082 · function

```
void FNiagaraSystemInstance::TickInstanceParameters_GameThread(float DeltaSeconds)
```

AST · строки 2082–2176

```
2085 Если (USceneComponent* AttachComponent = GetAttachComponent())
2087   Записывает в WorldTransform значение AttachComponent->GetComponentToWorld()
2088   Вызывает WorldTransform.AddToTranslation(FVector(LWCTile) * -FLargeWorldRenderScalar::GetTileSize())
2090   Объявляет — const FVector CurrentLocation = WorldTransform.GetLocation();
2091   Если (DeltaSeconds > 0.0f)
2093     Если (FMath::IsNearlyZero(Age) && !System->IsInitialOwnerVelocityFromActor())
2095       Записывает в GatheredInstanceParameters.Velocity значение FVector::ZeroVector
2097     Иначе
2097       Если (PreviousLocation.IsSet())
2099         Записывает в GatheredInstanceParameters.Velocity значение (CurrentLocation - PreviousLocation.GetValue()) / DeltaSeconds
2101       Иначе
2101         Если (AActor* OwnerActor = AttachComponent->GetOwner())
2103           Записывает в GatheredInstanceParameters.Velocity значение OwnerActor->GetVelocity()
2106   Записывает в PreviousLocation значение CurrentLocation
2108 Иначе
2110   Записывает в GatheredInstanceParameters.Velocity значение FVector::ZeroVector
2112 Записывает в GatheredInstanceParameters.ComponentTrans значение WorldTransform
2114 Записывает в GatheredInstanceParameters.EmitterCount значение Emitters.Num()
2115 Записывает в GatheredInstanceParameters.DeltaSeconds значение DeltaSeconds
2117 Записывает в GatheredInstanceParameters.WorldDeltaSeconds значение GetSystemSimulation()->GetTickInfo().EngineTick
2119 Записывает в GatheredInstanceParameters.NumAlive значение 0
2122 Вызывает check(World)
2123 Записывает в GatheredInstanceParameters.TimeSeconds значение float(World->TimeSeconds)
2124 Записывает в GatheredInstanceParameters.RealTimeSeconds значение float(World->RealTimeSeconds)
2127 Вызывает FlipParameterBuffers()
2128 Объявляет — uint32 ParameterIndex = GetParameterIndex();
2130 Объявляет — FNiagaraSystemParameters& CurrentSystemParameters = SystemParameters[ParameterIndex];
2131 Записывает в CurrentSystemParameters.EngineSystemAge значение Age
2132 Записывает в CurrentSystemParameters.EngineTickCount значение TickCount
2133 Записывает в CurrentSystemParameters.EngineTimeSinceRendered значение FMath::Max(0.0f, GatheredInstanceParameters.TimeSeconds - LastRenderTime - GLastRenderTimeSafetyBias)
2134 Записывает в CurrentSystemParameters.EngineExecutionState значение static_cast<uint32>(RequestedExecutionState)
2135 Записывает в CurrentSystemParameters.EngineLodDistance значение GetLODDistance()
2136 Записывает в CurrentSystemParameters.EngineLodDistanceFraction значение CurrentSystemParameters.EngineLodDistance / MaxLODDistance
2137 Записывает в CurrentSystemParameters.SignificanceIndex значение SignificanceIndex
2138 Записывает в CurrentSystemParameters.RandomSeed значение RandomSeed + RandomSeedOffset
2140 Записывает в CurrentSystemParameters.CurrentTimeStep значение GetSystemSimulation()->GetTickInfo().TickNumber
2141 Записывает в CurrentSystemParameters.NumTimeSteps значение GetSystemSimulation()->GetTickInfo().TickCount
2142 Записывает в CurrentSystemParameters.TimeStepFraction значение GetSystemSimulation()->GetTickInfo().TimeStepFraction
2144 Записывает в CurrentSystemParameters.NumParticles значение 0
2146 Цикл — for (int32 i = 0; i < GatheredInstanceParameters.EmitterCount; ++i)
2148   Объявляет — auto& CurrentEmitterParameters = EditEmitterParameters(i);
2151   Объявляет — FNiagaraEmitterInstanceImpl* Emitter = Emitters[i]->AsStateful();
2152   Если (Emitter && Emitter->GetExecutionState() != ENiagaraExecutionState::Disabled)
2154     Объявляет — int32 NumParticles = Emitter->GetNumParticles();
2155     Обновляет CurrentSystemParameters.NumParticles операцией += с NumParticles
2157     Записывает в CurrentEmitterParameters.EmitterNumParticles значение NumParticles
2158     Записывает в CurrentEmitterParameters.EmitterTotalSpawnedParticles значение Emitter->GetTotalSpawnedParticles()
2159     Записывает в CurrentEmitterParameters.EmitterRandomSeed значение Emitter->GetRandomSeed()
2160     Записывает в CurrentEmitterParameters.EmitterInstanceSeed значение Emitter->GetInstanceSeed()
2161     Объявляет — const FNiagaraEmitterScalabilitySettings& ScalabilitySettings = Emitter->GetScalabilitySettings();
2162     Записывает в CurrentEmitterParameters.EmitterSpawnCountScale значение ScalabilitySettings.bScaleSpawnCount ? ScalabilitySettings.SpawnCountScale : 1.0f
2163     Операция — ++GatheredInstanceParameters.NumAlive
2165   Иначе
2167     Записывает в CurrentEmitterParameters.EmitterNumParticles значение 0
2171 Если (OverrideParameters)
2173   Вызывает OverrideParameters->ResolvePositions(GetLWCConverter())
2174   Вызывает OverrideParameters->Tick()
```

<a id="sym-375239"></a>

## FNiagaraSystemInstance::TickInstanceParameters_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2178 · function

```
void FNiagaraSystemInstance::TickInstanceParameters_Concurrent()
```

AST · строки 2178–2225

```
2180 Объявляет — uint32 ParameterIndex = GetParameterIndex();
2181 Объявляет — FNiagaraSystemParameters& CurrentSystemParameters = SystemParameters[ParameterIndex];
2182 Объявляет — FNiagaraOwnerParameters& CurrentOwnerParameters = OwnerParameters[ParameterIndex];
2184 Объявляет — const FMatrix LocalToWorld = GatheredInstanceParameters.ComponentTrans.ToMatrixWithScale();
2185 Объявляет — const FMatrix LocalToWorldNoScale = GatheredInstanceParameters.ComponentTrans.ToMatrixNoScale();
2187 Объявляет — const FVector Location = GatheredInstanceParameters.ComponentTrans.GetLocation();
2188 Объявляет — const FQuat Rotation = GatheredInstanceParameters.ComponentTrans.GetRotation();
2190 Записывает в CurrentOwnerParameters.EngineLocalToWorld значение FMatrix44f(LocalToWorld)
2191 Записывает в CurrentOwnerParameters.EngineWorldToLocal значение FMatrix44f(LocalToWorld.Inverse())
2192 Записывает в CurrentOwnerParameters.EngineLocalToWorldTransposed значение FMatrix44f(LocalToWorld.GetTransposed())
2193 Записывает в CurrentOwnerParameters.EngineWorldToLocalTransposed значение CurrentOwnerParameters.EngineWorldToLocal.GetTransposed()
2194 Записывает в CurrentOwnerParameters.EngineLocalToWorldNoScale значение FMatrix44f(LocalToWorldNoScale)
2195 Записывает в CurrentOwnerParameters.EngineWorldToLocalNoScale значение FMatrix44f(LocalToWorldNoScale.Inverse())
2196 Записывает в CurrentOwnerParameters.EngineRotation значение FQuat4f(Rotation)
2197 Записывает в CurrentOwnerParameters.EnginePosition значение FVector3f(Location)
2198 Записывает в CurrentOwnerParameters.EngineVelocity значение FVector3f(GatheredInstanceParameters.Velocity)
2199 Записывает в CurrentOwnerParameters.EngineXAxis значение CurrentOwnerParameters.EngineRotation.GetAxisX()
2200 Записывает в CurrentOwnerParameters.EngineYAxis значение CurrentOwnerParameters.EngineRotation.GetAxisY()
2201 Записывает в CurrentOwnerParameters.EngineZAxis значение CurrentOwnerParameters.EngineRotation.GetAxisZ()
2202 Записывает в CurrentOwnerParameters.EngineScale значение (FVector3f)GatheredInstanceParameters.ComponentTrans.GetScale3D()
2203 Записывает в CurrentOwnerParameters.EngineLWCTile значение LWCTile
2204 Записывает в CurrentOwnerParameters.EngineLWCTile.W значение float(FLargeWorldRenderScalar::GetTileSize())
2206 Записывает в CurrentSystemParameters.EngineEmitterCount значение GatheredInstanceParameters.EmitterCount
2207 Записывает в CurrentSystemParameters.EngineAliveEmitterCount значение GatheredInstanceParameters.NumAlive
2208 Записывает в CurrentSystemParameters.SignificanceIndex значение SignificanceIndex
2209 Записывает в CurrentSystemParameters.RandomSeed значение RandomSeed + RandomSeedOffset
2211 Записывает в CurrentSystemParameters.CurrentTimeStep значение GetSystemSimulation()->GetTickInfo().TickNumber
2212 Записывает в CurrentSystemParameters.NumTimeSteps значение GetSystemSimulation()->GetTickInfo().TickCount
2213 Записывает в CurrentSystemParameters.TimeStepFraction значение GetSystemSimulation()->GetTickInfo().TimeStepFraction
2215 Объявляет — FNiagaraGlobalParameters& CurrentGlobalParameter = GlobalParameters[ParameterIndex];
2216 Записывает в CurrentGlobalParameter.WorldDeltaTime значение GatheredInstanceParameters.WorldDeltaSeconds
2217 Записывает в CurrentGlobalParameter.EngineDeltaTime значение GatheredInstanceParameters.DeltaSeconds
2218 Записывает в CurrentGlobalParameter.EngineInvDeltaTime значение GatheredInstanceParameters.DeltaSeconds > 0.0f ? 1.0f / GatheredInstanceParameters.DeltaSeconds : 0.0f
2219 Записывает в CurrentGlobalParameter.EngineRealTime значение GatheredInstanceParameters.RealTimeSeconds
2220 Записывает в CurrentGlobalParameter.EngineTime значение GatheredInstanceParameters.TimeSeconds
2221 Записывает в CurrentGlobalParameter.QualityLevel значение FNiagaraPlatformSet::GetQualityLevel()
2223 Вызывает InstanceParameters.Tick()
2224 Вызывает InstanceParameters.MarkParametersDirty()
```

<a id="sym-375240"></a>

## FNiagaraSystemInstance::ClearEventDataSets

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2227 · function

```
void FNiagaraSystemInstance::ClearEventDataSets()
```

AST · строки 2227–2235

```
2229 Перебор — for (auto& EventDataSetIt : EmitterEventDataSetMap)
2231   Операция — delete EventDataSetIt.Value
2234 Вызывает EmitterEventDataSetMap.Empty()
```

<a id="sym-375241"></a>

## FNiagaraSystemInstance::CreateEventDataSet

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2238 · function

```
FNiagaraDataSet * FNiagaraSystemInstance::CreateEventDataSet(FName EmitterName,FName EventName)
```

AST · строки 2238–2250

```
2242 Объявляет — FNiagaraDataSet*& OutSet = EmitterEventDataSetMap.FindOrAdd(EmitterEventKey(EmitterName, EventName));
2244 Если (!OutSet)
2246   Записывает в OutSet значение new FNiagaraDataSet()
2249 Возвращает OutSet
```

<a id="sym-375242"></a>

## FNiagaraSystemInstance::GetEventDataSet

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2253 · function

```
FNiagaraDataSet * FNiagaraSystemInstance::GetEventDataSet(FName EmitterName,FName EventName) const
```

AST · строки 2253–2258

```
2255 Объявляет — FNiagaraDataSet* const* OutDataSet = EmitterEventDataSetMap.Find(EmitterEventKey(EmitterName, EventName));
2257 Возвращает OutDataSet ? *OutDataSet : nullptr
```

<a id="sym-375243"></a>

## FNiagaraSystemInstance::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2262 · function

```
bool FNiagaraSystemInstance::UsesCollection(const UNiagaraParameterCollection * Collection) const
```

AST · строки 2262–2272

```
2264 Если (::IsValid(System))
2266   Если (System->UsesCollection(Collection))
2268     Возвращает true
2271 Возвращает false
```

<a id="sym-375244"></a>

## FNiagaraSystemInstance::InitEmitters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2276 · function

```
void FNiagaraSystemInstance::InitEmitters()
```

AST · строки 2276–2350

```
2278 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInitEmitters)
2280 Записывает в bHasGPUEmitters значение false
2282 Записывает в LocalBounds значение FBox(FVector::ZeroVector, FVector::ZeroVector)
2284 Вызывает Emitters.Empty(false)
2285 Если (::IsValid(System))
2287   Объявляет — const TArray<FNiagaraEmitterHandle>& EmitterHandles = System->GetEmitterHandles();
2289   Объявляет — const bool bAllowComputeShaders = FNiagaraUtilities::AllowComputeShaders(GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]);
2291   Объявляет — const int32 NumEmitters = EmitterHandles.Num();
2292   Вызывает Emitters.Reserve(NumEmitters)
2293   Цикл — for (int32 EmitterIdx=0; EmitterIdx < NumEmitters; ++EmitterIdx)
2295     Объявляет — const FNiagaraEmitterHandle& EmitterHandle = EmitterHandles[EmitterIdx];
2298     Объявляет — const bool EmitterEnabled = EmitterHandle.GetIsEnabled();
2301     Если ( EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless )
2303       Вызывает Emitters.Emplace(MakeShared<FNiagaraStatelessEmitterInstance, ESPMode::ThreadSafe>(this))
2305     Иначе
2307       Вызывает Emitters.Emplace(MakeShared<FNiagaraEmitterInstanceImpl, ESPMode::ThreadSafe>(this))
2309     Объявляет — FNiagaraEmitterInstanceRef EmitterInstance = Emitters.Last();
2311     Если (System->bFixedBounds)
2314       Вызывает EmitterInstance->SetSystemFixedBoundsOverride(System->GetFixedBounds())
2316     Иначе
2316       Если (EmitterEnabled)
2318         Если (const FVersionedNiagaraEmitterData* EmitterAsset = EmitterHandles[EmitterIdx].GetEmitterData())
2320           Если (EmitterAsset->CalculateBoundsMode == ENiagaraEmitterCalculateBoundMode::Fixed)
2322             Обновляет LocalBounds операцией += с EmitterAsset->FixedBounds
2327     Вызывает EmitterInstance->Init(EmitterIdx)
2329     Если (EmitterEnabled)
2332       Если (bAllowComputeShaders)
2334         Обновляет bHasGPUEmitters операцией |= с EmitterInstance->GetSimTarget() == ENiagaraSimTarget::GPUComputeSim
2339   Если (System->bFixedBounds)
2341     Записывает в LocalBounds значение System->GetFixedBounds()
2343   Иначе
2343     Если (!LocalBounds.IsValid)
2345       Записывает в LocalBounds значение FBox(ForceInitToZero)
2349 Вызывает ResetParameters()
```

<a id="sym-375245"></a>

## FNiagaraSystemInstance::ManualTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2352 · function

```
void FNiagaraSystemInstance::ManualTick(float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 2352–2370

```
2354 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
2355 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInst_ComponentTickGT)
2356 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
2357 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2359 Если (IsDisabled())
2361   Завершает вызов без значения
2364 Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> SystemSim = GetSystemSimulation();
2365 Вызывает check(SystemSim.IsValid())
2366 Вызывает check(IsInGameThread())
2367 Вызывает check(bSolo)
2369 Вызывает SystemSim->Tick_GameThread(DeltaSeconds, MyCompletionGraphEvent)
```

<a id="sym-375246"></a>

## FNiagaraSystemInstance::MultiTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2372 · function

```
bool FNiagaraSystemInstance::MultiTick(int32 TicksToProcess,float DeltaSecondsPerTick,float MaxSimTime,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 2372–2390

```
2374 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
2375 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInst_ComponentTickGT)
2376 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
2377 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2379 Если (IsDisabled())
2381   Возвращает false
2384 Объявляет — TSharedPtr<FNiagaraSystemSimulation> SystemSim = GetSystemSimulation();
2385 Вызывает check(SystemSim.IsValid())
2386 Вызывает check(IsInGameThread())
2387 Вызывает check(bSolo)
2389 Возвращает SystemSim->MultiTick_GameThread(TicksToProcess, DeltaSecondsPerTick, MaxSimTime, MyCompletionGraphEvent)
```

<a id="sym-375247"></a>

## FNiagaraSystemInstance::SimCacheTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2392 · function

```
void FNiagaraSystemInstance::SimCacheTick_GameThread(UNiagaraSimCache * SimCache,float DesiredAge,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 2392–2462

```
2394 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInst_ComponentTickGT)
2395 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInst_TickGT)
2396 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2398 Вызывает check(IsInGameThread())
2399 Вызывает check(bSolo)
2401 Объявляет — FNiagaraCrashReporterScope CRScope(this);
2403 Объявляет — FScopeCycleCounter SystemStat(System->GetStatID(true, false));
2405 Если (IsComplete() || IsDisabled())
2407   Завершает вызов без значения
2411 Если (GetAttachComponent() == nullptr)
2413   Вызывает Complete(true)
2414   Завершает вызов без значения
2417 Если ( DesiredAge > SimCache->GetStartSeconds() + SimCache->GetDurationSeconds() )
2419   Вызывает Complete(false)
2420   Завершает вызов без значения
2423 Объявляет — TOptional<FTransform> OwnerTransform;
2424 Если (USceneComponent* AttachComponent = GetAttachComponent())
2426   Записывает в OwnerTransform значение AttachComponent->GetComponentToWorld()
2427   Вызывает OwnerTransform->AddToTranslation(FVector(LWCTile) * -FLargeWorldRenderScalar::GetTileSize())
2431 Если (FMath::IsNearlyEqual(Age, DesiredAge))
2437   Если (!SimCache->IsRebaseEnabled() || !OwnerTransform.IsSet() || WorldTransform.Equals(*OwnerTransform))
2439     Завершает вызов без значения
2443 Записывает в CachedDeltaSeconds значение DeltaSeconds
2446 Если (OwnerTransform.IsSet())
2448   Записывает в WorldTransform значение OwnerTransform.GetValue()
2452 Если (OverrideParameters)
2454   Вызывает OverrideParameters->ResolvePositions(GetLWCConverter())
2455   Вызывает OverrideParameters->Tick()
2458 Записывает в Age значение DesiredAge
2459 Обновляет TickCount операцией += с 1
2461 Вызывает SystemSimulation->SimCacheTick_GameThread(SimCache, DeltaSeconds, MyCompletionGraphEvent)
```

<a id="sym-375248"></a>

## FNiagaraSystemInstance::SimCacheTickFinalize_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2464 · function

```
void FNiagaraSystemInstance::SimCacheTickFinalize_GameThread()
```

AST · строки 2464–2484

```
2467 Вызывает check(ConcurrentTickGraphEvent == nullptr || ConcurrentTickGraphEvent->IsComplete())
2468 Записывает в ConcurrentTickGraphEvent значение nullptr
2469 Вызывает check(ConcurrentTickBatchGraphEvent == nullptr || ConcurrentTickBatchGraphEvent->IsComplete())
2470 Записывает в ConcurrentTickBatchGraphEvent значение nullptr
2471 Вызывает FinalizeRef.ConditionalClear()
2473 Если (RequestedExecutionState == ENiagaraExecutionState::Complete)
2475   Вызывает Complete(false)
2477 Иначе
2479   Если (OnPostTickDelegate.IsBound())
2481     Вызывает OnPostTickDelegate.Execute()
```

<a id="sym-375249"></a>

## FNiagaraSystemInstance::DumpStalledInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2486 · function

```
void FNiagaraSystemInstance::DumpStalledInfo()
```

AST · строки 2486–2497

```
2488 Объявляет — TStringBuilder<128> Builder;
2489 Вызывает Builder.Appendf(TEXT("System (%s)\n"), *GetNameSafe(GetSystem()))
2490 Вызывает Builder.Appendf(TEXT("ConcurrentTickGraphEvent Complete (%d)\n"), ConcurrentTickGraphEvent ? ConcurrentTickGraphEvent->IsComplete() : true)
2491 Вызывает Builder.Appendf(TEXT("ConcurrentTickBatchGraphEvent Complete (%d)\n"), ConcurrentTickBatchGraphEvent ? ConcurrentTickBatchGraphEvent->IsComplete() : true)
2492 Вызывает Builder.Appendf(TEXT("FinalizePending (%d)\n"), FinalizeRef.IsPending())
2493 Вызывает Builder.Appendf(TEXT("SystemInstanceIndex (%d)\n"), SystemInstanceIndex)
2494 Вызывает Builder.Appendf(TEXT("SystemInstanceState (%d)\n"), uint32{EnumToUnderlyingType(SystemInstanceState)})
2496 Вызывает UE_LOGF(LogNiagara, Fatal, "FNiagaraSystemInstance is stalled.\n%ls", Builder.ToString())
```

<a id="sym-375250"></a>

## FNiagaraSystemInstance::WaitForConcurrentTickDoNotFinalize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2499 · function

```
void FNiagaraSystemInstance::WaitForConcurrentTickDoNotFinalize(bool bEnsureComplete)
```

AST · строки 2499–2553

```
2501 Вызывает check(IsInGameThread())
2504 Объявляет — const uint64 StartCycles = FPlatformTime::Cycles64();
2505 Объявляет — bool bDidWait = false;
2508 Если (ConcurrentTickGraphEvent && !ConcurrentTickGraphEvent->IsComplete())
2510   Вызывает CSV_SCOPED_SET_WAIT_STAT(Effects)
2511   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemWaitForAsyncTick)
2512   Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetWorld(), GetSystem(), Cast<UFXSystemComponent>(GetAttachComponent())), Wait)
2513   Записывает в bDidWait значение true
2515   Объявляет — extern int32 GNiagaraSystemSimulationTaskStallTimeout;
2516   Если (GNiagaraSystemSimulationTaskStallTimeout > 0)
2518     Если (WaitForAnyTaskCompleted({ ConcurrentTickGraphEvent }, FTimespan::FromMicroseconds(GNiagaraSystemSimulationTaskStallTimeout)) == INDEX_NONE)
2520       Вызывает DumpStalledInfo()
2523   Иначе
2525     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ConcurrentTickGraphEvent, ENamedThreads::GameThread_Local)
2530 Если (ConcurrentTickBatchGraphEvent && !ConcurrentTickBatchGraphEvent->IsComplete())
2532   Вызывает CSV_SCOPED_SET_WAIT_STAT(Effects)
2533   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemWaitForAsyncTick)
2534   Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetWorld(), GetSystem(), Cast<UFXSystemComponent>(GetAttachComponent())), Wait)
2535   Записывает в bDidWait значение true
2536   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ConcurrentTickBatchGraphEvent, ENamedThreads::GameThread_Local)
2539 Если (bDidWait)
2541   Вызывает ensureAlwaysMsgf(!bEnsureComplete, TEXT("FNiagaraSystemInstance::WaitForConcurrentTickDoNotFinalize - Async Work not complete and is expected to be. %s"), *GetSystem()->GetPathName())
2543   Объявляет — const double StallTimeMS = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - StartCycles);
2544   Если ((GWaitForAsyncStallWarnThresholdMS > 0.0f) && (StallTimeMS > GWaitForAsyncStallWarnThresholdMS))
2547     Вызывает UE_LOGF(LogNiagara, Log, "Niagara Effect stalled GT for %g ms. Component(%ls) System(%ls)", StallTimeMS, *GetFullNameSafe(GetAttachComponent()), *GetFullNameSafe(GetSystem()))
2551 Записывает в ConcurrentTickGraphEvent значение nullptr
2552 Записывает в ConcurrentTickBatchGraphEvent значение nullptr
```

<a id="sym-375251"></a>

## FNiagaraSystemInstance::WaitForConcurrentTickAndFinalize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2555 · function

```
void FNiagaraSystemInstance::WaitForConcurrentTickAndFinalize(bool bEnsureComplete)
```

AST · строки 2555–2563

```
2557 Вызывает WaitForConcurrentTickDoNotFinalize(bEnsureComplete)
2559 Если (FinalizeRef.IsPending())
2561   Вызывает FinalizeTick_GameThread()
```

<a id="sym-375252"></a>

## FNiagaraSystemInstance::HandleCompletion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2565 · function

```
bool FNiagaraSystemInstance::HandleCompletion()
```

AST · строки 2565–2582

```
2567 Объявляет — bool bEmittersCompleteOrDisabled = true;
2568 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
2570   Обновляет bEmittersCompleteOrDisabled операцией &= с Emitter->HandleCompletion()
2573 Объявляет — bool bCompletedAlready = IsComplete();
2574 Если (bCompletedAlready || bEmittersCompleteOrDisabled || World->bIsTearingDown)
2577   Вызывает Complete(false)
2578   Возвращает true
2581 Возвращает false
```

<a id="sym-375253"></a>

## FNiagaraSystemInstance::Tick_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2584 · function

```
void FNiagaraSystemInstance::Tick_GameThread(float DeltaSeconds)
```

AST · строки 2584–2657

```
2586 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInst_TickGT)
2587 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2589 Объявляет — FNiagaraCrashReporterScope CRScope(this);
2591 Объявляет — FScopeCycleCounter SystemStat(System->GetStatID(true, false));
2594 Вызывает WaitForConcurrentTickAndFinalize(true)
2597 Если ( GetAttachComponent() == nullptr )
2599   Вызывает Complete(true)
2600   Завершает вызов без значения
2603 Если (IsComplete())
2605   Завершает вызов без значения
2609 Если (OverrideParameters->GetInterfacesDirty())
2611   Вызывает Reset(EResetMode::ReInit)
2613   Если (USceneComponent* Component = GetAttachComponent())
2615     Вызывает Component->MarkRenderStateDirty()
2617   Завершает вызов без значения
2620 Записывает в CachedDeltaSeconds значение DeltaSeconds
2621 Записывает в FixedBounds_CNC значение FixedBounds_GT
2623 Вызывает TickInstanceParameters_GameThread(DeltaSeconds)
2625 Вызывает TickDataInterfaces(DeltaSeconds, false)
2627 Обновляет Age операцией += с DeltaSeconds
2628 Обновляет TickCount операцией += с 1
2630 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
2631   Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
2634     Если (EmitterRef->IsWaitingForPSOCaching())
2636       Вызывает EmitterRef->UpdatePSOStatus()
2641 Ветка препроцессора — #if WITH_EDITOR
2643   Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Emitters)
2646     Объявляет — FNiagaraEmitterInstanceImpl* Emitter = EmitterRef->AsStateful();
2647     Если (Emitter == nullptr)
2649       Переходит к следующей итерации — continue;
2651     Если (Emitter->ShouldTick())
2653       Вызывает Emitter->TickRapidIterationParameters()
```

<a id="sym-375254"></a>

## FNiagaraSystemInstance::Tick_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2659 · function

```
void FNiagaraSystemInstance::Tick_Concurrent(bool bEnqueueGPUTickIfNeeded)
```

AST · строки 2659–2820

```
2661 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInst_TickCNC)
2662 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2663 Объявляет — FScopeCycleCounterUObject AdditionalScope(GetSystem(), GET_STATID(STAT_NiagaraOverview_GT_CNC));
2665 Объявляет — FNiagaraCrashReporterScope CRScope(this);
2668 Записывает в TotalGPUParamSize значение 0
2669 Записывает в ActiveGPUEmitterCount значение 0
2670 Записывает в GPUParamIncludeInterpolation значение false
2672 Если (IsComplete() || !::IsValid(System) || CachedDeltaSeconds < SMALL_NUMBER)
2674   Завершает вызов без значения
2677 Объявляет — const int32 NumEmitters = Emitters.Num();
2678 Объявляет — const TConstArrayView<FNiagaraEmitterExecutionIndex> EmitterExecutionOrder = GetEmitterExecutionOrder();
2679 Вызывает checkSlow(EmitterExecutionOrder.Num() <= NumEmitters)
2682 Объявляет — TBitArray<TInlineAllocator<8>> EmittersShouldTick;
2683 Вызывает EmittersShouldTick.Init(false, NumEmitters)
2685 Объявляет — bool bHasTickingEmitters = false;
2686 Перебор — for (const FNiagaraEmitterExecutionIndex& EmitterExecIdx : EmitterExecutionOrder)
2688   Объявляет — const FNiagaraEmitterInstance& Emitter = Emitters[EmitterExecIdx.EmitterIndex].Get();
2689   Если (Emitter.ShouldTick())
2691     Записывает в bHasTickingEmitters значение true
2692     Вызывает EmittersShouldTick.SetRange(EmitterExecIdx.EmitterIndex, 1, true)
2696 Если ( !bHasTickingEmitters )
2698   Завершает вызов без значения
2701 Объявляет — FScopeCycleCounter SystemStat(System->GetStatID(true, true));
2703 Перебор — for (const FNiagaraEmitterExecutionIndex& EmitterExecIdx : EmitterExecutionOrder)
2705   Если (EmittersShouldTick[EmitterExecIdx.EmitterIndex])
2707     Объявляет — FNiagaraEmitterInstance& Emitter = Emitters[EmitterExecIdx.EmitterIndex].Get();
2708     Вызывает Emitter.PreTick()
2712 Объявляет — int32 TotalCombinedParamStoreSize = 0;
2715 Перебор — for (const FNiagaraEmitterExecutionIndex& EmitterExecIdx : EmitterExecutionOrder)
2717   Объявляет — FNiagaraEmitterInstance& Emitter = Emitters[EmitterExecIdx.EmitterIndex].Get();
2718   Если (EmittersShouldTick[EmitterExecIdx.EmitterIndex])
2720     Вызывает Emitter.Tick(CachedDeltaSeconds)
2724   Если (!Emitter.IsComplete() && Emitter.GetSimTarget() == ENiagaraSimTarget::GPUComputeSim)
2726     Если (FNiagaraEmitterInstanceImpl* StatefulEmitter = Emitter.AsStateful())
2730       Объявляет — const bool bIsInactive = (StatefulEmitter->GetExecutionState() == ENiagaraExecutionState::Inactive) || (StatefulEmitter->GetExecutionState() == ENiagaraExecutionState::InactiveClear);
2731       Если (StatefulEmitter->HasTicked() || !bIsInactive)
2733         Если (const FNiagaraComputeExecutionContext* GPUContext = StatefulEmitter->GetGPUContext())
2735           Объявляет — const int32 InterpFactor = GPUContext->HasInterpolationParameters ? 2 : 1;
2737           Обновляет TotalCombinedParamStoreSize операцией += с InterpFactor * GPUContext->GetConstantBufferSize()
2738           Записывает в GPUParamIncludeInterpolation значение GPUContext->HasInterpolationParameters || GPUParamIncludeInterpolation
2739           Операция — ActiveGPUEmitterCount++
2746 Если (ActiveGPUEmitterCount)
2748   Объявляет — const int32 InterpFactor = GPUParamIncludeInterpolation ? 2 : 1;
2750   Записывает в TotalGPUParamSize значение InterpFactor * (sizeof(FNiagaraGlobalParameters) + sizeof(FNiagaraSystemParameters) + sizeof(FNiagaraOwnerParameters))
2751   Обновляет TotalGPUParamSize операцией += с InterpFactor * ActiveGPUEmitterCount * sizeof(FNiagaraEmitterParameters)
2752   Обновляет TotalGPUParamSize операцией += с TotalCombinedParamStoreSize
2756 Если ( FixedBounds_CNC.IsValid )
2758   Записывает в LocalBounds значение FixedBounds_CNC
2760 Иначе
2760   Если ( System->bFixedBounds )
2762     Записывает в LocalBounds значение System->GetFixedBounds()
2764   Иначе
2766     Объявляет — FBox NewDynamicBounds(ForceInit);
2767     Объявляет — FBox NewFixedBounds(ForceInit);
2768     Перебор — for (const auto& Emitter : Emitters)
2770       Если (Emitter->AreBoundsDynamic())
2772         Обновляет NewDynamicBounds операцией += с Emitter->GetBounds()
2774       Иначе
2776         Обновляет NewFixedBounds операцией += с Emitter->GetBounds()
2780     Записывает в LocalBounds значение FBox(ForceInit)
2781     Если (NewDynamicBounds.IsValid)
2783       Объявляет — FVector Center = NewDynamicBounds.GetCenter();
2784       Объявляет — FVector Extent = NewDynamicBounds.GetExtent();
2785       Если (GNiagaraEmitterBoundsDynamicSnapValue > 1.0f)
2787         Записывает в Extent.X значение FMath::CeilToDouble(Extent.X / GNiagaraEmitterBoundsDynamicSnapValue) * GNiagaraEmitterBoundsDynamicSnapValue
2788         Записывает в Extent.Y значение FMath::CeilToDouble(Extent.Y / GNiagaraEmitterBoundsDynamicSnapValue) * GNiagaraEmitterBoundsDynamicSnapValue
2789         Записывает в Extent.Z значение FMath::CeilToDouble(Extent.Z / GNiagaraEmitterBoundsDynamicSnapValue) * GNiagaraEmitterBoundsDynamicSnapValue
2791       Записывает в Extent значение Extent * GNiagaraEmitterBoundsDynamicExpandMultiplier
2792       Обновляет LocalBounds операцией += с FBox(Center - Extent, Center + Extent)
2794     Если (NewFixedBounds.IsValid)
2796       Объявляет — const FVector Center = NewFixedBounds.GetCenter();
2797       Объявляет — const FVector Extent = NewFixedBounds.GetExtent() * GNiagaraEmitterBoundsFixedExpandMultiplier;
2798       Обновляет LocalBounds операцией += с FBox(Center - Extent, Center + Extent)
2802     Если (LocalBounds.IsValid == false)
2807       Записывает в LocalBounds значение FBox(-FVector::OneVector, FVector::OneVector)
2813 Объявляет — FNiagaraSystemSimulation* Sim = SystemSimulation.Get();
2814 Вызывает check(Sim)
2815 Объявляет — ENiagaraGPUTickHandlingMode Mode = Sim->GetGPUTickHandlingMode();
2816 Если (Mode == ENiagaraGPUTickHandlingMode::Concurrent || (Mode == ENiagaraGPUTickHandlingMode::ConcurrentBatched && bEnqueueGPUTickIfNeeded))
2818   Вызывает GenerateAndSubmitGPUTick()
```

<a id="sym-375255"></a>

## FNiagaraSystemInstance::OnSimulationDestroyed

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2822 · function

```
void FNiagaraSystemInstance::OnSimulationDestroyed()
```

AST · строки 2822–2836

```
2826 Вызывает ensureMsgf(!IsSolo(), TEXT("OnSimulationDestroyed should only happen for systems referencing a simulation from the world manager"))
2827 Если (SystemSimulation.IsValid())
2829   Если (SystemInstanceIndex != INDEX_NONE)
2831     Вызывает SystemSimulation->SetInstanceState(this, ENiagaraSystemInstanceState::None)
2833   Вызывает UnbindParameters()
2834   Записывает в SystemSimulation значение nullptr
```

<a id="sym-375256"></a>

## FNiagaraSystemInstance::FinalizeTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2838 · function

```
void FNiagaraSystemInstance::FinalizeTick_GameThread(bool bEnqueueGPUTickIfNeeded)
```

AST · строки 2838–2895

```
2840 Объявляет — FNiagaraCrashReporterScope CRScope(this);
2842 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
2843 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemInst_FinalizeGT)
2844 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2847 Вызывает check(ConcurrentTickGraphEvent == nullptr || ConcurrentTickGraphEvent->IsComplete())
2848 Записывает в ConcurrentTickGraphEvent значение nullptr
2849 Вызывает check(ConcurrentTickBatchGraphEvent == nullptr || ConcurrentTickBatchGraphEvent->IsComplete())
2850 Записывает в ConcurrentTickBatchGraphEvent значение nullptr
2851 Вызывает FinalizeRef.ConditionalClear()
2856 Если (!bLODDistanceIsOverridden)
2858   Записывает в bLODDistanceIsValid значение false
2861 Если (!HandleCompletion())
2864   Вызывает TickDataInterfaces(CachedDeltaSeconds, true)
2868   Объявляет — FNiagaraSystemSimulation* Sim = SystemSimulation.Get();
2869   Вызывает checkf(Sim != nullptr, TEXT("SystemSimulation is nullptr during Finalize and the System(%s) AttachComponent(%s) ActualExecutionState(%d) SystemInstanceIndex(%d) SystemInstanceState(%s)"), *GetFullNameSafe(System), *GetFullNameSafe(GetAttachComponent()), EnumToUnderlyingType(ActualExecutionState), SystemInstanceIndex, *StaticEnum<ENiagaraSystemInstanceState>()->GetValueAsString(SystemInstanceState) )
2876   Объявляет — ENiagaraGPUTickHandlingMode Mode = Sim->GetGPUTickHandlingMode();
2877   Если (Mode == ENiagaraGPUTickHandlingMode::GameThread || (Mode == ENiagaraGPUTickHandlingMode::GameThreadBatched && bEnqueueGPUTickIfNeeded))
2879     Вызывает GenerateAndSubmitGPUTick()
2882   Если (OnPostTickDelegate.IsBound())
2884     Вызывает OnPostTickDelegate.Execute()
2888 Если (DeferredResetMode != EResetMode::None)
2890   Объявляет — const EResetMode ResetMode = DeferredResetMode;
2891   Записывает в DeferredResetMode значение EResetMode::None
2893   Вызывает Reset(ResetMode)
```

<a id="sym-375257"></a>

## FNiagaraSystemInstance::GenerateAndSubmitGPUTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2897 · function

```
void FNiagaraSystemInstance::GenerateAndSubmitGPUTick()
```

AST · строки 2897–2916

```
2899 Если (NeedsGPUTick())
2901   Вызывает ensure(!IsComplete())
2902   Объявляет — FNiagaraGPUSystemTick GPUTick;
2903   Вызывает InitGPUTick(GPUTick)
2909   Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraGiveSystemInstanceTickToRT)( [RT_Proxy=SystemGpuComputeProxy.Get(), GPUTick](FRHICommandListImmediate& RHICmdList) mutable { RT_Proxy->QueueTick(GPUTick); } )
```

<a id="sym-375258"></a>

## FNiagaraSystemInstance::GenerateAndSubmitGPUTick::__anonc18a7e0f0702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2911 · function

```
FNiagaraSystemInstance::GenerateAndSubmitGPUTick::__anonc18a7e0f0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2911–2913

```
2910 Захват лямбды — [RT_Proxy=SystemGpuComputeProxy.Get(), GPUTick]
2912 Вызывает RT_Proxy->QueueTick(GPUTick)
```

<a id="sym-375259"></a>

## FNiagaraSystemInstance::InitGPUTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2918 · function

```
void FNiagaraSystemInstance::InitGPUTick(FNiagaraGPUSystemTick & OutTick)
```

AST · строки 2918–2935

```
2920 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraInitGPUSystemTick)
2921 Вызывает check(SystemGpuComputeProxy.IsValid())
2922 Вызывает OutTick.Init(this)
```

<a id="sym-375260"></a>

## FNiagaraSystemInstance::RaiseNeedsUIResync

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2938 · function

```
void FNiagaraSystemInstance::RaiseNeedsUIResync()
```

Выполняет присваивание bNeedsUIResync из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2938–2941

```
2940 Записывает в bNeedsUIResync значение true
```

<a id="sym-375261"></a>

## FNiagaraSystemInstance::HandleNeedsUIResync

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2943 · function

```
bool FNiagaraSystemInstance::HandleNeedsUIResync()
```

AST · строки 2943–2948

```
2945 Объявляет — bool bRet = bNeedsUIResync;
2946 Записывает в bNeedsUIResync значение false
2947 Возвращает bRet
```

<a id="sym-375262"></a>

## FNiagaraSystemInstance::GetIsolateEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2952 · function

```
bool FNiagaraSystemInstance::GetIsolateEnabled() const
```

AST · строки 2952–2959

```
2954 Если (::IsValid(System))
2956   Возвращает System->GetIsolateEnabled()
2958 Возвращает false
```

<a id="sym-375263"></a>

## FNiagaraSystemInstance::DestroyDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2962 · function

```
void FNiagaraSystemInstance::DestroyDataInterfaceInstanceData()
```

AST · строки 2962–2977

```
2964 Перебор — for (TPair<TWeakObjectPtr<UNiagaraDataInterface>, int32>& Pair : DataInterfaceInstanceDataOffsets)
2966   Если (UNiagaraDataInterface* Interface = Pair.Key.Get())
2968     Вызывает Interface->DestroyPerInstanceData(&DataInterfaceInstanceData[Pair.Value], this)
2972 Вызывает DataInterfaceInstanceDataOffsets.Empty()
2973 Вызывает DataInterfaceInstanceData.Empty()
2974 Вызывает PreTickDataInterfaces.Empty()
2975 Вызывает PostTickDataInterfaces.Empty()
2976 Вызывает GPUDataInterfaces.Empty()
```

<a id="sym-375264"></a>

## FNiagaraSystemInstance::GetSimulationForHandle

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2979 · function

```
FNiagaraEmitterInstancePtr FNiagaraSystemInstance::GetSimulationForHandle(const FNiagaraEmitterHandle & EmitterHandle) const
```

AST · строки 2979–2989

```
2981 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
2983   Если ( Emitter->GetEmitterHandle().GetId() == EmitterHandle.GetId() )
2985     Возвращает Emitter
2988 Возвращает nullptr
```

<a id="sym-375265"></a>

## FNiagaraSystemInstance::GetSceneComponentUtils

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2991 · function

```
const INiagaraSceneComponentUtils & FNiagaraSystemInstance::GetSceneComponentUtils(FNiagaraSystemInstance * Instance)
```

Границы Ctags · строки 2991–2995

```
2993 Объявляет — static FNiagaraActorSceneComponentUtils GNullUtils(nullptr);
2994 Возвращает Instance && Instance->SceneComponentUtils.IsValid() ? *Instance->SceneComponentUtils.Get() : GNullUtils
```

<a id="sym-375266"></a>

## FNiagaraSystemInstance::GetEmitterExecutionOrder

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 2997 · function

```
TConstArrayView<FNiagaraEmitterExecutionIndex> FNiagaraSystemInstance::GetEmitterExecutionOrder() const
```

AST · строки 2997–3008

```
2999 Если (SystemSimulation != nullptr)
3001   Объявляет — const UNiagaraSystem* NiagaraSystem = SystemSimulation->GetSystem();
3002   Если (ensure(NiagaraSystem != nullptr))
3004     Возвращает NiagaraSystem->GetEmitterExecutionOrder()
3007 Возвращает MakeArrayView<FNiagaraEmitterExecutionIndex>(nullptr, 0)
```

<a id="sym-375267"></a>

## FNiagaraSystemInstance::GetSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3010 · function

```
FBox FNiagaraSystemInstance::GetSystemFixedBounds() const
```

AST · строки 3010–3024

```
3012 Если (FixedBounds_GT.IsValid)
3014   Возвращает FixedBounds_GT
3016 Иначе
3018   Если (::IsValid(System) && System->bFixedBounds)
3020     Возвращает System->GetFixedBounds()
3023 Возвращает FBox(ForceInit)
```

<a id="sym-375268"></a>

## FNiagaraSystemInstance::SetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3026 · function

```
void FNiagaraSystemInstance::SetEmitterFixedBounds(FName EmitterName,const FBox & InLocalBounds)
```

AST · строки 3026–3039

```
3028 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
3030   Если ( Emitter->GetEmitterHandle().GetName() == EmitterName )
3032     Вызывает Emitter->SetFixedBounds(InLocalBounds)
3033     Завершает вызов без значения
3038 Вызывает UE_LOGF(LogNiagara, Warning, "SetEmitterFixedBounds: Failed to find Emitter(%ls) System(%ls) Component(%ls)", *EmitterName.ToString(), *GetNameSafe(System), *GetFullNameSafe(GetAttachComponent()))
```

<a id="sym-375269"></a>

## FNiagaraSystemInstance::GetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3041 · function

```
FBox FNiagaraSystemInstance::GetEmitterFixedBounds(FName EmitterName) const
```

AST · строки 3041–3054

```
3043 Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : Emitters)
3045   Если (Emitter->GetEmitterHandle().GetName() == EmitterName)
3047     Возвращает Emitter->GetFixedBounds()
3052 Вызывает UE_LOGF(LogNiagara, Warning, "GetEmitterFixedBounds: Failed to find Emitter(%ls) System(%ls) Component(%ls)", *EmitterName.ToString(), *GetNameSafe(System), *GetFullNameSafe(GetAttachComponent()))
3053 Возвращает FBox(ForceInit)
```

<a id="sym-375270"></a>

## FNiagaraSystemInstance::GetEmitterByID

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3056 · function

```
FNiagaraEmitterInstance * FNiagaraSystemInstance::GetEmitterByID(FNiagaraEmitterID InID) const
```

AST · строки 3056–3061

```
3059 Объявляет — int32 EmitterIndex = InID.ID;
3060 Возвращает Emitters.IsValidIndex(EmitterIndex) ? &Emitters[EmitterIndex].Get() : nullptr
```

<a id="sym-375271"></a>

## FNiagaraSystemInstance::SetForceSolo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3063 · function

```
void FNiagaraSystemInstance::SetForceSolo(bool bInForceSolo)
```

AST · строки 3063–3072

```
3065 Если (bForceSolo == bInForceSolo)
3067   Завершает вызов без значения
3070 Записывает в bForceSolo значение bInForceSolo
3071 Вызывает SetSolo(bForceSolo)
```

<a id="sym-375272"></a>

## FNiagaraSystemInstance::EvaluateBoundFunction

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3074 · function

```
void FNiagaraSystemInstance::EvaluateBoundFunction(FName FunctionName,bool & UsedOnCpu,bool & UsedOnGpu) const
```

AST · строки 3074–3119

```
3076 Объявляет — auto ScriptUsesFunction = [&](UNiagaraScript* Script) { if (Script) { const bool IsGpuScript = UNiagaraScript::IsGPUScript(Script->Usage); if (!UsedOnGpu && IsGpuScript) { for (const FNiagaraDataInterfaceGPUParamInfo& DIParamInfo : Script->GetDataInterfaceGPUParamInfos()) { auto GpuFunctionPredicate = [&](const FNiagaraDataInterfaceGeneratedFunction& DIFunction) { return DIFunction.DefinitionName == FunctionName; }; if (DIParamInfo.GeneratedFunctions.ContainsByPredicate(GpuFunctionPredicate)) { UsedOnGpu = true; break; } } } if (!UsedOnCpu && !IsGpuScript) { auto CpuFunctionPredicate = [&](const FVMExternalFunctionBindingInfo& BindingInfo) { return BindingInfo.Name == FunctionName; }; const FNiagaraVMExecutableData& VMExecData = Script->GetVMExecutableData(); if (VMExecData.CalledVMExternalFunctions.ContainsByPredicate(CpuFunctionPredicate)) { UsedOnCpu = true; } } } };
3115 Если (::IsValid(System))
3117   Вызывает System->ForEachScript(ScriptUsesFunction)
```

<a id="sym-375273"></a>

## FNiagaraSystemInstance::EvaluateBoundFunction::__anonc18a7e0f0802

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3077 · function

```
FNiagaraSystemInstance::EvaluateBoundFunction::__anonc18a7e0f0802(UNiagaraScript* Script)
```

Лямбда AST · строки 3077–3113

```
3076 Захват лямбды — [&]
3078 Если (Script)
3080   Объявляет — const bool IsGpuScript = UNiagaraScript::IsGPUScript(Script->Usage);
3082   Если (!UsedOnGpu && IsGpuScript)
3084     Перебор — for (const FNiagaraDataInterfaceGPUParamInfo& DIParamInfo : Script->GetDataInterfaceGPUParamInfos())
3086       Объявляет — auto GpuFunctionPredicate = [&](const FNiagaraDataInterfaceGeneratedFunction& DIFunction) { return DIFunction.DefinitionName == FunctionName; };
3091       Если (DIParamInfo.GeneratedFunctions.ContainsByPredicate(GpuFunctionPredicate))
3093         Записывает в UsedOnGpu значение true
3094         Выходит из ближайшего цикла или switch — break;
3099   Если (!UsedOnCpu && !IsGpuScript)
3101     Объявляет — auto CpuFunctionPredicate = [&](const FVMExternalFunctionBindingInfo& BindingInfo) { return BindingInfo.Name == FunctionName; };
3106     Объявляет — const FNiagaraVMExecutableData& VMExecData = Script->GetVMExecutableData();
3107     Если (VMExecData.CalledVMExternalFunctions.ContainsByPredicate(CpuFunctionPredicate))
3109       Записывает в UsedOnCpu значение true
```

<a id="sym-375274"></a>

## FNiagaraSystemInstance::EvaluateBoundFunction::__anonc18a7e0f0802::__anonc18a7e0f0902

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3087 · function

```
FNiagaraSystemInstance::EvaluateBoundFunction::__anonc18a7e0f0802::__anonc18a7e0f0902(const FNiagaraDataInterfaceGeneratedFunction& DIFunction)
```

Лямбда AST · строки 3087–3089

```
3086 Захват лямбды — [&]
3088 Возвращает DIFunction.DefinitionName == FunctionName
```

<a id="sym-375275"></a>

## FNiagaraSystemInstance::EvaluateBoundFunction::__anonc18a7e0f0802::__anonc18a7e0f0a02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3102 · function

```
FNiagaraSystemInstance::EvaluateBoundFunction::__anonc18a7e0f0802::__anonc18a7e0f0a02(const FVMExternalFunctionBindingInfo& BindingInfo)
```

Лямбда AST · строки 3102–3104

```
3101 Захват лямбды — [&]
3103 Возвращает BindingInfo.Name == FunctionName
```

<a id="sym-375276"></a>

## FNiagaraSystemInstance::OnInitialized

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3122 · function

```
FNiagaraSystemInstance::FOnInitialized & FNiagaraSystemInstance::OnInitialized()
```

Границы Ctags · строки 3122–3125

```
3124 Возвращает OnInitializedDelegate
```

<a id="sym-375277"></a>

## FNiagaraSystemInstance::OnReset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3127 · function

```
FNiagaraSystemInstance::FOnReset & FNiagaraSystemInstance::OnReset()
```

Границы Ctags · строки 3127–3130

```
3129 Возвращает OnResetDelegate
```

<a id="sym-375278"></a>

## FNiagaraSystemInstance::OnDestroyed

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3132 · function

```
FNiagaraSystemInstance::FOnDestroyed & FNiagaraSystemInstance::OnDestroyed()
```

Границы Ctags · строки 3132–3135

```
3134 Возвращает OnDestroyedDelegate
```

<a id="sym-375279"></a>

## FNiagaraSystemInstance::GetCrashReporterTag

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3138 · function

```
const FString & FNiagaraSystemInstance::GetCrashReporterTag() const
```

Границы Ctags · строки 3138–3154

```
3140 Если (CrashReporterTag.IsEmpty())
3142   Объявляет — UNiagaraComponent* AttachComponent = Cast<UNiagaraComponent>(GetAttachComponent());
3143   Объявляет — USceneComponent* AttachParent = AttachComponent ? AttachComponent->GetAttachParent() : nullptr;
3145   Записывает в CrashReporterTag значение FString::Printf( TEXT("SystemInstance | System: %s | bSolo: %s | Component: %s | AttachedTo: %s |"), *GetFullNameSafe(GetSystem()), IsSolo() ? TEXT("true") : TEXT("false"), *GetFullNameSafe(AttachComponent), *GetFullNameSafe(AttachParent) )
3153 Возвращает CrashReporterTag
```

<a id="sym-375280"></a>

## FNiagaraSystemInstance::InitSystemState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3156 · function

```
void FNiagaraSystemInstance::InitSystemState()
```

AST · строки 3156–3166

```
3158 Объявляет — const FNiagaraSystemStateData& SystemStateData = System->GetSystemStateData();
3159 Вызывает SystemState_RandomStream.Initialize(RandomSeed + RandomSeedOffset)
3161 Записывает в SystemState_LoopCount значение 0
3162 Записывает в SystemState_CurrentLoopDuration значение SystemState_RandomStream.FRandRange(SystemStateData.LoopDuration.Min, SystemStateData.LoopDuration.Max)
3163 Записывает в SystemState_CurrentLoopDelay значение SystemState_RandomStream.FRandRange(SystemStateData.LoopDelay.Min, SystemStateData.LoopDelay.Max)
3164 Записывает в SystemState_CurrentLoopAgeStart значение 0.0f
3165 Записывает в SystemState_CurrentLoopAgeEnd значение SystemState_CurrentLoopAgeStart + SystemState_CurrentLoopDelay + SystemState_CurrentLoopDuration
```

<a id="sym-375281"></a>

## FNiagaraSystemInstance::TickSystemState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstance.cpp, строка 3168 · function

```
void FNiagaraSystemInstance::TickSystemState()
```

AST · строки 3168–3228

```
3170 Объявляет — const uint32 ParameterIndex = GetParameterIndex();
3171 Объявляет — const FNiagaraSystemParameters& CurrentSystemParameters = SystemParameters[ParameterIndex];
3172 Объявляет — ENiagaraExecutionState ExecutionState = static_cast<ENiagaraExecutionState>(CurrentSystemParameters.EngineExecutionState);
3174 Если (ExecutionState == ENiagaraExecutionState::Active)
3176   Если (Age < SystemState_CurrentLoopAgeEnd)
3178     Завершает вызов без значения
3181   Объявляет — const FNiagaraSystemStateData& SystemStateData = System->GetSystemStateData();
3182   Если (SystemStateData.bIgnoreSystemState == false)
3184     Объявляет — const ENiagaraExecutionState InactiveExecutionState = SystemStateData.InactiveResponse == ENiagaraSystemInactiveResponse::Kill ? ENiagaraExecutionState::Complete : ENiagaraExecutionState::Inactive;
3186     Если (SystemStateData.LoopBehavior == ENiagaraLoopBehavior::Once)
3188       Вызывает SetActualExecutionState(InactiveExecutionState)
3189       Завершает вызов без значения
3193     Тело цикла — do
3195       Операция — ++SystemState_LoopCount
3196       Если (SystemStateData.LoopBehavior == ENiagaraLoopBehavior::Multiple && SystemState_LoopCount >= SystemStateData.LoopCount)
3198         Вызывает SetActualExecutionState(InactiveExecutionState)
3199         Завершает вызов без значения
3202       Если (SystemStateData.bRecalculateDurationEachLoop)
3204         Записывает в SystemState_CurrentLoopDuration значение SystemState_RandomStream.FRandRange(SystemStateData.LoopDuration.Min, SystemStateData.LoopDuration.Max)
3207       Если (SystemStateData.bDelayFirstLoopOnly)
3209         Записывает в SystemState_CurrentLoopDelay значение 0.0f
3211       Иначе
3211         Если (SystemStateData.bRecalculateDelayEachLoop)
3213           Записывает в SystemState_CurrentLoopDelay значение SystemState_RandomStream.FRandRange(SystemStateData.LoopDelay.Min, SystemStateData.LoopDelay.Max)
3216       Записывает в SystemState_CurrentLoopAgeStart значение SystemState_CurrentLoopAgeEnd
3217       Записывает в SystemState_CurrentLoopAgeEnd значение SystemState_CurrentLoopAgeStart + SystemState_CurrentLoopDelay + SystemState_CurrentLoopDuration
3193     Условие продолжения — (Age >= SystemState_CurrentLoopAgeEnd)
3227 Вызывает SetActualExecutionState(ExecutionState)
```

<a id="sym-375282"></a>

## FNiagaraSystemInstanceController::FNiagaraSystemInstanceController

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 11 · function

```
FNiagaraSystemInstanceController::FNiagaraSystemInstanceController()
```

AST · строки 11–16

```
12 Инициализирует — : bNeedsRendererRecache(false) , bNeedsOverrideParametersTicked(false) , bNeedsUpdateEmitterMaterials(false)
15 Пустое тело функции.
```

<a id="sym-375283"></a>

## FNiagaraSystemInstanceController::Initialize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 18 · function

```
void FNiagaraSystemInstanceController::Initialize(UWorld & World,UNiagaraSystem & System,FNiagaraUserRedirectionParameterStore * InOverrideParameters,USceneComponent * AttachComponent,ENiagaraTickBehavior TickBehavior,bool bPooled,int32 RandomSeedOffset,bool bForceSolo,int32 InWarmupTickCount,float InWarmupTickDelta)
```

AST · строки 18–33

```
21 Записывает в OverrideParameters значение InOverrideParameters
23 Вызывает FNiagaraSystemInstance::AllocateSystemInstance(SystemInstance, World, System, OverrideParameters, AttachComponent, TickBehavior, bPooled)
25 Вызывает SystemInstance->SetRandomSeedOffset(RandomSeedOffset)
26 Вызывает SystemInstance->SetWarmupSettings(InWarmupTickCount, InWarmupTickDelta)
27 Вызывает SystemInstance->Init(bForceSolo)
29 Записывает в WorldManager значение FNiagaraWorldManager::Get(&World)
30 Вызывает check(WorldManager)
32 Вызывает UpdateEmitterMaterials()
```

<a id="sym-375284"></a>

## FNiagaraSystemInstanceController::Release

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 35 · function

```
void FNiagaraSystemInstanceController::Release()
```

AST · строки 35–45

```
37 Вызывает checkf(!SystemInstance.IsValid() || SystemInstance->IsComplete(), TEXT("NiagraSystemInstance must be complete when releasing the controller.  System(%s) Component(%s)"), *GetNameSafe(SystemInstance->GetSystem()), *GetFullNameSafe(SystemInstance->GetAttachComponent()))
41 Вызывает FNiagaraSystemInstance::DeallocateSystemInstance(SystemInstance)
42 Записывает в WorldManager значение nullptr
43 Записывает в OverrideParameters значение nullptr
44 Вызывает OnMaterialsUpdatedDelegate.Unbind()
```

<a id="sym-375285"></a>

## FNiagaraSystemInstanceController::HasValidSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 47 · function

```
bool FNiagaraSystemInstanceController::HasValidSimulation() const
```

AST · строки 47–55

```
49 Если (SystemInstance.IsValid())
51   Возвращает SystemInstance->GetSystemSimulation().IsValid()
54 Возвращает false
```

<a id="sym-375286"></a>

## FNiagaraSystemInstanceController::CreateSystemRenderData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 57 · function

```
FNiagaraSystemRenderData * FNiagaraSystemInstanceController::CreateSystemRenderData(ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 57–65

```
59 Если (auto SystemInst = SystemInstance.Get())
62   Возвращает new FNiagaraSystemRenderData(*this, *SystemInst, FeatureLevel)
64 Возвращает nullptr
```

<a id="sym-375287"></a>

## FNiagaraSystemInstanceController::GenerateSetDynamicDataCommands

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 67 · function

```
void FNiagaraSystemInstanceController::GenerateSetDynamicDataCommands(FNiagaraSystemRenderData::FSetDynamicDataCommandList & Commands,FNiagaraSystemRenderData & RenderData,const FNiagaraSceneProxy & SceneProxy)
```

AST · строки 67–70

```
69 Вызывает RenderData.GenerateSetDynamicDataCommands(Commands, SceneProxy, SystemInstance.Get(), EmitterMaterials)
```

<a id="sym-375288"></a>

## FNiagaraSystemInstanceController::PostTickRenderers

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 72 · function

```
void FNiagaraSystemInstanceController::PostTickRenderers(FNiagaraSystemRenderData & RenderData)
```

AST · строки 72–94

```
74 Если (auto SystemInst = SystemInstance.Get())
76   Если (bNeedsOverrideParametersTicked)
78     Записывает в bNeedsOverrideParametersTicked значение false
79     Вызывает OverrideParameters->ResolvePositions(SystemInst->GetLWCConverter())
80     Вызывает OverrideParameters->Tick()
82   Если (bNeedsUpdateEmitterMaterials)
84     Записывает в bNeedsUpdateEmitterMaterials значение false
85     Вызывает UpdateEmitterMaterials()
87   Если (bNeedsRendererRecache)
89     Вызывает RenderData.RecacheRenderers(*SystemInst, *this)
90     Записывает в bNeedsRendererRecache значение false
92   Вызывает RenderData.PostTickRenderers(*SystemInst)
```

<a id="sym-375289"></a>

## FNiagaraSystemInstanceController::NotifyRenderersComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 96 · function

```
void FNiagaraSystemInstanceController::NotifyRenderersComplete(FNiagaraSystemRenderData & RenderData)
```

AST · строки 96–102

```
98 Если (auto SystemInst = SystemInstance.Get())
100   Вызывает RenderData.OnSystemComplete(*SystemInst)
```

<a id="sym-375290"></a>

## FNiagaraSystemInstanceController::CollectPSOPrecacheData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 104 · function

```
void FNiagaraSystemInstanceController::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & List) const
```

AST · строки 104–123

```
106 Если (!SystemInstance.IsValid())
108   Завершает вызов без значения
111 Объявляет — FMaterialInterfacePSOPrecacheParams NewEntry;
112 Вызывает NewEntry.PSOPrecacheParams.SetMobility(EComponentMobility::Movable)
114 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInst : SystemInstance->GetEmitters())
116   Вызывает EmitterInst->ForEachEnabledRenderer( [&](const UNiagaraRendererProperties* Properties) { Properties->CollectPSOPrecacheData(&EmitterInst.Get(), List); } )
```

<a id="sym-375291"></a>

## FNiagaraSystemInstanceController::CollectPSOPrecacheData::__anond7b7d2330102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 118 · function

```
FNiagaraSystemInstanceController::CollectPSOPrecacheData::__anond7b7d2330102(const UNiagaraRendererProperties* Properties)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&]
119 Вызывает Properties->CollectPSOPrecacheData(&EmitterInst.Get(), List)
```

<a id="sym-375292"></a>

## FNiagaraSystemInstanceController::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 125 · function

```
void FNiagaraSystemInstanceController::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 125–156

```
127 Если (!SystemInstance.IsValid())
129   Завершает вызов без значения
132 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInst : SystemInstance->GetEmitters())
134   Вызывает EmitterInst->ForEachEnabledRenderer( [&](const UNiagaraRendererProperties* Properties) { bool bCreateMidsForUsedMaterials = Properties->NeedsMIDsForMaterials(); TArray<UMaterialInterface*> Mats; Properties->GetUsedMaterials(&EmitterInst.Get(), Mats); if (Properties->NeedsMIDsForMaterials()) { for (const FMaterialOverride& Override : EmitterMaterials) { if (Override.EmitterRendererProperty == Properties && Mats.IsValidIndex(Override.MaterialSubIndex)) { Mats[Override.MaterialSubIndex] = Override.Material; } } } OutMaterials.Append(Mats); } )
```

<a id="sym-375293"></a>

## FNiagaraSystemInstanceController::GetUsedMaterials::__anond7b7d2330202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 136 · function

```
FNiagaraSystemInstanceController::GetUsedMaterials::__anond7b7d2330202(const UNiagaraRendererProperties* Properties)
```

Лямбда AST · строки 136–153

```
135 Захват лямбды — [&]
137 Объявляет — bool bCreateMidsForUsedMaterials = Properties->NeedsMIDsForMaterials();
138 Объявляет — TArray<UMaterialInterface*> Mats;
139 Вызывает Properties->GetUsedMaterials(&EmitterInst.Get(), Mats)
141 Если (Properties->NeedsMIDsForMaterials())
143   Перебор — for (const FMaterialOverride& Override : EmitterMaterials)
145     Если (Override.EmitterRendererProperty == Properties && Mats.IsValidIndex(Override.MaterialSubIndex))
147       Записывает в Mats[Override.MaterialSubIndex] значение Override.Material
152 Вызывает OutMaterials.Append(Mats)
```

<a id="sym-375294"></a>

## FNiagaraSystemInstanceController::GetMaterialStreamingInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 158 · function

```
void FNiagaraSystemInstanceController::GetMaterialStreamingInfo(FNiagaraMaterialAndScaleArray & OutMaterialAndScales) const
```

AST · строки 158–231

```
160 Если (!SystemInstance.IsValid())
162   Завершает вызов без значения
167 Если ( IsInGameThread() )
169   Объявляет — FNiagaraParameterStore& InstanceParameters = SystemInstance->GetInstanceParameters();
170   Объявляет — const bool bInstancesDirty = InstanceParameters.GetInterfacesDirty() || InstanceParameters.GetUObjectsDirty();
171   Объявляет — const bool bOverridesDirty = OverrideParameters && (OverrideParameters->GetInterfacesDirty() || OverrideParameters->GetUObjectsDirty());
172   Если (bInstancesDirty || bOverridesDirty)
174     Вызывает SystemInstance->WaitForConcurrentTickDoNotFinalize()
175     Если (bOverridesDirty)
177       Вызывает OverrideParameters->Tick()
179     Если (bInstancesDirty)
181       Вызывает InstanceParameters.Tick()
186 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInst : SystemInstance->GetEmitters())
188   Вызывает EmitterInst->GetRendererBoundVariables().Tick()
190   Вызывает EmitterInst->ForEachEnabledRenderer( [&](UNiagaraRendererProperties* Properties) { TArray<UMaterialInterface*> UsedMaterials; Properties->GetUsedMaterials(&EmitterInst.Get(), UsedMaterials); if (UsedMaterials.Num() == 0) { return; } if (Properties->NeedsMIDsForMaterials()) { for (const FMaterialOverride& Override : EmitterMaterials) { if (Override.EmitterRendererProperty == Properties && UsedMaterials.IsValidIndex(Override.MaterialSubIndex)) { UsedMaterials[Override.MaterialSubIndex] = Override.Material; } } } const float StreamingScale = Properties->GetMaterialStreamingScale(); for (UMaterialInterface* UsedMaterial : UsedMaterials) { if (UsedMaterial == nullptr) { continue; } if (FNiagaraMaterialAndScale* Existing = OutMaterialAndScales.FindByPredicate([UsedMaterial](const FNiagaraMaterialAndScale& Existing) { return Existing.Material == UsedMaterial; })) { Existing->Scale = FMath::Max(Existing->Scale, StreamingScale); } else { OutMaterialAndScales.Emplace(UsedMaterial, StreamingScale); } } } )
```

<a id="sym-375295"></a>

## FNiagaraSystemInstanceController::GetMaterialStreamingInfo::__anond7b7d2330302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 192 · function

```
FNiagaraSystemInstanceController::GetMaterialStreamingInfo::__anond7b7d2330302(UNiagaraRendererProperties* Properties)
```

Лямбда AST · строки 192–228

```
191 Захват лямбды — [&]
193 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
194 Вызывает Properties->GetUsedMaterials(&EmitterInst.Get(), UsedMaterials)
195 Если (UsedMaterials.Num() == 0)
197   Завершает вызов без значения
200 Если (Properties->NeedsMIDsForMaterials())
202   Перебор — for (const FMaterialOverride& Override : EmitterMaterials)
204     Если (Override.EmitterRendererProperty == Properties && UsedMaterials.IsValidIndex(Override.MaterialSubIndex))
206       Записывает в UsedMaterials[Override.MaterialSubIndex] значение Override.Material
211 Объявляет — const float StreamingScale = Properties->GetMaterialStreamingScale();
212 Перебор — for (UMaterialInterface* UsedMaterial : UsedMaterials)
214   Если (UsedMaterial == nullptr)
216     Переходит к следующей итерации — continue;
219   Если (FNiagaraMaterialAndScale* Existing = OutMaterialAndScales.FindByPredicate([UsedMaterial](const FNiagaraMaterialAndScale& Existing) { return Existing.Material == UsedMaterial; }))
221     Записывает в Existing->Scale значение FMath::Max(Existing->Scale, StreamingScale)
223   Иначе
225     Вызывает OutMaterialAndScales.Emplace(UsedMaterial, StreamingScale)
```

<a id="sym-375296"></a>

## FNiagaraSystemInstanceController::GetMaterialStreamingInfo::__anond7b7d2330302::__anond7b7d2330402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 219 · function

```
FNiagaraSystemInstanceController::GetMaterialStreamingInfo::__anond7b7d2330302::__anond7b7d2330402(const FNiagaraMaterialAndScale& Existing)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [UsedMaterial]
219 Возвращает Existing.Material == UsedMaterial
```

<a id="sym-375297"></a>

## FNiagaraSystemInstanceController::GetStreamingMeshInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 233 · function

```
void FNiagaraSystemInstanceController::GetStreamingMeshInfo(const FBoxSphereBounds & OwnerBounds,FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 233–249

```
235 Если (!SystemInstance.IsValid())
237   Завершает вызов без значения
240 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInst : SystemInstance->GetEmitters())
242   Вызывает EmitterInst->ForEachEnabledRenderer( [&](const UNiagaraRendererProperties* Properties) { Properties->GetStreamingMeshInfo(OwnerBounds, &EmitterInst.Get(), OutStreamingRenderAssets); } )
```

<a id="sym-375298"></a>

## FNiagaraSystemInstanceController::GetStreamingMeshInfo::__anond7b7d2330502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 244 · function

```
FNiagaraSystemInstanceController::GetStreamingMeshInfo::__anond7b7d2330502(const UNiagaraRendererProperties* Properties)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [&]
245 Вызывает Properties->GetStreamingMeshInfo(OwnerBounds, &EmitterInst.Get(), OutStreamingRenderAssets)
```

<a id="sym-375299"></a>

## FNiagaraSystemInstanceController::GetMaterialOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 251 · function

```
UMaterialInterface * FNiagaraSystemInstanceController::GetMaterialOverride(const UNiagaraRendererProperties * InProps,int32 InMaterialSubIndex) const
```

AST · строки 251–262

```
253 Перебор — for (const FMaterialOverride& Override : EmitterMaterials)
255   Если (Override.EmitterRendererProperty == InProps && InMaterialSubIndex == Override.MaterialSubIndex)
257     Возвращает Override.Material
261 Возвращает nullptr
```

<a id="sym-375300"></a>

## FNiagaraSystemInstanceController::GetGpuComputeTickStage

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 264 · function

```
ENiagaraGpuComputeTickStage::Type FNiagaraSystemInstanceController::GetGpuComputeTickStage() const
```

AST · строки 264–275

```
266 Объявляет — ENiagaraGpuComputeTickStage::Type TickStage = ENiagaraGpuComputeTickStage::PreInitViews;
267 Если (SystemInstance.IsValid())
269   Если (FNiagaraSystemGpuComputeProxy* GpuComputeProxy = SystemInstance->GetSystemGpuComputeProxy())
271     Возвращает GpuComputeProxy->GetComputeTickStage()
274 Возвращает TickStage
```

<a id="sym-375301"></a>

## FNiagaraSystemInstanceController::DebugDump

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 277 · function

```
void FNiagaraSystemInstanceController::DebugDump(bool bFullDump)
```

AST · строки 277–302

```
279 Если (SystemInstance.IsValid())
281   Объявляет — const UEnum* ExecutionStateEnum = StaticEnum<ENiagaraExecutionState>();
282   Вызывает UE_LOGF(LogNiagara, Log, "\tSystem ExecutionState(%ls) RequestedExecutionState(%ls)", *ExecutionStateEnum->GetNameStringByIndex((int32)SystemInstance->GetActualExecutionState()), *ExecutionStateEnum->GetNameStringByIndex((int32)SystemInstance->GetRequestedExecutionState()))
284   Если (!SystemInstance->IsComplete())
286     Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : SystemInstance->GetEmitters())
288       Если ( Emitter->GetEmitter() != nullptr )
290         Вызывает UE_LOGF(LogNiagara, Log, "\tEmitter '%ls' ExecutionState(%ls) NumParticles(%d)", *Emitter->GetEmitterHandle().GetUniqueInstanceName(), *ExecutionStateEnum->GetNameStringByIndex((int32)Emitter->GetExecutionState()), Emitter->GetNumParticles())
295   Если (bFullDump)
297     Вызывает UE_LOGF(LogNiagara, Log, "=========================== Begin Full Dump ===========================")
298     Вызывает SystemInstance->Dump()
299     Вызывает UE_LOGF(LogNiagara, Log, "=========================== End Full Dump ===========================")
```

<a id="sym-375302"></a>

## FNiagaraSystemInstanceController::GetTotalBytesUsed

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 304 · function

```
SIZE_T FNiagaraSystemInstanceController::GetTotalBytesUsed() const
```

AST · строки 304–316

```
306 Объявляет — SIZE_T Size = 0;
307 Если (IsValid())
309   Перебор — for (const FNiagaraEmitterInstanceRef& Emitter : GetSystemInstance_Unsafe()->GetEmitters())
311     Обновляет Size операцией += с Emitter->GetTotalBytesUsed()
315 Возвращает Size
```

<a id="sym-375303"></a>

## FNiagaraSystemInstanceController::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 318 · function

```
void FNiagaraSystemInstanceController::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 318–326

```
320 Перебор — for (auto& Override : EmitterMaterials)
322   Вызывает Collector.AddReferencedObject(Override.Material)
```

<a id="sym-375304"></a>

## FNiagaraSystemInstanceController::UpdateEmitterMaterials

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 328 · function

```
void FNiagaraSystemInstanceController::UpdateEmitterMaterials()
```

AST · строки 328–388

```
330 Вызывает check(IsInRenderingThread() || IsInGameThread() || IsAsyncLoading() || UE::IsSavingPackage())
332 Объявляет — TArray<FMaterialOverride> NewEmitterMaterials;
333 Если (SystemInstance)
335   Цикл — for (int32 i = 0; i < SystemInstance->GetEmitters().Num(); i++)
337     Объявляет — FNiagaraEmitterInstance* EmitterInst = &SystemInstance->GetEmitters()[i].Get();
338     Вызывает EmitterInst->ForEachEnabledRenderer( [&](const UNiagaraRendererProperties* Properties) { // Nothing to do if we don't create MIDs for this material
					if (!Properties->NeedsMIDsForMaterials())
					{
						return;
					}

					TArray<UMaterialInterface*> UsedMaterials;
					Properties->GetUsedMaterials(EmitterInst, UsedMaterials);

					uint32 MaterialIndex = 0;
					for (UMaterialInterface*& ExistingMaterial : UsedMaterials)
					{
						if (ExistingMaterial)
						{
							if (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(ExistingMaterial))
							{
								if (EmitterMaterials.FindByPredicate([&](const FMaterialOverride& ExistingOverride) -> bool { return (ExistingOverride.Material == ExistingMaterial) && (ExistingOverride.EmitterRendererProperty == Properties) && (ExistingOverride.MaterialSubIndex == MaterialIndex); }))
								{
									// It's a MID we've previously created and are managing. Recreate it by grabbing the parent.
									// TODO: Are there cases where we don't always have to recreate it? ExistingMaterial = MID->Parent; } else { // If we get here this is an external MID so do not create a new one continue; } } // Create a new MID //UE_LOGF(LogNiagara, Log, "Create Dynamic Material for component %ls", *GetPathName()); ExistingMaterial = UMaterialInstanceDynamic::Create(ExistingMaterial, nullptr); FMaterialOverride Override; Override.Material = ExistingMaterial; Override.EmitterRendererProperty = Properties; Override.MaterialSubIndex = MaterialIndex; NewEmitterMaterials.Add(Override); } ++MaterialIndex; } } )
386 Записывает в EmitterMaterials значение MoveTemp(NewEmitterMaterials)
387 Вызывает OnMaterialsUpdatedDelegate.ExecuteIfBound()
```

<a id="sym-375305"></a>

## FNiagaraSystemInstanceController::UpdateEmitterMaterials::__anond7b7d2330602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 340 · function

```
FNiagaraSystemInstanceController::UpdateEmitterMaterials::__anond7b7d2330602(const UNiagaraRendererProperties* Properties)
```

Лямбда AST · строки 340–382

```
339 Захват лямбды — [&]
342 Если (!Properties->NeedsMIDsForMaterials())
344   Завершает вызов без значения
347 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
348 Вызывает Properties->GetUsedMaterials(EmitterInst, UsedMaterials)
350 Объявляет — uint32 MaterialIndex = 0;
351 Перебор — for (UMaterialInterface*& ExistingMaterial : UsedMaterials)
353   Если (ExistingMaterial)
355     Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(ExistingMaterial))
357       Если (EmitterMaterials.FindByPredicate([&](const FMaterialOverride& ExistingOverride) -> bool { return (ExistingOverride.Material == ExistingMaterial) && (ExistingOverride.EmitterRendererProperty == Properties) && (ExistingOverride.MaterialSubIndex == MaterialIndex); }))
361         Записывает в ExistingMaterial значение MID->Parent
363       Иначе
366         Переходит к следующей итерации — continue;
372     Записывает в ExistingMaterial значение UMaterialInstanceDynamic::Create(ExistingMaterial, nullptr)
373     Объявляет — FMaterialOverride Override;
374     Записывает в Override.Material значение ExistingMaterial
375     Записывает в Override.EmitterRendererProperty значение Properties
376     Записывает в Override.MaterialSubIndex значение MaterialIndex
378     Вызывает NewEmitterMaterials.Add(Override)
380   Операция — ++MaterialIndex
```

<a id="sym-375306"></a>

## FNiagaraSystemInstanceController::UpdateEmitterMaterials::__anond7b7d2330602::__anond7b7d2330702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 357 · function

```
bool FNiagaraSystemInstanceController::UpdateEmitterMaterials::__anond7b7d2330602::__anond7b7d2330702(const FMaterialOverride& ExistingOverride)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [&]
357 Возвращает (ExistingOverride.Material == ExistingMaterial) && (ExistingOverride.EmitterRendererProperty == Properties) && (ExistingOverride.MaterialSubIndex == MaterialIndex)
```

<a id="sym-375307"></a>

## FNiagaraSystemInstanceController::SetVariable_InternalUseOnly_Deferred

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 390 · function

```
void FNiagaraSystemInstanceController::SetVariable_InternalUseOnly_Deferred(const FNiagaraVariableBase & Variable,const FNiagaraVariant & Variant)
```

Передаёт управление SetVariable_Deferred с аргументами Variable, Variant. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает SetVariable_Deferred(Variable, Variant)
```

<a id="sym-375308"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 395 · function

```
void FNiagaraSystemInstanceController::SetVariable(FNiagaraVariableBase Variable,FNiagaraVariant Variant)
```

AST · строки 395–433

```
397 Если (OverrideParameters && Variant.IsValid())
400   Объявляет — bool bIsMaterial = Variable.GetType() == FNiagaraTypeDefinition::GetUMaterialDef();
401   Объявляет — bool bIsStaticMesh = Variable.GetType() == FNiagaraTypeDefinition::GetUStaticMeshDef();
402   Объявляет — bool bUpdateMaterialsIfModified = bIsMaterial || bIsStaticMesh;
403   Объявляет — bool bMarkNeedsTickOnModified = bIsStaticMesh;
404   Объявляет — bool bMarkNeedsRendererRecacheOnModified = bIsStaticMesh;
405   Объявляет — bool bCheckModified = Variant.GetMode() == ENiagaraVariantMode::Object && (bUpdateMaterialsIfModified || bMarkNeedsRendererRecacheOnModified || bMarkNeedsTickOnModified);
407   Объявляет — bool bUObjectModified = false;
408   Если (bCheckModified)
410     Объявляет — UObject* CurrValue = OverrideParameters->GetUObject(Variable);
411     Записывает в bUObjectModified значение CurrValue != Variant.GetUObject()
414   Вызывает OverrideParameters->SetParameter_InternalUseOnly(Variable, Variant, true)
417   Если (bUObjectModified)
419     Если (bUpdateMaterialsIfModified)
421       Записывает в bNeedsUpdateEmitterMaterials значение true
423     Если (bMarkNeedsTickOnModified)
425       Записывает в bNeedsOverrideParametersTicked значение true
427     Если (bMarkNeedsRendererRecacheOnModified)
429       Вызывает OnNeedsRendererRecache()
```

<a id="sym-375309"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 435 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,bool InValue)
```

AST · строки 435–443

```
437 Если (OverrideParameters)
439   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetBoolDef(), InVariableName);
440   Объявляет — const FNiagaraBool BoolValue(InValue);
441   Вызывает OverrideParameters->SetParameterValue(BoolValue, VariableDesc, true)
```

<a id="sym-375310"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 445 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,int32 InValue)
```

AST · строки 445–452

```
447 Если (OverrideParameters)
449   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetIntDef(), InVariableName);
450   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375311"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 454 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,float InValue)
```

AST · строки 454–461

```
456 Если (OverrideParameters)
458   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetFloatDef(), InVariableName);
459   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375312"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 463 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector2f InValue)
```

AST · строки 463–470

```
465 Если (OverrideParameters)
467   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetVec2Def(), InVariableName);
468   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375313"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 472 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector3f InValue)
```

AST · строки 472–479

```
474 Если (OverrideParameters)
476   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetVec3Def(), InVariableName);
477   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375314"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 481 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector InValue)
```

AST · строки 481–487

```
483 Если (OverrideParameters)
485   Вызывает OverrideParameters->SetPositionParameterValue(InValue, InVariableName, true)
```

<a id="sym-375315"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 489 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector4f InValue)
```

AST · строки 489–496

```
491 Если (OverrideParameters)
493   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetVec4Def(), InVariableName);
494   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375316"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 498 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FLinearColor InValue)
```

AST · строки 498–505

```
500 Если (OverrideParameters)
502   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetColorDef(), InVariableName);
503   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375317"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 507 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FQuat4f InValue)
```

AST · строки 507–514

```
509 Если (OverrideParameters)
511   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetQuatDef(), InVariableName);
512   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375318"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 516 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,const FMatrix44f & InValue)
```

AST · строки 516–523

```
518 Если (OverrideParameters)
520   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetMatrix4Def(), InVariableName);
521   Вызывает OverrideParameters->SetParameterValue(InValue, VariableDesc, true)
```

<a id="sym-375319"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 525 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UObject> InValue)
```

AST · строки 525–532

```
527 Если (OverrideParameters)
529   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUObjectDef(), InVariableName);
530   Вызывает OverrideParameters->SetUObject(InValue.Get(), VariableDesc)
```

<a id="sym-375320"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 534 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UMaterialInterface> InValue)
```

AST · строки 534–547

```
536 Если (OverrideParameters)
538   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUMaterialDef(), InVariableName);
539   Объявляет — TObjectPtr<UObject> CurrentValue = OverrideParameters->GetUObject(VariableDesc);
540   Объявляет — UMaterialInterface* NewValue = InValue.Get();
541   Вызывает OverrideParameters->SetUObject(NewValue, VariableDesc)
542   Если (CurrentValue != NewValue)
544     Записывает в bNeedsUpdateEmitterMaterials значение true
```

<a id="sym-375321"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 549 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UStaticMesh> InValue)
```

AST · строки 549–564

```
551 Если (OverrideParameters)
553   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUStaticMeshDef(), InVariableName);
554   Объявляет — TObjectPtr<UObject> CurrentValue = OverrideParameters->GetUObject(VariableDesc);
555   Объявляет — UStaticMesh* NewValue = InValue.Get();
556   Вызывает OverrideParameters->SetUObject(NewValue, VariableDesc)
557   Если (CurrentValue != NewValue)
559     Записывает в bNeedsOverrideParametersTicked значение true
560     Записывает в bNeedsUpdateEmitterMaterials значение true
561     Вызывает OnNeedsRendererRecache()
```

<a id="sym-375322"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 566 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UTexture> Texture)
```

AST · строки 566–573

```
568 Если (OverrideParameters)
570   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUTextureDef(), InVariableName);
571   Вызывает OverrideParameters->SetUObject(Texture.Get(), VariableDesc)
```

<a id="sym-375323"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemInstanceController.cpp, строка 575 · function

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UTextureRenderTarget> TextureRenderTarget)
```

AST · строки 575–582

```
577 Если (OverrideParameters)
579   Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUTextureRenderTargetDef(), InVariableName);
580   Вызывает OverrideParameters->SetUObject(TextureRenderTarget.Get(), VariableDesc)
```

<a id="sym-375324"></a>

## NiagaraMemReportInternal::__anon378d5af50102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 26 · function

```
NiagaraMemReportInternal::__anon378d5af50102(const TArray<FString>& Args, UWorld*)
```

Лямбда AST · строки 26–71

```
25 Захват лямбды — []
27 Объявляет — FNiagaraSystemMemReport::EReportType ReportType = FNiagaraSystemMemReport::EReportType::Basic;
28 Объявляет — FString WildcardFilter;
30 Объявляет — static const FString FilterPrefix("-filter=");
31 Объявляет — static const FString TypePrefix("-type=");
32 Перебор — for (const FString& Arg : Args)
34   Если (Arg.StartsWith(FilterPrefix))
36     Записывает в WildcardFilter значение Arg.Mid(FilterPrefix.Len())
38   Иначе
38     Если (Arg.StartsWith(TypePrefix))
40       Объявляет — FString ValueString = Arg.Mid(TypePrefix.Len());
41       Записывает в ReportType значение FNiagaraSystemMemReport::EReportType(FMath::Clamp(FCString::Atoi(*ValueString), 0, int32(FNiagaraSystemMemReport::EReportType::Max) - 1))
45 Вызывает UE_LOGF(LogNiagara, Log, "============ Niagara MemReport")
46 Цикл — for (TObjectIterator<UNiagaraSystem> SystemIt; SystemIt; ++SystemIt)
48   Объявляет — UNiagaraSystem* NiagaraSystem = *SystemIt;
49   Если (::IsValid(NiagaraSystem) == false)
51     Переходит к следующей итерации — continue;
54   Если (!WildcardFilter.IsEmpty())
56     Объявляет — const FString PathName = NiagaraSystem->GetPathName();
57     Если ( !PathName.MatchesWildcard(WildcardFilter) )
59       Переходит к следующей итерации — continue;
63   Объявляет — FNiagaraSystemMemReport MemReport;
64   Вызывает MemReport.GenerateReport(ReportType, NiagaraSystem)
65   Перебор — for ( const FNiagaraSystemMemReport::FNode& Node : MemReport.GetNodes() )
67     Вызывает UE_LOGF(LogNiagara, Log, "%*ls = %ls %ls (%u, %u)", Node.Depth, TEXT(""), *Node.ObjectClass.ToString(), *Node.ObjectName.ToString(), uint32(Node.ExclusiveSizeBytes), uint32(Node.InclusiveSizeBytes))
69   Вызывает UE_LOGF(LogNiagara, Log, "")
```

<a id="sym-375325"></a>

## NiagaraMemReportInternal::InternalHandleProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 76 · function

```
void NiagaraMemReportInternal::InternalHandleProperty(TSet<UObject * > & EditorOnlyObjects,TSet<UObject * > & RuntimeObjects,const FProperty * Property,const void * Container,bool bIsEditorOnly,int32 ArrayIndex=0)
```

AST · строки 76–106

```
78 Объявляет — UObject* FoundObject = nullptr;
79 Если (const FWeakObjectProperty* WeakObjectProperty = CastField<const FWeakObjectProperty>(Property))
81   Объявляет — const FWeakObjectPtr& Value = WeakObjectProperty->GetPropertyValue_InContainer(Container, ArrayIndex);
82   Записывает в FoundObject значение Value.Get()
84 Иначе
84   Если (const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(Property))
86     Объявляет — const TObjectPtr<UObject>& Value = ObjectProperty->GetPropertyValue_InContainer(Container, ArrayIndex);
87     Записывает в FoundObject значение Value.Get()
89   Иначе
89     Если (const FSoftObjectProperty* SoftObjectProperty = CastField<const FSoftObjectProperty>(Property))
91       Объявляет — const FSoftObjectPtr& Value = SoftObjectProperty->GetPropertyValue_InContainer(Container, ArrayIndex);
92       Записывает в FoundObject значение Value.Get()
95 Если (FoundObject != nullptr)
97   Если (bIsEditorOnly)
99     Вызывает EditorOnlyObjects.Add(FoundObject)
101   Иначе
103     Вызывает RuntimeObjects.Add(FoundObject)
```

<a id="sym-375326"></a>

## NiagaraMemReportInternal::InternalFindSubObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 108 · function

```
void NiagaraMemReportInternal::InternalFindSubObjects(TSet<UObject * > & EditorOnlyObjects,TSet<UObject * > & RuntimeObjects,const UStruct * Struct,const void * Container,bool bIsParentEditorOnly)
```

AST · строки 108–141

```
110 Цикл — for (TFieldIterator<const FProperty> PropertyIt(Struct); PropertyIt; ++PropertyIt)
112   Объявляет — const FProperty* Property = *PropertyIt;
113   Объявляет — const bool bIsEditorOnly = Property->IsEditorOnlyProperty() || bIsParentEditorOnly;
115   Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
117     Если ( StructProperty->Struct )
119       Вызывает InternalFindSubObjects(EditorOnlyObjects, RuntimeObjects, StructProperty->Struct, StructProperty->ContainerPtrToValuePtr<void>(Container, 0), bIsEditorOnly)
122   Иначе
122     Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(Property))
124       Объявляет — const FProperty* ArrayInnerProp = ArrayProperty->Inner;
126       Если (ArrayInnerProp && (CastField<const FWeakObjectProperty>(ArrayInnerProp) || CastField<const FObjectProperty>(ArrayInnerProp) ||CastField<const FSoftObjectProperty>(ArrayInnerProp)))
128         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Container, 0));
129         Цикл — for (int32 i=0; i < ArrayHelper.Num(); ++i)
131           Объявляет — const void* ArrayItemContainer = ArrayHelper.GetRawPtr(i);
132           Вызывает InternalHandleProperty(EditorOnlyObjects, RuntimeObjects, ArrayInnerProp, ArrayItemContainer, bIsEditorOnly)
136     Иначе
138       Вызывает InternalHandleProperty(EditorOnlyObjects, RuntimeObjects, Property, Container, bIsEditorOnly)
```

<a id="sym-375327"></a>

## NiagaraMemReportInternal::RemoveEditorOnlyObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 143 · function

```
void NiagaraMemReportInternal::RemoveEditorOnlyObjects(TArray<UObject * > & SubObjects,UObject * Object)
```

AST · строки 143–156

```
145 Вызывает SubObjects.RemoveAll([](UObject* SubObject) { return SubObject->IsEditorOnly() || (!SubObject->NeedsLoadForClient() && !SubObject->NeedsLoadForServer()); })
146 Если (SubObjects.Num() == 0)
148   Завершает вызов без значения
151 Объявляет — TSet<UObject*> EditorOnlyObjects;
152 Объявляет — TSet<UObject*> RuntimeObjects;
153 Вызывает InternalFindSubObjects(EditorOnlyObjects, RuntimeObjects, Object->GetClass(), Object, false)
155 Вызывает SubObjects.RemoveAll([&EditorOnlyObjects, &RuntimeObjects](UObject* SubObject) { return EditorOnlyObjects.Contains(SubObject) && !RuntimeObjects.Contains(SubObject); })
```

<a id="sym-375328"></a>

## NiagaraMemReportInternal::RemoveEditorOnlyObjects::__anon378d5af50202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 145 · function

```
NiagaraMemReportInternal::RemoveEditorOnlyObjects::__anon378d5af50202(UObject* SubObject)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — []
145 Возвращает SubObject->IsEditorOnly() || (!SubObject->NeedsLoadForClient() && !SubObject->NeedsLoadForServer())
```

<a id="sym-375329"></a>

## NiagaraMemReportInternal::RemoveEditorOnlyObjects::__anon378d5af50302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 155 · function

```
NiagaraMemReportInternal::RemoveEditorOnlyObjects::__anon378d5af50302(UObject* SubObject)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [&EditorOnlyObjects, &RuntimeObjects]
155 Возвращает EditorOnlyObjects.Contains(SubObject) && !RuntimeObjects.Contains(SubObject)
```

<a id="sym-375330"></a>

## FNiagaraSystemMemReport::FNode::FNode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 160 · function

```
FNiagaraSystemMemReport::FNode::FNode(UObject * Object,uint32 InDepth)
```

Границы Ctags · строки 160–176

```
162 Объявляет — FResourceSizeEx ResourceSize(EResourceSizeMode::Exclusive);
163 Вызывает ResourceSize.AddDedicatedSystemMemoryBytes(FArchiveCountMem(Object, true).GetMax())
164 Вызывает Object->GetResourceSizeEx(ResourceSize)
166 Записывает в ObjectName значение Object->GetFName()
167 Записывает в ObjectClass значение Object->GetClass()->GetFName()
168 Записывает в Depth значение InDepth
169 Записывает в ExclusiveSizeBytes значение ResourceSize.GetTotalMemoryBytes()
170 Записывает в InclusiveSizeBytes значение ResourceSize.GetTotalMemoryBytes()
172 Если (UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(Object))
174   Записывает в ObjectName значение FName(*Emitter->GetUniqueEmitterName())
```

<a id="sym-375331"></a>

## FNiagaraSystemMemReport::FNode::FNode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 178 · function

```
FNiagaraSystemMemReport::FNode::FNode(FName CustomName,uint32 InDepth,uint32 ByteSize)
```

Границы Ctags · строки 178–185

```
180 Записывает в ObjectName значение CustomName
181 Записывает в ObjectClass значение NAME_None
182 Записывает в Depth значение InDepth
183 Записывает в ExclusiveSizeBytes значение ByteSize
184 Записывает в InclusiveSizeBytes значение ByteSize
```

<a id="sym-375332"></a>

## FNiagaraSystemMemReport::GenerateReport

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 187 · function

```
void FNiagaraSystemMemReport::GenerateReport(EReportType ReportType,UNiagaraSystem * System)
```

AST · строки 187–192

```
189 Вызывает Nodes.Empty()
190 Записывает в DataInterfaceSizeBytes значение 0
191 Вызывает GatherResourceMemory(ReportType, System, System, 0)
```

<a id="sym-375333"></a>

## FNiagaraSystemMemReport::GatherResourceMemory

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 194 · function

```
uint64 FNiagaraSystemMemReport::GatherResourceMemory(EReportType ReportType,UNiagaraSystem * OwningSystem,UObject * Object,uint32 Depth)
```

AST · строки 194–265

```
196 Объявляет — using namespace NiagaraMemReportInternal;
198 Объявляет — const int32 NodeIndex = Nodes.Emplace(Object, Depth);
200 Если (ReportType == EReportType::Verbose)
202   Если (UNiagaraScript* NiagaraScript = Cast<UNiagaraScript>(Object))
205     Объявляет — const FNiagaraVMExecutableData& VMData = NiagaraScript->GetVMExecutableData();
206     Вызывает Nodes.Emplace(NAME_ByteCode, Depth + 1, VMData.ByteCode.GetLength())
207     Обновляет Nodes[NodeIndex].ExclusiveSizeBytes операцией -= с Nodes.Last().ExclusiveSizeBytes
210     Вызывает Nodes.Emplace(NAME_RapidIterationParameters, Depth + 1, NiagaraScript->RapidIterationParameters.GetResourceSize())
211     Обновляет Nodes[NodeIndex].ExclusiveSizeBytes операцией -= с Nodes.Last().ExclusiveSizeBytes
213     Объявляет — ENiagaraSimTarget SimTarget = ENiagaraSimTarget::CPUSim;
214     Объявляет — FGuid EmitterHandleId;
215     Объявляет — const FVersionedNiagaraEmitter VersionedNiagaraEmitter = NiagaraScript->GetOuterEmitter();
216     Если (const FVersionedNiagaraEmitterData* EmitterData = VersionedNiagaraEmitter.GetEmitterData())
218       Записывает в SimTarget значение EmitterData->SimTarget
219       Объявляет — const FNiagaraEmitterHandle* EmitterHandle = OwningSystem->GetEmitterHandles().FindByPredicate([&EmitterData] (const FNiagaraEmitterHandle& EmitterHandle) { return EmitterHandle.GetEmitterData() == EmitterData; });
221       Записывает в EmitterHandleId значение EmitterHandle != nullptr ? EmitterHandle->GetId() : FGuid()
224     Объявляет — const FNiagaraScriptRuntimeData* ScriptRuntimeData = OwningSystem->GetScriptRuntimeData(EmitterHandleId, NiagaraScript->GetUsage(), NiagaraScript->GetUsageId()).Get();
225     Если (const FNiagaraScriptExecutionParameterStore* ExecParameterStore = ScriptRuntimeData != nullptr ? ScriptRuntimeData->GetExecutionReadyParameterStore() : nullptr)
227       Вызывает Nodes.Emplace(NAME_ScriptExecutionParamStore, Depth + 1, ExecParameterStore->GetResourceSize())
228       Обновляет Nodes[NodeIndex].ExclusiveSizeBytes операцией -= с Nodes.Last().ExclusiveSizeBytes
233 Объявляет — TArray<UObject*> SubObjects;
234 Вызывает GetObjectsWithOuter(Object, SubObjects, EGetObjectsFlags::None)
235 Если (SubObjects.Num() > 0)
237   Ветка препроцессора — #if WITH_EDITORONLY_DATA
238     Вызывает RemoveEditorOnlyObjects(SubObjects, Object)
241   Перебор — for (UObject* SubObject : SubObjects)
243     Обновляет Nodes[NodeIndex].InclusiveSizeBytes операцией += с GatherResourceMemory(ReportType, OwningSystem, SubObject, Depth + 1)
248 Если (Object->IsA<UNiagaraDataInterface>())
250   Обновляет DataInterfaceSizeBytes операцией += с Nodes[NodeIndex].InclusiveSizeBytes
254 Объявляет — const uint64 InclusiveSizeBytes = Nodes[NodeIndex].InclusiveSizeBytes;
255 Если (ReportType == EReportType::Basic)
257   Объявляет — const int32 NumToRemove = Nodes.Num() - NodeIndex;
258   Если (NumToRemove > 0 && !Object->IsA<UNiagaraSystem>() && !Object->IsA<UNiagaraEmitter>())
260     Вызывает Nodes.RemoveAt(NodeIndex, NumToRemove)
264 Возвращает InclusiveSizeBytes
```

<a id="sym-375334"></a>

## FNiagaraSystemMemReport::GatherResourceMemory::__anon378d5af50402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemMemReport.cpp, строка 220 · function

```
FNiagaraSystemMemReport::GatherResourceMemory::__anon378d5af50402(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 220–220

```
219 Захват лямбды — [&EmitterData]
220 Возвращает EmitterHandle.GetEmitterData() == EmitterData
```

<a id="sym-375335"></a>

## FNiagaraSystemRenderData::ExecuteDynamicDataCommands_RenderThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 14 · function

```
void FNiagaraSystemRenderData::ExecuteDynamicDataCommands_RenderThread(const FSetDynamicDataCommandList & Commands)
```

AST · строки 14–20

```
16 Перебор — for (auto& Command : Commands)
18   Вызывает Command.Execute()
```

<a id="sym-375336"></a>

## FNiagaraSystemRenderData::FNiagaraSystemRenderData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 22 · function

```
FNiagaraSystemRenderData::FNiagaraSystemRenderData(const FNiagaraSystemInstanceController & SystemInstanceController,const FNiagaraSystemInstance & SystemInstance,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 22–30

```
24 Объявляет — UNiagaraSystem* System = SystemInstance.GetSystem();
25 Вызывает check(System)
26 Записывает в FeatureLevel значение InFeatureLevel
28 Записывает в RendererDrawOrder значение System->GetRendererDrawOrder()
29 Вызывает RecacheRenderers(SystemInstance, SystemInstanceController)
```

<a id="sym-375337"></a>

## FNiagaraSystemRenderData::~FNiagaraSystemRenderData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 32 · function

```
FNiagaraSystemRenderData::~FNiagaraSystemRenderData()
```

AST · строки 32–38

```
34 Если (EmitterRenderers_RT.Num() > 0)
36   Вызывает Destroy_RenderThread()
```

<a id="sym-375338"></a>

## FNiagaraSystemRenderData::CreateRenderThreadResources

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 40 · function

```
void FNiagaraSystemRenderData::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 40–49

```
42 Перебор — for (auto Renderer : EmitterRenderers_RT)
44   Если (Renderer)
46     Вызывает Renderer->CreateRenderThreadResources(RHICmdList)
```

<a id="sym-375339"></a>

## FNiagaraSystemRenderData::ReleaseRenderThreadResources

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 51 · function

```
void FNiagaraSystemRenderData::ReleaseRenderThreadResources()
```

AST · строки 51–60

```
53 Перебор — for (auto Renderer : EmitterRenderers_RT)
55   Если (Renderer)
57     Вызывает Renderer->ReleaseRenderThreadResources()
```

<a id="sym-375340"></a>

## FNiagaraSystemRenderData::DestroyRenderState_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 62 · function

```
void FNiagaraSystemRenderData::DestroyRenderState_Concurrent()
```

AST · строки 62–75

```
65 Перебор — for (auto Renderer : EmitterRenderers_GT)
67   Если (Renderer)
69     Вызывает Renderer->DestroyRenderState_Concurrent()
74 Вызывает EmitterRenderers_GT.Reset()
```

<a id="sym-375341"></a>

## FNiagaraSystemRenderData::Destroy_RenderThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 77 · function

```
void FNiagaraSystemRenderData::Destroy_RenderThread()
```

AST · строки 77–90

```
80 Перебор — for (auto Renderer : EmitterRenderers_RT)
82   Если (Renderer)
84     Вызывает Renderer->ReleaseRenderThreadResources()
85     Операция — delete Renderer
89 Вызывает EmitterRenderers_RT.Reset()
```

<a id="sym-375342"></a>

## FNiagaraSystemRenderData::GetViewRelevance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 92 · function

```
FPrimitiveViewRelevance FNiagaraSystemRenderData::GetViewRelevance(const FSceneView & View,const FNiagaraSceneProxy & SceneProxy) const
```

AST · строки 92–107

```
94 Объявляет — FPrimitiveViewRelevance Relevance;
95 Если (IsRenderingEnabled_RT())
97   Перебор — for (const FNiagaraRenderer* Renderer : EmitterRenderers_RT)
99     Если (Renderer)
101       Обновляет Relevance операцией |= с Renderer->GetViewRelevance(&View, &SceneProxy)
106 Возвращает Relevance
```

<a id="sym-375343"></a>

## FNiagaraSystemRenderData::GetDynamicDataSize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 109 · function

```
uint32 FNiagaraSystemRenderData::GetDynamicDataSize() const
```

AST · строки 109–133

```
112 Объявляет — const TArray<FNiagaraRenderer*>* LocalEmitterRenderers;
113 Если ( IsInParallelGameThread() || IsInGameThread() )
115   Записывает в LocalEmitterRenderers значение &EmitterRenderers_GT
117 Иначе
119   Вызывает check(IsInParallelRenderingThread())
120   Записывает в LocalEmitterRenderers значение &EmitterRenderers_RT
123 Объявляет — uint32 Size = 0;
124 Перебор — for (const auto Renderer : *LocalEmitterRenderers)
126   Если (Renderer)
128     Обновляет Size операцией += с Renderer->GetDynamicDataSize()
132 Возвращает Size
```

<a id="sym-375344"></a>

## FNiagaraSystemRenderData::GenerateSetDynamicDataCommands

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 135 · function

```
void FNiagaraSystemRenderData::GenerateSetDynamicDataCommands(FSetDynamicDataCommandList & Commands,const FNiagaraSceneProxy & SceneProxy,const FNiagaraSystemInstance * SystemInstance,TConstArrayView<FMaterialOverride> MaterialOverrides)
```

AST · строки 135–236

```
137 Если (!SystemInstance)
139   Перебор — for (auto Renderer : EmitterRenderers_GT)
141     Если (Renderer)
143       Вызывает Commands.Add(FSetDynamicDataCommand(Renderer, nullptr))
147   Завершает вызов без значения
150 Объявляет — FNiagaraCrashReporterScope CRScope(SystemInstance);
151 Объявляет — UNiagaraSystem* System = SystemInstance->GetSystem();
152 Вызывает check(System)
154 Ветка препроцессора — #if STATS
155   Объявляет — TStatId SystemStatID = System ? System->GetStatID(true, true) : TStatId();
156   Объявляет — FScopeCycleCounter SystemStatCounter(SystemStatID);
159 Объявляет — const int32 NumEmitterRenderers = EmitterRenderers_GT.Num();
160 Если (NumEmitterRenderers == 0)
163   Завершает вызов без значения
166 Вызывает Commands.Reserve(NumEmitterRenderers)
168 Объявляет — int32 RendererIndex = 0;
169 Цикл — for (int32 i = 0; i < SystemInstance->GetEmitters().Num(); i++)
171   Объявляет — FNiagaraEmitterInstance* EmitterInst = &SystemInstance->GetEmitters()[i].Get();
172   Ветка препроцессора — #if STATS
173     Объявляет — TStatId EmitterStatID = EmitterInst->GetEmitterStatID(true, true);
174     Объявляет — FScopeCycleCounter EmitterStatCounter(EmitterStatID);
177   Если (!EmitterInst->GetEmitterHandle().GetIsEnabled())
179     Переходит к следующей итерации — continue;
182   Вызывает EmitterInst->ForEachEnabledRenderer( [&](const UNiagaraRendererProperties* Properties) { #if WITH_EDITOR if ( RendererIndex >= NumEmitterRenderers ) { ++RendererIndex; return; } #endif FNiagaraRenderer* Renderer = EmitterRenderers_GT[RendererIndex]; FNiagaraDynamicDataBase* NewData = nullptr; if (Renderer && Properties->GetIsActive()) { bool bRendererEditorEnabled = true; #if WITH_EDITORONLY_DATA bRendererEditorEnabled = EmitterInst->IsDisabledFromIsolation() == false; #endif if (bRendererEditorEnabled && !EmitterInst->IsComplete() && !SystemInstance->IsComplete()) { NewData = Renderer->GenerateDynamicData(&SceneProxy, Properties, EmitterInst); if (NewData) { for (const FMaterialOverride& MaterialOverride : MaterialOverrides) { if (MaterialOverride.EmitterRendererProperty == Properties) { NewData->ApplyMaterialOverride(MaterialOverride.MaterialSubIndex, MaterialOverride.Material); } } } } Commands.Add(FSetDynamicDataCommand(Renderer, NewData)); } ++RendererIndex; } )
225 Ветка препроцессора — #if WITH_EDITOR
226   Если (ensure(RendererIndex == NumEmitterRenderers) == false)
230     Если ( RendererIndex > NumEmitterRenderers )
232       Вызывает Commands.SetNum(NumEmitterRenderers)
```

<a id="sym-375345"></a>

## FNiagaraSystemRenderData::GenerateSetDynamicDataCommands::__anon03bba7d40102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 184 · function

```
FNiagaraSystemRenderData::GenerateSetDynamicDataCommands::__anon03bba7d40102(const UNiagaraRendererProperties* Properties)
```

Лямбда AST · строки 184–221

```
183 Захват лямбды — [&]
185 Ветка препроцессора — #if WITH_EDITOR
186   Если ( RendererIndex >= NumEmitterRenderers )
188     Операция — ++RendererIndex
189     Завершает вызов без значения
192 Объявляет — FNiagaraRenderer* Renderer = EmitterRenderers_GT[RendererIndex];
193 Объявляет — FNiagaraDynamicDataBase* NewData = nullptr;
195 Если (Renderer && Properties->GetIsActive())
197   Объявляет — bool bRendererEditorEnabled = true;
198   Ветка препроцессора — #if WITH_EDITORONLY_DATA
199     Записывает в bRendererEditorEnabled значение EmitterInst->IsDisabledFromIsolation() == false
201   Если (bRendererEditorEnabled && !EmitterInst->IsComplete() && !SystemInstance->IsComplete())
203     Записывает в NewData значение Renderer->GenerateDynamicData(&SceneProxy, Properties, EmitterInst)
205     Если (NewData)
207       Перебор — for (const FMaterialOverride& MaterialOverride : MaterialOverrides)
209         Если (MaterialOverride.EmitterRendererProperty == Properties)
211           Вызывает NewData->ApplyMaterialOverride(MaterialOverride.MaterialSubIndex, MaterialOverride.Material)
217   Вызывает Commands.Add(FSetDynamicDataCommand(Renderer, NewData))
220 Операция — ++RendererIndex
```

<a id="sym-375346"></a>

## FNiagaraSystemRenderData::GetDynamicMeshElements

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 238 · function

```
void FNiagaraSystemRenderData::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector,const FNiagaraSceneProxy & SceneProxy)
```

AST · строки 238–248

```
240 Перебор — for (int32 RendererIdx : RendererDrawOrder)
242   Объявляет — FNiagaraRenderer* Renderer = EmitterRenderers_RT[RendererIdx];
243   Если (Renderer && (Renderer->GetSimTarget() != ENiagaraSimTarget::GPUComputeSim || FNiagaraUtilities::AllowGPUParticles(ViewFamily.GetShaderPlatform())))
245     Вызывает Renderer->GetDynamicMeshElements(Views, ViewFamily, VisibilityMap, Collector, &SceneProxy)
```

<a id="sym-375347"></a>

## FNiagaraSystemRenderData::GetDynamicRayTracingInstances

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 251 · function

```
void FNiagaraSystemRenderData::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector,const FNiagaraSceneProxy & SceneProxy)
```

AST · строки 251–260

```
253 Перебор — for (auto Renderer : EmitterRenderers_RT)
255   Если (Renderer)
257     Вызывает Renderer->GetDynamicRayTracingInstances(Collector, &SceneProxy)
```

<a id="sym-375348"></a>

## FNiagaraSystemRenderData::GatherSimpleLights

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 263 · function

```
void FNiagaraSystemRenderData::GatherSimpleLights(FSimpleLightArray & OutParticleLights) const
```

AST · строки 263–272

```
265 Перебор — for (auto Renderer : EmitterRenderers_RT)
267   Если (Renderer && Renderer->HasLights())
269     Вызывает Renderer->GatherSimpleLights(OutParticleLights)
```

<a id="sym-375349"></a>

## FNiagaraSystemRenderData::RecacheRenderers

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 274 · function

```
void FNiagaraSystemRenderData::RecacheRenderers(const FNiagaraSystemInstance & SystemInstance,const FNiagaraSystemInstanceController & Controller)
```

AST · строки 274–344

```
276 Вызывает DestroyRenderState_Concurrent()
278 Вызывает EmitterRenderers_GT.Reserve(RendererDrawOrder.Num())
280 Записывает в bAnyMotionBlurEnabled значение false
281 Записывает в bAnyHeterogeneousVolumesEnabled значение false
282 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInst : SystemInstance.GetEmitters())
284   Если (!EmitterInst->GetEmitterHandle().GetIsEnabled())
286     Переходит к следующей итерации — continue;
289   Вызывает EmitterInst->ForEachEnabledRenderer( [&](UNiagaraRendererProperties* Properties) { //We can skip creation of the renderer if the current quality level doesn't support it. If the quality level changes all systems are fully reinitialized. FNiagaraRenderer* NewRenderer = nullptr; if (Properties->GetIsActive() && EmitterInst->GetParticleData().IsInitialized() && !EmitterInst->IsDisabled()) { NewRenderer = Properties->CreateEmitterRenderer(FeatureLevel, &EmitterInst.Get(), Controller); if (Properties->MotionVectorSetting != ENiagaraRendererMotionVectorSetting::Disable) { bAnyMotionBlurEnabled = true; } if (Properties->UseHeterogeneousVolumes()) { bAnyHeterogeneousVolumesEnabled = true; } } EmitterRenderers_GT.Add(NewRenderer); } )
312 Ветка препроцессора — #if WITH_EDITOR
315   Если (!ensureMsgf(EmitterRenderers_GT.Num() == 0|| (EmitterRenderers_GT.Num() == RendererDrawOrder.Num()), TEXT("EmitterRenderers Num %d does not match System DrawOrder %d"), EmitterRenderers_GT.Num(), RendererDrawOrder.Num()))
317     Вызывает EmitterRenderers_GT.Empty()
319   Ветка препроцессора — #else
321     Вызывает checkf((EmitterRenderers_GT.Num() == 0) || (EmitterRenderers_GT.Num() == RendererDrawOrder.Num()), TEXT("EmitterRenderers Num %d does not match System DrawOrder %d"), EmitterRenderers_GT.Num(), RendererDrawOrder.Num())
324 Объявляет — UE::Tasks::FTaskEvent TaskEvent{ UE_SOURCE_LOCATION };
326 Вызывает ENQUEUE_RENDER_COMMAND(SignalFence)(UE::RenderCommandPipe::NiagaraDynamicData, [TaskEvent] () mutable { TaskEvent.Trigger(); })
333 Вызывает ENQUEUE_RENDER_COMMAND(NiagaraRecacheRenderers)( [this, EmitterRenderers_Copy=EmitterRenderers_GT, TaskEvent = MoveTemp(TaskEvent)](FRHICommandListBase& RHICmdList) mutable { TaskEvent.Wait(); // Release/destroy the current renderers Destroy_RenderThread(); EmitterRenderers_RT = MoveTemp(EmitterRenderers_Copy); } )
```

<a id="sym-375350"></a>

## FNiagaraSystemRenderData::RecacheRenderers::__anon03bba7d40202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 291 · function

```
FNiagaraSystemRenderData::RecacheRenderers::__anon03bba7d40202(UNiagaraRendererProperties* Properties)
```

Лямбда AST · строки 291–307

```
290 Захват лямбды — [&]
293 Объявляет — FNiagaraRenderer* NewRenderer = nullptr;
294 Если (Properties->GetIsActive() && EmitterInst->GetParticleData().IsInitialized() && !EmitterInst->IsDisabled())
296   Записывает в NewRenderer значение Properties->CreateEmitterRenderer(FeatureLevel, &EmitterInst.Get(), Controller)
297   Если (Properties->MotionVectorSetting != ENiagaraRendererMotionVectorSetting::Disable)
299     Записывает в bAnyMotionBlurEnabled значение true
301   Если (Properties->UseHeterogeneousVolumes())
303     Записывает в bAnyHeterogeneousVolumesEnabled значение true
306 Вызывает EmitterRenderers_GT.Add(NewRenderer)
```

<a id="sym-375351"></a>

## FNiagaraSystemRenderData::RecacheRenderers::__anon03bba7d40302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 327 · function

```
FNiagaraSystemRenderData::RecacheRenderers::__anon03bba7d40302()
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [TaskEvent]
328 Вызывает TaskEvent.Trigger()
```

<a id="sym-375352"></a>

## FNiagaraSystemRenderData::RecacheRenderers::__anon03bba7d40402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 335 · function

```
FNiagaraSystemRenderData::RecacheRenderers::__anon03bba7d40402(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 335–342

```
334 Захват лямбды — [this, EmitterRenderers_Copy=EmitterRenderers_GT, TaskEvent = MoveTemp(TaskEvent)]
336 Вызывает TaskEvent.Wait()
339 Вызывает Destroy_RenderThread()
341 Записывает в EmitterRenderers_RT значение MoveTemp(EmitterRenderers_Copy)
```

<a id="sym-375353"></a>

## FNiagaraSystemRenderData::PostTickRenderers

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 346 · function

```
void FNiagaraSystemRenderData::PostTickRenderers(const FNiagaraSystemInstance & SystemInstance)
```

AST · строки 346–368

```
349 Если (EmitterRenderers_GT.Num() > 0)
351   Объявляет — const UNiagaraSystem* System = SystemInstance.GetSystem();
352   Перебор — for (const FNiagaraRendererExecutionIndex& ExecIdx : System->GetRendererPostTickOrder())
354     Если (EmitterRenderers_GT.IsValidIndex(ExecIdx.SystemRendererIndex))
356       Объявляет — const FNiagaraEmitterInstance& EmitterInst = SystemInstance.GetEmitters()[ExecIdx.EmitterIndex].Get();
357       Если ( !EmitterInst.IsComplete() )
359         Если ( FNiagaraRenderer* EmitterRenderer = EmitterRenderers_GT[ExecIdx.SystemRendererIndex] )
361           Объявляет — const UNiagaraRendererProperties* RendererProperties = EmitterInst.GetRenderer(ExecIdx.EmitterRendererIndex);
362           Вызывает EmitterRenderer->PostSystemTick_GameThread(RendererProperties, &EmitterInst)
```

<a id="sym-375354"></a>

## FNiagaraSystemRenderData::SetRenderingEnabled_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 370 · function

```
void FNiagaraSystemRenderData::SetRenderingEnabled_GT(bool bInEnabled)
```

AST · строки 370–386

```
372 Вызывает check(IsInGameThread())
374 Если (bRenderingEnabled_GT != bInEnabled)
376   Записывает в bRenderingEnabled_GT значение bInEnabled
379   Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraSystemRenderData_SetRenderingEnabled)(UE::RenderCommandPipe::NiagaraDynamicData, [this]() { bRenderingEnabled_RT = bRenderingEnabled_GT; } )
```

<a id="sym-375355"></a>

## FNiagaraSystemRenderData::SetRenderingEnabled_GT::__anon03bba7d40502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 381 · function

```
FNiagaraSystemRenderData::SetRenderingEnabled_GT::__anon03bba7d40502()
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — [this]
382 Записывает в bRenderingEnabled_RT значение bRenderingEnabled_GT
```

<a id="sym-375356"></a>

## FNiagaraSystemRenderData::OnSystemComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemRenderData.cpp, строка 388 · function

```
void FNiagaraSystemRenderData::OnSystemComplete(const FNiagaraSystemInstance & SystemInstance)
```

AST · строки 388–416

```
390 Если (EmitterRenderers_GT.Num() == 0)
392   Завершает вызов без значения
395 Объявляет — const UNiagaraSystem* System = SystemInstance.GetSystem();
396 Объявляет — TConstArrayView<FNiagaraEmitterInstanceRef> EmitterInstances = SystemInstance.GetEmitters();
397 Если (EmitterInstances.Num() == 0)
399   Завершает вызов без значения
402 Перебор — for (const FNiagaraRendererExecutionIndex& ExecIdx : System->GetRendererCompletionOrder())
404   Если (EmitterRenderers_GT.IsValidIndex(ExecIdx.SystemRendererIndex) && ensure(EmitterInstances.IsValidIndex(ExecIdx.EmitterIndex)) )
406     Объявляет — const FNiagaraEmitterInstance& EmitterInstance = EmitterInstances[ExecIdx.EmitterIndex].Get();
407     Если (FNiagaraRenderer* EmitterRenderer = EmitterRenderers_GT[ExecIdx.SystemRendererIndex])
409       Если (const UNiagaraRendererProperties* RendererProperties = EmitterInstance.GetRenderer(ExecIdx.EmitterRendererIndex))
411         Вызывает EmitterRenderer->OnSystemComplete_GameThread(RendererProperties, &EmitterInstance)
```

<a id="sym-375357"></a>

## NiagaraSystemSimulationLocal::DebugKillAllOnSpawn

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 214 · function

```
bool NiagaraSystemSimulationLocal::DebugKillAllOnSpawn(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 214–229

```
216 Если (GDebugKillAllOnSpawn > 0)
218   Если ((FMath::Rand() % 100) < GDebugKillAllOnSpawn)
220     Перебор — for (FNiagaraSystemInstance* SystemInst : Context.Instances)
222       Вызывает SystemInst->SetActualExecutionState(ENiagaraExecutionState::Disabled)
224     Вызывает Context.DataSet.EndSimulate()
225     Возвращает true
228 Возвращает false
```

<a id="sym-375358"></a>

## NiagaraSystemSimulationLocal::DebugKillAllOnUpdate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 231 · function

```
bool NiagaraSystemSimulationLocal::DebugKillAllOnUpdate(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 231–246

```
233 Если (GDebugKillAllOnUpdate > 0)
235   Если ((FMath::Rand() % 100) < GDebugKillAllOnUpdate)
237     Перебор — for (FNiagaraSystemInstance* SystemInst : Context.Instances)
239       Вызывает SystemInst->SetActualExecutionState(ENiagaraExecutionState::Disabled)
241     Вызывает Context.DataSet.EndSimulate()
242     Возвращает true
245 Возвращает false
```

<a id="sym-375359"></a>

## NiagaraSystemSimulationLocal::DebugKillInstanceOnTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 248 · function

```
void NiagaraSystemSimulationLocal::DebugKillInstanceOnTick(FNiagaraSystemInstance * Instance)
```

AST · строки 248–257

```
250 Если (GDebugKillInstanceOnTick > 0)
252   Если ((FMath::Rand() % 100) < GDebugKillInstanceOnTick)
254     Вызывает Instance->Complete(true)
```

<a id="sym-375360"></a>

## NiagaraSystemSimulationLocal::DebugDelayConcurrentTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 259 · function

```
void NiagaraSystemSimulationLocal::DebugDelayConcurrentTask()
```

AST · строки 259–265

```
261 Если (GDebugForceDelayConcurrentTask > 0.0f)
263   Вызывает FPlatformProcess::Sleep(GDebugForceDelayConcurrentTask)
```

<a id="sym-375361"></a>

## NiagaraSystemSimulationLocal::DebugDelayInstancesTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 267 · function

```
void NiagaraSystemSimulationLocal::DebugDelayInstancesTask()
```

AST · строки 267–273

```
269 Если (GDebugForceDelayInstancesTask > 0.0f)
271   Вызывает FPlatformProcess::Sleep(GDebugForceDelayInstancesTask)
```

<a id="sym-375362"></a>

## GetInstancePerfStats

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 280 · function

```
FParticlePerfStats * GetInstancePerfStats(FNiagaraSystemInstance * Inst)
```

Границы Ctags · строки 280–280

```
280 Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(Inst->GetAttachComponent());
280 Возвращает NiagaraComponent ? NiagaraComponent->ParticlePerfStats : nullptr
```

<a id="sym-375363"></a>

## GetInstancePerfStats

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 282 · function

```
FParticlePerfStats * GetInstancePerfStats(FNiagaraSystemInstance * Inst)
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 282–282

```
282 Возвращает nullptr
```

<a id="sym-375364"></a>

## FNiagaraSystemSimulationAllWorkCompleteTask::FNiagaraSystemSimulationAllWorkCompleteTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 290 · function

```
FNiagaraSystemSimulationAllWorkCompleteTask::FNiagaraSystemSimulationAllWorkCompleteTask(FGraphEventArray * & OutEventsToWaitFor)
```

AST · строки 290–293

```
292 Записывает в OutEventsToWaitFor значение &EventsToWaitFor
```

<a id="sym-375365"></a>

## FNiagaraSystemSimulationAllWorkCompleteTask::GetStatId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 295 · function

```
TStatId FNiagaraSystemSimulationAllWorkCompleteTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraSystemSimulationAllWorkCompleteTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 295–295

```
295 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraSystemSimulationAllWorkCompleteTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-375366"></a>

## FNiagaraSystemSimulationAllWorkCompleteTask::GetDesiredThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 296 · function

```
ENamedThreads::Type FNiagaraSystemSimulationAllWorkCompleteTask::GetDesiredThread()
```

AST · строки 296–296

```
296 Возвращает ENamedThreads::GameThread
```

<a id="sym-375367"></a>

## FNiagaraSystemSimulationAllWorkCompleteTask::GetSubsequentsMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 297 · function

```
ESubsequentsMode::Type FNiagaraSystemSimulationAllWorkCompleteTask::GetSubsequentsMode()
```

AST · строки 297–297

```
297 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-375368"></a>

## FNiagaraSystemSimulationAllWorkCompleteTask::DoTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 298 · function

```
void FNiagaraSystemSimulationAllWorkCompleteTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 298–306

```
300 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
301 Перебор — for (FGraphEventRef& Event : EventsToWaitFor)
303   Вызывает MyCompletionGraphEvent->DontCompleteUntil(Event)
305 Вызывает EventsToWaitFor.Empty()
```

<a id="sym-375369"></a>

## FNiagaraSystemSimulationTickConcurrentTask::FNiagaraSystemSimulationTickConcurrentTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 314 · function

```
FNiagaraSystemSimulationTickConcurrentTask::FNiagaraSystemSimulationTickConcurrentTask(FNiagaraSystemSimulationTickContext InContext,FGraphEventRef & CompletionGraphEvent)
```

AST · строки 314–320

```
315 Инициализирует — : Context(InContext)
317 Записывает в TaskThread значение NiagaraSimulationTaskPriority::GetTickGroupPriority(Context.Owner->GetTickGroup(), Context.System->AsyncWorkCanOverlapTickGroups())
318 Записывает в CompletionTask значение TGraphTask<FNiagaraSystemSimulationAllWorkCompleteTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndHold(Context.CompletionEvents)
319 Записывает в CompletionGraphEvent значение CompletionTask->GetCompletionEvent()
```

<a id="sym-375370"></a>

## FNiagaraSystemSimulationTickConcurrentTask::GetStatId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 322 · function

```
TStatId FNiagaraSystemSimulationTickConcurrentTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraSystemSimulationTickConcurrentTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 322–322

```
322 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraSystemSimulationTickConcurrentTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-375371"></a>

## FNiagaraSystemSimulationTickConcurrentTask::GetDesiredThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 323 · function

```
ENamedThreads::Type FNiagaraSystemSimulationTickConcurrentTask::GetDesiredThread()
```

AST · строки 323–323

```
323 Возвращает TaskThread
```

<a id="sym-375372"></a>

## FNiagaraSystemSimulationTickConcurrentTask::GetSubsequentsMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 324 · function

```
ESubsequentsMode::Type FNiagaraSystemSimulationTickConcurrentTask::GetSubsequentsMode()
```

AST · строки 324–324

```
324 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-375373"></a>

## FNiagaraSystemSimulationTickConcurrentTask::DoTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 326 · function

```
void FNiagaraSystemSimulationTickConcurrentTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 326–336

```
328 Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(Context.World, Context.System), TickConcurrent)
329 Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
330   Вызывает NiagaraSystemSimulationLocal::DebugDelayConcurrentTask()
332 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
334 Вызывает Context.Owner->Tick_Concurrent(Context)
335 Вызывает CompletionTask->Unlock()
```

<a id="sym-375374"></a>

## FNiagaraSystemSimulationSpawnConcurrentTask::FNiagaraSystemSimulationSpawnConcurrentTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 347 · function

```
FNiagaraSystemSimulationSpawnConcurrentTask::FNiagaraSystemSimulationSpawnConcurrentTask(FNiagaraSystemSimulationTickContext InContext,FGraphEventRef & CompletionGraphEvent)
```

AST · строки 347–353

```
348 Инициализирует — : Context(InContext)
350 Записывает в TaskThread значение NiagaraSimulationTaskPriority::GetPostActorTickPriority()
351 Записывает в CompletionTask значение TGraphTask<FNiagaraSystemSimulationAllWorkCompleteTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndHold(Context.CompletionEvents)
352 Записывает в CompletionGraphEvent значение CompletionTask->GetCompletionEvent()
```

<a id="sym-375375"></a>

## FNiagaraSystemSimulationSpawnConcurrentTask::GetStatId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 355 · function

```
TStatId FNiagaraSystemSimulationSpawnConcurrentTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraSystemSimulationSpawnConcurrentTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 355–355

```
355 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraSystemSimulationSpawnConcurrentTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-375376"></a>

## FNiagaraSystemSimulationSpawnConcurrentTask::GetDesiredThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 356 · function

```
ENamedThreads::Type FNiagaraSystemSimulationSpawnConcurrentTask::GetDesiredThread()
```

AST · строки 356–356

```
356 Возвращает TaskThread
```

<a id="sym-375377"></a>

## FNiagaraSystemSimulationSpawnConcurrentTask::GetSubsequentsMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 357 · function

```
ESubsequentsMode::Type FNiagaraSystemSimulationSpawnConcurrentTask::GetSubsequentsMode()
```

AST · строки 357–357

```
357 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-375378"></a>

## FNiagaraSystemSimulationSpawnConcurrentTask::DoTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 359 · function

```
void FNiagaraSystemSimulationSpawnConcurrentTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 359–371

```
361 Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(Context.World, Context.System), TickConcurrent)
362 Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
363   Вызывает NiagaraSystemSimulationLocal::DebugDelayConcurrentTask()
365 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
367 Вызывает Context.BeforeInstancesTickGraphEvents.Add(MyCompletionGraphEvent)
368 Вызывает Context.Owner->Spawn_Concurrent(Context)
369 Вызывает Context.BeforeInstancesTickGraphEvents.Empty()
370 Вызывает CompletionTask->Unlock()
```

<a id="sym-375379"></a>

## FNiagaraSystemInstanceTickConcurrentTask::FNiagaraSystemInstanceTickConcurrentTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 382 · function

```
FNiagaraSystemInstanceTickConcurrentTask::FNiagaraSystemInstanceTickConcurrentTask(FNiagaraSystemSimulation * InSystemSimulation,FNiagaraSystemTickBatch & InBatch,UWorld * InWorldContext)
```

AST · строки 382–388

```
383 Инициализирует — : SystemSimulation(InSystemSimulation) , Batch(InBatch) , WorldContext(InWorldContext)
387 Записывает в TaskThread значение NiagaraSimulationTaskPriority::GetTickGroupPriority(SystemSimulation->GetTickGroup(), SystemSimulation->GetSystem()->AsyncWorkCanOverlapTickGroups())
```

<a id="sym-375380"></a>

## FNiagaraSystemInstanceTickConcurrentTask::GetStatId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 390 · function

```
TStatId FNiagaraSystemInstanceTickConcurrentTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraSystemInstanceTickConcurrentTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 390–390

```
390 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraSystemInstanceTickConcurrentTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-375381"></a>

## FNiagaraSystemInstanceTickConcurrentTask::GetDesiredThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 391 · function

```
ENamedThreads::Type FNiagaraSystemInstanceTickConcurrentTask::GetDesiredThread()
```

AST · строки 391–391

```
391 Возвращает TaskThread
```

<a id="sym-375382"></a>

## FNiagaraSystemInstanceTickConcurrentTask::GetSubsequentsMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 392 · function

```
ESubsequentsMode::Type FNiagaraSystemInstanceTickConcurrentTask::GetSubsequentsMode()
```

AST · строки 392–392

```
392 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-375383"></a>

## FNiagaraSystemInstanceTickConcurrentTask::DoTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 394 · function

```
void FNiagaraSystemInstanceTickConcurrentTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 394–440

```
396 Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(WorldContext, SystemSimulation->GetSystem()), TickConcurrent)
397 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
399 Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
400   Вызывает NiagaraSystemSimulationLocal::DebugDelayInstancesTask()
403 Если (SystemSimulation->GetGPUTickHandlingMode() == ENiagaraGPUTickHandlingMode::ConcurrentBatched)
405   Объявляет — TArray<TPair<FNiagaraSystemGpuComputeProxy*, FNiagaraGPUSystemTick>, TInlineAllocator<NiagaraSystemTickBatchSize>> GPUTicks;
406   Вызывает GPUTicks.Reserve(Batch.Num())
407   Перебор — for (FNiagaraSystemInstance* Inst : Batch)
409     Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetInstancePerfStats(Inst)), TickConcurrent)
410     Вызывает Inst->Tick_Concurrent(false)
411     Если (Inst->NeedsGPUTick())
413       Объявляет — auto& Tick = GPUTicks.AddDefaulted_GetRef();
414       Записывает в Tick.Key значение Inst->GetSystemGpuComputeProxy()
415       Вызывает Inst->InitGPUTick(Tick.Value)
419   Если (GPUTicks.Num() > 0)
421     Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraGiveSystemInstanceTickToRT)( [GPUTicks](FRHICommandListImmediate& RHICmdList) mutable { for (auto& GPUTick : GPUTicks) { GPUTick.Key->QueueTick(GPUTick.Value); } } )
432 Иначе
434   Перебор — for (FNiagaraSystemInstance* Inst : Batch)
436     Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetInstancePerfStats(Inst)), TickConcurrent)
437     Вызывает Inst->Tick_Concurrent()
```

<a id="sym-375384"></a>

## FNiagaraSystemInstanceTickConcurrentTask::DoTask::__anon301e6ddf0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 423 · function

```
FNiagaraSystemInstanceTickConcurrentTask::DoTask::__anon301e6ddf0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 423–428

```
422 Захват лямбды — [GPUTicks]
424 Перебор — for (auto& GPUTick : GPUTicks)
426   Вызывает GPUTick.Key->QueueTick(GPUTick.Value)
```

<a id="sym-375385"></a>

## FNiagaraSystemInstanceFinalizeTask::FNiagaraSystemInstanceFinalizeTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 452 · function

```
FNiagaraSystemInstanceFinalizeTask::FNiagaraSystemInstanceFinalizeTask(FNiagaraSystemSimulation * InSystemSimulation,FNiagaraSystemTickBatch & InBatch)
```

AST · строки 452–471

```
453 Инициализирует — : SystemSimulation(InSystemSimulation) , Batch(InBatch) , TickHandlingMode(SystemSimulation->GetGPUTickHandlingMode())
457 Ветка препроцессора — #if DO_CHECK
458   Записывает в DebugCounter значение 0
460 Ветка препроцессора — #if WITH_PARTICLE_PERF_STATS
461   Записывает в SystemPerfStatsContext значение FParticlePerfStatsContext(InSystemSimulation->GetWorld(), InSystemSimulation->GetSystem())
463 Цикл — for ( int32 i=0; i < Batch.Num(); ++i )
465   Объявляет — FNiagaraSystemInstanceFinalizeRef FinalizeRef(&Batch[i]);
466   Ветка препроцессора — #if DO_CHECK
467     Вызывает FinalizeRef.SetDebugCounter(&DebugCounter)
469   Вызывает Batch[i]->SetPendingFinalize(FinalizeRef)
```

<a id="sym-375386"></a>

## FNiagaraSystemInstanceFinalizeTask::GetStatId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 473 · function

```
TStatId FNiagaraSystemInstanceFinalizeTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraSystemInstanceFinalizeTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 473–473

```
473 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraSystemInstanceFinalizeTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-375387"></a>

## FNiagaraSystemInstanceFinalizeTask::GetDesiredThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 474 · function

```
ENamedThreads::Type FNiagaraSystemInstanceFinalizeTask::GetDesiredThread()
```

AST · строки 474–474

```
474 Возвращает ENamedThreads::GameThread
```

<a id="sym-375388"></a>

## FNiagaraSystemInstanceFinalizeTask::GetSubsequentsMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 475 · function

```
ESubsequentsMode::Type FNiagaraSystemInstanceFinalizeTask::GetSubsequentsMode()
```

AST · строки 475–475

```
475 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-375389"></a>

## FNiagaraSystemInstanceFinalizeTask::DoTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 477 · function

```
void FNiagaraSystemInstanceFinalizeTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 477–535

```
479 Ветка препроцессора — #if WITH_PARTICLE_PERF_STATS
480   Вызывает PARTICLE_PERF_STAT_CYCLES_GT(SystemPerfStatsContext, Finalize)
482 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
483 Вызывает check(CurrentThread == ENamedThreads::GameThread)
485 Если ( TickHandlingMode == ENiagaraGPUTickHandlingMode::GameThreadBatched )
487   Объявляет — TArray<TPair<FNiagaraSystemGpuComputeProxy*, FNiagaraGPUSystemTick>, TInlineAllocator<NiagaraSystemTickBatchSize>> GPUTicks;
488   Вызывает GPUTicks.Reserve(Batch.Num())
489   Перебор — for (FNiagaraSystemInstance* Instance : Batch)
491     Если (Instance == nullptr )
493       Переходит к следующей итерации — continue;
496     Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetInstancePerfStats(Instance)), Finalize)
497     Вызывает Instance->FinalizeTick_GameThread(false)
498     Если (Instance->NeedsGPUTick())
500       Объявляет — auto& Tick = GPUTicks.AddDefaulted_GetRef();
501       Записывает в Tick.Key значение Instance->GetSystemGpuComputeProxy()
502       Вызывает Instance->InitGPUTick(Tick.Value)
506   Если (GPUTicks.Num() > 0)
508     Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraGiveSystemInstanceTickToRT)( [GPUTicks](FRHICommandListImmediate& RHICmdList) mutable { for(auto& GPUTick : GPUTicks) { GPUTick.Key->QueueTick(GPUTick.Value); } } )
519 Иначе
521   Перебор — for (FNiagaraSystemInstance* Instance : Batch)
523     Если (Instance == nullptr)
525       Переходит к следующей итерации — continue;
528     Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetInstancePerfStats(Instance)), Finalize)
529     Вызывает Instance->FinalizeTick_GameThread()
532 Ветка препроцессора — #if DO_CHECK
533   Вызывает ensureMsgf(DebugCounter.load() == 0, TEXT("Finalize batch is complete but counter is %d when it should be zero"), DebugCounter.load())
```

<a id="sym-375390"></a>

## FNiagaraSystemInstanceFinalizeTask::DoTask::__anon301e6ddf0202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 510 · function

```
FNiagaraSystemInstanceFinalizeTask::DoTask::__anon301e6ddf0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 510–515

```
509 Захват лямбды — [GPUTicks]
511 Перебор — for(auto& GPUTick : GPUTicks)
513   Вызывает GPUTick.Key->QueueTick(GPUTick.Value)
```

<a id="sym-375391"></a>

## FNiagaraSystemSimulationTickContext::FNiagaraSystemSimulationTickContext

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 550 · function

```
FNiagaraSystemSimulationTickContext::FNiagaraSystemSimulationTickContext(class FNiagaraSystemSimulation * InOwner,TArray<FNiagaraSystemInstance * > & InInstances,FNiagaraDataSet & InDataSet,float InDeltaSeconds,int32 InSpawnNum,bool bAllowAsync)
```

AST · строки 550–571

```
551 Инициализирует — : Owner(InOwner) , System(InOwner->GetSystem()) , World(InOwner->GetWorld()) , Instances(InInstances) , DataSet(InDataSet) , DeltaSeconds(InDeltaSeconds) , SpawnNum(InSpawnNum)
559 Объявляет — static const auto EffectsQualityCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("sg.EffectsQuality"));
560 Вызывает check(EffectsQualityCVar != nullptr)
561 Записывает в EffectsQuality значение EffectsQualityCVar->GetInt()
563 Записывает в bRunningAsync значение bAllowAsync && GNiagaraSystemSimulationAllowASync && FApp::ShouldUseThreadingForPerformance()
565 Ветка препроцессора — #if NIAGARA_SYSTEM_CAPTURE
566   Если ( Owner->GetIsSolo() && Instances.Num() == 1 )
568     Обновляет bRunningAsync операцией &= с Instances[0]->ShouldCaptureThisFrame() == false
```

<a id="sym-375392"></a>

## FNiagaraSystemSimulation::FNiagaraSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 575 · function

```
FNiagaraSystemSimulation::FNiagaraSystemSimulation()
```

AST · строки 575–585

```
576 Инициализирует — : EffectType(nullptr) , SystemTickGroup(TG_MAX) , World(nullptr) , bCanExecute(false) , bBindingsInitialized(false) , bInSpawnPhase(false) , bIsSolo(false)
583 Пустое тело функции.
```

<a id="sym-375393"></a>

## FNiagaraSystemSimulation::~FNiagaraSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 587 · function

```
FNiagaraSystemSimulation::~FNiagaraSystemSimulation()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает Destroy()
```

<a id="sym-375394"></a>

## FNiagaraSystemSimulation::Init

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 592 · function

```
bool FNiagaraSystemSimulation::Init(UNiagaraSystem * InSystem,UWorld * InWorld,bool bInIsSolo,ETickingGroup InTickGroup,const FNiagaraParameterCollectionResolver & ParameterCollectionResolver)
```

AST · строки 592–675

```
594 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_Init)
595 Записывает в System значение InSystem
597 Записывает в EffectType значение InSystem->GetEffectType()
598 Записывает в SystemTickGroup значение InTickGroup
600 Записывает в World значение InWorld
602 Записывает в bIsSolo значение bInIsSolo
604 Записывает в bBindingsInitialized значение false
605 Записывает в bInSpawnPhase значение false
607 Объявляет — FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(InWorld);
608 Вызывает check(WorldMan)
610 Записывает в DispatchInterface значение FNiagaraGpuComputeDispatchInterface::Get(World)
612 Записывает в bCanExecute значение System->GetSystemSpawnScript()->GetVMExecutableData().IsValid() && System->GetSystemUpdateScript()->GetVMExecutableData().IsValid()
615 Объявляет — const FNiagaraSystemStateData& SystemState = System->GetSystemStateData();
616 Записывает в bRunSpawnScript значение SystemState.bRunSpawnScript
617 Записывает в bRunUpdateScript значение SystemState.bRunUpdateScript
620 Записывает в MaxDeltaTime значение System->GetMaxDeltaTime()
622 Если (bCanExecute)
627   Объявляет — const FNiagaraSystemCompiledData& SystemCompiledData = System->GetSystemCompiledData();
629   Вызывает MainDataSet.Init(&SystemCompiledData.DataSetCompiledData)
632   Вызывает SpawningDataSet.Init(&SystemCompiledData.DataSetCompiledData)
635   Вызывает PausedDataSet.Init(&SystemCompiledData.DataSetCompiledData)
637   Вызывает SpawnInstanceParameterDataSet.Init(&SystemCompiledData.SpawnInstanceParamsDataSetCompiledData)
639   Вызывает UpdateInstanceParameterDataSet.Init(&SystemCompiledData.UpdateInstanceParamsDataSetCompiledData)
642   Объявляет — UNiagaraScript* SpawnScript = System->GetSystemSpawnScript();
643   Объявляет — UNiagaraScript* UpdateScript = System->GetSystemUpdateScript();
647   Записывает в SpawnExecContext значение MakeUnique<FNiagaraSystemScriptExecutionContext>(ENiagaraSystemSimulationScript::Spawn)
648   Записывает в UpdateExecContext значение MakeUnique<FNiagaraSystemScriptExecutionContext>(ENiagaraSystemSimulationScript::Update)
649   Обновляет bCanExecute операцией &= с SpawnExecContext->Init(nullptr, SpawnScript, System->GetScriptRuntimeData(nullptr, *SpawnScript))
650   Обновляет bCanExecute операцией &= с UpdateExecContext->Init(nullptr, UpdateScript, System->GetScriptRuntimeData(nullptr, *UpdateScript))
656   Вызывает ParameterCollectionResolver.BindCollections(SpawnScript, SpawnExecContext->Parameters)
657   Вызывает ParameterCollectionResolver.BindCollections(UpdateScript, UpdateExecContext->Parameters)
658   Вызывает SpawnScript->RapidIterationParameters.Bind(&SpawnExecContext->Parameters)
659   Вызывает UpdateScript->RapidIterationParameters.Bind(&UpdateExecContext->Parameters)
665   Вызывает SpawnNumSystemInstancesParam.Init(SpawnExecContext->Parameters, SYS_PARAM_ENGINE_NUM_SYSTEM_INSTANCES)
666   Вызывает UpdateNumSystemInstancesParam.Init(UpdateExecContext->Parameters, SYS_PARAM_ENGINE_NUM_SYSTEM_INSTANCES)
667   Вызывает SpawnGlobalSpawnCountScaleParam.Init(SpawnExecContext->Parameters, SYS_PARAM_ENGINE_GLOBAL_SPAWN_COUNT_SCALE)
668   Вызывает UpdateGlobalSpawnCountScaleParam.Init(UpdateExecContext->Parameters, SYS_PARAM_ENGINE_GLOBAL_SPAWN_COUNT_SCALE)
669   Вызывает SpawnGlobalSystemCountScaleParam.Init(SpawnExecContext->Parameters, SYS_PARAM_ENGINE_GLOBAL_SYSTEM_COUNT_SCALE)
670   Вызывает UpdateGlobalSystemCountScaleParam.Init(UpdateExecContext->Parameters, SYS_PARAM_ENGINE_GLOBAL_SYSTEM_COUNT_SCALE)
674 Возвращает true
```

<a id="sym-375395"></a>

## FNiagaraSystemSimulation::Destroy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 677 · function

```
void FNiagaraSystemSimulation::Destroy()
```

AST · строки 677–711

```
679 Вызывает check(IsInGameThread())
680 Вызывает WaitForInstancesTickComplete()
682 Объявляет — auto DeactivateInstances = [](TArray<FNiagaraSystemInstance*>& Instances) { while (Instances.Num() > 0) { FNiagaraSystemInstance* Instance = Instances.Last(); Instance->Deactivate(true); check(Instance->SystemInstanceState == ENiagaraSystemInstanceState::None); } };
693 Вызывает DeactivateInstances(GetSystemInstances(ENiagaraSystemInstanceState::Running))
694 Вызывает DeactivateInstances(GetSystemInstances(ENiagaraSystemInstanceState::Paused))
695 Вызывает DeactivateInstances(GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawn))
696 Вызывает DeactivateInstances(GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawnPaused))
698 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Spawning).Num() == 0)
701 Если (SpawnExecContext)
703   Вызывает SpawnExecContext->Parameters.UnbindFromSourceStores()
705 Если (UpdateExecContext)
707   Вызывает UpdateExecContext->Parameters.UnbindFromSourceStores()
710 Записывает в World значение nullptr
```

<a id="sym-375396"></a>

## FNiagaraSystemSimulation::Destroy::__anon301e6ddf0302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 684 · function

```
FNiagaraSystemSimulation::Destroy::__anon301e6ddf0302(TArray<FNiagaraSystemInstance*>& Instances)
```

Лямбда AST · строки 684–691

```
683 Захват лямбды — []
685 Цикл с условием — while (Instances.Num() > 0)
687   Объявляет — FNiagaraSystemInstance* Instance = Instances.Last();
688   Вызывает Instance->Deactivate(true)
689   Вызывает check(Instance->SystemInstanceState == ENiagaraSystemInstanceState::None)
```

<a id="sym-375397"></a>

## FNiagaraSystemSimulation::TransferInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 713 · function

```
void FNiagaraSystemSimulation::TransferInstance(FNiagaraSystemInstance * Instance)
```

AST · строки 713–783

```
715 Вызывает check(Instance)
716 Вызывает check(Instance->SystemSimulation.Get() != this)
719 Объявляет — TSharedPtr<class FNiagaraSystemSimulation, ESPMode::ThreadSafe> SourceSimulation = Instance->SystemSimulation;
720 Вызывает WaitForInstancesTickComplete()
721 Вызывает SourceSimulation->WaitForInstancesTickComplete()
723 Выбор ветви — switch ( Instance->SystemInstanceState)
726   Ветка ENiagaraSystemInstanceState::None
727     Если (Instance->SystemSimulation.IsValid())
729       Записывает в Instance->SystemSimulation значение this->AsShared()
731     Выходит из ближайшего цикла или switch — break;
733   Ветка ENiagaraSystemInstanceState::PendingSpawn
734     Вызывает SourceSimulation->RemoveFromInstanceList(Instance)
735     Записывает в Instance->SystemSimulation значение this->AsShared()
736     Вызывает AddToInstanceList(Instance, ENiagaraSystemInstanceState::PendingSpawn)
737     Выходит из ближайшего цикла или switch — break;
739   Ветка ENiagaraSystemInstanceState::PendingSpawnPaused
740     Вызывает SourceSimulation->RemoveFromInstanceList(Instance)
741     Записывает в Instance->SystemSimulation значение this->AsShared()
742     Вызывает AddToInstanceList(Instance, ENiagaraSystemInstanceState::PendingSpawnPaused)
743     Выходит из ближайшего цикла или switch — break;
746   Ветка ENiagaraSystemInstanceState::Spawning
747     Вызывает UE_LOGF(LogNiagara, Fatal, "Attempting to transfer an instance that is in the spawning state")
748     Выходит из ближайшего цикла или switch — break;
750   Ветка ENiagaraSystemInstanceState::Running
752     Объявляет — const int32 NewDataSetIndex = MainDataSet.GetCurrentDataChecked().TransferInstance(SourceSimulation->MainDataSet.GetCurrentDataChecked(), Instance->SystemInstanceIndex);
754     Вызывает SourceSimulation->RemoveFromInstanceList(Instance)
755     Записывает в Instance->SystemSimulation значение this->AsShared()
756     Вызывает AddToInstanceList(Instance, ENiagaraSystemInstanceState::Running)
758     Вызывает check(Instance->SystemInstanceIndex == NewDataSetIndex)
759     Выходит из ближайшего цикла или switch — break;
763   Ветка ENiagaraSystemInstanceState::Paused
765     Объявляет — const int32 NewDataSetIndex = PausedDataSet.GetCurrentDataChecked().TransferInstance(SourceSimulation->PausedDataSet.GetCurrentDataChecked(), Instance->SystemInstanceIndex);
767     Вызывает SourceSimulation->RemoveFromInstanceList(Instance)
768     Записывает в Instance->SystemSimulation значение this->AsShared()
769     Вызывает AddToInstanceList(Instance, ENiagaraSystemInstanceState::Paused)
771     Вызывает check(Instance->SystemInstanceIndex == NewDataSetIndex)
772     Выходит из ближайшего цикла или switch — break;
775   Ветка default
776     Вызывает checkNoEntry()
779 Если (!bBindingsInitialized)
781   Вызывает InitParameterDataSetBindings(Instance)
```

<a id="sym-375398"></a>

## FNiagaraSystemSimulation::DumpInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 785 · function

```
void FNiagaraSystemSimulation::DumpInstance(const FNiagaraSystemInstance * Inst) const
```

AST · строки 785–798

```
787 Вызывает ensure(!Inst->HasPendingFinalize())
789 Вызывает UE_LOGF(LogNiagara, Log, "==  %ls (%d) ========", *Inst->GetSystem()->GetFullName(), Inst->SystemInstanceIndex)
790 Вызывает UE_LOGF(LogNiagara, Log, ".................Spawn.................")
791 Вызывает SpawnExecContext->Parameters.DumpParameters(false)
792 Вызывает SpawnInstanceParameterDataSet.Dump(Inst->SystemInstanceIndex, 1, TEXT("Spawn Instance Parameters"))
793 Вызывает UE_LOGF(LogNiagara, Log, ".................Update.................")
794 Вызывает UpdateExecContext->Parameters.DumpParameters(false)
795 Вызывает UpdateInstanceParameterDataSet.Dump(Inst->SystemInstanceIndex, 1, TEXT("Update Instance Parameters"))
796 Вызывает UE_LOGF(LogNiagara, Log, "................. System Instance .................")
797 Вызывает MainDataSet.Dump(Inst->SystemInstanceIndex, 1, TEXT("System Data"))
```

<a id="sym-375399"></a>

## FNiagaraSystemSimulation::DumpTickInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 800 · function

```
void FNiagaraSystemSimulation::DumpTickInfo(FOutputDevice & Ar)
```

AST · строки 800–825

```
802 Вызывает check(IsInGameThread())
804 Объявляет — UEnum* InstanceStateEnum = StaticEnum<ENiagaraSystemInstanceState>();
805 Вызывает check(InstanceStateEnum)
807 Цикл — for ( int i=0; i < int(ENiagaraSystemInstanceState::Num); ++i )
810   Если ( i == int(ENiagaraSystemInstanceState::None) )
812     Переходит к следующей итерации — continue;
815   Объявляет — TArray<FNiagaraSystemInstance*> Instances = GetSystemInstances(ENiagaraSystemInstanceState(i));
816   Если (Instances.Num() > 0)
818     Вызывает Ar.Logf(TEXT("\t\tInstances State(%s) Count(%d)"), *InstanceStateEnum->GetNameByIndex(i).ToString(), Instances.Num())
819     Перебор — for (FNiagaraSystemInstance* Instance : Instances)
821       Вызывает Instance->DumpTickInfo(Ar)
```

<a id="sym-375400"></a>

## FNiagaraSystemSimulation::AddTickGroupPromotion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 827 · function

```
void FNiagaraSystemSimulation::AddTickGroupPromotion(FNiagaraSystemInstance * Instance)
```

AST · строки 827–839

```
829 Вызывает check(IsInGameThread())
830 Вызывает check(!PendingTickGroupPromotions.Contains(Instance))
831 Вызывает PendingTickGroupPromotions.Add(Instance)
833 Вызывает check(bIsSolo == false)
835 Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
837   Вызывает WorldManager->MarkSimulationForPostActorWork(this)
```

<a id="sym-375401"></a>

## FNiagaraSystemSimulation::RemoveFromInstanceList

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 841 · function

```
void FNiagaraSystemSimulation::RemoveFromInstanceList(FNiagaraSystemInstance * Instance)
```

AST · строки 841–858

```
843 Объявляет — const int32 InstanceIndex = Instance->SystemInstanceIndex;
844 Объявляет — const int32 InstanceState = int32(Instance->SystemInstanceState);
846 Объявляет — TArray<FNiagaraSystemInstance*>& SystemInstances = GetSystemInstances(Instance->SystemInstanceState);
848 Вызывает check(SystemInstances.IsValidIndex(InstanceIndex))
849 Вызывает check(SystemInstances[InstanceIndex] == Instance)
851 Вызывает SystemInstances.RemoveAtSwap(InstanceIndex)
852 Если (SystemInstances.IsValidIndex(InstanceIndex))
854   Записывает в SystemInstances[InstanceIndex]->SystemInstanceIndex значение InstanceIndex
856 Записывает в Instance->SystemInstanceIndex значение INDEX_NONE
857 Записывает в Instance->SystemInstanceState значение ENiagaraSystemInstanceState::None
```

<a id="sym-375402"></a>

## FNiagaraSystemSimulation::AddToInstanceList

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 860 · function

```
void FNiagaraSystemSimulation::AddToInstanceList(FNiagaraSystemInstance * Instance,ENiagaraSystemInstanceState InstanceState)
```

AST · строки 860–867

```
862 Вызывает check(InstanceState != ENiagaraSystemInstanceState::None)
863 Вызывает check(Instance->SystemInstanceIndex == INDEX_NONE)
864 Вызывает check(Instance->SystemInstanceState == ENiagaraSystemInstanceState::None)
865 Записывает в Instance->SystemInstanceState значение InstanceState
866 Записывает в Instance->SystemInstanceIndex значение GetSystemInstances(InstanceState).Add(Instance)
```

<a id="sym-375403"></a>

## FNiagaraSystemSimulation::SetInstanceState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 869 · function

```
void FNiagaraSystemSimulation::SetInstanceState(FNiagaraSystemInstance * Instance,ENiagaraSystemInstanceState NewState)
```

AST · строки 869–978

```
871 Вызывает check(Instance != nullptr)
873 Выбор ветви — switch ( Instance->SystemInstanceState )
876   Ветка ENiagaraSystemInstanceState::None
878     Вызывает check(NewState == ENiagaraSystemInstanceState::PendingSpawn)
879     Вызывает AddToInstanceList(Instance, NewState)
880     Выходит из ближайшего цикла или switch — break;
884   Ветка ENiagaraSystemInstanceState::PendingSpawn
886     Вызывает check((NewState == ENiagaraSystemInstanceState::None) || (NewState == ENiagaraSystemInstanceState::PendingSpawnPaused) || (NewState == ENiagaraSystemInstanceState::Spawning) || (NewState == ENiagaraSystemInstanceState::Running))
888     Вызывает RemoveFromInstanceList(Instance)
889     Если (NewState != ENiagaraSystemInstanceState::None)
891       Вызывает AddToInstanceList(Instance, NewState)
893     Выходит из ближайшего цикла или switch — break;
897   Ветка ENiagaraSystemInstanceState::PendingSpawnPaused
899     Вызывает check((NewState == ENiagaraSystemInstanceState::None) || (NewState == ENiagaraSystemInstanceState::PendingSpawn))
901     Вызывает RemoveFromInstanceList(Instance)
902     Если (NewState != ENiagaraSystemInstanceState::None)
904       Вызывает AddToInstanceList(Instance, NewState)
906     Выходит из ближайшего цикла или switch — break;
910   Ветка ENiagaraSystemInstanceState::Spawning
912     Вызывает check((NewState == ENiagaraSystemInstanceState::None) || (NewState == ENiagaraSystemInstanceState::Running))
914     Объявляет — const int32 CurrDataSetIndex = Instance->SystemInstanceIndex;
915     Вызывает RemoveFromInstanceList(Instance)
916     Если (NewState == ENiagaraSystemInstanceState::None)
918       Вызывает SpawningDataSet.GetCurrentDataChecked().KillInstance(CurrDataSetIndex)
920     Иначе
922       Объявляет — const int32 NewDataSetIndex = MainDataSet.GetCurrentDataChecked().TransferInstance(SpawningDataSet.GetCurrentDataChecked(), CurrDataSetIndex);
923       Вызывает AddToInstanceList(Instance, NewState)
924       Вызывает check(Instance->SystemInstanceIndex == NewDataSetIndex)
926     Выходит из ближайшего цикла или switch — break;
930   Ветка ENiagaraSystemInstanceState::Running
932     Вызывает check((NewState == ENiagaraSystemInstanceState::None) || (NewState == ENiagaraSystemInstanceState::Paused))
934     Объявляет — const int32 CurrDataSetIndex = Instance->SystemInstanceIndex;
935     Вызывает RemoveFromInstanceList(Instance)
936     Если (NewState == ENiagaraSystemInstanceState::None)
938       Вызывает MainDataSet.GetCurrentDataChecked().KillInstance(CurrDataSetIndex)
940     Иначе
942       Объявляет — const int32 NewDataSetIndex = PausedDataSet.GetCurrentDataChecked().TransferInstance(MainDataSet.GetCurrentDataChecked(), CurrDataSetIndex);
943       Вызывает AddToInstanceList(Instance, NewState)
944       Вызывает check(Instance->SystemInstanceIndex == NewDataSetIndex)
946     Выходит из ближайшего цикла или switch — break;
950   Ветка ENiagaraSystemInstanceState::Paused
952     Вызывает check((NewState == ENiagaraSystemInstanceState::None) || (NewState == ENiagaraSystemInstanceState::Running))
954     Объявляет — const int32 CurrDataSetIndex = Instance->SystemInstanceIndex;
955     Вызывает RemoveFromInstanceList(Instance)
956     Если (NewState == ENiagaraSystemInstanceState::None)
958       Вызывает PausedDataSet.GetCurrentDataChecked().KillInstance(CurrDataSetIndex)
960     Иначе
962       Объявляет — const int32 NewDataSetIndex = MainDataSet.GetCurrentDataChecked().TransferInstance(PausedDataSet.GetCurrentDataChecked(), CurrDataSetIndex);
963       Вызывает AddToInstanceList(Instance, NewState)
964       Вызывает check(Instance->SystemInstanceIndex == NewDataSetIndex)
966     Выходит из ближайшего цикла или switch — break;
971 Если ((NewState == ENiagaraSystemInstanceState::PendingSpawn) && !bIsSolo)
973   Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
975     Вызывает WorldManager->MarkSimulationForPostActorWork(this)
```

<a id="sym-375404"></a>

## FNiagaraSystemSimulation::AddSystemToTickBatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 980 · function

```
void FNiagaraSystemSimulation::AddSystemToTickBatch(FNiagaraSystemSimulationTickContext & Context,FNiagaraSystemInstance * Instance,bool bIsLastInstance)
```

AST · строки 980–987

```
982 Вызывает Context.TickBatch.Add(Instance)
983 Если (bIsLastInstance || Context.TickBatch.Num() >= GNiagaraSystemSimulationTickBatchSize)
985   Вызывает FlushTickBatch(Context, bIsLastInstance)
```

<a id="sym-375405"></a>

## FNiagaraSystemSimulation::FlushTickBatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 989 · function

```
void FNiagaraSystemSimulation::FlushTickBatch(FNiagaraSystemSimulationTickContext & Context,bool bIsLastInstance)
```

AST · строки 989–1048

```
991 Если (Context.TickBatch.Num() == 0)
993   Завершает вызов без значения
997 Если ( Context.IsRunningAsync() )
1003   Объявляет — const bool bExecuteInstanceTickImmediate = (bRunUpdateScript == false) || ((GNiagaraSystemSimulationTickBatchMode == 1) && bIsLastInstance) || (GNiagaraSystemSimulationTickBatchMode == 2);
1008   Объявляет — FGraphEventArray FinalizePrereqArray;
1009   Если (bExecuteInstanceTickImmediate)
1011     Перебор — for (FNiagaraSystemInstance* Inst : Context.TickBatch)
1013       Вызывает Inst->Tick_Concurrent()
1016   Иначе
1019     Объявляет — FGraphEventRef InstanceAsyncGraphEvent = TGraphTask<FNiagaraSystemInstanceTickConcurrentTask>::CreateTask(&Context.BeforeInstancesTickGraphEvents).ConstructAndDispatchWhenReady(this, Context.TickBatch, Context.World);
1021     Перебор — for (FNiagaraSystemInstance* Inst : Context.TickBatch)
1023       Записывает в Inst->ConcurrentTickBatchGraphEvent значение InstanceAsyncGraphEvent
1025     Вызывает FinalizePrereqArray.Add(InstanceAsyncGraphEvent)
1028     Вызывает FPlatformMisc::MemoryBarrier()
1032   Вызывает FinalizePrereqArray.Add(Context.TickBatch[0]->ConcurrentTickGraphEvent)
1033   Объявляет — FGraphEventRef FinalizeTask = TGraphTask<FNiagaraSystemInstanceFinalizeTask>::CreateTask(&FinalizePrereqArray).ConstructAndDispatchWhenReady(this, Context.TickBatch);
1035   Вызывает check(Context.CompletionEvents != nullptr)
1036   Вызывает Context.CompletionEvents->Add(FinalizeTask)
1039 Иначе
1041   Перебор — for (FNiagaraSystemInstance* Inst : Context.TickBatch)
1043     Вызывает Inst->Tick_Concurrent()
1047 Вызывает Context.TickBatch.Reset()
```

<a id="sym-375406"></a>

## FNiagaraSystemSimulation::Tick_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1051 · function

```
void FNiagaraSystemSimulation::Tick_GameThread(float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1051–1093

```
1053 Если (System->HasFixedTickDelta())
1055   Объявляет — float FixedDelta = System->GetFixedTickDeltaTime();
1056   Объявляет — float Budget = FixedDelta > 0 ? FMath::Fmod(FixedDeltaTickAge, FixedDelta) + DeltaSeconds : 0;
1057   Объявляет — int32 Ticks = FixedDelta > 0 ? FMath::Min(FMath::FloorToInt(Budget / FixedDelta), GNiagaraSystemSimulationMaxTickSubsteps) : 0;
1059   Записывает в TickInfo.UsesFixedTick значение true
1060   Записывает в TickInfo.EngineTick значение DeltaSeconds
1061   Записывает в TickInfo.SystemTick значение FixedDelta
1062   Записывает в TickInfo.TickCount значение Ticks
1063   Записывает в TickInfo.TickNumber значение -1
1064   Записывает в TickInfo.TimeStepFraction значение 0
1066   Цикл — for (int i = 0; i < Ticks; i++)
1068     Записывает в TickInfo.TickNumber значение i
1074     Записывает в TickInfo.TimeStepFraction значение 1.0f * (i + 1) / Ticks
1077     Вызывает Tick_GameThread_Internal(FixedDelta, Ticks == 1 ? MyCompletionGraphEvent : nullptr)
1078     Обновляет Budget операцией -= с FixedDelta
1080   Обновляет FixedDeltaTickAge операцией += с DeltaSeconds
1082 Иначе
1084   Записывает в TickInfo.UsesFixedTick значение false
1085   Записывает в TickInfo.EngineTick значение DeltaSeconds
1086   Записывает в TickInfo.SystemTick значение DeltaSeconds
1087   Записывает в TickInfo.TickCount значение 1
1088   Записывает в TickInfo.TickNumber значение 0
1089   Записывает в TickInfo.TimeStepFraction значение 1
1091   Вызывает Tick_GameThread_Internal(DeltaSeconds, MyCompletionGraphEvent)
```

<a id="sym-375407"></a>

## FNiagaraSystemSimulation::MultiTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1095 · function

```
bool FNiagaraSystemSimulation::MultiTick_GameThread(int32 TicksToProcess,float DeltaSecondsPerTick,float MaxSimTime,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1095–1137

```
1097 Если (DeltaSecondsPerTick <= 0 || TicksToProcess <= 0)
1099   Возвращает false
1102 Записывает в TickInfo.UsesFixedTick значение true
1103 Записывает в TickInfo.EngineTick значение TicksToProcess * DeltaSecondsPerTick
1104 Записывает в TickInfo.SystemTick значение DeltaSecondsPerTick
1105 Записывает в TickInfo.TickCount значение TicksToProcess
1106 Записывает в TickInfo.TickNumber значение -1
1107 Записывает в TickInfo.TimeStepFraction значение 0
1109 Объявляет — const bool bUseMaxSimTime = MaxSimTime > 0.0f;
1110 Объявляет — const double EndMaxSimTime = bUseMaxSimTime ? FPlatformTime::Seconds() + MaxSimTime : 0.0f;
1112 Цикл — for (int i = 0; i < TicksToProcess; i++)
1114   Записывает в TickInfo.TickNumber значение i
1115   Записывает в TickInfo.TimeStepFraction значение 1.0f * (i + 1) / TicksToProcess
1118   Вызывает Tick_GameThread_Internal(DeltaSecondsPerTick, nullptr)
1120   Если (System->HasFixedTickDelta())
1122     Обновляет FixedDeltaTickAge операцией += с DeltaSecondsPerTick
1126   Если (bUseMaxSimTime)
1128     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1129     Если ( CurrentTime >= EndMaxSimTime )
1131       Выходит из ближайшего цикла или switch — break;
1136 Возвращает TickInfo.TickNumber != (TicksToProcess - 1)
```

<a id="sym-375408"></a>

## FNiagaraSystemSimulation::Tick_GameThread_Internal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1139 · function

```
void FNiagaraSystemSimulation::Tick_GameThread_Internal(float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1139–1352

```
1141 Объявляет — TArray<FNiagaraSystemInstance*>& SystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running);
1142 Объявляет — TArray<FNiagaraSystemInstance*>& PendingSystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawn);
1144 Если ((PendingSystemInstances.Num() == 0 && SystemInstances.Num() == 0) || !bCanExecute)
1146   Завершает вызов без значения
1149 Если ((GNiagaraSystemSimulationSkipTickDeltaSeconds > 0.0f) && (DeltaSeconds <= GNiagaraSystemSimulationSkipTickDeltaSeconds))
1151   Завершает вызов без значения
1154 Вызывает check(IsInGameThread())
1155 Вызывает check(bInSpawnPhase == false)
1157 Объявляет — FNiagaraCrashReporterScope CRScope(this);
1160 Вызывает WaitForInstancesTickComplete()
1162 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_TickGT)
1163 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1164 Объявляет — FScopeCycleCounterUObject AdditionalScope(GetSystem(), GET_STATID(STAT_NiagaraOverview_GT_CNC));
1166 Ветка препроцессора — #if STATS
1167   Объявляет — FScopeCycleCounter SystemStatCounter(System->GetStatID(true, false));
1170 Объявляет — const int32 NumInstances = SystemInstances.Num();
1171 Вызывает PARTICLE_PERF_STAT_CYCLES_WITH_COUNT_GT(FParticlePerfStatsContext(GetWorld(), GetSystem()), TickGameThread, NumInstances)
1173 Вызывает checkf(!ConcurrentTickGraphEvent.IsValid() || ConcurrentTickGraphEvent->IsComplete(), TEXT("NiagaraSystemSimulation System Concurrent has not completed when calling Tick_GameThread."))
1174 Вызывает checkf(!AllWorkCompleteGraphEvent.IsValid() || AllWorkCompleteGraphEvent->IsComplete(), TEXT("NiagaraSystemSimulation Finalizes are not completed when calling Tick_GameThread"))
1175 Записывает в ConcurrentTickGraphEvent значение nullptr
1176 Записывает в AllWorkCompleteGraphEvent значение nullptr
1178 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Running).Num() == MainDataSet.GetCurrentDataChecked().GetNumInstances())
1179 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Spawning).Num() == SpawningDataSet.GetCurrentDataChecked().GetNumInstances())
1180 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Paused).Num() == PausedDataSet.GetCurrentDataChecked().GetNumInstances())
1182 Если (MaxDeltaTime.IsSet() && !System->HasFixedTickDelta())
1184   Записывает в DeltaSeconds значение FMath::Clamp(DeltaSeconds, 0.0f, MaxDeltaTime.GetValue())
1186   Записывает в TickInfo.SystemTick значение DeltaSeconds
1187   Записывает в TickInfo.TimeStepFraction значение DeltaSeconds / TickInfo.EngineTick
1190 Объявляет — UNiagaraScript* SystemSpawnScript = System->GetSystemSpawnScript();
1191 Объявляет — UNiagaraScript* SystemUpdateScript = System->GetSystemUpdateScript();
1192 Ветка препроцессора — #if WITH_EDITOR
1193   Вызывает SystemSpawnScript->RapidIterationParameters.Tick()
1194   Вызывает SystemUpdateScript->RapidIterationParameters.Tick()
1197 Объявляет — const bool bUpdateTickGroups = !bIsSolo;
1200 Объявляет — const bool bSupportsLargeWorldCoordinates = System->SupportsLargeWorldCoordinates();
1202 Объявляет — int32 SystemIndex = 0;
1203 Объявляет — FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World);
1204 Вызывает check(WorldManager != nullptr)
1205 Цикл с условием — while (SystemIndex < SystemInstances.Num())
1207   Объявляет — FNiagaraSystemInstance* Instance = SystemInstances[SystemIndex];
1210   Если ( bUpdateTickGroups )
1212     Объявляет — ETickingGroup DesiredTickGroup = Instance->CalculateTickGroup();
1213     Если (DesiredTickGroup != SystemTickGroup )
1216       Если (DesiredTickGroup > SystemTickGroup)
1218         Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> NewSim = WorldManager->GetSystemSimulation(DesiredTickGroup, System);
1219         Вызывает NewSim->TransferInstance(Instance)
1220         Переходит к следующей итерации — continue;
1224       Иначе
1226         Вызывает AddTickGroupPromotion(Instance)
1231   Вызывает PARTICLE_PERF_STAT_CYCLES_WITH_COUNT_GT(FParticlePerfStatsContext(GetInstancePerfStats(Instance)), TickGameThread, 1)
1234   Вызывает Instance->Tick_GameThread(DeltaSeconds)
1236   Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
1237     Вызывает NiagaraSystemSimulationLocal::DebugKillInstanceOnTick(Instance)
1241   Если (bSupportsLargeWorldCoordinates)
1243     Если ( SystemInstances.IsValidIndex(SystemIndex) && (SystemInstances[SystemIndex] == Instance) )
1245       Если (USceneComponent* SceneComponent = Instance->GetAttachComponent())
1247         Если ( Instance->GetRequestedExecutionState() == ENiagaraExecutionState::Active && Instance->GetActualExecutionState() == ENiagaraExecutionState::Active)
1249           Объявляет — const FVector ComponentLocation = SceneComponent->GetComponentLocation();
1250           Если (UFXSystemComponent::RequiresLWCTileRecache(Instance->GetLWCTile(), ComponentLocation))
1252             Объявляет — const FVector3f ActorTile = FLargeWorldRenderScalar::GetTileFor(ComponentLocation);
1253             Вызывает Instance->UpdateLWCTile(ActorTile, MainDataSet)
1261   Если (SystemInstances.IsValidIndex(SystemIndex) && (SystemInstances[SystemIndex] == Instance))
1263     Операция — ++SystemIndex
1268 Вызывает SetupParameters_GameThread(DeltaSeconds)
1271 Объявляет — int32 SpawnNum = 0;
1272 Если (PendingSystemInstances.Num() > 0)
1274   Вызывает SystemInstances.Reserve(SystemInstances.Num() + PendingSystemInstances.Num())
1276   Цикл с условием — while (PendingSystemInstances.Num() > 0)
1278     Объявляет — FNiagaraSystemInstance* Instance = PendingSystemInstances[0];
1281     Если (!bIsSolo)
1283       Объявляет — const ETickingGroup DesiredTickGroup = Instance->CalculateTickGroup();
1284       Если (DesiredTickGroup != SystemTickGroup)
1286         Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> DestSim = WorldManager->GetSystemSimulation(DesiredTickGroup, System);
1287         Вызывает DestSim->TransferInstance(Instance)
1288         Переходит к следующей итерации — continue;
1293     Вызывает PARTICLE_PERF_STAT_CYCLES_WITH_COUNT_GT(FParticlePerfStatsContext(GetInstancePerfStats(Instance)), TickGameThread, 1)
1294     Вызывает Instance->Tick_GameThread(DeltaSeconds)
1295     Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
1296       Вызывает NiagaraSystemSimulationLocal::DebugKillInstanceOnTick(Instance)
1300     Если ( PendingSystemInstances.IsValidIndex(0) && (PendingSystemInstances[0] == Instance) )
1303       Если (!bBindingsInitialized)
1305         Вызывает InitParameterDataSetBindings(Instance)
1308       Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::Running)
1309       Операция — ++SpawnNum
1315 Если (GetIsSolo() == false)
1317   Вызывает System->AddToInstanceCountStat(SystemInstances.Num(), false)
1318   Вызывает INC_DWORD_STAT_BY(STAT_TotalNiagaraSystemInstances, SystemInstances.Num())
1322 Объявляет — FNiagaraSystemSimulationTickContext Context(this, SystemInstances, MainDataSet, DeltaSeconds, SpawnNum, MyCompletionGraphEvent.IsValid());
1323 Если ( Context.IsRunningAsync() )
1325   Объявляет — auto ConcurrentTickTask = TGraphTask<FNiagaraSystemSimulationTickConcurrentTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndHold(Context, AllWorkCompleteGraphEvent);
1326   Записывает в ConcurrentTickGraphEvent значение ConcurrentTickTask->GetCompletionEvent()
1327   Перебор — for (FNiagaraSystemInstance* Instance : Context.Instances)
1329     Записывает в Instance->ConcurrentTickGraphEvent значение ConcurrentTickGraphEvent
1331   Вызывает ConcurrentTickTask->Unlock()
1332   Если (bIsSolo || NiagaraSystemSimulationLocal::GTickTaskShouldWait || !System->AsyncWorkCanOverlapTickGroups())
1334     Вызывает MyCompletionGraphEvent->DontCompleteUntil(AllWorkCompleteGraphEvent)
1336   Иначе
1338     Если ( System->AllDIsPostSimulateCanOverlapFrames() && NiagaraSystemSimulationLocal::GTickTaskAllowFrameOverlap )
1340       Вызывает WorldManager->MarkSimulationsForEndOfFrameWait(this)
1342     Иначе
1344       Вызывает WorldManager->MarkSimulationForPostActorWork(this)
1348 Иначе
1350   Вызывает Tick_Concurrent(Context)
```

<a id="sym-375409"></a>

## FNiagaraSystemSimulation::UpdateTickGroups_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1354 · function

```
void FNiagaraSystemSimulation::UpdateTickGroups_GameThread()
```

AST · строки 1354–1399

```
1356 Вызывает check(IsInGameThread())
1357 Вызывает check(!bIsSolo)
1359 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
1360 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1361 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1362 Объявляет — FScopeCycleCounterUObject AdditionalScope(GetSystem(), GET_STATID(STAT_NiagaraOverview_GT_CNC));
1364 Объявляет — FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World);
1365 Вызывает check(WorldManager != nullptr)
1367 Вызывает check(System != nullptr)
1371 Цикл с условием — while (PendingTickGroupPromotions.Num() > 0)
1373   Объявляет — FNiagaraSystemInstance* Instance = PendingTickGroupPromotions.Pop(EAllowShrinking::No);
1375   Объявляет — const ETickingGroup TickGroup = Instance->CalculateTickGroup();
1376   Если (TickGroup != SystemTickGroup)
1378     Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> NewSim = WorldManager->GetSystemSimulation(TickGroup, System);
1379     Вызывает NewSim->TransferInstance(Instance)
1382 Вызывает PendingTickGroupPromotions.Reset()
1385 Объявляет — TArray<FNiagaraSystemInstance*>& PendingSystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawn);
1386 Объявляет — int32 SystemIndex = 0;
1387 Цикл с условием — while ( SystemIndex < PendingSystemInstances.Num() )
1389   Объявляет — FNiagaraSystemInstance* Instance = PendingSystemInstances[SystemIndex];
1390   Объявляет — const ETickingGroup DesiredTickGroup = Instance->CalculateTickGroup();
1391   Если (DesiredTickGroup != SystemTickGroup)
1393     Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> DestSim = WorldManager->GetSystemSimulation(DesiredTickGroup, System);
1394     Вызывает DestSim->TransferInstance(Instance)
1395     Переходит к следующей итерации — continue;
1397   Операция — ++SystemIndex
```

<a id="sym-375410"></a>

## FNiagaraSystemSimulation::Spawn_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1401 · function

```
void FNiagaraSystemSimulation::Spawn_GameThread(float DeltaSeconds,bool bPostActorTick)
```

AST · строки 1401–1526

```
1404 Объявляет — TArray<FNiagaraSystemInstance*>& PendingSystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawn);
1405 Если (PendingSystemInstances.Num() == 0 || !bCanExecute)
1407   Завершает вызов без значения
1411 Если (AllWorkCompleteGraphEvent.IsValid() && !AllWorkCompleteGraphEvent->IsComplete())
1414   Если (bPostActorTick == false)
1416     Завершает вызов без значения
1420   Вызывает WaitForInstancesTickComplete(true)
1422 Записывает в ConcurrentTickGraphEvent значение nullptr
1423 Записывает в AllWorkCompleteGraphEvent значение nullptr
1425 Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(World, System), TickGameThread)
1426 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_SpawnNewGT)
1427 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
1428 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1429 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1431 Объявляет — FScopeCycleCounterUObject AdditionalScope(System, GET_STATID(STAT_NiagaraOverview_GT_CNC));
1433 Объявляет — FNiagaraCrashReporterScope CRScope(this);
1435 Записывает в bInSpawnPhase значение true
1437 Если (MaxDeltaTime.IsSet())
1439   Записывает в DeltaSeconds значение FMath::Clamp(DeltaSeconds, 0.0f, MaxDeltaTime.GetValue())
1441 Если (System->HasFixedTickDelta())
1443   Записывает в DeltaSeconds значение System->GetFixedTickDeltaTime()
1446 Ветка препроцессора — #if WITH_EDITOR
1447   Вызывает System->GetSystemSpawnScript()->RapidIterationParameters.Tick()
1448   Вызывает System->GetSystemUpdateScript()->RapidIterationParameters.Tick()
1451 Вызывает SetupParameters_GameThread(DeltaSeconds)
1454 Объявляет — FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World);
1455 Вызывает check(WorldManager != nullptr)
1457 Объявляет — TArray<FNiagaraSystemInstance*>& SpawningInstances = GetSystemInstances(ENiagaraSystemInstanceState::Spawning);
1458 Вызывает SpawningInstances.Reserve(PendingSystemInstances.Num())
1460 Объявляет — int32 SystemIndex = 0;
1461 Цикл с условием — while (SystemIndex < PendingSystemInstances.Num())
1463   Объявляет — FNiagaraSystemInstance* Instance = PendingSystemInstances[SystemIndex];
1466   Объявляет — const ETickingGroup DesiredTickGroup = Instance->CalculateTickGroup();
1467   Если (DesiredTickGroup != SystemTickGroup)
1469     Объявляет — TSharedPtr<FNiagaraSystemSimulation, ESPMode::ThreadSafe> DestSim = WorldManager->GetSystemSimulation(DesiredTickGroup, System);
1470     Вызывает DestSim->TransferInstance(Instance)
1471     Переходит к следующей итерации — continue;
1475   Вызывает Instance->Tick_GameThread(DeltaSeconds)
1476   Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
1477     Вызывает NiagaraSystemSimulationLocal::DebugKillInstanceOnTick(Instance)
1481   Если (Instance->SystemInstanceIndex != INDEX_NONE)
1483     Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::Spawning)
1487 Если ( SpawningInstances.Num() > 0 )
1490   Если (!bBindingsInitialized)
1492     Вызывает InitParameterDataSetBindings(SpawningInstances[0])
1496   Объявляет — FNiagaraSystemSimulationTickContext Context(this, SpawningInstances, SpawningDataSet, DeltaSeconds, SpawningInstances.Num(), !bIsSolo);
1497   Если ( Context.IsRunningAsync() )
1499     Объявляет — auto ConcurrentTickTask = TGraphTask<FNiagaraSystemSimulationSpawnConcurrentTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndHold(Context, AllWorkCompleteGraphEvent);
1500     Записывает в ConcurrentTickGraphEvent значение ConcurrentTickTask->GetCompletionEvent()
1501     Перебор — for (FNiagaraSystemInstance* Instance : Context.Instances)
1503       Записывает в Instance->ConcurrentTickGraphEvent значение ConcurrentTickGraphEvent
1505     Вызывает ConcurrentTickTask->Unlock()
1508     Если ( System->AllDIsPostSimulateCanOverlapFrames() && NiagaraSystemSimulationLocal::GTickTaskAllowFrameOverlap )
1510       Вызывает WorldManager->MarkSimulationsForEndOfFrameWait(this)
1512     Иначе
1514       Вызывает WorldManager->MarkSimulationForPostActorWork(this)
1517   Иначе
1519     Вызывает Spawn_Concurrent(Context)
1522 Иначе
1524   Записывает в bInSpawnPhase значение false
```

<a id="sym-375411"></a>

## FNiagaraSystemSimulation::Spawn_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1528 · function

```
void FNiagaraSystemSimulation::Spawn_Concurrent(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 1528–1558

```
1530 Вызывает check(bInSpawnPhase)
1531 Вызывает Tick_Concurrent(Context)
1533 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Running).Num() == MainDataSet.GetCurrentDataChecked().GetNumInstances())
1534 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Spawning).Num() == SpawningDataSet.GetCurrentDataChecked().GetNumInstances())
1535 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Paused).Num() == PausedDataSet.GetCurrentDataChecked().GetNumInstances())
1538 Вызывает SpawningDataSet.CopyTo(MainDataSet, 0, INDEX_NONE, false)
1539 Вызывает SpawningDataSet.ResetBuffers()
1542 Объявляет — TArray<FNiagaraSystemInstance*>& SystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running);
1543 Объявляет — TArray<FNiagaraSystemInstance*>& SpawningInstances = GetSystemInstances(ENiagaraSystemInstanceState::Spawning);
1545 Вызывает SystemInstances.Reserve(SystemInstances.Num() + SpawningInstances.Num())
1546 Перебор — for (FNiagaraSystemInstance* Instance : SpawningInstances)
1548   Записывает в Instance->SystemInstanceIndex значение SystemInstances.Add(Instance)
1549   Записывает в Instance->SystemInstanceState значение ENiagaraSystemInstanceState::Running
1551 Вызывает SpawningInstances.Reset()
1553 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Running).Num() == MainDataSet.GetCurrentDataChecked().GetNumInstances())
1554 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Spawning).Num() == SpawningDataSet.GetCurrentDataChecked().GetNumInstances())
1555 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Paused).Num() == PausedDataSet.GetCurrentDataChecked().GetNumInstances())
1557 Записывает в bInSpawnPhase значение false
```

<a id="sym-375412"></a>

## FNiagaraSystemSimulation::SimCacheTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1560 · function

```
void FNiagaraSystemSimulation::SimCacheTick_GameThread(UNiagaraSimCache * SimCache,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1560–1672

```
1562 Вызывает check(System != nullptr)
1565 Вызывает WaitForInstancesTickComplete()
1568 Объявляет — TArray<FNiagaraSystemInstance*>& RunningSystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running);
1569 Объявляет — TArray<FNiagaraSystemInstance*>& PendingSpawnSystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawn);
1572 Если (SimCache->CanRead(System) == false)
1574   Цикл — for (int32 i=RunningSystemInstances.Num() - 1; i >= 0; --i)
1576     Вызывает RunningSystemInstances[i]->Complete(false)
1579   Цикл — for (int32 i=PendingSpawnSystemInstances.Num() - 1; i >= 0; --i)
1581     Вызывает PendingSpawnSystemInstances[i]->Complete(false)
1583   Завершает вызов без значения
1588 Если (GNiagaraSystemSimulationAllowASyncSimCache && SimCache->CanRunAsync())
1591   Операция — struct FFinalizeTickBatch { TArray<FNiagaraSystemInstance*, TInlineAllocator<4>> Instances; #if DO_CHECK std::atomic<int> DebugCounter = 0; #endif }
1598   Объявляет — TSharedPtr<FFinalizeTickBatch> FinalizeTickBatch(new FFinalizeTickBatch());
1601   Записывает в ConcurrentTickGraphEvent значение FGraphEvent::CreateGraphEvent()
1602   Записывает в AllWorkCompleteGraphEvent значение FGraphEvent::CreateGraphEvent()
1604   Перебор — for (FNiagaraSystemInstance* SystemInstance : RunningSystemInstances)
1606     Записывает в SystemInstance->ConcurrentTickGraphEvent значение ConcurrentTickGraphEvent
1609   Перебор — for (FNiagaraSystemInstance* SystemInstance : PendingSpawnSystemInstances)
1611     Записывает в SystemInstance->ConcurrentTickGraphEvent значение ConcurrentTickGraphEvent
1615   Объявляет — UE::Tasks::FTask ConcurrentTask = UE::Tasks::Launch( TEXT("Niagara::SimCacheTick_Concurrent"), [this, SimCache, DeltaSeconds, FinalizeTickBatch]() { TRACE_CPUPROFILER_EVENT_SCOPE(Niagara::SimCacheTick_Concurrent); SimCacheTick_Concurrent(SimCache, DeltaSeconds); ConcurrentTickGraphEvent->DispatchSubsequents(); TArray<FNiagaraSystemInstance*>& RunningSystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running); FinalizeTickBatch->Instances.Reserve(RunningSystemInstances.Num()); for (FNiagaraSystemInstance* SystemInstance : RunningSystemInstances) { FinalizeTickBatch->Instances.Add(SystemInstance); FNiagaraSystemInstanceFinalizeRef FinalizeRef(&FinalizeTickBatch->Instances.Last()); #if DO_CHECK FinalizeRef.SetDebugCounter(&FinalizeTickBatch->DebugCounter); #endif SystemInstance->SetPendingFinalize(FinalizeRef); } } );
1640   Вызывает UE::Tasks::Launch( TEXT("Niagara::SimCacheTick_Finalize"), [this, FinalizeTickBatch]() { TRACE_CPUPROFILER_EVENT_SCOPE(Niagara::SimCacheTick_Finalize); for (FNiagaraSystemInstance* Instance : FinalizeTickBatch->Instances) { if (Instance) { Instance->SimCacheTickFinalize_GameThread(); } } #if DO_CHECK ensureMsgf(FinalizeTickBatch->DebugCounter.load() == 0, TEXT("Finalize batch is complete but counter is %d when it should be zero"), FinalizeTickBatch->DebugCounter.load()); #endif AllWorkCompleteGraphEvent->DispatchSubsequents(); }, ConcurrentTask, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri )
1663 Иначе
1665   Вызывает SimCacheTick_Concurrent(SimCache, DeltaSeconds)
1667   Цикл — for ( int32 i=RunningSystemInstances.Num()-1; i >= 0; --i)
1669     Вызывает RunningSystemInstances[i]->SimCacheTickFinalize_GameThread()
```

<a id="sym-375413"></a>

## FNiagaraSystemSimulation::SimCacheTick_GameThread::__anon301e6ddf0402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1618 · function

```
FNiagaraSystemSimulation::SimCacheTick_GameThread::__anon301e6ddf0402()
```

Лямбда AST · строки 1618–1636

```
1617 Захват лямбды — [this, SimCache, DeltaSeconds, FinalizeTickBatch]
1619 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Niagara::SimCacheTick_Concurrent)
1621 Вызывает SimCacheTick_Concurrent(SimCache, DeltaSeconds)
1622 Вызывает ConcurrentTickGraphEvent->DispatchSubsequents()
1624 Объявляет — TArray<FNiagaraSystemInstance*>& RunningSystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running);
1625 Вызывает FinalizeTickBatch->Instances.Reserve(RunningSystemInstances.Num())
1626 Перебор — for (FNiagaraSystemInstance* SystemInstance : RunningSystemInstances)
1628   Вызывает FinalizeTickBatch->Instances.Add(SystemInstance)
1630   Объявляет — FNiagaraSystemInstanceFinalizeRef FinalizeRef(&FinalizeTickBatch->Instances.Last());
1631   Ветка препроцессора — #if DO_CHECK
1632     Вызывает FinalizeRef.SetDebugCounter(&FinalizeTickBatch->DebugCounter)
1634   Вызывает SystemInstance->SetPendingFinalize(FinalizeRef)
```

<a id="sym-375414"></a>

## FNiagaraSystemSimulation::SimCacheTick_GameThread::__anon301e6ddf0502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1643 · function

```
FNiagaraSystemSimulation::SimCacheTick_GameThread::__anon301e6ddf0502()
```

Лямбда AST · строки 1643–1657

```
1642 Захват лямбды — [this, FinalizeTickBatch]
1644 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Niagara::SimCacheTick_Finalize)
1646 Перебор — for (FNiagaraSystemInstance* Instance : FinalizeTickBatch->Instances)
1648   Если (Instance)
1650     Вызывает Instance->SimCacheTickFinalize_GameThread()
1653 Ветка препроцессора — #if DO_CHECK
1654   Вызывает ensureMsgf(FinalizeTickBatch->DebugCounter.load() == 0, TEXT("Finalize batch is complete but counter is %d when it should be zero"), FinalizeTickBatch->DebugCounter.load())
1656 Вызывает AllWorkCompleteGraphEvent->DispatchSubsequents()
```

<a id="sym-375415"></a>

## FNiagaraSystemSimulation::SimCacheTick_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1674 · function

```
void FNiagaraSystemSimulation::SimCacheTick_Concurrent(UNiagaraSimCache * SimCache,float DeltaSeconds)
```

AST · строки 1674–1740

```
1677 Объявляет — TArray<FNiagaraSystemInstance*>& SystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running);
1678 Перебор — for (FNiagaraSystemInstance* SystemInstance : SystemInstances)
1680   Если ( !SimCache->Read(SystemInstance->GetAge(), SystemInstance) )
1682     Записывает в SystemInstance->RequestedExecutionState значение ENiagaraExecutionState::Complete
1688 Объявляет — TArray<FNiagaraSystemInstance*>& PendingInstances = GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawn);
1689 Цикл — for (int32 i=PendingInstances.Num()-1; i >= 0; --i)
1691   Объявляет — FNiagaraSystemInstance* SystemInstance = PendingInstances[i];
1692   Если (!SimCache->Read(SystemInstance->GetAge(), SystemInstance))
1694     Записывает в SystemInstance->RequestedExecutionState значение ENiagaraExecutionState::Complete
1696   Иначе
1698     Вызывает SetInstanceState(SystemInstance, ENiagaraSystemInstanceState::Running)
1704 Если (!bBindingsInitialized && SystemInstances.Num() > 0)
1706   Вызывает InitParameterDataSetBindings(SystemInstances[0])
1710 Объявляет — TConstArrayView<FNiagaraDataSetAccessor<ENiagaraExecutionState>> EmitterExecutionStateAccessors = System->GetEmitterExecutionStateAccessors();
1711 Цикл — for ( int32 iSystemInstance=0; iSystemInstance < SystemInstances.Num(); ++iSystemInstance )
1713   Объявляет — FNiagaraSystemInstance& SystemInstance = *SystemInstances[iSystemInstance];
1714   Если (SystemInstance.RequestedExecutionState == ENiagaraExecutionState::Complete)
1716     Переходит к следующей итерации — continue;
1719   Объявляет — TArrayView<FNiagaraEmitterInstanceRef> Emitters = SystemInstance.GetEmitters();
1720   Цикл — for (int32 iEmitter=0; iEmitter < Emitters.Num(); ++iEmitter)
1722     Объявляет — FNiagaraEmitterInstance& EmitterInstance = Emitters[iEmitter].Get();
1723     Если (EmitterInstance.IsComplete())
1725       Переходит к следующей итерации — continue;
1730     Вызывает DataSetToEmitterRendererParameters[iEmitter].DataSetToParameterStore(EmitterInstance.GetRendererBoundVariables(), MainDataSet, iSystemInstance)
1733     Если ( FNiagaraEmitterInstanceImpl* StatefulEmitter = EmitterInstance.AsStateful() )
1735       Объявляет — const ENiagaraExecutionState State = EmitterExecutionStateAccessors[iEmitter].GetReader(MainDataSet).GetSafe(iSystemInstance, ENiagaraExecutionState::Disabled);
1736       Вызывает StatefulEmitter->SetExecutionState(State)
```

<a id="sym-375416"></a>

## FNiagaraSystemSimulation::DumpStalledInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1742 · function

```
void FNiagaraSystemSimulation::DumpStalledInfo()
```

AST · строки 1742–1757

```
1744 Объявляет — TStringBuilder<128> Builder;
1745 Вызывает Builder.Appendf(TEXT("ConcurrentTickGraphEvent Complete (%d)\n"), ConcurrentTickGraphEvent ? ConcurrentTickGraphEvent->IsComplete() : true)
1746 Вызывает Builder.Appendf(TEXT("AllWorkCompleteGraphEvent Complete (%d)\n"), AllWorkCompleteGraphEvent ? AllWorkCompleteGraphEvent->IsComplete() : true)
1747 Вызывает Builder.Appendf(TEXT("SystemTickGroup (%d)\n"), SystemTickGroup)
1748 Вызывает Builder.Appendf(TEXT("bInSpawnPhase (%d)\n"), bInSpawnPhase)
1749 Вызывает Builder.Appendf(TEXT("bIsSolo (%d)\n"), bIsSolo)
1750 Вызывает Builder.Appendf(TEXT("InstancesPendingSpawn (%d)\n"), GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawn).Num())
1751 Вызывает Builder.Appendf(TEXT("InstancesPendingSpawnPaused (%d)\n"), GetSystemInstances(ENiagaraSystemInstanceState::PendingSpawnPaused).Num())
1752 Вызывает Builder.Appendf(TEXT("InstancesSpawning (%d)\n"), GetSystemInstances(ENiagaraSystemInstanceState::Spawning).Num())
1753 Вызывает Builder.Appendf(TEXT("InstancesRunning (%d)\n"), GetSystemInstances(ENiagaraSystemInstanceState::Running).Num())
1754 Вызывает Builder.Appendf(TEXT("InstancesPaused (%d)\n"), GetSystemInstances(ENiagaraSystemInstanceState::Paused).Num())
1756 Вызывает UE_LOGF(LogNiagara, Fatal, "NiagaraSystemSimulation(%ls) is stalled.\n%ls", *GetNameSafe(GetSystem()), Builder.ToString())
```

<a id="sym-375417"></a>

## FNiagaraSystemSimulation::WaitForConcurrentTickComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1759 · function

```
void FNiagaraSystemSimulation::WaitForConcurrentTickComplete(bool bEnsureComplete)
```

AST · строки 1759–1782

```
1761 Вызывает CSV_SCOPED_SET_WAIT_STAT(Effects)
1762 Вызывает check(IsInGameThread())
1764 Если (ConcurrentTickGraphEvent.IsValid() && !ConcurrentTickGraphEvent->IsComplete())
1766   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_ForceWaitForAsync)
1767   Вызывает ensureAlwaysMsgf(!bEnsureComplete, TEXT("NiagaraSystemSimulation(%s) ConcurrentTickGraphEvent is not completed."), *GetSystem()->GetPathName())
1769   Если (GNiagaraSystemSimulationTaskStallTimeout > 0)
1771     Если (WaitForAnyTaskCompleted({ ConcurrentTickGraphEvent }, FTimespan::FromMicroseconds(GNiagaraSystemSimulationTaskStallTimeout)) == INDEX_NONE)
1773       Вызывает DumpStalledInfo()
1776   Иначе
1778     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ConcurrentTickGraphEvent, ENamedThreads::GameThread_Local)
1781 Записывает в ConcurrentTickGraphEvent значение nullptr
```

<a id="sym-375418"></a>

## FNiagaraSystemSimulation::WaitForInstancesTickComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1784 · function

```
void FNiagaraSystemSimulation::WaitForInstancesTickComplete(bool bEnsureComplete)
```

AST · строки 1784–1814

```
1786 Вызывает check(IsInGameThread())
1789 Объявляет — const bool bConcurrentInFlight = ConcurrentTickGraphEvent.IsValid() && !ConcurrentTickGraphEvent->IsComplete();
1790 Объявляет — const bool bInstancesInFlight = AllWorkCompleteGraphEvent.IsValid() && !AllWorkCompleteGraphEvent->IsComplete();
1791 Если (bConcurrentInFlight || bInstancesInFlight)
1793   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_ForceWaitForAsync)
1794   Вызывает ensureAlwaysMsgf(!bEnsureComplete, TEXT("NiagaraSystemSimulation(%s) AllWorkCompleteGraphEvent is not completed (ConcurrentInFlight=%d, InstancesInFlight=%d)."), *GetSystem()->GetPathName(), bConcurrentInFlight, bInstancesInFlight)
1795   Вызывает WaitForConcurrentTickComplete(false)
1797   Объявляет — TArray<FNiagaraSystemInstance*>& SystemInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running);
1798   Объявляет — int32 SystemInstanceIndex = 0;
1799   Цикл с условием — while ( SystemInstanceIndex < SystemInstances.Num() )
1801     Объявляет — FNiagaraSystemInstance* Instance = SystemInstances[SystemInstanceIndex];
1802     Вызывает Instance->WaitForConcurrentTickAndFinalize()
1805     Если (SystemInstances.IsValidIndex(Instance->SystemInstanceIndex) && (SystemInstances[Instance->SystemInstanceIndex] == Instance) )
1807       Операция — ++SystemInstanceIndex
1812 Записывает в ConcurrentTickGraphEvent значение nullptr
1813 Записывает в AllWorkCompleteGraphEvent значение nullptr
```

<a id="sym-375419"></a>

## FNiagaraSystemSimulation::Tick_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1816 · function

```
void FNiagaraSystemSimulation::Tick_Concurrent(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 1816–1959

```
1818 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_TickCNC)
1819 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1821 Объявляет — FScopeCycleCounterUObject AdditionalScope(Context.System, GET_STATID(STAT_NiagaraOverview_GT_CNC));
1822 Если (!bCanExecute || !Context.Instances.Num())
1824   Завершает вызов без значения
1827 Объявляет — FNiagaraCrashReporterScope CRScope(this);
1829 Если (GbDumpSystemData || Context.System->bDumpDebugSystemInfo)
1831   Вызывает UE_LOGF(LogNiagara, Log, "==========================================================")
1832   Вызывает UE_LOGF(LogNiagara, Log, "Niagara System Sim Tick_Concurrent(): %ls", *Context.System->GetName())
1833   Вызывает UE_LOGF(LogNiagara, Log, "==========================================================")
1836 Ветка препроцессора — #if STATS
1837   Объявляет — FScopeCycleCounter SystemStatCounter(Context.System->GetStatID(true, true));
1840 Если (bRunUpdateScript == false)
1842   Объявляет — const int32 NumInstances = Context.Instances.Num();
1843   Объявляет — const int32 FirstSpawnedInstance = NumInstances - Context.SpawnNum;
1844   Если (bRunSpawnScript)
1846     Цикл — for (int32 iSystemInstance = FirstSpawnedInstance; iSystemInstance < NumInstances; ++iSystemInstance)
1848       Объявляет — FNiagaraSystemInstance* SystemInstance = Context.Instances[iSystemInstance];
1849       Вызывает SystemInstance->TickInstanceParameters_Concurrent()
1851     Если (Context.SpawnNum > 0)
1853       Вызывает PrepareForSystemSimulate(Context)
1854       Вызывает SpawnSystemInstances(Context)
1857       Цикл — for (int32 iSystemInstance = FirstSpawnedInstance; iSystemInstance < NumInstances; ++iSystemInstance)
1859         Объявляет — FNiagaraSystemInstance* SystemInstance = Context.Instances[iSystemInstance];
1861         Объявляет — TArrayView<FNiagaraEmitterInstanceRef> Emitters = SystemInstance->GetEmitters();
1862         Цикл — for (int32 iEmitter = 0; iEmitter < Emitters.Num(); ++iEmitter)
1864           Объявляет — FNiagaraEmitterInstance& EmitterInstance = Emitters[iEmitter].Get();
1865           Если ( EmitterInstance.IsComplete() )
1867             Переходит к следующей итерации — continue;
1869           Вызывает DataSetToEmitterRendererParameters[iEmitter].DataSetToParameterStore(EmitterInstance.GetRendererBoundVariables(), Context.DataSet, iSystemInstance)
1874   Иначе
1879     Вызывает Context.DataSet.BeginSimulate()
1880     Вызывает Context.DataSet.Allocate(Context.Instances.Num())
1881     Вызывает Context.DataSet.GetDestinationDataChecked().SetNumInstances(Context.Instances.Num())
1882     Вызывает Context.DataSet.EndSimulate()
1887   Цикл — for ( int32 i=0; i < NumInstances; ++i )
1889     Объявляет — FNiagaraSystemInstance* SystemInstance = Context.Instances[i];
1892     Если (i < FirstSpawnedInstance)
1894       Вызывает SystemInstance->TickInstanceParameters_Concurrent()
1897     Вызывает SystemInstance->TickSystemState()
1899     Вызывает AddSystemToTickBatch(Context, SystemInstance, i == NumInstances - 1)
1902 Иначе
1904   Перебор — for (FNiagaraSystemInstance* SystemInstance : Context.Instances)
1906     Вызывает SystemInstance->TickInstanceParameters_Concurrent()
1909   Вызывает PrepareForSystemSimulate(Context)
1911   Если (Context.SpawnNum > 0)
1913     Вызывает SpawnSystemInstances(Context)
1916   Вызывает UpdateSystemInstances(Context)
1918   Вызывает TransferSystemSimResults(Context)
1920   Объявляет — const int32 NumInstances = Context.Instances.Num();
1921   Цикл — for (int32 i = 0; i < NumInstances; ++i)
1923     Объявляет — FNiagaraSystemInstance* SystemInstance = Context.Instances[i];
1924     Вызывает AddSystemToTickBatch(Context, SystemInstance, i == NumInstances - 1)
1929 Если ( !Context.IsRunningAsync() )
1931   Вызывает check(IsInGameThread())
1932   Объявляет — int32 InstanceIndex = 0;
1933   Цикл с условием — while (InstanceIndex < Context.Instances.Num())
1935     Объявляет — FNiagaraSystemInstance* Instance = Context.Instances[InstanceIndex];
1936     Вызывает Instance->FinalizeTick_GameThread()
1939     Если (Context.Instances.IsValidIndex(InstanceIndex) && (Context.Instances[InstanceIndex] == Instance))
1941       Операция — ++InstanceIndex
1944     Вызывает check(Context.DataSet.GetCurrentDataChecked().GetNumInstances() == Context.Instances.Num())
1948 Ветка препроцессора — #if NIAGARA_SYSTEM_CAPTURE
1950   Объявляет — FNiagaraSystemInstance* SoloSystemInstance = bIsSolo && Context.Instances.Num() == 1 ? Context.Instances[0] : nullptr;
1951   Если (SoloSystemInstance)
1953     Вызывает SoloSystemInstance->FinishCapture()
1958 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumSystems, Context.Instances.Num())
```

<a id="sym-375420"></a>

## FNiagaraSystemSimulation::SetupParameters_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1961 · function

```
void FNiagaraSystemSimulation::SetupParameters_GameThread(float DeltaSeconds)
```

AST · строки 1961–1972

```
1963 Вызывает check(IsInGameThread())
1965 Объявляет — const int32 NumInstances = GetSystemInstances(ENiagaraSystemInstanceState::Running).Num();
1966 Вызывает SpawnNumSystemInstancesParam.SetValue(NumInstances)
1967 Вызывает UpdateNumSystemInstancesParam.SetValue(NumInstances)
1968 Вызывает SpawnGlobalSpawnCountScaleParam.SetValue(INiagaraModule::GetGlobalSpawnCountScale())
1969 Вызывает UpdateGlobalSpawnCountScaleParam.SetValue(INiagaraModule::GetGlobalSpawnCountScale())
1970 Вызывает SpawnGlobalSystemCountScaleParam.SetValue(INiagaraModule::GetGlobalSystemCountScale())
1971 Вызывает UpdateGlobalSystemCountScaleParam.SetValue(INiagaraModule::GetGlobalSystemCountScale())
```

<a id="sym-375421"></a>

## FNiagaraSystemSimulation::PrepareForSystemSimulate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1974 · function

```
void FNiagaraSystemSimulation::PrepareForSystemSimulate(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 1974–2021

```
1976 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_PrepareForSimulateCNC)
1978 Объявляет — const int32 NumInstances = Context.Instances.Num();
1979 Если (NumInstances == 0)
1981   Завершает вызов без значения
1985 Вызывает SpawnInstanceParameterDataSet.BeginSimulate()
1986 Вызывает UpdateInstanceParameterDataSet.BeginSimulate()
1988 Вызывает SpawnInstanceParameterDataSet.Allocate(NumInstances)
1989 Вызывает UpdateInstanceParameterDataSet.Allocate(NumInstances)
1991 Вызывает check(System != nullptr)
1993 Объявляет — auto TransferInstanceParameters = [&](int32 SystemIndex) { FNiagaraSystemInstance* Inst = Context.Instances[SystemIndex]; const FNiagaraParameterStore& InstParameters = Inst->GetInstanceParameters(); if (InstParameters.GetParametersDirty() && bCanExecute) { SpawnInstanceParameterToDataSetBinding.ParameterStoreToDataSet(InstParameters, SpawnInstanceParameterDataSet, SystemIndex); UpdateInstanceParameterToDataSetBinding.ParameterStoreToDataSet(InstParameters, UpdateInstanceParameterDataSet, SystemIndex); } FNiagaraConstantBufferToDataSetBinding::CopyToDataSets(Context.System->GetSystemCompiledData(), *Inst, SpawnInstanceParameterDataSet, UpdateInstanceParameterDataSet, SystemIndex); //TODO: Find good way to check that we're not using any instance parameter data interfaces in the system scripts here. //In that case we need to solo and will never get here. };
2010 Цикл — for (int32 i = 0; i < Context.Instances.Num(); ++i)
2012   Вызывает TransferInstanceParameters(i)
2015 Вызывает SpawnInstanceParameterDataSet.GetDestinationDataChecked().SetNumInstances(NumInstances)
2016 Вызывает UpdateInstanceParameterDataSet.GetDestinationDataChecked().SetNumInstances(NumInstances)
2019 Вызывает SpawnInstanceParameterDataSet.EndSimulate()
2020 Вызывает UpdateInstanceParameterDataSet.EndSimulate()
```

<a id="sym-375422"></a>

## FNiagaraSystemSimulation::PrepareForSystemSimulate::__anon301e6ddf0602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 1994 · function

```
FNiagaraSystemSimulation::PrepareForSystemSimulate::__anon301e6ddf0602(int32 SystemIndex)
```

Лямбда AST · строки 1994–2008

```
1993 Захват лямбды — [&]
1995 Объявляет — FNiagaraSystemInstance* Inst = Context.Instances[SystemIndex];
1996 Объявляет — const FNiagaraParameterStore& InstParameters = Inst->GetInstanceParameters();
1998 Если (InstParameters.GetParametersDirty() && bCanExecute)
2000   Вызывает SpawnInstanceParameterToDataSetBinding.ParameterStoreToDataSet(InstParameters, SpawnInstanceParameterDataSet, SystemIndex)
2001   Вызывает UpdateInstanceParameterToDataSetBinding.ParameterStoreToDataSet(InstParameters, UpdateInstanceParameterDataSet, SystemIndex)
2004 Вызывает FNiagaraConstantBufferToDataSetBinding::CopyToDataSets(Context.System->GetSystemCompiledData(), *Inst, SpawnInstanceParameterDataSet, UpdateInstanceParameterDataSet, SystemIndex)
```

<a id="sym-375423"></a>

## FNiagaraSystemSimulation::SpawnSystemInstances

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2023 · function

```
void FNiagaraSystemSimulation::SpawnSystemInstances(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 2023–2091

```
2028 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_SpawnCNC)
2030 Объявляет — const int32 NumInstances = Context.Instances.Num();
2031 Объявляет — const int32 OrigNum = Context.Instances.Num() - Context.SpawnNum;
2032 Объявляет — const int32 SpawnNum = Context.SpawnNum;
2034 Вызывает check(NumInstances >= Context.SpawnNum)
2036 Объявляет — FNiagaraSystemInstance* SoloSystemInstance = bIsSolo && Context.Instances.Num() == 1 ? Context.Instances[0] : nullptr;
2037 Вызывает Context.DataSet.BeginSimulate()
2038 Вызывает Context.DataSet.Allocate(NumInstances, true)
2039 Вызывает Context.DataSet.GetDestinationDataChecked().SetNumInstances(NumInstances)
2042 Если (SpawnExecContext->Tick(SoloSystemInstance, ENiagaraSimTarget::CPUSim) == false)
2044   Перебор — for (FNiagaraSystemInstance* SystemInst : Context.Instances)
2046     Вызывает SystemInst->SetActualExecutionState(ENiagaraExecutionState::Disabled)
2048   Вызывает Context.DataSet.EndSimulate()
2049   Завершает вызов без значения
2052 Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
2053   Если ( NiagaraSystemSimulationLocal::DebugKillAllOnSpawn(Context) )
2055     Завершает вызов без значения
2059 Вызывает SpawnExecContext->BindSystemInstances(Context.Instances)
2060 Вызывает SpawnExecContext->BindData(0, Context.DataSet, OrigNum, false)
2061 Вызывает SpawnExecContext->BindData(1, SpawnInstanceParameterDataSet, OrigNum, false)
2063 Объявляет — FScriptExecutionConstantBufferTable SpawnConstantBufferTable;
2064 Вызывает BuildConstantBufferTable(Context.Instances[0]->GetGlobalParameters(), SpawnExecContext, SpawnConstantBufferTable)
2066 Вызывает SpawnExecContext->Execute(nullptr, Context.DeltaSeconds, SpawnNum, SpawnConstantBufferTable)
2068 Если (GbDumpSystemData || Context.System->bDumpDebugSystemInfo)
2070   Вызывает UE_LOGF(LogNiagara, Log, "=== Spwaned %d Systems ===", NumInstances)
2071   Вызывает Context.DataSet.GetDestinationDataChecked().Dump(0, NumInstances, TEXT("System Dataset - Post Spawn"))
2072   Вызывает SpawnInstanceParameterDataSet.GetCurrentDataChecked().Dump(0, NumInstances, TEXT("Spawn Instance Parameter Data"))
2075 Вызывает Context.DataSet.EndSimulate()
2077 Ветка препроцессора — #if NIAGARA_SYSTEM_CAPTURE
2078   Если (SoloSystemInstance && SoloSystemInstance->ShouldCaptureThisFrame())
2080     Объявляет — TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe> DebugInfo = SoloSystemInstance->GetActiveCaptureWrite(NAME_None, ENiagaraScriptUsage::SystemSpawnScript, FGuid());
2081     Если (DebugInfo)
2083       Вызывает Context.DataSet.CopyTo(DebugInfo->Frame, OrigNum, SpawnNum)
2084       Записывает в DebugInfo->Parameters значение UpdateExecContext->Parameters
2085       Записывает в DebugInfo->bWritten значение true
2090 Вызывает check(Context.DataSet.GetCurrentDataChecked().GetNumInstances() == Context.Instances.Num())
```

<a id="sym-375424"></a>

## FNiagaraSystemSimulation::UpdateSystemInstances

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2093 · function

```
void FNiagaraSystemSimulation::UpdateSystemInstances(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 2093–2193

```
2095 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_UpdateCNC)
2097 Объявляет — const int32 NumInstances = Context.Instances.Num();
2098 Объявляет — const int32 OrigNum = Context.Instances.Num() - Context.SpawnNum;
2099 Объявляет — const int32 SpawnNum = Context.SpawnNum;
2101 Если (NumInstances > 0)
2103   Объявляет — FNiagaraSystemInstance* SoloSystemInstance = bIsSolo && Context.Instances.Num() == 1 ? Context.Instances[0] : nullptr;
2105   Объявляет — FNiagaraDataBuffer& DestinationData = Context.DataSet.BeginSimulate();
2106   Вызывает DestinationData.Allocate(NumInstances)
2107   Вызывает DestinationData.SetNumInstances(NumInstances)
2110   Если (UpdateExecContext->Tick(Context.Instances[0], ENiagaraSimTarget::CPUSim) == false)
2112     Перебор — for (FNiagaraSystemInstance* SystemInst : Context.Instances)
2114       Вызывает SystemInst->SetActualExecutionState(ENiagaraExecutionState::Disabled)
2116     Вызывает Context.DataSet.EndSimulate()
2117     Завершает вызов без значения
2120   Ветка препроцессора — #if NIAGARA_SYSTEMSIMULATION_DEBUGGING
2121     Если ( NiagaraSystemSimulationLocal::DebugKillAllOnUpdate(Context) )
2123       Завершает вызов без значения
2128   Если (OrigNum > 0)
2130     Вызывает UpdateExecContext->BindSystemInstances(Context.Instances)
2131     Вызывает UpdateExecContext->BindData(0, Context.DataSet, 0, false)
2132     Вызывает UpdateExecContext->BindData(1, UpdateInstanceParameterDataSet, 0, false)
2134     Объявляет — FScriptExecutionConstantBufferTable UpdateConstantBufferTable;
2135     Вызывает BuildConstantBufferTable(Context.Instances[0]->GetGlobalParameters(), UpdateExecContext, UpdateConstantBufferTable)
2137     Вызывает UpdateExecContext->Execute(nullptr, Context.DeltaSeconds, OrigNum, UpdateConstantBufferTable)
2140   Если (GbDumpSystemData || Context.System->bDumpDebugSystemInfo)
2142     Вызывает UE_LOGF(LogNiagara, Log, "=== Updated %d Systems ===", NumInstances)
2143     Вызывает DestinationData.Dump(0, NumInstances, TEXT("System Data - Post Update"))
2144     Вызывает UpdateInstanceParameterDataSet.GetCurrentDataChecked().Dump(0, NumInstances, TEXT("Update Instance Parameter Data"))
2150   Если ( (SpawnNum > 0) && GNiagaraSystemSimulationUpdateOnSpawn)
2152     Вызывает UpdateExecContext->BindSystemInstances(Context.Instances)
2153     Вызывает UpdateExecContext->BindData(0, Context.DataSet, OrigNum, false)
2154     Вызывает UpdateExecContext->BindData(1, UpdateInstanceParameterDataSet, OrigNum, false)
2156     Объявляет — FNiagaraGlobalParameters UpdateOnSpawnParameters(Context.Instances[0]->GetGlobalParameters());
2157     Если (GNiagaraSystemSimulationUpdateOnSpawn == 1)
2159       Записывает в UpdateOnSpawnParameters.EngineDeltaTime значение 0.0001f
2160       Записывает в UpdateOnSpawnParameters.EngineInvDeltaTime значение 10000.0f
2163     Объявляет — FScriptExecutionConstantBufferTable UpdateConstantBufferTable;
2164     Вызывает BuildConstantBufferTable(UpdateOnSpawnParameters, UpdateExecContext, UpdateConstantBufferTable)
2166     Вызывает UpdateExecContext->Execute(nullptr, Context.DeltaSeconds, SpawnNum, UpdateConstantBufferTable)
2168     Если (GbDumpSystemData || Context.System->bDumpDebugSystemInfo)
2170       Вызывает UE_LOGF(LogNiagara, Log, "=== Spawn Updated %d Systems ===", SpawnNum)
2171       Вызывает DestinationData.Dump(OrigNum, SpawnNum, TEXT("System Data - Post Update (new systems)"))
2172       Вызывает UpdateInstanceParameterDataSet.GetCurrentDataChecked().Dump(OrigNum, SpawnNum, TEXT("Update Instance Parameter Data (new systems)"))
2176   Вызывает Context.DataSet.EndSimulate()
2178   Ветка препроцессора — #if NIAGARA_SYSTEM_CAPTURE
2179     Если (SoloSystemInstance && SoloSystemInstance->ShouldCaptureThisFrame())
2181       Объявляет — TSharedPtr<struct FNiagaraScriptDebuggerInfo, ESPMode::ThreadSafe> DebugInfo = SoloSystemInstance->GetActiveCaptureWrite(NAME_None, ENiagaraScriptUsage::SystemUpdateScript, FGuid());
2182       Если (DebugInfo)
2184         Вызывает Context.DataSet.CopyTo(DebugInfo->Frame)
2185         Записывает в DebugInfo->Parameters значение UpdateExecContext->Parameters
2186         Записывает в DebugInfo->bWritten значение true
2192 Вызывает check(Context.DataSet.GetCurrentDataChecked().GetNumInstances() == Context.Instances.Num())
```

<a id="sym-375425"></a>

## FNiagaraSystemSimulation::TransferSystemSimResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2195 · function

```
void FNiagaraSystemSimulation::TransferSystemSimResults(FNiagaraSystemSimulationTickContext & Context)
```

AST · строки 2195–2289

```
2197 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSystemSim_TransferResultsCNC)
2199 Если (Context.Instances.Num() == 0)
2201   Завершает вызов без значения
2204 Вызывает check(System != nullptr)
2205 Ветка препроцессора — #if STATS
2206   Вызывает System->GetStatData().AddStatCapture(TTuple<uint64, ENiagaraScriptUsage>((uint64)this, ENiagaraScriptUsage::SystemSpawnScript), GetSpawnExecutionContext()->ReportStats())
2207   Вызывает System->GetStatData().AddStatCapture(TTuple<uint64, ENiagaraScriptUsage>((uint64)this, ENiagaraScriptUsage::SystemUpdateScript), GetUpdateExecutionContext()->ReportStats())
2210 Объявляет — FNiagaraDataSetReaderInt32<ENiagaraExecutionState> SystemExecutionStateAccessor = System->GetSystemExecutionStateAccessor().GetReader(Context.DataSet);
2211 Объявляет — TConstArrayView<FNiagaraDataSetAccessor<ENiagaraExecutionState>> EmitterExecutionStateAccessors = System->GetEmitterExecutionStateAccessors();
2213 Цикл — for (int32 SystemIndex = 0; SystemIndex < Context.Instances.Num(); ++SystemIndex)
2215   Объявляет — FNiagaraSystemInstance* SystemInst = Context.Instances[SystemIndex];
2218   Объявляет — ENiagaraExecutionState ExecutionState = SystemExecutionStateAccessor.GetSafe(SystemIndex, ENiagaraExecutionState::Disabled);
2219   Вызывает SystemInst->SetActualExecutionState(ExecutionState)
2221   Если (!SystemInst->IsDisabled())
2224     Объявляет — TArrayView<FNiagaraEmitterInstanceRef> Emitters = SystemInst->GetEmitters();
2225     Цикл — for (int32 EmitterIdx = 0; EmitterIdx < Emitters.Num(); ++EmitterIdx)
2227       Объявляет — FNiagaraEmitterInstance& EmitterInstance = Emitters[EmitterIdx].Get();
2230       Если (EmitterInstance.IsComplete())
2232         Переходит к следующей итерации — continue;
2235       Вызывает check(Emitters.Num() > EmitterIdx)
2237       Вызывает DataSetToEmitterRendererParameters[EmitterIdx].DataSetToParameterStore(EmitterInstance.GetRendererBoundVariables(), Context.DataSet, SystemIndex)
2239       Если ( FNiagaraEmitterInstanceImpl* StatefulEmitter = EmitterInstance.AsStateful() )
2241         Объявляет — ENiagaraExecutionState State = EmitterExecutionStateAccessors[EmitterIdx].GetReader(Context.DataSet).GetSafe(SystemIndex, ENiagaraExecutionState::Disabled);
2242         Вызывает StatefulEmitter->SetExecutionState(State)
2244         Объявляет — TConstArrayView<FNiagaraDataSetAccessor<FNiagaraSpawnInfo>> EmitterSpawnInfoAccessors = System->GetEmitterSpawnInfoAccessors(EmitterIdx);
2245         Объявляет — TArray<FNiagaraSpawnInfo>& EmitterInstSpawnInfos = StatefulEmitter->GetSpawnInfo();
2246         Цикл — for (int32 SpawnInfoIdx = 0; SpawnInfoIdx < EmitterSpawnInfoAccessors.Num(); ++SpawnInfoIdx)
2248           Если (SpawnInfoIdx < EmitterInstSpawnInfos.Num())
2250             Записывает в EmitterInstSpawnInfos[SpawnInfoIdx] значение EmitterSpawnInfoAccessors[SpawnInfoIdx].GetReader(Context.DataSet).Get(SystemIndex)
2252           Иначе
2254             Вызывает ensure(SpawnInfoIdx < EmitterInstSpawnInfos.Num())
2260         Объявляет — FNiagaraScriptExecutionContext& SpawnContext = StatefulEmitter->GetSpawnExecutionContext();
2261         Вызывает DataSetToEmitterSpawnParameters[EmitterIdx].DataSetToParameterStore(SpawnContext.Parameters, Context.DataSet, SystemIndex)
2263         Объявляет — FNiagaraScriptExecutionContext& UpdateContext = StatefulEmitter->GetUpdateExecutionContext();
2264         Вызывает DataSetToEmitterUpdateParameters[EmitterIdx].DataSetToParameterStore(UpdateContext.Parameters, Context.DataSet, SystemIndex)
2266         Объявляет — FNiagaraComputeExecutionContext* GPUContext = StatefulEmitter->GetGPUContext();
2267         Если (GPUContext)
2269           Вызывает DataSetToEmitterGPUParameters[EmitterIdx].DataSetToParameterStore(GPUContext->CombinedParamStore, Context.DataSet, SystemIndex)
2272         Объявляет — TArrayView<FNiagaraScriptExecutionContext> EventContexts = StatefulEmitter->GetEventExecutionContexts();
2273         Цикл — for (int32 EventIdx = 0; EventIdx < EventContexts.Num(); ++EventIdx)
2275           Объявляет — FNiagaraScriptExecutionContext& EventContext = EventContexts[EventIdx];
2276           Если (DataSetToEmitterEventParameters[EmitterIdx].Num() > EventIdx)
2278             Вызывает DataSetToEmitterEventParameters[EmitterIdx][EventIdx].DataSetToParameterStore(EventContext.Parameters, Context.DataSet, SystemIndex)
2280           Иначе
2282             Вызывает UE_LOGF(LogNiagara, Log, "Skipping DataSetToEmitterEventParameters because EventIdx is out-of-bounds. %d of %d", EventIdx, DataSetToEmitterEventParameters[EmitterIdx].Num())
```

<a id="sym-375426"></a>

## FNiagaraSystemSimulation::RemoveInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2291 · function

```
void FNiagaraSystemSimulation::RemoveInstance(FNiagaraSystemInstance * Instance)
```

AST · строки 2291–2334

```
2293 Если (Instance->SystemInstanceIndex == INDEX_NONE)
2295   Завершает вызов без значения
2298 Вызывает check(IsInGameThread())
2299 Если (UNiagaraEffectType* FXType = EffectType.Get())
2301   Операция — --FXType->NumInstances
2305 Вызывает PendingTickGroupPromotions.RemoveSingleSwap(Instance)
2307 Если (System)
2309   Вызывает System->UnregisterActiveInstance()
2314 Если ( (Instance->SystemInstanceState == ENiagaraSystemInstanceState::Running) || (Instance->SystemInstanceState == ENiagaraSystemInstanceState::Spawning) )
2316   Вызывает WaitForConcurrentTickComplete()
2317   Вызывает Instance->WaitForConcurrentTickDoNotFinalize()
2321 Записывает в Instance->ConcurrentTickGraphEvent значение nullptr
2322 Записывает в Instance->ConcurrentTickBatchGraphEvent значение nullptr
2323 Вызывает Instance->FinalizeRef.ConditionalClear()
2326 Если (Instance->SystemInstanceState != ENiagaraSystemInstanceState::None)
2328   Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::None)
2331 Ветка препроцессора — #if NIAGARA_NAN_CHECKING
2332   Вызывает MainDataSet.CheckForNaNs()
```

<a id="sym-375427"></a>

## FNiagaraSystemSimulation::AddInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2336 · function

```
void FNiagaraSystemSimulation::AddInstance(FNiagaraSystemInstance * Instance)
```

AST · строки 2336–2360

```
2338 Вызывает check(IsInGameThread())
2339 Вызывает check(Instance->SystemInstanceIndex == INDEX_NONE)
2341 Вызывает WaitForConcurrentTickComplete()
2343 Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::PendingSpawn)
2345 Если (System)
2347   Вызывает System->RegisterActiveInstance()
2350 Если (UNiagaraEffectType* FXType = EffectType.Get())
2352   Операция — ++FXType->NumInstances
2353   Записывает в FXType->bNewSystemsSinceLastScalabilityUpdate значение true
2356 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Running).Num() == MainDataSet.GetCurrentDataChecked().GetNumInstances())
2359 Вызывает check(GetSystemInstances(ENiagaraSystemInstanceState::Paused).Num() == PausedDataSet.GetCurrentDataChecked().GetNumInstances())
```

<a id="sym-375428"></a>

## FNiagaraSystemSimulation::PauseInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2362 · function

```
void FNiagaraSystemSimulation::PauseInstance(FNiagaraSystemInstance * Instance)
```

AST · строки 2362–2382

```
2364 Вызывает check(IsInGameThread())
2367 Вызывает WaitForInstancesTickComplete()
2369 Если ( Instance->SystemInstanceState == ENiagaraSystemInstanceState::Running )
2371   Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::Paused)
2373 Иначе
2373   Если ( Instance->SystemInstanceState == ENiagaraSystemInstanceState::PendingSpawn )
2375     Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::PendingSpawnPaused)
2377   Иначе
2380     Вызывает check(Instance->SystemInstanceState == ENiagaraSystemInstanceState::None)
```

<a id="sym-375429"></a>

## FNiagaraSystemSimulation::UnpauseInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2384 · function

```
void FNiagaraSystemSimulation::UnpauseInstance(FNiagaraSystemInstance * Instance)
```

AST · строки 2384–2404

```
2386 Вызывает check(IsInGameThread())
2389 Вызывает WaitForInstancesTickComplete()
2391 Если (Instance->SystemInstanceState == ENiagaraSystemInstanceState::Paused)
2393   Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::Running)
2395 Иначе
2395   Если (Instance->SystemInstanceState == ENiagaraSystemInstanceState::PendingSpawnPaused)
2397     Вызывает SetInstanceState(Instance, ENiagaraSystemInstanceState::PendingSpawn)
2399   Иначе
2402     Вызывает check(Instance->SystemInstanceState == ENiagaraSystemInstanceState::None)
```

<a id="sym-375430"></a>

## FNiagaraSystemSimulation::InitParameterDataSetBindings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2406 · function

```
void FNiagaraSystemSimulation::InitParameterDataSetBindings(FNiagaraSystemInstance * SystemInst)
```

AST · строки 2406–2466

```
2412 Если (!bBindingsInitialized && SystemInst != nullptr)
2414   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Niagara_InitParameterDataSetBindings)
2416   Записывает в bBindingsInitialized значение true
2418   Вызывает SpawnInstanceParameterToDataSetBinding.Init(SpawnInstanceParameterDataSet, SystemInst->GetInstanceParameters())
2419   Вызывает UpdateInstanceParameterToDataSetBinding.Init(UpdateInstanceParameterDataSet, SystemInst->GetInstanceParameters())
2421   Объявляет — TArrayView<FNiagaraEmitterInstanceRef> Emitters = SystemInst->GetEmitters();
2422   Объявляет — const int32 EmitterCount = Emitters.Num();
2424   Вызывает DataSetToEmitterSpawnParameters.SetNum(EmitterCount)
2425   Вызывает DataSetToEmitterUpdateParameters.SetNum(EmitterCount)
2426   Вызывает DataSetToEmitterEventParameters.SetNum(EmitterCount)
2427   Вызывает DataSetToEmitterGPUParameters.SetNum(EmitterCount)
2428   Вызывает DataSetToEmitterRendererParameters.SetNum(EmitterCount)
2430   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterCount; ++EmitterIdx)
2432     Объявляет — FNiagaraEmitterInstance& EmitterInstance = Emitters[EmitterIdx].Get();
2433     Если (EmitterInstance.IsDisabled())
2435       Переходит к следующей итерации — continue;
2438     Вызывает DataSetToEmitterRendererParameters[EmitterIdx].Init(MainDataSet, EmitterInstance.GetRendererBoundVariables())
2440     Если (FNiagaraEmitterInstanceImpl* StatefulEmitter = EmitterInstance.AsStateful())
2442       Объявляет — FNiagaraScriptExecutionContext& SpawnContext = StatefulEmitter->GetSpawnExecutionContext();
2443       Вызывает DataSetToEmitterSpawnParameters[EmitterIdx].Init(MainDataSet, SpawnContext.Parameters)
2445       Объявляет — FNiagaraScriptExecutionContext& UpdateContext = StatefulEmitter->GetUpdateExecutionContext();
2446       Вызывает DataSetToEmitterUpdateParameters[EmitterIdx].Init(MainDataSet, UpdateContext.Parameters)
2448       Объявляет — FNiagaraComputeExecutionContext* GPUContext = StatefulEmitter->GetGPUContext();
2449       Если (GPUContext)
2451         Вызывает DataSetToEmitterGPUParameters[EmitterIdx].Init(MainDataSet, GPUContext->CombinedParamStore)
2454       Объявляет — TArrayView<FNiagaraScriptExecutionContext> EventContexts = StatefulEmitter->GetEventExecutionContexts();
2455       Объявляет — const int32 EventCount = EventContexts.Num();
2456       Вызывает DataSetToEmitterEventParameters[EmitterIdx].SetNum(EventCount)
2458       Цикл — for (int32 EventIdx = 0; EventIdx < EventCount; ++EventIdx)
2460         Объявляет — FNiagaraScriptExecutionContext& EventContext = EventContexts[EventIdx];
2461         Вызывает DataSetToEmitterEventParameters[EmitterIdx][EventIdx].Init(MainDataSet, EventContext.Parameters)
```

<a id="sym-375431"></a>

## FNiagaraSystemSimulation::GetCrashReporterTag

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2468 · function

```
const FString & FNiagaraSystemSimulation::GetCrashReporterTag() const
```

Границы Ctags · строки 2468–2478

```
2470 Если (CrashReporterTag.IsEmpty())
2472   Объявляет — UNiagaraSystem* Sys = GetSystem();
2473   Объявляет — const FString& AssetName = Sys ? Sys->GetFullName() : TEXT("nullptr");
2475   Записывает в CrashReporterTag значение FString::Printf(TEXT("SystemSimulation | System: %s | bSolo: %s |"), *AssetName, bIsSolo ? TEXT("true") : TEXT("false"))
2477 Возвращает CrashReporterTag
```

<a id="sym-375432"></a>

## FNiagaraConstantBufferToDataSetBinding::CopyToDataSets

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2480 · function

```
void FNiagaraConstantBufferToDataSetBinding::CopyToDataSets(const FNiagaraSystemCompiledData & CompiledData,const FNiagaraSystemInstance & SystemInstance,FNiagaraDataSet & SpawnDataSet,FNiagaraDataSet & UpdateDataSet,int32 DataSestInstanceIndex)
```

AST · строки 2480–2514

```
2488 Объявляет — const uint8* GlobalParameters = reinterpret_cast<const uint8*>(&SystemInstance.GetGlobalParameters());
2489 Вызывает ApplyOffsets(CompiledData.SpawnInstanceGlobalBinding, GlobalParameters, SpawnDataSet, DataSestInstanceIndex)
2490 Вызывает ApplyOffsets(CompiledData.UpdateInstanceGlobalBinding, GlobalParameters, UpdateDataSet, DataSestInstanceIndex)
2494 Объявляет — const uint8* SystemParameters = reinterpret_cast<const uint8*>(&SystemInstance.GetSystemParameters());
2495 Вызывает ApplyOffsets(CompiledData.SpawnInstanceSystemBinding, SystemParameters, SpawnDataSet, DataSestInstanceIndex)
2496 Вызывает ApplyOffsets(CompiledData.UpdateInstanceSystemBinding, SystemParameters, UpdateDataSet, DataSestInstanceIndex)
2500 Объявляет — const uint8* OwnerParameters = reinterpret_cast<const uint8*>(&SystemInstance.GetOwnerParameters());
2501 Вызывает ApplyOffsets(CompiledData.SpawnInstanceOwnerBinding, OwnerParameters, SpawnDataSet, DataSestInstanceIndex)
2502 Вызывает ApplyOffsets(CompiledData.UpdateInstanceOwnerBinding, OwnerParameters, UpdateDataSet, DataSestInstanceIndex)
2505 Объявляет — TConstArrayView<FNiagaraEmitterInstanceRef> Emitters = SystemInstance.GetEmitters();
2506 Объявляет — const int32 EmitterCount = FMath::Min(Emitters.Num(), CompiledData.SpawnInstanceEmitterBindings.Num());
2508 Цикл — for (int32 EmitterIdx = 0; EmitterIdx < EmitterCount; ++EmitterIdx)
2510   Объявляет — const uint8* EmitterParameters = reinterpret_cast<const uint8*>(&SystemInstance.GetEmitterParameters(EmitterIdx));
2511   Вызывает ApplyOffsets(CompiledData.SpawnInstanceEmitterBindings[EmitterIdx], EmitterParameters, SpawnDataSet, DataSestInstanceIndex)
2512   Вызывает ApplyOffsets(CompiledData.UpdateInstanceEmitterBindings[EmitterIdx], EmitterParameters, UpdateDataSet, DataSestInstanceIndex)
```

<a id="sym-375433"></a>

## FNiagaraConstantBufferToDataSetBinding::ApplyOffsets

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2516 · function

```
void FNiagaraConstantBufferToDataSetBinding::ApplyOffsets(const FNiagaraParameterDataSetBindingCollection & Offsets,const uint8 * SourceData,FNiagaraDataSet & DataSet,int32 DataSetInstanceIndex)
```

AST · строки 2516–2536

```
2522 Объявляет — FNiagaraDataBuffer& CurrBuffer = DataSet.GetDestinationDataChecked();
2524 Перебор — for (const auto& DataOffsets : Offsets.FloatOffsets)
2526   Объявляет — float* ParamPtr = (float*)(SourceData + DataOffsets.ParameterOffset);
2527   Объявляет — float* DataSetPtr = CurrBuffer.GetInstancePtrFloat(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
2528   Записывает в *DataSetPtr значение *ParamPtr
2530 Перебор — for (const auto& DataOffsets : Offsets.Int32Offsets)
2532   Объявляет — int32* ParamPtr = (int32*)(SourceData + DataOffsets.ParameterOffset);
2533   Объявляет — int32* DataSetPtr = CurrBuffer.GetInstancePtrInt32(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
2534   Записывает в *DataSetPtr значение *ParamPtr
```

<a id="sym-375434"></a>

## FNiagaraSystemSimulation::BuildConstantBufferTable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2539 · function

```
void FNiagaraSystemSimulation::BuildConstantBufferTable(const FNiagaraGlobalParameters & GlobalParameters,TUniquePtr<FNiagaraScriptExecutionContextBase> & ExecContext,FScriptExecutionConstantBufferTable & ConstantBufferTable) const
```

AST · строки 2539–2556

```
2544 Объявляет — const auto ScriptLiterals = ExecContext->GetScriptLiterals();
2546 Вызывает check(!ExecContext->HasInterpolationParameters)
2548 Объявляет — const auto& ExternalParameterData = ExecContext->Parameters.GetParameterDataArray();
2549 Объявляет — uint8* ExternalParameterBuffer = const_cast<uint8*>(ExternalParameterData.GetData());
2550 Объявляет — const uint32 ExternalParameterSize = ExecContext->Parameters.GetExternalParameterSize();
2552 Вызывает ConstantBufferTable.Reset(3)
2553 Вызывает ConstantBufferTable.AddTypedBuffer(GlobalParameters)
2554 Вызывает ConstantBufferTable.AddRawBuffer(ExternalParameterBuffer, ExternalParameterSize)
2555 Вызывает ConstantBufferTable.AddRawBuffer(ScriptLiterals.GetData(), ScriptLiterals.Num())
```

<a id="sym-375435"></a>

## FNiagaraSystemSimulation::GetGPUTickHandlingMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemSimulation.cpp, строка 2558 · function

```
ENiagaraGPUTickHandlingMode FNiagaraSystemSimulation::GetGPUTickHandlingMode() const
```

AST · строки 2558–2577

```
2560 Если (DispatchInterface && FNiagaraUtilities::AllowGPUParticles(DispatchInterface->GetShaderPlatform()) && System && System->HasAnyGPUEmitters())
2563   Объявляет — bool bGT = System->HasDIsWithPostSimulateTick() || GNiagaraSystemSimulationConcurrentGPUTickInit == 0;
2564   Объявляет — bool bBatched = GNiagaraSystemSimulationBatchGPUTickSubmit && !bIsSolo;
2566   Если (bGT)
2568     Возвращает bBatched ? ENiagaraGPUTickHandlingMode::GameThreadBatched : ENiagaraGPUTickHandlingMode::GameThread
2570   Иначе
2572     Возвращает bBatched ? ENiagaraGPUTickHandlingMode::ConcurrentBatched : ENiagaraGPUTickHandlingMode::Concurrent
2576 Возвращает ENiagaraGPUTickHandlingMode::None
```

<a id="sym-375436"></a>

## FNiagaraSystemStaticBuffers::~FNiagaraSystemStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemStaticBuffers.cpp, строка 6 · function

```
FNiagaraSystemStaticBuffers::~FNiagaraSystemStaticBuffers()
```

AST · строки 6–10

```
8 Вызывает check(IsInRenderingThread())
9 Вызывает GpuFloatBuffer.Release()
```

<a id="sym-375437"></a>

## FNiagaraSystemStaticBuffers::Finalize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemStaticBuffers.cpp, строка 12 · function

```
void FNiagaraSystemStaticBuffers::Finalize()
```

AST · строки 12–28

```
14 Вызывает check(bFinalized == false)
15 Записывает в bFinalized значение true
17 Если (GpuFloatResource.Num() > 0)
19   Вызывает ENQUEUE_RENDER_COMMAND(InitBuffers)( [this](FRHICommandListImmediate& RHICmdList) { check(GpuFloatBuffer.NumBytes == 0); GpuFloatBuffer.Initialize(RHICmdList, TEXT("NiagaraSystemStaticBuffers"), sizeof(float), GpuFloatResource.Num(), EPixelFormat::PF_R32_FLOAT, BUF_Static, &GpuFloatResource); } )
```

<a id="sym-375438"></a>

## FNiagaraSystemStaticBuffers::Finalize::__anon4ddf77ef0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemStaticBuffers.cpp, строка 21 · function

```
FNiagaraSystemStaticBuffers::Finalize::__anon4ddf77ef0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 21–25

```
20 Захват лямбды — [this]
22 Вызывает check(GpuFloatBuffer.NumBytes == 0)
24 Вызывает GpuFloatBuffer.Initialize(RHICmdList, TEXT("NiagaraSystemStaticBuffers"), sizeof(float), GpuFloatResource.Num(), EPixelFormat::PF_R32_FLOAT, BUF_Static, &GpuFloatResource)
```

<a id="sym-375439"></a>

## FNiagaraSystemStaticBuffers::AddCpuData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemStaticBuffers.cpp, строка 30 · function

```
uint32 FNiagaraSystemStaticBuffers::AddCpuData(TConstArrayView<float> InFloatData)
```

AST · строки 30–47

```
32 Вызывает check(bFinalized == false)
35 Цикл — for (int32 i = 0; i <= CpuFloatBuffer.Num() - InFloatData.Num(); ++i)
37   Если (FMemory::Memcmp(CpuFloatBuffer.GetData() + i, InFloatData.GetData(), InFloatData.Num() * sizeof(float)) == 0)
39     Возвращает i
44 Объявляет — const uint32 OutIndex = CpuFloatBuffer.AddUninitialized(InFloatData.Num());
45 Вызывает FMemory::Memcpy(CpuFloatBuffer.GetData() + OutIndex, InFloatData.GetData(), InFloatData.Num() * sizeof(float))
46 Возвращает OutIndex
```

<a id="sym-375440"></a>

## FNiagaraSystemStaticBuffers::AddGpuData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraSystemStaticBuffers.cpp, строка 49 · function

```
uint32 FNiagaraSystemStaticBuffers::AddGpuData(TConstArrayView<float> InFloatData)
```

AST · строки 49–66

```
51 Вызывает check(bFinalized == false)
54 Цикл — for (int32 i = 0; i <= GpuFloatResource.Num() - InFloatData.Num(); ++i)
56   Если (FMemory::Memcmp(GpuFloatResource.GetData() + i, InFloatData.GetData(), InFloatData.Num() * sizeof(float)) == 0)
58     Возвращает i
63 Объявляет — const uint32 OutIndex = GpuFloatResource.AddUninitialized(InFloatData.Num());
64 Вызывает FMemory::Memcpy(GpuFloatResource.GetData() + OutIndex, InFloatData.GetData(), InFloatData.Num() * sizeof(float))
65 Возвращает OutIndex
```

<a id="sym-375441"></a>

## NiagaraInsightsPrivate::BuildComponentName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 16 · function

```
void NiagaraInsightsPrivate::BuildComponentName(FNameBuilder & Builder,const UNiagaraComponent * Component)
```

AST · строки 16–42

```
18 Если (AActor* OwnerActor = Component->GetTypedOuter<AActor>())
20   Объявляет — FStringView ActorLabel = OwnerActor->GetActorLabelView();
21   Если (ActorLabel.IsEmpty())
23     Вызывает OwnerActor->GetFName().AppendString(Builder)
25   Иначе
27     Вызывает Builder.Append(ActorLabel)
29   Вызывает Builder.Append(TEXT("."))
31 Вызывает Component->GetFName().AppendString(Builder)
33 Если (UNiagaraSystem* System = Component->GetAsset())
35   Вызывает Builder.Append(TEXT(","))
36   Вызывает System->GetFName().AppendString(Builder)
38 Иначе
40   Вызывает Builder.Append(TEXT(",nullptr"))
```

<a id="sym-375442"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::Tick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 113 · function

```
bool NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::Tick()
```

AST · строки 113–145

```
115 Объявляет — const uint64 CaptureTime = FPlatformTime::Cycles64();
116 Вызывает FParticlePerfStatsManager::ForAllSystemStats( [&](TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats) { const FParticlePerfStats_GT& Stats_GT = Stats->GetGameThreadStats(); if (Stats_GT.NumInstances > 0) { if (const UNiagaraSystem* System = Cast<UNiagaraSystem>(WeakSystem.Get())) { FNameBuilder SystemNameBuilder; System->GetFName().ToString(SystemNameBuilder); UE_TRACE_LOG(NiagaraTrace, SystemPerformance_GT, NiagaraChannel) << SystemPerformance_GT.EventTime(CaptureTime) << SystemPerformance_GT.SystemName(SystemNameBuilder.ToString()) << SystemPerformance_GT.NumInstances(Stats_GT.NumInstances) << SystemPerformance_GT.TickGameThreadCycles(Stats_GT.TickGameThreadCycles) << SystemPerformance_GT.TickConcurrentCycles(Stats_GT.TickConcurrentCycles.Load(EMemoryOrder::Relaxed)) << SystemPerformance_GT.FinalizeCycles(Stats_GT.FinalizeCycles) << SystemPerformance_GT.EndOfFrameCycles(Stats_GT.EndOfFrameCycles.Load(EMemoryOrder::Relaxed)) << SystemPerformance_GT.ActivationCycles(Stats_GT.ActivationCycles.Load(EMemoryOrder::Relaxed)) << SystemPerformance_GT.WaitCycles(Stats_GT.WaitCycles) << SystemPerformance_GT.MemoryBytes(Stats_GT.MemoryBytes + Stats->MemoryKB_Asset.Get(0)) ; } } } )
144 Возвращает true
```

<a id="sym-375443"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::Tick::__anonc6aeef040102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 118 · function

```
NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::Tick::__anonc6aeef040102(TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 118–141

```
117 Захват лямбды — [&]
119 Объявляет — const FParticlePerfStats_GT& Stats_GT = Stats->GetGameThreadStats();
120 Если (Stats_GT.NumInstances > 0)
122   Если (const UNiagaraSystem* System = Cast<UNiagaraSystem>(WeakSystem.Get()))
124     Объявляет — FNameBuilder SystemNameBuilder;
125     Вызывает System->GetFName().ToString(SystemNameBuilder)
127     Операция — UE_TRACE_LOG(NiagaraTrace, SystemPerformance_GT, NiagaraChannel) << SystemPerformance_GT.EventTime(CaptureTime) << SystemPerformance_GT.SystemName(SystemNameBuilder.ToString()) << SystemPerformance_GT.NumInstances(Stats_GT.NumInstances) << SystemPerformance_GT.TickGameThreadCycles(Stats_GT.TickGameThreadCycles) << SystemPerformance_GT.TickConcurrentCycles(Stats_GT.TickConcurrentCycles.Load(EMemoryOrder::Relaxed)) << SystemPerformance_GT.FinalizeCycles(Stats_GT.FinalizeCycles) << SystemPerformance_GT.EndOfFrameCycles(Stats_GT.EndOfFrameCycles.Load(EMemoryOrder::Relaxed)) << SystemPerformance_GT.ActivationCycles(Stats_GT.ActivationCycles.Load(EMemoryOrder::Relaxed)) << SystemPerformance_GT.WaitCycles(Stats_GT.WaitCycles) << SystemPerformance_GT.MemoryBytes(Stats_GT.MemoryBytes + Stats->MemoryKB_Asset.Get(0))
```

<a id="sym-375444"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::TickRT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 147 · function

```
void NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::TickRT()
```

AST · строки 147–176

```
149 Объявляет — const uint64 CaptureTime = FPlatformTime::Cycles64();
150 Вызывает FParticlePerfStatsManager::ForAllSystemStats( [&](TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats) { const FParticlePerfStats_RT& Stats_RT = Stats->GetRenderThreadStats(); if (Stats_RT.NumInstances > 0) { if (const UNiagaraSystem* System = Cast<UNiagaraSystem>(WeakSystem.Get())) { FNameBuilder SystemNameBuilder; System->GetFName().ToString(SystemNameBuilder); const FParticlePerfStats_GPU& GPUStats = Stats->GetGPUStats(); UE_TRACE_LOG(NiagaraTrace, SystemPerformance_RT, NiagaraChannel) << SystemPerformance_RT.EventTime(CaptureTime) << SystemPerformance_RT.SystemName(SystemNameBuilder.ToString()) << SystemPerformance_RT.NumInstances(Stats_RT.NumInstances) << SystemPerformance_RT.RenderUpdateCycles(Stats_RT.RenderUpdateCycles) << SystemPerformance_RT.GetDynamicMeshElementsCycles(Stats_RT.GetDynamicMeshElementsCycles) << SystemPerformance_RT.GpuNumInstances(GPUStats.NumInstances) << SystemPerformance_RT.GpuTotalMicroseconds(GPUStats.TotalMicroseconds) ; } } } )
```

<a id="sym-375445"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::TickRT::__anonc6aeef040202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 152 · function

```
NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::TickRT::__anonc6aeef040202(TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 152–174

```
151 Захват лямбды — [&]
153 Объявляет — const FParticlePerfStats_RT& Stats_RT = Stats->GetRenderThreadStats();
154 Если (Stats_RT.NumInstances > 0)
156   Если (const UNiagaraSystem* System = Cast<UNiagaraSystem>(WeakSystem.Get()))
158     Объявляет — FNameBuilder SystemNameBuilder;
159     Вызывает System->GetFName().ToString(SystemNameBuilder)
161     Объявляет — const FParticlePerfStats_GPU& GPUStats = Stats->GetGPUStats();
163     Операция — UE_TRACE_LOG(NiagaraTrace, SystemPerformance_RT, NiagaraChannel) << SystemPerformance_RT.EventTime(CaptureTime) << SystemPerformance_RT.SystemName(SystemNameBuilder.ToString()) << SystemPerformance_RT.NumInstances(Stats_RT.NumInstances) << SystemPerformance_RT.RenderUpdateCycles(Stats_RT.RenderUpdateCycles) << SystemPerformance_RT.GetDynamicMeshElementsCycles(Stats_RT.GetDynamicMeshElementsCycles) << SystemPerformance_RT.GpuNumInstances(GPUStats.NumInstances) << SystemPerformance_RT.GpuTotalMicroseconds(GPUStats.TotalMicroseconds)
```

<a id="sym-375446"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsMemoryStats

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 178 · function

```
bool NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsMemoryStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–178

```
178 Возвращает true
```

<a id="sym-375447"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsWorldStats

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 179 · function

```
bool NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsWorldStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-375448"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsSystemStats

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 180 · function

```
bool NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsSystemStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-375449"></a>

## NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsComponentStats

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 181 · function

```
bool NiagaraInsightsPrivate::FNiagaraInsightsStatsListener::NeedsComponentStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–181

```
181 Возвращает false
```

<a id="sym-375450"></a>

## FNiagaraInsights::Update

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 188 · function

```
void FNiagaraInsights::Update()
```

AST · строки 188–208

```
190 Ветка препроцессора — #if WITH_PARTICLE_PERF_STATS
191   Если (IsChannelActive())
193     Если (NiagaraInsightsPrivate::GStatsListener == nullptr)
195       Записывает в NiagaraInsightsPrivate::GStatsListener значение MakeShared<NiagaraInsightsPrivate::FNiagaraInsightsStatsListener>()
196       Вызывает FParticlePerfStatsManager::AddListener(NiagaraInsightsPrivate::GStatsListener)
199   Иначе
201     Если (NiagaraInsightsPrivate::GStatsListener != nullptr)
203       Вызывает FParticlePerfStatsManager::RemoveListener(NiagaraInsightsPrivate::GStatsListener)
204       Записывает в NiagaraInsightsPrivate::GStatsListener значение nullptr
```

<a id="sym-375451"></a>

## FNiagaraInsights::IsChannelActive

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 210 · function

```
bool FNiagaraInsights::IsChannelActive()
```

Возвращает результат UE_TRACE_CHANNELEXPR_IS_ENABLED с аргументами NiagaraChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает UE_TRACE_CHANNELEXPR_IS_ENABLED(NiagaraChannel)
```

<a id="sym-375452"></a>

## FNiagaraInsights::NotifyComponentActivate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 215 · function

```
void FNiagaraInsights::NotifyComponentActivate(const UNiagaraComponent * Component,bool bReset,bool bIsScalabilityCull,bool bAwaitingActivationDueToNotReady)
```

AST · строки 215–231

```
217 Объявляет — using namespace NiagaraInsightsPrivate;
218 Если (IsChannelActive())
220   Объявляет — FNameBuilder SystemNameBuilder;
221   Вызывает NiagaraInsightsPrivate::BuildComponentName(SystemNameBuilder, Component)
223   Операция — UE_TRACE_LOG(NiagaraTrace, ComponentActivate, NiagaraChannel) << ComponentActivate.EventTime(FPlatformTime::Cycles64()) << ComponentActivate.ComponentName(SystemNameBuilder.ToString()) << ComponentActivate.bReset(bReset) << ComponentActivate.bIsScalabilityCull(bIsScalabilityCull) << ComponentActivate.bAwaitingActivationDueToNotReady(bAwaitingActivationDueToNotReady)
```

<a id="sym-375453"></a>

## FNiagaraInsights::NotifyComponentDeactivate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 233 · function

```
void FNiagaraInsights::NotifyComponentDeactivate(const UNiagaraComponent * Component,bool bImmediate,bool bIsScalabilityCull)
```

AST · строки 233–248

```
235 Объявляет — using namespace NiagaraInsightsPrivate;
236 Если (IsChannelActive())
238   Объявляет — FNameBuilder SystemNameBuilder;
239   Вызывает NiagaraInsightsPrivate::BuildComponentName(SystemNameBuilder, Component)
241   Операция — UE_TRACE_LOG(NiagaraTrace, ComponentDeactivate, NiagaraChannel) << ComponentDeactivate.EventTime(FPlatformTime::Cycles64()) << ComponentDeactivate.ComponentName(SystemNameBuilder.ToString()) << ComponentDeactivate.bImmediate(bImmediate) << ComponentDeactivate.bIsScalabilityCull(bIsScalabilityCull)
```

<a id="sym-375454"></a>

## FNiagaraInsights::NotifyComponentComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 250 · function

```
void FNiagaraInsights::NotifyComponentComplete(const UNiagaraComponent * Component,bool bExternalCompletion)
```

AST · строки 250–264

```
252 Объявляет — using namespace NiagaraInsightsPrivate;
253 Если (IsChannelActive())
255   Объявляет — FNameBuilder SystemNameBuilder;
256   Вызывает NiagaraInsightsPrivate::BuildComponentName(SystemNameBuilder, Component)
258   Операция — UE_TRACE_LOG(NiagaraTrace, ComponentComplete, NiagaraChannel) << ComponentComplete.EventTime(FPlatformTime::Cycles64()) << ComponentComplete.ComponentName(SystemNameBuilder.ToString()) << ComponentComplete.bExternalCompletion(bExternalCompletion)
```

<a id="sym-375455"></a>

## FNiagaraInsights::NotifyDataChannelPublish

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 266 · function

```
void FNiagaraInsights::NotifyDataChannelPublish(const FNiagaraDataChannelPublishRequest & Request,bool bGpuRequest)
```

AST с фрагментами · строки 266–284

```
268 Объявляет — using namespace NiagaraInsightsPrivate;
269 Если (IsChannelActive())
271   Операция — UE_TRACE_LOG(NiagaraTrace, DataChannelPublish, NiagaraChannel) << DataChannelPublish.EventTime(FPlatformTime::Cycles64()) #if WITH_NIAGARA_DEBUGGER << DataChannelPublish.SourceName(*Request.DebugSource) #endif << DataChannelPublish.bGpuRequest(bGpuRequest) << DataChannelPublish.bVisibleToGame(Request.bVisibleToGame) << DataChannelPublish.bVisibleToCPUSims(Request.bVisibleToCPUSims) << DataChannelPublish.bVisibleToGPUSims(Request.bVisibleToGPUSims) << DataChannelPublish.NumInstances(Request.Data.IsValid() ? Request.Data->GetNumInstances() : 0) << DataChannelPublish.NumInstanceAllocated(Request.Data.IsValid() ? Request.Data->GetNumInstancesAllocated() : 0)
```

<a id="sym-375456"></a>

## FNiagaraInsights::NotifyDataChannelWrite

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTrace.cpp, строка 286 · function

```
void FNiagaraInsights::NotifyDataChannelWrite(const UObject * DataChannel,const TCHAR * SourceName,int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

AST · строки 286–307

```
288 Объявляет — using namespace NiagaraInsightsPrivate;
289 Если (IsChannelActive())
291   Объявляет — FNameBuilder DataChannelName;
292   Если (DataChannel)
294     Вызывает DataChannel->GetFName().ToString(DataChannelName)
297   Операция — UE_TRACE_LOG(NiagaraTrace, DataChannelWrite, NiagaraChannel) << DataChannelWrite.EventTime(FPlatformTime::Cycles64()) << DataChannelWrite.DataChannelName(DataChannelName.ToString()) << DataChannelWrite.SourceName(SourceName ? SourceName : TEXT("")) << DataChannelWrite.NumInstances(Count) << DataChannelWrite.bVisibleToGame(bVisibleToGame) << DataChannelWrite.bVisibleToCPU(bVisibleToCPU) << DataChannelWrite.bVisibleToGPU(bVisibleToGPU)
```

<a id="sym-375457"></a>

## NiagaraTypeRegistryLocal::PluginUnmounted

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 46 · function

```
void NiagaraTypeRegistryLocal::PluginUnmounted(IPlugin & Plugin)
```

AST · строки 46–60

```
48 Объявляет — const FString MountedPath = Plugin.GetMountedAssetPath();
50 Если (GSuspendPluginUnmountCounter.load(std::memory_order_acquire) > 0)
52   Объявляет — FScopeLock Guard(&NiagaraTypeRegistryLocal::GPluginUnmountSync);
53   Вызывает NiagaraTypeRegistryLocal::GPluginMountPointsToUnmount.Add(MountedPath)
55 Иначе
58   Вызывает FNiagaraTypeRegistry::Get().InvalidateTypesByPath(MountedPath)
```

<a id="sym-375458"></a>

## FNiagaraTypeRegistryTLSProxy::FNiagaraTypeRegistryTLSProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 63 · function

```
FNiagaraTypeRegistryTLSProxy::FNiagaraTypeRegistryTLSProxy()
```

AST · строки 63–67

```
64 Инициализирует — : CallingThreadId(FPlatformTLS::GetCurrentThreadId())
66 Операция — ++NiagaraTypeRegistryLocal::RegistryProxyRefCount
```

<a id="sym-375459"></a>

## FNiagaraTypeRegistryTLSProxy::~FNiagaraTypeRegistryTLSProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 69 · function

```
FNiagaraTypeRegistryTLSProxy::~FNiagaraTypeRegistryTLSProxy()
```

AST · строки 69–76

```
71 Вызывает checkf(CallingThreadId == FPlatformTLS::GetCurrentThreadId(), TEXT("FNiagaraTypeRegistryTLSProxy destroyed from different thread (%x) from where it was constructed (%x)."), FPlatformTLS::GetCurrentThreadId(), CallingThreadId)
72 Если ((--NiagaraTypeRegistryLocal::RegistryProxyRefCount) == 0)
74   Вызывает NiagaraTypeRegistryLocal::RegistryProxyContents.Reset()
```

<a id="sym-375460"></a>

## FNiagaraTypeRegistry::GetDefaultDataInterfaceByName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 78 · function

```
UNiagaraDataInterfaceBase * FNiagaraTypeRegistry::GetDefaultDataInterfaceByName(const FString & DIClassName)
```

AST · строки 78–116

```
80 Объявляет — UClass* DIClass = nullptr;
82 Объявляет — FNiagaraTypeRegistry& Registry = Get();
83 Объявляет — UE::TReadScopeLock Lock(Registry.RegisteredTypesLock);
84 Перебор — for (const TUniquePtr<FNiagaraTypeDefinition>& TypePtr : Registry.RegisteredTypes)
86   Если (TypePtr.IsValid() && TypePtr->IsDataInterface())
88     Объявляет — UClass* FoundDIClass = TypePtr->GetClass();
89     Если (FoundDIClass && (FoundDIClass->GetName() == DIClassName || FoundDIClass->GetFullName() == DIClassName))
91       Записывает в DIClass значение FoundDIClass
92       Выходит из ближайшего цикла или switch — break;
99 Если (DIClass == nullptr)
101   Объявляет — FCoreRedirectObjectName OldObjName;
102   Записывает в OldObjName.ObjectName значение *DIClassName
103   Объявляет — FCoreRedirectObjectName NewObjName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, OldObjName);
104   Если (NewObjName.IsValid() && OldObjName != NewObjName)
106     Возвращает GetDefaultDataInterfaceByName(NewObjName.ObjectName.ToString())
110 Если (DIClass)
112   Возвращает CastChecked<UNiagaraDataInterfaceBase>(DIClass->GetDefaultObject(false))
115 Возвращает nullptr
```

<a id="sym-375461"></a>

## FNiagaraTypeRegistry::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 125 · function

```
void FNiagaraTypeRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 125–135

```
127 Объявляет — UE::TReadScopeLock Lock(RegisteredTypesLock);
128 Перебор — for (const TUniquePtr<FNiagaraTypeDefinition>& RegisteredType : RegisteredTypes)
130   Если (RegisteredType.IsValid())
132     Вызывает Collector.AddReferencedObject(RegisteredType->ClassStructOrEnum)
```

<a id="sym-375462"></a>

## FNiagaraTypeRegistry::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 137 · function

```
FString FNiagaraTypeRegistry::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraTypeRegistry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает TEXT("FNiagaraTypeRegistry")
```

<a id="sym-375463"></a>

## FNiagaraTypeRegistry::FNiagaraTypeRegistry

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 142 · function

```
FNiagaraTypeRegistry::FNiagaraTypeRegistry()
```

Выполняет присваивание NiagaraDebugVisHelper::GCoreTypeRegistrySingletonPtr из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–146

```
144 Записывает в NiagaraDebugVisHelper::GCoreTypeRegistrySingletonPtr значение this
```

<a id="sym-375464"></a>

## FNiagaraTypeRegistry::~FNiagaraTypeRegistry

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 148 · function

```
FNiagaraTypeRegistry::~FNiagaraTypeRegistry()
```

Выполняет присваивание NiagaraDebugVisHelper::GCoreTypeRegistrySingletonPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в NiagaraDebugVisHelper::GCoreTypeRegistrySingletonPtr значение nullptr
```

<a id="sym-375465"></a>

## FNiagaraTypeRegistry::Get

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 153 · function

```
FNiagaraTypeRegistry & FNiagaraTypeRegistry::Get()
```

Границы Ctags · строки 153–156

```
155 Возвращает TLazySingleton<FNiagaraTypeRegistry>::Get()
```

<a id="sym-375466"></a>

## FNiagaraTypeRegistry::Init

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 158 · function

```
void FNiagaraTypeRegistry::Init()
```

AST · строки 158–162

```
160 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
161 Записывает в NiagaraTypeRegistryLocal::PluginUnmountedHandle значение PluginManager.OnPluginUnmounted().AddStatic(NiagaraTypeRegistryLocal::PluginUnmounted)
```

<a id="sym-375467"></a>

## FNiagaraTypeRegistry::TearDown

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 164 · function

```
void FNiagaraTypeRegistry::TearDown()
```

AST · строки 164–170

```
166 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
167 Вызывает PluginManager.OnPluginUnmounted().Remove(NiagaraTypeRegistryLocal::PluginUnmountedHandle)
169 Вызывает TLazySingleton<FNiagaraTypeRegistry>::TearDown()
```

<a id="sym-375468"></a>

## FNiagaraTypeRegistry::SuspendPluginUnmount

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 172 · function

```
void FNiagaraTypeRegistry::SuspendPluginUnmount()
```

Передаёт управление NiagaraTypeRegistryLocal::GSuspendPluginUnmountCounter.fetch_add с аргументами 1, std::memory_order_acq_rel. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает NiagaraTypeRegistryLocal::GSuspendPluginUnmountCounter.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-375469"></a>

## FNiagaraTypeRegistry::ResumePluginUnmount

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 177 · function

```
void FNiagaraTypeRegistry::ResumePluginUnmount()
```

AST · строки 177–188

```
179 Если (NiagaraTypeRegistryLocal::GSuspendPluginUnmountCounter.fetch_sub(1, std::memory_order_acq_rel) == 1)
181   Объявляет — TArray<FString> LocalListOfPaths;
183   Объявляет — FScopeLock Guard(&NiagaraTypeRegistryLocal::GPluginUnmountSync);
184   Записывает в LocalListOfPaths значение MoveTemp(NiagaraTypeRegistryLocal::GPluginMountPointsToUnmount)
186   Вызывает InvalidateTypesByPaths(LocalListOfPaths)
```

<a id="sym-375470"></a>

## FNiagaraTypeRegistry::InvalidateTypesByPath

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 190 · function

```
void FNiagaraTypeRegistry::InvalidateTypesByPath(const FString & AssetPath)
```

Передаёт управление InvalidateTypesByPaths с аргументами {AssetPath}. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает InvalidateTypesByPaths({AssetPath})
```

<a id="sym-375471"></a>

## FNiagaraTypeRegistry::InvalidateTypesByPaths

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 195 · function

```
void FNiagaraTypeRegistry::InvalidateTypesByPaths(TConstArrayView<FString> AssetPaths)
```

AST · строки 195–280

```
197 Если (AssetPaths.IsEmpty())
199   Завершает вызов без значения
202 Объявляет — FNiagaraTypeRegistry& Registry = Get();
204 Если (!Registry.bModuleInitialized)
206   Завершает вызов без значения
209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NiagaraTypeRegistry_InvalidateTypesByPaths)
211 Объявляет — TArray<int32> TypesToInvalidate;
214 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
216 Объявляет — FNameBuilder RegistryTypeNameStr;
217 Объявляет — const int32 TypeCount = Registry.RegisteredSoftObjectPaths.Num();
218 Цикл — for (int32 TypeIt = 0; TypeIt < TypeCount; ++TypeIt)
220   Вызывает Registry.RegisteredSoftObjectPaths[TypeIt].GetLongPackageFName().ToString(RegistryTypeNameStr)
221   Объявляет — const FStringView RegistryTypeName = RegistryTypeNameStr.ToView();
222   Перебор — for (const FString& AssetPath : AssetPaths)
224     Если (RegistryTypeName.StartsWith(AssetPath))
226       Вызывает TypesToInvalidate.Add(TypeIt)
232 Если (!TypesToInvalidate.IsEmpty())
234   Операция — ++Registry.RegisteredTypesGeneration
236   Объявляет — TArray<FNiagaraTypeDefinition> InvalidatedTypes;
237   Вызывает InvalidatedTypes.Reserve(TypesToInvalidate.Num())
240   Объявляет — UE::TWriteScopeLock Lock(Registry.RegisteredTypesLock);
242   Перебор — for (int32 TypeToInvalidate : TypesToInvalidate)
244     Объявляет — TUniquePtr<FNiagaraTypeDefinition>& TypePtr = Registry.RegisteredTypes[TypeToInvalidate];
245     Вызывает InvalidatedTypes.Add(*TypePtr)
249     Вызывает TypePtr->Invalidate()
253   Ветка препроцессора — #if DO_ENSURE
255     Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
257     Перебор — for (const FNiagaraTypeDefinition& TypeToRemove : InvalidatedTypes)
261       Вызывает ensure(!Registry.RegisteredUserVariableTypes.Contains(TypeToRemove))
262       Вызывает ensure(!Registry.RegisteredUserVariableTypes.Contains(TypeToRemove))
263       Вызывает ensure(!Registry.RegisteredSystemVariableTypes.Contains(TypeToRemove))
264       Вызывает ensure(!Registry.RegisteredEmitterVariableTypes.Contains(TypeToRemove))
265       Вызывает ensure(!Registry.RegisteredParticleVariableTypes.Contains(TypeToRemove))
266       Вызывает ensure(!Registry.RegisteredParamTypes.Contains(TypeToRemove))
267       Вызывает ensure(!Registry.RegisteredPayloadTypes.Contains(TypeToRemove))
268       Вызывает ensure(!Registry.RegisteredUserDefinedTypes.Contains(TypeToRemove))
269       Вызывает ensure(!Registry.RegisteredNumericTypes.Contains(TypeToRemove))
270       Вызывает ensure(!Registry.RegisteredIndexTypes.Contains(TypeToRemove))
```

<a id="sym-375472"></a>

## FNiagaraTypeRegistry::RegisterTypeInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 282 · function

```
int32 FNiagaraTypeRegistry::RegisterTypeInternal(const FNiagaraTypeDefinition & NewType)
```

AST · строки 282–379

```
284 Если (NiagaraTypeRegistryLocal::RegisteredTypeIndexCacheGeneration != RegisteredTypesGeneration)
286   Записывает в NiagaraTypeRegistryLocal::RegisteredTypeIndexCacheGeneration значение RegisteredTypesGeneration
287   Вызывает NiagaraTypeRegistryLocal::RegisteredTypeIndexCacheTLS.Reset()
290 Объявляет — const uint32 TypeHash = GetTypeHash(NewType);
291 Если (NewType.RegisteredTypeDefIndex == INDEX_NONE)
294   Если (const int32* ExistingIndex = NiagaraTypeRegistryLocal::RegisteredTypeIndexCacheTLS.Find(TypeHash))
296     Если (*ExistingIndex != INDEX_NONE)
299       Записывает в NewType.RegisteredTypeDefIndex значение *ExistingIndex
301       Возвращает NewType.RegisteredTypeDefIndex
308 Если (NewType.RegisteredTypeDefIndex == INDEX_NONE)
310   Объявляет — FReadScopeLock Lock(RegistrationLock);
311   Если (const int32* ExistingIndex = RegisteredTypeIndexMap.Find(TypeHash))
313     Записывает в NewType.RegisteredTypeDefIndex значение *ExistingIndex
319 Если (NewType.RegisteredTypeDefIndex != INDEX_NONE)
321   Если (NewType.IsValid())
323     Объявляет — bool bNeedsRegistration = false;
326     Объявляет — UE::TReadScopeLock ReadLock(RegisteredTypesLock);
327     Если (ensure(RegisteredTypes.IsValidIndex(NewType.RegisteredTypeDefIndex)))
329       Объявляет — const FNiagaraTypeDefinition& OldType = *RegisteredTypes[NewType.RegisteredTypeDefIndex];
330       Записывает в bNeedsRegistration значение !OldType.IsValid()
331       Вызывает checkf(bNeedsRegistration || (NewType == OldType), TEXT("bNeedsRegistration: %d, NewType: %s, OldType: %s NewTypeHash: %x OldTypeHash: %x"), bNeedsRegistration, *NewType.GetNameText().ToString(), *OldType.GetNameText().ToString(), TypeHash, GetTypeHash(OldType) )
342     Если (bNeedsRegistration)
344       Объявляет — UE::TWriteScopeLock Lock(RegisteredTypesLock);
345       Если (ensure(RegisteredTypes.IsValidIndex(NewType.RegisteredTypeDefIndex)))
347         Записывает в *RegisteredTypes[NewType.RegisteredTypeDefIndex] значение NewType
352 Иначе
357   Объявляет — UE::TWriteScopeLock Lock(RegisteredTypesLock);
358   Записывает в NewType.RegisteredTypeDefIndex значение RegisteredTypes.IndexOfByPredicate([NewType](const TUniquePtr<FNiagaraTypeDefinition>& InDef) {return *InDef.Get() == NewType; })
359   Если (NewType.RegisteredTypeDefIndex == INDEX_NONE)
361     Записывает в NewType.RegisteredTypeDefIndex значение RegisteredTypes.Num()
362     Вызывает RegisteredTypes.Add(MakeUnique<FNiagaraTypeDefinition>(NewType))
367   Объявляет — FRWScopeLock Lock(RegistrationLock, SLT_Write);
368   Если (!RegisteredTypeIndexMap.Contains(TypeHash))
370     Вызывает RegisteredSoftObjectPaths.Emplace(NewType.ClassStructOrEnum)
371     Вызывает RegisteredTypeIndexMap.Add(TypeHash, NewType.RegisteredTypeDefIndex)
376 Вызывает NiagaraTypeRegistryLocal::RegisteredTypeIndexCacheTLS.Add(TypeHash, NewType.RegisteredTypeDefIndex)
378 Возвращает NewType.RegisteredTypeDefIndex
```

<a id="sym-375473"></a>

## FNiagaraTypeRegistry::RegisterTypeInternal::__anon0a84a6b00102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 358 · function

```
FNiagaraTypeRegistry::RegisterTypeInternal::__anon0a84a6b00102(const TUniquePtr<FNiagaraTypeDefinition>& InDef)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [NewType]
358 Возвращает *InDef.Get() == NewType
```

<a id="sym-375474"></a>

## FNiagaraTypeRegistry::GetRegisteredType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 381 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeRegistry::GetRegisteredType(int32 TypeIndex) const
```

Границы Ctags · строки 381–421

```
383 Если (TypeIndex != INDEX_NONE)
386   Если (NiagaraTypeRegistryLocal::RegistryProxyRefCount && NiagaraTypeRegistryLocal::RegistryProxyContents.IsValidIndex(TypeIndex))
388     Объявляет — const FNiagaraTypeDefinition& ProxyTypeDefinition = NiagaraTypeRegistryLocal::RegistryProxyContents[TypeIndex];
389     Если (ProxyTypeDefinition.IsValid())
391       Возвращает ProxyTypeDefinition
395   Объявляет — const FNiagaraTypeRegistry& Registry = FNiagaraTypeRegistry::Get();
396   Объявляет — UE::TReadScopeLock Lock(Registry.RegisteredTypesLock);
398   Если (Registry.RegisteredTypes.IsValidIndex(TypeIndex))
400     Объявляет — const TUniquePtr<FNiagaraTypeDefinition>& RegisteredType = Registry.RegisteredTypes[TypeIndex];
403     Если (RegisteredType.IsValid() && RegisteredType->IsValid())
405       Если (NiagaraTypeRegistryLocal::RegistryProxyRefCount)
407         Если (!NiagaraTypeRegistryLocal::RegistryProxyContents.IsValidIndex(TypeIndex))
409           Вызывает NiagaraTypeRegistryLocal::RegistryProxyContents.SetNum(TypeIndex + 1)
411         Записывает в NiagaraTypeRegistryLocal::RegistryProxyContents[TypeIndex] значение *RegisteredType
414       Возвращает *RegisteredType
419 Объявляет — static FNiagaraTypeDefinition Dummy;
420 Возвращает Dummy
```

<a id="sym-375475"></a>

## FNiagaraTypeRegistry::GetRegisteredTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 423 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredTypes()
```

AST · строки 423–444

```
425 Объявляет — FNiagaraTypeRegistry& Registry = Get();
427 Объявляет — TArray<FNiagaraTypeDefinition> Types;
430 Объявляет — UE::TReadScopeLock Lock(Registry.RegisteredTypesLock);
431 Вызывает Types.Reserve(Registry.RegisteredTypes.Num())
432 Вызывает Algo::TransformIf(Registry.RegisteredTypes, Types, [](const TUniquePtr<FNiagaraTypeDefinition>& TypePtr) -> bool { return TypePtr.IsValid() && TypePtr->IsValid(); }, [](const TUniquePtr<FNiagaraTypeDefinition>& TypePtr) -> FNiagaraTypeDefinition { return *TypePtr; })
443 Возвращает Types
```

<a id="sym-375476"></a>

## FNiagaraTypeRegistry::GetRegisteredTypes::__anon0a84a6b00202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 434 · function

```
bool FNiagaraTypeRegistry::GetRegisteredTypes::__anon0a84a6b00202(const TUniquePtr<FNiagaraTypeDefinition>& TypePtr)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — []
435 Возвращает TypePtr.IsValid() && TypePtr->IsValid()
```

<a id="sym-375477"></a>

## FNiagaraTypeRegistry::GetRegisteredTypes::__anon0a84a6b00302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 438 · function

```
FNiagaraTypeDefinition FNiagaraTypeRegistry::GetRegisteredTypes::__anon0a84a6b00302(const TUniquePtr<FNiagaraTypeDefinition>& TypePtr)
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — []
439 Возвращает *TypePtr
```

<a id="sym-375478"></a>

## FNiagaraTypeRegistry::GetRegisteredUserVariableTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 446 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredUserVariableTypes()
```

AST · строки 446–458

```
448 Объявляет — FNiagaraTypeRegistry& Registry = Get();
450 Объявляет — TArray<FNiagaraTypeDefinition> Types;
453 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
454 Записывает в Types значение Registry.RegisteredUserVariableTypes
457 Возвращает Types
```

<a id="sym-375479"></a>

## FNiagaraTypeRegistry::GetRegisteredSystemVariableTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 460 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredSystemVariableTypes()
```

AST · строки 460–472

```
462 Объявляет — FNiagaraTypeRegistry& Registry = Get();
464 Объявляет — TArray<FNiagaraTypeDefinition> Types;
467 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
468 Записывает в Types значение Registry.RegisteredSystemVariableTypes
471 Возвращает Types
```

<a id="sym-375480"></a>

## FNiagaraTypeRegistry::GetRegisteredEmitterVariableTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 474 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredEmitterVariableTypes()
```

AST · строки 474–486

```
476 Объявляет — FNiagaraTypeRegistry& Registry = Get();
478 Объявляет — TArray<FNiagaraTypeDefinition> Types;
481 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
482 Записывает в Types значение Registry.RegisteredEmitterVariableTypes
485 Возвращает Types
```

<a id="sym-375481"></a>

## FNiagaraTypeRegistry::GetRegisteredParticleVariableTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 488 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredParticleVariableTypes()
```

AST · строки 488–500

```
490 Объявляет — FNiagaraTypeRegistry& Registry = Get();
492 Объявляет — TArray<FNiagaraTypeDefinition> Types;
495 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
496 Записывает в Types значение Registry.RegisteredParticleVariableTypes
499 Возвращает Types
```

<a id="sym-375482"></a>

## FNiagaraTypeRegistry::GetRegisteredParameterTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 502 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredParameterTypes()
```

AST · строки 502–514

```
504 Объявляет — FNiagaraTypeRegistry& Registry = Get();
506 Объявляет — TArray<FNiagaraTypeDefinition> Types;
509 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
510 Записывает в Types значение Registry.RegisteredParamTypes
513 Возвращает Types
```

<a id="sym-375483"></a>

## FNiagaraTypeRegistry::GetRegisteredPayloadTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 516 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredPayloadTypes()
```

AST · строки 516–528

```
518 Объявляет — FNiagaraTypeRegistry& Registry = Get();
520 Объявляет — TArray<FNiagaraTypeDefinition> Types;
523 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
524 Записывает в Types значение Registry.RegisteredPayloadTypes
527 Возвращает Types
```

<a id="sym-375484"></a>

## FNiagaraTypeRegistry::GetUserDefinedTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 530 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetUserDefinedTypes()
```

AST · строки 530–542

```
532 Объявляет — FNiagaraTypeRegistry& Registry = Get();
534 Объявляет — TArray<FNiagaraTypeDefinition> Types;
537 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
538 Записывает в Types значение Registry.RegisteredUserDefinedTypes
541 Возвращает Types
```

<a id="sym-375485"></a>

## FNiagaraTypeRegistry::GetNumericTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 544 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetNumericTypes()
```

AST · строки 544–556

```
546 Объявляет — FNiagaraTypeRegistry& Registry = Get();
548 Объявляет — TArray<FNiagaraTypeDefinition> Types;
551 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
552 Записывает в Types значение Registry.RegisteredNumericTypes
555 Возвращает Types
```

<a id="sym-375486"></a>

## FNiagaraTypeRegistry::GetIndexTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 558 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetIndexTypes()
```

AST · строки 558–570

```
560 Объявляет — FNiagaraTypeRegistry& Registry = Get();
562 Объявляет — TArray<FNiagaraTypeDefinition> Types;
565 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
566 Записывает в Types значение Registry.RegisteredIndexTypes
569 Возвращает Types
```

<a id="sym-375487"></a>

## FNiagaraTypeRegistry::GetRegisteredTypeByName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 572 · function

```
TOptional<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredTypeByName(FName TypeName)
```

AST · строки 572–589

```
574 Объявляет — TOptional<FNiagaraTypeDefinition> Results;
576 Вызывает Get().ForAllSelectedRegisteredTypes( [TypeName](const FNiagaraTypeDefinition& TypeDef) -> bool { return (TypeDef.GetFName() == TypeName); }, [&Results](const FNiagaraTypeDefinition& TypeDef) -> bool { Results = TypeDef; return false; // continue } )
588 Возвращает Results
```

<a id="sym-375488"></a>

## FNiagaraTypeRegistry::GetRegisteredTypeByName::__anon0a84a6b00402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 578 · function

```
bool FNiagaraTypeRegistry::GetRegisteredTypeByName::__anon0a84a6b00402(const FNiagaraTypeDefinition& TypeDef)
```

Лямбда AST · строки 578–580

```
577 Захват лямбды — [TypeName]
579 Возвращает (TypeDef.GetFName() == TypeName)
```

<a id="sym-375489"></a>

## FNiagaraTypeRegistry::GetRegisteredTypeByName::__anon0a84a6b00502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 582 · function

```
bool FNiagaraTypeRegistry::GetRegisteredTypeByName::__anon0a84a6b00502(const FNiagaraTypeDefinition& TypeDef)
```

Лямбда AST · строки 582–585

```
581 Захват лямбды — [&Results]
583 Записывает в Results значение TypeDef
584 Возвращает false
```

<a id="sym-375490"></a>

## FNiagaraTypeRegistry::ClearUserDefinedRegistry

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 592 · function

```
void FNiagaraTypeRegistry::ClearUserDefinedRegistry()
```

AST · строки 592–611

```
594 Объявляет — FNiagaraTypeRegistry& Registry = Get();
596 Объявляет — FRWScopeLock Lock(Registry.RegistrationLock, SLT_Write);
598 Перебор — for (const FNiagaraTypeDefinition& Def : Registry.RegisteredUserDefinedTypes)
600   Вызывает Registry.RegisteredPayloadTypes.Remove(Def)
601   Вызывает Registry.RegisteredParamTypes.Remove(Def)
602   Вызывает Registry.RegisteredNumericTypes.Remove(Def)
603   Вызывает Registry.RegisteredIndexTypes.Remove(Def)
606 Вызывает Registry.RegisteredUserDefinedTypes.Empty()
```

<a id="sym-375491"></a>

## FNiagaraTypeRegistry::Register

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 613 · function

```
void FNiagaraTypeRegistry::Register(const FNiagaraTypeDefinition & NewType,bool bCanBeParameter,bool bCanBePayload,bool bIsUserDefined)
```

AST · строки 613–633

```
615 Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowUserVariable | ENiagaraTypeRegistryFlags::AllowSystemVariable | ENiagaraTypeRegistryFlags::AllowEmitterVariable;
619 Если (bCanBeParameter)
621   Обновляет Flags операцией |= с ENiagaraTypeRegistryFlags::AllowParameter
623 Если (bCanBePayload)
625   Обновляет Flags операцией |= с ENiagaraTypeRegistryFlags::AllowPayload
627 Если (bIsUserDefined)
629   Обновляет Flags операцией |= с ENiagaraTypeRegistryFlags::IsUserDefined
632 Вызывает Register(NewType, Flags)
```

<a id="sym-375492"></a>

## FNiagaraTypeRegistry::ProcessRegistryQueue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 635 · function

```
void FNiagaraTypeRegistry::ProcessRegistryQueue()
```

AST · строки 635–647

```
637 Объявляет — FNiagaraTypeRegistry& Registry = Get();
639 Объявляет — FRWScopeLock Lock(Registry.RegistrationLock, SLT_Write);
640 Записывает в Registry.bModuleInitialized значение true
642 Объявляет — FQueuedRegistryEntry Entry;
643 Цикл с условием — while (Registry.RegistryQueue.Dequeue(Entry))
645   Вызывает Register(Entry.NewType, Entry.Flags)
```

<a id="sym-375493"></a>

## FNiagaraTypeRegistry::Register

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 649 · function

```
void FNiagaraTypeRegistry::Register(const FNiagaraTypeDefinition & NewType,ENiagaraTypeRegistryFlags Flags)
```

AST · строки 649–718

```
651 Объявляет — FNiagaraTypeRegistry& Registry = Get();
653 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
654 Если (!Registry.bModuleInitialized)
658   Вызывает Registry.RegistryQueue.Enqueue({ NewType, Flags })
659   Завершает вызов без значения
663 Если (FNiagaraTypeHelper::IsLWCType(NewType))
666   Вызывает FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(NewType.GetScriptStruct()), FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Deny)
669 Вызывает Registry.RegisterTypeInternal(NewType)
672 Объявляет — FRWScopeLock Lock(Registry.RegistrationLock, SLT_Write);
673 Если (EnumHasAnyFlags(Flags, ENiagaraTypeRegistryFlags::AllowUserVariable))
675   Вызывает Registry.RegisteredUserVariableTypes.AddUnique(NewType)
678 Если (EnumHasAnyFlags(Flags, ENiagaraTypeRegistryFlags::AllowSystemVariable))
680   Вызывает Registry.RegisteredSystemVariableTypes.AddUnique(NewType)
683 Если (EnumHasAnyFlags(Flags, ENiagaraTypeRegistryFlags::AllowEmitterVariable))
685   Вызывает Registry.RegisteredEmitterVariableTypes.AddUnique(NewType)
688 Если (EnumHasAnyFlags(Flags, ENiagaraTypeRegistryFlags::AllowParticleVariable))
690   Вызывает Registry.RegisteredParticleVariableTypes.AddUnique(NewType)
693 Если (EnumHasAnyFlags(Flags, ENiagaraTypeRegistryFlags::AllowParameter))
695   Вызывает Registry.RegisteredParamTypes.AddUnique(NewType)
698 Если (EnumHasAnyFlags(Flags, ENiagaraTypeRegistryFlags::AllowPayload))
700   Вызывает Registry.RegisteredPayloadTypes.AddUnique(NewType)
703 Если (EnumHasAnyFlags(Flags, ENiagaraTypeRegistryFlags::IsUserDefined))
705   Вызывает Registry.RegisteredUserDefinedTypes.AddUnique(NewType)
708 Если (FNiagaraTypeDefinition::IsValidNumericInput(NewType))
710   Вызывает Registry.RegisteredNumericTypes.AddUnique(NewType)
713 Если (NewType.IsIndexType())
715   Вызывает Registry.RegisteredIndexTypes.AddUnique(NewType)
```

<a id="sym-375494"></a>

## FNiagaraTypeRegistry::IsStaticPossible

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 720 · function

```
bool FNiagaraTypeRegistry::IsStaticPossible(const FNiagaraTypeDefinition & InSrc)
```

AST · строки 720–742

```
722 Если (InSrc.IsStatic())
724   Возвращает true
727 Объявляет — FNiagaraTypeRegistry& Registry = Get();
729 Объявляет — bool bStaticTypeFound = false;
730 Вызывает Registry.ForAllSelectedRegisteredTypes( [&InSrc](const FNiagaraTypeDefinition& TypeDef) -> bool { return InSrc.IsSameBaseDefinition(TypeDef) && TypeDef.IsStatic(); }, [&bStaticTypeFound](const FNiagaraTypeDefinition& TypeDef) -> bool { bStaticTypeFound = true; return false; })
741 Возвращает bStaticTypeFound
```

<a id="sym-375495"></a>

## FNiagaraTypeRegistry::IsStaticPossible::__anon0a84a6b00602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 732 · function

```
bool FNiagaraTypeRegistry::IsStaticPossible::__anon0a84a6b00602(const FNiagaraTypeDefinition& TypeDef)
```

Лямбда AST · строки 732–734

```
731 Захват лямбды — [&InSrc]
733 Возвращает InSrc.IsSameBaseDefinition(TypeDef) && TypeDef.IsStatic()
```

<a id="sym-375496"></a>

## FNiagaraTypeRegistry::IsStaticPossible::__anon0a84a6b00702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 736 · function

```
bool FNiagaraTypeRegistry::IsStaticPossible::__anon0a84a6b00702(const FNiagaraTypeDefinition& TypeDef)
```

Лямбда AST · строки 736–739

```
735 Захват лямбды — [&bStaticTypeFound]
737 Записывает в bStaticTypeFound значение true
738 Возвращает false
```

<a id="sym-375497"></a>

## FNiagaraTypeRegistry::RegisterStructConverter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 744 · function

```
void FNiagaraTypeRegistry::RegisterStructConverter(const FNiagaraTypeDefinition & SourceType,const FNiagaraLwcStructConverter & StructConverter)
```

AST · строки 744–752

```
746 Объявляет — FNiagaraTypeRegistry& Registry = Get();
748 Объявляет — int32 TypeIndex = Registry.RegisterTypeInternal(SourceType);
750 Объявляет — FRWScopeLock Lock(Registry.RegistrationLock, SLT_Write);
751 Вызывает Registry.RegisteredStructConversionMap.Add(TypeIndex, StructConverter)
```

<a id="sym-375498"></a>

## FNiagaraTypeRegistry::GetStructConverter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 754 · function

```
FNiagaraLwcStructConverter FNiagaraTypeRegistry::GetStructConverter(const FNiagaraTypeDefinition & SourceType)
```

AST · строки 754–769

```
756 Объявляет — FNiagaraTypeRegistry& Registry = Get();
758 Объявляет — FReadScopeLock Lock(Registry.RegistrationLock);
759 Объявляет — const uint32 TypeHash = GetTypeHash(SourceType);
760 Если (const int32* TypeIndex = Registry.RegisteredTypeIndexMap.Find(TypeHash))
762   Если (FNiagaraLwcStructConverter* Converter = Registry.RegisteredStructConversionMap.Find(*TypeIndex))
764     Возвращает *Converter
768 Возвращает FNiagaraLwcStructConverter()
```

<a id="sym-375499"></a>

## FNiagaraTypeRegistry::GetTypeForStruct

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 771 · function

```
FNiagaraTypeDefinition FNiagaraTypeRegistry::GetTypeForStruct(UScriptStruct * InStruct)
```

AST · строки 771–789

```
773 Объявляет — FNiagaraTypeRegistry& Registry = Get();
775 Объявляет — FNiagaraTypeDefinition FoundType;
777 Вызывает Registry.ForAllSelectedRegisteredTypes( [InStruct](const FNiagaraTypeDefinition& TypeDef) -> bool { return TypeDef.GetStruct() && InStruct == TypeDef.GetStruct(); }, [&FoundType](const FNiagaraTypeDefinition& TypeDef) -> bool { FoundType = TypeDef; return false; })
788 Возвращает FoundType.IsValid() ? FoundType : FNiagaraTypeDefinition(InStruct)
```

<a id="sym-375500"></a>

## FNiagaraTypeRegistry::GetTypeForStruct::__anon0a84a6b00802

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 779 · function

```
bool FNiagaraTypeRegistry::GetTypeForStruct::__anon0a84a6b00802(const FNiagaraTypeDefinition& TypeDef)
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [InStruct]
780 Возвращает TypeDef.GetStruct() && InStruct == TypeDef.GetStruct()
```

<a id="sym-375501"></a>

## FNiagaraTypeRegistry::GetTypeForStruct::__anon0a84a6b00902

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypeRegistry.cpp, строка 783 · function

```
bool FNiagaraTypeRegistry::GetTypeForStruct::__anon0a84a6b00902(const FNiagaraTypeDefinition& TypeDef)
```

Лямбда AST · строки 783–786

```
782 Захват лямбды — [&FoundType]
784 Записывает в FoundType значение TypeDef
785 Возвращает false
```

<a id="sym-375502"></a>

## FNiagaraVariableBase::SetNamespacedName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 21 · function

```
void FNiagaraVariableBase::SetNamespacedName(const FString & InNamespace,FName InVariableName)
```

AST · строки 21–28

```
23 Объявляет — TStringBuilder<128> NameBuilder;
24 Вызывает NameBuilder.Append(InNamespace)
25 Вызывает NameBuilder.AppendChar(TEXT('.'))
26 Вызывает InVariableName.AppendString(NameBuilder)
27 Записывает в Name значение FName(NameBuilder)
```

<a id="sym-375503"></a>

## FNiagaraVariableBase::RemoveRootNamespace

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 30 · function

```
bool FNiagaraVariableBase::RemoveRootNamespace(const FStringView & ExpectedNamespace)
```

AST · строки 30–44

```
32 Объявляет — FNameBuilder NameString;
33 Вызывает Name.ToString(NameString)
35 Объявляет — FStringView NameStringView = NameString.ToView();
36 Если ( (NameStringView.Len() > ExpectedNamespace.Len() + 1) && (NameStringView[ExpectedNamespace.Len()] == '.') && NameStringView.StartsWith(ExpectedNamespace) )
38   Объявляет — FNameBuilder NewNameString;
39   Вызывает NewNameString.Append(NameStringView.Mid(ExpectedNamespace.Len() + 1))
40   Записывает в Name значение FName(FStringView(NewNameString))
41   Возвращает true
43 Возвращает false
```

<a id="sym-375504"></a>

## FNiagaraVariableBase::ReplaceRootNamespace

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 46 · function

```
bool FNiagaraVariableBase::ReplaceRootNamespace(const FStringView & ExpectedNamespace,const FStringView & NewNamespace)
```

AST · строки 46–61

```
48 Объявляет — FNameBuilder NameString;
49 Вызывает Name.ToString(NameString)
51 Объявляет — FStringView NameStringView = NameString.ToView();
52 Если ( (NameStringView.Len() > ExpectedNamespace.Len() + 1) && (NameStringView[ExpectedNamespace.Len()] == '.') && NameStringView.StartsWith(ExpectedNamespace) )
54   Объявляет — FNameBuilder NewNameString;
55   Вызывает NewNameString.Append(NewNamespace)
56   Вызывает NewNameString.Append(NameStringView.Mid(ExpectedNamespace.Len()))
57   Записывает в Name значение FName(FStringView(NewNameString))
58   Возвращает true
60 Возвращает false
```

<a id="sym-375505"></a>

## FNiagaraVariableBase::IsInExternalNamespace

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 63 · function

```
bool FNiagaraVariableBase::IsInExternalNamespace() const
```

AST · строки 63–76

```
65 Объявляет — const FNameBuilder NameString(Name);
66 Объявляет — const FStringView NameStringView(NameString);
68 Перебор — for (const FString& Namespace : { FNiagaraConstants::UserNamespaceString, FNiagaraConstants::ParameterCollectionNamespaceString })
70   Если ((NameStringView.Len() > Namespace.Len() + 1) && (NameStringView[Namespace.Len()] == '.') && NameStringView.StartsWith(Namespace))
72     Возвращает true
75 Возвращает false
```

<a id="sym-375506"></a>

## FNiagaraVariableBase::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 78 · function

```
bool FNiagaraVariableBase::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 78–90

```
80 Если (Tag.GetType().IsStruct(FNiagaraVariable::StaticStruct()->GetFName()))
82   Объявляет — FNiagaraVariable Var;
83   Вызывает FNiagaraVariable::StaticStruct()->SerializeItem(Slot, &Var, nullptr)
84   Записывает в Name значение Var.Name
85   Записывает в TypeDefHandle значение Var.TypeDefHandle
87   Возвращает true
89 Возвращает false
```

<a id="sym-375507"></a>

## FVersionedNiagaraEmitter::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 92 · function

```
FVersionedNiagaraEmitterData * FVersionedNiagaraEmitter::GetEmitterData() const
```

AST · строки 92–95

```
94 Возвращает Emitter ? Emitter->GetEmitterData(Version) : nullptr
```

<a id="sym-375508"></a>

## FVersionedNiagaraEmitter::ToWeakPtr

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 97 · function

```
FVersionedNiagaraEmitterWeakPtr FVersionedNiagaraEmitter::ToWeakPtr() const
```

Возвращает результат FVersionedNiagaraEmitterWeakPtr с аргументами Emitter, Version. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FVersionedNiagaraEmitterWeakPtr(Emitter, Version)
```

<a id="sym-375509"></a>

## FVersionedNiagaraEmitter::ToBase

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 102 · function

```
FVersionedNiagaraEmitterBase FVersionedNiagaraEmitter::ToBase() const
```

Возвращает результат FVersionedNiagaraEmitterBase с аргументами Emitter, Version. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FVersionedNiagaraEmitterBase(Emitter, Version)
```

<a id="sym-375510"></a>

## FVersionedNiagaraEmitterWeakPtr::FVersionedNiagaraEmitterWeakPtr

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 107 · function

```
FVersionedNiagaraEmitterWeakPtr::FVersionedNiagaraEmitterWeakPtr(UNiagaraEmitter * InEmitter,const FGuid & InVersion)
```

AST · строки 107–111

```
109 Записывает в Emitter значение InEmitter
110 Записывает в Version значение InVersion
```

<a id="sym-375511"></a>

## FVersionedNiagaraEmitterWeakPtr::IsValid

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 113 · function

```
bool FVersionedNiagaraEmitterWeakPtr::IsValid() const
```

AST · строки 113–116

```
115 Возвращает GetEmitterData() != nullptr
```

<a id="sym-375512"></a>

## FVersionedNiagaraEmitterWeakPtr::ResolveWeakPtr

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 118 · function

```
FVersionedNiagaraEmitter FVersionedNiagaraEmitterWeakPtr::ResolveWeakPtr() const
```

AST · строки 118–125

```
120 Если (Emitter.IsValid())
122   Возвращает FVersionedNiagaraEmitter(Emitter.Get(), Version)
124 Возвращает FVersionedNiagaraEmitter()
```

<a id="sym-375513"></a>

## FVersionedNiagaraEmitterWeakPtr::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 127 · function

```
FVersionedNiagaraEmitterData * FVersionedNiagaraEmitterWeakPtr::GetEmitterData() const
```

AST · строки 127–130

```
129 Возвращает ResolveWeakPtr().GetEmitterData()
```

<a id="sym-375514"></a>

## FVersionedNiagaraEmitterWeakPtr::ToWeakBase

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 132 · function

```
FVersionedNiagaraEmitterBaseWeakPtr FVersionedNiagaraEmitterWeakPtr::ToWeakBase() const
```

Возвращает результат FVersionedNiagaraEmitterBaseWeakPtr с аргументами Emitter, Version. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FVersionedNiagaraEmitterBaseWeakPtr(Emitter, Version)
```

<a id="sym-375515"></a>

## FNiagaraAssetVersion::CreateStableVersionGuid

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 137 · function

```
FGuid FNiagaraAssetVersion::CreateStableVersionGuid(UObject * Object)
```

AST · строки 137–156

```
139 Если (Object)
141   Объявляет — uint32 HashBuffer[]{ 0, 0, 0, 0 };
144   Объявляет — TStringBuilder<256> ObjectPathString;
145   Вызывает Object->GetPathName(nullptr, ObjectPathString)
147   Объявляет — FMD5 ObjectPathHash;
148   Вызывает ObjectPathHash.Update(reinterpret_cast<uint8*>(GetData(ObjectPathString)), ObjectPathString.Len() * sizeof(TCHAR))
149   Вызывает ObjectPathHash.Final(reinterpret_cast<uint8*>(&HashBuffer))
152   Возвращает FGuid(HashBuffer[0], HashBuffer[1], HashBuffer[2], HashBuffer[3])
155 Возвращает FGuid()
```

<a id="sym-375516"></a>

## FNiagaraLWCConverter::FNiagaraLWCConverter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 158 · function

```
FNiagaraLWCConverter::FNiagaraLWCConverter(FVector InSystemWorldPos)
```

Выполняет присваивание SystemWorldPos из InSystemWorldPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в SystemWorldPos значение InSystemWorldPos
```

<a id="sym-375517"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationVector

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 163 · function

```
FVector3f FNiagaraLWCConverter::ConvertWorldToSimulationVector(FVector WorldPosition) const
```

Возвращает результат FVector3f с аргументами WorldPosition - SystemWorldPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FVector3f(WorldPosition - SystemWorldPos)
```

<a id="sym-375518"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationPosition

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 168 · function

```
FNiagaraPosition FNiagaraLWCConverter::ConvertWorldToSimulationPosition(FVector WorldPosition) const
```

AST · строки 168–171

```
170 Возвращает FNiagaraPosition(ConvertWorldToSimulationVector(WorldPosition))
```

<a id="sym-375519"></a>

## FNiagaraLWCConverter::ConvertSimulationPositionToWorld

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 173 · function

```
FVector FNiagaraLWCConverter::ConvertSimulationPositionToWorld(FNiagaraPosition SimulationPosition) const
```

Возвращает результат ConvertSimulationVectorToWorld с аргументами SimulationPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает ConvertSimulationVectorToWorld(SimulationPosition)
```

<a id="sym-375520"></a>

## FNiagaraLWCConverter::ConvertSimulationVectorToWorld

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 178 · function

```
FVector FNiagaraLWCConverter::ConvertSimulationVectorToWorld(FVector3f SimulationPosition) const
```

AST · строки 178–181

```
180 Возвращает FVector(SimulationPosition) + SystemWorldPos
```

<a id="sym-375521"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 183 · function

```
FMatrix FNiagaraLWCConverter::ConvertWorldToSimulationMatrix(const FMatrix & Matrix) const
```

Возвращает результат Matrix.ConcatTranslation с аргументами -SystemWorldPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает Matrix.ConcatTranslation(-SystemWorldPos)
```

<a id="sym-375522"></a>

## FNiagaraLWCConverter::ConvertSimulationToWorldMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 188 · function

```
FMatrix FNiagaraLWCConverter::ConvertSimulationToWorldMatrix(const FMatrix & Matrix) const
```

Возвращает результат Matrix.ConcatTranslation с аргументами SystemWorldPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Matrix.ConcatTranslation(SystemWorldPos)
```

<a id="sym-375523"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationTransform

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 193 · function

```
FTransform3f FNiagaraLWCConverter::ConvertWorldToSimulationTransform(const FTransform & Transform) const
```

AST · строки 193–200

```
195 Объявляет — FTransform3f NewTransform;
196 Вызывает NewTransform.SetTranslation(FVector3f(Transform.GetTranslation() - SystemWorldPos))
197 Вызывает NewTransform.SetRotation(FQuat4f(Transform.GetRotation()))
198 Вызывает NewTransform.SetScale3D(FVector3f(Transform.GetScale3D()))
199 Возвращает NewTransform
```

<a id="sym-375524"></a>

## FNiagaraLWCConverter::ConvertSimulationToWorldTransform

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 202 · function

```
FTransform FNiagaraLWCConverter::ConvertSimulationToWorldTransform(const FTransform3f & Transform) const
```

AST · строки 202–209

```
204 Объявляет — FTransform NewTransform;
205 Вызывает NewTransform.SetTranslation(FVector(Transform.GetTranslation()) + SystemWorldPos)
206 Вызывает NewTransform.SetRotation(FQuat(Transform.GetRotation()))
207 Вызывает NewTransform.SetScale3D(FVector(Transform.GetScale3D()))
208 Возвращает NewTransform
```

<a id="sym-375525"></a>

## FNiagaraStructConversionStep::FNiagaraStructConversionStep

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 211 · function

```
FNiagaraStructConversionStep::FNiagaraStructConversionStep()
```

AST · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-375526"></a>

## FNiagaraStructConversionStep::FNiagaraStructConversionStep

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 215 · function

```
FNiagaraStructConversionStep::FNiagaraStructConversionStep(int32 InLWCBytes,int32 InLWCOffset,int32 InSimulationBytes,int32 InSimulationOffset,ENiagaraStructConversionType InConversionType)
```

AST · строки 215–218

```
216 Инициализирует — : LWCBytes(InLWCBytes), LWCOffset(InLWCOffset), SimulationBytes(InSimulationBytes), SimulationOffset(InSimulationOffset), ConversionType(InConversionType)
217 Пустое тело функции.
```

<a id="sym-375527"></a>

## FNiagaraStructConversionStep::CopyToSim

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 220 · function

```
void FNiagaraStructConversionStep::CopyToSim(const uint8 * LWCData,uint8 * SimulationData,int32 Count,int32 LWCStride,int32 SimulationStride) const
```

AST · строки 220–257

```
222 Если (ConversionType == ENiagaraStructConversionType::DoubleToFloat)
224   Вызывает checkf(LWCBytes == 8 && SimulationBytes == 4, TEXT("Wrong bytesizes for double->float conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
225   Вызывает CopyInternal<float, double>(SimulationData, SimulationStride, SimulationOffset, LWCData, LWCStride, LWCOffset, Count)
227 Иначе
227   Если (ConversionType == ENiagaraStructConversionType::Vector2)
229     Вызывает checkf(LWCBytes == 16 && SimulationBytes == 8, TEXT("Wrong bytesizes for Vector2 d->f conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
230     Вызывает CopyInternal<FVector2f, FVector2d>(SimulationData, SimulationStride, SimulationOffset, LWCData, LWCStride, LWCOffset, Count)
232   Иначе
232     Если (ConversionType == ENiagaraStructConversionType::Vector3)
234       Вызывает checkf(LWCBytes == 24 && SimulationBytes == 12, TEXT("Wrong bytesizes for Vector3 d->f conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
235       Вызывает CopyInternal<FVector3f, FVector>(SimulationData, SimulationStride, SimulationOffset, LWCData, LWCStride, LWCOffset, Count)
237     Иначе
237       Если (ConversionType == ENiagaraStructConversionType::Vector4)
239         Вызывает checkf(LWCBytes == 32 && SimulationBytes == 16, TEXT("Wrong bytesizes for Vector4 d->f conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
240         Вызывает CopyInternal<FVector4f, FVector4>(SimulationData, SimulationStride, SimulationOffset, LWCData, LWCStride, LWCOffset, Count)
242       Иначе
242         Если (ConversionType == ENiagaraStructConversionType::Quat)
244           Вызывает checkf(LWCBytes == 32 && SimulationBytes == 16, TEXT("Wrong bytesizes for Quat d->f conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
245           Вызывает CopyInternal<FQuat4f, FQuat4d>(SimulationData, SimulationStride, SimulationOffset, LWCData, LWCStride, LWCOffset, Count)
247         Иначе
249           Вызывает checkf(LWCBytes == SimulationBytes, TEXT("LWCBytes != TargetBytes: %i != %i"), LWCBytes, SimulationBytes)
250           Цикл — for (int32 i = 0; i < Count; ++i)
252             Объявляет — uint8* Dst = (SimulationData + i * SimulationStride) + SimulationOffset;
253             Объявляет — const uint8* Src = (LWCData + i * LWCStride) + LWCOffset;
254             Вызывает FMemory::Memcpy(Dst, Src, LWCBytes)
```

<a id="sym-375528"></a>

## FNiagaraStructConversionStep::CopyFromSim

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 259 · function

```
void FNiagaraStructConversionStep::CopyFromSim(uint8 * LWCData,const uint8 * SimulationData,int32 Count,int32 LWCStride,int32 SimulationStride) const
```

AST · строки 259–296

```
261 Если (ConversionType == ENiagaraStructConversionType::DoubleToFloat)
263   Вызывает checkf(LWCBytes == 8 && SimulationBytes == 4, TEXT("Wrong bytesizes for float->double conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
264   Вызывает CopyInternal<double, float>(LWCData, LWCStride, LWCOffset, SimulationData, SimulationStride, SimulationOffset, Count)
266 Иначе
266   Если (ConversionType == ENiagaraStructConversionType::Vector2)
268     Вызывает checkf(LWCBytes == 16 && SimulationBytes == 8, TEXT("Wrong bytesizes for Vector2 f->d conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
269     Вызывает CopyInternal<FVector2D, FVector2f>(LWCData, LWCStride, LWCOffset, SimulationData, SimulationStride, SimulationOffset, Count)
271   Иначе
271     Если (ConversionType == ENiagaraStructConversionType::Vector3)
273       Вызывает checkf(LWCBytes == 24 && SimulationBytes == 12, TEXT("Wrong bytesizes for Vector3 f->d conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
274       Вызывает CopyInternal<FVector, FVector3f>(LWCData, LWCStride, LWCOffset, SimulationData, SimulationStride, SimulationOffset, Count)
276     Иначе
276       Если (ConversionType == ENiagaraStructConversionType::Vector4)
278         Вызывает checkf(LWCBytes == 32 && SimulationBytes == 16, TEXT("Wrong bytesizes for Vector4 f->d conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
279         Вызывает CopyInternal<FVector4d, FVector4f>(LWCData, LWCStride, LWCOffset, SimulationData, SimulationStride, SimulationOffset, Count)
281       Иначе
281         Если (ConversionType == ENiagaraStructConversionType::Quat)
283           Вызывает checkf(LWCBytes == 32 && SimulationBytes == 16, TEXT("Wrong bytesizes for Quat f->d conversion: Source %i, Simulation %i"), LWCBytes, SimulationBytes)
284           Вызывает CopyInternal<FQuat4d, FQuat4f>(LWCData, LWCStride, LWCOffset, SimulationData, SimulationStride, SimulationOffset, Count)
286         Иначе
288           Вызывает checkf(LWCBytes == SimulationBytes, TEXT("LWCBytes != TargetBytes: %i != %i"), LWCBytes, SimulationBytes)
289           Цикл — for (int32 i = 0; i < Count; ++i)
291             Объявляет — uint8* Dst = (LWCData + i * LWCStride) + LWCOffset;
292             Объявляет — const uint8* Src = (SimulationData + i * SimulationStride) + SimulationOffset;
293             Вызывает FMemory::Memcpy(Dst, Src, LWCBytes)
```

<a id="sym-375529"></a>

## FNiagaraLwcStructConverter::ConvertDataToSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 298 · function

```
void FNiagaraLwcStructConverter::ConvertDataToSimulation(uint8 * DestinationData,const uint8 * SourceData,int32 Count) const
```

AST · строки 298–309

```
300 Если (IsValid() == false || Count == 0)
302   Завершает вызов без значения
305 Перебор — for (const FNiagaraStructConversionStep& ConversionStep : ConversionSteps)
307   Вызывает ConversionStep.CopyToSim(SourceData, DestinationData, Count, LWCSize, SWCSize)
```

<a id="sym-375530"></a>

## FNiagaraLwcStructConverter::ConvertDataFromSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 311 · function

```
void FNiagaraLwcStructConverter::ConvertDataFromSimulation(uint8 * DestinationData,const uint8 * SourceData,int32 Count) const
```

AST · строки 311–322

```
313 Если (IsValid() == false || Count == 0)
315   Завершает вызов без значения
318 Перебор — for (const FNiagaraStructConversionStep& ConversionStep : ConversionSteps)
320   Вызывает ConversionStep.CopyFromSim(DestinationData, SourceData, Count, LWCSize, SWCSize)
```

<a id="sym-375531"></a>

## FNiagaraLwcStructConverter::AddConversionStep

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 324 · function

```
void FNiagaraLwcStructConverter::AddConversionStep(int32 InSourceBytes,int32 InSourceOffset,int32 InSimulationBytes,int32 InSimulationOffset,ENiagaraStructConversionType ConversionType)
```

AST · строки 324–337

```
326 Вызывает check(InSourceBytes >= 0)
327 Вызывает check(InSourceOffset >= 0)
328 Вызывает check(InSimulationBytes >= 0)
329 Вызывает check(InSimulationOffset >= 0)
331 Вызывает ConversionSteps.Emplace(InSourceBytes, InSourceOffset, InSimulationBytes, InSimulationOffset, ConversionType)
335 Записывает в SWCSize значение InSimulationOffset + InSimulationBytes
336 Записывает в LWCSize значение InSourceOffset + InSourceBytes
```

<a id="sym-375532"></a>

## FNiagaraTypeHelper::ToString

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 352 · function

```
FString FNiagaraTypeHelper::ToString(const uint8 * ValueData,const UObject * StructOrEnum)
```

AST · строки 352–416

```
354 Объявляет — FString Ret;
355 Если (const UEnum* Enum = Cast<const UEnum>(StructOrEnum))
357   Записывает в Ret значение Enum->GetNameStringByValue(*reinterpret_cast<const int32*>(ValueData))
359 Иначе
359   Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(StructOrEnum))
361     Если (Struct == FNiagaraTypeDefinition::GetFloatStruct())
363       Обновляет Ret операцией += с FString::Printf(TEXT("%g "), *reinterpret_cast<const float*>(ValueData))
365     Иначе
365       Если (Struct == FNiagaraTypeDefinition::GetIntStruct())
367         Обновляет Ret операцией += с FString::Printf(TEXT("%d "), *reinterpret_cast<const int32*>(ValueData))
369       Иначе
369         Если (Struct == FNiagaraTypeDefinition::GetBoolStruct())
371           Объявляет — int32 Val = *reinterpret_cast<const int32*>(ValueData);
372           Обновляет Ret операцией += с Val == 0xFFFFFFFF ? (TEXT("True")) : (Val == 0x0 ? TEXT("False") : TEXT("Invalid"))
374         Иначе
376           Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
378             Объявляет — const FProperty* Property = *PropertyIt;
379             Объявляет — const uint8* PropPtr = ValueData + PropertyIt->GetOffset_ForInternal();
380             Если (Property->IsA(FFloatProperty::StaticClass()))
382               Обновляет Ret операцией += с FString::Printf(TEXT("%s: %g "), *Property->GetNameCPP(), *reinterpret_cast<const float*>(PropPtr))
384             Иначе
384               Если (Property->IsA(FDoubleProperty::StaticClass()))
386                 Обновляет Ret операцией += с FString::Printf(TEXT("%s: %g "), *Property->GetNameCPP(), *reinterpret_cast<const double*>(PropPtr))
388               Иначе
388                 Если (Property->IsA(FUInt16Property::StaticClass()))
390                   Объявляет — FFloat16 Val = *reinterpret_cast<const FFloat16*>(PropPtr);
391                   Обновляет Ret операцией += с FString::Printf(TEXT("%s: %f "), *Property->GetNameCPP(), Val.GetFloat())
393                 Иначе
393                   Если (Property->IsA(FIntProperty::StaticClass()))
395                     Обновляет Ret операцией += с FString::Printf(TEXT("%s: %d "), *Property->GetNameCPP(), *reinterpret_cast<const int32*>(PropPtr))
397                   Иначе
397                     Если (Property->IsA(FBoolProperty::StaticClass()))
399                       Объявляет — int32 Val = *reinterpret_cast<const int32*>(ValueData);
400                       Объявляет — FString BoolStr = Val == 0xFFFFFFFF ? (TEXT("True")) : (Val == 0x0 ? TEXT("False") : TEXT("Invalid"));
401                       Обновляет Ret операцией += с FString::Printf(TEXT("%s: %s "), *Property->GetNameCPP(), *BoolStr)
403                     Иначе
403                       Если (const FStructProperty* StructProp = CastFieldChecked<const FStructProperty>(Property))
405                         Обновляет Ret операцией += с FString::Printf(TEXT("%s: (%s) "), *Property->GetNameCPP(), *FNiagaraTypeHelper::ToString(PropPtr, StructProp->Struct))
407                       Иначе
409                         Вызывает check(false)
410                         Обновляет Ret операцией += с TEXT("Unknown Type")
415 Возвращает Ret
```

<a id="sym-375533"></a>

## BuildSWCStructure

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 418 · function

```
FNiagaraLwcStructConverter BuildSWCStructure(UScriptStruct * NewStruct,UScriptStruct * InStruct)
```

AST · строки 418–518

```
420 Объявляет — static UScriptStruct* Vector2fStruct = FNiagaraTypeDefinition::GetVec2Struct();
421 Объявляет — static UScriptStruct* Vector3fStruct = FNiagaraTypeDefinition::GetVec3Struct();
422 Объявляет — static UScriptStruct* Vector4fStruct = FNiagaraTypeDefinition::GetVec4Struct();
423 Объявляет — static UScriptStruct* Quat4fStruct = FNiagaraTypeDefinition::GetQuatStruct();
425 Объявляет — FNiagaraLwcStructConverter StructConverter;
426 Объявляет — int32 AlignedOffset = 0;
427 Объявляет — FProperty* LastProperty = nullptr;
428 Цикл — for (const FField* ChildProperty = InStruct->ChildProperties; ChildProperty; ChildProperty = ChildProperty->Next)
430   Объявляет — FProperty* NewProperty = nullptr;
431   Если (const FDoubleProperty* ChildAsDouble = CastField<const FDoubleProperty>(ChildProperty))
433     Записывает в AlignedOffset значение Align(AlignedOffset, ChildAsDouble->GetMinAlignment())
434     Записывает в NewProperty значение new FFloatProperty(NewStruct, ChildProperty->GetFName())
435     Вызывает StructConverter.AddConversionStep(ChildAsDouble->GetSize(), ChildAsDouble->GetOffset_ForInternal(), NewProperty->GetSize(), AlignedOffset, ENiagaraStructConversionType::DoubleToFloat)
437   Иначе
437     Если (const FStructProperty* ChildAsStruct = CastField<const FStructProperty>(ChildProperty))
439       Объявляет — FStructProperty* NewStructProperty = new FStructProperty(NewStruct, ChildProperty->GetFName());
440       Записывает в NewProperty значение NewStructProperty
442       Объявляет — FName StructName = ChildAsStruct->Struct->GetFName();
443       Объявляет — int32 OldPropertySize = ChildAsStruct->GetSize();
444       Объявляет — int32 OldPropertyOffset = ChildAsStruct->GetOffset_ForInternal();
445       Если ((StructName == NAME_Vector2d) || (StructName == NAME_Vector2D))
447         Записывает в NewStructProperty->Struct значение Vector2fStruct
448         Вызывает NewStructProperty->SetElementSize(Vector2fStruct->GetStructureSize())
449         Записывает в AlignedOffset значение Align(AlignedOffset, Vector2fStruct->GetMinAlignment())
450         Вызывает StructConverter.AddConversionStep(OldPropertySize, OldPropertyOffset, NewStructProperty->GetSize(), AlignedOffset, ENiagaraStructConversionType::Vector2)
452       Иначе
452         Если ((StructName == NAME_Vector3d) || (StructName == NAME_Vector))
454           Записывает в NewStructProperty->Struct значение Vector3fStruct
455           Вызывает NewStructProperty->SetElementSize(Vector3fStruct->GetStructureSize())
456           Записывает в AlignedOffset значение Align(AlignedOffset, Vector3fStruct->GetMinAlignment())
457           Вызывает StructConverter.AddConversionStep(OldPropertySize, OldPropertyOffset, NewStructProperty->GetSize(), AlignedOffset, ENiagaraStructConversionType::Vector3)
459         Иначе
459           Если ((StructName == NAME_Vector4d) || (StructName == NAME_Vector4))
461             Записывает в NewStructProperty->Struct значение Vector4fStruct
462             Вызывает NewStructProperty->SetElementSize(Vector4fStruct->GetStructureSize())
463             Записывает в AlignedOffset значение Align(AlignedOffset, Vector4fStruct->GetMinAlignment())
464             Вызывает StructConverter.AddConversionStep(OldPropertySize, OldPropertyOffset, NewStructProperty->GetSize(), AlignedOffset, ENiagaraStructConversionType::Vector4)
466           Иначе
466             Если ((StructName == NAME_Quat4d) || (StructName == NAME_Quat))
468               Записывает в NewStructProperty->Struct значение Quat4fStruct
469               Вызывает NewStructProperty->SetElementSize(Quat4fStruct->GetStructureSize())
470               Записывает в AlignedOffset значение Align(AlignedOffset, Quat4fStruct->GetMinAlignment())
471               Вызывает StructConverter.AddConversionStep(OldPropertySize, OldPropertyOffset, NewStructProperty->GetSize(), AlignedOffset, ENiagaraStructConversionType::Quat)
473             Иначе
475               Записывает в NewStructProperty->Struct значение ChildAsStruct->Struct
476               Вызывает NewStructProperty->SetElementSize(ChildAsStruct->Struct->GetStructureSize())
477               Записывает в AlignedOffset значение Align(AlignedOffset, ChildAsStruct->Struct->GetMinAlignment())
478               Вызывает StructConverter.AddConversionStep(OldPropertySize, OldPropertyOffset, NewStructProperty->GetSize(), AlignedOffset, ENiagaraStructConversionType::CopyOnly)
481     Иначе
481       Если ( ChildProperty->IsA(FFloatProperty::StaticClass()) || ChildProperty->IsA(FIntProperty::StaticClass()) || ChildProperty->IsA(FUInt32Property::StaticClass()) || ChildProperty->IsA(FEnumProperty::StaticClass()) || ChildProperty->IsA(FByteProperty::StaticClass()) || ChildProperty->IsA(FBoolProperty::StaticClass()))
489         Объявляет — const FProperty* OldProperty = CastField<const FProperty>(ChildProperty);
490         Записывает в NewProperty значение CastField<FProperty>(FField::Duplicate(ChildProperty, NewStruct, ChildProperty->GetFName()))
491         Записывает в AlignedOffset значение Align(AlignedOffset, OldProperty->GetMinAlignment())
492         Вызывает StructConverter.AddConversionStep(NewProperty->GetSize(), OldProperty->GetOffset_ForInternal(), NewProperty->GetSize(), AlignedOffset, ENiagaraStructConversionType::CopyOnly)
495   Если ( NewProperty == nullptr )
497     Вызывает UE_LOGF(LogNiagara, Fatal, "Unsupported property '%ls' in custom struct '%ls'", *InStruct->GetName(), *ChildProperty->GetName())
500   Ветка препроцессора — #if WITH_EDITORONLY_DATA
501     Вызывает FField::CopyMetaData(ChildProperty, NewProperty)
503   Если (LastProperty)
505     Записывает в LastProperty->Next значение NewProperty
506     Записывает в LastProperty->PropertyLinkNext значение NewProperty
508   Иначе
510     Записывает в NewStruct->PropertyLink значение NewProperty
511     Записывает в NewStruct->ChildProperties значение NewProperty
513   Записывает в LastProperty значение NewProperty
514   Обновляет AlignedOffset операцией += с NewProperty->GetSize()
517 Возвращает StructConverter
```

<a id="sym-375534"></a>

## FNiagaraTypeHelper::IsLWCStructure

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 520 · function

```
bool FNiagaraTypeHelper::IsLWCStructure(const UStruct * InStruct)
```

AST · строки 520–541

```
522 Цикл — for (const FField* ChildProperty = InStruct->ChildProperties; ChildProperty; ChildProperty = ChildProperty->Next)
524   Если (ChildProperty->IsA<FDoubleProperty>())
526     Возвращает true
528   Если ( const FStructProperty* ChildAsStruct = CastField<const FStructProperty>(ChildProperty) )
530     Объявляет — FName StructName = ChildAsStruct->Struct->GetFName();
531     Если ( (StructName == NAME_Vector2d) || (StructName == NAME_Vector2D) || (StructName == NAME_Vector3d) || (StructName == NAME_Vector) || (StructName == NAME_Vector4d) || (StructName == NAME_Vector4) || (StructName == NAME_Quat4d) || (StructName == NAME_Quat) )
536       Возвращает true
540 Возвращает false
```

<a id="sym-375535"></a>

## FNiagaraTypeHelper::IsConvertedSWCStructure

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 543 · function

```
bool FNiagaraTypeHelper::IsConvertedSWCStructure(const UStruct * InStruct)
```

AST · строки 543–565

```
545 Если (InStruct)
547   Объявляет — FNameBuilder StructName(InStruct->GetFName());
548   Если (!StructName.ToView().EndsWith(ConvertedSWCStructSuffix))
550     Возвращает false
555 Объявляет — FReadScopeLock ReadLock(RemapTableLock);
556 Цикл — for (auto It = RemapTable.CreateConstIterator(); It; ++It)
558   Если (It->Value.Struct.Get() == InStruct)
560     Возвращает true
564 Возвращает false
```

<a id="sym-375536"></a>

## FNiagaraTypeHelper::IsLWCType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 567 · function

```
bool FNiagaraTypeHelper::IsLWCType(const FNiagaraTypeDefinition & InType)
```

AST · строки 567–570

```
569 Возвращает InType.IsValid() && !InType.IsEnum() && !InType.IsUObject() && IsLWCStructure(InType.GetStruct())
```

<a id="sym-375537"></a>

## FNiagaraTypeHelper::TickTypeRemap

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 572 · function

```
void FNiagaraTypeHelper::TickTypeRemap()
```

AST · строки 572–594

```
574 Если (RemapTableDirty)
576   Объявляет — FWriteScopeLock WriteLock(RemapTableLock);
578   Цикл — for (auto it = RemapTable.CreateIterator(); it; ++it)
580     Объявляет — UScriptStruct* SrcScript = it->Key.Get();
581     Если (SrcScript == nullptr || it->Value.Get(SrcScript) == nullptr)
583       Объявляет — UScriptStruct* DstStruct = it->Value.Struct.Get();
584       Если (DstStruct && SrcScript != DstStruct)
586         Вызывает DstStruct->RemoveFromRoot()
588       Вызывает it.RemoveCurrent()
592   Записывает в RemapTableDirty значение false
```

<a id="sym-375538"></a>

## FNiagaraTypeHelper::GetSWCStruct

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 596 · function

```
UScriptStruct * FNiagaraTypeHelper::GetSWCStruct(UScriptStruct * LWCStruct)
```

AST · строки 596–692

```
599 Объявляет — UScriptStruct* SWCStruct = nullptr;
601 Объявляет — FReadScopeLock ReadLock(RemapTableLock);
602 Если ( FRemapEntry* RemapEntry = RemapTable.Find(LWCStruct) )
604   Записывает в SWCStruct значение RemapEntry->Get(LWCStruct)
605   Записывает в RemapTableDirty значение true
610 Если (SWCStruct == nullptr)
613   Объявляет — FWriteScopeLock WriteLock(RemapTableLock);
614   Если (FRemapEntry* RemapEntry = RemapTable.Find(LWCStruct))
616     Записывает в SWCStruct значение RemapEntry->Get(LWCStruct)
617     Записывает в RemapTableDirty значение true
620   Если (SWCStruct == nullptr)
622     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Niagara_GetSWCStruct)
625     Если (IsLWCStructure(LWCStruct))
628       Если (LWCStruct == FNiagaraDouble::StaticStruct())
630         Записывает в SWCStruct значение FNiagaraFloat::StaticStruct()
632       Иначе
632         Если (LWCStruct == GetVector2DDef().GetStruct())
634           Записывает в SWCStruct значение FNiagaraTypeDefinition::GetVec2Struct()
636         Иначе
636           Если (LWCStruct == GetVectorDef().GetStruct())
638             Записывает в SWCStruct значение FNiagaraTypeDefinition::GetVec3Struct()
640           Иначе
640             Если (LWCStruct == GetVector4Def().GetStruct())
642               Записывает в SWCStruct значение FNiagaraTypeDefinition::GetVec4Struct()
644             Иначе
644               Если (LWCStruct == GetQuatDef().GetStruct())
646                 Записывает в SWCStruct значение FNiagaraTypeDefinition::GetQuatStruct()
649               Иначе
651                 Объявляет — FName SWCName = FName(LWCStruct->GetName() + ConvertedSWCStructSuffix);
655                 Цикл — for (auto Iter = RemapTable.CreateIterator(); Iter; ++Iter)
657                   Объявляет — TWeakObjectPtr<UScriptStruct> ExistingStruct = Iter.Value().Struct;
658                   Если (ExistingStruct.IsValid() && ExistingStruct->GetFName() == SWCName)
660                     Записывает в SWCStruct значение ExistingStruct.Get()
661                     Вызывает Iter.RemoveCurrent()
662                     Записывает в RemapTableDirty значение true
663                     Выходит из ближайшего цикла или switch — break;
667                 Если (SWCStruct == nullptr)
669                   Записывает в SWCStruct значение NewObject<UScriptStruct>(GetTransientPackage(), SWCName, RF_NoFlags)
670                   Вызывает SWCStruct->AddToRoot()
672                 Объявляет — FNiagaraLwcStructConverter StructConverter = BuildSWCStructure(SWCStruct, LWCStruct);
673                 Объявляет — FNiagaraTypeDefinition LwcTypeDefinition = FNiagaraTypeRegistry::GetTypeForStruct(LWCStruct);
674                 Вызывает FNiagaraTypeRegistry::RegisterStructConverter(LwcTypeDefinition, StructConverter)
675                 Вызывает SWCStruct->Bind()
676                 Вызывает SWCStruct->PrepareCppStructOps()
677                 Вызывает SWCStruct->StaticLink(true)
680     Иначе
682       Записывает в SWCStruct значение LWCStruct
684     Объявляет — FRemapEntry& RemapEntry = RemapTable.Add(TWeakObjectPtr<UScriptStruct>(LWCStruct));
685     Записывает в RemapEntry.Struct значение SWCStruct
686     Ветка препроцессора — #if WITH_EDITORONLY_DATA
687       Записывает в RemapEntry.SerialNumber значение LWCStruct->FieldPathSerialNumber
691 Возвращает SWCStruct
```

<a id="sym-375539"></a>

## FNiagaraTypeHelper::GetLWCStruct

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 694 · function

```
UScriptStruct * FNiagaraTypeHelper::GetLWCStruct(UScriptStruct * SWCStruct)
```

AST · строки 694–713

```
696 Если (SWCStruct->GetOutermost() != GetTransientPackage())
698   Возвращает SWCStruct
701 Объявляет — FReadScopeLock ReadLock(RemapTableLock);
703 Цикл — for (auto It = RemapTable.CreateConstIterator(); It; ++It)
705   Объявляет — const FRemapEntry& RemapEntry = It.Value();
706   Если (RemapEntry.Struct.Get() == SWCStruct)
708     Возвращает It.Key().Get()
712 Возвращает nullptr
```

<a id="sym-375540"></a>

## FNiagaraTypeHelper::GetSWCType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 715 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSWCType(const FNiagaraTypeDefinition & InType)
```

AST · строки 715–727

```
717 Если (InType.IsEnum() || InType.IsUObject() || InType.IsDataInterface())
719   Возвращает InType
722 Если (IsLWCType(InType))
724   Возвращает FNiagaraTypeDefinition(FindNiagaraFriendlyTopLevelStruct(CastChecked<UScriptStruct>(InType.GetStruct()), ENiagaraStructConversion::Simulation))
726 Возвращает InType
```

<a id="sym-375541"></a>

## FNiagaraTypeHelper::GetLWCType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 729 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetLWCType(const FNiagaraTypeDefinition & InType)
```

AST · строки 729–769

```
731 Если (InType.IsEnum() || InType.IsUObject() || InType.IsDataInterface())
733   Возвращает InType
736 Вызывает InitLWCTypes()
737 Если (InType == FNiagaraTypeDefinition::GetFloatDef())
739   Возвращает DoubleDef
741 Иначе
741   Если (InType == FNiagaraTypeDefinition::GetVec2Def())
743     Возвращает Vector2DDef
745   Иначе
745     Если (InType == FNiagaraTypeDefinition::GetVec3Def())
747       Возвращает VectorDef
749     Иначе
749       Если (InType == FNiagaraTypeDefinition::GetVec4Def())
751         Возвращает Vector4Def
753       Иначе
753         Если (InType == FNiagaraTypeDefinition::GetQuatDef())
755           Возвращает QuatDef
758 Если (IsLWCType(InType))
760   Возвращает InType
763 Если (UScriptStruct* LWCStruct = GetLWCStruct(InType.GetScriptStruct()))
765   Возвращает FNiagaraTypeDefinition(LWCStruct, FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Allow)
768 Возвращает InType
```

<a id="sym-375542"></a>

## FNiagaraTypeHelper::InitLWCTypes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 771 · function

```
void FNiagaraTypeHelper::InitLWCTypes()
```

AST · строки 771–788

```
773 Если (Vector2DDef.IsValid() == false)
775   Объявляет — UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
776   Записывает в Vector2DDef значение FNiagaraTypeDefinition(FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Vector2D")), FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Allow)
777   Записывает в VectorDef значение FNiagaraTypeDefinition(FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Vector")), FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Allow)
778   Записывает в Vector4Def значение FNiagaraTypeDefinition(FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Vector4")), FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Allow)
779   Записывает в QuatDef значение FNiagaraTypeDefinition(FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Quat")), FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Allow)
780   Записывает в DoubleDef значение FNiagaraTypeDefinition(FNiagaraDouble::StaticStruct(), FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Allow)
782   Вызывает FNiagaraTypeRegistry::Register(Vector2DDef, ENiagaraTypeRegistryFlags::None)
783   Вызывает FNiagaraTypeRegistry::Register(VectorDef, ENiagaraTypeRegistryFlags::None)
784   Вызывает FNiagaraTypeRegistry::Register(Vector4Def, ENiagaraTypeRegistryFlags::None)
785   Вызывает FNiagaraTypeRegistry::Register(QuatDef, ENiagaraTypeRegistryFlags::None)
786   Вызывает FNiagaraTypeRegistry::Register(DoubleDef, ENiagaraTypeRegistryFlags::None)
```

<a id="sym-375543"></a>

## FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 790 · function

```
UScriptStruct * FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(UScriptStruct * InStruct,ENiagaraStructConversion StructConversion)
```

AST · строки 790–841

```
792 Если (!InStruct)
794   Возвращает nullptr
798 Если (InStruct->GetFName() == NAME_NiagaraDouble)
800   Возвращает FNiagaraTypeDefinition::GetFloatStruct()
803 Если (InStruct->GetFName() == NAME_Vector2D || InStruct->GetFName() == NAME_Vector2d)
805   Возвращает FNiagaraTypeDefinition::GetVec2Struct()
808 Если (InStruct->GetFName() == NAME_Vector || InStruct->GetFName() == NAME_Vector3d)
810   Возвращает FNiagaraTypeDefinition::GetVec3Struct()
813 Если (InStruct->GetFName() == NAME_Vector4 || InStruct->GetFName() == NAME_Vector4d)
815   Возвращает FNiagaraTypeDefinition::GetVec4Struct()
818 Если (InStruct->GetFName() == NAME_Quat || InStruct->GetFName() == NAME_Quat4d)
820   Возвращает FNiagaraTypeDefinition::GetQuatStruct()
823 Если (InStruct->GetFName() == NAME_NiagaraPosition)
825   Возвращает FNiagaraTypeDefinition::GetPositionStruct()
828 Если (InStruct->IsA<UNiagaraDataInterface>())
830   Возвращает InStruct
833 Если (StructConversion == ENiagaraStructConversion::UserFacing)
835   Возвращает InStruct
837 Вызывает check(StructConversion == ENiagaraStructConversion::Simulation)
840 Возвращает GetSWCStruct(InStruct)
```

<a id="sym-375544"></a>

## FNiagaraTypeHelper::IsNiagaraFriendlyTopLevelStruct

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 843 · function

```
bool FNiagaraTypeHelper::IsNiagaraFriendlyTopLevelStruct(UScriptStruct * InStruct,ENiagaraStructConversion StructConversion)
```

AST · строки 843–846

```
845 Возвращает FindNiagaraFriendlyTopLevelStruct(InStruct, StructConversion) == InStruct
```

<a id="sym-375545"></a>

## FNiagaraTypeLayoutInfo::GenerateLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 850 · function

```
void FNiagaraTypeLayoutInfo::GenerateLayoutInfo(const UScriptStruct * Struct)
```

AST · строки 850–865

```
852 Объявляет — int32 FloatCount = 0;
853 Объявляет — int32 Int32Count = 0;
854 Объявляет — int32 HalfCount = 0;
855 Вызывает GenerateLayoutInfoInternal(Struct, FloatCount, Int32Count, HalfCount, true)
856 Записывает в NumFloatComponents значение IntCastChecked<uint16>(FloatCount)
857 Записывает в NumInt32Components значение IntCastChecked<uint16>(Int32Count)
858 Записывает в NumHalfComponents значение IntCastChecked<uint16>(HalfCount)
860 Записывает в FloatCount значение 0
861 Записывает в Int32Count значение 0
862 Записывает в HalfCount значение 0
863 Вызывает ComponentsOffsets.SetNum(GetTotalComponents() * 2)
864 Вызывает GenerateLayoutInfoInternal(Struct, FloatCount, Int32Count, HalfCount, false)
```

<a id="sym-375546"></a>

## FNiagaraTypeLayoutInfo::GenerateLayoutInfoInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraTypes.cpp, строка 867 · function

```
void FNiagaraTypeLayoutInfo::GenerateLayoutInfoInternal(const UScriptStruct * Struct,int32 & FloatCount,int32 & Int32Count,int32 & HalfCount,bool bCountComponentsOnly,int32 BaseOffset)
```

AST · строки 867–910

```
869 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
871   Объявляет — const FProperty* Property = *PropertyIt;
872   Объявляет — const int32 PropOffset = BaseOffset + Property->GetOffset_ForInternal();
873   Если (Property->IsA(FFloatProperty::StaticClass()))
875     Если (bCountComponentsOnly == false)
877       Записывает в ComponentsOffsets[GetFloatArrayByteOffset() + FloatCount] значение PropOffset
878       Записывает в ComponentsOffsets[GetFloatArrayRegisterOffset() + FloatCount] значение FloatCount
880     Операция — ++FloatCount
882   Иначе
882     Если (Property->IsA(FUInt16Property::StaticClass()))
884       Если (bCountComponentsOnly == false)
886         Записывает в ComponentsOffsets[GetHalfArrayByteOffset() + HalfCount] значение PropOffset
887         Записывает в ComponentsOffsets[GetHalfArrayRegisterOffset() + HalfCount] значение HalfCount
889       Операция — ++HalfCount
891     Иначе
891       Если (Property->IsA(FIntProperty::StaticClass()) || Property->IsA(FBoolProperty::StaticClass()))
893         Если (bCountComponentsOnly == false)
895           Записывает в ComponentsOffsets[GetInt32ArrayByteOffset() + Int32Count] значение PropOffset
896           Записывает в ComponentsOffsets[GetInt32ArrayRegisterOffset() + Int32Count] значение Int32Count
898         Операция — ++Int32Count
901       Иначе
901         Если (const FStructProperty* StructProp = CastField<FStructProperty>(Property))
903           Вызывает GenerateLayoutInfoInternal(FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(StructProp->Struct, ENiagaraStructConversion::Simulation), FloatCount, Int32Count, HalfCount, bCountComponentsOnly, PropOffset)
905         Иначе
907           Вызывает checkf(false, TEXT("Property(%s) Class(%s) is not a supported type"), *Property->GetName(), *Property->GetClass()->GetName())
```

<a id="sym-375547"></a>

## FNiagaraUserRedirectionParameterStore::FNiagaraUserRedirectionParameterStore

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 9 · function

```
FNiagaraUserRedirectionParameterStore::FNiagaraUserRedirectionParameterStore()
```

AST · строки 9–12

```
9 Инициализирует — : FNiagaraParameterStore()
10 Пустое тело функции.
```

<a id="sym-375548"></a>

## FNiagaraUserRedirectionParameterStore::FNiagaraUserRedirectionParameterStore

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 14 · function

```
FNiagaraUserRedirectionParameterStore::FNiagaraUserRedirectionParameterStore(const FNiagaraParameterStore & Other)
```

AST · строки 14–17

```
16 Записывает в *this значение Other
```

<a id="sym-375549"></a>

## FNiagaraUserRedirectionParameterStore::operator =

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 19 · function

```
FNiagaraUserRedirectionParameterStore & FNiagaraUserRedirectionParameterStore::operator =(const FNiagaraParameterStore & Other)
```

Границы Ctags · строки 19–24

```
21 Вызывает Super::operator=(Other)
22 Вызывает RecreateRedirections()
23 Возвращает *this
```

<a id="sym-375550"></a>

## FNiagaraUserRedirectionParameterStore::IsUserParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 26 · function

```
bool FNiagaraUserRedirectionParameterStore::IsUserParameter(const FNiagaraVariableBase & InVar)
```

AST · строки 26–30

```
28 Объявляет — FNameBuilder VarName(InVar.GetName());
29 Возвращает VarName.ToView().StartsWith(TEXT("User."))
```

<a id="sym-375551"></a>

## FNiagaraUserRedirectionParameterStore::MakeUserVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 32 · function

```
void FNiagaraUserRedirectionParameterStore::MakeUserVariable(FNiagaraVariableBase & InVar)
```

AST · строки 32–43

```
34 Если (IsUserParameter(InVar))
36   Завершает вызов без значения
38 Объявляет — FNameBuilder DisplayName;
39 Вызывает DisplayName.Append(TEXT("User."))
40 Вызывает InVar.GetName().AppendString(DisplayName)
41 Вызывает InVar.SetName(FName(DisplayName))
42 Завершает вызов без значения
```

<a id="sym-375552"></a>

## FNiagaraUserRedirectionParameterStore::GetUserRedirection

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 46 · function

```
FNiagaraVariable FNiagaraUserRedirectionParameterStore::GetUserRedirection(const FNiagaraVariable & InVar) const
```

AST · строки 46–57

```
48 Если (!IsUserParameter(InVar))
50   Возвращает InVar
52 Объявляет — FNiagaraVariable SimpleVar = InVar;
53 Объявляет — FNameBuilder DisplayName;
54 Вызывает InVar.GetName().ToString(DisplayName)
55 Вызывает SimpleVar.SetName(FName(DisplayName.ToView().RightChop(5)))
56 Возвращает SimpleVar
```

<a id="sym-375553"></a>

## FNiagaraUserRedirectionParameterStore::RecreateRedirections

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 59 · function

```
void FNiagaraUserRedirectionParameterStore::RecreateRedirections()
```

AST · строки 59–70

```
61 Вызывает UserParameterRedirects.Reset()
63 Перебор — for (const FNiagaraVariable Var : ReadParameterVariables())
65   Если (IsUserParameter(Var))
67     Вызывает UserParameterRedirects.Add(GetUserRedirection(Var), Var)
```

<a id="sym-375554"></a>

## FNiagaraUserRedirectionParameterStore::RedirectUserVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 72 · function

```
bool FNiagaraUserRedirectionParameterStore::RedirectUserVariable(FNiagaraVariableBase & UserVar) const
```

AST · строки 72–86

```
74 Если (const FNiagaraVariable* RedirectedKey = UserParameterRedirects.Find(UserVar))
76   Записывает в UserVar значение FNiagaraVariableBase(*RedirectedKey)
77   Возвращает true
80 Если (IsUserParameter(UserVar))
82   Возвращает true
85 Возвращает false
```

<a id="sym-375555"></a>

## FNiagaraUserRedirectionParameterStore::AddParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 88 · function

```
bool FNiagaraUserRedirectionParameterStore::AddParameter(const FNiagaraVariable & Param,bool bInitialize,bool bTriggerRebind,int32 * OutOffset)
```

AST · строки 88–106

```
90 Объявляет — FNiagaraVariable AddParam;
91 Если (IsUserParameter(Param))
93   Записывает в AddParam значение Param
95 Иначе
97   Объявляет — FNameBuilder NameBuilder;
98   Вызывает FNiagaraConstants::UserNamespace.AppendString(NameBuilder)
99   Операция — NameBuilder << TEXT(".")
100   Вызывает Param.GetName().AppendString(NameBuilder)
101   Записывает в AddParam значение FNiagaraVariable(Param.GetType(), FName(NameBuilder.ToView()))
104 Вызывает UserParameterRedirects.Add(GetUserRedirection(AddParam), AddParam)
105 Возвращает Super::AddParameter(AddParam, bInitialize, bTriggerRebind, OutOffset)
```

<a id="sym-375556"></a>

## FNiagaraUserRedirectionParameterStore::SanityCheckData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 108 · function

```
void FNiagaraUserRedirectionParameterStore::SanityCheckData(bool bInitInterfaces)
```

AST · строки 108–122

```
110 Вызывает Super::SanityCheckData(bInitInterfaces)
112 Объявляет — TArray<FNiagaraVariable> Vars;
113 Вызывает UserParameterRedirects.GenerateValueArray(Vars)
114 Перебор — for (const FNiagaraVariable& Var : Vars)
116   Объявляет — int32 Offset = IndexOf(Var);
117   Если (Offset == -1)
119     Вызывает UE_LOGF(LogNiagara, Log, "User parameter redirect exists but no real value! Param: %ls Owner:%ls", *Var.GetName().ToString(), GetOwner() != nullptr ? *GetOwner()->GetPathName() : TEXT("Unknown owner"))
```

<a id="sym-375557"></a>

## FNiagaraUserRedirectionParameterStore::RemoveParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 124 · function

```
bool FNiagaraUserRedirectionParameterStore::RemoveParameter(const FNiagaraVariableBase & InVar)
```

AST · строки 124–132

```
126 Объявляет — const FNiagaraVariable* Redirection = UserParameterRedirects.Find(InVar);
127 Объявляет — const FNiagaraVariable& ToRemove = Redirection ? *Redirection : InVar;
129 Вызывает UserParameterRedirects.Remove(GetUserRedirection(ToRemove))
130 Объявляет — bool Result = Super::RemoveParameter(ToRemove);
131 Возвращает Result
```

<a id="sym-375558"></a>

## FNiagaraUserRedirectionParameterStore::InitFromSource

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 134 · function

```
void FNiagaraUserRedirectionParameterStore::InitFromSource(const FNiagaraParameterStore * SrcStore,bool bNotifyAsDirty)
```

AST · строки 134–138

```
136 Вызывает Super::InitFromSource(SrcStore, bNotifyAsDirty)
137 Вызывает RecreateRedirections()
```

<a id="sym-375559"></a>

## FNiagaraUserRedirectionParameterStore::Empty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 140 · function

```
void FNiagaraUserRedirectionParameterStore::Empty(bool bClearBindings)
```

AST · строки 140–144

```
142 Вызывает Super::Empty(bClearBindings)
143 Вызывает UserParameterRedirects.Empty()
```

<a id="sym-375560"></a>

## FNiagaraUserRedirectionParameterStore::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 146 · function

```
void FNiagaraUserRedirectionParameterStore::Reset(bool bClearBindings)
```

AST · строки 146–150

```
148 Вызывает Super::Reset(bClearBindings)
149 Вызывает UserParameterRedirects.Reset()
```

<a id="sym-375561"></a>

## FNiagaraUserRedirectionParameterStore::SetPositionParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 152 · function

```
bool FNiagaraUserRedirectionParameterStore::SetPositionParameterValue(const FVector & InValue,const FName & ParamName,bool bAdd)
```

AST · строки 152–157

```
154 Объявляет — FNiagaraVariable PositionVar = FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), ParamName);
155 Объявляет — const FNiagaraVariable* Redirection = UserParameterRedirects.Find(PositionVar);
156 Возвращает FNiagaraParameterStore::SetPositionParameterValue(InValue, Redirection ? Redirection->GetName() : ParamName, bAdd)
```

<a id="sym-375562"></a>

## FNiagaraUserRedirectionParameterStore::GetPositionParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 159 · function

```
const FVector * FNiagaraUserRedirectionParameterStore::GetPositionParameterValue(const FName & ParamName) const
```

AST · строки 159–164

```
161 Объявляет — FNiagaraVariable PositionVar = FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), ParamName);
162 Объявляет — const FNiagaraVariable* Redirection = UserParameterRedirects.Find(PositionVar);
163 Возвращает FNiagaraParameterStore::GetPositionParameterValue(Redirection ? Redirection->GetName() : ParamName)
```

<a id="sym-375563"></a>

## FNiagaraUserRedirectionParameterStore::ConvertParameterType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 167 · function

```
void FNiagaraUserRedirectionParameterStore::ConvertParameterType(const FNiagaraVariable & ExistingParam,const FNiagaraTypeDefinition & NewType)
```

AST · строки 167–177

```
169 Вызывает FNiagaraParameterStore::ConvertParameterType(ExistingParam, NewType)
171 Объявляет — FNiagaraVariable OldVar = GetUserRedirection(ExistingParam);
172 Объявляет — FNiagaraVariable OldRedirect = ExistingParam;
173 Если (UserParameterRedirects.RemoveAndCopyValue(OldVar, OldRedirect))
175   Вызывает UserParameterRedirects.Add(FNiagaraVariable(NewType, OldVar.GetName()), FNiagaraVariable(NewType, OldRedirect.GetName()))
```

<a id="sym-375564"></a>

## FNiagaraUserRedirectionParameterStore::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUserRedirectionParameterStore.cpp, строка 180 · function

```
bool FNiagaraUserRedirectionParameterStore::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 180–194

```
182 Объявляет — static FName StoreDataName("NiagaraParameterStore");
183 Если (Tag.GetType().IsStruct(StoreDataName))
185   Объявляет — FNiagaraParameterStore OldStore;
186   Вызывает FNiagaraParameterStore::StaticStruct()->SerializeItem(Slot, &OldStore, nullptr)
188   Вызывает OldStore.PostLoad(nullptr)
189   Записывает в *this значение OldStore
190   Возвращает true
193 Возвращает false
```

<a id="sym-375565"></a>

## FNiagaraUvQuadTree::FNiagaraUvQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 8 · function

```
FNiagaraUvQuadTree::FNiagaraUvQuadTree(int32 InNodeCapacity,int32 InMaxDepth)
```

AST · строки 8–13

```
9 Инициализирует — : NodeCapacity(InNodeCapacity) , MaxDepth(InMaxDepth)
12 Вызывает AddDefaultSubTree()
```

<a id="sym-375566"></a>

## FNiagaraUvQuadTree::Insert

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 15 · function

```
void FNiagaraUvQuadTree::Insert(TriangleIndex Element,const FBox2D & Box)
```

AST · строки 15–20

```
17 Вызывает check(ChildTrees.Num())
19 Вызывает InsertElement(0, ChildNodes.Emplace(Box, Element), 0)
```

<a id="sym-375567"></a>

## FNiagaraUvQuadTree::Empty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 22 · function

```
void FNiagaraUvQuadTree::Empty()
```

AST · строки 22–28

```
24 Вызывает ChildTrees.Empty()
25 Вызывает ChildNodes.Empty()
27 Вызывает AddDefaultSubTree()
```

<a id="sym-375568"></a>

## FNiagaraUvQuadTree::AddDefaultSubTree

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 30 · function

```
void FNiagaraUvQuadTree::AddDefaultSubTree()
```

AST · строки 30–34

```
32 Вызывает check(ChildTrees.Num() == 0)
33 Вызывает ChildTrees.Emplace(FBox2D(FVector2D::ZeroVector, FVector2D::UnitVector))
```

<a id="sym-375569"></a>

## FNiagaraUvQuadTree::Freeze

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 36 · function

```
void FNiagaraUvQuadTree::Freeze(FArchive & Ar) const
```

AST · строки 36–40

```
38 Вызывает check(ChildTrees.Num())
39 Вызывает ChildTrees[0].Freeze(*this, Ar)
```

<a id="sym-375570"></a>

## FNiagaraUvQuadTree::FSubTree::FSubTree

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 42 · function

```
FNiagaraUvQuadTree::FSubTree::FSubTree(const FBox2D & InCoverage)
```

Границы Ctags · строки 42–47

```
46 Записывает в SubTreeIndices[0] значение SubTreeIndices[1] = SubTreeIndices[2] = SubTreeIndices[3] = INDEX_NONE
```

<a id="sym-375571"></a>

## FNiagaraUvQuadTree::FSubTree::GetQuads

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 49 · function

```
int32 FNiagaraUvQuadTree::FSubTree::GetQuads(const FBox2D & Box,FChildArray & Quads) const
```

Границы Ctags · строки 49–84

```
51 Объявляет — int32 QuadCount = 0;
52 Если (bInternal)
54   Объявляет — const FVector2D Position = Coverage.GetCenter();
56   Объявляет — bool bNegX = Box.Min.X <= Position.X;
57   Объявляет — bool bNegY = Box.Min.Y <= Position.Y;
59   Объявляет — bool bPosX = Box.Max.X >= Position.X;
60   Объявляет — bool bPosY = Box.Max.Y >= Position.Y;
62   Если (bNegX && bNegY)
64     Записывает в Quads[QuadCount++] значение SubTreeIndices[BottomLeft]
67   Если (bPosX && bNegY)
69     Записывает в Quads[QuadCount++] значение SubTreeIndices[BottomRight]
72   Если (bNegX && bPosY)
74     Записывает в Quads[QuadCount++] значение SubTreeIndices[TopLeft]
77   Если (bPosX && bPosY)
79     Записывает в Quads[QuadCount++] значение SubTreeIndices[TopRight]
83 Возвращает QuadCount
```

<a id="sym-375572"></a>

## FNiagaraUvQuadTree::FSubTree::Freeze

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 86 · function

```
int32 FNiagaraUvQuadTree::FSubTree::Freeze(const FNiagaraUvQuadTree & QuadTree,FArchive & Ar) const
```

Границы Ctags · строки 86–127

```
88 Объявляет — int64 StartOffset = Ar.Tell();
89 Объявляет — int32 PlaceholderIndex = INDEX_NONE;
91 Цикл — for (int32 OffsetIt = 0; OffsetIt < SubTreeIndices.Num(); ++OffsetIt)
93   Операция — Ar << PlaceholderIndex
96 Объявляет — int32 TriangleCount = ContentIndices.Num();
97 Операция — Ar << TriangleCount
98 Цикл — for (int32 TriangleIt = 0; TriangleIt < TriangleCount; ++TriangleIt)
100   Объявляет — int32 ElementIndex = QuadTree.ChildNodes[ContentIndices[TriangleIt]].ElementIndex;
101   Операция — Ar << ElementIndex
104 Если (bInternal)
106   Объявляет — constexpr uint32 ChildCount = 4;
107   Объявляет — int32 ChildOffsets[ChildCount];
109   Цикл — for (int32 ChildIt = 0; ChildIt < ChildCount; ++ChildIt)
111     Записывает в ChildOffsets[ChildIt] значение QuadTree.ChildTrees[SubTreeIndices[ChildIt]].Freeze(QuadTree, Ar)
114   Объявляет — const int64 EndOffset = Ar.Tell();
115   Вызывает Ar.Seek(StartOffset)
117   Цикл — for (int32 ChildIt = 0; ChildIt < ChildCount; ++ChildIt)
119     Операция — Ar << ChildOffsets[ChildIt]
122   Вызывает Ar.Seek(EndOffset)
126 Возвращает StartOffset / sizeof(int32)
```

<a id="sym-375573"></a>

## FNiagaraUvQuadTree::Split

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 129 · function

```
void FNiagaraUvQuadTree::Split(int32 SubTreeIndex)
```

AST · строки 129–205

```
131 Вызывает ChildTrees.Reserve(ChildTrees.Num() + 4)
133 Объявляет — FSubTree& Parent = ChildTrees[SubTreeIndex];
134 Вызывает check(Parent.bInternal == false)
136 Объявляет — const FVector2D Extent = Parent.Coverage.GetExtent();
137 Объявляет — const FVector2D XExtent = FVector2D(Extent.X, 0.f);
138 Объявляет — const FVector2D YExtent = FVector2D(0.f, Extent.Y);
151 Объявляет — const FVector2D C = Parent.Coverage.GetCenter();
152 Объявляет — const FVector2D TM = C + YExtent;
153 Объявляет — const FVector2D ML = C - XExtent;
154 Объявляет — const FVector2D MR = C + XExtent;
155 Объявляет — const FVector2D BM = C - YExtent;
156 Объявляет — const FVector2D BL = Parent.Coverage.Min;
157 Объявляет — const FVector2D TR = Parent.Coverage.Max;
159 Записывает в Parent.SubTreeIndices[FSubTree::TopLeft] значение ChildTrees.Emplace(FBox2D(ML, TM))
160 Записывает в Parent.SubTreeIndices[FSubTree::TopRight] значение ChildTrees.Emplace(FBox2D(C, TR))
161 Записывает в Parent.SubTreeIndices[FSubTree::BottomLeft] значение ChildTrees.Emplace(FBox2D(BL, C))
162 Записывает в Parent.SubTreeIndices[FSubTree::BottomRight] значение ChildTrees.Emplace(FBox2D(BM, MR))
165 Записывает в Parent.bInternal значение true
170 Объявляет — TArray<int32> LargeContentIndices;
172 Перебор — for (int32 ContentIndex : Parent.ContentIndices)
174   Объявляет — const FNode& ContentNode = ChildNodes[ContentIndex];
176   Объявляет — FSubTree::FChildArray Quads;
177   Объявляет — const int32 QuadCount = Parent.GetQuads(ContentNode.Coverage, Quads);
178   Если (QuadCount == 1)
180     Вызывает ChildTrees[Quads[0]].ContentIndices.Add(ContentIndex)
183   Иначе
185     Объявляет — const FVector2D OverlapMin = FVector2D::Max(ContentNode.Coverage.Min, Parent.Coverage.Min);
186     Объявляет — const FVector2D OverlapMax = FVector2D::Min(ContentNode.Coverage.Max, Parent.Coverage.Max);
187     Объявляет — FBox2D OverlapRegion(OverlapMin, FVector2D::Max(OverlapMin, OverlapMax));
188     Объявляет — const double AreaRatio = OverlapRegion.GetArea() / Parent.Coverage.GetArea();
190     Если (AreaRatio > GNiagaraUvQuadTreeDuplicateThreshold)
192       Вызывает LargeContentIndices.Add(ContentIndex)
194     Иначе
196       Цикл — for (int32 QuadIt = 0; QuadIt < QuadCount; ++QuadIt)
198         Вызывает ChildTrees[Quads[QuadIt]].ContentIndices.Add(ContentIndex)
204 Вызывает Swap(LargeContentIndices, Parent.ContentIndices)
```

<a id="sym-375574"></a>

## FNiagaraUvQuadTree::InsertElement

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.cpp, строка 207 · function

```
void FNiagaraUvQuadTree::InsertElement(int32 SubTreeIndex,int32 ContentIndex,int32 CurrentDepth)
```

AST · строки 207–252

```
209 Объявляет — FSubTree& Parent = ChildTrees[SubTreeIndex];
210 Объявляет — const FBox2D& Box = ChildNodes[ContentIndex].Coverage;
212 Объявляет — FSubTree::FChildArray Quads;
213 Объявляет — const int32 QuadCount = Parent.GetQuads(Box, Quads);
214 Если (QuadCount == 0)
216   Вызывает check(!Parent.bInternal)
220   Объявляет — const bool bCanSplitTree = CurrentDepth < MaxDepth;
221   Если (!bCanSplitTree || Parent.ContentIndices.Num() < NodeCapacity)
223     Вызывает Parent.ContentIndices.Add(ContentIndex)
225   Иначе
228     Вызывает Split(SubTreeIndex)
229     Вызывает InsertElement(SubTreeIndex, ContentIndex, CurrentDepth)
232 Иначе
232   Если (QuadCount == 1)
234     Вызывает check(Parent.bInternal)
237     Вызывает InsertElement(Quads[0], ContentIndex, CurrentDepth + 1)
239   Иначе
239     Если ((Box.GetArea() / Parent.Coverage.GetArea()) > GNiagaraUvQuadTreeDuplicateThreshold)
242       Вызывает check(Parent.bInternal)
243       Вызывает Parent.ContentIndices.Add(ContentIndex)
245     Иначе
247       Цикл — for (int32 QuadIt = 0; QuadIt < QuadCount; ++QuadIt)
249         Вызывает InsertElement(Quads[QuadIt], ContentIndex, CurrentDepth + 1)
```

<a id="sym-375575"></a>

## FNiagaraUvQuadTree::FNiagaraUvQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 17 · prototype

```
FNiagaraUvQuadTree::FNiagaraUvQuadTree()
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-375576"></a>

## FNiagaraUvQuadTree::FNiagaraUvQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 18 · prototype

```
FNiagaraUvQuadTree::FNiagaraUvQuadTree(int32 InNodeCapacity,int32 InMaxDepth)
```

[Разбор связанной реализации](symbols-0376.md#sym-375565)

<a id="sym-375577"></a>

## FNiagaraUvQuadTree::Insert

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 21 · prototype

```
void FNiagaraUvQuadTree::Insert(TriangleIndex Element,const FBox2D & Box)
```

[Разбор связанной реализации](symbols-0376.md#sym-375566)

Комментарий исходника

```
Inserts an object of type ElementType with an associated 2D box of size Box (log n). Pass in a DebugContext so when an issue occurs the log can report what requested this insert.
```

<a id="sym-375578"></a>

## FNiagaraUvQuadTree::GetElements

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 25 · function

```
void FNiagaraUvQuadTree::GetElements(const FBox2D & Box,TArray<TriangleIndex,ElementAllocatorType> & ElementsOut) const
```

AST · строки 25–28

```
27 Вызывает ChildTrees[0].GetElements(*this, Box, ElementsOut)
```

<a id="sym-375579"></a>

## FNiagaraUvQuadTree::VisitElements

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 31 · function

```
void FNiagaraUvQuadTree::VisitElements(const FBox2D & Box,TAction Func) const
```

AST · строки 31–34

```
33 Вызывает ChildTrees[0].VisitElements(*this, Box, Func)
```

<a id="sym-375580"></a>

## FNiagaraUvQuadTree::Empty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 37 · prototype

```
void FNiagaraUvQuadTree::Empty()
```

[Разбор связанной реализации](symbols-0376.md#sym-375567)

Комментарий исходника

```
Removes all elements of the tree
```

<a id="sym-375581"></a>

## FNiagaraUvQuadTree::Freeze

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 46 · prototype

```
void FNiagaraUvQuadTree::Freeze(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375569)

Комментарий исходника

```
todo - reduce to uint16
struct FFrozenNode
{
int32 ChildOffsets[4]
int32 ElementCount
int32 TriangleIndices[]
};
```

<a id="sym-375582"></a>

## FNiagaraUvQuadTree::FNode::FNode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 54 · prototype

```
FNiagaraUvQuadTree::FNode::FNode()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-375583"></a>

## FNiagaraUvQuadTree::FNode::FNode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 55 · function

```
FNiagaraUvQuadTree::FNode::FNode(const FBox2D & InCoverage,TriangleIndex InElementIndex)
```

AST · строки 55–58

```
56 Инициализирует — : Coverage(InCoverage) , ElementIndex(InElementIndex)
58 Пустое тело функции.
```

<a id="sym-375584"></a>

## FNiagaraUvQuadTree::FSubTree::FSubTree

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 74 · prototype

```
FNiagaraUvQuadTree::FSubTree::FSubTree(const FBox2D & InCoverage)
```

[Разбор связанной реализации](symbols-0376.md#sym-375570)

<a id="sym-375585"></a>

## FNiagaraUvQuadTree::FSubTree::GetQuads

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 84 · prototype

```
int32 FNiagaraUvQuadTree::FSubTree::GetQuads(const FBox2D & Box,FChildArray & Quads) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375571)

Комментарий исходника

```
Given a 2D box, return the subtrees that are touched. Returns 0 for leaves.
```

<a id="sym-375586"></a>

## FNiagaraUvQuadTree::FSubTree::GetElements

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 87 · function

```
void FNiagaraUvQuadTree::FSubTree::GetElements(const FNiagaraUvQuadTree & QuadTree,const FBox2D & Box,TArray<TriangleIndex,ElementAllocatorType> & ElementsOut) const
```

AST · строки 87–97

```
89 Вызывает GetIntersectingElements(QuadTree, Box, ElementsOut)
91 Объявляет — FChildArray Quads;
92 Объявляет — const int32 QuadCount = GetQuads(Box, Quads);
93 Цикл — for (int32 QuadIt = 0; QuadIt < QuadCount; ++QuadIt)
95   Вызывает QuadTree.ChildTrees[Quads[QuadIt]].GetElements(QuadTree, Box, ElementsOut)
```

<a id="sym-375587"></a>

## FNiagaraUvQuadTree::FSubTree::GetIntersectingElements

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 101 · function

```
void FNiagaraUvQuadTree::FSubTree::GetIntersectingElements(const FNiagaraUvQuadTree & QuadTree,const FBox2D & Box,TArray<TriangleIndex,ElementAllocatorType> & ElementsOut) const
```

AST · строки 101–112

```
103 Вызывает ElementsOut.Reserve(ElementsOut.Num() + ContentIndices.Num())
104 Перебор — for (int32 ContentIndex : ContentIndices)
106   Объявляет — const FNode& Content = QuadTree.ChildNodes[ContentIndex];
107   Если (Box.Intersect(Content.Coverage))
109     Вызывает ElementsOut.Add(Content.ElementIndex)
```

<a id="sym-375588"></a>

## FNiagaraUvQuadTree::FSubTree::VisitElements

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 115 · function

```
bool FNiagaraUvQuadTree::FSubTree::VisitElements(const FNiagaraUvQuadTree & QuadTree,const FBox2D & Box,TAction Func) const
```

AST · строки 115–140

```
117 Перебор — for (int32 ContentIndex : ContentIndices)
119   Объявляет — const FNode& Content = QuadTree.ChildNodes[ContentIndex];
120   Если (Box.Intersect(Content.Coverage))
122     Если (!Func(ContentIndex))
124       Возвращает false
129 Объявляет — FChildArray Quads;
130 Объявляет — const int32 QuadCount = GetQuads(Box, Quads);
131 Цикл — for (int32 QuadIt = 0; QuadIt < QuadCount; ++QuadIt)
133   Если (!QuadTree.ChildTrees[Quads[QuadIt]].VisitElements(QuadTree, Box, Func))
135     Возвращает false
139 Возвращает true
```

<a id="sym-375589"></a>

## FNiagaraUvQuadTree::FSubTree::Freeze

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 142 · prototype

```
int32 FNiagaraUvQuadTree::FSubTree::Freeze(const FNiagaraUvQuadTree & QuadTree,FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375572)

<a id="sym-375590"></a>

## FNiagaraUvQuadTree::AddDefaultSubTree

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 148 · prototype

```
void FNiagaraUvQuadTree::AddDefaultSubTree()
```

[Разбор связанной реализации](symbols-0376.md#sym-375568)

<a id="sym-375591"></a>

## FNiagaraUvQuadTree::Split

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 149 · prototype

```
void FNiagaraUvQuadTree::Split(int32 SubTreeIndex)
```

[Разбор связанной реализации](symbols-0376.md#sym-375573)

<a id="sym-375592"></a>

## FNiagaraUvQuadTree::InsertElement

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraUvQuadTree.h, строка 150 · prototype

```
void FNiagaraUvQuadTree::InsertElement(int32 SubTreeIndex,int32 ContentIndex,int32 CurrentDepth)
```

[Разбор связанной реализации](symbols-0376.md#sym-375574)

<a id="sym-375593"></a>

## UNiagaraValidationRule::CheckValidity

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraValidationRule.cpp, строка 8 · function

```
void UNiagaraValidationRule::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-375594"></a>

## FNiagaraInputParameterCustomization::MakeFromProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariableMetaData.cpp, строка 11 · function

```
FNiagaraInputParameterCustomization FNiagaraInputParameterCustomization::MakeFromProperty(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 11–47

```
13 Объявляет — FNiagaraInputParameterCustomization ParameterCustomization;
14 Если (PropertyHandle.IsValid())
16   Объявляет — static const FName ClampMinName("ClampMin");
17   Объявляет — static const FName ClampMaxName("ClampMax");
18   Объявляет — static const FName DeltaName("Delta");
19   Объявляет — static const FName WidgetTypeName = GET_MEMBER_NAME_CHECKED(FNiagaraInputParameterCustomization, WidgetType);
20   Если (PropertyHandle->HasMetaData(WidgetTypeName))
22     Объявляет — FString TypeString = PropertyHandle->GetMetaData(WidgetTypeName);
23     Объявляет — UEnum* TypeEnum = StaticEnum<ENiagaraInputWidgetType>();
24     Объявляет — int32 Value = static_cast<int32>(TypeEnum->GetValueByNameString(TypeString));
25     Если (Value != INDEX_NONE)
27       Записывает в ParameterCustomization.WidgetType значение static_cast<ENiagaraInputWidgetType>(Value)
30   Если (PropertyHandle->HasMetaData(ClampMinName))
32     Записывает в ParameterCustomization.bHasMinValue значение true
33     Записывает в ParameterCustomization.MinValue значение PropertyHandle->GetFloatMetaData(ClampMinName)
35   Если (PropertyHandle->HasMetaData(ClampMaxName))
37     Записывает в ParameterCustomization.bHasMaxValue значение true
38     Записывает в ParameterCustomization.MaxValue значение PropertyHandle->GetFloatMetaData(ClampMaxName)
40   Если (PropertyHandle->HasMetaData(DeltaName))
42     Записывает в ParameterCustomization.bHasStepWidth значение true
43     Записывает в ParameterCustomization.StepWidth значение PropertyHandle->GetFloatMetaData(DeltaName)
46 Возвращает ParameterCustomization
```

<a id="sym-375595"></a>

## FNiagaraVariableMetaData::CopyUserEditableMetaData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariableMetaData.cpp, строка 50 · function

```
void FNiagaraVariableMetaData::CopyUserEditableMetaData(const FNiagaraVariableMetaData & OtherMetaData)
```

AST · строки 50–60

```
52 Перебор — for (const FProperty* ChildProperty : TFieldRange<FProperty>(StaticStruct()))
54   Если (ChildProperty->HasAnyPropertyFlags(CPF_Edit))
56     Объявляет — int32 PropertyOffset = ChildProperty->GetOffset_ForInternal();
57     Вызывает ChildProperty->CopyCompleteValue((uint8*)this + PropertyOffset, (uint8*)&OtherMetaData + PropertyOffset)
58   Операция — ;
```

<a id="sym-375596"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 9 · function

```
FNiagaraVariant::FNiagaraVariant()
```

AST · строки 9–14

```
11 Записывает в CurrentMode значение ENiagaraVariantMode::None
12 Записывает в Object значение nullptr
13 Записывает в DataInterface значение nullptr
```

<a id="sym-375597"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 16 · function

```
FNiagaraVariant::FNiagaraVariant(TObjectPtr<UObject> InObject)
```

AST · строки 16–21

```
18 Записывает в CurrentMode значение ENiagaraVariantMode::Object
19 Записывает в Object значение InObject
20 Записывает в DataInterface значение nullptr
```

<a id="sym-375598"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 23 · function

```
FNiagaraVariant::FNiagaraVariant(UNiagaraDataInterface * InDataInterface)
```

AST · строки 23–28

```
25 Записывает в CurrentMode значение ENiagaraVariantMode::DataInterface
26 Записывает в DataInterface значение InDataInterface
27 Записывает в Object значение nullptr
```

<a id="sym-375599"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 30 · function

```
FNiagaraVariant::FNiagaraVariant(const TArray<uint8> & InBytes)
```

AST · строки 30–36

```
32 Записывает в CurrentMode значение ENiagaraVariantMode::Bytes
33 Записывает в Bytes значение InBytes
34 Записывает в DataInterface значение nullptr
35 Записывает в Object значение nullptr
```

<a id="sym-375600"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 38 · function

```
FNiagaraVariant::FNiagaraVariant(const void * InBytes,int32 Size)
```

AST · строки 38–44

```
40 Записывает в CurrentMode значение ENiagaraVariantMode::Bytes
41 Вызывает Bytes.Append((const uint8*) InBytes, Size)
42 Записывает в DataInterface значение nullptr
43 Записывает в Object значение nullptr
```

<a id="sym-375601"></a>

## FNiagaraVariant::IsValid

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 46 · function

```
bool FNiagaraVariant::IsValid(const FNiagaraTypeDefinition & Type) const
```

AST · строки 46–60

```
48 Если (Type.IsDataInterface())
50   Возвращает CurrentMode == ENiagaraVariantMode::DataInterface
52 Иначе
52   Если (Type.IsUObject())
54     Возвращает CurrentMode == ENiagaraVariantMode::Object
56   Иначе
58     Возвращает CurrentMode == ENiagaraVariantMode::Bytes && Bytes.Num() == Type.GetSize()
```

<a id="sym-375602"></a>

## FNiagaraVariant::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 62 · function

```
void FNiagaraVariant::Reset()
```

AST · строки 62–68

```
64 Записывает в CurrentMode значение ENiagaraVariantMode::None
65 Вызывает Bytes.Reset()
66 Записывает в DataInterface значение nullptr
67 Записывает в Object значение nullptr
```

<a id="sym-375603"></a>

## FNiagaraVariant::GetUObject

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 70 · function

```
TObjectPtr<UObject> FNiagaraVariant::GetUObject() const
```

AST · строки 70–74

```
72 Вызывает ensure(CurrentMode == ENiagaraVariantMode::Object)
73 Возвращает Object
```

<a id="sym-375604"></a>

## FNiagaraVariant::SetUObject

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 76 · function

```
void FNiagaraVariant::SetUObject(TObjectPtr<UObject> InObject)
```

AST · строки 76–82

```
78 Вызывает ensure(CurrentMode == ENiagaraVariantMode::None || CurrentMode == ENiagaraVariantMode::Object)
80 Записывает в CurrentMode значение ENiagaraVariantMode::Object
81 Записывает в Object значение InObject
```

<a id="sym-375605"></a>

## FNiagaraVariant::GetDataInterface

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 84 · function

```
UNiagaraDataInterface * FNiagaraVariant::GetDataInterface() const
```

AST · строки 84–88

```
86 Вызывает ensure(CurrentMode == ENiagaraVariantMode::DataInterface)
87 Возвращает DataInterface
```

<a id="sym-375606"></a>

## FNiagaraVariant::SetDataInterface

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 90 · function

```
void FNiagaraVariant::SetDataInterface(UNiagaraDataInterface * InDataInterface)
```

AST · строки 90–96

```
92 Вызывает ensure(CurrentMode == ENiagaraVariantMode::None || CurrentMode == ENiagaraVariantMode::DataInterface)
94 Записывает в CurrentMode значение ENiagaraVariantMode::DataInterface
95 Записывает в DataInterface значение InDataInterface
```

<a id="sym-375607"></a>

## FNiagaraVariant::AllocateBytes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 98 · function

```
void FNiagaraVariant::AllocateBytes(int32 InCount)
```

AST · строки 98–104

```
100 Вызывает check(InCount > 0)
101 Вызывает ensure(CurrentMode == ENiagaraVariantMode::None || CurrentMode == ENiagaraVariantMode::Bytes)
102 Вызывает Bytes.SetNumZeroed(InCount)
103 Записывает в CurrentMode значение ENiagaraVariantMode::Bytes
```

<a id="sym-375608"></a>

## FNiagaraVariant::SetBytes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 106 · function

```
void FNiagaraVariant::SetBytes(const uint8 * InBytes,int32 InCount)
```

AST · строки 106–114

```
108 Вызывает check(InCount > 0)
109 Вызывает ensure(CurrentMode == ENiagaraVariantMode::None || CurrentMode == ENiagaraVariantMode::Bytes)
111 Записывает в CurrentMode значение ENiagaraVariantMode::Bytes
112 Вызывает Bytes.Reset(InCount)
113 Вызывает Bytes.Append(InBytes, InCount)
```

<a id="sym-375609"></a>

## FNiagaraVariant::GetBytes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 116 · function

```
uint8 * FNiagaraVariant::GetBytes() const
```

AST · строки 116–120

```
118 Вызывает ensure(CurrentMode == ENiagaraVariantMode::Bytes)
119 Возвращает (uint8*) Bytes.GetData()
```

<a id="sym-375610"></a>

## FNiagaraVariant::GetNumBytes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 122 · function

```
int32 FNiagaraVariant::GetNumBytes() const
```

Возвращает результат Bytes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Bytes.Num()
```

<a id="sym-375611"></a>

## FNiagaraVariant::operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 127 · function

```
bool FNiagaraVariant::operator ==(const FNiagaraVariant & Other) const
```

AST · строки 127–156

```
129 Если (CurrentMode == Other.CurrentMode)
131   Выбор ветви — switch (CurrentMode)
133     Ветка ENiagaraVariantMode::Bytes
134       Возвращает Bytes == Other.Bytes
136     Ветка ENiagaraVariantMode::Object
137       Возвращает Object == Other.Object
139     Ветка ENiagaraVariantMode::DataInterface
141       Объявляет — UNiagaraDataInterface* DI = GetDataInterface();
142       Если (ensure(DI))
144         Возвращает DI->Equals(Other.GetDataInterface())
146       Возвращает Other.GetDataInterface() == nullptr
150     Ветка ENiagaraVariantMode::None
151       Возвращает true
155 Возвращает false
```

<a id="sym-375612"></a>

## FNiagaraVariant::operator !=

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 158 · function

```
bool FNiagaraVariant::operator !=(const FNiagaraVariant & Other) const
```

AST · строки 158–161

```
160 Возвращает !(operator==(Other))
```

<a id="sym-375613"></a>

## FNiagaraVariant::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVariant.cpp, строка 163 · function

```
bool FNiagaraVariant::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 163–169

```
165 Возвращает InVisitor->UpdateName(TEXT("NiagaraVariant.Object"), Object ? Object->GetFName() : NAME_None) && InVisitor->UpdateName(TEXT("NiagaraVariant.DataInterface"), DataInterface ? DataInterface->GetFName() : NAME_None) && InVisitor->UpdateArray(TEXT("NiagaraVariant.Bytes"), Bytes.GetData(), Bytes.Num()) && InVisitor->UpdatePOD<uint8>(TEXT("NiagaraVariant.CurrentMode"), static_cast<uint8>(CurrentMode))
```

<a id="sym-375614"></a>

## NiagaraVersionedObject::DummyObject::GetObjectVersion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 15 · function

```
FNiagaraAssetVersion & NiagaraVersionedObject::DummyObject::GetObjectVersion()
```

Границы Ctags · строки 15–15

```
15 Возвращает Version
```

<a id="sym-375615"></a>

## NiagaraVersionedObject::DummyObject::GetVersionChangeDescription

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 16 · function

```
FText & NiagaraVersionedObject::DummyObject::GetVersionChangeDescription()
```

Границы Ctags · строки 16–16

```
16 Возвращает Desc
```

<a id="sym-375616"></a>

## NiagaraVersionedObject::DummyObject::GetUpdateScriptExecutionType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 17 · function

```
ENiagaraPythonUpdateScriptReference & NiagaraVersionedObject::DummyObject::GetUpdateScriptExecutionType()
```

Границы Ctags · строки 17–17

```
17 Возвращает Type
```

<a id="sym-375617"></a>

## NiagaraVersionedObject::DummyObject::GetPythonUpdateScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 18 · function

```
FString & NiagaraVersionedObject::DummyObject::GetPythonUpdateScript()
```

Границы Ctags · строки 18–18

```
18 Возвращает Script
```

<a id="sym-375618"></a>

## NiagaraVersionedObject::DummyObject::GetScriptAsset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 19 · function

```
FFilePath & NiagaraVersionedObject::DummyObject::GetScriptAsset()
```

Границы Ctags · строки 19–19

```
19 Возвращает Path
```

<a id="sym-375619"></a>

## NiagaraVersionedObject::DummyObject::IsDeprecated

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 20 · function

```
bool & NiagaraVersionedObject::DummyObject::IsDeprecated()
```

Границы Ctags · строки 20–20

```
20 Возвращает bDeprecated
```

<a id="sym-375620"></a>

## NiagaraVersionedObject::DummyObject::GetUpdateUtilityClass

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 21 · function

```
TSubclassOf<UNiagaraVersionUpgradeBase> & NiagaraVersionedObject::DummyObject::GetUpdateUtilityClass()
```

Границы Ctags · строки 21–21

```
21 Возвращает UpdateClass
```

<a id="sym-375621"></a>

## FNiagaraVersionDataAccessor::GetObjectVersion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 35 · function

```
FNiagaraAssetVersion & FNiagaraVersionDataAccessor::GetObjectVersion()
```

Границы Ctags · строки 35–39

```
37 Вызывает unimplemented()
38 Возвращает NiagaraVersionedObject::Dummy.GetObjectVersion()
```

<a id="sym-375622"></a>

## FNiagaraVersionDataAccessor::GetVersionChangeDescription

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 41 · function

```
FText & FNiagaraVersionDataAccessor::GetVersionChangeDescription()
```

Границы Ctags · строки 41–45

```
43 Вызывает unimplemented()
44 Возвращает NiagaraVersionedObject::Dummy.GetVersionChangeDescription()
```

<a id="sym-375623"></a>

## FNiagaraVersionDataAccessor::IsDeprecated

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 47 · function

```
bool & FNiagaraVersionDataAccessor::IsDeprecated()
```

Границы Ctags · строки 47–51

```
49 Вызывает unimplemented()
50 Возвращает NiagaraVersionedObject::Dummy.IsDeprecated()
```

<a id="sym-375624"></a>

## FNiagaraVersionDataAccessor::GetDeprecationMessage

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 53 · function

```
FText & FNiagaraVersionDataAccessor::GetDeprecationMessage()
```

Границы Ctags · строки 53–57

```
55 Вызывает unimplemented()
56 Возвращает NiagaraVersionedObject::Dummy.GetVersionChangeDescription()
```

<a id="sym-375625"></a>

## FNiagaraVersionDataAccessor::GetUpdateScriptExecutionType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 59 · function

```
ENiagaraPythonUpdateScriptReference & FNiagaraVersionDataAccessor::GetUpdateScriptExecutionType()
```

Границы Ctags · строки 59–63

```
61 Вызывает unimplemented()
62 Возвращает NiagaraVersionedObject::Dummy.GetUpdateScriptExecutionType()
```

<a id="sym-375626"></a>

## FNiagaraVersionDataAccessor::GetPythonUpdateScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 65 · function

```
FString & FNiagaraVersionDataAccessor::GetPythonUpdateScript()
```

Границы Ctags · строки 65–69

```
67 Вызывает unimplemented()
68 Возвращает NiagaraVersionedObject::Dummy.GetPythonUpdateScript()
```

<a id="sym-375627"></a>

## FNiagaraVersionDataAccessor::GetScriptAsset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 71 · function

```
FFilePath & FNiagaraVersionDataAccessor::GetScriptAsset()
```

Границы Ctags · строки 71–75

```
73 Вызывает unimplemented()
74 Возвращает NiagaraVersionedObject::Dummy.GetScriptAsset()
```

<a id="sym-375628"></a>

## FNiagaraVersionDataAccessor::GetUpdateUtilityClass

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 77 · function

```
TSubclassOf<UNiagaraVersionUpgradeBase> & FNiagaraVersionDataAccessor::GetUpdateUtilityClass()
```

Границы Ctags · строки 77–81

```
79 Вызывает unimplemented()
80 Возвращает NiagaraVersionedObject::Dummy.GetUpdateUtilityClass()
```

<a id="sym-375629"></a>

## FNiagaraVersionedObject::GetAllAvailableVersions

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 83 · function

```
TArray<FNiagaraAssetVersion> FNiagaraVersionedObject::GetAllAvailableVersions() const
```

AST · строки 83–87

```
85 Вызывает unimplemented()
86 Возвращает TArray<FNiagaraAssetVersion>()
```

<a id="sym-375630"></a>

## FNiagaraVersionedObject::GetVersionDataAccessor

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 90 · function

```
TSharedPtr<FNiagaraVersionDataAccessor> FNiagaraVersionedObject::GetVersionDataAccessor(const FGuid & Version)
```

AST · строки 90–94

```
92 Вызывает unimplemented()
93 Возвращает TSharedPtr<FNiagaraVersionDataAccessor>()
```

<a id="sym-375631"></a>

## FNiagaraVersionedObject::IsVersioningEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 96 · function

```
bool FNiagaraVersionedObject::IsVersioningEnabled() const
```

AST · строки 96–100

```
98 Вызывает unimplemented()
99 Возвращает false
```

<a id="sym-375632"></a>

## FNiagaraVersionedObject::GetExposedVersion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 102 · function

```
FNiagaraAssetVersion FNiagaraVersionedObject::GetExposedVersion() const
```

AST · строки 102–106

```
104 Вызывает unimplemented()
105 Возвращает FNiagaraAssetVersion()
```

<a id="sym-375633"></a>

## FNiagaraVersionedObject::FindVersionData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 108 · function

```
FNiagaraAssetVersion const * FNiagaraVersionedObject::FindVersionData(const FGuid & VersionGuid) const
```

AST · строки 108–112

```
110 Вызывает unimplemented()
111 Возвращает nullptr
```

<a id="sym-375634"></a>

## FNiagaraVersionedObject::AddNewVersion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 114 · function

```
FGuid FNiagaraVersionedObject::AddNewVersion(int32 MajorVersion,int32 MinorVersion)
```

AST · строки 114–118

```
116 Вызывает unimplemented()
117 Возвращает FGuid()
```

<a id="sym-375635"></a>

## FNiagaraVersionedObject::DeleteVersion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 120 · function

```
void FNiagaraVersionedObject::DeleteVersion(const FGuid & VersionGuid)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает unimplemented()
```

<a id="sym-375636"></a>

## FNiagaraVersionedObject::ExposeVersion

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 125 · function

```
void FNiagaraVersionedObject::ExposeVersion(const FGuid & VersionGuid)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает unimplemented()
```

<a id="sym-375637"></a>

## FNiagaraVersionedObject::EnableVersioning

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 130 · function

```
void FNiagaraVersionedObject::EnableVersioning()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает unimplemented()
```

<a id="sym-375638"></a>

## FNiagaraVersionedObject::DisableVersioning

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVersionedObject.cpp, строка 135 · function

```
void FNiagaraVersionedObject::DisableVersioning(const FGuid & VersionGuidToUse)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает unimplemented()
```

<a id="sym-375639"></a>

## NiagaraVolumeRendererPropertiesLocal::MakeNiagaraVariableWithValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 29 · function

```
FNiagaraVariable NiagaraVolumeRendererPropertiesLocal::MakeNiagaraVariableWithValue(const FNiagaraTypeDefinition & TypeDef,const FName & Name,const TValueType & Value)
```

AST · строки 29–34

```
31 Объявляет — FNiagaraVariable Variable(TypeDef, Name);
32 Вызывает Variable.SetValue(Value)
33 Возвращает Variable
```

<a id="sym-375640"></a>

## NiagaraVolumeRendererPropertiesLocal::GetVolumeRotationVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 36 · function

```
FNiagaraVariable NiagaraVolumeRendererPropertiesLocal::GetVolumeRotationVariable()
```

AST · строки 36–40

```
38 Объявляет — static FNiagaraVariable Variable = MakeNiagaraVariableWithValue(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Particles.VolumeRotation"), UNiagaraVolumeRendererProperties::GetDefaultVolumeRotation());
39 Возвращает Variable
```

<a id="sym-375641"></a>

## NiagaraVolumeRendererPropertiesLocal::GetVolumeScaleVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 42 · function

```
FNiagaraVariable NiagaraVolumeRendererPropertiesLocal::GetVolumeScaleVariable()
```

AST · строки 42–46

```
44 Объявляет — static FNiagaraVariable Variable = MakeNiagaraVariableWithValue(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particles.VolumeScale"), UNiagaraVolumeRendererProperties::GetDefaultVolumeScale());
45 Возвращает Variable
```

<a id="sym-375642"></a>

## NiagaraVolumeRendererPropertiesLocal::GetVolumeResolutionMaxAxisVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 48 · function

```
FNiagaraVariable NiagaraVolumeRendererPropertiesLocal::GetVolumeResolutionMaxAxisVariable()
```

AST · строки 48–52

```
50 Объявляет — static FNiagaraVariable Variable = MakeNiagaraVariableWithValue(FNiagaraTypeDefinition::GetIntDef(), TEXT("Particles.VolumeResolutionMaxAxis"), UNiagaraVolumeRendererProperties::GetDefaultVolumeResolutionMaxAxis());
51 Возвращает Variable
```

<a id="sym-375643"></a>

## NiagaraVolumeRendererPropertiesLocal::GetVolumeWorldSpaceSizeVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 54 · function

```
FNiagaraVariable NiagaraVolumeRendererPropertiesLocal::GetVolumeWorldSpaceSizeVariable()
```

AST · строки 54–58

```
56 Объявляет — static FNiagaraVariable Variable = MakeNiagaraVariableWithValue(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particles.VolumeWorldSpaceSize"), UNiagaraVolumeRendererProperties::GetDefaultVolumeWorldSpaceSize());
57 Возвращает Variable
```

<a id="sym-375644"></a>

## NiagaraVolumeRendererPropertiesLocal::SetupBindings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 60 · function

```
void NiagaraVolumeRendererPropertiesLocal::SetupBindings(UNiagaraVolumeRendererProperties * Props)
```

AST · строки 60–77

```
62 Если (Props->PositionBinding.IsValid())
64   Завершает вызов без значения
66 Записывает в Props->PositionBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_POSITION)
67 Вызывает Props->RotationBinding.Setup(GetVolumeRotationVariable(), GetVolumeRotationVariable())
68 Вызывает Props->ScaleBinding.Setup(GetVolumeScaleVariable(), GetVolumeScaleVariable())
69 Записывает в Props->RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
70 Вызывает Props->VolumeResolutionMaxAxisBinding.Setup(GetVolumeResolutionMaxAxisVariable(), GetVolumeResolutionMaxAxisVariable())
71 Вызывает Props->VolumeWorldSpaceSizeBinding.Setup(GetVolumeWorldSpaceSizeVariable(), GetVolumeWorldSpaceSizeVariable())
73 Ветка препроцессора — #if WITH_EDITORONLY_DATA
74   Вызывает Props->MaterialParameterBinding.SetUsage(ENiagaraParameterBindingUsage::NotParticle)
75   Вызывает Props->MaterialParameterBinding.SetAllowedObjects({ UMaterialInterface::StaticClass() })
```

<a id="sym-375645"></a>

## UNiagaraVolumeRendererProperties::UNiagaraVolumeRendererProperties

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 80 · function

```
UNiagaraVolumeRendererProperties::UNiagaraVolumeRendererProperties()
```

AST · строки 80–91

```
82 Записывает в AttributeBindings значение { &PositionBinding, &RotationBinding, &ScaleBinding, &RendererVisibilityTagBinding, &VolumeResolutionMaxAxisBinding, &VolumeWorldSpaceSizeBinding, }
```

<a id="sym-375646"></a>

## UNiagaraVolumeRendererProperties::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 93 · function

```
void UNiagaraVolumeRendererProperties::PostLoad()
```

AST · строки 93–102

```
95 Вызывает Super::PostLoad()
97 Ветка препроцессора — #if WITH_EDITORONLY_DATA
98   Вызывает ChangeToPositionBinding(PositionBinding)
100 Вызывает PostLoadBindings(ENiagaraRendererSourceDataMode::Particles)
101 Вызывает MaterialParameters.ConditionalPostLoad()
```

<a id="sym-375647"></a>

## UNiagaraVolumeRendererProperties::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 104 · function

```
void UNiagaraVolumeRendererProperties::PostInitProperties()
```

AST · строки 104–120

```
106 Объявляет — using namespace NiagaraVolumeRendererPropertiesLocal;
108 Вызывает Super::PostInitProperties()
110 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
113   Если (FModuleManager::Get().IsModuleLoaded("Niagara") == false)
115     Вызывает NiagaraVolumeRendererPropertiesLocal::RendererPropertiesToDeferredInit.Add(this)
116     Завершает вызов без значения
118   Вызывает SetupBindings(this)
```

<a id="sym-375648"></a>

## UNiagaraVolumeRendererProperties::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 122 · function

```
void UNiagaraVolumeRendererProperties::Serialize(FArchive & Ar)
```

AST · строки 122–137

```
127 Ветка препроцессора — #if WITH_EDITORONLY_DATA
128   Объявляет — TOptional<TGuardValue<TObjectPtr<UMaterialInterface>>> MICGuard;
129   Если (Ar.IsSaving() && Ar.IsCooking() && MICMaterial)
131     Вызывает MICGuard.Emplace(Material, MICMaterial)
135 Вызывает Super::Serialize(Ar)
```

<a id="sym-375649"></a>

## UNiagaraVolumeRendererProperties::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 140 · function

```
void UNiagaraVolumeRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 140–159

```
142 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
144 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
145 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
147 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraVolumeRendererProperties, SourceMode))
149   Вызывает UpdateSourceModeDerivates(SourceMode, true)
154 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraVolumeRendererProperties, Material)) || (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraVolumeRendererProperties, MaterialParameters)))
157   Вызывает UpdateMICs()
```

<a id="sym-375650"></a>

## UNiagaraVolumeRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 162 · function

```
void UNiagaraVolumeRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

AST · строки 162–176

```
164 Объявляет — using namespace NiagaraVolumeRendererPropertiesLocal;
166 Объявляет — UNiagaraVolumeRendererProperties* CDO = CastChecked<UNiagaraVolumeRendererProperties>(UNiagaraVolumeRendererProperties::StaticClass()->GetDefaultObject());
167 Вызывает SetupBindings(CDO)
169 Перебор — for (TWeakObjectPtr<UNiagaraVolumeRendererProperties>& WeakProps : NiagaraVolumeRendererPropertiesLocal::RendererPropertiesToDeferredInit)
171   Если (UNiagaraVolumeRendererProperties* Props = WeakProps.Get())
173     Вызывает SetupBindings(Props)
```

<a id="sym-375651"></a>

## UNiagaraVolumeRendererProperties::CreateEmitterRenderer

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 178 · function

```
FNiagaraRenderer * UNiagaraVolumeRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

AST · строки 178–183

```
180 Объявляет — FNiagaraRenderer* NewRenderer = new FNiagaraRendererVolumes(FeatureLevel, this, Emitter);
181 Вызывает NewRenderer->Initialize(this, Emitter, InController)
182 Возвращает NewRenderer
```

<a id="sym-375652"></a>

## UNiagaraVolumeRendererProperties::CreateBoundsCalculator

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 221 · function

```
FNiagaraBoundsCalculator * UNiagaraVolumeRendererProperties::CreateBoundsCalculator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 221–231

```
230 Возвращает nullptr
```

<a id="sym-375653"></a>

## UNiagaraVolumeRendererProperties::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 233 · function

```
void UNiagaraVolumeRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

AST · строки 233–246

```
235 Объявляет — UMaterialInterface* MaterialInterface = nullptr;
236 Если (InEmitter != nullptr)
238   Записывает в MaterialInterface значение Cast<UMaterialInterface>(InEmitter->FindBinding(MaterialParameterBinding.ResolvedParameter))
241 Ветка препроцессора — #if WITH_EDITORONLY_DATA
242   Записывает в MaterialInterface значение MaterialInterface ? MaterialInterface : ToRawPtr(MICMaterial)
245 Вызывает OutMaterials.Add(MaterialInterface ? MaterialInterface : ToRawPtr(Material))
```

<a id="sym-375654"></a>

## UNiagaraVolumeRendererProperties::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 248 · function

```
void UNiagaraVolumeRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

AST · строки 248–259

```
250 Вызывает UpdateSourceModeDerivates(SourceMode)
251 Вызывает UpdateMICs()
253 Вызывает PositionDataSetAccessor.Init(CompiledData, PositionBinding.GetDataSetBindableVariable().GetName())
254 Вызывает RotationDataSetAccessor.Init(CompiledData, RotationBinding.GetDataSetBindableVariable().GetName())
255 Вызывает ScaleDataSetAccessor.Init(CompiledData, ScaleBinding.GetDataSetBindableVariable().GetName())
256 Вызывает RendererVisibilityTagAccessor.Init(CompiledData, RendererVisibilityTagBinding.GetDataSetBindableVariable().GetName())
257 Вызывает VolumeResolutionMaxAxisAccessor.Init(CompiledData, VolumeResolutionMaxAxisBinding.GetDataSetBindableVariable().GetName())
258 Вызывает VolumeWorldSpaceSizeAccessor.Init(CompiledData, VolumeWorldSpaceSizeBinding.GetDataSetBindableVariable().GetName())
```

<a id="sym-375655"></a>

## UNiagaraVolumeRendererProperties::UpdateSourceModeDerivates

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 261 · function

```
void UNiagaraVolumeRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit)
```

AST · строки 261–272

```
263 Вызывает Super::UpdateSourceModeDerivates(InSourceMode, bFromPropertyEdit)
265 Если (UNiagaraEmitterBase* SrcEmitter = GetTypedOuter<UNiagaraEmitterBase>() )
267   Перебор — for (FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
269     Вызывает MaterialParamBinding.CacheValues(SrcEmitter)
```

<a id="sym-375656"></a>

## UNiagaraVolumeRendererProperties::PopulateRequiredBindings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 274 · function

```
bool UNiagaraVolumeRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

AST · строки 274–294

```
276 Объявляет — bool bAnyAdded = Super::PopulateRequiredBindings(InParameterStore);
278 Перебор — for (const FNiagaraVariableAttributeBinding* Binding : AttributeBindings)
280   Если (Binding && Binding->CanBindToHostParameterMap())
282     Вызывает InParameterStore.AddParameter(Binding->GetParamMapBindableVariable(), false)
283     Записывает в bAnyAdded значение true
287 Перебор — for (const FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
289   Вызывает InParameterStore.AddParameter(MaterialParamBinding.GetParamMapBindableVariable(), false)
290   Записывает в bAnyAdded значение true
293 Возвращает bAnyAdded
```

<a id="sym-375657"></a>

## UNiagaraVolumeRendererProperties::GetOptionalAttributes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 297 · function

```
const TArray<FNiagaraVariable> & UNiagaraVolumeRendererProperties::GetOptionalAttributes()
```

Границы Ctags · строки 297–308

```
299 Объявляет — using namespace NiagaraVolumeRendererPropertiesLocal;
301 Объявляет — static TArray<FNiagaraVariable> Attrs;
302 Если (Attrs.Num() == 0)
304   Вызывает Attrs.Add(SYS_PARAM_PARTICLES_POSITION)
307 Возвращает Attrs
```

<a id="sym-375658"></a>

## UNiagaraVolumeRendererProperties::GetRendererTooltipWidgets

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 310 · function

```
void UNiagaraVolumeRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

AST · строки 310–313

```
312 Вызывает OutWidgets.Add(SNew(STextBlock).Text(LOCTEXT("VolumeRenderer", "Volume Renderer")))
```

<a id="sym-375659"></a>

## UNiagaraVolumeRendererProperties::GetRendererFeedback

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 315 · function

```
void UNiagaraVolumeRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

AST · строки 315–343

```
317 Вызывает Super::GetRendererFeedback(InEmitter, OutErrors, OutWarnings, OutInfo)
319 Если ( const FVersionedNiagaraEmitterData* EmitterData = InEmitter.GetEmitterData() )
321   Если (SourceMode == ENiagaraRendererSourceDataMode::Particles && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
323     Вызывает OutErrors.Emplace( LOCTEXT("GPUNotSupportedDesc", "Volume renderer does not support reading from GPU particles."), LOCTEXT("GPUNotSupportedSummary", "GPU particles not support.") //LOCTEXT("GPUNotSupportedFix", "Switch emitter to CPU particles."), //FNiagaraRendererFeedbackFix::CreateLambda( // [this]() // { // const_cast<UNiagaraRibbonRendererProperties*>(this)->MultiPlaneCount = FMath::Clamp(this->MultiPlaneCount - 1, 1, 16); // } //), )
337 Если (MaterialParameters.HasAnyBindings())
339   Объявляет — TArray<UMaterialInterface*> Materials;
340   Вызывает GetUsedMaterials(nullptr, Materials)
341   Вызывает MaterialParameters.GetFeedback(Materials, OutWarnings)
```

<a id="sym-375660"></a>

## UNiagaraVolumeRendererProperties::GetBoundAttributes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 345 · function

```
TArray<FNiagaraVariable> UNiagaraVolumeRendererProperties::GetBoundAttributes() const
```

AST · строки 345–361

```
347 Объявляет — TArray<FNiagaraVariable> BoundAttributes = Super::GetBoundAttributes();
348 Вызывает BoundAttributes.Reserve(BoundAttributes.Num() + MaterialParameters.AttributeBindings.Num() + 1)
350 Перебор — for (const FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
352   Вызывает BoundAttributes.AddUnique(MaterialParamBinding.GetParamMapBindableVariable())
355 Если (MaterialParameterBinding.IsSetToDefault() == false)
357   Вызывает BoundAttributes.AddUnique(MaterialParameterBinding.AliasedParameter)
360 Возвращает BoundAttributes
```

<a id="sym-375661"></a>

## UNiagaraVolumeRendererProperties::RenameVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 363 · function

```
void UNiagaraVolumeRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

AST · строки 363–369

```
365 Вызывает Super::RenameVariable(OldVariable, NewVariable, InEmitter)
366 Ветка препроцессора — #if WITH_EDITORONLY_DATA
367   Вызывает MaterialParameters.RenameVariable(OldVariable, NewVariable, InEmitter, GetCurrentSourceMode())
```

<a id="sym-375662"></a>

## UNiagaraVolumeRendererProperties::RemoveVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 371 · function

```
void UNiagaraVolumeRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

AST · строки 371–377

```
373 Вызывает Super::RemoveVariable(OldVariable, InEmitter)
374 Ветка препроцессора — #if WITH_EDITORONLY_DATA
375   Вызывает MaterialParameters.RemoveVariable(OldVariable, InEmitter, GetCurrentSourceMode())
```

<a id="sym-375663"></a>

## UNiagaraVolumeRendererProperties::UpdateMICs

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraVolumeRendererProperties.cpp, строка 380 · function

```
void UNiagaraVolumeRendererProperties::UpdateMICs()
```

AST · строки 380–385

```
382 Ветка препроцессора — #if WITH_EDITORONLY_DATA
383   Вызывает UpdateMaterialParametersMIC(MaterialParameters, Material, MICMaterial)
```

<a id="sym-375664"></a>

## __anoneae61c380102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 144 · function

```
__anoneae61c380102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 144–152

```
143 Захват лямбды — []
145 Объявляет — FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World);
146 Если (WorldManager != nullptr && GLog != nullptr)
148   Объявляет — const bool bDetailed = Args.Num() > 0 ? FCString::Atoi(*Args[0]) != 0 : false;
150   Вызывает WorldManager->DumpDetails(*GLog, bDetailed)
```

<a id="sym-375665"></a>

## __anoneae61c380202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 220 · function

```
__anoneae61c380202(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 220–233

```
219 Захват лямбды — []
221 Если ( FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World) )
223   Если (Args.Num() != 1)
225     Вызывает UE_LOGF(LogNiagara, Log, "fx.Niagara.Debug.PlaybackMode %d", (int32)WorldManager->GetDebugPlaybackMode())
227   Иначе
229     Объявляет — const ENiagaraDebugPlaybackMode PlaybackMode = FMath::Clamp((ENiagaraDebugPlaybackMode)FCString::Atoi(*Args[0]), ENiagaraDebugPlaybackMode::Play, ENiagaraDebugPlaybackMode::Step);
230     Вызывает WorldManager->SetDebugPlaybackMode(PlaybackMode)
```

<a id="sym-375666"></a>

## __anoneae61c380302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 242 · function

```
__anoneae61c380302(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 242–255

```
241 Захват лямбды — []
243 Если ( FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World) )
245   Если (Args.Num() != 1)
247     Вызывает UE_LOGF(LogNiagara, Log, "fx.Niagara.Debug.PlaybackRate %5.2f", WorldManager->GetDebugPlaybackRate())
249   Иначе
251     Объявляет — const float PlaybackRate = FCString::Atof(*Args[0]);
252     Вызывает WorldManager->SetDebugPlaybackRate(PlaybackRate)
```

<a id="sym-375667"></a>

## __anoneae61c380402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 267 · function

```
__anoneae61c380402(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 267–288

```
266 Захват лямбды — []
268 Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
270   Если (Args.Num() != 1 || Args[0].IsNumeric() == false)
272     Вызывает UE_LOGF(LogNiagara, Log, "fx.Niagara.ScalabililityCullingMode %d", (int32)WorldManager->GetScalabilityCullingMode())
273     Вызывает UE_LOGF(LogNiagara, Log, "Set scalability culling mode")
274     Вызывает UE_LOGF(LogNiagara, Log, "0 - Enabled. Culling is enabled as normal.")
275     Вызывает UE_LOGF(LogNiagara, Log, "1 - Paused. No culling will occur but FX will still be tracked internally so culling can be resumed correctly later.")
276     Вызывает UE_LOGF(LogNiagara, Log, "2 - Disabled. No culling will occur and no FX will be tracked. Culling may not work correctly for some FX if enabled again after this.")
278   Иначе
280     Объявляет — const ENiagaraScalabilityCullingMode CullingMode = FMath::Clamp((ENiagaraScalabilityCullingMode)FCString::Atoi(*Args[0]), ENiagaraScalabilityCullingMode::Enabled, ENiagaraScalabilityCullingMode::Disabled);
281     Вызывает WorldManager->SetScalabilityCullingMode(CullingMode)
284 Иначе
286   Вызывает UE_LOGF(LogNiagara, Warning, "Cannot set Niagara Scalability Culling Mode on a null world.")
```

<a id="sym-375668"></a>

## FNiagaraWorldManager::bInvalidateCachedSystemScalabilityData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 309 · prototype

```
std::atomic<bool> FNiagaraWorldManager::bInvalidateCachedSystemScalabilityData(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-375669"></a>

## NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 317 · function

```
void NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks()
```

AST · строки 317–324

```
319 Объявляет — TFunction<void()> Callback;
320 Цикл с условием — while (GlobalDeferredCallbacks.Dequeue(Callback))
322   Вызывает Callback()
```

<a id="sym-375670"></a>

## NiagaraWorldManagerInternal::GetNiagaraTickGroup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 326 · function

```
int NiagaraWorldManagerInternal::GetNiagaraTickGroup(ETickingGroup TickGroup)
```

AST · строки 326–330

```
328 Объявляет — const int ActualTickGroup = FMath::Clamp(TickGroup - NiagaraFirstTickGroup, 0, NiagaraNumTickGroups - 1);
329 Возвращает ActualTickGroup
```

<a id="sym-375671"></a>

## NiagaraWorldManagerInternal::GetTickingGroupFromNiagara

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 332 · function

```
ETickingGroup NiagaraWorldManagerInternal::GetTickingGroupFromNiagara(int ActualTickGroup)
```

AST · строки 332–336

```
334 Объявляет — const int32 TickGroup = FMath::Clamp(ActualTickGroup + NiagaraFirstTickGroup, 0, TG_MAX - 1);
335 Возвращает ETickingGroup(TickGroup)
```

<a id="sym-375672"></a>

## NiagaraWorldManagerInternal::GetNiagaraTickGroupPriority

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 338 · function

```
bool NiagaraWorldManagerInternal::GetNiagaraTickGroupPriority(int32 NiagaraTickGroup)
```

Результат определяет оператор >= для левого операнда NiagaraTickGroup и правого операнда GFirstHighPriTickGroup.

AST · строки 338–341

```
340 Возвращает NiagaraTickGroup >= GFirstHighPriTickGroup
```

<a id="sym-375673"></a>

## NiagaraWorldManagerInternal::__anoneae61c380502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 351 · function

```
NiagaraWorldManagerInternal::__anoneae61c380502(IConsoleVariable*)
```

Лямбда AST · строки 351–361

```
350 Захват лямбды — []
352 Вызывает FNiagaraWorldManager::ForAllWorldManagers( [](FNiagaraWorldManager& WorldManager) { for (int32 i=0; i < NiagaraNumTickGroups; ++i) { WorldManager.SetTickGroupPriority(i, GetNiagaraTickGroupPriority(i)); } } )
```

<a id="sym-375674"></a>

## NiagaraWorldManagerInternal::__anoneae61c380502::__anoneae61c380602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 354 · function

```
NiagaraWorldManagerInternal::__anoneae61c380502::__anoneae61c380602(FNiagaraWorldManager& WorldManager)
```

Лямбда AST · строки 354–359

```
353 Захват лямбды — []
355 Цикл — for (int32 i=0; i < NiagaraNumTickGroups; ++i)
357   Вызывает WorldManager.SetTickGroupPriority(i, GetNiagaraTickGroupPriority(i))
```

<a id="sym-375675"></a>

## FNiagaraWorldManagerTickFunction::ExecuteTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 379 · function

```
void FNiagaraWorldManagerTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 379–383

```
381 Вызывает check(Owner)
382 Вызывает Owner->Tick(TickPass, TickGroup, DeltaTime, MyCompletionGraphEvent)
```

<a id="sym-375676"></a>

## FNiagaraWorldManagerTickFunction::DiagnosticMessage

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 385 · function

```
FString FNiagaraWorldManagerTickFunction::DiagnosticMessage()
```

AST · строки 385–390

```
387 Объявляет — static const UEnum* EnumType = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Engine.ETickingGroup"));
389 Возвращает TEXT("FNiagaraWorldManagerTickFunction::Tick(") + EnumType->GetNameStringByIndex(static_cast<uint32>(TickGroup)) + TEXT(")")
```

<a id="sym-375677"></a>

## FNiagaraWorldManagerTickFunction::DiagnosticContext

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 392 · function

```
FName FNiagaraWorldManagerTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 392–395

```
394 Возвращает FName(TEXT("FNiagaraWorldManagerTickFunction"))
```

<a id="sym-375678"></a>

## FNiagaraWorldManager::SetScalabilityCullingMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 401 · function

```
void FNiagaraWorldManager::SetScalabilityCullingMode(ENiagaraScalabilityCullingMode NewMode)
```

AST · строки 401–415

```
404 Если (ScalabilityCullingMode != NewMode)
406   Вызывает FFXBudget::Reset()
407   Записывает в ScalabilityCullingMode значение NewMode
409   Объявляет — auto UpdateScalability = [](FNiagaraWorldManager& WorldMan) { WorldMan.UpdateScalabilityManagers(0.01f, false); };
413   Вызывает ForAllWorldManagers(UpdateScalability)
```

<a id="sym-375679"></a>

## FNiagaraWorldManager::SetScalabilityCullingMode::__anoneae61c380702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 410 · function

```
FNiagaraWorldManager::SetScalabilityCullingMode::__anoneae61c380702(FNiagaraWorldManager& WorldMan)
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — []
411 Вызывает WorldMan.UpdateScalabilityManagers(0.01f, false)
```

<a id="sym-375680"></a>

## FNiagaraWorldManager::FNiagaraWorldManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 417 · function

```
FNiagaraWorldManager::FNiagaraWorldManager()
```

AST · строки 417–424

```
418 Инициализирует — : World(nullptr) , ActiveNiagaraTickGroup(-1) , bUseTickPasses(GNiagaraWorldManagerUseTickPasses) , bAppHasFocus(true) , DataChannelManager(new FNiagaraDataChannelManager(this))
423 Пустое тело функции.
```

<a id="sym-375681"></a>

## FNiagaraWorldManager::Init

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 426 · function

```
void FNiagaraWorldManager::Init(UWorld * InWorld)
```

AST · строки 426–487

```
429 Записывает в ComponentPool значение nullptr
430 Записывает в bPoolIsPrimed значение false
431 Записывает в ActiveNiagaraTickGroup значение -1
432 Записывает в bAppHasFocus значение true
433 Записывает в bIsTearingDown значение false
434 Записывает в bIsCleaningUp значение false
435 Записывает в WorldLoopTime значение 0.0f
436 Записывает в RequestedDebugPlaybackMode значение ENiagaraDebugPlaybackMode::Play
437 Записывает в DebugPlaybackMode значение ENiagaraDebugPlaybackMode::Play
438 Записывает в DebugPlaybackRate значение 1.0f
440 Записывает в World значение InWorld
442 Записывает в LastRenderThreadUpdateTime значение MakeShared<std::atomic<float>>()
443 Вызывает LastRenderThreadUpdateTime->store(InWorld->GetTimeSeconds())
445 Записывает в ComponentPool значение NewObject<UNiagaraComponentPool>()
447 Цикл — for (int32 TickGroup = 0; TickGroup < NiagaraNumTickGroups; ++TickGroup)
449   Цикл — for (int32 iTickPass=0; iTickPass < int32(ENiagaraWorldManagerTickPass::Num); ++iTickPass )
451     Объявляет — const ENiagaraWorldManagerTickPass TickPass = ENiagaraWorldManagerTickPass(iTickPass);
453     Объявляет — FNiagaraWorldManagerTickFunction& TickFunc = TickFunctions[TickGroup][iTickPass];
454     Записывает в TickFunc.TickGroup значение ETickingGroup(NiagaraFirstTickGroup + TickGroup)
455     Записывает в TickFunc.EndTickGroup значение TickPass == ENiagaraWorldManagerTickPass::Overlapping ? TG_LastDemotable : (ETickingGroup)TickFunc.TickGroup
456     Записывает в TickFunc.bCanEverTick значение true
457     Записывает в TickFunc.bStartWithTickEnabled значение TickPass == ENiagaraWorldManagerTickPass::Overlapping
458     Записывает в TickFunc.bAllowTickOnDedicatedServer значение false
459     Записывает в TickFunc.bHighPriority значение NiagaraWorldManagerInternal::GetNiagaraTickGroupPriority(TickGroup)
460     Записывает в TickFunc.Owner значение this
461     Записывает в TickFunc.TickPass значение TickPass
462     Вызывает TickFunc.SetTickFunctionEnable(TickFunc.bStartWithTickEnabled)
463     Вызывает TickFunc.RegisterTickFunction(InWorld->PersistentLevel)
464     Если (iTickPass > 0)
466       Вызывает TickFunc.AddPrerequisite(ComponentPool, TickFunctions[TickGroup][iTickPass - 1])
475 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
476   Вызывает NiagaraDebugHud.Reset(new FNiagaraDebugHud(World))
478 Ветка препроцессора — #if WITH_NIAGARA_LEAK_DETECTOR
479   Если ( World->IsGameWorld() )
481     Вызывает ComponentLeakDetector.Reset(new FNiagaraComponentLeakDetector())
486 Вызывает FNiagaraComponentSettings::UpdateSettings()
```

<a id="sym-375682"></a>

## FNiagaraWorldManager::OnPostWorldInit

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 489 · function

```
void FNiagaraWorldManager::OnPostWorldInit()
```

AST · строки 489–495

```
491 Если (NiagaraRollbackCVars::DelayNDCManagerInitialiation == false)
493   Вызывает DataChannelManager->Init()
```

<a id="sym-375683"></a>

## FNiagaraWorldManager::~FNiagaraWorldManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 497 · function

```
FNiagaraWorldManager::~FNiagaraWorldManager()
```

Передаёт управление OnWorldCleanup с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает OnWorldCleanup(true, true)
```

<a id="sym-375684"></a>

## FNiagaraWorldManager::Get

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 502 · function

```
FNiagaraWorldManager * FNiagaraWorldManager::Get(const UWorld * World)
```

AST · строки 502–513

```
504 Объявляет — FNiagaraWorldManager** OutWorld = WorldManagers.Find(World);
505 Если (OutWorld == nullptr)
507   Вызывает UE_LOGF(LogNiagara, Warning, "Calling FNiagaraWorldManager::Get \"%ls\", but Niagara has never encountered this world before. " " This means that WorldInit never happened. This may happen in some edge cases in the editor, like saving invisible child levels, " "in which case the calling context needs to be safe against this returning nullptr.", World ? *World->GetName() : TEXT("nullptr"))
510   Возвращает nullptr
512 Возвращает *OutWorld
```

<a id="sym-375685"></a>

## FNiagaraWorldManager::OnStartup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 515 · function

```
void FNiagaraWorldManager::OnStartup()
```

AST · строки 515–551

```
517 Записывает в OnWorldInitHandle значение FWorldDelegates::OnPreWorldInitialization.AddStatic(&FNiagaraWorldManager::OnWorldInit)
518 Записывает в OnPostWorldInitHandle значение FWorldDelegates::OnPostWorldInitialization.AddStatic(&FNiagaraWorldManager::OnPostWorldInit)
519 Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddStatic(&FNiagaraWorldManager::OnWorldCleanup)
520 Записывает в OnPostWorldCleanupHandle значение FWorldDelegates::OnPostWorldCleanup.AddStatic(&FNiagaraWorldManager::OnPostWorldCleanup)
521 Записывает в OnPreWorldFinishDestroyHandle значение FWorldDelegates::OnPreWorldFinishDestroy.AddStatic(&FNiagaraWorldManager::OnPreWorldFinishDestroy)
522 Записывает в OnWorldBeginTearDownHandle значение FWorldDelegates::OnWorldBeginTearDown.AddStatic(&FNiagaraWorldManager::OnWorldBeginTearDown)
523 Записывает в TickWorldStartHandle значение FWorldDelegates::OnWorldTickStart.AddStatic(&FNiagaraWorldManager::TickWorldStart)
524 Записывает в TickWorldEndHandle значение FWorldDelegates::OnWorldTickEnd.AddStatic(&FNiagaraWorldManager::TickWorldEnd)
525 Записывает в TickWorldHandle значение FWorldDelegates::OnWorldPostActorTick.AddStatic(&FNiagaraWorldManager::TickWorld)
526 Записывает в OnWorldPreActorTickHandle значение FWorldDelegates::OnWorldPreActorTick.AddStatic(&FNiagaraWorldManager::OnWorldPreActorTick)
527 Записывает в OnWorldPreSendAllEndOfFrameUpdatesHandle значение FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.AddLambda( [](UWorld* InWorld) { if ( FNiagaraWorldManager* FoundManager = WorldManagers.FindRef(InWorld) ) { FoundManager->PreSendAllEndOfFrameUpdates(); } } )
537 Записывает в PreGCHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddStatic(&FNiagaraWorldManager::OnPreGarbageCollect)
538 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddStatic(&FNiagaraWorldManager::OnPostReachabilityAnalysis)
539 Записывает в PostGCHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&FNiagaraWorldManager::OnPostGarbageCollect)
540 Записывает в PreGCBeginDestroyHandle значение FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.AddStatic(&FNiagaraWorldManager::OnPreGarbageCollectBeginDestroy)
542 Если ( FApp::CanEverRender() )
544   Записывает в ViewTargetChangedHandle значение FGameDelegates::Get().GetViewTargetChangedDelegate().AddLambda( [](APlayerController* PC, AActor* OldTarget, AActor* NewTarget) { OnRefreshOwnerAllowsScalability(); } )
```

<a id="sym-375686"></a>

## FNiagaraWorldManager::OnStartup::__anoneae61c380802

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 529 · function

```
FNiagaraWorldManager::OnStartup::__anoneae61c380802(UWorld* InWorld)
```

Лямбда AST · строки 529–534

```
528 Захват лямбды — []
530 Если ( FNiagaraWorldManager* FoundManager = WorldManagers.FindRef(InWorld) )
532   Вызывает FoundManager->PreSendAllEndOfFrameUpdates()
```

<a id="sym-375687"></a>

## FNiagaraWorldManager::OnStartup::__anoneae61c380902

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 546 · function

```
FNiagaraWorldManager::OnStartup::__anoneae61c380902(APlayerController* PC, AActor* OldTarget, AActor* NewTarget)
```

Лямбда AST · строки 546–548

```
545 Захват лямбды — []
547 Вызывает OnRefreshOwnerAllowsScalability()
```

<a id="sym-375688"></a>

## FNiagaraWorldManager::OnShutdown

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 553 · function

```
void FNiagaraWorldManager::OnShutdown()
```

AST · строки 553–591

```
555 Вызывает FWorldDelegates::OnPreWorldInitialization.Remove(OnWorldInitHandle)
556 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitHandle)
557 Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
558 Вызывает FWorldDelegates::OnPostWorldCleanup.Remove(OnPostWorldCleanupHandle)
559 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.Remove(OnPreWorldFinishDestroyHandle)
560 Вызывает FWorldDelegates::OnWorldBeginTearDown.Remove(OnWorldBeginTearDownHandle)
561 Вызывает FWorldDelegates::OnWorldTickStart.Remove(TickWorldStartHandle)
562 Вызывает FWorldDelegates::OnWorldTickEnd.Remove(TickWorldEndHandle)
563 Вызывает FWorldDelegates::OnWorldPreActorTick.Remove(OnWorldPreActorTickHandle)
564 Вызывает FWorldDelegates::OnWorldPostActorTick.Remove(TickWorldHandle)
565 Вызывает FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.Remove(OnWorldPreSendAllEndOfFrameUpdatesHandle)
566 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(PreGCHandle)
567 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
568 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGCHandle)
569 Вызывает FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.Remove(PreGCBeginDestroyHandle)
571 Если ( ViewTargetChangedHandle.IsValid() )
573   Вызывает FGameDelegates::Get().GetViewTargetChangedDelegate().Remove(ViewTargetChangedHandle)
577 Если (!ensure(WorldManagers.Num() == 0))
579   Перебор — for (TPair<UWorld*, FNiagaraWorldManager*> Pair : WorldManagers)
581     Объявляет — FNiagaraWorldManager* WorldMan = Pair.Value;
582     Если (ensure(WorldMan))
584       Операция — delete WorldMan
587     Записывает в Pair.Value значение nullptr
589   Вызывает WorldManagers.Empty()
```

<a id="sym-375689"></a>

## FNiagaraWorldManager::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 593 · function

```
void FNiagaraWorldManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 593–615

```
597 Вызывает Collector.AddReferencedObjects(ParameterCollections)
598 Вызывает Collector.AddReferencedObject(ComponentPool)
599 Перебор — for (auto& Pair : ScalabilityManagers)
601   Объявляет — auto& EffectType = Pair.Key;
602   Объявляет — FNiagaraScalabilityManager& ScalabilityMan = Pair.Value;
604   Вызывает Collector.AddReferencedObject(EffectType)
605   Вызывает ScalabilityMan.AddReferencedObjects(Collector)
608 Вызывает Collector.AddReferencedObjects(CullProxyMap)
610 Вызывает Collector.AddReferencedObjects(ReferencedObjects)
612 Вызывает DataChannelManager->AddReferencedObjects(Collector)
614 Вызывает Collector.AddReferencedObjects(DataManagers)
```

<a id="sym-375690"></a>

## FNiagaraWorldManager::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 617 · function

```
FString FNiagaraWorldManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraWorldManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает TEXT("FNiagaraWorldManager")
```

<a id="sym-375691"></a>

## FNiagaraWorldManager::GetCullProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 622 · function

```
UNiagaraCullProxyComponent * FNiagaraWorldManager::GetCullProxy(UNiagaraComponent * Component)
```

AST · строки 622–661

```
624 Объявляет — UNiagaraSystem* System = Component->GetAsset();
627 Объявляет — bool bIsWorldCleaningUp = NiagaraRollbackCVars::NewWorldCleanup && (bIsTearingDown || bIsCleaningUp);
628 Если (ensure(System) && GNiagaraAllowCullProxies && bIsWorldCleaningUp == false)
630   Объявляет — auto& CullProxy = CullProxyMap.FindOrAdd(System);
632   Если (CullProxy == nullptr)
634     Записывает в CullProxy значение NewObject<UNiagaraCullProxyComponent>(GetWorld())
635     Вызывает CullProxy->SetAsset(System)
636     Вызывает CullProxy->SetAllowScalability(false)
638     Записывает в CullProxy->bAutoActivate значение true
639     Вызывает CullProxy->SetAutoDestroy(false)
640     Записывает в CullProxy->bAllowAnyoneToDestroyMe значение true
641     Вызывает CullProxy->RegisterComponentWithWorld(World)
642     Вызывает CullProxy->SetAbsolute(true, true, true)
643     Вызывает CullProxy->SetWorldLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
644     Вызывает CullProxy->SetRelativeScale3D(FVector::OneVector)
646     Вызывает CullProxy->Activate(true)
647     Вызывает CullProxy->SetPaused(true)
650     Объявляет — float MaxDist = System->GetScalabilitySettings().MaxDistance;
651     Вызывает CullProxy->SetPreviewLODDistance(true, MaxDist * 0.999f, MaxDist)
655     Вызывает Component->GetOverrideParameters().CopyParametersTo(CullProxy->GetOverrideParameters(), false, FNiagaraParameterStore::EDataInterfaceCopyMethod::Value)
658   Возвращает CullProxy
660 Возвращает nullptr
```

<a id="sym-375692"></a>

## FNiagaraWorldManager::TickParameterCollections

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 663 · function

```
void FNiagaraWorldManager::TickParameterCollections()
```

AST · строки 663–674

```
665 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraWorldManTickParamCollections)
666 Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraTickParameterCollections)
669 Перебор — for (TPair<UNiagaraParameterCollection*, UNiagaraParameterCollectionInstance*> CollectionInstPair : ParameterCollections)
671   Вызывает check(CollectionInstPair.Value)
672   Вызывает CollectionInstPair.Value->Tick(World)
```

<a id="sym-375693"></a>

## FNiagaraWorldManager::GetParameterCollection

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 676 · function

```
UNiagaraParameterCollectionInstance * FNiagaraWorldManager::GetParameterCollection(UNiagaraParameterCollection * Collection)
```

AST · строки 676–699

```
678 Если (!Collection || !HasActiveWorld())
680   Возвращает nullptr
683 Объявляет — auto* OverrideInst = ParameterCollections.Find(Collection);
684 Если (!OverrideInst)
686   Объявляет — UNiagaraParameterCollectionInstance* DefaultInstance = Collection->GetDefaultInstance();
687   Записывает в OverrideInst значение &ParameterCollections.Add(Collection)
688   Записывает в *OverrideInst значение CastChecked<UNiagaraParameterCollectionInstance>(StaticDuplicateObject(DefaultInstance, World))
689   Ветка препроцессора — #if WITH_EDITOR
691     Вызывает DefaultInstance->GetParameterStore().Bind(&(*OverrideInst)->GetParameterStore())
694   Вызывает (*OverrideInst)->Bind(World)
697 Вызывает check(OverrideInst && *OverrideInst)
698 Возвращает *OverrideInst
```

<a id="sym-375694"></a>

## FNiagaraWorldManager::CleanupParameterCollections

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 701 · function

```
void FNiagaraWorldManager::CleanupParameterCollections()
```

AST · строки 701–717

```
703 Перебор — for (TPair<UNiagaraParameterCollection*, UNiagaraParameterCollectionInstance*> CollectionInstPair : ParameterCollections)
705   Объявляет — UNiagaraParameterCollection* Collection = CollectionInstPair.Key;
706   Объявляет — UNiagaraParameterCollectionInstance* CollectionInst = CollectionInstPair.Value;
708   Вызывает CollectionInst->Unbind(World)
710   Ветка препроцессора — #if WITH_EDITOR
712     Объявляет — UNiagaraParameterCollectionInstance* DefaultInst = Collection->GetDefaultInstance();
713     Вызывает DefaultInst->GetParameterStore().Unbind(&CollectionInst->GetParameterStore())
716 Вызывает ParameterCollections.Empty()
```

<a id="sym-375695"></a>

## FNiagaraWorldManager::GetSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 719 · function

```
FNiagaraSystemSimulationRef FNiagaraWorldManager::GetSystemSimulation(ETickingGroup TickGroup,UNiagaraSystem * System)
```

AST · строки 719–775

```
721 Вызывает LLM_SCOPE(ELLMTag::Niagara)
723 Объявляет — int32 ActualTickGroup = NiagaraWorldManagerInternal::GetNiagaraTickGroup(TickGroup);
724 Если (ActiveNiagaraTickGroup == ActualTickGroup)
726   Объявляет — int32 DemotedTickGroup = NiagaraWorldManagerInternal::GetNiagaraTickGroup((ETickingGroup)(TickGroup + 1));
727   Записывает в ActualTickGroup значение DemotedTickGroup == ActualTickGroup ? 0 : DemotedTickGroup
730   Записывает в TickGroup значение NiagaraWorldManagerInternal::GetTickingGroupFromNiagara(ActualTickGroup)
733 Объявляет — const bool bCanOverlapTickGroups = System->AsyncWorkCanOverlapTickGroups();
734 Объявляет — const ENiagaraWorldManagerTickPass TickPass = bCanOverlapTickGroups || bUseTickPasses == false ? ENiagaraWorldManagerTickPass::Overlapping : ENiagaraWorldManagerTickPass::NoneOverlapping;
735 Объявляет — FNiagaraSystemSimulationRef* SimPtr = SystemSimulations[ActualTickGroup][int(TickPass)].Find(System);
736 Если (SimPtr != nullptr)
738   Возвращает *SimPtr
741 Объявляет — FNiagaraSystemSimulationRef Sim = MakeShared<FNiagaraSystemSimulation, ESPMode::ThreadSafe>();
742 Вызывает SystemSimulations[ActualTickGroup][int(TickPass)].Add(System, Sim)
743 Вызывает Sim->Init(System, World, false, TickGroup, FNiagaraParameterCollectionResolver(nullptr, System, this))
746 Если (bUseTickPasses == false)
752   Если (!bCanOverlapTickGroups)
754     Записывает в TickFunctions[ActualTickGroup][int(TickPass)].EndTickGroup значение (ETickingGroup)ActualTickGroup
758 Иначе
761   Если (TickFunctions[ActualTickGroup][int(TickPass)].IsTickFunctionEnabled() == false )
763     Вызывает TickFunctions[ActualTickGroup][int(TickPass)].SetTickFunctionEnable(true)
767 Ветка препроцессора — #if WITH_EDITOR
768   Если (!SystemPostChangeDelegateHandles.Contains(System))
770     Вызывает SystemPostChangeDelegateHandles.Emplace(System, System->OnSystemPostEditChange().AddRaw(this, &FNiagaraWorldManager::OnSystemPostChange))
774 Возвращает Sim
```

<a id="sym-375696"></a>

## FNiagaraWorldManager::DestroySystemSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 777 · function

```
void FNiagaraWorldManager::DestroySystemSimulation(UNiagaraSystem * System)
```

AST · строки 777–806

```
779 Цикл — for ( int TG=0; TG < NiagaraNumTickGroups; ++TG )
781   Цикл — for (int iTickPass=0; iTickPass < int(ENiagaraWorldManagerTickPass::Num); ++iTickPass)
783     Объявляет — FNiagaraSystemSimulationRef* Simulation = SystemSimulations[TG][iTickPass].Find(System);
784     Если (Simulation != nullptr)
786       Вызывает SimulationsWithPostActorWork.Remove(*Simulation)
787       Вызывает SimulationsWithEndOfFrameWait.Remove(*Simulation)
789       Вызывает (*Simulation)->Destroy()
790       Вызывает SystemSimulations[TG][iTickPass].Remove(System)
794 Если (ComponentPool)
796   Вызывает ComponentPool->RemoveComponentsBySystem(System)
799 Ветка препроцессора — #if WITH_EDITOR
800   Если (FDelegateHandle* Handle = SystemPostChangeDelegateHandles.Find(System))
802     Вызывает System->OnSystemPostEditChange().Remove(*Handle)
803     Вызывает SystemPostChangeDelegateHandles.Remove(System)
```

<a id="sym-375697"></a>

## FNiagaraWorldManager::DestroySystemInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 808 · function

```
void FNiagaraWorldManager::DestroySystemInstance(FNiagaraSystemInstancePtr & InPtr)
```

AST · строки 808–813

```
810 Вызывает check(IsInGameThread())
811 Вызывает check(InPtr != nullptr)
812 Вызывает DeferredDeletionQueue.Emplace(MoveTemp(InPtr))
```

<a id="sym-375698"></a>

## FNiagaraWorldManager::OnSystemPostChange

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 816 · function

```
void FNiagaraWorldManager::OnSystemPostChange(UNiagaraSystem * System)
```

AST · строки 816–825

```
818 Если (UNiagaraEffectType* EffectType = System->GetEffectType())
820   Если (FNiagaraScalabilityManager* ScalabilityMan = ScalabilityManagers.Find(EffectType))
822     Вызывает ScalabilityMan->OnSystemPostChange(System)
```

<a id="sym-375699"></a>

## FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed_Internal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 828 · function

```
void FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed_Internal(FNiagaraGpuComputeDispatchInterface * InComputeDispatchInterface)
```

AST · строки 828–835

```
830 Вызывает GetDataChannelManager().OnComputeDispatchInterfaceDestroyed(InComputeDispatchInterface)
834 Вызывает DeferredDeletionQueue.Empty()
```

<a id="sym-375700"></a>

## FNiagaraWorldManager::CleanupTransientObjectsAndManagers

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 837 · function

```
void FNiagaraWorldManager::CleanupTransientObjectsAndManagers()
```

AST · строки 837–859

```
841 Если (ComponentPool)
843   Вызывает ComponentPool->Cleanup(World)
845 Вызывает DataChannelManager->Cleanup()
847 Цикл — for (auto it = CullProxyMap.CreateIterator(); it; ++it)
849   Если (it->Value)
851     Вызывает it->Value->DestroyComponent()
854 Вызывает CullProxyMap.Empty()
856 Вызывает ScalabilityManagers.Empty()
858 Вызывает DataManagers.Empty()
```

<a id="sym-375701"></a>

## FNiagaraWorldManager::OnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 861 · function

```
void FNiagaraWorldManager::OnWorldBeginTearDown()
```

AST · строки 861–872

```
863 Записывает в bIsTearingDown значение true
864 Если (NiagaraRollbackCVars::NewWorldCleanup)
866   Вызывает CleanupTransientObjectsAndManagers()
868 Иначе
870   Вызывает LegacyOnWorldBeginTearDown()
```

<a id="sym-375702"></a>

## FNiagaraWorldManager::OnWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 874 · function

```
void FNiagaraWorldManager::OnWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

AST · строки 874–918

```
876 Записывает в bIsCleaningUp значение true
877 Если (NiagaraRollbackCVars::NewWorldCleanup)
879   Вызывает DeferredMethods.ExecuteAndClear()
881   Вызывает CleanupTransientObjectsAndManagers()
883   Цикл — for (int TG = 0; TG < NiagaraNumTickGroups; ++TG)
885     Цикл — for (int iTickPass = 0; iTickPass < int(ENiagaraWorldManagerTickPass::Num); ++iTickPass)
887       Перебор — for (TPair<UNiagaraSystem*, FNiagaraSystemSimulationRef>& SimPair : SystemSimulations[TG][iTickPass])
889         Вызывает SimPair.Value->Destroy()
891       Вызывает SystemSimulations[TG][iTickPass].Empty()
894   Вызывает CleanupParameterCollections()
896   Вызывает SimulationsWithPostActorWork.Empty()
897   Вызывает SimulationsWithEndOfFrameWait.Empty()
899   Вызывает DeferredDeletionQueue.Empty()
901   Вызывает DIGeneratedData.Empty()
903   Ветка препроцессора — #if WITH_EDITOR
904     Цикл — for (FSystemDelegateMap::TConstIterator DelegateIt(SystemPostChangeDelegateHandles); DelegateIt; ++DelegateIt)
906       Если (UNiagaraSystem* System = DelegateIt.Key().Get())
908         Вызывает System->OnSystemPostEditChange().Remove(DelegateIt.Value())
911     Вызывает SystemPostChangeDelegateHandles.Empty()
914 Иначе
916   Вызывает LegacyOnWorldCleanup(bSessionEnded, bCleanupResources)
```

<a id="sym-375703"></a>

## FNiagaraWorldManager::OnPostWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 920 · function

```
void FNiagaraWorldManager::OnPostWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

AST · строки 920–931

```
922 Если (NiagaraRollbackCVars::NewWorldCleanup)
925   Вызывает OnWorldCleanup(bSessionEnded, bCleanupResources)
927 Иначе
929   Вызывает LegacyOnPostWorldCleanup(bSessionEnded, bCleanupResources)
```

<a id="sym-375704"></a>

## FNiagaraWorldManager::LegacyOnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 936 · function

```
void FNiagaraWorldManager::LegacyOnWorldBeginTearDown()
```

AST · строки 936–946

```
938 Записывает в bIsTearingDown значение true
939 Если (ComponentPool)
941   Вызывает ComponentPool->Cleanup(World)
943 Вызывает DataChannelManager->Cleanup()
945 Вызывает DataManagers.Empty()
```

<a id="sym-375705"></a>

## FNiagaraWorldManager::LegacyOnWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 948 · function

```
void FNiagaraWorldManager::LegacyOnWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

AST · строки 948–995

```
950 Записывает в bIsCleaningUp значение true
952 Вызывает DeferredMethods.ExecuteAndClear()
953 Если (ComponentPool)
955   Вызывает ComponentPool->Cleanup(World)
958 Вызывает DataChannelManager->Cleanup()
960 Вызывает DataManagers.Empty()
962 Цикл — for (int TG = 0; TG < NiagaraNumTickGroups; ++TG)
964   Цикл — for (int iTickPass = 0; iTickPass < int(ENiagaraWorldManagerTickPass::Num); ++iTickPass)
966     Перебор — for (TPair<UNiagaraSystem*, FNiagaraSystemSimulationRef>& SimPair : SystemSimulations[TG][iTickPass])
968       Вызывает SimPair.Value->Destroy()
970     Вызывает SystemSimulations[TG][iTickPass].Empty()
973 Вызывает CleanupParameterCollections()
975 Вызывает SimulationsWithPostActorWork.Empty()
976 Вызывает SimulationsWithEndOfFrameWait.Empty()
978 Вызывает DeferredDeletionQueue.Empty()
980 Вызывает ScalabilityManagers.Empty()
982 Вызывает CullProxyMap.Empty()
983 Вызывает DIGeneratedData.Empty()
985 Ветка препроцессора — #if WITH_EDITOR
986   Цикл — for (FSystemDelegateMap::TConstIterator DelegateIt(SystemPostChangeDelegateHandles); DelegateIt; ++DelegateIt)
988     Если (UNiagaraSystem* System = DelegateIt.Key().Get())
990       Вызывает System->OnSystemPostEditChange().Remove(DelegateIt.Value())
993   Вызывает SystemPostChangeDelegateHandles.Empty()
```

<a id="sym-375706"></a>

## FNiagaraWorldManager::LegacyOnPostWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 997 · function

```
void FNiagaraWorldManager::LegacyOnPostWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

AST · строки 997–1007

```
999 Если (ComponentPool)
1001   Вызывает ComponentPool->Cleanup(World)
1004 Вызывает DataChannelManager->Cleanup()
1006 Вызывает DataManagers.Empty()
```

<a id="sym-375707"></a>

## FNiagaraWorldManager::PreGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1011 · function

```
void FNiagaraWorldManager::PreGarbageCollect()
```

AST · строки 1011–1038

```
1013 Если (GNiagaraWaitOnPreGC)
1015   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraWorldManWaitPreGC)
1019   Вызывает WaitForAsyncWork()
1022 Цикл — for (auto It = ScalabilityManagers.CreateIterator(); It; ++It)
1024   Объявляет — UNiagaraEffectType* EffectType = It.Key();
1025   Объявляет — FNiagaraScalabilityManager& ScalabilityMan = It.Value();
1027   Если (!IsValid(EffectType) || ScalabilityMan.NumRegisteredComponents() == 0)
1029     Вызывает It.RemoveCurrent()
1034 Если ( ObjectPool )
1036   Вызывает ObjectPool->PreGarbageCollect()
```

<a id="sym-375708"></a>

## FNiagaraWorldManager::PostReachabilityAnalysis

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1040 · function

```
void FNiagaraWorldManager::PostReachabilityAnalysis()
```

AST · строки 1040–1057

```
1044 Цикл — for (TObjectIterator<UNiagaraComponent> ComponentIt; ComponentIt; ++ComponentIt)
1046   Объявляет — UNiagaraComponent* Component = *ComponentIt;
1047   Если (IsValid(Component) && !Component->HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
1049     Объявляет — FNiagaraUserRedirectionParameterStore& ParameterStore = Component->GetOverrideParameters();
1050     Если (ParameterStore.GetUObjects().Num() > 0)
1052       Вызывает ParameterStore.MarkUObjectsDirty()
1053       Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-375709"></a>

## FNiagaraWorldManager::PostGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1060 · function

```
void FNiagaraWorldManager::PostGarbageCollect()
```

AST · строки 1060–1081

```
1063 Цикл с условием — while (ScalabilityManagers.Remove(nullptr))
1065 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
1066   Цикл — for (auto It = SystemScalabilityKillCounts.CreateIterator(); It; ++It)
1068     Если (It.Key().IsValid() == false)
1070       Вызывает It.RemoveCurrent()
1075 Ветка препроцессора — #if WITH_NIAGARA_LEAK_DETECTOR
1076   Если (ComponentLeakDetector.IsValid() && HasActiveWorld())
1078     Вызывает ComponentLeakDetector->ReportLeaks(World)
```

<a id="sym-375710"></a>

## FNiagaraWorldManager::PreGarbageCollectBeginDestroy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1083 · function

```
void FNiagaraWorldManager::PreGarbageCollectBeginDestroy()
```

AST · строки 1083–1095

```
1086 Цикл с условием — while (ScalabilityManagers.Remove(nullptr))
1089 Перебор — for (auto& Pair : ScalabilityManagers)
1091   Объявляет — FNiagaraScalabilityManager& ScalabilityMan = Pair.Value;
1092   Объявляет — UNiagaraEffectType* EffectType = Pair.Key;
1093   Вызывает ScalabilityMan.PreGarbageCollectBeginDestroy()
```

<a id="sym-375711"></a>

## FNiagaraWorldManager::RefreshOwnerAllowsScalability

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1097 · function

```
void FNiagaraWorldManager::RefreshOwnerAllowsScalability()
```

AST · строки 1097–1114

```
1099 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraWorldManRefreshOwnerAllowsScalability)
1102 Цикл — for (TObjectIterator<UNiagaraComponent> ComponentIt; ComponentIt; ++ComponentIt)
1104   Вызывает ComponentIt->ResolveOwnerAllowsScalability()
1108 Перебор — for (auto& Pair : ScalabilityManagers)
1110   Объявляет — UNiagaraEffectType* EffectType = Pair.Key;
1111   Объявляет — FNiagaraScalabilityManager& ScalabilityMan = Pair.Value;
1112   Вызывает ScalabilityMan.OnRefreshOwnerAllowsScalability()
```

<a id="sym-375712"></a>

## FNiagaraWorldManager::InitDataChannel

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1116 · function

```
void FNiagaraWorldManager::InitDataChannel(const UNiagaraDataChannel * Channel,bool bForce)
```

AST · строки 1116–1120

```
1118 Вызывает WaitForAsyncWork()
1119 Вызывает GetDataChannelManager().InitDataChannel(Channel, bForce)
```

<a id="sym-375713"></a>

## FNiagaraWorldManager::RemoveDataChannel

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1122 · function

```
void FNiagaraWorldManager::RemoveDataChannel(const UNiagaraDataChannel * Channel)
```

AST · строки 1122–1126

```
1124 Вызывает WaitForAsyncWork()
1125 Вызывает GetDataChannelManager().RemoveDataChannel(Channel)
```

<a id="sym-375714"></a>

## FNiagaraWorldManager::FindDataChannelHandler

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1128 · function

```
UNiagaraDataChannelHandler * FNiagaraWorldManager::FindDataChannelHandler(const UNiagaraDataChannel * Channel)
```

AST · строки 1128–1131

```
1130 Возвращает GetDataChannelManager().FindDataChannelHandler(Channel)
```

<a id="sym-375715"></a>

## FNiagaraWorldManager::WaitForAsyncWork

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1133 · function

```
void FNiagaraWorldManager::WaitForAsyncWork()
```

AST · строки 1133–1141

```
1135 Вызывает ForAllSystemSimulations( [](FNiagaraSystemSimulation& SystemSimulation) { SystemSimulation.WaitForInstancesTickComplete(); } )
```

<a id="sym-375716"></a>

## FNiagaraWorldManager::WaitForAsyncWork::__anoneae61c380a02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1137 · function

```
FNiagaraWorldManager::WaitForAsyncWork::__anoneae61c380a02(FNiagaraSystemSimulation& SystemSimulation)
```

Лямбда AST · строки 1137–1139

```
1136 Захват лямбды — []
1138 Вызывает SystemSimulation.WaitForInstancesTickComplete()
```

<a id="sym-375717"></a>

## FNiagaraWorldManager::OnWorldInit

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1143 · function

```
void FNiagaraWorldManager::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 1143–1154

```
1145 Если (IVS.bCreateFXSystem || !NiagaraRollbackCVars::WorldManagerRespectsWorldCreateFXSystem)
1147   Объявляет — FNiagaraWorldManager*& NewManager = WorldManagers.FindOrAdd(World);
1148   Если (!NewManager)
1150     Записывает в NewManager значение new FNiagaraWorldManager()
1152   Вызывает NewManager->Init(World)
```

<a id="sym-375718"></a>

## FNiagaraWorldManager::OnPostWorldInit

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1156 · function

```
void FNiagaraWorldManager::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 1156–1167

```
1158 Объявляет — FNiagaraWorldManager** Manager = WorldManagers.Find(World);
1159 Если (Manager)
1161   Объявляет — FNiagaraWorldManager* WorldMan = *Manager;
1162   Если (ensure(WorldMan))
1164     Вызывает WorldMan->OnPostWorldInit()
```

<a id="sym-375719"></a>

## FNiagaraWorldManager::OnWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1169 · function

```
void FNiagaraWorldManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 1169–1181

```
1172 Объявляет — FNiagaraWorldManager** Manager = WorldManagers.Find(World);
1173 Если (Manager)
1175   Объявляет — FNiagaraWorldManager* WorldMan = *Manager;
1176   Если (ensure(WorldMan))
1178     Вызывает WorldMan->OnWorldCleanup(bSessionEnded, bCleanupResources)
```

<a id="sym-375720"></a>

## FNiagaraWorldManager::OnPostWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1183 · function

```
void FNiagaraWorldManager::OnPostWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 1183–1195

```
1186 Объявляет — FNiagaraWorldManager** Manager = WorldManagers.Find(World);
1187 Если (Manager)
1189   Объявляет — FNiagaraWorldManager* WorldMan = *Manager;
1190   Если (ensure(WorldMan))
1192     Вызывает WorldMan->OnPostWorldCleanup(bSessionEnded, bCleanupResources)
```

<a id="sym-375721"></a>

## FNiagaraWorldManager::OnPreWorldFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1197 · function

```
void FNiagaraWorldManager::OnPreWorldFinishDestroy(UWorld * World)
```

AST · строки 1197–1209

```
1199 Объявляет — FNiagaraWorldManager** Manager = WorldManagers.Find(World);
1200 Если (Manager)
1202   Объявляет — FNiagaraWorldManager* WorldMan = *Manager;
1203   Если (ensure(WorldMan))
1205     Операция — delete WorldMan
1207   Вызывает WorldManagers.Remove(World)
```

<a id="sym-375722"></a>

## FNiagaraWorldManager::OnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1211 · function

```
void FNiagaraWorldManager::OnWorldBeginTearDown(UWorld * World)
```

AST · строки 1211–1222

```
1213 Объявляет — FNiagaraWorldManager** Manager = WorldManagers.Find(World);
1214 Если (Manager)
1216   Объявляет — FNiagaraWorldManager* WorldMan = *Manager;
1217   Если (ensure(WorldMan))
1219     Вызывает WorldMan->OnWorldBeginTearDown()
```

<a id="sym-375723"></a>

## FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1224 · function

```
void FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed(FNiagaraGpuComputeDispatchInterface * InComputeDispatchInterface)
```

AST · строки 1224–1234

```
1226 Перебор — for (TPair<UWorld*, FNiagaraWorldManager*>& Pair : WorldManagers)
1228   Объявляет — UWorld* World = Pair.Key;
1229   Если (FNiagaraGpuComputeDispatchInterface::Get(World) == InComputeDispatchInterface)
1231     Вызывает Pair.Value->OnComputeDispatchInterfaceDestroyed_Internal(InComputeDispatchInterface)
```

<a id="sym-375724"></a>

## FNiagaraWorldManager::DestroyAllSystemSimulations

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1236 · function

```
void FNiagaraWorldManager::DestroyAllSystemSimulations(class UNiagaraSystem * System)
```

AST · строки 1236–1244

```
1238 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraWorldManager::DestroyAllSystemSimulations)
1240 Перебор — for (TPair<UWorld*, FNiagaraWorldManager*>& Pair : WorldManagers)
1242   Вызывает Pair.Value->DestroySystemSimulation(System)
```

<a id="sym-375725"></a>

## FNiagaraWorldManager::TickWorldStart

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1246 · function

```
void FNiagaraWorldManager::TickWorldStart(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

AST · строки 1246–1252

```
1248 Если (FNiagaraWorldManager* WorldMan = Get(World))
1250   Вызывает WorldMan->TickStart(DeltaSeconds)
```

<a id="sym-375726"></a>

## FNiagaraWorldManager::TickWorldEnd

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1254 · function

```
void FNiagaraWorldManager::TickWorldEnd(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

AST · строки 1254–1260

```
1256 Если (FNiagaraWorldManager* WorldMan = Get(World))
1258   Вызывает WorldMan->TickEnd(DeltaSeconds)
```

<a id="sym-375727"></a>

## FNiagaraWorldManager::TickWorld

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1262 · function

```
void FNiagaraWorldManager::TickWorld(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

AST · строки 1262–1268

```
1264 Если (FNiagaraWorldManager* WorldMan = Get(World))
1266   Вызывает WorldMan->PostActorTick(DeltaSeconds)
```

<a id="sym-375728"></a>

## FNiagaraWorldManager::OnWorldPreActorTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1270 · function

```
void FNiagaraWorldManager::OnWorldPreActorTick(UWorld * InWorld,ELevelTick InLevelTick,float InDeltaSeconds)
```

AST · строки 1270–1276

```
1272 Если (FNiagaraWorldManager* WorldMan = Get(InWorld))
1274   Вызывает WorldMan->PreActorTick(InLevelTick, InDeltaSeconds)
```

<a id="sym-375729"></a>

## FNiagaraWorldManager::OnPreGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1278 · function

```
void FNiagaraWorldManager::OnPreGarbageCollect()
```

AST · строки 1278–1284

```
1280 Перебор — for (TPair<UWorld*, FNiagaraWorldManager*>& Pair : WorldManagers)
1282   Вызывает Pair.Value->PreGarbageCollect()
```

<a id="sym-375730"></a>

## FNiagaraWorldManager::OnPostReachabilityAnalysis

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1286 · function

```
void FNiagaraWorldManager::OnPostReachabilityAnalysis()
```

AST · строки 1286–1293

```
1288 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraWorldManager::OnPostReachabilityAnalysis)
1289 Перебор — for (TPair<UWorld*, FNiagaraWorldManager*>& Pair : WorldManagers)
1291   Вызывает Pair.Value->PostReachabilityAnalysis()
```

<a id="sym-375731"></a>

## FNiagaraWorldManager::OnPostGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1295 · function

```
void FNiagaraWorldManager::OnPostGarbageCollect()
```

AST · строки 1295–1301

```
1297 Перебор — for (TPair<UWorld*, FNiagaraWorldManager*>& Pair : WorldManagers)
1299   Вызывает Pair.Value->PostGarbageCollect()
```

<a id="sym-375732"></a>

## FNiagaraWorldManager::OnPreGarbageCollectBeginDestroy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1303 · function

```
void FNiagaraWorldManager::OnPreGarbageCollectBeginDestroy()
```

AST · строки 1303–1309

```
1305 Перебор — for (TPair<UWorld*, FNiagaraWorldManager*>& Pair : WorldManagers)
1307   Вызывает Pair.Value->PreGarbageCollectBeginDestroy()
```

<a id="sym-375733"></a>

## FNiagaraWorldManager::OnRefreshOwnerAllowsScalability

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1311 · function

```
void FNiagaraWorldManager::OnRefreshOwnerAllowsScalability()
```

AST · строки 1311–1317

```
1313 Перебор — for (TPair<UWorld*, FNiagaraWorldManager*>& Pair : WorldManagers)
1315   Вызывает Pair.Value->RefreshOwnerAllowsScalability()
```

<a id="sym-375734"></a>

## FNiagaraWorldManager::TickStart

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1319 · function

```
void FNiagaraWorldManager::TickStart(float DeltaSeconds)
```

AST · строки 1319–1357

```
1321 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1322 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1323 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraWorldManTick)
1329 Вызывает check(LastRenderThreadUpdateTime.IsValid())
1330 Объявляет — float WorldTime = GetWorld()->GetTimeSeconds();
1331 Записывает в RenderThreadWorldTimeLag значение WorldTime - LastRenderThreadUpdateTime->load(std::memory_order_relaxed)
1332 Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraWorldManagerRTUpdateTime)( [LRT = LastRenderThreadUpdateTime, WorldTime](FRHICommandListImmediate& RHICmdList) { LRT->store(WorldTime, std::memory_order_relaxed); } )
1339 Вызывает DataChannelManager->BeginFrame(DeltaSeconds)
1341 Перебор — for(auto& Pair : DataManagers)
1343   Объявляет — UNiagaraDataManager* Manager = Pair.Value.Get();
1344   Если (Manager)
1346     Вызывает Manager->BeginFrame()
1350 Ветка препроцессора — #if WITH_NIAGARA_LEAK_DETECTOR
1351   Если (ComponentLeakDetector.IsValid() && HasActiveWorld())
1353     Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraLeakDetector)
1354     Вызывает ComponentLeakDetector->Tick(World)
```

<a id="sym-375735"></a>

## FNiagaraWorldManager::TickStart::__anoneae61c380b02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1334 · function

```
FNiagaraWorldManager::TickStart::__anoneae61c380b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1334–1336

```
1333 Захват лямбды — [LRT = LastRenderThreadUpdateTime, WorldTime]
1335 Вызывает LRT->store(WorldTime, std::memory_order_relaxed)
```

<a id="sym-375736"></a>

## FNiagaraWorldManager::TickEnd

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1359 · function

```
void FNiagaraWorldManager::TickEnd(float DeltaSeconds)
```

AST · строки 1359–1401

```
1361 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1362 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1363 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraWorldManTick)
1366 Вызывает FNiagaraSharedObject::FlushDeletionList()
1367 Вызывает NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks()
1371 Вызывает DeferredDeletionQueue.Empty()
1373 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
1375   Если (NiagaraDebugHud != nullptr)
1377     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NiagaraDebugHUD)
1378     Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraDebugHUD)
1379     Вызывает NiagaraDebugHud->GatherSystemInfo()
1383 Если (DebugPlaybackMode == ENiagaraDebugPlaybackMode::Step)
1385   Записывает в RequestedDebugPlaybackMode значение ENiagaraDebugPlaybackMode::Paused
1386   Записывает в DebugPlaybackMode значение ENiagaraDebugPlaybackMode::Paused
1389 Вызывает HandleCSVStats(DeltaSeconds)
1391 Вызывает DataChannelManager->EndFrame(DeltaSeconds)
1393 Перебор — for(auto& Pair : DataManagers)
1395   Объявляет — UNiagaraDataManager* Manager = Pair.Value.Get();
1396   Если (Manager)
1398     Вызывает Manager->EndFrame()
```

<a id="sym-375737"></a>

## FNiagaraWorldManager::PreActorTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1403 · function

```
void FNiagaraWorldManager::PreActorTick(ELevelTick InLevelTick,float InDeltaSeconds)
```

Передаёт управление NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1403–1406

```
1405 Вызывает NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks()
```

<a id="sym-375738"></a>

## FNiagaraWorldManager::PostActorTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1408 · function

```
void FNiagaraWorldManager::PostActorTick(float DeltaSeconds)
```

AST · строки 1408–1498

```
1410 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1411 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1412 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraWorldManTick)
1413 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
1414 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NiagaraPostActorTick_GT)
1416 Вызывает NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks()
1418 Обновляет DeltaSeconds операцией *= с DebugPlaybackRate
1424 Если (SimulationsWithPostActorWork.Num() > 0)
1427   Если (NiagaraWorldManagerInternal::GTickParameterCollectionsOncePerFrame == false)
1429     Вызывает TickParameterCollections()
1433   Цикл — for (int32 i = 0; i < SimulationsWithPostActorWork.Num(); ++i)
1435     Объявляет — FNiagaraSystemSimulationRef& Simulation = SimulationsWithPostActorWork[i];
1436     Если ( Simulation->IsValid() )
1438       Вызывает Simulation->WaitForInstancesTickComplete()
1444   Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraPostActorUpdateTickGroups)
1445   Цикл — for (int32 i = 0; i < SimulationsWithPostActorWork.Num(); ++i)
1447     Объявляет — FNiagaraSystemSimulationRef& Simulation = SimulationsWithPostActorWork[i];
1448     Если (Simulation->IsValid())
1450       Вызывает Simulation->UpdateTickGroups_GameThread()
1456   Объявляет — TArray<FNiagaraSystemSimulationRef> LocalSimulationsWithPostActorWork;
1457   Вызывает Swap(SimulationsWithPostActorWork, LocalSimulationsWithPostActorWork)
1458   Перебор — for (FNiagaraSystemSimulationRef& Simulation : LocalSimulationsWithPostActorWork)
1460     Если (Simulation->IsValid())
1462       Вызывает Simulation->Spawn_GameThread(DeltaSeconds, true)
1467   Цикл — for (int32 i = 0; i < SimulationsWithPostActorWork.Num(); ++i)
1469     Объявляет — FNiagaraSystemSimulationRef& Simulation = SimulationsWithPostActorWork[i];
1470     Если (Simulation->IsValid())
1472       Вызывает Simulation->WaitForInstancesTickComplete()
1475   Вызывает SimulationsWithPostActorWork.Reset()
1479 Вызывает CachedViewInfo.Reset()
1481 Цикл — for (auto it = CullProxyMap.CreateIterator(); it; ++it)
1483   Объявляет — UNiagaraSystem* System = it->Key;
1485   Если (GNiagaraAllowCullProxies && it->Value && System->GetCullProxyMode() != ENiagaraCullProxyMode::None)
1487     Вызывает it->Value->TickCullProxy()
1489   Иначе
1491     Если (it->Value)
1493       Вызывает it->Value->DestroyComponent()
1495     Вызывает it.RemoveCurrent()
```

<a id="sym-375739"></a>

## FNiagaraWorldManager::HandleCSVStats

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1500 · function

```
void FNiagaraWorldManager::HandleCSVStats(float DeltaSeconds)
```

AST · строки 1500–1549

```
1502 Объявляет — bool bCSVStatsEnabled = false;
1503 Ветка препроцессора — #if WITH_PARTICLE_PERF_CSV_STATS
1504   Если (FCsvProfiler* CSVProfiler = FCsvProfiler::Get())
1506     Если (CSVProfiler->IsCapturing() && FParticlePerfStats::GetCSVStatsEnabled())
1508       Записывает в bCSVStatsEnabled значение true
1510       Если (GNiagaraCSVSplitTime > 0.0f)
1512         Объявляет — const double WorldTime = World->GetTimeSeconds();
1513         Объявляет — const double PrevWorldTime = WorldTime - DeltaSeconds;
1515         Объявляет — int32 CurrentSplitIdx = (int32)(WorldTime / GNiagaraCSVSplitTime);
1516         Объявляет — int32 PrevSplitIdx = (int32)(PrevWorldTime / GNiagaraCSVSplitTime);
1517         Если (CurrentSplitIdx > PrevSplitIdx)
1519           Вызывает CSVProfiler->RecordEvent(CSV_CATEGORY_INDEX(Particles), FString::Printf(TEXT("SplitTime%d"), CurrentSplitIdx))
1523       Перебор — for (auto& Pair : ScalabilityManagers)
1525         Объявляет — FNiagaraScalabilityManager& ScalabilityMan = Pair.Value;
1526         Объявляет — UNiagaraEffectType* EffectType = Pair.Key;
1527         Вызывает check(EffectType)
1529         Вызывает ScalabilityMan.CSVProfilerUpdate(CSVProfiler)
1531       Ветка препроцессора — #if WITH_PER_FXTYPE_PARTICLE_PERF_STATS
1532         Если (FXTypeCSVListener.IsValid() == false)
1534           Записывает в FXTypeCSVListener значение MakeShared<FParticlePerfStatsListener_EffectType, ESPMode::ThreadSafe>()
1535           Вызывает FParticlePerfStatsManager::AddListener(FXTypeCSVListener)
1542 Ветка препроцессора — #if WITH_PER_FXTYPE_PARTICLE_PERF_STATS
1543   Если (bCSVStatsEnabled == false && FXTypeCSVListener.IsValid())
1545     Вызывает FParticlePerfStatsManager::RemoveListener(FXTypeCSVListener.Get())
1546     Вызывает FXTypeCSVListener.Reset()
```

<a id="sym-375740"></a>

## FNiagaraWorldManager::PreSendAllEndOfFrameUpdates

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1551 · function

```
void FNiagaraWorldManager::PreSendAllEndOfFrameUpdates()
```

AST · строки 1551–1574

```
1553 Если ( SimulationsWithPostActorWork.Num() > 0 )
1555   Перебор — for (const auto& Simulation : SimulationsWithPostActorWork)
1557     Если (Simulation->IsValid())
1559       Вызывает Simulation->WaitForInstancesTickComplete()
1566 Перебор — for (const auto& Simulation : SimulationsWithEndOfFrameWait)
1568   Если (Simulation->IsValid())
1570     Вызывает Simulation->WaitForInstancesTickComplete()
1573 Вызывает SimulationsWithEndOfFrameWait.Reset()
```

<a id="sym-375741"></a>

## FNiagaraWorldManager::MarkSimulationForPostActorWork

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1576 · function

```
void FNiagaraWorldManager::MarkSimulationForPostActorWork(FNiagaraSystemSimulation * SystemSimulation)
```

AST · строки 1576–1584

```
1578 Вызывает check(SystemSimulation != nullptr)
1579 Вызывает check(!SystemSimulation->GetIsSolo())
1580 Если ( !SimulationsWithPostActorWork.ContainsByPredicate([&](const FNiagaraSystemSimulationRef& Existing) { return &Existing.Get() == SystemSimulation; }) )
1582   Вызывает SimulationsWithPostActorWork.Add(SystemSimulation->AsShared())
```

<a id="sym-375742"></a>

## FNiagaraWorldManager::MarkSimulationForPostActorWork::__anoneae61c380c02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1580 · function

```
FNiagaraWorldManager::MarkSimulationForPostActorWork::__anoneae61c380c02(const FNiagaraSystemSimulationRef& Existing)
```

Лямбда AST · строки 1580–1580

```
1580 Захват лямбды — [&]
1580 Возвращает &Existing.Get() == SystemSimulation
```

<a id="sym-375743"></a>

## FNiagaraWorldManager::MarkSimulationsForEndOfFrameWait

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1586 · function

```
void FNiagaraWorldManager::MarkSimulationsForEndOfFrameWait(FNiagaraSystemSimulation * SystemSimulation)
```

AST · строки 1586–1594

```
1588 Вызывает check(SystemSimulation)
1589 Вызывает check(!SystemSimulation->GetIsSolo())
1590 Если (!SimulationsWithEndOfFrameWait.ContainsByPredicate([&](const FNiagaraSystemSimulationRef& Existing) { return &Existing.Get() == SystemSimulation; }))
1592   Вызывает SimulationsWithEndOfFrameWait.Add(SystemSimulation->AsShared())
```

<a id="sym-375744"></a>

## FNiagaraWorldManager::MarkSimulationsForEndOfFrameWait::__anoneae61c380d02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1590 · function

```
FNiagaraWorldManager::MarkSimulationsForEndOfFrameWait::__anoneae61c380d02(const FNiagaraSystemSimulationRef& Existing)
```

Лямбда AST · строки 1590–1590

```
1590 Захват лямбды — [&]
1590 Возвращает &Existing.Get() == SystemSimulation
```

<a id="sym-375745"></a>

## FNiagaraWorldManager::PrepareCachedViewInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1596 · function

```
bool FNiagaraWorldManager::PrepareCachedViewInfo(const APlayerController * PlayerController,FNiagaraCachedViewInfo & OutViewInfo)
```

AST · строки 1596–1621

```
1598 Объявляет — const ULocalPlayer* LocalPlayer = PlayerController ? PlayerController->GetLocalPlayer() : nullptr;
1599 Если (PlayerController && LocalPlayer && LocalPlayer->ViewportClient)
1601   Объявляет — FSceneViewProjectionData ProjectionData;
1602   Если (LocalPlayer->GetProjectionData(LocalPlayer->ViewportClient->Viewport, /*out*/ ProjectionData))
1604     Объявляет — FVector POVLoc;
1605     Объявляет — FRotator POVRotation;
1606     Вызывает PlayerController->GetPlayerViewPoint(POVLoc, POVRotation)
1607     Объявляет — FRotationTranslationMatrix ViewToWorld(POVRotation, POVLoc);
1609     Объявляет — FWorldCachedViewInfo WorldViewInfo;
1610     Записывает в WorldViewInfo.ViewMatrix значение FTranslationMatrix(-ProjectionData.ViewOrigin) * ProjectionData.ViewRotationMatrix
1611     Записывает в WorldViewInfo.ProjectionMatrix значение ProjectionData.ProjectionMatrix
1612     Записывает в WorldViewInfo.ViewProjectionMatrix значение ProjectionData.ComputeViewProjectionMatrix()
1613     Записывает в WorldViewInfo.ViewToWorld значение ViewToWorld
1615     Вызывает OutViewInfo.Init(WorldViewInfo)
1616     Возвращает true
1620 Возвращает false
```

<a id="sym-375746"></a>

## FNiagaraWorldManager::Tick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1623 · function

```
void FNiagaraWorldManager::Tick(ENiagaraWorldManagerTickPass TickPass,ETickingGroup TickGroup,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1623–1671

```
1625 Вызывает check(TickGroup >= NiagaraFirstTickGroup && TickGroup <= NiagaraLastTickGroup)
1627 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1628 Вызывает LLM_SCOPE(ELLMTag::Niagara)
1629 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraWorldManTick)
1630 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
1633 Обновляет DeltaSeconds операцией *= с DebugPlaybackRate
1636 Объявляет — const int ActualTickGroup = NiagaraWorldManagerInternal::GetNiagaraTickGroup(TickGroup);
1637 Объявляет — const FNiagaraWorldManagerTickFunction& NonOverlappingTickFunction = TickFunctions[ActualTickGroup][int(ENiagaraWorldManagerTickPass::NoneOverlapping)];
1638 Объявляет — const bool bIsFirstPass = TickPass == ENiagaraWorldManagerTickPass::First || NonOverlappingTickFunction.IsTickFunctionEnabled() == false;
1639 Объявляет — const bool bIsLastPass = TickPass == ENiagaraWorldManagerTickPass::Last || NonOverlappingTickFunction.IsTickFunctionEnabled() == false;
1642 Если (bIsFirstPass)
1644   Вызывает ExecutePreTickWork(TickGroup, DeltaSeconds)
1648 Если (DebugPlaybackMode == ENiagaraDebugPlaybackMode::Paused)
1650   Завершает вызов без значения
1654 Если (bIsFirstPass)
1656   Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraDIGeneratedData)
1657   Перебор — for (auto& GeneratedData : DIGeneratedData)
1659     Вызывает GeneratedData.Value->Tick(TickGroup, DeltaSeconds)
1664 Вызывает ExecuteSimulations(TickPass, TickGroup, DeltaSeconds, MyCompletionGraphEvent)
1667 Если (bIsLastPass)
1669   Вызывает ExecutePostTickWork(TickGroup, DeltaSeconds)
```

<a id="sym-375747"></a>

## FNiagaraWorldManager::ExecutePreTickWork

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1673 · function

```
void FNiagaraWorldManager::ExecutePreTickWork(ETickingGroup TickGroup,float DeltaSeconds)
```

AST · строки 1673–1797

```
1676 Вызывает NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks()
1677 Вызывает DeferredMethods.ExecuteAndClear()
1680 Вызывает DataChannelManager->Tick(DeltaSeconds, TickGroup)
1682 Перебор — for(auto& Pair : DataManagers)
1684   Объявляет — UNiagaraDataManager* Manager = Pair.Value.Get();
1685   Если (Manager)
1687     Вызывает Manager->PreTick(TickGroup, DeltaSeconds)
1692 Если ( TickGroup == NiagaraFirstTickGroup )
1695   Записывает в DebugPlaybackMode значение RequestedDebugPlaybackMode
1698   Если (GWorldLoopTime > 0.0f)
1700     Если (WorldLoopTime <= 0.0f)
1702       Записывает в WorldLoopTime значение GWorldLoopTime
1703       Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
1705         Если (UNiagaraComponent* Comp = *It)
1707           Если (Comp->GetWorld() == GetWorld())
1709             Вызывает Comp->ResetSystem()
1714     Обновляет WorldLoopTime операцией -= с DeltaSeconds
1717   Если (bInvalidateCachedSystemScalabilityData.exchange(false))
1719     Вызывает InvalidateCachedSystemScalabilityDataForAllWorlds()
1724   Если (!bPoolIsPrimed)
1726     Вызывает PrimePoolForAllSystems()
1727     Записывает в bPoolIsPrimed значение true
1730   Ветка препроцессора — #if WITH_EDITOR //PLATFORM_DESKTOP
1732     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Niagara_IsThisApplicationForeground)
1733     Записывает в bAppHasFocus значение FApp::HasFocus()
1735     Ветка препроцессора — #else
1736       Записывает в bAppHasFocus значение true
1740   Если (DebugPlaybackMode == ENiagaraDebugPlaybackMode::Paused)
1742     Завершает вызов без значения
1746   Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraCacheViewInformation)
1747   Объявляет — bool bUseWorldCachedViews = !World->GetPlayerControllerIterator();
1748   Ветка препроцессора — #if WITH_EDITOR
1749     Если (GCurrentLevelEditingViewportClient && (GCurrentLevelEditingViewportClient->GetWorld() == World))
1751       Записывает в bUseWorldCachedViews значение true
1756   Если (bUseWorldCachedViews)
1758     Цикл — for (int32 i = 0; i < World->CachedViewInfoRenderedLastFrame.Num(); ++i)
1760       Объявляет — FWorldCachedViewInfo& WorldViewInfo = World->CachedViewInfoRenderedLastFrame[i];
1762       Объявляет — FNiagaraCachedViewInfo& ViewInfo = CachedViewInfo.AddDefaulted_GetRef();
1763       Вызывает ViewInfo.Init(WorldViewInfo)
1766   Иначе
1768     Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
1770       Объявляет — APlayerController* PlayerController = Iterator->Get();
1771       Если (PlayerController && PlayerController->IsLocalPlayerController())
1773         Объявляет — FNiagaraCachedViewInfo& ViewInfo = CachedViewInfo.AddDefaulted_GetRef();
1775         Объявляет — const bool bIsValid = PrepareCachedViewInfo(PlayerController, ViewInfo);
1776         Если (!bIsValid)
1778           Вызывает CachedViewInfo.RemoveAt(CachedViewInfo.Num() - 1)
1785   Вызывает UpdateScalabilityManagers(DeltaSeconds, false)
1787   Вызывает TickParameterCollections()
1789 Иначе
1792   Если (NiagaraWorldManagerInternal::GTickParameterCollectionsOncePerFrame == false)
1794     Вызывает TickParameterCollections()
```

<a id="sym-375748"></a>

## FNiagaraWorldManager::ExecuteSimulations

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1799 · function

```
void FNiagaraWorldManager::ExecuteSimulations(ENiagaraWorldManagerTickPass TickPass,ETickingGroup TickGroup,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1799–1854

```
1802 Объявляет — const int ActualTickGroup = NiagaraWorldManagerInternal::GetNiagaraTickGroup(TickGroup);
1804 Записывает в ActiveNiagaraTickGroup значение ActualTickGroup
1806 Объявляет — bool bHasSimulationsInTickPass = false;
1807 Объявляет — bool bCanOverlapTickGroups = true;
1808 Цикл — for (auto SimIt=SystemSimulations[ActualTickGroup][int(TickPass)].CreateIterator(); SimIt; ++SimIt)
1810   Объявляет — FNiagaraSystemSimulation* Sim = &SimIt.Value().Get();
1812   Если (!SimIt.Value().IsUnique() && Sim->IsValid())
1814     Записывает в bHasSimulationsInTickPass значение true
1815     Вызывает Sim->Tick_GameThread(DeltaSeconds, MyCompletionGraphEvent)
1816     Обновляет bCanOverlapTickGroups операцией &= с Sim->GetSystem()->AsyncWorkCanOverlapTickGroups()
1818   Иначе
1820     Вызывает Sim->Destroy()
1821     Вызывает SimIt.RemoveCurrent()
1826 Если (bUseTickPasses)
1829   Если (TickPass == ENiagaraWorldManagerTickPass::NoneOverlapping && !bHasSimulationsInTickPass)
1831     Объявляет — FNiagaraWorldManagerTickFunction& NonOverlappingTickFunction = TickFunctions[ActualTickGroup][int(ENiagaraWorldManagerTickPass::NoneOverlapping)];
1832     Вызывает NonOverlappingTickFunction.SetTickFunctionEnable(false)
1836 Иначе
1841   Если ( bCanOverlapTickGroups )
1844     Записывает в TickFunctions[ActualTickGroup][int(TickPass)].EndTickGroup значение TG_LastDemotable
1846   Иначе
1848     Записывает в TickFunctions[ActualTickGroup][int(TickPass)].EndTickGroup значение (ETickingGroup)ActualTickGroup
1853 Записывает в ActiveNiagaraTickGroup значение -1
```

<a id="sym-375749"></a>

## FNiagaraWorldManager::ExecutePostTickWork

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1856 · function

```
void FNiagaraWorldManager::ExecutePostTickWork(ETickingGroup TickGroup,float DeltaSeconds)
```

AST · строки 1856–1874

```
1859 Вызывает UpdateScalabilityManagers(DeltaSeconds, true)
1862 Если (GNiagaraSpawnPerTickGroup && (SimulationsWithPostActorWork.Num() > 0))
1864   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NiagaraSpawnPerTickGroup_GT)
1865   Цикл — for (int32 i = 0; i < SimulationsWithPostActorWork.Num(); ++i)
1867     Объявляет — const auto& Simulation = SimulationsWithPostActorWork[i];
1868     Если (Simulation->IsValid() && (Simulation->GetTickGroup() < TickGroup))
1870       Вызывает Simulation->Spawn_GameThread(DeltaSeconds, false)
```

<a id="sym-375750"></a>

## FNiagaraWorldManager::DumpDetails

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1876 · function

```
void FNiagaraWorldManager::DumpDetails(FOutputDevice & Ar,bool bDetailed)
```

AST · строки 1876–1916

```
1878 Вызывает Ar.Logf(TEXT("=== FNiagaraWorldManager Dumping Information"))
1880 Объявляет — const UEnum* TickingGroupEnum = StaticEnum<ETickingGroup>();
1881 Цикл — for ( int TG=0; TG < NiagaraNumTickGroups; ++TG )
1883   Объявляет — TStringBuilder<8> TickStateString;
1884   Объявляет — int32 TotalSimulations = 0;
1885   Цикл — for (int iTickPass=0; iTickPass < int(ENiagaraWorldManagerTickPass::Num); ++iTickPass)
1887     Вызывает TickStateString.Append(TickFunctions[TG][iTickPass].IsTickFunctionEnabled() ? TEXT("X") : TEXT("."))
1888     Обновляет TotalSimulations операцией += с SystemSimulations[TG][iTickPass].Num()
1891   Вызывает Ar.Logf( TEXT("%-20s | TickState(%s) | %d Simulations"), *TickingGroupEnum->GetNameStringByIndex(TG + NiagaraFirstTickGroup), TickStateString.ToString(), TotalSimulations )
1898   Если (bDetailed)
1900     Цикл — for (int iTickPass = 0; iTickPass < int(ENiagaraWorldManagerTickPass::Num); ++iTickPass)
1902       Перебор — for (TPair<UNiagaraSystem*, FNiagaraSystemSimulationRef>& SystemSim : SystemSimulations[TG][iTickPass])
1904         Объявляет — FNiagaraSystemSimulation* Sim = &SystemSim.Value.Get();
1905         Если (!Sim->IsValid())
1907           Переходит к следующей итерации — continue;
1910         Вызывает Ar.Logf(TEXT("\tSimulation %s"), *Sim->GetSystem()->GetFullName())
1911         Вызывает Sim->DumpTickInfo(Ar)
```

<a id="sym-375751"></a>

## FNiagaraWorldManager::GetWorld

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1918 · function

```
UWorld * FNiagaraWorldManager::GetWorld()
```

AST · строки 1918–1921

```
1920 Возвращает World
```

<a id="sym-375752"></a>

## FNiagaraWorldManager::GetLODDistance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1925 · function

```
FVector::FReal FNiagaraWorldManager::GetLODDistance(FVector Location) const
```

AST · строки 1925–1967

```
1927 Объявляет — FVector::FReal LODDistance = 0.0f;
1929 Если (GetCachedViewInfo().Num() > 0)
1932   Объявляет — FVector::FReal LODDistanceSqr = FMath::Square(WORLD_MAX);
1933   Перебор — for (const FNiagaraCachedViewInfo& ViewInfo : GetCachedViewInfo())
1935     Объявляет — const FVector::FReal DistanceToEffectSqr = FVector(ViewInfo.ViewToWorld.GetOrigin() - Location).SizeSquared();
1936     Записывает в LODDistanceSqr значение FMath::Min(LODDistanceSqr, DistanceToEffectSqr)
1938   Записывает в LODDistance значение FMath::Sqrt(LODDistanceSqr)
1940 Иначе
1943   Вызывает ensureMsgf(IsInGameThread(), TEXT("FNiagaraSystemInstance::GetLODDistance called in potentially thread unsafe way"))
1945   Объявляет — TArray<FVector, TInlineAllocator<8> > PlayerViewLocations;
1946   Если (World->GetPlayerControllerIterator())
1948     Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
1950       Объявляет — APlayerController* PlayerController = Iterator->Get();
1951       Если (PlayerController && PlayerController->IsLocalPlayerController())
1953         Объявляет — FVector* ViewLocation = new(PlayerViewLocations) FVector;
1954         Объявляет — FRotator ViewRotation;
1955         Вызывает PlayerController->GetPlayerViewPoint(*ViewLocation, ViewRotation)
1959   Иначе
1961     Записывает в PlayerViewLocations значение World->ViewLocationsRenderedLastFrame
1964   Записывает в LODDistance значение GetLODDistance(Location, PlayerViewLocations)
1966 Возвращает LODDistance
```

<a id="sym-375753"></a>

## FNiagaraWorldManager::GetLODDistance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1969 · function

```
FVector::FReal FNiagaraWorldManager::GetLODDistance(FVector Location,TConstArrayView<FVector> ViewPoints) const
```

AST · строки 1969–1984

```
1971 Объявляет — FVector::FReal LODDistance = 0.0f;
1973 Если (ViewPoints.Num() > 0)
1975   Объявляет — FVector::FReal LODDistanceSqr = FMath::Square(WORLD_MAX);
1976   Перебор — for (const FVector& ViewLocation : ViewPoints)
1978     Объявляет — const FVector::FReal DistanceToEffectSqr = FVector(ViewLocation - Location).SizeSquared();
1979     Записывает в LODDistanceSqr значение FMath::Min(LODDistanceSqr, DistanceToEffectSqr)
1981   Записывает в LODDistance значение FVector::FReal(FMath::Sqrt(LODDistanceSqr))
1983 Возвращает LODDistance
```

<a id="sym-375754"></a>

## FNiagaraWorldManager::UpdateScalabilityManagers

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 1986 · function

```
void FNiagaraWorldManager::UpdateScalabilityManagers(float DeltaSeconds,bool bNewSpawnsOnly)
```

AST · строки 1986–2010

```
1988 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateScalabilityManagers)
1989 Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraUpdateScalabilityManagers)
1991 Ветка препроцессора — #if DO_CHECK
1992   Объявляет — TGuardValue<bool> GuardScalabilityManagersLocked(bScalabilityManagersLocked, true);
1995 Перебор — for (auto& Pair : ScalabilityManagers)
1997   Объявляет — FNiagaraScalabilityManager& ScalabilityMan = Pair.Value;
1998   Объявляет — UNiagaraEffectType* EffectType = Pair.Key;
1999   Вызывает check(EffectType)
2001   Если (bNewSpawnsOnly)
2003     Вызывает ScalabilityMan.Update(DeltaSeconds, true)
2005   Иначе
2007     Вызывает ScalabilityMan.Update(DeltaSeconds, false)
```

<a id="sym-375755"></a>

## FNiagaraWorldManager::RegisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2012 · function

```
void FNiagaraWorldManager::RegisterWithScalabilityManager(UNiagaraComponent * Component,UNiagaraEffectType * EffectType)
```

AST · строки 2012–2035

```
2014 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Disabled)
2016   Завершает вызов без значения
2019 Вызывает check(Component)
2020 Если ( EffectType )
2022   Объявляет — FNiagaraScalabilityManager* ScalabilityManager = ScalabilityManagers.Find(EffectType);
2024   Если (!ScalabilityManager)
2026     Ветка препроцессора — #if DO_CHECK
2027       Вызывает ensureMsgf(bScalabilityManagersLocked == false, TEXT("ScalabilityManagers modified while iterating, by Component (%s) System (%s)"), *GetNameSafe(Component), *GetNameSafe(Component ? Component->GetAsset() : nullptr))
2029     Записывает в ScalabilityManager значение &ScalabilityManagers.Emplace(EffectType, this)
2030     Записывает в ScalabilityManager->EffectType значение EffectType
2033   Вызывает ScalabilityManager->Register(Component)
```

<a id="sym-375756"></a>

## FNiagaraWorldManager::UnregisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2037 · function

```
void FNiagaraWorldManager::UnregisterWithScalabilityManager(UNiagaraComponent * Component,UNiagaraEffectType * EffectType)
```

AST · строки 2037–2053

```
2039 Вызывает check(Component)
2040 Если ( EffectType )
2043   Если (FNiagaraScalabilityManager* ScalabilityManager = ScalabilityManagers.Find(EffectType))
2045     Вызывает ScalabilityManager->Unregister(Component)
2047   Иначе
```

<a id="sym-375757"></a>

## FNiagaraWorldManager::ShouldPreCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2055 · function

```
bool FNiagaraWorldManager::ShouldPreCull(UNiagaraSystem * System,UNiagaraComponent * Component)
```

AST · строки 2055–2074

```
2057 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Enabled && System)
2059   Если (UNiagaraEffectType* EffectType = System->GetEffectType())
2061     Если (CanPreCull(EffectType))
2063       Объявляет — FNiagaraScalabilityState State;
2064       Объявляет — const FNiagaraSystemScalabilitySettings& ScalabilitySettings = System->GetScalabilitySettings();
2065       Вызывает CalculateScalabilityState(System, ScalabilitySettings, EffectType, Component, true, FFXBudget::GetWorstAdjustedUsage(), State)
2066       Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
2067         Вызывает GetSystemScalabilityKillCounts(System).Add(State)
2069       Возвращает State.bCulled
2073 Возвращает false
```

<a id="sym-375758"></a>

## FNiagaraWorldManager::ShouldPreCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2076 · function

```
bool FNiagaraWorldManager::ShouldPreCull(UNiagaraSystem * System,FVector Location)
```

AST · строки 2076–2093

```
2078 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Enabled && System)
2080   Если (UNiagaraEffectType* EffectType = System->GetEffectType())
2082     Если (CanPreCull(EffectType))
2084       Объявляет — FNiagaraScalabilityState State;
2085       Объявляет — const FNiagaraSystemScalabilitySettings& ScalabilitySettings = System->GetScalabilitySettings();
2086       Вызывает CalculateScalabilityState(System, ScalabilitySettings, EffectType, Location, true, FFXBudget::GetWorstAdjustedUsage(), State)
2088       Возвращает State.bCulled
2092 Возвращает false
```

<a id="sym-375759"></a>

## FNiagaraWorldManager::CalculateScalabilityState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2095 · function

```
void FNiagaraWorldManager::CalculateScalabilityState(UNiagaraSystem * System,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,UNiagaraEffectType * EffectType,FVector Location,bool bIsPreCull,float WorstGlobalBudgetUse,FNiagaraScalabilityState & OutState)
```

AST · строки 2095–2131

```
2097 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Disabled)
2099   Завершает вызов без значения
2102 Записывает в OutState.bCulled значение false
2104 Вызывает DistanceCull(EffectType, ScalabilitySettings, Location, OutState)
2106 Если (GEnableNiagaraVisCulling)
2108   Если (System->bFixedBounds)
2110     Объявляет — FBoxSphereBounds Bounds(System->GetFixedBounds());
2111     Записывает в Bounds.Origin значение Location
2112     Объявляет — float TimeSinceRendered = 0.0f;
2113     Вызывает ViewBasedCulling(EffectType, ScalabilitySettings, Bounds.GetSphere(), TimeSinceRendered, bIsPreCull, OutState)
2118 Если (GEnableNiagaraInstanceCountCulling && bIsPreCull && EffectType->GetSignificanceHandler() == nullptr)
2120   Вызывает InstanceCountCull(EffectType, System, ScalabilitySettings, OutState)
2124 Объявляет — bool bEnabled = GEnableNiagaraGlobalBudgetCulling && FFXBudget::Enabled() && INiagaraModule::UseGlobalFXBudget();
2125 Если (!OutState.bCulled && bEnabled && ScalabilitySettings.BudgetScaling.bCullByGlobalBudget)
2127   Вызывает GlobalBudgetCull(ScalabilitySettings, WorstGlobalBudgetUse, OutState)
```

<a id="sym-375760"></a>

## FNiagaraWorldManager::CalculateScalabilityState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2134 · function

```
void FNiagaraWorldManager::CalculateScalabilityState(UNiagaraSystem * System,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,UNiagaraEffectType * EffectType,UNiagaraComponent * Component,bool bIsPreCull,float WorstGlobalBudgetUse,FNiagaraScalabilityState & OutState)
```

AST · строки 2134–2190

```
2136 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Disabled)
2138   Завершает вызов без значения
2141 Записывает в OutState.bCulled значение false
2143 Вызывает DistanceCull(EffectType, ScalabilitySettings, Component, OutState)
2145 Если (GEnableNiagaraVisCulling)
2147   Объявляет — FBoxSphereBounds Bounds = Component->CalcBounds(Component->GetComponentToWorld());
2151   Объявляет — float TimeSinceRendered = 0.0f;
2152   Если (Component->GetSceneProxy() || (NiagaraRollbackCVars::GAggressiveProxylessCulling && !Component->ShouldComponentAddToScene()))
2154     Записывает в TimeSinceRendered значение float(FMath::Max(0.0f, GetWorld()->LastRenderTime - Component->GetLastRenderTime() - World->GetDeltaSeconds() - RenderThreadWorldTimeLag - GLastRenderTimeSafetyBias))
2156   Иначе
2158     Вызывает Component->SetLastRenderTime(GetWorld()->LastRenderTime)
2161   Если (bIsPreCull)
2163     Если (System->bFixedBounds)
2165       Вызывает ViewBasedCulling(EffectType, ScalabilitySettings, Bounds.GetSphere(), TimeSinceRendered, bIsPreCull, OutState)
2168   Иначе
2170     Если (GbAllowVisibilityCullingForDynamicBounds || System->bFixedBounds)
2172       Вызывает ViewBasedCulling(EffectType, ScalabilitySettings, Bounds.GetSphere(), TimeSinceRendered, bIsPreCull, OutState)
2178 Если (GEnableNiagaraInstanceCountCulling && bIsPreCull && EffectType->GetSignificanceHandler() == nullptr)
2180   Вызывает InstanceCountCull(EffectType, System, ScalabilitySettings, OutState)
2183 Объявляет — bool bEnabled = GEnableNiagaraGlobalBudgetCulling && FFXBudget::Enabled() && INiagaraModule::UseGlobalFXBudget();
2184 Если (!OutState.bCulled && bEnabled && ScalabilitySettings.BudgetScaling.bCullByGlobalBudget)
2186   Вызывает GlobalBudgetCull(ScalabilitySettings, WorstGlobalBudgetUse, OutState)
```

<a id="sym-375761"></a>

## FNiagaraWorldManager::CanPreCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2192 · function

```
bool FNiagaraWorldManager::CanPreCull(UNiagaraEffectType * EffectType)
```

AST · строки 2192–2196

```
2194 Вызывает checkSlow(EffectType)
2195 Возвращает EffectType->CullReaction == ENiagaraCullReaction::Deactivate || EffectType->CullReaction == ENiagaraCullReaction::DeactivateImmediate
```

<a id="sym-375762"></a>

## FNiagaraWorldManager::SortedSignificanceCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2198 · function

```
void FNiagaraWorldManager::SortedSignificanceCull(UNiagaraEffectType * EffectType,UNiagaraComponent * Component,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,float Significance,int32 & EffectTypeInstCount,uint16 & SystemInstCount,FNiagaraScalabilityState & OutState)
```

AST · строки 2198–2251

```
2201 Объявляет — bool bCull = false;
2203 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Enabled && GEnableNiagaraInstanceCountCulling)
2205   Объявляет — UNiagaraSystem* System = Component->GetAsset();
2206   Вызывает check(System)
2208   Объявляет — int32 SystemInstanceMax = 0;
2209   Объявляет — int32 EffectTypeInstanceMax = 0;
2210   Вызывает System->GetMaxInstanceCounts(SystemInstanceMax, EffectTypeInstanceMax, false)
2212   Записывает в bCull значение ScalabilitySettings.bCullMaxInstanceCount && EffectTypeInstCount >= EffectTypeInstanceMax
2213   Обновляет bCull операцией |= с ScalabilitySettings.bCullPerSystemMaxInstanceCount && SystemInstCount >= SystemInstanceMax
2215   Объявляет — bool bBudgetCullEnabled = GEnableNiagaraGlobalBudgetCulling && FFXBudget::Enabled() && INiagaraModule::UseGlobalFXBudget();
2216   Если (bCull)
2218     Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2220       Записывает в OutState.bCulledByGlobalBudget значение false
2223   Иначе
2223     Если (bBudgetCullEnabled)
2226       Вызывает System->GetMaxInstanceCounts(SystemInstanceMax, EffectTypeInstanceMax, bBudgetCullEnabled)
2228       Записывает в bCull значение ScalabilitySettings.bCullMaxInstanceCount && EffectTypeInstCount >= EffectTypeInstanceMax
2229       Обновляет bCull операцией |= с ScalabilitySettings.bCullPerSystemMaxInstanceCount && SystemInstCount >= SystemInstanceMax
2231       Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2232         Обновляет OutState.bCulledByGlobalBudget операцией |= с bCull
2237 Обновляет OutState.bCulled операцией |= с bCull
2242 Если (OutState.bCulled == false)
2244   Операция — ++EffectTypeInstCount
2245   Операция — ++SystemInstCount
2248 Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2249   Записывает в OutState.bCulledByInstanceCount значение bCull
```

<a id="sym-375763"></a>

## FNiagaraWorldManager::ViewBasedCulling

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2253 · function

```
void FNiagaraWorldManager::ViewBasedCulling(UNiagaraEffectType * EffectType,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,FSphere BoundingSphere,float ComponentTimeSinceRendered,bool bIsPrecull,FNiagaraScalabilityState & OutState)
```

AST · строки 2253–2322

```
2255 Если (GetScalabilityCullingMode() != ENiagaraScalabilityCullingMode::Enabled)
2257   Завершает вызов без значения
2260 Объявляет — bool bInsideAnyView = !ScalabilitySettings.VisibilityCulling.bCullByViewFrustum;
2263 Если (ScalabilitySettings.VisibilityCulling.bCullByViewFrustum)
2265   Перебор — for (FNiagaraCachedViewInfo& ViewInfo : CachedViewInfo)
2268     Объявляет — bool bInsideThisView = true;
2269     Если (bInsideAnyView == false)
2271       Перебор — for (FPlane& FrustumPlane : ViewInfo.FrutumPlanes)
2273         Если (FrustumPlane.IsValid())
2276           Объявляет — bool bInside = FrustumPlane.PlaneDot(BoundingSphere.Center) <= BoundingSphere.W;
2277           Если (!bInside)
2279             Записывает в bInsideThisView значение false
2280             Выходит из ближайшего цикла или switch — break;
2286     Если (bInsideThisView)
2288       Записывает в bInsideAnyView значение true
2293   Обновляет bInsideAnyView операцией |= с CachedViewInfo.Num() == 0
2296 Объявляет — float TimeSinceInsideView = 0.0f;
2297 Если (bInsideAnyView)
2299   Записывает в OutState.LastVisibleTime значение static_cast<float>(World->GetTimeSeconds())
2301 Иначе
2303   Записывает в TimeSinceInsideView значение static_cast<float>(World->GetTimeSeconds() - OutState.LastVisibleTime)
2306 Объявляет — bool bCullByOutsideViewFrustum = ScalabilitySettings.VisibilityCulling.bCullByViewFrustum && (!bIsPrecull || ScalabilitySettings.VisibilityCulling.bAllowPreCullingByViewFrustum) && TimeSinceInsideView > ScalabilitySettings.VisibilityCulling.MaxTimeOutsideViewFrustum;
2311 Объявляет — bool bCullByNotRendered = bAppHasFocus && ScalabilitySettings.VisibilityCulling.bCullWhenNotRendered && ComponentTimeSinceRendered > ScalabilitySettings.VisibilityCulling.MaxTimeWithoutRender;
2316 Объявляет — bool bCull = bCullByNotRendered || bCullByOutsideViewFrustum;
2318 Обновляет OutState.bCulled операцией |= с bCull
2319 Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2320   Записывает в OutState.bCulledByVisibility значение bCull
```

<a id="sym-375764"></a>

## FNiagaraWorldManager::InstanceCountCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2324 · function

```
void FNiagaraWorldManager::InstanceCountCull(UNiagaraEffectType * EffectType,UNiagaraSystem * System,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,FNiagaraScalabilityState & OutState)
```

AST · строки 2324–2372

```
2326 Если (GetScalabilityCullingMode() != ENiagaraScalabilityCullingMode::Enabled)
2328   Завершает вызов без значения
2331 Объявляет — int32 SystemInstanceMax = ScalabilitySettings.MaxSystemInstances;
2332 Объявляет — int32 EffectTypeInstanceMax = ScalabilitySettings.MaxInstances;
2334 Объявляет — bool bCull = ScalabilitySettings.bCullMaxInstanceCount && EffectType->NumInstances >= EffectTypeInstanceMax;
2335 Обновляет bCull операцией |= с ScalabilitySettings.bCullPerSystemMaxInstanceCount && System->GetActiveInstancesCount() >= SystemInstanceMax
2337 Объявляет — bool bBudgetCullEnabled = GEnableNiagaraGlobalBudgetCulling && FFXBudget::Enabled() && INiagaraModule::UseGlobalFXBudget();
2339 Если (bCull)
2341   Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2343     Записывает в OutState.bCulledByGlobalBudget значение false
2346 Иначе
2346   Если (bBudgetCullEnabled && (ScalabilitySettings.BudgetScaling.bScaleMaxInstanceCountByGlobalBudgetUse || ScalabilitySettings.BudgetScaling.bScaleSystemInstanceCountByGlobalBudgetUse))
2348     Объявляет — float Usage = FFXBudget::GetWorstAdjustedUsage();
2350     Если (ScalabilitySettings.BudgetScaling.bScaleMaxInstanceCountByGlobalBudgetUse)
2352       Объявляет — const float Scale = ScalabilitySettings.BudgetScaling.MaxInstanceCountScaleByGlobalBudgetUse.Evaluate(Usage);
2353       Записывает в EffectTypeInstanceMax значение int32(float(EffectTypeInstanceMax) * Scale)
2355     Если (ScalabilitySettings.BudgetScaling.bScaleSystemInstanceCountByGlobalBudgetUse)
2357       Объявляет — const float Scale = ScalabilitySettings.BudgetScaling.MaxSystemInstanceCountScaleByGlobalBudgetUse.Evaluate(Usage);
2358       Записывает в SystemInstanceMax значение int32(float(SystemInstanceMax) * Scale)
2360     Записывает в bCull значение ScalabilitySettings.bCullMaxInstanceCount && EffectType->NumInstances >= EffectTypeInstanceMax
2361     Обновляет bCull операцией |= с ScalabilitySettings.bCullPerSystemMaxInstanceCount && System->GetActiveInstancesCount() >= SystemInstanceMax
2362     Обновляет OutState.bCulled операцией |= с bCull
2363     Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2364       Обновляет OutState.bCulledByGlobalBudget операцией |= с bCull
2368 Обновляет OutState.bCulled операцией |= с bCull
2369 Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2370   Записывает в OutState.bCulledByInstanceCount значение bCull
```

<a id="sym-375765"></a>

## FNiagaraWorldManager::DistanceCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2374 · function

```
void FNiagaraWorldManager::DistanceCull(UNiagaraEffectType * EffectType,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,UNiagaraComponent * Component,FNiagaraScalabilityState & OutState)
```

AST · строки 2374–2430

```
2376 Объявляет — float LODDistance = 0.0f;
2378 Если (Component->bEnablePreviewLODDistance)
2380   Записывает в LODDistance значение Component->PreviewLODDistance
2382 Иначе
2382   Если (GetCachedViewInfo().Num() > 0)
2384     Объявляет — float ClosestDistSq = FLT_MAX;
2385     Объявляет — FVector Location = Component->GetComponentLocation();
2386     Перебор — for (const FNiagaraCachedViewInfo& ViewInfo : GetCachedViewInfo())
2388       Записывает в ClosestDistSq значение FMath::Min(ClosestDistSq, float(FVector::DistSquared(ViewInfo.ViewToWorld.GetOrigin(), Location)))
2391     Записывает в LODDistance значение FMath::Sqrt(ClosestDistSq)
2395 Объявляет — float MaxDist = ScalabilitySettings.MaxDistance;
2396 Вызывает Component->SetLODDistance(LODDistance, FMath::Max(MaxDist, 1.0f))
2398 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Enabled && GEnableNiagaraDistanceCulling && ScalabilitySettings.bCullByDistance)
2400   Объявляет — bool bCull = LODDistance > MaxDist;
2401   Обновляет OutState.bCulled операцией |= с bCull
2403   Объявляет — bool bBudgetCullEnabled = GEnableNiagaraGlobalBudgetCulling && FFXBudget::Enabled() && INiagaraModule::UseGlobalFXBudget();
2405   Если (bCull)
2407     Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2409       Записывает в OutState.bCulledByGlobalBudget значение false
2412   Иначе
2412     Если (bBudgetCullEnabled && ScalabilitySettings.BudgetScaling.bScaleMaxDistanceByGlobalBudgetUse)
2414       Объявляет — float Usage = FFXBudget::GetWorstAdjustedUsage();
2415       Объявляет — float Scale = ScalabilitySettings.BudgetScaling.MaxDistanceScaleByGlobalBudgetUse.Evaluate(Usage);
2416       Обновляет MaxDist операцией *= с Scale
2418       Записывает в bCull значение LODDistance > MaxDist
2420       Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2421         Обновляет OutState.bCulledByGlobalBudget операцией |= с bCull
2425   Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2426     Записывает в OutState.bCulledByDistance значение bCull
2428   Обновляет OutState.bCulled операцией |= с bCull
```

<a id="sym-375766"></a>

## FNiagaraWorldManager::DistanceCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2432 · function

```
void FNiagaraWorldManager::DistanceCull(UNiagaraEffectType * EffectType,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,FVector Location,FNiagaraScalabilityState & OutState)
```

AST · строки 2432–2476

```
2434 Если (GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Enabled && GetCachedViewInfo().Num() > 0)
2436   Объявляет — float ClosestDistSq = FLT_MAX;
2437   Перебор — for (const FNiagaraCachedViewInfo& ViewInfo : GetCachedViewInfo())
2439     Записывает в ClosestDistSq значение FMath::Min(ClosestDistSq, float(FVector::DistSquared(ViewInfo.ViewToWorld.GetOrigin(), Location)))
2442   Если (GEnableNiagaraDistanceCulling && ScalabilitySettings.bCullByDistance)
2444     Объявляет — float MaxDist = ScalabilitySettings.MaxDistance;
2445     Объявляет — float ClosestDist = FMath::Sqrt(ClosestDistSq);
2446     Объявляет — bool bCull = ClosestDist > MaxDist;
2448     Объявляет — bool bBudgetCullEnabled = GEnableNiagaraGlobalBudgetCulling && FFXBudget::Enabled() && INiagaraModule::UseGlobalFXBudget();
2450     Если (bCull)
2452       Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2454         Записывает в OutState.bCulledByGlobalBudget значение false
2457     Иначе
2457       Если (bBudgetCullEnabled && ScalabilitySettings.BudgetScaling.bScaleMaxDistanceByGlobalBudgetUse)
2459         Объявляет — float Usage = FFXBudget::GetWorstAdjustedUsage();
2460         Объявляет — float Scale = ScalabilitySettings.BudgetScaling.MaxDistanceScaleByGlobalBudgetUse.Evaluate(Usage);
2461         Обновляет MaxDist операцией *= с Scale
2463         Записывает в bCull значение ClosestDist > MaxDist
2465         Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2466           Обновляет OutState.bCulledByGlobalBudget операцией |= с bCull
2470     Обновляет OutState.bCulled операцией |= с bCull
2471     Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2472       Записывает в OutState.bCulledByDistance значение bCull
```

<a id="sym-375767"></a>

## FNiagaraWorldManager::GlobalBudgetCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2478 · function

```
void FNiagaraWorldManager::GlobalBudgetCull(const FNiagaraSystemScalabilitySettings & ScalabilitySettings,float WorstGlobalBudgetUse,FNiagaraScalabilityState & OutState)
```

AST · строки 2478–2485

```
2480 Объявляет — bool bCull = GetScalabilityCullingMode() == ENiagaraScalabilityCullingMode::Enabled && WorstGlobalBudgetUse >= ScalabilitySettings.BudgetScaling.MaxGlobalBudgetUsage;
2481 Обновляет OutState.bCulled операцией |= с bCull
2482 Ветка препроцессора — #if DEBUG_SCALABILITY_STATE
2483   Обновляет OutState.bCulledByGlobalBudget операцией |= с bCull
```

<a id="sym-375768"></a>

## FNiagaraWorldManager::GetScalabilityState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2487 · function

```
bool FNiagaraWorldManager::GetScalabilityState(UNiagaraComponent * Component,FNiagaraScalabilityState & OutState) const
```

AST · строки 2487–2508

```
2489 Если ( Component )
2491   Объявляет — const int32 ScalabilityHandle = Component->GetScalabilityManagerHandle();
2492   Если (ScalabilityHandle != INDEX_NONE)
2494     Если (UNiagaraSystem* System = Component->GetAsset())
2496       Если (UNiagaraEffectType* EffectType = System->GetEffectType())
2498         Если (const auto* ScalabilityManager = ScalabilityManagers.Find(EffectType))
2500           Записывает в OutState значение ScalabilityManager->State[ScalabilityHandle]
2501           Возвращает true
2507 Возвращает false
```

<a id="sym-375769"></a>

## FNiagaraWorldManager::RequestInvalidateCachedSystemScalabilityDataForAllWorlds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2510 · function

```
void FNiagaraWorldManager::RequestInvalidateCachedSystemScalabilityDataForAllWorlds()
```

Выполняет присваивание bInvalidateCachedSystemScalabilityData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2510–2513

```
2512 Записывает в bInvalidateCachedSystemScalabilityData значение true
```

<a id="sym-375770"></a>

## FNiagaraWorldManager::InvalidateCachedSystemScalabilityDataForAllWorlds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2515 · function

```
void FNiagaraWorldManager::InvalidateCachedSystemScalabilityDataForAllWorlds()
```

AST · строки 2515–2524

```
2517 Перебор — for (auto& Pair : WorldManagers)
2519   Если (Pair.Value)
2521     Вызывает Pair.Value->InvalidateCachedSystemScalabilityData()
```

<a id="sym-375771"></a>

## FNiagaraWorldManager::InvalidateCachedSystemScalabilityData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2526 · function

```
void FNiagaraWorldManager::InvalidateCachedSystemScalabilityData()
```

AST · строки 2526–2533

```
2528 Перебор — for (auto& Pair : ScalabilityManagers)
2530   Объявляет — FNiagaraScalabilityManager& ScalabilityMan = Pair.Value;
2531   Вызывает ScalabilityMan.InvalidateCachedSystemData()
```

<a id="sym-375772"></a>

## FNiagaraWorldManager::HasActiveWorld

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2535 · function

```
bool FNiagaraWorldManager::HasActiveWorld() const
```

AST · строки 2535–2538

```
2537 Возвращает World && World->IsInitialized() && !World->bIsTearingDown && !bIsTearingDown && !bIsCleaningUp
```

<a id="sym-375773"></a>

## FNiagaraWorldManager::PrimePoolForAllWorlds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2540 · function

```
void FNiagaraWorldManager::PrimePoolForAllWorlds(UNiagaraSystem * System)
```

AST · строки 2540–2552

```
2542 Если (GNigaraAllowPrimedPools)
2544   Перебор — for (auto& Pair : WorldManagers)
2546     Если (Pair.Value)
2548       Вызывает Pair.Value->PrimePool(System)
```

<a id="sym-375774"></a>

## FNiagaraWorldManager::PrimePoolForAllSystems

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2554 · function

```
void FNiagaraWorldManager::PrimePoolForAllSystems()
```

AST · строки 2554–2568

```
2556 Если (GNigaraAllowPrimedPools && HasActiveWorld() && World->IsGameWorld() && ComponentPool)
2559   Цикл — for (TObjectIterator<UNiagaraSystem> It; It; ++It)
2561     Объявляет — UNiagaraSystem* Sys = *It;
2562     Если (Sys)
2564       Вызывает ComponentPool->PrimePool(Sys, World)
```

<a id="sym-375775"></a>

## FNiagaraWorldManager::PrimePool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2570 · function

```
void FNiagaraWorldManager::PrimePool(UNiagaraSystem * System)
```

AST · строки 2570–2576

```
2572 Если (GNigaraAllowPrimedPools && HasActiveWorld() && World->IsGameWorld() && ComponentPool)
2574   Вызывает ComponentPool->PrimePool(System, World)
```

<a id="sym-375776"></a>

## FNiagaraWorldManager::AddDebugHUDMessage

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2579 · function

```
void FNiagaraWorldManager::AddDebugHUDMessage(FName Key,const FNiagaraDebugMessage & Message)
```

AST · строки 2579–2585

```
2581 Если (NiagaraDebugHud)
2583   Вызывает NiagaraDebugHud->AddMessage(Key, Message)
```

<a id="sym-375777"></a>

## FNiagaraWorldManager::FlushComputeAndDeferredQueues

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2588 · function

```
void FNiagaraWorldManager::FlushComputeAndDeferredQueues(bool bWaitForGPU)
```

AST · строки 2588–2607

```
2590 Вызывает check(IsInGameThread())
2593 Если ( FNiagaraGpuComputeDispatchInterface* ComputeDispatchInterface = FNiagaraGpuComputeDispatchInterface::Get(World) )
2595   Если (bWaitForGPU)
2597     Вызывает ComputeDispatchInterface->FlushAndWait_GameThread()
2599   Иначе
2601     Вызывает ComputeDispatchInterface->FlushPendingTicks_GameThread()
2606 Вызывает NiagaraWorldManagerInternal::ExecuteGlobalDeferredCallbacks()
```

<a id="sym-375778"></a>

## FNiagaraWorldManager::EnqueueGlobalDeferredCallback

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2609 · function

```
void FNiagaraWorldManager::EnqueueGlobalDeferredCallback(TFunction<void ()> && Callback)
```

AST · строки 2609–2613

```
2611 Объявляет — using namespace NiagaraWorldManagerInternal;
2612 Вызывает GlobalDeferredCallbacks.Enqueue(Callback)
```

<a id="sym-375779"></a>

## FNiagaraWorldManager::ObjectPoolGetOrCreate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2615 · function

```
UObject * FNiagaraWorldManager::ObjectPoolGetOrCreate(UClass * Class,bool & bIsExistingObject)
```

AST · строки 2615–2632

```
2617 Вызывает check(IsInGameThread())
2618 Вызывает check(Class != nullptr)
2620 Записывает в bIsExistingObject значение false
2621 Если (GNiagaraWorldManagerObjectPoolEnabled == false)
2623   Возвращает NewObject<UObject>(World, Class)
2626 Если (ObjectPool == nullptr)
2628   Вызывает ObjectPool.Reset(new FNiagaraSimpleObjectPool())
2631 Возвращает ObjectPool->GetOrCreateObject(Class, World, bIsExistingObject)
```

<a id="sym-375780"></a>

## FNiagaraWorldManager::ObjectPoolGetOrCreate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2634 · function

```
UObject * FNiagaraWorldManager::ObjectPoolGetOrCreate(UClass * Class)
```

AST · строки 2634–2638

```
2636 Объявляет — bool bIsExistingObject;
2637 Возвращает ObjectPoolGetOrCreate(Class, bIsExistingObject)
```

<a id="sym-375781"></a>

## FNiagaraWorldManager::ObjectPoolReturn

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2640 · function

```
void FNiagaraWorldManager::ObjectPoolReturn(UObject * Obj)
```

AST · строки 2640–2650

```
2642 Вызывает check(IsInGameThread())
2643 Если (::IsValid(Obj) && GNiagaraWorldManagerObjectPoolEnabled)
2645   Если (ensure(ObjectPool) && ensure(Obj->GetOuter() == World))
2647     Вызывает ObjectPool->ReturnObject(Obj)
```

<a id="sym-375782"></a>

## FNiagaraWorldManager::IsComponentLocalPlayerLinked

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2652 · function

```
bool FNiagaraWorldManager::IsComponentLocalPlayerLinked(const USceneComponent * InComponent)
```

AST · строки 2652–2683

```
2654 Вызывает check(InComponent)
2657 Если (const AActor* Owner = InComponent->GetOwner())
2659   Если (const APawn* OwnerPawn = Cast<const APawn>(Owner))
2661     Если (OwnerPawn->IsLocallyViewed())
2663       Возвращает true
2667   Если (const APawn* Instigator = Owner->GetInstigator())
2669     Если (Instigator->IsLocallyViewed())
2671       Возвращает true
2677 Если (InComponent->GetAttachParent() && IsComponentLocalPlayerLinked(InComponent->GetAttachParent()))
2679   Возвращает true
2682 Возвращает false
```

<a id="sym-375783"></a>

## FNiagaraWorldManager::SetTickGroupPriority

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2685 · function

```
void FNiagaraWorldManager::SetTickGroupPriority(const int32 NiagaraTickGroupIndex,const bool bHighPriority)
```

AST · строки 2685–2692

```
2687 Вызывает check ((NiagaraTickGroupIndex >= 0) && (NiagaraTickGroupIndex < NiagaraNumTickGroups))
2688 Цикл — for ( int iTickPass=0; iTickPass < int(ENiagaraWorldManagerTickPass::Num); ++iTickPass)
2690   Вызывает TickFunctions[NiagaraTickGroupIndex][iTickPass].SetPriorityIncludingPrerequisites(bHighPriority)
```

<a id="sym-375784"></a>

## FNiagaraWorldManager::DumpScalabilityState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2696 · function

```
void FNiagaraWorldManager::DumpScalabilityState()
```

AST · строки 2696–2709

```
2698 Вызывает UE_LOGF(LogNiagara, Display, "========================================================================")
2699 Вызывает UE_LOGF(LogNiagara, Display, "Niagara World Manager Scalability State. 0x%p - %ls", World, *World->GetPathName())
2700 Вызывает UE_LOGF(LogNiagara, Display, "========================================================================")
2702 Перебор — for (auto& Pair : ScalabilityManagers)
2704   Объявляет — FNiagaraScalabilityManager& ScalabilityMan = Pair.Value;
2705   Вызывает ScalabilityMan.Dump()
2708 Вызывает UE_LOGF(LogNiagara, Display, "========================================================================")
```

<a id="sym-375785"></a>

## __anoneae61c380e02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2717 · function

```
__anoneae61c380e02(UWorld* World)
```

Лямбда AST · строки 2717–2720

```
2716 Захват лямбды — []
2718 Объявляет — FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(World);
2719 Вызывает WorldMan->DumpScalabilityState()
```

<a id="sym-375786"></a>

## FNiagaraCachedViewInfo::Init

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManager.cpp, строка 2724 · function

```
void FNiagaraCachedViewInfo::Init(const FWorldCachedViewInfo & WorldViewInfo)
```

AST · строки 2724–2756

```
2726 Записывает в ViewMat значение WorldViewInfo.ViewMatrix
2727 Записывает в ProjectionMat значение WorldViewInfo.ProjectionMatrix
2728 Записывает в ViewToWorld значение WorldViewInfo.ViewToWorld
2729 Записывает в ViewProjMat значение WorldViewInfo.ViewProjectionMatrix
2731 Вызывает FrutumPlanes.SetNumUninitialized(6)
2732 Если (!ViewProjMat.GetFrustumNearPlane(FrutumPlanes[0]))
2734   Записывает в FrutumPlanes[0] значение FPlane(0.0f, 0.0f, 0.0f, 0.0f)
2736 Если (!ViewProjMat.GetFrustumFarPlane(FrutumPlanes[1]))
2738   Записывает в FrutumPlanes[1] значение FPlane(0.0f, 0.0f, 0.0f, 0.0f)
2740 Если (!ViewProjMat.GetFrustumTopPlane(FrutumPlanes[2]))
2742   Записывает в FrutumPlanes[2] значение FPlane(0.0f, 0.0f, 0.0f, 0.0f)
2744 Если (!ViewProjMat.GetFrustumBottomPlane(FrutumPlanes[3]))
2746   Записывает в FrutumPlanes[3] значение FPlane(0.0f, 0.0f, 0.0f, 0.0f)
2748 Если (!ViewProjMat.GetFrustumLeftPlane(FrutumPlanes[4]))
2750   Записывает в FrutumPlanes[4] значение FPlane(0.0f, 0.0f, 0.0f, 0.0f)
2752 Если (!ViewProjMat.GetFrustumRightPlane(FrutumPlanes[5]))
2754   Записывает в FrutumPlanes[5] значение FPlane(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-375787"></a>

## FNiagaraWorldManager::GetOrCreateDataManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraWorldManagerImpl.h, строка 9 · function

```
T & FNiagaraWorldManager::GetOrCreateDataManager()
```

Границы Ctags · строки 9–28

```
11 Объявляет — FName ManagerName = T::StaticClass()->GetFName();
12 Объявляет — T* Ret = nullptr;
13 Если (TObjectPtr<UNiagaraDataManager>* Found = DataManagers.Find(ManagerName))
15   Записывает в Ret значение Cast<T>(Found->Get())
18 Если (Ret == nullptr)
20   Объявляет — TObjectPtr<UNiagaraDataManager>& NewMan = DataManagers.Add(ManagerName);
21   Записывает в NewMan значение NewObject<T>(GetTransientPackageAsObject(), ManagerName)
22   Вызывает NewMan->Init(this)
23   Записывает в Ret значение CastChecked<T>(NewMan.Get())
26 Вызывает check(Ret)
27 Возвращает *Ret
```

<a id="sym-375788"></a>

## FNiagaraStatelessExpressionColor::Build

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 13 · function

```
FInstancedStruct FNiagaraStatelessExpressionColor::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 13–24

```
15 Объявляет — FInstancedStruct BuiltExpression;
16 Если (IsConstant())
18   Объявляет — FNiagaraStatelessExpressionColorConstant ConstantExpression;
19   Объявляет — FNiagaraParameterStore EmptyParameterStore;
20   Записывает в ConstantExpression.A значение EvaluateInternal(FEvaluateContext(EmptyParameterStore))
21   Возвращает FInstancedStruct::Make(ConstantExpression)
23 Возвращает BuildInternal(BuildContext)
```

<a id="sym-375789"></a>

## FNiagaraStatelessExpressionColorConstant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 28 · function

```
FLinearColor FNiagaraStatelessExpressionColorConstant::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 28–31

```
30 Возвращает A
```

<a id="sym-375790"></a>

## FNiagaraStatelessExpressionColorConstant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 33 · function

```
bool FNiagaraStatelessExpressionColorConstant::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-375791"></a>

## FNiagaraStatelessExpressionColorBinding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 40 · function

```
FInstancedStruct FNiagaraStatelessExpressionColorBinding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 40–47

```
42 Объявляет — FNiagaraStatelessExpressionColorBinding BuiltExpression;
43 Записывает в BuiltExpression.A значение A
44 Записывает в BuiltExpression.ParameterOffset значение BuildContext.AddRendererBinding(FNiagaraVariableBase(GetOutputTypeDef(), A))
45 Обновляет BuiltExpression.ParameterOffset операцией *= с sizeof(uint32)
46 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375792"></a>

## FNiagaraStatelessExpressionColorBinding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 49 · function

```
FLinearColor FNiagaraStatelessExpressionColorBinding::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 49–52

```
51 Возвращает Context.ParameterStore.GetParameterValueFromOffset<FLinearColor>(ParameterOffset)
```

<a id="sym-375793"></a>

## FNiagaraStatelessExpressionColorAdd::FNiagaraStatelessExpressionColorAdd

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 56 · function

```
FNiagaraStatelessExpressionColorAdd::FNiagaraStatelessExpressionColorAdd()
```

AST · строки 56–60

```
58 Вызывает A.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
59 Вызывает B.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
```

<a id="sym-375794"></a>

## FNiagaraStatelessExpressionColorAdd::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 62 · function

```
FInstancedStruct FNiagaraStatelessExpressionColorAdd::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 62–68

```
64 Объявляет — FNiagaraStatelessExpressionColorAdd BuiltExpression;
65 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
66 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
67 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375795"></a>

## FNiagaraStatelessExpressionColorAdd::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 70 · function

```
FLinearColor FNiagaraStatelessExpressionColorAdd::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 70–75

```
72 Объявляет — const FLinearColor AValue = A.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
73 Объявляет — const FLinearColor BValue = B.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
74 Возвращает AValue + BValue
```

<a id="sym-375796"></a>

## FNiagaraStatelessExpressionColorAdd::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 77 · function

```
bool FNiagaraStatelessExpressionColorAdd::IsConstant() const
```

AST · строки 77–80

```
79 Возвращает A.Get<FNiagaraStatelessExpressionColor>().IsConstant() && B.Get<FNiagaraStatelessExpressionColor>().IsConstant()
```

<a id="sym-375797"></a>

## FNiagaraStatelessExpressionColorSubtract::FNiagaraStatelessExpressionColorSubtract

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 84 · function

```
FNiagaraStatelessExpressionColorSubtract::FNiagaraStatelessExpressionColorSubtract()
```

AST · строки 84–88

```
86 Вызывает A.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
87 Вызывает B.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
```

<a id="sym-375798"></a>

## FNiagaraStatelessExpressionColorSubtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 90 · function

```
FInstancedStruct FNiagaraStatelessExpressionColorSubtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 90–96

```
92 Объявляет — FNiagaraStatelessExpressionColorSubtract BuiltExpression;
93 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
94 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
95 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375799"></a>

## FNiagaraStatelessExpressionColorSubtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 98 · function

```
FLinearColor FNiagaraStatelessExpressionColorSubtract::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 98–103

```
100 Объявляет — const FLinearColor AValue = A.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
101 Объявляет — const FLinearColor BValue = B.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
102 Возвращает AValue - BValue
```

<a id="sym-375800"></a>

## FNiagaraStatelessExpressionColorSubtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 105 · function

```
bool FNiagaraStatelessExpressionColorSubtract::IsConstant() const
```

AST · строки 105–108

```
107 Возвращает A.Get<FNiagaraStatelessExpressionColor>().IsConstant() && B.Get<FNiagaraStatelessExpressionColor>().IsConstant()
```

<a id="sym-375801"></a>

## FNiagaraStatelessExpressionColorMultiply::FNiagaraStatelessExpressionColorMultiply

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 112 · function

```
FNiagaraStatelessExpressionColorMultiply::FNiagaraStatelessExpressionColorMultiply()
```

AST · строки 112–116

```
114 Вызывает A.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
115 Вызывает B.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
```

<a id="sym-375802"></a>

## FNiagaraStatelessExpressionColorMultiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 118 · function

```
FInstancedStruct FNiagaraStatelessExpressionColorMultiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 118–124

```
120 Объявляет — FNiagaraStatelessExpressionColorMultiply BuiltExpression;
121 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
122 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
123 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375803"></a>

## FNiagaraStatelessExpressionColorMultiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 126 · function

```
FLinearColor FNiagaraStatelessExpressionColorMultiply::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 126–131

```
128 Объявляет — const FLinearColor AValue = A.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
129 Объявляет — const FLinearColor BValue = B.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
130 Возвращает AValue * BValue
```

<a id="sym-375804"></a>

## FNiagaraStatelessExpressionColorMultiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 133 · function

```
bool FNiagaraStatelessExpressionColorMultiply::IsConstant() const
```

AST · строки 133–136

```
135 Возвращает A.Get<FNiagaraStatelessExpressionColor>().IsConstant() && B.Get<FNiagaraStatelessExpressionColor>().IsConstant()
```

<a id="sym-375805"></a>

## FNiagaraStatelessExpressionColorDivide::FNiagaraStatelessExpressionColorDivide

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 140 · function

```
FNiagaraStatelessExpressionColorDivide::FNiagaraStatelessExpressionColorDivide()
```

AST · строки 140–144

```
142 Вызывает A.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
143 Вызывает B.InitializeAs<FNiagaraStatelessExpressionColorConstant>()
```

<a id="sym-375806"></a>

## FNiagaraStatelessExpressionColorDivide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 146 · function

```
FInstancedStruct FNiagaraStatelessExpressionColorDivide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 146–152

```
148 Объявляет — FNiagaraStatelessExpressionColorDivide BuiltExpression;
149 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
150 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
151 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375807"></a>

## FNiagaraStatelessExpressionColorDivide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 154 · function

```
FLinearColor FNiagaraStatelessExpressionColorDivide::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 154–164

```
156 Объявляет — const FLinearColor AValue = A.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
157 Объявляет — const FLinearColor BValue = B.Get<FNiagaraStatelessExpressionColor>().EvaluateInternal(Context);
158 Возвращает FLinearColor( FMath::Abs(BValue.R) > UE_SMALL_NUMBER ? AValue.R / BValue.R : 0.0f, FMath::Abs(BValue.G) > UE_SMALL_NUMBER ? AValue.G / BValue.G : 0.0f, FMath::Abs(BValue.B) > UE_SMALL_NUMBER ? AValue.B / BValue.B : 0.0f, FMath::Abs(BValue.A) > UE_SMALL_NUMBER ? AValue.A / BValue.A : 0.0f )
```

<a id="sym-375808"></a>

## FNiagaraStatelessExpressionColorDivide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionColor.cpp, строка 166 · function

```
bool FNiagaraStatelessExpressionColorDivide::IsConstant() const
```

AST · строки 166–169

```
168 Возвращает A.Get<FNiagaraStatelessExpressionColor>().IsConstant() && B.Get<FNiagaraStatelessExpressionColor>().IsConstant()
```

<a id="sym-375809"></a>

## FNiagaraStatelessExpressionFloat::Build

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 13 · function

```
FInstancedStruct FNiagaraStatelessExpressionFloat::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 13–24

```
15 Объявляет — FInstancedStruct BuiltExpression;
16 Если (IsConstant())
18   Объявляет — FNiagaraStatelessExpressionFloatConstant ConstantExpression;
19   Объявляет — FNiagaraParameterStore EmptyParameterStore;
20   Записывает в ConstantExpression.A значение EvaluateInternal(FEvaluateContext(EmptyParameterStore))
21   Возвращает FInstancedStruct::Make(ConstantExpression)
23 Возвращает BuildInternal(BuildContext)
```

<a id="sym-375810"></a>

## FNiagaraStatelessExpressionFloatConstant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 28 · function

```
float FNiagaraStatelessExpressionFloatConstant::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 28–31

```
30 Возвращает A
```

<a id="sym-375811"></a>

## FNiagaraStatelessExpressionFloatConstant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 33 · function

```
bool FNiagaraStatelessExpressionFloatConstant::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-375812"></a>

## FNiagaraStatelessExpressionFloatBinding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 40 · function

```
FInstancedStruct FNiagaraStatelessExpressionFloatBinding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 40–47

```
42 Объявляет — FNiagaraStatelessExpressionFloatBinding BuiltExpression;
43 Записывает в BuiltExpression.A значение A
44 Записывает в BuiltExpression.ParameterOffset значение BuildContext.AddRendererBinding(FNiagaraVariableBase(GetOutputTypeDef(), A))
45 Обновляет BuiltExpression.ParameterOffset операцией *= с sizeof(uint32)
46 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375813"></a>

## FNiagaraStatelessExpressionFloatBinding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 49 · function

```
float FNiagaraStatelessExpressionFloatBinding::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 49–52

```
51 Возвращает Context.ParameterStore.GetParameterValueFromOffset<float>(ParameterOffset)
```

<a id="sym-375814"></a>

## FNiagaraStatelessExpressionFloatAdd::FNiagaraStatelessExpressionFloatAdd

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 56 · function

```
FNiagaraStatelessExpressionFloatAdd::FNiagaraStatelessExpressionFloatAdd()
```

AST · строки 56–60

```
58 Вызывает A.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
59 Вызывает B.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
```

<a id="sym-375815"></a>

## FNiagaraStatelessExpressionFloatAdd::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 62 · function

```
FInstancedStruct FNiagaraStatelessExpressionFloatAdd::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 62–68

```
64 Объявляет — FNiagaraStatelessExpressionFloatAdd BuiltExpression;
65 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
66 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
67 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375816"></a>

## FNiagaraStatelessExpressionFloatAdd::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 70 · function

```
float FNiagaraStatelessExpressionFloatAdd::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 70–75

```
72 Объявляет — const float AValue = A.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
73 Объявляет — const float BValue = B.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
74 Возвращает AValue + BValue
```

<a id="sym-375817"></a>

## FNiagaraStatelessExpressionFloatAdd::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 77 · function

```
bool FNiagaraStatelessExpressionFloatAdd::IsConstant() const
```

AST · строки 77–80

```
79 Возвращает A.Get<FNiagaraStatelessExpressionFloat>().IsConstant() && B.Get<FNiagaraStatelessExpressionFloat>().IsConstant()
```

<a id="sym-375818"></a>

## FNiagaraStatelessExpressionFloatSubtract::FNiagaraStatelessExpressionFloatSubtract

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 84 · function

```
FNiagaraStatelessExpressionFloatSubtract::FNiagaraStatelessExpressionFloatSubtract()
```

AST · строки 84–88

```
86 Вызывает A.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
87 Вызывает B.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
```

<a id="sym-375819"></a>

## FNiagaraStatelessExpressionFloatSubtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 90 · function

```
FInstancedStruct FNiagaraStatelessExpressionFloatSubtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 90–96

```
92 Объявляет — FNiagaraStatelessExpressionFloatSubtract BuiltExpression;
93 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
94 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
95 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375820"></a>

## FNiagaraStatelessExpressionFloatSubtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 98 · function

```
float FNiagaraStatelessExpressionFloatSubtract::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 98–103

```
100 Объявляет — const float AValue = A.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
101 Объявляет — const float BValue = B.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
102 Возвращает AValue - BValue
```

<a id="sym-375821"></a>

## FNiagaraStatelessExpressionFloatSubtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 105 · function

```
bool FNiagaraStatelessExpressionFloatSubtract::IsConstant() const
```

AST · строки 105–108

```
107 Возвращает A.Get<FNiagaraStatelessExpressionFloat>().IsConstant() && B.Get<FNiagaraStatelessExpressionFloat>().IsConstant()
```

<a id="sym-375822"></a>

## FNiagaraStatelessExpressionFloatMultiply::FNiagaraStatelessExpressionFloatMultiply

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 112 · function

```
FNiagaraStatelessExpressionFloatMultiply::FNiagaraStatelessExpressionFloatMultiply()
```

AST · строки 112–116

```
114 Вызывает A.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
115 Вызывает B.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
```

<a id="sym-375823"></a>

## FNiagaraStatelessExpressionFloatMultiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 118 · function

```
FInstancedStruct FNiagaraStatelessExpressionFloatMultiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 118–124

```
120 Объявляет — FNiagaraStatelessExpressionFloatMultiply BuiltExpression;
121 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
122 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
123 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375824"></a>

## FNiagaraStatelessExpressionFloatMultiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 126 · function

```
float FNiagaraStatelessExpressionFloatMultiply::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 126–131

```
128 Объявляет — const float AValue = A.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
129 Объявляет — const float BValue = B.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
130 Возвращает AValue * BValue
```

<a id="sym-375825"></a>

## FNiagaraStatelessExpressionFloatMultiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 133 · function

```
bool FNiagaraStatelessExpressionFloatMultiply::IsConstant() const
```

AST · строки 133–136

```
135 Возвращает A.Get<FNiagaraStatelessExpressionFloat>().IsConstant() && B.Get<FNiagaraStatelessExpressionFloat>().IsConstant()
```

<a id="sym-375826"></a>

## FNiagaraStatelessExpressionFloatDivide::FNiagaraStatelessExpressionFloatDivide

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 140 · function

```
FNiagaraStatelessExpressionFloatDivide::FNiagaraStatelessExpressionFloatDivide()
```

AST · строки 140–144

```
142 Вызывает A.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
143 Вызывает B.InitializeAs<FNiagaraStatelessExpressionFloatConstant>()
```

<a id="sym-375827"></a>

## FNiagaraStatelessExpressionFloatDivide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 146 · function

```
FInstancedStruct FNiagaraStatelessExpressionFloatDivide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 146–152

```
148 Объявляет — FNiagaraStatelessExpressionFloatDivide BuiltExpression;
149 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
150 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
151 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375828"></a>

## FNiagaraStatelessExpressionFloatDivide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 154 · function

```
float FNiagaraStatelessExpressionFloatDivide::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 154–159

```
156 Объявляет — const float AValue = A.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
157 Объявляет — const float BValue = B.Get<FNiagaraStatelessExpressionFloat>().EvaluateInternal(Context);
158 Возвращает FMath::Abs(BValue) > UE_SMALL_NUMBER ? AValue / BValue : 0.0f
```

<a id="sym-375829"></a>

## FNiagaraStatelessExpressionFloatDivide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionFloat.cpp, строка 161 · function

```
bool FNiagaraStatelessExpressionFloatDivide::IsConstant() const
```

AST · строки 161–164

```
163 Возвращает A.Get<FNiagaraStatelessExpressionFloat>().IsConstant() && B.Get<FNiagaraStatelessExpressionFloat>().IsConstant()
```

<a id="sym-375830"></a>

## FNiagaraStatelessExpressionVec2::Build

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 13 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec2::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 13–24

```
15 Объявляет — FInstancedStruct BuiltExpression;
16 Если (IsConstant())
18   Объявляет — FNiagaraStatelessExpressionVec2Constant ConstantExpression;
19   Объявляет — FNiagaraParameterStore EmptyParameterStore;
20   Записывает в ConstantExpression.A значение EvaluateInternal(FEvaluateContext(EmptyParameterStore))
21   Возвращает FInstancedStruct::Make(ConstantExpression)
23 Возвращает BuildInternal(BuildContext)
```

<a id="sym-375831"></a>

## FNiagaraStatelessExpressionVec2Constant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 28 · function

```
FVector2f FNiagaraStatelessExpressionVec2Constant::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 28–31

```
30 Возвращает A
```

<a id="sym-375832"></a>

## FNiagaraStatelessExpressionVec2Constant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 33 · function

```
bool FNiagaraStatelessExpressionVec2Constant::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-375833"></a>

## FNiagaraStatelessExpressionVec2Binding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 40 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec2Binding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 40–47

```
42 Объявляет — FNiagaraStatelessExpressionVec2Binding BuiltExpression;
43 Записывает в BuiltExpression.A значение A
44 Записывает в BuiltExpression.ParameterOffset значение BuildContext.AddRendererBinding(FNiagaraVariableBase(GetOutputTypeDef(), A))
45 Обновляет BuiltExpression.ParameterOffset операцией *= с sizeof(uint32)
46 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375834"></a>

## FNiagaraStatelessExpressionVec2Binding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 49 · function

```
FVector2f FNiagaraStatelessExpressionVec2Binding::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 49–52

```
51 Возвращает Context.ParameterStore.GetParameterValueFromOffset<FVector2f>(ParameterOffset)
```

<a id="sym-375835"></a>

## FNiagaraStatelessExpressionVec2Add::FNiagaraStatelessExpressionVec2Add

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 56 · function

```
FNiagaraStatelessExpressionVec2Add::FNiagaraStatelessExpressionVec2Add()
```

AST · строки 56–60

```
58 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
59 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
```

<a id="sym-375836"></a>

## FNiagaraStatelessExpressionVec2Add::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 62 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec2Add::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 62–68

```
64 Объявляет — FNiagaraStatelessExpressionVec2Add BuiltExpression;
65 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
66 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
67 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375837"></a>

## FNiagaraStatelessExpressionVec2Add::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 70 · function

```
FVector2f FNiagaraStatelessExpressionVec2Add::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 70–75

```
72 Объявляет — const FVector2f AValue = A.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
73 Объявляет — const FVector2f BValue = B.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
74 Возвращает AValue + BValue
```

<a id="sym-375838"></a>

## FNiagaraStatelessExpressionVec2Add::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 77 · function

```
bool FNiagaraStatelessExpressionVec2Add::IsConstant() const
```

AST · строки 77–80

```
79 Возвращает A.Get<FNiagaraStatelessExpressionVec2>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec2>().IsConstant()
```

<a id="sym-375839"></a>

## FNiagaraStatelessExpressionVec2Subtract::FNiagaraStatelessExpressionVec2Subtract

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 84 · function

```
FNiagaraStatelessExpressionVec2Subtract::FNiagaraStatelessExpressionVec2Subtract()
```

AST · строки 84–88

```
86 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
87 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
```

<a id="sym-375840"></a>

## FNiagaraStatelessExpressionVec2Subtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 90 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec2Subtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 90–96

```
92 Объявляет — FNiagaraStatelessExpressionVec2Subtract BuiltExpression;
93 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
94 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
95 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375841"></a>

## FNiagaraStatelessExpressionVec2Subtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 98 · function

```
FVector2f FNiagaraStatelessExpressionVec2Subtract::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 98–103

```
100 Объявляет — const FVector2f AValue = A.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
101 Объявляет — const FVector2f BValue = B.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
102 Возвращает AValue - BValue
```

<a id="sym-375842"></a>

## FNiagaraStatelessExpressionVec2Subtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 105 · function

```
bool FNiagaraStatelessExpressionVec2Subtract::IsConstant() const
```

AST · строки 105–108

```
107 Возвращает A.Get<FNiagaraStatelessExpressionVec2>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec2>().IsConstant()
```

<a id="sym-375843"></a>

## FNiagaraStatelessExpressionVec2Multiply::FNiagaraStatelessExpressionVec2Multiply

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 112 · function

```
FNiagaraStatelessExpressionVec2Multiply::FNiagaraStatelessExpressionVec2Multiply()
```

AST · строки 112–116

```
114 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
115 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
```

<a id="sym-375844"></a>

## FNiagaraStatelessExpressionVec2Multiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 118 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec2Multiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 118–124

```
120 Объявляет — FNiagaraStatelessExpressionVec2Multiply BuiltExpression;
121 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
122 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
123 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375845"></a>

## FNiagaraStatelessExpressionVec2Multiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 126 · function

```
FVector2f FNiagaraStatelessExpressionVec2Multiply::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 126–131

```
128 Объявляет — const FVector2f AValue = A.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
129 Объявляет — const FVector2f BValue = B.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
130 Возвращает AValue * BValue
```

<a id="sym-375846"></a>

## FNiagaraStatelessExpressionVec2Multiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 133 · function

```
bool FNiagaraStatelessExpressionVec2Multiply::IsConstant() const
```

AST · строки 133–136

```
135 Возвращает A.Get<FNiagaraStatelessExpressionVec2>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec2>().IsConstant()
```

<a id="sym-375847"></a>

## FNiagaraStatelessExpressionVec2Divide::FNiagaraStatelessExpressionVec2Divide

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 140 · function

```
FNiagaraStatelessExpressionVec2Divide::FNiagaraStatelessExpressionVec2Divide()
```

AST · строки 140–144

```
142 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
143 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec2Constant>()
```

<a id="sym-375848"></a>

## FNiagaraStatelessExpressionVec2Divide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 146 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec2Divide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 146–152

```
148 Объявляет — FNiagaraStatelessExpressionVec2Divide BuiltExpression;
149 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
150 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
151 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375849"></a>

## FNiagaraStatelessExpressionVec2Divide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 154 · function

```
FVector2f FNiagaraStatelessExpressionVec2Divide::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 154–162

```
156 Объявляет — const FVector2f AValue = A.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
157 Объявляет — const FVector2f BValue = B.Get<FNiagaraStatelessExpressionVec2>().EvaluateInternal(Context);
158 Возвращает FVector2f( FMath::Abs(BValue.X) > UE_SMALL_NUMBER ? AValue.X / BValue.X : 0.0f, FMath::Abs(BValue.Y) > UE_SMALL_NUMBER ? AValue.Y / BValue.Y : 0.0f )
```

<a id="sym-375850"></a>

## FNiagaraStatelessExpressionVec2Divide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec2.cpp, строка 164 · function

```
bool FNiagaraStatelessExpressionVec2Divide::IsConstant() const
```

AST · строки 164–167

```
166 Возвращает A.Get<FNiagaraStatelessExpressionVec2>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec2>().IsConstant()
```

<a id="sym-375851"></a>

## FNiagaraStatelessExpressionVec3::Build

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 13 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec3::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 13–24

```
15 Объявляет — FInstancedStruct BuiltExpression;
16 Если (IsConstant())
18   Объявляет — FNiagaraStatelessExpressionVec3Constant ConstantExpression;
19   Объявляет — FNiagaraParameterStore EmptyParameterStore;
20   Записывает в ConstantExpression.A значение EvaluateInternal(FEvaluateContext(EmptyParameterStore))
21   Возвращает FInstancedStruct::Make(ConstantExpression)
23 Возвращает BuildInternal(BuildContext)
```

<a id="sym-375852"></a>

## FNiagaraStatelessExpressionVec3Constant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 28 · function

```
FVector3f FNiagaraStatelessExpressionVec3Constant::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 28–31

```
30 Возвращает A
```

<a id="sym-375853"></a>

## FNiagaraStatelessExpressionVec3Constant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 33 · function

```
bool FNiagaraStatelessExpressionVec3Constant::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-375854"></a>

## FNiagaraStatelessExpressionVec3Binding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 40 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec3Binding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 40–47

```
42 Объявляет — FNiagaraStatelessExpressionVec3Binding BuiltExpression;
43 Записывает в BuiltExpression.A значение A
44 Записывает в BuiltExpression.ParameterOffset значение BuildContext.AddRendererBinding(FNiagaraVariableBase(GetOutputTypeDef(), A))
45 Обновляет BuiltExpression.ParameterOffset операцией *= с sizeof(uint32)
46 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375855"></a>

## FNiagaraStatelessExpressionVec3Binding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 49 · function

```
FVector3f FNiagaraStatelessExpressionVec3Binding::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 49–52

```
51 Возвращает Context.ParameterStore.GetParameterValueFromOffset<FVector3f>(ParameterOffset)
```

<a id="sym-375856"></a>

## FNiagaraStatelessExpressionVec3Add::FNiagaraStatelessExpressionVec3Add

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 56 · function

```
FNiagaraStatelessExpressionVec3Add::FNiagaraStatelessExpressionVec3Add()
```

AST · строки 56–60

```
58 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
59 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
```

<a id="sym-375857"></a>

## FNiagaraStatelessExpressionVec3Add::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 62 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec3Add::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 62–68

```
64 Объявляет — FNiagaraStatelessExpressionVec3Add BuiltExpression;
65 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
66 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
67 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375858"></a>

## FNiagaraStatelessExpressionVec3Add::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 70 · function

```
FVector3f FNiagaraStatelessExpressionVec3Add::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 70–75

```
72 Объявляет — const FVector3f AValue = A.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
73 Объявляет — const FVector3f BValue = B.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
74 Возвращает AValue + BValue
```

<a id="sym-375859"></a>

## FNiagaraStatelessExpressionVec3Add::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 77 · function

```
bool FNiagaraStatelessExpressionVec3Add::IsConstant() const
```

AST · строки 77–80

```
79 Возвращает A.Get<FNiagaraStatelessExpressionVec3>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec3>().IsConstant()
```

<a id="sym-375860"></a>

## FNiagaraStatelessExpressionVec3Subtract::FNiagaraStatelessExpressionVec3Subtract

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 84 · function

```
FNiagaraStatelessExpressionVec3Subtract::FNiagaraStatelessExpressionVec3Subtract()
```

AST · строки 84–88

```
86 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
87 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
```

<a id="sym-375861"></a>

## FNiagaraStatelessExpressionVec3Subtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 90 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec3Subtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 90–96

```
92 Объявляет — FNiagaraStatelessExpressionVec3Subtract BuiltExpression;
93 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
94 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
95 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375862"></a>

## FNiagaraStatelessExpressionVec3Subtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 98 · function

```
FVector3f FNiagaraStatelessExpressionVec3Subtract::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 98–103

```
100 Объявляет — const FVector3f AValue = A.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
101 Объявляет — const FVector3f BValue = B.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
102 Возвращает AValue - BValue
```

<a id="sym-375863"></a>

## FNiagaraStatelessExpressionVec3Subtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 105 · function

```
bool FNiagaraStatelessExpressionVec3Subtract::IsConstant() const
```

AST · строки 105–108

```
107 Возвращает A.Get<FNiagaraStatelessExpressionVec3>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec3>().IsConstant()
```

<a id="sym-375864"></a>

## FNiagaraStatelessExpressionVec3Multiply::FNiagaraStatelessExpressionVec3Multiply

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 112 · function

```
FNiagaraStatelessExpressionVec3Multiply::FNiagaraStatelessExpressionVec3Multiply()
```

AST · строки 112–116

```
114 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
115 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
```

<a id="sym-375865"></a>

## FNiagaraStatelessExpressionVec3Multiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 118 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec3Multiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 118–124

```
120 Объявляет — FNiagaraStatelessExpressionVec3Multiply BuiltExpression;
121 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
122 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
123 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375866"></a>

## FNiagaraStatelessExpressionVec3Multiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 126 · function

```
FVector3f FNiagaraStatelessExpressionVec3Multiply::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 126–131

```
128 Объявляет — const FVector3f AValue = A.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
129 Объявляет — const FVector3f BValue = B.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
130 Возвращает AValue * BValue
```

<a id="sym-375867"></a>

## FNiagaraStatelessExpressionVec3Multiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 133 · function

```
bool FNiagaraStatelessExpressionVec3Multiply::IsConstant() const
```

AST · строки 133–136

```
135 Возвращает A.Get<FNiagaraStatelessExpressionVec3>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec3>().IsConstant()
```

<a id="sym-375868"></a>

## FNiagaraStatelessExpressionVec3Divide::FNiagaraStatelessExpressionVec3Divide

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 140 · function

```
FNiagaraStatelessExpressionVec3Divide::FNiagaraStatelessExpressionVec3Divide()
```

AST · строки 140–144

```
142 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
143 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec3Constant>()
```

<a id="sym-375869"></a>

## FNiagaraStatelessExpressionVec3Divide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 146 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec3Divide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 146–152

```
148 Объявляет — FNiagaraStatelessExpressionVec3Divide BuiltExpression;
149 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
150 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
151 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375870"></a>

## FNiagaraStatelessExpressionVec3Divide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 154 · function

```
FVector3f FNiagaraStatelessExpressionVec3Divide::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 154–163

```
156 Объявляет — const FVector3f AValue = A.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
157 Объявляет — const FVector3f BValue = B.Get<FNiagaraStatelessExpressionVec3>().EvaluateInternal(Context);
158 Возвращает FVector3f( FMath::Abs(BValue.X) > UE_SMALL_NUMBER ? AValue.X / BValue.X : 0.0f, FMath::Abs(BValue.Y) > UE_SMALL_NUMBER ? AValue.Y / BValue.Y : 0.0f, FMath::Abs(BValue.Z) > UE_SMALL_NUMBER ? AValue.Z / BValue.Z : 0.0f )
```

<a id="sym-375871"></a>

## FNiagaraStatelessExpressionVec3Divide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec3.cpp, строка 165 · function

```
bool FNiagaraStatelessExpressionVec3Divide::IsConstant() const
```

AST · строки 165–168

```
167 Возвращает A.Get<FNiagaraStatelessExpressionVec3>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec3>().IsConstant()
```

<a id="sym-375872"></a>

## FNiagaraStatelessExpressionVec4::Build

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 13 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec4::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 13–24

```
15 Объявляет — FInstancedStruct BuiltExpression;
16 Если (IsConstant())
18   Объявляет — FNiagaraStatelessExpressionVec4Constant ConstantExpression;
19   Объявляет — FNiagaraParameterStore EmptyParameterStore;
20   Записывает в ConstantExpression.A значение EvaluateInternal(FEvaluateContext(EmptyParameterStore))
21   Возвращает FInstancedStruct::Make(ConstantExpression)
23 Возвращает BuildInternal(BuildContext)
```

<a id="sym-375873"></a>

## FNiagaraStatelessExpressionVec4Constant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 28 · function

```
FVector4f FNiagaraStatelessExpressionVec4Constant::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 28–31

```
30 Возвращает A
```

<a id="sym-375874"></a>

## FNiagaraStatelessExpressionVec4Constant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 33 · function

```
bool FNiagaraStatelessExpressionVec4Constant::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-375875"></a>

## FNiagaraStatelessExpressionVec4Binding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 40 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec4Binding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 40–47

```
42 Объявляет — FNiagaraStatelessExpressionVec4Binding BuiltExpression;
43 Записывает в BuiltExpression.A значение A
44 Записывает в BuiltExpression.ParameterOffset значение BuildContext.AddRendererBinding(FNiagaraVariableBase(GetOutputTypeDef(), A))
45 Обновляет BuiltExpression.ParameterOffset операцией *= с sizeof(uint32)
46 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375876"></a>

## FNiagaraStatelessExpressionVec4Binding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 49 · function

```
FVector4f FNiagaraStatelessExpressionVec4Binding::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 49–52

```
51 Возвращает Context.ParameterStore.GetParameterValueFromOffset<FVector4f>(ParameterOffset)
```

<a id="sym-375877"></a>

## FNiagaraStatelessExpressionVec4Add::FNiagaraStatelessExpressionVec4Add

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 56 · function

```
FNiagaraStatelessExpressionVec4Add::FNiagaraStatelessExpressionVec4Add()
```

AST · строки 56–60

```
58 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
59 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
```

<a id="sym-375878"></a>

## FNiagaraStatelessExpressionVec4Add::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 62 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec4Add::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 62–68

```
64 Объявляет — FNiagaraStatelessExpressionVec4Add BuiltExpression;
65 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
66 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
67 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375879"></a>

## FNiagaraStatelessExpressionVec4Add::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 70 · function

```
FVector4f FNiagaraStatelessExpressionVec4Add::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 70–75

```
72 Объявляет — const FVector4f AValue = A.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
73 Объявляет — const FVector4f BValue = B.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
74 Возвращает AValue + BValue
```

<a id="sym-375880"></a>

## FNiagaraStatelessExpressionVec4Add::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 77 · function

```
bool FNiagaraStatelessExpressionVec4Add::IsConstant() const
```

AST · строки 77–80

```
79 Возвращает A.Get<FNiagaraStatelessExpressionVec4>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec4>().IsConstant()
```

<a id="sym-375881"></a>

## FNiagaraStatelessExpressionVec4Subtract::FNiagaraStatelessExpressionVec4Subtract

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 84 · function

```
FNiagaraStatelessExpressionVec4Subtract::FNiagaraStatelessExpressionVec4Subtract()
```

AST · строки 84–88

```
86 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
87 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
```

<a id="sym-375882"></a>

## FNiagaraStatelessExpressionVec4Subtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 90 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec4Subtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 90–96

```
92 Объявляет — FNiagaraStatelessExpressionVec4Subtract BuiltExpression;
93 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
94 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
95 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375883"></a>

## FNiagaraStatelessExpressionVec4Subtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 98 · function

```
FVector4f FNiagaraStatelessExpressionVec4Subtract::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 98–103

```
100 Объявляет — const FVector4f AValue = A.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
101 Объявляет — const FVector4f BValue = B.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
102 Возвращает AValue - BValue
```

<a id="sym-375884"></a>

## FNiagaraStatelessExpressionVec4Subtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 105 · function

```
bool FNiagaraStatelessExpressionVec4Subtract::IsConstant() const
```

AST · строки 105–108

```
107 Возвращает A.Get<FNiagaraStatelessExpressionVec4>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec4>().IsConstant()
```

<a id="sym-375885"></a>

## FNiagaraStatelessExpressionVec4Multiply::FNiagaraStatelessExpressionVec4Multiply

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 112 · function

```
FNiagaraStatelessExpressionVec4Multiply::FNiagaraStatelessExpressionVec4Multiply()
```

AST · строки 112–116

```
114 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
115 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
```

<a id="sym-375886"></a>

## FNiagaraStatelessExpressionVec4Multiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 118 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec4Multiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 118–124

```
120 Объявляет — FNiagaraStatelessExpressionVec4Multiply BuiltExpression;
121 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
122 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
123 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375887"></a>

## FNiagaraStatelessExpressionVec4Multiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 126 · function

```
FVector4f FNiagaraStatelessExpressionVec4Multiply::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 126–131

```
128 Объявляет — const FVector4f AValue = A.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
129 Объявляет — const FVector4f BValue = B.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
130 Возвращает AValue * BValue
```

<a id="sym-375888"></a>

## FNiagaraStatelessExpressionVec4Multiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 133 · function

```
bool FNiagaraStatelessExpressionVec4Multiply::IsConstant() const
```

AST · строки 133–136

```
135 Возвращает A.Get<FNiagaraStatelessExpressionVec4>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec4>().IsConstant()
```

<a id="sym-375889"></a>

## FNiagaraStatelessExpressionVec4Divide::FNiagaraStatelessExpressionVec4Divide

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 140 · function

```
FNiagaraStatelessExpressionVec4Divide::FNiagaraStatelessExpressionVec4Divide()
```

AST · строки 140–144

```
142 Вызывает A.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
143 Вызывает B.InitializeAs<FNiagaraStatelessExpressionVec4Constant>()
```

<a id="sym-375890"></a>

## FNiagaraStatelessExpressionVec4Divide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 146 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec4Divide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 146–152

```
148 Объявляет — FNiagaraStatelessExpressionVec4Divide BuiltExpression;
149 Записывает в BuiltExpression.A значение A.Get<FNiagaraStatelessExpression>().Build(BuildContext)
150 Записывает в BuiltExpression.B значение B.Get<FNiagaraStatelessExpression>().Build(BuildContext)
151 Возвращает FInstancedStruct::Make(BuiltExpression)
```

<a id="sym-375891"></a>

## FNiagaraStatelessExpressionVec4Divide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 154 · function

```
FVector4f FNiagaraStatelessExpressionVec4Divide::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 154–164

```
156 Объявляет — const FVector4f AValue = A.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
157 Объявляет — const FVector4f BValue = B.Get<FNiagaraStatelessExpressionVec4>().EvaluateInternal(Context);
158 Возвращает FVector4f( FMath::Abs(BValue.X) > UE_SMALL_NUMBER ? AValue.X / BValue.X : 0.0f, FMath::Abs(BValue.Y) > UE_SMALL_NUMBER ? AValue.Y / BValue.Y : 0.0f, FMath::Abs(BValue.Z) > UE_SMALL_NUMBER ? AValue.Z / BValue.Z : 0.0f, FMath::Abs(BValue.W) > UE_SMALL_NUMBER ? AValue.W / BValue.W : 0.0f )
```

<a id="sym-375892"></a>

## FNiagaraStatelessExpressionVec4Divide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Expressions/NiagaraStatelessExpressionVec4.cpp, строка 166 · function

```
bool FNiagaraStatelessExpressionVec4Divide::IsConstant() const
```

AST · строки 166–169

```
168 Возвращает A.Get<FNiagaraStatelessExpressionVec4>().IsConstant() && B.Get<FNiagaraStatelessExpressionVec4>().IsConstant()
```

<a id="sym-375893"></a>

## FNiagaraStatelessSystemScaleBuildData::GetName

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModuleCommon.cpp, строка 5 · function

```
FName FNiagaraStatelessSystemScaleBuildData::GetName()
```

AST · строки 5–8

```
7 Возвращает StaticStruct()->GetFName()
```

<a id="sym-375894"></a>

## NiagaraStateless::FPhysicsBuildData::GetName

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModuleCommon.cpp, строка 12 · function

```
FName NiagaraStateless::FPhysicsBuildData::GetName()
```

Возвращает результат FName с аргументами "FPhysicsBuildData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FName("FPhysicsBuildData")
```

<a id="sym-375895"></a>

## NiagaraStateless::DirectionToQuat

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModuleCommon.cpp, строка 17 · function

```
FQuat4f NiagaraStateless::DirectionToQuat(FVector3f Direction)
```

AST · строки 17–33

```
19 Записывает в Direction значение Direction.GetSafeNormal(UE_KINDA_SMALL_NUMBER, FVector3f::ZAxisVector)
21 Объявляет — const FVector3f Forward = FVector3f::ZAxisVector;
22 Объявляет — const float Dot = FVector3f::DotProduct(Forward, Direction);
23 Если (Dot < -0.99999f)
25   Возвращает FQuat4f(FVector3f::YAxisVector, PI)
28 Объявляет — const FVector3f Axis = FVector3f::CrossProduct(Forward, Direction);
29 Объявляет — const float Angle = FMath::Acos(Dot);
30 Объявляет — FQuat4f Quat(Axis, Angle);
31 Вызывает Quat.Normalize()
32 Возвращает Quat
```

<a id="sym-375896"></a>

## UNiagaraStatelessModule_AccelerationForce::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_AccelerationForce.cpp, строка 8 · function

```
void UNiagaraStatelessModule_AccelerationForce::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 8–21

```
10 Если (!IsModuleEnabled())
12   Завершает вызов без значения
15 Объявляет — const FNiagaraStatelessRangeVector3 AccelerationRange = AccelerationDistribution.CalculateRange(FVector3f::ZeroVector);
17 Объявляет — NiagaraStateless::FPhysicsBuildData& PhysicsBuildData = BuildContext.GetTransientBuildData<NiagaraStateless::FPhysicsBuildData>();
18 Записывает в PhysicsBuildData.AccelerationCoordinateSpace значение CoordinateSpace
19 Обновляет PhysicsBuildData.AccelerationRange.Min операцией += с AccelerationRange.Min
20 Обновляет PhysicsBuildData.AccelerationRange.Max операцией += с AccelerationRange.Max
```

<a id="sym-375897"></a>

## UNiagaraStatelessModule_AddVelocity::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_AddVelocity.cpp, строка 8 · function

```
void UNiagaraStatelessModule_AddVelocity::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 8–48

```
10 Если (!IsModuleEnabled())
12   Завершает вызов без значения
15 Объявляет — NiagaraStateless::FPhysicsBuildData& PhysicsBuildData = BuildContext.GetTransientBuildData<NiagaraStateless::FPhysicsBuildData>();
16 Если (VelocityType == ENSM_VelocityType::Linear)
18   Объявляет — const FNiagaraStatelessRangeVector3 VelocityRange = BuildContext.ConvertDistributionToRange(LinearVelocityDistribution, FVector3f::ZeroVector);
19   Записывает в PhysicsBuildData.LinearVelocityCoordinateSpace значение CoordinateSpace
20   Записывает в PhysicsBuildData.LinearVelocityRange значение BuildContext.ConvertDistributionToRange(LinearVelocityDistribution, FVector3f::ZeroVector)
21   Записывает в PhysicsBuildData.LinearVelocityScale значение BuildContext.ConvertDistributionToRange(LinearVelocityScale, 1.0f)
23 Иначе
23   Если (VelocityType == ENSM_VelocityType::FromPoint)
25     Вызывает ensureMsgf(PhysicsBuildData.bPointVelocity == false, TEXT("Only a single point force is supported at the moment."))
27     Записывает в PhysicsBuildData.bPointVelocity значение true
28     Записывает в PhysicsBuildData.PointCoordinateSpace значение CoordinateSpace
29     Записывает в PhysicsBuildData.PointVelocityRange значение BuildContext.ConvertDistributionToRange(PointVelocityDistribution, 0.0f)
30     Записывает в PhysicsBuildData.PointVelocityScale значение BuildContext.ConvertDistributionToRange(PointVelocityScale, 1.0f)
31     Записывает в PhysicsBuildData.PointOrigin значение PointOrigin
33   Иначе
33     Если (VelocityType == ENSM_VelocityType::InCone)
35       Вызывает ensureMsgf(PhysicsBuildData.bConeVelocity == false, TEXT("Only a single cone force is supported at the moment."))
37       Записывает в PhysicsBuildData.bConeVelocity значение true
38       Записывает в PhysicsBuildData.ConeCoordinateSpace значение CoordinateSpace
39       Записывает в PhysicsBuildData.bUseConeConeRotator значение ConeRotationType == ENSM_ConeRotationType::Rotation
40       Записывает в PhysicsBuildData.ConeRotator значение ConeRotationType == ENSM_ConeRotationType::Rotation ? BuildContext.ConvertDistributionToRange(ConeRotation, FRotator3f::ZeroRotator) : FNiagaraStatelessRangeRotator(FRotator3f::ZeroRotator)
41       Записывает в PhysicsBuildData.ConeDirection значение ConeRotationType == ENSM_ConeRotationType::Direction ? BuildContext.ConvertDistributionToRange(ConeDirection, FVector3f::ZAxisVector) : FNiagaraStatelessRangeVector3(FVector3f::ZAxisVector)
42       Записывает в PhysicsBuildData.ConeVelocityRange значение BuildContext.ConvertDistributionToRange(ConeVelocityDistribution, 0.0f)
43       Записывает в PhysicsBuildData.ConeVelocityScale значение BuildContext.ConvertDistributionToRange(ConeVelocityScale, 1.0f)
44       Записывает в PhysicsBuildData.ConeOuterAngle значение ConeAngle
45       Записывает в PhysicsBuildData.ConeInnerAngle значение InnerCone
46       Записывает в PhysicsBuildData.ConeVelocityFalloff значение bSpeedFalloffFromConeAxisEnabled ? FMath::Clamp(SpeedFalloffFromConeAxis, 0.0f, 1.0f) : 0.0f
```

<a id="sym-375898"></a>

## UNiagaraStatelessModule_AddVelocity::DrawDebug

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_AddVelocity.cpp, строка 51 · function

```
void UNiagaraStatelessModule_AddVelocity::DrawDebug(const FNiagaraStatelessDrawDebugContext & DrawDebugContext) const
```

AST · строки 51–142

```
53 Объявляет — const FVector WorldOrigin = DrawDebugContext.TransformPosition(FVector3f::ZeroVector);
55 Выбор ветви — switch (VelocityType)
57   Ветка ENSM_VelocityType::Linear
59     Объявляет — const FNiagaraStatelessRangeVector3 LinearVelocityRange = LinearVelocityDistribution.CalculateRange(FVector3f::ZeroVector);
60     Объявляет — const FNiagaraStatelessRangeFloat LinearVelocityScaleRange = LinearVelocityScale.CalculateRange();
61     Объявляет — const FVector MinDir = FVector(LinearVelocityRange.Min * LinearVelocityScaleRange.Min * LinearVelocityRange.Min);
62     Объявляет — const FVector MaxDir = FVector(LinearVelocityRange.Max * LinearVelocityScaleRange.Max * LinearVelocityRange.Max);
63     Вызывает DrawDebugContext.DrawArrow(FVector::ZeroVector, MinDir)
65     Если (!FMath::IsNearlyEqual(MinDir.Length(), MaxDir.Length()))
67       Вызывает DrawDebugContext.DrawArrow(WorldOrigin, MaxDir)
69     Выходит из ближайшего цикла или switch — break;
72   Ветка ENSM_VelocityType::InCone
74     Объявляет — FQuat4f LocalConeQuat;
75     Если (ConeRotationType == ENSM_ConeRotationType::Rotation)
77       Если (ConeRotation.IsBinding())
79         Завершает вызов без значения
82       Записывает в LocalConeQuat значение ConeRotation.CalculateRange().Min.Quaternion()
84     Иначе
86       Если (ConeDirection.IsBinding())
88         Завершает вызов без значения
90       Записывает в LocalConeQuat значение NiagaraStateless::DirectionToQuat(ConeDirection.CalculateRange().Min)
93     Объявляет — const FQuat ConeQuat = DrawDebugContext.TransformRotation(LocalConeQuat);
94     Объявляет — const float ConeHAngle = ConeAngle / 2.0f;
96     Объявляет — TOptional<float> InnerConeHAngle;
97     Если (InnerCone > 0.0f && !FMath::IsNearlyEqual(ConeAngle, InnerCone))
99       Записывает в InnerConeHAngle значение InnerCone / 2.0f
102     Объявляет — const FNiagaraStatelessRangeFloat ConeVelocityScaleRange = ConeVelocityScale.CalculateRange();
103     Объявляет — FNiagaraStatelessRangeFloat ConeVelocityRange = ConeVelocityDistribution.CalculateRange(0.0f);
104     Обновляет ConeVelocityRange.Min операцией *= с ConeVelocityScaleRange.Min
105     Обновляет ConeVelocityRange.Max операцией *= с ConeVelocityScaleRange.Max
107     Вызывает DrawDebugContext.DrawCone(WorldOrigin, ConeQuat, ConeHAngle, ConeVelocityRange.Min)
108     Если (InnerConeHAngle.IsSet())
110       Вызывает DrawDebugContext.DrawCone(WorldOrigin, ConeQuat, InnerConeHAngle.GetValue(), ConeVelocityRange.Min)
113     Если (!FMath::IsNearlyEqual(ConeVelocityRange.Min, ConeVelocityRange.Max))
115       Вызывает DrawDebugContext.DrawCone(WorldOrigin, ConeQuat, ConeHAngle, ConeVelocityRange.Max)
116       Если (InnerConeHAngle.IsSet())
118         Вызывает DrawDebugContext.DrawCone(WorldOrigin, ConeQuat, InnerConeHAngle.GetValue(), ConeVelocityRange.Max)
121     Выходит из ближайшего цикла или switch — break;
124   Ветка ENSM_VelocityType::FromPoint
126     Объявляет — const FNiagaraStatelessRangeFloat PointVelocityScaleRange = PointVelocityScale.CalculateRange();
127     Объявляет — FNiagaraStatelessRangeFloat PointVelocityRange = PointVelocityDistribution.CalculateRange(0.0f);
128     Обновляет PointVelocityRange.Min операцией *= с PointVelocityScaleRange.Min
129     Обновляет PointVelocityRange.Max операцией *= с PointVelocityScaleRange.Max
131     Если (!FMath::IsNearlyEqual(PointVelocityRange.Min, 0.0f))
133       Вызывает DrawDebugContext.DrawSphere(DrawDebugContext.TransformPosition(PointOrigin), PointVelocityRange.Min)
135     Если (!FMath::IsNearlyEqual(PointVelocityRange.Min, PointVelocityRange.Max))
137       Вызывает DrawDebugContext.DrawSphere(DrawDebugContext.TransformPosition(PointOrigin), PointVelocityRange.Max)
139     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-375899"></a>

## UNiagaraStatelessModule_ApplyOwnerScaleToAttributes::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ApplyOwnerScaleToAttributes.cpp, строка 8 · function

```
void UNiagaraStatelessModule_ApplyOwnerScaleToAttributes::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 8–33

```
10 Если (!IsModuleEnabled())
12   Завершает вызов без значения
15 Объявляет — const bool bAnyEnabled = SystemScaleData.bScaleCameraOffset || //SystemScaleData.bScaleDrag || SystemScaleData.bScaleForces || SystemScaleData.bScaleInitialVelocity || SystemScaleData.bScaleInitialRibbonWidth || //SystemScaleData.bScaleInitialMeshSize || SystemScaleData.bScaleInitialSpriteSize || SystemScaleData.bScaleInitialDecalSize || SystemScaleData.bScaleInitialLightRadius;
26 Если (bAnyEnabled == false)
28   Завершает вызов без значения
31 Объявляет — FNiagaraStatelessSystemScaleBuildData* BuildData = BuildContext.AllocateSharedBuiltData<FNiagaraStatelessSystemScaleBuildData>();
32 Записывает в *BuildData значение SystemScaleData
```

<a id="sym-375900"></a>

## NSMCalculateAccurateVelocityPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.cpp, строка 20 · function

```
void NSMCalculateAccurateVelocityPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 20–37

```
22 Объявляет — using namespace NiagaraStateless;
24 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
26 Объявляет — const float InvDeltaTime = ParticleSimulationContext.GetInvDeltaTime();
28 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
30   Объявляет — const FVector3f Position = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PositionVariableOffset, i, FVector3f::ZeroVector);
31   Объявляет — const FVector3f PreviousPosition = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, FVector3f::ZeroVector);
32   Объявляет — const FVector3f Velocity = (Position - PreviousPosition) * InvDeltaTime;
34   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->VelocityVariableOffset, i, Velocity)
35   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousVelocityVariableOffset, i, Velocity)
```

<a id="sym-375901"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.cpp, строка 40 · function

```
void UNiagaraStatelessModule_CalculateAccurateVelocity::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 40–57

```
42 Объявляет — using namespace NSMCalculateAccurateVelocityPrivate;
44 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
46 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
47 Записывает в BuiltData->PositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PositionVariable)
48 Записывает в BuiltData->PreviousPositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousPositionVariable)
49 Записывает в BuiltData->VelocityVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.VelocityVariable)
50 Записывает в BuiltData->PreviousVelocityVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousVelocityVariable)
51 Если (BuiltData->VelocityVariableOffset == INDEX_NONE && BuiltData->PreviousVelocityVariableOffset == INDEX_NONE)
53   Завершает вызов без значения
56 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375902"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.cpp, строка 59 · function

```
void UNiagaraStatelessModule_CalculateAccurateVelocity::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 59–64

```
61 Объявляет — using namespace NSMCalculateAccurateVelocityPrivate;
63 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
```

<a id="sym-375903"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.cpp, строка 67 · function

```
const TCHAR * UNiagaraStatelessModule_CalculateAccurateVelocity::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.ush")
```

<a id="sym-375904"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.cpp, строка 72 · function

```
void UNiagaraStatelessModule_CalculateAccurateVelocity::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 72–77

```
74 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
75 Вызывает OutVariables.AddUnique(StatelessGlobals.VelocityVariable)
76 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousVelocityVariable)
```

<a id="sym-375905"></a>

## NSMCameraOffsetPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.cpp, строка 23 · function

```
void NSMCameraOffsetPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 23–42

```
25 Объявляет — using namespace NiagaraStateless;
27 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
28 Объявляет — const FParameters* Parameters = ParticleSimulationContext.ReadParameterNestedStruct<FParameters>();
29 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
30 Объявляет — const float* PreviousNormalizedAgeData = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
32 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
34   Объявляет — float CameraOffsets[2];
35   Вызывает ParticleSimulationContext.SampleDistributionValues(Parameters->CameraOffset_Distribution, i, 0, NormalizedAgeData[i], PreviousNormalizedAgeData[i], CameraOffsets[0], CameraOffsets[1])
36   Обновляет CameraOffsets[0] операцией *= с Parameters->CameraOffset_Scale
37   Обновляет CameraOffsets[1] операцией *= с Parameters->CameraOffset_Scale
39   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->CameraVariableOffset, i, CameraOffsets[0])
40   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousCameraVariableOffset, i, CameraOffsets[1])
```

<a id="sym-375906"></a>

## UNiagaraStatelessModule_CameraOffset::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.cpp, строка 45 · function

```
void UNiagaraStatelessModule_CameraOffset::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 45–62

```
47 Объявляет — using namespace NSMCameraOffsetPrivate;
49 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
51 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
52 Записывает в BuiltData->CameraVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.CameraOffsetVariable)
53 Записывает в BuiltData->PreviousCameraVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousCameraOffsetVariable)
55 Объявляет — const bool bAttributesUsed = (BuiltData->CameraVariableOffset != INDEX_NONE || BuiltData->PreviousCameraVariableOffset != INDEX_NONE);
56 Если (IsModuleEnabled() && bAttributesUsed)
58   Записывает в BuiltData->DistributionParameters значение BuildContext.AddDistribution(CameraOffsetDistribution)
60   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375907"></a>

## UNiagaraStatelessModule_CameraOffset::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.cpp, строка 64 · function

```
void UNiagaraStatelessModule_CameraOffset::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 64–69

```
66 Объявляет — using namespace NSMCameraOffsetPrivate;
68 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375908"></a>

## UNiagaraStatelessModule_CameraOffset::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.cpp, строка 71 · function

```
void UNiagaraStatelessModule_CameraOffset::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 71–90

```
73 Объявляет — using namespace NSMCameraOffsetPrivate;
75 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
77 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
78 Записывает в Parameters->CameraOffset_Distribution значение ModuleBuiltData->DistributionParameters
79 Записывает в Parameters->CameraOffset_Scale значение 1.0f
80 Если (const FNiagaraStatelessSystemScaleBuildData* SystemScaleBuildData = SetShaderParameterContext.ReadSharedBuiltData<FNiagaraStatelessSystemScaleBuildData>())
82   Если (SystemScaleBuildData->bScaleCameraOffset)
84     Объявляет — const FNiagaraStatelessSpaceTransforms& SpaceTransforms = SetShaderParameterContext.GetSpaceTransforms();
85     Объявляет — const FVector3f ComponentScale = SpaceTransforms.GetLocalToWorld().GetScale3D();
87     Записывает в Parameters->CameraOffset_Scale значение FMath::Lerp(1.0f, ComponentScale.GetMax(), SystemScaleBuildData->ScaleCameraOffsetAmount)
```

<a id="sym-375909"></a>

## UNiagaraStatelessModule_CameraOffset::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.cpp, строка 93 · function

```
const TCHAR * UNiagaraStatelessModule_CameraOffset::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.ush")
```

<a id="sym-375910"></a>

## UNiagaraStatelessModule_CameraOffset::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.cpp, строка 98 · function

```
void UNiagaraStatelessModule_CameraOffset::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 98–103

```
100 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
101 Вызывает OutVariables.AddUnique(StatelessGlobals.CameraOffsetVariable)
102 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousCameraOffsetVariable)
```

<a id="sym-375911"></a>

## UNiagaraStatelessModule_CurlNoiseForce::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_CurlNoiseForce.cpp, строка 7 · function

```
void UNiagaraStatelessModule_CurlNoiseForce::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 7–19

```
9 Если (!IsModuleEnabled())
11   Завершает вызов без значения
14 Объявляет — NiagaraStateless::FPhysicsBuildData& PhysicsBuildData = BuildContext.GetTransientBuildData<NiagaraStateless::FPhysicsBuildData>();
15 Записывает в PhysicsBuildData.bNoiseEnabled значение true
16 Записывает в PhysicsBuildData.NoiseStrength значение NoiseStrength
17 Записывает в PhysicsBuildData.NoiseFrequency значение NoiseFrequency
18 Записывает в PhysicsBuildData.NoiseFieldOffset значение bBiasNoiseFieldEnabled ? BiasNoiseField.CalculateRange() : FNiagaraStatelessRangeVector3(FVector3f::ZeroVector)
```

<a id="sym-375912"></a>

## NSMDecalAttributesPrivate::GetAttributeVariable

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.cpp, строка 26 · function

```
const FNiagaraVariableBase * NSMDecalAttributesPrivate::GetAttributeVariable(EModuleAttribute Attribute,const UNiagaraStatelessModule_DecalAttributes * Module,UNiagaraStatelessModule::EVariableFilter Filter)
```

AST · строки 26–40

```
28 Объявляет — static const FNiagaraVariableBase DecalOrientationVariable = NiagaraStatelessCommon::ConvertParticleVariableToStateless(UNiagaraDecalRendererProperties::GetDecalOrientationVariable());
29 Объявляет — static const FNiagaraVariableBase DecalSizeVariable = NiagaraStatelessCommon::ConvertParticleVariableToStateless(UNiagaraDecalRendererProperties::GetDecalSizeVariable());
30 Объявляет — static const FNiagaraVariableBase DecalFadeVariable = NiagaraStatelessCommon::ConvertParticleVariableToStateless(UNiagaraDecalRendererProperties::GetDecalFadeVariable());
32 Объявляет — const bool bIgnoreFilter = Filter == UNiagaraStatelessModule::EVariableFilter::None;
33 Выбор ветви — switch (Attribute)
35   Ветка EModuleAttribute::Orientation
35     Возвращает bIgnoreFilter || Module->bApplyOrientation ? &DecalOrientationVariable : nullptr
36   Ветка EModuleAttribute::Size
36     Возвращает bIgnoreFilter || Module->bApplySize ? &DecalSizeVariable : nullptr
37   Ветка EModuleAttribute::Fade
37     Возвращает bIgnoreFilter || Module->bApplyFade ? &DecalFadeVariable : nullptr
39 Возвращает nullptr
```

<a id="sym-375913"></a>

## NSMDecalAttributesPrivate::FModuleBuiltData::FModuleBuiltData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.cpp, строка 44 · function

```
NSMDecalAttributesPrivate::FModuleBuiltData::FModuleBuiltData()
```

AST · строки 44–51

```
46 Цикл — for (int i = 0; i < int(EModuleAttribute::Num); ++i)
48   Записывает в AttributeDistributionParameters[i] значение FUintVector3::ZeroValue
49   Записывает в AttributeOffset[i] значение INDEX_NONE
```

<a id="sym-375914"></a>

## NSMDecalAttributesPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.cpp, строка 58 · function

```
void NSMDecalAttributesPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 58–99

```
60 Объявляет — using namespace NiagaraStateless;
62 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
64 Объявляет — FVector3f SizeScale = FVector3f::OneVector;
65 Если (ModuleBuiltData->AttributeOffset[int(EModuleAttribute::Size)] != INDEX_NONE)
67   Объявляет — const FNiagaraStatelessSystemScaleBuildData* SystemScaleBuildData = ParticleSimulationContext.ReadSharedBuiltData<FNiagaraStatelessSystemScaleBuildData>();
68   Если (SystemScaleBuildData && SystemScaleBuildData->bScaleInitialDecalSize)
70     Объявляет — const FVector3f LocalToWorldScale = ParticleSimulationContext.GetLocalToWorldScale();
71     Записывает в SizeScale значение FMath::Lerp(FVector3f::OneVector, LocalToWorldScale, SystemScaleBuildData->ScaleInitialDecalSizeScaleAmount)
75 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
77 Объявляет — const FQuat4f OrientationRotation = ParticleSimulationContext.GetToSimulationRotation(ModuleBuiltData->OrientationCoordinateSpace);
79 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
81   Если (ModuleBuiltData->AttributeOffset[int(EModuleAttribute::Orientation)] != INDEX_NONE)
83     Объявляет — const FVector3f Rotation = ParticleSimulationContext.SampleDistributionValue<FVector3f>(ModuleBuiltData->AttributeDistributionParameters[int(EModuleAttribute::Orientation)], i, 0, NormalizedAgeData[i]);
84     Объявляет — const FQuat4f SourceValue = FRotator3f(Rotation.X, Rotation.Y, Rotation.Z).Quaternion();
85     Объявляет — const FQuat4f Value = OrientationRotation * SourceValue;
86     Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->AttributeOffset[int(EModuleAttribute::Orientation)], i, Value)
88   Если (ModuleBuiltData->AttributeOffset[int(EModuleAttribute::Size)] != INDEX_NONE)
90     Объявляет — const FVector3f Value = ParticleSimulationContext.SampleDistributionValue<FVector3f>(ModuleBuiltData->AttributeDistributionParameters[int(EModuleAttribute::Size)], i, 0, NormalizedAgeData[i]);
91     Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->AttributeOffset[int(EModuleAttribute::Size)], i, Value * SizeScale)
93   Если (ModuleBuiltData->AttributeOffset[int(EModuleAttribute::Fade)] != INDEX_NONE)
95     Объявляет — const float Value = ParticleSimulationContext.SampleDistributionValue<float>(ModuleBuiltData->AttributeDistributionParameters[int(EModuleAttribute::Fade)], i, 0, NormalizedAgeData[i]);
96     Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->AttributeOffset[int(EModuleAttribute::Fade)], i, Value)
```

<a id="sym-375915"></a>

## UNiagaraStatelessModule_DecalAttributes::GetFeatureMask

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.cpp, строка 102 · function

```
ENiagaraStatelessFeatureMask UNiagaraStatelessModule_DecalAttributes::GetFeatureMask() const
```

AST · строки 102–105

```
104 Возвращает ENiagaraStatelessFeatureMask::ExecuteCPU
```

<a id="sym-375916"></a>

## UNiagaraStatelessModule_DecalAttributes::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.cpp, строка 107 · function

```
void UNiagaraStatelessModule_DecalAttributes::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 107–151

```
109 Объявляет — using namespace NSMDecalAttributesPrivate;
111 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
112 Если (!IsModuleEnabled())
114   Завершает вызов без значения
119 Объявляет — bool bAnyValidAttributes = false;
120 Цикл — for (int i = 0; i < int(EModuleAttribute::Num); ++i)
122   Если (const FNiagaraVariableBase* Variable = GetAttributeVariable(EModuleAttribute(i), this, EVariableFilter::Used))
124     Записывает в BuiltData->AttributeOffset[i] значение BuildContext.FindParticleVariableIndex(*Variable)
125     Обновляет bAnyValidAttributes операцией |= с BuiltData->AttributeOffset[i] != INDEX_NONE
129 Если ( !bAnyValidAttributes )
131   Завершает вызов без значения
136 Если (bApplyOrientation)
138   Записывает в BuiltData->OrientationCoordinateSpace значение OrientationCoordinateSpace
139   Записывает в BuiltData->AttributeDistributionParameters[int(EModuleAttribute::Orientation)] значение BuildContext.AddDistribution(Orientation)
141 Если (bApplySize)
143   Записывает в BuiltData->AttributeDistributionParameters[int(EModuleAttribute::Size)] значение BuildContext.AddDistribution(Size)
145 Если (bApplyFade)
147   Записывает в BuiltData->AttributeDistributionParameters[int(EModuleAttribute::Fade)] значение BuildContext.AddDistribution(Fade)
150 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375917"></a>

## UNiagaraStatelessModule_DecalAttributes::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.cpp, строка 153 · function

```
void UNiagaraStatelessModule_DecalAttributes::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 153–158

```
155 Объявляет — using namespace NSMDecalAttributesPrivate;
157 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
```

<a id="sym-375918"></a>

## UNiagaraStatelessModule_DecalAttributes::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.cpp, строка 161 · function

```
void UNiagaraStatelessModule_DecalAttributes::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 161–172

```
163 Объявляет — using namespace NSMDecalAttributesPrivate;
165 Цикл — for (int i = 0; i < int(EModuleAttribute::Num); ++i)
167   Если (const FNiagaraVariableBase* Variable = GetAttributeVariable(EModuleAttribute(i), this, Filter))
169     Вызывает OutVariables.AddUnique(*Variable)
```

<a id="sym-375919"></a>

## UNiagaraStatelessModule_Drag::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_Drag.cpp, строка 8 · function

```
void UNiagaraStatelessModule_Drag::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 8–17

```
10 Если (!IsModuleEnabled())
12   Завершает вызов без значения
15 Объявляет — NiagaraStateless::FPhysicsBuildData& PhysicsBuildData = BuildContext.GetTransientBuildData<NiagaraStateless::FPhysicsBuildData>();
16 Записывает в PhysicsBuildData.DragRange значение DragDistribution.CalculateRange(DefaultDrag)
```

<a id="sym-375920"></a>

## NSMDynamicMaterialParametersPrivate::FModuleBuiltData::FModuleBuiltData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 20 · function

```
NSMDynamicMaterialParametersPrivate::FModuleBuiltData::FModuleBuiltData()
```

AST · строки 20–31

```
22 Перебор — for (FUintVector3& v : ParameterDistributions)
24   Записывает в v значение FUintVector3::ZeroValue
27 Перебор — for (int32& ParameterVariableOffset : ParameterVariableOffsets)
29   Записывает в ParameterVariableOffset значение INDEX_NONE
```

<a id="sym-375921"></a>

## NSMDynamicMaterialParametersPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 38 · function

```
void NSMDynamicMaterialParametersPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 38–71

```
40 Объявляет — using namespace NiagaraStateless;
42 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
43 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
45 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
47   Цикл — for (int32 iParameter = 0; iParameter < NumParameters; ++iParameter)
49     Объявляет — const uint32 ChannelMask = (ModuleBuiltData->ChannelMask >> (iParameter * NumChannelPerParameter)) & 0xf;
50     Если (ChannelMask == 0)
52       Переходит к следующей итерации — continue;
55     Объявляет — const int32 FirstChannel = iParameter * NumChannelPerParameter;
56     Объявляет — const float NormalizedAge = NormalizedAgeData[i];
58     Объявляет — FVector4f DynamicParameter;
59     Цикл — for (int32 iChannel = 0; iChannel < NumChannelPerParameter; ++iChannel)
61       Записывает в DynamicParameter[iChannel] значение 0.0f
62       Если ((ChannelMask & (1 << iChannel)) != 0 )
64         Записывает в DynamicParameter[iChannel] значение ParticleSimulationContext.SampleDistributionValue<float>(ModuleBuiltData->ParameterDistributions[FirstChannel + iChannel], i, FirstChannel + iChannel, NormalizedAge)
68     Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->ParameterVariableOffsets[iParameter], i, DynamicParameter)
```

<a id="sym-375922"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterSet

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 75 · function

```
const FNiagaraStatelessDynamicParameterSet & UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterSet(int32 ParameterIndex) const
```

Границы Ctags · строки 75–85

```
77 Выбор ветви — switch (ParameterIndex)
79   Ветка 0
79     Возвращает Parameter0
80   Ветка 1
80     Возвращает Parameter1
81   Ветка 2
81     Возвращает Parameter2
82   Ветка 3
82     Возвращает Parameter3
83   Ветка default
83     Вызывает checkNoEntry()
83     Возвращает Parameter0
```

<a id="sym-375923"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelMask

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 87 · function

```
uint32 UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelMask(int32 ParameterIndex) const
```

AST · строки 87–102

```
89 Объявляет — uint32 Mask = 0;
90 Если ((ParameterIndex == 0 && bParameter0Enabled) || (ParameterIndex == 1 && bParameter1Enabled) || (ParameterIndex == 2 && bParameter2Enabled) || (ParameterIndex == 3 && bParameter3Enabled))
95   Объявляет — const FNiagaraStatelessDynamicParameterSet& ParameterSet = GetParameterSet(ParameterIndex);
96   Обновляет Mask операцией |= с ParameterSet.bXChannelEnabled ? 1 << 0 : 0
97   Обновляет Mask операцией |= с ParameterSet.bYChannelEnabled ? 1 << 1 : 0
98   Обновляет Mask операцией |= с ParameterSet.bZChannelEnabled ? 1 << 2 : 0
99   Обновляет Mask операцией |= с ParameterSet.bWChannelEnabled ? 1 << 3 : 0
101 Возвращает Mask
```

<a id="sym-375924"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 104 · function

```
const FNiagaraDistributionFloat & UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelDistribution(int32 ParameterIndex,int32 ChannelIndex) const
```

Границы Ctags · строки 104–115

```
106 Объявляет — const FNiagaraStatelessDynamicParameterSet& ParameterSet = GetParameterSet(ParameterIndex);
107 Выбор ветви — switch (ChannelIndex)
109   Ветка 0
109     Возвращает ParameterSet.XChannelDistribution
110   Ветка 1
110     Возвращает ParameterSet.YChannelDistribution
111   Ветка 2
111     Возвращает ParameterSet.ZChannelDistribution
112   Ветка 3
112     Возвращает ParameterSet.WChannelDistribution
113   Ветка default
113     Вызывает checkNoEntry()
113     Возвращает ParameterSet.XChannelDistribution
```

<a id="sym-375925"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterVariable

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 117 · function

```
const FNiagaraVariableBase & UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterVariable(int32 ParameterIndex) const
```

Границы Ctags · строки 117–128

```
119 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
120 Выбор ветви — switch (ParameterIndex)
122   Ветка default
122     Вызывает checkNoEntry()
122     Возвращает StatelessGlobals.DynamicMaterialParameters0Variable
123   Ветка 0
123     Возвращает StatelessGlobals.DynamicMaterialParameters0Variable
124   Ветка 1
124     Возвращает StatelessGlobals.DynamicMaterialParameters1Variable
125   Ветка 2
125     Возвращает StatelessGlobals.DynamicMaterialParameters2Variable
126   Ветка 3
126     Возвращает StatelessGlobals.DynamicMaterialParameters3Variable
```

<a id="sym-375926"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetRendererChannelMask

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 131 · function

```
int32 UNiagaraStatelessModule_DynamicMaterialParameters::GetRendererChannelMask() const
```

AST · строки 131–144

```
133 Объявляет — using namespace NSMDynamicMaterialParametersPrivate;
135 Объявляет — uint32 ChannelMask = 0;
136 Если (IsModuleEnabled())
138   Цикл — for (int32 iParameter = 0; iParameter < NumParameters; ++iParameter)
140     Обновляет ChannelMask операцией |= с GetParameterChannelMask(iParameter) << (iParameter * NumChannelPerParameter)
143 Возвращает ChannelMask
```

<a id="sym-375927"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 146 · function

```
void UNiagaraStatelessModule_DynamicMaterialParameters::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 146–188

```
148 Объявляет — using namespace NSMDynamicMaterialParametersPrivate;
150 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
152 Если (IsModuleEnabled())
154   Цикл — for (int32 iParameter=0; iParameter < NumParameters; ++iParameter)
156     Объявляет — const uint32 ParameterChannelMask = GetParameterChannelMask(iParameter);
157     Если (ParameterChannelMask == 0)
159       Переходит к следующей итерации — continue;
162     Записывает в BuiltData->ParameterVariableOffsets[iParameter] значение BuildContext.FindParticleVariableIndex(GetParameterVariable(iParameter))
163     Если (BuiltData->ParameterVariableOffsets[iParameter] == INDEX_NONE)
165       Переходит к следующей итерации — continue;
168     Обновляет BuiltData->ChannelMask операцией |= с ParameterChannelMask << (iParameter * NumChannelPerParameter)
169     Цикл — for (int32 iChannel = 0; iChannel < NumChannelPerParameter; ++iChannel)
171       Объявляет — FUintVector3& BuiltDistribution = BuiltData->ParameterDistributions[(iParameter * NumChannelPerParameter) + iChannel];
172       Если ((ParameterChannelMask & (1 << iChannel)) != 0)
174         Записывает в BuiltDistribution значение BuildContext.AddDistribution(GetParameterChannelDistribution(iParameter, iChannel))
176       Иначе
178         Записывает в BuiltDistribution значение BuildContext.AddDistribution(FNiagaraDistributionFloat(0.0f))
183   Если (BuiltData->ChannelMask != 0)
185     Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375928"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 190 · function

```
void UNiagaraStatelessModule_DynamicMaterialParameters::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 190–195

```
192 Объявляет — using namespace NSMDynamicMaterialParametersPrivate;
194 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375929"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 197 · function

```
void UNiagaraStatelessModule_DynamicMaterialParameters::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 197–221

```
199 Объявляет — using namespace NSMDynamicMaterialParametersPrivate;
201 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
203 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
204 Записывает в Parameters->DynamicMaterialParameters_ChannelMask значение ModuleBuiltData->ChannelMask
205 Записывает в Parameters->DynamicMaterialParameters_Parameter0X значение ModuleBuiltData->ParameterDistributions[0]
206 Записывает в Parameters->DynamicMaterialParameters_Parameter0Y значение ModuleBuiltData->ParameterDistributions[1]
207 Записывает в Parameters->DynamicMaterialParameters_Parameter0Z значение ModuleBuiltData->ParameterDistributions[2]
208 Записывает в Parameters->DynamicMaterialParameters_Parameter0W значение ModuleBuiltData->ParameterDistributions[3]
209 Записывает в Parameters->DynamicMaterialParameters_Parameter1X значение ModuleBuiltData->ParameterDistributions[4]
210 Записывает в Parameters->DynamicMaterialParameters_Parameter1Y значение ModuleBuiltData->ParameterDistributions[5]
211 Записывает в Parameters->DynamicMaterialParameters_Parameter1Z значение ModuleBuiltData->ParameterDistributions[6]
212 Записывает в Parameters->DynamicMaterialParameters_Parameter1W значение ModuleBuiltData->ParameterDistributions[7]
213 Записывает в Parameters->DynamicMaterialParameters_Parameter2X значение ModuleBuiltData->ParameterDistributions[8]
214 Записывает в Parameters->DynamicMaterialParameters_Parameter2Y значение ModuleBuiltData->ParameterDistributions[9]
215 Записывает в Parameters->DynamicMaterialParameters_Parameter2Z значение ModuleBuiltData->ParameterDistributions[10]
216 Записывает в Parameters->DynamicMaterialParameters_Parameter2W значение ModuleBuiltData->ParameterDistributions[11]
217 Записывает в Parameters->DynamicMaterialParameters_Parameter3X значение ModuleBuiltData->ParameterDistributions[12]
218 Записывает в Parameters->DynamicMaterialParameters_Parameter3Y значение ModuleBuiltData->ParameterDistributions[13]
219 Записывает в Parameters->DynamicMaterialParameters_Parameter3Z значение ModuleBuiltData->ParameterDistributions[14]
220 Записывает в Parameters->DynamicMaterialParameters_Parameter3W значение ModuleBuiltData->ParameterDistributions[15]
```

<a id="sym-375930"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 224 · function

```
const TCHAR * UNiagaraStatelessModule_DynamicMaterialParameters::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.ush")
```

<a id="sym-375931"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.cpp, строка 229 · function

```
void UNiagaraStatelessModule_DynamicMaterialParameters::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 229–242

```
231 Объявляет — using namespace NSMDynamicMaterialParametersPrivate;
233 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
235 Цикл — for (int32 i = 0; i < NumParameters; ++i)
237   Если (GetParameterChannelMask(i) != 0 || Filter == EVariableFilter::None)
239     Вызывает OutVariables.AddUnique(GetParameterVariable(i))
```

<a id="sym-375932"></a>

## UNiagaraStatelessModule_GravityForce::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_GravityForce.cpp, строка 10 · function

```
void UNiagaraStatelessModule_GravityForce::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 10–21

```
12 Если (!IsModuleEnabled())
14   Завершает вызов без значения
16 Объявляет — const FNiagaraStatelessRangeVector3 GravityRange = GravityDistribution.CalculateRange(GetDefaultValue());
18 Объявляет — NiagaraStateless::FPhysicsBuildData& PhysicsBuildData = BuildContext.GetTransientBuildData<NiagaraStateless::FPhysicsBuildData>();
19 Записывает в PhysicsBuildData.GravityRange.Min значение GravityRange.Min
20 Записывает в PhysicsBuildData.GravityRange.Max значение GravityRange.Max
```

<a id="sym-375933"></a>

## NSMInitialMeshOrientationPrivate::ResolveRotationScaleBias

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 22 · function

```
void NSMInitialMeshOrientationPrivate::ResolveRotationScaleBias(const TExecContext & ExecContext,const FModuleBuiltData * ModuleBuiltData,FVector3f & RotationScale,FVector3f & RotationBias)
```

AST · строки 22–47

```
24 Записывает в RotationScale значение FVector3f::ZeroVector
25 Записывает в RotationBias значение FVector3f::ZeroVector
26 Вызывает ExecContext.ConvertRangeToScaleBias(ModuleBuiltData->RotationRange, RotationScale, RotationBias)
28 Если (ModuleBuiltData->Mode == ENSMInitialMeshOrientationMode::OrientToAxis)
30   Объявляет — FVector3f FromVector = FVector3f::XAxisVector;
31   Объявляет — FVector3f ToVector = FVector3f::XAxisVector;
32   Объявляет — FVector3f DummyVector;
33   Вызывает ExecContext.ConvertRangeToScaleBias(ModuleBuiltData->MeshAxisToOrient, DummyVector, FromVector)
34   Вызывает ExecContext.ConvertRangeToScaleBias(ModuleBuiltData->OrientationVector, DummyVector, ToVector)
36   Записывает в FromVector значение FromVector.GetSafeNormal(UE_KINDA_SMALL_NUMBER, FVector3f::XAxisVector)
37   Записывает в ToVector значение ToVector.GetSafeNormal(UE_KINDA_SMALL_NUMBER, FVector3f::XAxisVector)
39   Объявляет — const FQuat4f QuatBetween = FQuat4f::FindBetweenVectors(FromVector, ToVector);
40   Объявляет — const FRotator3f Rotator = QuatBetween.Rotator();
41   Обновляет RotationBias.X операцией += с Rotator.Roll
42   Обновляет RotationBias.Y операцией += с Rotator.Pitch
43   Обновляет RotationBias.Z операцией += с Rotator.Yaw
45 Обновляет RotationScale операцией /= с 360.0f
46 Обновляет RotationBias операцией /= с 360.0f
```

<a id="sym-375934"></a>

## NSMInitialMeshOrientationPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 49 · function

```
void NSMInitialMeshOrientationPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 49–67

```
51 Объявляет — using namespace NiagaraStateless;
53 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
55 Объявляет — FVector3f RotationScale;
56 Объявляет — FVector3f RotationBias;
57 Вызывает ResolveRotationScaleBias(ParticleSimulationContext, ModuleBuiltData, RotationScale, RotationBias)
59 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
61   Объявляет — const FVector3f Rotation = ParticleSimulationContext.RandomScaleBiasFloat(i, 0, RotationScale, RotationBias);
62   Объявляет — const FQuat4f Quat = ParticleSimulationContext.RotatorToQuat(Rotation);
64   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->MeshOrientationVariableOffset, i, Quat)
65   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousMeshOrientationVariableOffset, i, Quat)
```

<a id="sym-375935"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 70 · function

```
void UNiagaraStatelessModule_InitialMeshOrientation::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 70–108

```
72 Объявляет — using namespace NSMInitialMeshOrientationPrivate;
74 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
76 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
77 Записывает в BuiltData->MeshOrientationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.MeshOrientationVariable)
78 Записывает в BuiltData->PreviousMeshOrientationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousMeshOrientationVariable)
80 Если (IsModuleEnabled())
82   Записывает в BuiltData->Mode значение MeshOrientationMode
83   Выбор ветви — switch (MeshOrientationMode)
85     Ветка ENSMInitialMeshOrientationMode::None
86       Записывает в BuiltData->RotationRange значение BuildContext.ConvertDistributionToRange(Rotation, FVector3f::ZeroVector)
87       Выходит из ближайшего цикла или switch — break;
89     Ветка ENSMInitialMeshOrientationMode::Random
90       Записывает в BuiltData->RotationRange.Min значение FVector3f::ZeroVector
91       Записывает в BuiltData->RotationRange.Max значение FVector3f(360.f, 360.0f, 360.0f)
92       Выходит из ближайшего цикла или switch — break;
94     Ветка ENSMInitialMeshOrientationMode::OrientToAxis
96       Записывает в BuiltData->RotationRange значение BuildContext.ConvertDistributionToRange(Rotation, FVector3f::ZeroVector)
97       Записывает в BuiltData->OrientationVector значение BuildContext.ConvertDistributionToRange(OrientationVector, FVector3f::ZeroVector)
98       Записывает в BuiltData->MeshAxisToOrient значение BuildContext.ConvertDistributionToRange(MeshAxisToOrient, FVector3f::ZeroVector)
99       Выходит из ближайшего цикла или switch — break;
104 Если (BuiltData->MeshOrientationVariableOffset != INDEX_NONE || BuiltData->PreviousMeshOrientationVariableOffset != INDEX_NONE)
106   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375936"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 110 · function

```
void UNiagaraStatelessModule_InitialMeshOrientation::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 110–113

```
112 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375937"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 115 · function

```
void UNiagaraStatelessModule_InitialMeshOrientation::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 115–123

```
117 Объявляет — using namespace NSMInitialMeshOrientationPrivate;
118 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
120 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
122 Вызывает ResolveRotationScaleBias(SetShaderParameterContext, ModuleBuiltData, Parameters->InitialMeshOrientation_RotationScale, Parameters->InitialMeshOrientation_RotationBias)
```

<a id="sym-375938"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 126 · function

```
const TCHAR * UNiagaraStatelessModule_InitialMeshOrientation::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.ush")
```

<a id="sym-375939"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 131 · function

```
void UNiagaraStatelessModule_InitialMeshOrientation::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 131–136

```
133 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
134 Вызывает OutVariables.AddUnique(StatelessGlobals.MeshOrientationVariable)
135 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousMeshOrientationVariable)
```

<a id="sym-375940"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.cpp, строка 138 · function

```
void UNiagaraStatelessModule_InitialMeshOrientation::PostLoad()
```

AST · строки 138–148

```
140 Вызывает Super::PostLoad()
142 Объявляет — const int32 NiagaraVersion = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
144 Если (NiagaraVersion < FNiagaraCustomVersion::StatelessInitialMeshOrientationV1)
146   Обновляет Rotation.Max операцией += с RandomRotationRange_DEPRECATED
```

<a id="sym-375941"></a>

## NSMInitializeParticlePrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.cpp, строка 48 · function

```
void NSMInitializeParticlePrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 48–82

```
50 Объявляет — using namespace NiagaraStateless;
52 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
53 Объявляет — const FParameters* ShaderParameters = ParticleSimulationContext.ReadParameterNestedStruct<FParameters>();
55 Объявляет — const bool bUniformSpriteSize = (ModuleBuiltData->ModuleFlags & EInitializeParticleModuleFlag_UniformSpriteSize) != 0;
56 Объявляет — const bool bUniformMeshScale = (ModuleBuiltData->ModuleFlags & EInitializeParticleModuleFlag_UniformMeshScale) != 0;
58 Объявляет — const int32* ParticleUniqueIDs = ParticleSimulationContext.GetParticleUniqueID();
60 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
62   Объявляет — const FVector3f Position = ParticleSimulationContext.SampleDistributionValue<FVector3f>(ModuleBuiltData->InitialPosition, i, 0, float(ParticleUniqueIDs[i]));
63   Объявляет — const FLinearColor Color = ParticleSimulationContext.SampleDistributionValue<FLinearColor>(ModuleBuiltData->InitialColor, i, 1, float(ParticleUniqueIDs[i]));
64   Объявляет — const float RibbonWidth = ParticleSimulationContext.RandomScaleBiasFloat(i, 2, ShaderParameters->InitializeParticle_RibbonWidthScale, ShaderParameters->InitializeParticle_RibbonWidthBias);
65   Объявляет — const FVector2f SpriteSize = ParticleSimulationContext.RandomScaleBiasFloat(i, 3, ShaderParameters->InitializeParticle_SpriteSizeScale, ShaderParameters->InitializeParticle_SpriteSizeBias, bUniformSpriteSize);
66   Объявляет — const float SpriteRot = ParticleSimulationContext.RandomScaleBiasFloat(i, 4, ShaderParameters->InitializeParticle_SpriteRotationScale, ShaderParameters->InitializeParticle_SpriteRotationBias);
67   Объявляет — const FVector3f Scale = ParticleSimulationContext.RandomScaleBiasFloat(i, 5, ShaderParameters->InitializeParticle_MeshScaleScale, ShaderParameters->InitializeParticle_MeshScaleBias, bUniformMeshScale);
69   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PositionVariableOffset, i, Position)
70   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->ColorVariableOffset, i, Color)
71   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->RibbonWidthVariableOffset, i, RibbonWidth)
72   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SpriteSizeVariableOffset, i, SpriteSize)
73   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SpriteRotationVariableOffset, i, SpriteRot)
74   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->ScaleVariableOffset, i, Scale)
76   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, Position)
77   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousRibbonWidthVariableOffset, i, RibbonWidth)
78   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousSpriteSizeVariableOffset, i, SpriteSize)
79   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousSpriteRotationVariableOffset, i, SpriteRot)
80   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousScaleVariableOffset, i, Scale)
```

<a id="sym-375942"></a>

## UNiagaraStatelessModule_InitializeParticle::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.cpp, строка 85 · function

```
void UNiagaraStatelessModule_InitializeParticle::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 85–119

```
87 Объявляет — using namespace NSMInitializeParticlePrivate;
89 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
91 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
92 Записывает в BuiltData->ModuleFlags значение SpriteSizeDistribution.IsUniform() ? EInitializeParticleModuleFlag_UniformSpriteSize : 0
93 Обновляет BuiltData->ModuleFlags операцией |= с MeshScaleDistribution.IsUniform() ? EInitializeParticleModuleFlag_UniformMeshScale : 0
95 Записывает в BuiltData->LifetimeRange значение LifetimeDistribution.CalculateRange(FNiagaraStatelessGlobals::GetDefaultLifetimeValue())
96 Записывает в BuiltData->InitialPosition значение BuildContext.AddDistribution(InitialPositionDistribution)
97 Записывает в BuiltData->InitialColor значение BuildContext.AddDistribution(ColorDistribution)
98 Записывает в BuiltData->MassRange значение BuildContext.ConvertDistributionToRange(MassDistribution, FNiagaraStatelessGlobals::GetDefaultMassValue())
99 Записывает в BuiltData->SpriteSizeRange значение BuildContext.ConvertDistributionToRange(SpriteSizeDistribution, FNiagaraStatelessGlobals::GetDefaultSpriteSizeValue())
100 Записывает в BuiltData->SpriteRotationRange значение BuildContext.ConvertDistributionToRange(SpriteRotationDistribution, FNiagaraStatelessGlobals::GetDefaultSpriteRotationValue())
101 Записывает в BuiltData->MeshScaleRange значение BuildContext.ConvertDistributionToRange(MeshScaleDistribution, FNiagaraStatelessGlobals::GetDefaultScaleValue())
102 Записывает в BuiltData->RibbonWidthRange значение BuildContext.ConvertDistributionToRange(RibbonWidthDistribution, FNiagaraStatelessGlobals::GetDefaultRibbonWidthValue())
104 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
105 Записывает в BuiltData->PositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PositionVariable)
106 Записывает в BuiltData->ColorVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.ColorVariable)
107 Записывает в BuiltData->RibbonWidthVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.RibbonWidthVariable)
108 Записывает в BuiltData->SpriteSizeVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SpriteSizeVariable)
109 Записывает в BuiltData->SpriteRotationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SpriteRotationVariable)
110 Записывает в BuiltData->ScaleVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.ScaleVariable)
111 Записывает в BuiltData->PreviousPositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousPositionVariable)
112 Записывает в BuiltData->PreviousRibbonWidthVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousRibbonWidthVariable)
113 Записывает в BuiltData->PreviousSpriteSizeVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousSpriteSizeVariable)
114 Записывает в BuiltData->PreviousSpriteRotationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousSpriteRotationVariable)
115 Записывает в BuiltData->PreviousScaleVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousScaleVariable)
117 Объявляет — NiagaraStateless::FPhysicsBuildData& PhysicsBuildData = BuildContext.GetTransientBuildData<NiagaraStateless::FPhysicsBuildData>();
118 Записывает в PhysicsBuildData.MassRange значение MassDistribution.CalculateRange(FNiagaraStatelessGlobals::GetDefaultMassValue())
```

<a id="sym-375943"></a>

## UNiagaraStatelessModule_InitializeParticle::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.cpp, строка 121 · function

```
void UNiagaraStatelessModule_InitializeParticle::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 121–126

```
123 Объявляет — using namespace NSMInitializeParticlePrivate;
125 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375944"></a>

## UNiagaraStatelessModule_InitializeParticle::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.cpp, строка 128 · function

```
void UNiagaraStatelessModule_InitializeParticle::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 128–190

```
130 Объявляет — using namespace NSMInitializeParticlePrivate;
132 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
133 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
135 Записывает в Parameters->InitializeParticle_ModuleFlags значение ModuleBuiltData->ModuleFlags
136 Записывает в Parameters->InitializeParticle_InitialPosition значение ModuleBuiltData->InitialPosition
137 Записывает в Parameters->InitializeParticle_InitialColor значение ModuleBuiltData->InitialColor
138 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(ModuleBuiltData->SpriteSizeRange, Parameters->InitializeParticle_SpriteSizeScale, Parameters->InitializeParticle_SpriteSizeBias)
139 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(ModuleBuiltData->SpriteRotationRange, Parameters->InitializeParticle_SpriteRotationScale, Parameters->InitializeParticle_SpriteRotationBias)
140 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(ModuleBuiltData->MeshScaleRange, Parameters->InitializeParticle_MeshScaleScale, Parameters->InitializeParticle_MeshScaleBias)
141 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(ModuleBuiltData->RibbonWidthRange, Parameters->InitializeParticle_RibbonWidthScale, Parameters->InitializeParticle_RibbonWidthBias)
143 Если (const FNiagaraStatelessSystemScaleBuildData* SystemScaleBuildData = SetShaderParameterContext.ReadSharedBuiltData<FNiagaraStatelessSystemScaleBuildData>())
145   Если (SystemScaleBuildData->bScaleInitialSpriteSize)
147     Объявляет — const FVector3f TransformScale = SetShaderParameterContext.GetSpaceTransforms().GetLocalToWorld().GetScale3D();
148     Объявляет — float Scale = 0.0f;
149     Если (SystemScaleBuildData->bScaleInitialSpriteSizeBySingleAxis)
151       Записывает в Scale значение TransformScale.Component(int32(SystemScaleBuildData->ScaleInitialSpriteSizeAxis))
153     Иначе
155       Записывает в Scale значение TransformScale.GetMax()
157     Записывает в Scale значение FMath::Lerp(1.0f, Scale, SystemScaleBuildData->ScaleInitialSpriteSizeScaleAmount)
159     Обновляет Parameters->InitializeParticle_SpriteSizeScale операцией *= с Scale
160     Обновляет Parameters->InitializeParticle_SpriteSizeBias операцией *= с Scale
172   Если (SystemScaleBuildData->bScaleInitialRibbonWidth)
174     Объявляет — const FVector3f TransformScale = SetShaderParameterContext.GetSpaceTransforms().GetLocalToWorld().GetScale3D();
175     Объявляет — float Scale = 0.0f;
176     Если (SystemScaleBuildData->bScaleInitialRibbonWidthBySingleAxis)
178       Записывает в Scale значение TransformScale.Component(int32(SystemScaleBuildData->ScaleInitialRibbonWidthScalingAxis))
180     Иначе
182       Записывает в Scale значение TransformScale.GetMax()
184     Записывает в Scale значение FMath::Lerp(1.0f, Scale, SystemScaleBuildData->ScaleInitialRibbonWidthScaleAmount)
186     Обновляет Parameters->InitializeParticle_RibbonWidthScale операцией *= с Scale
187     Обновляет Parameters->InitializeParticle_RibbonWidthBias операцией *= с Scale
```

<a id="sym-375945"></a>

## UNiagaraStatelessModule_InitializeParticle::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.cpp, строка 193 · function

```
const TCHAR * UNiagaraStatelessModule_InitializeParticle::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.ush")
```

<a id="sym-375946"></a>

## UNiagaraStatelessModule_InitializeParticle::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.cpp, строка 198 · function

```
void UNiagaraStatelessModule_InitializeParticle::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 198–219

```
200 Объявляет — using namespace NSMInitializeParticlePrivate;
202 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
203 Вызывает OutVariables.AddUnique(StatelessGlobals.PositionVariable)
204 Вызывает OutVariables.AddUnique(StatelessGlobals.ColorVariable)
205 Вызывает OutVariables.AddUnique(StatelessGlobals.SpriteSizeVariable)
206 Вызывает OutVariables.AddUnique(StatelessGlobals.SpriteRotationVariable)
207 Вызывает OutVariables.AddUnique(StatelessGlobals.ScaleVariable)
209 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousPositionVariable)
210 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousSpriteSizeVariable)
211 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousSpriteRotationVariable)
212 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousScaleVariable)
214 Если (bWriteRibbonWidth || Filter == EVariableFilter::None)
216   Вызывает OutVariables.AddUnique(StatelessGlobals.RibbonWidthVariable)
217   Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousRibbonWidthVariable)
```

<a id="sym-375947"></a>

## NSMLightAttributesPrivate::GetAttributeVariable

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 27 · function

```
const FNiagaraVariableBase * NSMLightAttributesPrivate::GetAttributeVariable(EModuleAttribute Attribute,const UNiagaraStatelessModule_LightAttributes * Module,UNiagaraStatelessModule::EVariableFilter Filter)
```

AST · строки 27–45

```
29 Объявляет — static const FNiagaraVariableBase LightRadiusVariable = NiagaraStatelessCommon::ConvertParticleVariableToStateless(SYS_PARAM_PARTICLES_LIGHT_RADIUS);
30 Объявляет — static const FNiagaraVariableBase LightFalloffExponent = NiagaraStatelessCommon::ConvertParticleVariableToStateless(SYS_PARAM_PARTICLES_LIGHT_EXPONENT);
31 Объявляет — static const FNiagaraVariableBase LightDiffuseScale = NiagaraStatelessCommon::ConvertParticleVariableToStateless(SYS_PARAM_PARTICLES_LIGHT_DIFFUSE_SCALE);
32 Объявляет — static const FNiagaraVariableBase LightSpecularScale = NiagaraStatelessCommon::ConvertParticleVariableToStateless(SYS_PARAM_PARTICLES_LIGHT_SPECULAR_SCALE);
33 Объявляет — static const FNiagaraVariableBase LightVolumetricScattering = NiagaraStatelessCommon::ConvertParticleVariableToStateless(SYS_PARAM_PARTICLES_LIGHT_VOLUMETRIC_SCATTERING);
35 Объявляет — const bool bIgnoreFilter = Filter == UNiagaraStatelessModule::EVariableFilter::None;
36 Выбор ветви — switch (Attribute)
38   Ветка EModuleAttribute::Radius
38     Возвращает bIgnoreFilter || Module->bApplyRadius ? &LightRadiusVariable : nullptr
39   Ветка EModuleAttribute::Falloff
39     Возвращает bIgnoreFilter || Module->bApplyFalloffExponent ? &LightFalloffExponent : nullptr
40   Ветка EModuleAttribute::DiffuseScale
40     Возвращает bIgnoreFilter || Module->bApplyDiffuseScale ? &LightDiffuseScale : nullptr
41   Ветка EModuleAttribute::SpecularScale
41     Возвращает bIgnoreFilter || Module->bApplySpecularScale ? &LightSpecularScale : nullptr
42   Ветка EModuleAttribute::VolumetricScale
42     Возвращает bIgnoreFilter || Module->bApplyVolumetricScattering ? &LightVolumetricScattering : nullptr
44 Возвращает nullptr
```

<a id="sym-375948"></a>

## NSMLightAttributesPrivate::GetAttributeDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 47 · function

```
const FNiagaraDistributionFloat * NSMLightAttributesPrivate::GetAttributeDistribution(EModuleAttribute Attribute,const UNiagaraStatelessModule_LightAttributes * Module)
```

AST · строки 47–58

```
49 Выбор ветви — switch (Attribute)
51   Ветка EModuleAttribute::Radius
51     Возвращает Module->bApplyRadius ? &Module->Radius : nullptr
52   Ветка EModuleAttribute::Falloff
52     Возвращает Module->bApplyFalloffExponent ? &Module->FalloffExponent : nullptr
53   Ветка EModuleAttribute::DiffuseScale
53     Возвращает Module->bApplyDiffuseScale ? &Module->DiffuseScale : nullptr
54   Ветка EModuleAttribute::SpecularScale
54     Возвращает Module->bApplySpecularScale ? &Module->SpecularScale : nullptr
55   Ветка EModuleAttribute::VolumetricScale
55     Возвращает Module->bApplyVolumetricScattering ? &Module->VolumetricScattering : nullptr
57 Возвращает nullptr
```

<a id="sym-375949"></a>

## NSMLightAttributesPrivate::FModuleBuiltData::FModuleBuiltData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 62 · function

```
NSMLightAttributesPrivate::FModuleBuiltData::FModuleBuiltData()
```

AST · строки 62–69

```
64 Цикл — for (int i = 0; i < int(EModuleAttribute::Num); ++i)
66   Записывает в AttributeDistributionParameters[i] значение FUintVector3::ZeroValue
67   Записывает в AttributeOffset[i] значение INDEX_NONE
```

<a id="sym-375950"></a>

## NSMLightAttributesPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 75 · function

```
void NSMLightAttributesPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 75–105

```
77 Объявляет — using namespace NiagaraStateless;
79 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
80 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
82 Объявляет — float RadiusScale = 1.0f;
83 Если (const FNiagaraStatelessSystemScaleBuildData* SystemScaleBuildData = ParticleSimulationContext.ReadSharedBuiltData<FNiagaraStatelessSystemScaleBuildData>())
85   Если (SystemScaleBuildData->bScaleInitialLightRadius)
87     Объявляет — const FVector3f LocalToWorldScale3D = ParticleSimulationContext.GetLocalToWorldScale();
88     Объявляет — const float LocalToWorldScale = SystemScaleBuildData->bScaleInitialLightRadiusBySingleAxis ? LocalToWorldScale3D.Component(int32(SystemScaleBuildData->ScaleInitialLightRadiusScalingAxis)) : LocalToWorldScale3D.GetMax();
89     Записывает в RadiusScale значение FMath::Lerp(1.0f, LocalToWorldScale, SystemScaleBuildData->ScaleInitialLightRadiusScaleAmount)
93 Цикл — for (uint32 i=0; i < ParticleSimulationContext.GetNumInstances(); ++i)
95   Цикл — for ( int a=0; a < int(EModuleAttribute::Num); ++a )
97     Если (ModuleBuiltData->AttributeOffset[a] != INDEX_NONE)
99       Объявляет — const float Scale = a == int(EModuleAttribute::Radius) ? RadiusScale : 1.0f;
100       Объявляет — const float Value = ParticleSimulationContext.SampleDistributionValue<float>(ModuleBuiltData->AttributeDistributionParameters[a], i, 0, NormalizedAgeData[i]);
101       Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->AttributeOffset[a], i, Value * Scale)
```

<a id="sym-375951"></a>

## UNiagaraStatelessModule_LightAttributes::GetFeatureMask

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 108 · function

```
ENiagaraStatelessFeatureMask UNiagaraStatelessModule_LightAttributes::GetFeatureMask() const
```

AST · строки 108–111

```
110 Возвращает ENiagaraStatelessFeatureMask::ExecuteCPU
```

<a id="sym-375952"></a>

## UNiagaraStatelessModule_LightAttributes::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 113 · function

```
void UNiagaraStatelessModule_LightAttributes::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 113–152

```
115 Объявляет — using namespace NSMLightAttributesPrivate;
117 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
118 Если (!IsModuleEnabled())
120   Завершает вызов без значения
125 Объявляет — bool bAnyValidAttributes = false;
126 Цикл — for (int i = 0; i < int(EModuleAttribute::Num); ++i)
128   Если (const FNiagaraVariableBase* Variable = GetAttributeVariable(EModuleAttribute(i), this, EVariableFilter::Used))
130     Записывает в BuiltData->AttributeOffset[i] значение BuildContext.FindParticleVariableIndex(*Variable)
131     Обновляет bAnyValidAttributes операцией |= с BuiltData->AttributeOffset[i] != INDEX_NONE
135 Если ( !bAnyValidAttributes )
137   Завершает вызов без значения
142 Цикл — for (int i = 0; i < int(EModuleAttribute::Num); ++i)
144   Объявляет — const FNiagaraDistributionFloat* Distribution = BuiltData->AttributeOffset[i] != INDEX_NONE ? GetAttributeDistribution(EModuleAttribute(i), this) : nullptr;
145   Если (Distribution)
147     Записывает в BuiltData->AttributeDistributionParameters[i] значение BuildContext.AddDistribution(*Distribution)
151 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375953"></a>

## UNiagaraStatelessModule_LightAttributes::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 154 · function

```
void UNiagaraStatelessModule_LightAttributes::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 154–159

```
156 Объявляет — using namespace NSMLightAttributesPrivate;
158 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
```

<a id="sym-375954"></a>

## UNiagaraStatelessModule_LightAttributes::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_LightAttributes.cpp, строка 162 · function

```
void UNiagaraStatelessModule_LightAttributes::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 162–173

```
164 Объявляет — using namespace NSMLightAttributesPrivate;
166 Цикл — for (int i = 0; i < int(EModuleAttribute::Num); ++i)
168   Если (const FNiagaraVariableBase* Variable = GetAttributeVariable(EModuleAttribute(i), this, Filter))
170     Вызывает OutVariables.AddUnique(*Variable)
```

<a id="sym-375955"></a>

## NSMMeshIndexPrivate::FMeshIndexWeightedSampler::FMeshIndexWeightedSampler

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 14 · function

```
NSMMeshIndexPrivate::FMeshIndexWeightedSampler::FMeshIndexWeightedSampler(int32 IndexRange,TConstArrayView<float> IndexWeights)
```

AST · строки 14–30

```
16 Записывает в TotalWeight значение 0.0f
17 Вызывает PerIndexWeight.Reserve(IndexRange)
18 Цикл — for (int32 i = 0; i < IndexRange; ++i)
20   Если (IndexWeights.Num() > 0)
22     Вызывает PerIndexWeight.Add(IndexWeights.IsValidIndex(i) ? FMath::Max(IndexWeights[i], 0.0f) : 0.0f)
24   Иначе
26     Вызывает PerIndexWeight.Add(1.0f)
28   Обновляет TotalWeight операцией += с PerIndexWeight.Last()
```

<a id="sym-375956"></a>

## NSMMeshIndexPrivate::FMeshIndexWeightedSampler::GetWeights

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 32 · function

```
float NSMMeshIndexPrivate::FMeshIndexWeightedSampler::GetWeights(TArray<float> & OutWeights)
```

AST · строки 32–36

```
34 Записывает в OutWeights значение PerIndexWeight
35 Возвращает TotalWeight
```

<a id="sym-375957"></a>

## NSMMeshIndexPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 51 · function

```
void NSMMeshIndexPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 51–85

```
53 Объявляет — using namespace NiagaraStateless;
55 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
57 Объявляет — const bool bIsParameter = (ModuleBuiltData->Index & 0x80000000) != 0;
58 Объявляет — int32 MeshIndex = ModuleBuiltData->Index & ~0x80000000;
58 Операция — ;
59 Если (bIsParameter)
61   Записывает в MeshIndex значение ParticleSimulationContext.GetParameterBufferInt(MeshIndex, 0)
64 Если (ModuleBuiltData->TableNumElements > 0)
66   Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
68     Объявляет — const FVector2f Rand = ParticleSimulationContext.RandomFloat2(i, 0);
69     Записывает в MeshIndex значение FMath::RoundToInt(Rand.X * static_cast<float>(ModuleBuiltData->TableNumElements))
70     Объявляет — const float Probability = ParticleSimulationContext.GetStaticFloat<float>(ModuleBuiltData->TableOffset, (MeshIndex * 2) + 0);
71     Если (Rand.Y > Probability)
73       Записывает в MeshIndex значение ParticleSimulationContext.GetStaticFloat<float>(ModuleBuiltData->TableOffset, (MeshIndex * 2) + 1)
75     Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->MeshIndexOffset, i, MeshIndex)
78 Иначе
80   Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
82     Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->MeshIndexOffset, i, MeshIndex)
```

<a id="sym-375958"></a>

## UNiagaraStatelessModule_MeshIndex::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 88 · function

```
void UNiagaraStatelessModule_MeshIndex::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 88–136

```
90 Объявляет — using namespace NSMMeshIndexPrivate;
92 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
93 Если (!IsModuleEnabled())
95   Завершает вызов без значения
98 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
99 Записывает в BuiltData->MeshIndexOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.MeshIndexVariable)
100 Если (BuiltData->MeshIndexOffset == INDEX_NONE)
102   Завершает вызов без значения
105 Объявляет — const FNiagaraStatelessRangeInt MeshIndexRange = BuildContext.ConvertDistributionToRange(MeshIndex, 0);
106 Если (MeshIndexRange.ParameterOffset != INDEX_NONE)
108   Записывает в BuiltData->Index значение MeshIndexRange.ParameterOffset | 0x80000000
110 Иначе
112   Записывает в BuiltData->Index значение MeshIndexRange.Min
113   Если (MeshIndexRange.GetScale() > 0 && MeshIndexRange.GetScale() < 256)
115     Объявляет — FMeshIndexWeightedSampler Sampler(MeshIndexRange.GetScale() + 1, MeshIndexWeight);
116     Вызывает Sampler.Initialize()
118     Объявляет — const int32 NumTableEntries = Sampler.GetNumEntries();
119     Если (NumTableEntries > 1)
121       Записывает в BuiltData->TableNumElements значение NumTableEntries - 1
123       Объявляет — TArray<float, TInlineAllocator<16>> StaticData;
124       Вызывает StaticData.AddUninitialized(NumTableEntries * 2)
125       Цикл — for (int32 i = 0; i < NumTableEntries; ++i)
127         Записывает в StaticData[i * 2 + 0] значение Sampler.GetProb()[i]
128         Записывает в StaticData[i * 2 + 1] значение float(MeshIndexRange.Min + Sampler.GetAlias()[i])
130       Записывает в BuiltData->TableOffset значение BuildContext.AddStaticData(StaticData)
135 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375959"></a>

## UNiagaraStatelessModule_MeshIndex::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 138 · function

```
void UNiagaraStatelessModule_MeshIndex::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 138–141

```
140 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375960"></a>

## UNiagaraStatelessModule_MeshIndex::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 143 · function

```
void UNiagaraStatelessModule_MeshIndex::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 143–152

```
145 Объявляет — using namespace NSMMeshIndexPrivate;
147 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
148 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
149 Записывает в Parameters->MeshIndex_Index значение ModuleBuiltData->Index
150 Записывает в Parameters->MeshIndex_TableOffset значение ModuleBuiltData->TableOffset
151 Записывает в Parameters->MeshIndex_TableNumElements значение ModuleBuiltData->TableNumElements
```

<a id="sym-375961"></a>

## UNiagaraStatelessModule_MeshIndex::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 155 · function

```
const TCHAR * UNiagaraStatelessModule_MeshIndex::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.ush")
```

<a id="sym-375962"></a>

## UNiagaraStatelessModule_MeshIndex::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.cpp, строка 160 · function

```
void UNiagaraStatelessModule_MeshIndex::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 160–164

```
162 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
163 Вызывает OutVariables.AddUnique(StatelessGlobals.MeshIndexVariable)
```

<a id="sym-375963"></a>

## NSMMeshRotationRatePrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.cpp, строка 24 · function

```
void NSMMeshRotationRatePrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 24–50

```
26 Объявляет — using namespace NiagaraStateless;
28 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
29 Объявляет — const FParameters* ShaderParameters = ParticleSimulationContext.ReadParameterNestedStruct<FParameters>();
31 Объявляет — const float* LifetimeData = ParticleSimulationContext.GetParticleLifetime();
32 Объявляет — const float* AgeData = ParticleSimulationContext.GetParticleNormalizedAge();
33 Объявляет — const float* PreviousAgeData = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
35 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
37   Объявляет — const FVector3f RotationRate = ParticleSimulationContext.RandomScaleBiasFloat(i, 0, ShaderParameters->MeshRotationRate_Scale, ShaderParameters->MeshRotationRate_Bias);
38   Объявляет — const FVector3f MultiplyRate = ParticleSimulationContext.SampleCurve<FVector3f>(ShaderParameters->MeshRotationRate_RateScaleParameters, AgeData[i]);
39   Объявляет — const FVector3f PreviousMultiplyRate = ParticleSimulationContext.SampleCurve<FVector3f>(ShaderParameters->MeshRotationRate_RateScaleParameters, PreviousAgeData[i]);
41   Объявляет — FQuat4f MeshOrientation = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->MeshOrientationVariableOffset, i, FQuat4f::Identity);
42   Объявляет — FQuat4f PreviousMeshOrientation = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousMeshOrientationVariableOffset, i, FQuat4f::Identity);
44   Обновляет MeshOrientation операцией *= с ParticleSimulationContext.RotatorToQuat(LifetimeData[i] * RotationRate * MultiplyRate)
45   Обновляет PreviousMeshOrientation операцией *= с ParticleSimulationContext.RotatorToQuat(LifetimeData[i] * RotationRate * PreviousMultiplyRate)
47   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->MeshOrientationVariableOffset, i, MeshOrientation)
48   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousMeshOrientationVariableOffset, i, PreviousMeshOrientation)
```

<a id="sym-375964"></a>

## UNiagaraStatelessModule_MeshRotationRate::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.cpp, строка 53 · function

```
void UNiagaraStatelessModule_MeshRotationRate::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 53–84

```
55 Объявляет — using namespace NSMMeshRotationRatePrivate;
57 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
58 Если (!IsModuleEnabled())
60   Завершает вызов без значения
63 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
64 Записывает в BuiltData->MeshOrientationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.MeshOrientationVariable)
65 Записывает в BuiltData->PreviousMeshOrientationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousMeshOrientationVariable)
67 Если (BuiltData->MeshOrientationVariableOffset != INDEX_NONE || BuiltData->PreviousMeshOrientationVariableOffset != INDEX_NONE)
69   Записывает в BuiltData->ModuleEnabled значение true
70   Записывает в BuiltData->RotationRange значение BuildContext.ConvertDistributionToRange(RotationRateDistribution, FVector3f::ZeroVector)
71   Обновляет BuiltData->RotationRange.Min операцией *= с 1.0f / 360.0f
72   Обновляет BuiltData->RotationRange.Max операцией *= с 1.0f / 360.0f
73   Если (bUseRateScale)
75     Записывает в BuiltData->RateScaleParameters значение BuildContext.AddDistributionAsCurve(RateScaleDistribution, FVector3f::OneVector)
77   Иначе
79     Записывает в BuiltData->RateScaleParameters значение BuildContext.AddDistributionAsCurve(FNiagaraDistributionCurveVector3(ENiagaraDistributionCurveLUTMode::Accumulate), FVector3f::OneVector)
82   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375965"></a>

## UNiagaraStatelessModule_MeshRotationRate::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.cpp, строка 86 · function

```
void UNiagaraStatelessModule_MeshRotationRate::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 86–91

```
88 Объявляет — using namespace NSMMeshRotationRatePrivate;
90 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375966"></a>

## UNiagaraStatelessModule_MeshRotationRate::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.cpp, строка 93 · function

```
void UNiagaraStatelessModule_MeshRotationRate::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 93–102

```
95 Объявляет — using namespace NSMMeshRotationRatePrivate;
97 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
98 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
99 Записывает в Parameters->MeshRotationRate_ModuleEnabled значение ModuleBuiltData->ModuleEnabled
100 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(ModuleBuiltData->RotationRange, Parameters->MeshRotationRate_Scale, Parameters->MeshRotationRate_Bias)
101 Записывает в Parameters->MeshRotationRate_RateScaleParameters значение ModuleBuiltData->RateScaleParameters
```

<a id="sym-375967"></a>

## UNiagaraStatelessModule_MeshRotationRate::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.cpp, строка 105 · function

```
const TCHAR * UNiagaraStatelessModule_MeshRotationRate::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.ush")
```

<a id="sym-375968"></a>

## UNiagaraStatelessModule_MeshRotationRate::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.cpp, строка 110 · function

```
void UNiagaraStatelessModule_MeshRotationRate::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 110–117

```
112 Объявляет — using namespace NSMMeshRotationRatePrivate;
114 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
115 Вызывает OutVariables.AddUnique(StatelessGlobals.MeshOrientationVariable)
116 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousMeshOrientationVariable)
```

<a id="sym-375969"></a>

## NSMRotateAroundPointPrivate::CalculatePosition

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 30 · function

```
FVector3f NSMRotateAroundPointPrivate::CalculatePosition(float Age,float RotationRate,float RotationRadius,float InitialPhase,const FQuat4f & Rotation)
```

AST · строки 30–35

```
32 Объявляет — const float Time = InitialPhase + Age * RotationRate;
33 Объявляет — const FVector3f Offset = FVector3f(FMath::Cos(Time), FMath::Sin(Time), 0.0f) * RotationRadius;
34 Возвращает Rotation.RotateVector(Offset)
```

<a id="sym-375970"></a>

## NSMRotateAroundPointPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 37 · function

```
void NSMRotateAroundPointPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 37–64

```
39 Объявляет — using namespace NiagaraStateless;
41 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
42 Объявляет — const FParameters* ShaderParameters = ParticleSimulationContext.ReadParameterNestedStruct<FParameters>();
44 Объявляет — const float* ParticleAges = ParticleSimulationContext.GetParticleNormalizedAge();
45 Объявляет — const float* ParticlePreviousAges = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
47 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
49   Объявляет — const float RotationRate = ParticleSimulationContext.RandomScaleBiasFloat(i, 0, ShaderParameters->RotateAroundPoint_RateScale, ShaderParameters->RotateAroundPoint_RateBias);
50   Объявляет — const float RotationRadius = ParticleSimulationContext.RandomScaleBiasFloat(i, 1, ShaderParameters->RotateAroundPoint_RadiusScale, ShaderParameters->RotateAroundPoint_RadiusBias);
51   Объявляет — const float InitialPhase = ParticleSimulationContext.RandomScaleBiasFloat(i, 2, ShaderParameters->RotateAroundPoint_InitialPhaseScale, ShaderParameters->RotateAroundPoint_InitialPhaseBias);
52   Объявляет — const FVector3f Center = ParticleSimulationContext.RandomScaleBiasFloat(i, 3, ShaderParameters->RotateAroundPoint_CenterScale, ShaderParameters->RotateAroundPoint_CenterBias);
53   Объявляет — const FQuat4f Rotation = ParticleSimulationContext.RotatorToQuat(ParticleSimulationContext.RandomScaleBiasFloat(i, 4, ShaderParameters->RotateAroundPoint_RotationAxisScale, ShaderParameters->RotateAroundPoint_RotationAxisBias));
55   Объявляет — FVector3f Position = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PositionVariableOffset, i, FVector3f::ZeroVector);
56   Объявляет — FVector3f PreviousPosition = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, FVector3f::ZeroVector);
58   Обновляет Position операцией += с Center + CalculatePosition(ParticleAges[i], RotationRate, RotationRadius, InitialPhase, Rotation)
59   Обновляет PreviousPosition операцией += с Center + CalculatePosition(ParticlePreviousAges[i], RotationRate, RotationRadius, InitialPhase, Rotation)
61   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PositionVariableOffset, i, Position)
62   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, PreviousPosition)
```

<a id="sym-375971"></a>

## UNiagaraStatelessModule_RotateAroundPoint::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 67 · function

```
void UNiagaraStatelessModule_RotateAroundPoint::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 67–94

```
69 Объявляет — using namespace NSMRotateAroundPointPrivate;
71 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
72 Если (!IsModuleEnabled())
74   Завершает вызов без значения
77 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
78 Записывает в BuiltData->PositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PositionVariable)
79 Записывает в BuiltData->PreviousPositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousPositionVariable)
80 Если (BuiltData->PositionVariableOffset == INDEX_NONE && BuiltData->PreviousPositionVariableOffset == INDEX_NONE)
82   Завершает вызов без значения
85 Записывает в BuiltData->Rate значение Rate.CalculateRange()
86 Записывает в BuiltData->Radius значение Radius.CalculateRange()
87 Записывает в BuiltData->InitialPhase значение InitialPhase.CalculateRange()
88 Записывает в BuiltData->CenterCoordinateSpace значение CenterCoordinateSpace
89 Записывает в BuiltData->Center значение Center.CalculateRange()
90 Записывает в BuiltData->RotationCoordinateSpace значение RotationCoordinateSpace
91 Записывает в BuiltData->RotationAxis значение RotationAxis.CalculateRange()
93 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375972"></a>

## UNiagaraStatelessModule_RotateAroundPoint::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 96 · function

```
void UNiagaraStatelessModule_RotateAroundPoint::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 96–101

```
98 Объявляет — using namespace NSMRotateAroundPointPrivate;
100 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375973"></a>

## UNiagaraStatelessModule_RotateAroundPoint::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 103 · function

```
void UNiagaraStatelessModule_RotateAroundPoint::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 103–132

```
105 Объявляет — using namespace NSMRotateAroundPointPrivate;
107 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
108 Объявляет — const FModuleBuiltData* BuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
110 Записывает в Parameters->RotateAroundPoint_RateScale значение FMath::DegreesToRadians(BuiltData->Rate.GetScale())
111 Записывает в Parameters->RotateAroundPoint_RateBias значение FMath::DegreesToRadians(BuiltData->Rate.Min)
112 Записывает в Parameters->RotateAroundPoint_RadiusScale значение BuiltData->Radius.GetScale()
113 Записывает в Parameters->RotateAroundPoint_RadiusBias значение BuiltData->Radius.Min
114 Записывает в Parameters->RotateAroundPoint_InitialPhaseScale значение BuiltData->InitialPhase.GetScale()
115 Записывает в Parameters->RotateAroundPoint_InitialPhaseBias значение BuiltData->InitialPhase.Min
117 Вызывает SetShaderParameterContext.TransformPositionRangeToScaleBias( BuiltData->Center, BuiltData->CenterCoordinateSpace, Parameters->RotateAroundPoint_CenterScale, Parameters->RotateAroundPoint_CenterBias )
124 Вызывает SetShaderParameterContext.TransformRotationRangeToScaleBias( BuiltData->RotationAxis, BuiltData->RotationCoordinateSpace, Parameters->RotateAroundPoint_RotationAxisScale, Parameters->RotateAroundPoint_RotationAxisBias )
130 Обновляет Parameters->RotateAroundPoint_RotationAxisScale операцией /= с 360.0f
131 Обновляет Parameters->RotateAroundPoint_RotationAxisBias операцией /= с 360.0f
```

<a id="sym-375974"></a>

## UNiagaraStatelessModule_RotateAroundPoint::DrawDebug

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 135 · function

```
void UNiagaraStatelessModule_RotateAroundPoint::DrawDebug(const FNiagaraStatelessDrawDebugContext & DrawDebugContext) const
```

AST · строки 135–154

```
137 Если (Center.IsBinding() || Radius.IsBinding() || RotationAxis.IsBinding())
139   Завершает вызов без значения
143 Объявляет — const FQuat DrawRotation = DrawDebugContext.TransformRotation(RotationCoordinateSpace, FQuat4f::MakeFromEuler(RotationAxis.Min));
146 Объявляет — const FNiagaraStatelessRangeVector3 CenterRange = Center.CalculateRange();
147 Объявляет — const FVector3f AverageCenter = (CenterRange.Min + CenterRange.Max) * 0.5f;
148 Объявляет — const FVector DrawPosition = DrawDebugContext.TransformPosition(CenterCoordinateSpace, AverageCenter);
151 Объявляет — const FNiagaraStatelessRangeFloat RadiusRange = Radius.CalculateRange();
152 Вызывает DrawDebugContext.DrawAxis(DrawPosition, DrawRotation, RadiusRange.Min * 0.5f)
153 Вызывает DrawDebugContext.DrawRing(DrawPosition, DrawRotation, RadiusRange.Min, RadiusRange.Max, 0.0f)
```

<a id="sym-375975"></a>

## UNiagaraStatelessModule_RotateAroundPoint::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 158 · function

```
const TCHAR * UNiagaraStatelessModule_RotateAroundPoint::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.ush")
```

<a id="sym-375976"></a>

## UNiagaraStatelessModule_RotateAroundPoint::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.cpp, строка 163 · function

```
void UNiagaraStatelessModule_RotateAroundPoint::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 163–170

```
165 Объявляет — using namespace NSMRotateAroundPointPrivate;
167 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
168 Вызывает OutVariables.AddUnique(StatelessGlobals.PositionVariable)
169 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousPositionVariable)
```

<a id="sym-375977"></a>

## NSMScaleColorPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.cpp, строка 20 · function

```
void NSMScaleColorPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 20–35

```
22 Объявляет — using namespace NiagaraStateless;
24 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
25 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
27 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
29   Объявляет — FLinearColor Color = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->ColorVariableOffset, i, FLinearColor::White);
31   Обновляет Color операцией *= с ParticleSimulationContext.SampleDistributionValue<FLinearColor>(ModuleBuiltData->DistributionParameters, i, 0, NormalizedAgeData[i])
33   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->ColorVariableOffset, i, Color)
```

<a id="sym-375978"></a>

## UNiagaraStatelessModule_ScaleColor::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.cpp, строка 38 · function

```
void UNiagaraStatelessModule_ScaleColor::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 38–57

```
40 Объявляет — using namespace NSMScaleColorPrivate;
42 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
43 Если (!IsModuleEnabled())
45   Завершает вызов без значения
48 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
49 Записывает в BuiltData->ColorVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.ColorVariable)
51 Если (BuiltData->ColorVariableOffset != INDEX_NONE)
53   Записывает в BuiltData->DistributionParameters значение BuildContext.AddDistribution(ScaleDistribution)
55   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375979"></a>

## UNiagaraStatelessModule_ScaleColor::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.cpp, строка 59 · function

```
void UNiagaraStatelessModule_ScaleColor::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 59–64

```
61 Объявляет — using namespace NSMScaleColorPrivate;
63 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375980"></a>

## UNiagaraStatelessModule_ScaleColor::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.cpp, строка 66 · function

```
void UNiagaraStatelessModule_ScaleColor::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 66–74

```
68 Объявляет — using namespace NSMScaleColorPrivate;
70 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
72 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
73 Записывает в Parameters->ScaleColor_Distribution значение ModuleBuiltData->DistributionParameters
```

<a id="sym-375981"></a>

## UNiagaraStatelessModule_ScaleColor::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.cpp, строка 77 · function

```
const TCHAR * UNiagaraStatelessModule_ScaleColor::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.ush")
```

<a id="sym-375982"></a>

## UNiagaraStatelessModule_ScaleColor::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.cpp, строка 82 · function

```
void UNiagaraStatelessModule_ScaleColor::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 82–86

```
84 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
85 Вызывает OutVariables.AddUnique(StatelessGlobals.ColorVariable)
```

<a id="sym-375983"></a>

## NSMScaleMeshSizePrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.cpp, строка 24 · function

```
void NSMScaleMeshSizePrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 24–45

```
26 Объявляет — using namespace NiagaraStateless;
28 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
29 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
30 Объявляет — const float* PreviousNormalizedAgeData = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
32 Объявляет — const FVector3f CurveScale = ParticleSimulationContext.GetParameterBufferFloatDefaulted(ModuleBuiltData->CurveScaleOffset, ModuleBuiltData->CurveScale);
34 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
36   Объявляет — const FVector3f MeshScale = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->ScaleVariableOffset, i, FVector3f::OneVector);
37   Объявляет — const FVector3f PrevMeshScale = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousScaleVariableOffset, i, FVector3f::OneVector);
39   Объявляет — FVector3f Scales[2];
40   Вызывает ParticleSimulationContext.SampleDistributionValues(ModuleBuiltData->DistributionParameters, i, 0, NormalizedAgeData[i], PreviousNormalizedAgeData[i], Scales[0], Scales[1])
42   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->ScaleVariableOffset, i, Scales[0] * CurveScale * MeshScale)
43   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousScaleVariableOffset, i, Scales[1] * CurveScale * PrevMeshScale)
```

<a id="sym-375984"></a>

## UNiagaraStatelessModule_ScaleMeshSize::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.cpp, строка 48 · function

```
void UNiagaraStatelessModule_ScaleMeshSize::PostInitProperties()
```

AST · строки 48–60

```
50 Вызывает Super::PostInitProperties()
52 Ветка препроцессора — #if WITH_EDITORONLY_DATA
53   Если (HasAnyFlags(RF_ClassDefaultObject) == false)
55     Вызывает ScaleCurveRange.SetUsage(ENiagaraParameterBindingUsage::NotParticle)
56     Вызывает ScaleCurveRange.SetAllowedTypeDefinitions({ FNiagaraTypeDefinition::GetVec3Def() })
57     Вызывает ScaleCurveRange.SetDefaultParameter(FNiagaraTypeDefinition::GetVec3Def(), FVector3f::OneVector)
```

<a id="sym-375985"></a>

## UNiagaraStatelessModule_ScaleMeshSize::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.cpp, строка 62 · function

```
void UNiagaraStatelessModule_ScaleMeshSize::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 62–88

```
64 Объявляет — using namespace NSMScaleMeshSizePrivate;
66 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
67 Если (!IsModuleEnabled())
69   Завершает вызов без значения
72 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
73 Записывает в BuiltData->ScaleVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.ScaleVariable)
74 Записывает в BuiltData->PreviousScaleVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousScaleVariable)
76 Если (BuiltData->ScaleVariableOffset == INDEX_NONE && BuiltData->PreviousScaleVariableOffset == INDEX_NONE)
78   Завершает вызов без значения
81 Записывает в BuiltData->DistributionParameters значение BuildContext.AddDistribution(ScaleDistribution)
82 Если (UseScaleCurveRange())
84   Записывает в BuiltData->CurveScaleOffset значение BuildContext.AddRendererBinding(ScaleCurveRange.ResolvedParameter)
85   Записывает в BuiltData->CurveScale значение ScaleCurveRange.GetDefaultValue<FVector3f>()
87 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375986"></a>

## UNiagaraStatelessModule_ScaleMeshSize::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.cpp, строка 90 · function

```
void UNiagaraStatelessModule_ScaleMeshSize::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 90–95

```
92 Объявляет — using namespace NSMScaleMeshSizePrivate;
94 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375987"></a>

## UNiagaraStatelessModule_ScaleMeshSize::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.cpp, строка 97 · function

```
void UNiagaraStatelessModule_ScaleMeshSize::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 97–107

```
99 Объявляет — using namespace NSMScaleMeshSizePrivate;
101 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
103 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
104 Записывает в Parameters->ScaleMeshSize_Distribution значение ModuleBuiltData->DistributionParameters
105 Записывает в Parameters->ScaleMeshSize_CurveScale значение ModuleBuiltData->CurveScale
106 Записывает в Parameters->ScaleMeshSize_CurveScaleOffset значение ModuleBuiltData->CurveScaleOffset
```

<a id="sym-375988"></a>

## UNiagaraStatelessModule_ScaleMeshSize::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.cpp, строка 110 · function

```
const TCHAR * UNiagaraStatelessModule_ScaleMeshSize::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.ush")
```

<a id="sym-375989"></a>

## UNiagaraStatelessModule_ScaleMeshSize::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.cpp, строка 115 · function

```
void UNiagaraStatelessModule_ScaleMeshSize::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 115–120

```
117 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
118 Вызывает OutVariables.AddUnique(StatelessGlobals.ScaleVariable)
119 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousScaleVariable)
```

<a id="sym-375990"></a>

## NSMScaleMeshSizeBySpeedPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.cpp, строка 26 · function

```
void NSMScaleMeshSizeBySpeedPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 26–60

```
28 Объявляет — using namespace NiagaraStateless;
30 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
31 Объявляет — const UNiagaraStatelessModule_ScaleMeshSizeBySpeed::FParameters* Parameters = ParticleSimulationContext.ReadParameterNestedStruct<UNiagaraStatelessModule_ScaleMeshSizeBySpeed::FParameters>();
33 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
35   Объявляет — const FVector3f Position = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PositionVariableOffset, i, FVector3f::ZeroVector);
36   Объявляет — FVector3f Velocity;
37   Если (ModuleBuiltData->PreviousPositionVariableOffset != INDEX_NONE)
39     Объявляет — const FVector3f PreviousPosition = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, Position);
40     Записывает в Velocity значение (Position - PreviousPosition) * ParticleSimulationContext.GetInvDeltaTime()
42   Иначе
44     Записывает в Velocity значение ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->VelocityVariableOffset, i, FVector3f::ZeroVector)
46   Объявляет — const float Speed = Velocity.SquaredLength();
47   Объявляет — const float NormSpeed = FMath::Clamp(Speed * Parameters->ScaleMeshSizeBySpeed_VelocityNorm, 0.0f, 1.0f);
48   Объявляет — const float Interp = ParticleSimulationContext.SampleDistributionValue<float>(Parameters->ScaleMeshSizeBySpeed_ScaleDistribution, i, 0, NormSpeed);
49   Объявляет — const FVector3f Scale = Parameters->ScaleMeshSizeBySpeed_ScaleFactorBias + (Parameters->ScaleMeshSizeBySpeed_ScaleFactorScale * FMath::Clamp(Interp, 0.0f, 1.0f));
51   Объявляет — FVector3f ParticleScale = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->ScaleVariableVariableOffset, i, FVector3f::OneVector);
52   Объявляет — FVector3f ParticlePreviousScale = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousScaleVariableVariableOffset, i, FVector3f::OneVector);
54   Обновляет ParticleScale операцией *= с Scale
55   Обновляет ParticlePreviousScale операцией *= с Scale
57   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->ScaleVariableVariableOffset, i, ParticleScale)
58   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousScaleVariableVariableOffset, i, ParticlePreviousScale)
```

<a id="sym-375991"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.cpp, строка 63 · function

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 63–102

```
65 Объявляет — using namespace NSMScaleMeshSizeBySpeedPrivate;
67 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
68 Если (!IsModuleEnabled())
70   Завершает вызов без значения
73 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
74 Записывает в BuiltData->PositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PositionVariable)
75 Записывает в BuiltData->PreviousPositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousPositionVariable)
76 Записывает в BuiltData->VelocityVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.VelocityVariable)
77 Записывает в BuiltData->ScaleVariableVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.ScaleVariable)
78 Записывает в BuiltData->PreviousScaleVariableVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousScaleVariable)
80 Если (BuiltData->ScaleVariableVariableOffset == INDEX_NONE && BuiltData->PreviousScaleVariableVariableOffset == INDEX_NONE)
82   Завершает вызов без значения
85 Записывает в BuiltData->VelocityNorm значение BuildContext.ConvertDistributionToRange(VelocityThreshold, DefaultVelocity)
86 Записывает в BuiltData->MinScaleFactor значение BuildContext.ConvertDistributionToRange(MinScaleFactor, FVector3f::OneVector)
87 Записывает в BuiltData->MaxScaleFactor значение BuildContext.ConvertDistributionToRange(MaxScaleFactor, FVector3f::OneVector)
88 Если ( bSampleScaleFactorByCurve )
90   Записывает в BuiltData->ScaleDistribution значение BuildContext.AddDistribution(SampleFactorCurve)
92 Иначе
94   Объявляет — const FNiagaraDistributionFloat DefaultDistribution({ 0.0f, 1.0f });
95   Записывает в BuiltData->ScaleDistribution значение BuildContext.AddDistribution(DefaultDistribution)
98 Если (BuiltData->PreviousPositionVariableOffset != INDEX_NONE || BuiltData->VelocityVariableOffset != INDEX_NONE)
100   Вызывает BuildContext.AddParticleSimulationExecSimulate(&NSMScaleMeshSizeBySpeedPrivate::ParticleSimulate)
```

<a id="sym-375992"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.cpp, строка 104 · function

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 104–107

```
106 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-375993"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.cpp, строка 109 · function

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 109–124

```
111 Объявляет — using namespace NSMScaleMeshSizeBySpeedPrivate;
113 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
115 Объявляет — const float VelocityNorm = SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->VelocityNorm);
116 Объявляет — const FVector3f MinScale = SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->MinScaleFactor);
117 Объявляет — const FVector3f MaxScale = SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->MaxScaleFactor);
119 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
120 Записывает в Parameters->ScaleMeshSizeBySpeed_ScaleFactorBias значение MinScale
121 Записывает в Parameters->ScaleMeshSizeBySpeed_ScaleFactorScale значение MaxScale - MinScale
122 Записывает в Parameters->ScaleMeshSizeBySpeed_VelocityNorm значение VelocityNorm > 0.0f ? 1.0f / (VelocityNorm * VelocityNorm) : 0.0f
123 Записывает в Parameters->ScaleMeshSizeBySpeed_ScaleDistribution значение ModuleBuiltData->ScaleDistribution
```

<a id="sym-375994"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.cpp, строка 127 · function

```
const TCHAR * UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.ush")
```

<a id="sym-375995"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.cpp, строка 132 · function

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 132–137

```
134 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
135 Вызывает OutVariables.AddUnique(StatelessGlobals.ScaleVariable)
136 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousScaleVariable)
```

<a id="sym-375996"></a>

## NSMScaleRibbonWidthPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.cpp, строка 24 · function

```
void NSMScaleRibbonWidthPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 24–45

```
26 Объявляет — using namespace NiagaraStateless;
28 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
30 Объявляет — const float ScaleFactor = ParticleSimulationContext.GetParameterBufferFloatDefaulted(ModuleBuiltData->CurveScaleOffset, ModuleBuiltData->CurveScale);
31 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
32 Объявляет — const float* PreviousNormalizedAgeData = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
34 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
36   Объявляет — const float RibbonWidth = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->RibbonWidthVariableOffset, i, 0.0f);
37   Объявляет — const float PreviousRibbonWidth = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousRibbonWidthVariableOffset, i, 0.0f);
39   Объявляет — float Scales[2];
40   Вызывает ParticleSimulationContext.SampleDistributionValues(ModuleBuiltData->DistributionParameters, i, 0, NormalizedAgeData[i], PreviousNormalizedAgeData[i], Scales[0], Scales[1])
42   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->RibbonWidthVariableOffset, i, RibbonWidth * ScaleFactor * Scales[0])
43   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousRibbonWidthVariableOffset, i, PreviousRibbonWidth * ScaleFactor * Scales[1])
```

<a id="sym-375997"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.cpp, строка 48 · function

```
void UNiagaraStatelessModule_ScaleRibbonWidth::PostInitProperties()
```

AST · строки 48–62

```
50 Объявляет — using namespace NSMScaleRibbonWidthPrivate;
52 Вызывает Super::PostInitProperties()
54 Ветка препроцессора — #if WITH_EDITORONLY_DATA
55   Если (HasAnyFlags(RF_ClassDefaultObject) == false)
57     Вызывает ScaleCurveRange.SetUsage(ENiagaraParameterBindingUsage::NotParticle)
58     Вызывает ScaleCurveRange.SetAllowedTypeDefinitions({ FNiagaraTypeDefinition::GetVec2Def() })
59     Вызывает ScaleCurveRange.SetDefaultParameter(FNiagaraTypeDefinition::GetFloatDef(), 1.0f)
```

<a id="sym-375998"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.cpp, строка 64 · function

```
void UNiagaraStatelessModule_ScaleRibbonWidth::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 64–86

```
66 Объявляет — using namespace NSMScaleRibbonWidthPrivate;
68 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
70 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
71 Записывает в BuiltData->RibbonWidthVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.RibbonWidthVariable)
72 Записывает в BuiltData->PreviousRibbonWidthVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousRibbonWidthVariable)
74 Объявляет — const bool bAttributesUsed = (BuiltData->RibbonWidthVariableOffset != INDEX_NONE || BuiltData->PreviousRibbonWidthVariableOffset != INDEX_NONE);
75 Если (IsModuleEnabled() && bAttributesUsed)
77   Записывает в BuiltData->DistributionParameters значение BuildContext.AddDistribution(ScaleDistribution)
78   Если (UseScaleCurveRange())
80     Записывает в BuiltData->CurveScaleOffset значение BuildContext.AddRendererBinding(ScaleCurveRange.ResolvedParameter)
81     Записывает в BuiltData->CurveScale значение ScaleCurveRange.GetDefaultValue<float>()
84   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-375999"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.cpp, строка 88 · function

```
void UNiagaraStatelessModule_ScaleRibbonWidth::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 88–93

```
90 Объявляет — using namespace NSMScaleRibbonWidthPrivate;
92 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376000"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.cpp, строка 95 · function

```
void UNiagaraStatelessModule_ScaleRibbonWidth::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 95–104

```
97 Объявляет — using namespace NSMScaleRibbonWidthPrivate;
99 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
101 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
102 Записывает в Parameters->ScaleRibbonWidth_Distribution значение ModuleBuiltData->DistributionParameters
103 Записывает в Parameters->ScaleRibbonWidth_CurveScale значение SetShaderParameterContext.GetRendererParameterValue(ModuleBuiltData->CurveScaleOffset, ModuleBuiltData->CurveScale)
```

