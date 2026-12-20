# Записи 387001–388000

[По модулям](README.md) · [Предыдущий том](symbols-0387.md) · [Следующий том](symbols-0389.md)

<a id="sym-387001"></a>

## UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1682 · function

```
void UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1682–1771

```
1685 Объявляет — UNiagaraStackModuleItem* SourceModule = Cast<UNiagaraStackModuleItem>(Context.Source);
1686 Если ( SourceModule == nullptr || !SourceModule->GetIsEnabled())
1688   Завершает вызов без значения
1691 Объявляет — const ENiagaraScriptUsage ScriptUsage = SourceModule->GetOutputNode()->GetUsage();
1694 Если (FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(ScriptUsage) != ENiagaraScriptContextStaticSwitch::Particle && SupportedSimTarget == ENiagaraSimTarget::GPUComputeSim)
1696   Вызывает OutResults.Emplace( Severity, LOCTEXT("SimTargetModuleCpuError", "This module only supports gpu sim targets"), LOCTEXT("SimTargetModuleCpuDetailedError", "This module is used in a system or emitter script (which are always executed on the cpu), but the module needs to run on the gpu. Place it in a particle script or simulation stage of a gpu emitter."), SourceModule )
1702   Завершает вызов без значения
1705 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = SourceModule->GetEmitterViewModel();
1706 Если (!EmitterViewModel.IsValid())
1708   Завершает вызов без значения
1711 Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterViewModel->GetEmitter().GetEmitterData();
1712 Если (!EmitterData)
1714   Завершает вызов без значения
1717 Объявляет — ENiagaraSimTarget SimTarget = EmitterViewModel->GetEmitter().GetEmitterData()->SimTarget;
1718 Если (SimTarget != SupportedSimTarget)
1720   Объявляет — FNiagaraValidationResult& Result = OutResults.Emplace_GetRef( Severity, LOCTEXT("SimTargetModuleError", "Module is not compatible with the current emitter sim target"), LOCTEXT("SimTargetModuleErrorDetailed", "This module has a restriction on the emitter sim target and can't run on both cpu/gpu emitters."), SourceModule );
1726   Вызывает Result.Fixes.Emplace( FNiagaraValidationFix( FText::Format(LOCTEXT("SimTargetModuleErrorFix", "Change emitter sim target to {0}"), FText::FromString(SupportedSimTarget == ENiagaraSimTarget::CPUSim ? "CPUSim" : "GPUComputeSim")), FNiagaraValidationFixDelegate::CreateLambda( [WeakSourceModule=MakeWeakObjectPtr(SourceModule), NewSimTarget=SupportedSimTarget]() { if (UNiagaraStackModuleItem* StackModule = WeakSourceModule.Get()) { TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = StackModule->GetEmitterViewModel(); if (EmitterViewModel.IsValid()) { FVersionedNiagaraEmitter VersionedEmitter = EmitterViewModel->GetEmitter(); if (FVersionedNiagaraEmitterData* VersionedEmitterData = VersionedEmitter.GetEmitterData()) { const FScopedTransaction Transaction(LOCTEXT("ChangeSimTarget", "Change emitter sim target")); VersionedEmitter.Emitter->Modify(); VersionedEmitterData->SimTarget = NewSimTarget; FProperty* SimTargetProperty = FindFProperty<FProperty>(FVersionedNiagaraEmitterData::StaticStruct(), GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, SimTarget)); FPropertyChangedEvent PropertyChangedEvent(SimTargetProperty); VersionedEmitter.Emitter->PostEditChangeVersionedProperty(PropertyChangedEvent, VersionedEmitter.Version); UNiagaraSystem::RequestCompileForEmitter(VersionedEmitter); } } } } ) ) )
1756   Вызывает Result.Fixes.Emplace( FNiagaraValidationFix( LOCTEXT("SimTargetModuleErrorFixDisable", "Disable module"), FNiagaraValidationFixDelegate::CreateLambda( [WeakSourceModule=MakeWeakObjectPtr(SourceModule)]() { if (UNiagaraStackModuleItem* StackModule = WeakSourceModule.Get()) { StackModule->SetEnabled(false); } } ) ) )
```

<a id="sym-387002"></a>

## UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity::__anon45dc85b21502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1731 · function

```
UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity::__anon45dc85b21502()
```

Лямбда AST · строки 1731–1752

```
1730 Захват лямбды — [WeakSourceModule=MakeWeakObjectPtr(SourceModule), NewSimTarget=SupportedSimTarget]
1732 Если (UNiagaraStackModuleItem* StackModule = WeakSourceModule.Get())
1734   Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = StackModule->GetEmitterViewModel();
1735   Если (EmitterViewModel.IsValid())
1737     Объявляет — FVersionedNiagaraEmitter VersionedEmitter = EmitterViewModel->GetEmitter();
1738     Если (FVersionedNiagaraEmitterData* VersionedEmitterData = VersionedEmitter.GetEmitterData())
1740       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeSimTarget", "Change emitter sim target"));
1741       Вызывает VersionedEmitter.Emitter->Modify()
1742       Записывает в VersionedEmitterData->SimTarget значение NewSimTarget
1744       Объявляет — FProperty* SimTargetProperty = FindFProperty<FProperty>(FVersionedNiagaraEmitterData::StaticStruct(), GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, SimTarget));
1745       Объявляет — FPropertyChangedEvent PropertyChangedEvent(SimTargetProperty);
1746       Вызывает VersionedEmitter.Emitter->PostEditChangeVersionedProperty(PropertyChangedEvent, VersionedEmitter.Version)
1748       Вызывает UNiagaraSystem::RequestCompileForEmitter(VersionedEmitter)
```

<a id="sym-387003"></a>

## UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity::__anon45dc85b21602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1761 · function

```
UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity::__anon45dc85b21602()
```

Лямбда AST · строки 1761–1766

```
1760 Захват лямбды — [WeakSourceModule=MakeWeakObjectPtr(SourceModule)]
1762 Если (UNiagaraStackModuleItem* StackModule = WeakSourceModule.Get())
1764   Вызывает StackModule->SetEnabled(false)
```

<a id="sym-387004"></a>

## UNiagaraValidationRule_MaterialUsage::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1773 · function

```
void UNiagaraValidationRule_MaterialUsage::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1773–1808

```
1775 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
1776 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
1778   Если (EmitterHandleModel->GetIsEnabled() == false)
1780     Переходит к следующей итерации — continue;
1783   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel.Get().GetEmitterHandle()->GetEmitterData();
1784   Если (EmitterData == nullptr)
1786     Переходит к следующей итерации — continue;
1789   Вызывает EmitterData->ForEachRenderer( [&OutResults, EmitterHandleModel, this](UNiagaraRendererProperties* RendererProperties) { TArray<FNiagaraRendererFeedback> Feedback; RendererProperties->GetRendererMaterialUsageFeedback(Feedback); if (Feedback.Num() == 0) { return; } OutResults.Emplace( FailedUsageSeverity, LOCTEXT("MissingMaterialUsage_Description", "Material usage flags are not set correctly."), FText::Format(LOCTEXT("MissingMaterialUsage", "Materials on renderer {0} are missing the usage flag required to render with."), FText::FromName(RendererProperties->GetFName())), NiagaraValidation::GetRendererStackItem(EmitterHandleModel.Get().GetEmitterStackViewModel(), RendererProperties) ); } )
```

<a id="sym-387005"></a>

## UNiagaraValidationRule_MaterialUsage::CheckValidity::__anon45dc85b21702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1791 · function

```
UNiagaraValidationRule_MaterialUsage::CheckValidity::__anon45dc85b21702(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 1791–1805

```
1790 Захват лямбды — [&OutResults, EmitterHandleModel, this]
1792 Объявляет — TArray<FNiagaraRendererFeedback> Feedback;
1793 Вызывает RendererProperties->GetRendererMaterialUsageFeedback(Feedback)
1794 Если (Feedback.Num() == 0)
1796   Завершает вызов без значения
1799 Вызывает OutResults.Emplace( FailedUsageSeverity, LOCTEXT("MissingMaterialUsage_Description", "Material usage flags are not set correctly."), FText::Format(LOCTEXT("MissingMaterialUsage", "Materials on renderer {0} are missing the usage flag required to render with."), FText::FromName(RendererProperties->GetFName())), NiagaraValidation::GetRendererStackItem(EmitterHandleModel.Get().GetEmitterStackViewModel(), RendererProperties) )
```

<a id="sym-387006"></a>

## UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1810 · function

```
void UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1810–1855

```
1812 Вызывает ForEachEmitterInContext(Context, [&, this](const FVersionedNiagaraEmitter& VersionedEmitter, UNiagaraStackEmitterPropertiesItem* EmitterProperties) { VersionedEmitter.Emitter->ForEachVersionData([&, this](const FVersionedNiagaraEmitterData& VersionedEmitterData) { const UNiagaraEmitter* ParentEmitter = VersionedEmitterData.VersionedParent.Emitter.Get(); if (IsValid(ParentEmitter) == false) { return; } const FGuid UsedParentVersionGuid = VersionedEmitterData.VersionedParent.Version; const FVersionedNiagaraEmitterData* UsedParentVersionData = ParentEmitter->GetEmitterData(UsedParentVersionGuid); if (ensureMsgf(UsedParentVersionData != nullptr, TEXT("Using unknown or invalid parent emitter version")) == false) { return; } if (const FVersionedNiagaraEmitterData* LatestParentVersionData = VersionedEmitterData.VersionedParent.Emitter->GetLatestEmitterData()) { if (LatestParentVersionData->Version <= UsedParentVersionData->Version) { return; } FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef(); Result.Severity = Severity; Result.SummaryText = FText::Format(LOCTEXT("NotLatestParentVersion_Title", "Not using latest version of parent emitter '{0}'"), FText::FromName(*GetPathNameSafe(ParentEmitter))); Result.Description = FText::Format(LOCTEXT("NotLatestParentVersion_Description", "Using version '{0}.{1}', but latest is '{2}.{3}'. Please consider updating to the latest version"), UsedParentVersionData->Version.MajorVersion, UsedParentVersionData->Version.MinorVersion, LatestParentVersionData->Version.MajorVersion, LatestParentVersionData->Version.MinorVersion); Result.SourceObject = TWeakObjectPtr { EmitterProperties }; FNiagaraValidationFix& UpdateToLatestParentFix = Result.Fixes.AddDefaulted_GetRef(); UpdateToLatestParentFix.Description = LOCTEXT("UpgradeToLatestParentVersion", "Upgrade to latest parent version."); UpdateToLatestParentFix.FixDelegate = FNiagaraValidationFixDelegate::CreateWeakLambda(EmitterProperties, [EmitterProperties, LatestParentVersionGuid = LatestParentVersionData->Version.VersionGuid]() { TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel = EmitterProperties->GetEmitterViewModel().ToSharedRef(); TSharedRef<FNiagaraSystemViewModel> SystemViewModel = EmitterProperties->GetSystemViewModel(); FNiagaraEditorUtilities::SwitchParentEmitterVersion(EmitterViewModel, SystemViewModel, LatestParentVersionGuid); }); } }); })
```

<a id="sym-387007"></a>

## UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity::__anon45dc85b21802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1813 · function

```
UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity::__anon45dc85b21802(const FVersionedNiagaraEmitter& VersionedEmitter, UNiagaraStackEmitterPropertiesItem* EmitterProperties)
```

Лямбда AST · строки 1813–1854

```
1812 Захват лямбды — [&, this]
1814 Вызывает VersionedEmitter.Emitter->ForEachVersionData([&, this](const FVersionedNiagaraEmitterData& VersionedEmitterData) { const UNiagaraEmitter* ParentEmitter = VersionedEmitterData.VersionedParent.Emitter.Get(); if (IsValid(ParentEmitter) == false) { return; } const FGuid UsedParentVersionGuid = VersionedEmitterData.VersionedParent.Version; const FVersionedNiagaraEmitterData* UsedParentVersionData = ParentEmitter->GetEmitterData(UsedParentVersionGuid); if (ensureMsgf(UsedParentVersionData != nullptr, TEXT("Using unknown or invalid parent emitter version")) == false) { return; } if (const FVersionedNiagaraEmitterData* LatestParentVersionData = VersionedEmitterData.VersionedParent.Emitter->GetLatestEmitterData()) { if (LatestParentVersionData->Version <= UsedParentVersionData->Version) { return; } FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef(); Result.Severity = Severity; Result.SummaryText = FText::Format(LOCTEXT("NotLatestParentVersion_Title", "Not using latest version of parent emitter '{0}'"), FText::FromName(*GetPathNameSafe(ParentEmitter))); Result.Description = FText::Format(LOCTEXT("NotLatestParentVersion_Description", "Using version '{0}.{1}', but latest is '{2}.{3}'. Please consider updating to the latest version"), UsedParentVersionData->Version.MajorVersion, UsedParentVersionData->Version.MinorVersion, LatestParentVersionData->Version.MajorVersion, LatestParentVersionData->Version.MinorVersion); Result.SourceObject = TWeakObjectPtr { EmitterProperties }; FNiagaraValidationFix& UpdateToLatestParentFix = Result.Fixes.AddDefaulted_GetRef(); UpdateToLatestParentFix.Description = LOCTEXT("UpgradeToLatestParentVersion", "Upgrade to latest parent version."); UpdateToLatestParentFix.FixDelegate = FNiagaraValidationFixDelegate::CreateWeakLambda(EmitterProperties, [EmitterProperties, LatestParentVersionGuid = LatestParentVersionData->Version.VersionGuid]() { TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel = EmitterProperties->GetEmitterViewModel().ToSharedRef(); TSharedRef<FNiagaraSystemViewModel> SystemViewModel = EmitterProperties->GetSystemViewModel(); FNiagaraEditorUtilities::SwitchParentEmitterVersion(EmitterViewModel, SystemViewModel, LatestParentVersionGuid); }); } })
```

<a id="sym-387008"></a>

## UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity::__anon45dc85b21802::__anon45dc85b21902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1815 · function

```
UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity::__anon45dc85b21802::__anon45dc85b21902(const FVersionedNiagaraEmitterData& VersionedEmitterData)
```

Лямбда AST · строки 1815–1853

```
1814 Захват лямбды — [&, this]
1816 Объявляет — const UNiagaraEmitter* ParentEmitter = VersionedEmitterData.VersionedParent.Emitter.Get();
1817 Если (IsValid(ParentEmitter) == false)
1819   Завершает вызов без значения
1822 Объявляет — const FGuid UsedParentVersionGuid = VersionedEmitterData.VersionedParent.Version;
1823 Объявляет — const FVersionedNiagaraEmitterData* UsedParentVersionData = ParentEmitter->GetEmitterData(UsedParentVersionGuid);
1824 Если (ensureMsgf(UsedParentVersionData != nullptr, TEXT("Using unknown or invalid parent emitter version")) == false)
1826   Завершает вызов без значения
1829 Если (const FVersionedNiagaraEmitterData* LatestParentVersionData = VersionedEmitterData.VersionedParent.Emitter->GetLatestEmitterData())
1831   Если (LatestParentVersionData->Version <= UsedParentVersionData->Version)
1833     Завершает вызов без значения
1836   Объявляет — FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef();
1837   Записывает в Result.Severity значение Severity
1838   Записывает в Result.SummaryText значение FText::Format(LOCTEXT("NotLatestParentVersion_Title", "Not using latest version of parent emitter '{0}'"), FText::FromName(*GetPathNameSafe(ParentEmitter)))
1839   Записывает в Result.Description значение FText::Format(LOCTEXT("NotLatestParentVersion_Description", "Using version '{0}.{1}', but latest is '{2}.{3}'. Please consider updating to the latest version"), UsedParentVersionData->Version.MajorVersion, UsedParentVersionData->Version.MinorVersion, LatestParentVersionData->Version.MajorVersion, LatestParentVersionData->Version.MinorVersion)
1842   Записывает в Result.SourceObject значение TWeakObjectPtr { EmitterProperties }
1844   Объявляет — FNiagaraValidationFix& UpdateToLatestParentFix = Result.Fixes.AddDefaulted_GetRef();
1845   Записывает в UpdateToLatestParentFix.Description значение LOCTEXT("UpgradeToLatestParentVersion", "Upgrade to latest parent version.")
1846   Записывает в UpdateToLatestParentFix.FixDelegate значение FNiagaraValidationFixDelegate::CreateWeakLambda(EmitterProperties, [EmitterProperties, LatestParentVersionGuid = LatestParentVersionData->Version.VersionGuid]() { TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel = EmitterProperties->GetEmitterViewModel().ToSharedRef(); TSharedRef<FNiagaraSystemViewModel> SystemViewModel = EmitterProperties->GetSystemViewModel(); FNiagaraEditorUtilities::SwitchParentEmitterVersion(EmitterViewModel, SystemViewModel, LatestParentVersionGuid); })
```

<a id="sym-387009"></a>

## UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity::__anon45dc85b21802::__anon45dc85b21902::__anon45dc85b21a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1847 · function

```
UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity::__anon45dc85b21802::__anon45dc85b21902::__anon45dc85b21a02()
```

Лямбда AST · строки 1847–1851

```
1846 Захват лямбды — [EmitterProperties, LatestParentVersionGuid = LatestParentVersionData->Version.VersionGuid]
1848 Объявляет — TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel = EmitterProperties->GetEmitterViewModel().ToSharedRef();
1849 Объявляет — TSharedRef<FNiagaraSystemViewModel> SystemViewModel = EmitterProperties->GetSystemViewModel();
1850 Вызывает FNiagaraEditorUtilities::SwitchParentEmitterVersion(EmitterViewModel, SystemViewModel, LatestParentVersionGuid)
```

<a id="sym-387010"></a>

## ObjectIsInSoftObjectArray

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1858 · function

```
bool ObjectIsInSoftObjectArray(const TArray<TSoftObjectPtr<ObjectType>> & ObjectArray,const ObjectType * ObjectToFind)
```

AST · строки 1858–1862

```
1860 Объявляет — const TSoftObjectPtr<const ObjectType> SoftObjectToFindPtr { ObjectToFind };
1861 Возвращает ObjectArray.Contains(SoftObjectToFindPtr)
```

<a id="sym-387011"></a>

## JoinSoftObjectArrayAsString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1865 · function

```
FString JoinSoftObjectArrayAsString(const TArray<TSoftObjectPtr<T>> & ObjectArray,const TCHAR * Separator)
```

AST · строки 1865–1880

```
1867 Объявляет — FString Result;
1868 Если (ObjectArray.IsEmpty())
1870   Возвращает Result
1873 Записывает в Result значение ObjectArray[0].ToString()
1874 Цикл — for (int32 Idx = 1; Idx < ObjectArray.Num(); ++Idx)
1876   Обновляет Result операцией += с Separator + ObjectArray[Idx].ToString()
1879 Возвращает Result
```

<a id="sym-387012"></a>

## UNiagaraValidationRule_RequireParentEmitter::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1882 · function

```
void UNiagaraValidationRule_RequireParentEmitter::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1882–1931

```
1884 Если (AllowedParentEmitters.IsEmpty())
1886   Завершает вызов без значения
1889 Объявляет — const FString AllowedParentEmitterString = JoinSoftObjectArrayAsString(AllowedParentEmitters, TEXT(", "));
1890 Объявляет — const FText AllowedParentEmittersText = FText::FromString(AllowedParentEmitterString);
1892 Вызывает ForEachEmitterInContext(Context, [&, this](const FVersionedNiagaraEmitter& VersionedEmitter, UNiagaraStackEmitterPropertiesItem* EmitterProperties) { VersionedEmitter.Emitter->ForEachVersionData([&, this](const FVersionedNiagaraEmitterData& VersionedEmitterData) { // Ignore lightweight (stateless) emitters TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = Context.ViewModel->GetEmitterHandleViewModelForEmitter(VersionedEmitter); if (EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterHandle() != nullptr && EmitterHandleViewModel->GetEmitterHandle()->GetEmitterMode() == ENiagaraEmitterMode::Stateless) { return; } const UNiagaraEmitter* ParentEmitter = VersionedEmitterData.VersionedParent.Emitter.Get(); if (IsValid(ParentEmitter) == false) { if (bMustHaveParentEmitter) { FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef(); Result.Severity = Severity; Result.SummaryText = LOCTEXT("NoParentEmitter_Title", "No parent emitter set"); Result.Description = LOCTEXT("NoParentEmitter_Description", "The emitter does not have a parent emitter. Please set one"); Result.SourceObject = TWeakObjectPtr { EmitterProperties }; } return; } if (ObjectIsInSoftObjectArray(AllowedParentEmitters, ParentEmitter)) { return; } FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef(); Result.Severity = Severity; Result.SummaryText = FText::Format(LOCTEXT("InvalidParentEmitter_Title", "Parent emitter '{0}' is not allowed"), FText::FromName(*GetPathNameSafe(ParentEmitter))); Result.Description = FText::Format(LOCTEXT("InvalidParentEmitter_Description", "Please recreate the emitter using one of the following as the parent: {0}"), AllowedParentEmittersText); Result.SourceObject = TWeakObjectPtr { EmitterProperties }; }); })
```

<a id="sym-387013"></a>

## UNiagaraValidationRule_RequireParentEmitter::CheckValidity::__anon45dc85b21b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1893 · function

```
UNiagaraValidationRule_RequireParentEmitter::CheckValidity::__anon45dc85b21b02(const FVersionedNiagaraEmitter& VersionedEmitter, UNiagaraStackEmitterPropertiesItem* EmitterProperties)
```

Лямбда AST · строки 1893–1930

```
1892 Захват лямбды — [&, this]
1894 Вызывает VersionedEmitter.Emitter->ForEachVersionData([&, this](const FVersionedNiagaraEmitterData& VersionedEmitterData) { // Ignore lightweight (stateless) emitters TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = Context.ViewModel->GetEmitterHandleViewModelForEmitter(VersionedEmitter); if (EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterHandle() != nullptr && EmitterHandleViewModel->GetEmitterHandle()->GetEmitterMode() == ENiagaraEmitterMode::Stateless) { return; } const UNiagaraEmitter* ParentEmitter = VersionedEmitterData.VersionedParent.Emitter.Get(); if (IsValid(ParentEmitter) == false) { if (bMustHaveParentEmitter) { FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef(); Result.Severity = Severity; Result.SummaryText = LOCTEXT("NoParentEmitter_Title", "No parent emitter set"); Result.Description = LOCTEXT("NoParentEmitter_Description", "The emitter does not have a parent emitter. Please set one"); Result.SourceObject = TWeakObjectPtr { EmitterProperties }; } return; } if (ObjectIsInSoftObjectArray(AllowedParentEmitters, ParentEmitter)) { return; } FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef(); Result.Severity = Severity; Result.SummaryText = FText::Format(LOCTEXT("InvalidParentEmitter_Title", "Parent emitter '{0}' is not allowed"), FText::FromName(*GetPathNameSafe(ParentEmitter))); Result.Description = FText::Format(LOCTEXT("InvalidParentEmitter_Description", "Please recreate the emitter using one of the following as the parent: {0}"), AllowedParentEmittersText); Result.SourceObject = TWeakObjectPtr { EmitterProperties }; })
```

<a id="sym-387014"></a>

## UNiagaraValidationRule_RequireParentEmitter::CheckValidity::__anon45dc85b21b02::__anon45dc85b21c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1895 · function

```
UNiagaraValidationRule_RequireParentEmitter::CheckValidity::__anon45dc85b21b02::__anon45dc85b21c02(const FVersionedNiagaraEmitterData& VersionedEmitterData)
```

Лямбда AST · строки 1895–1929

```
1894 Захват лямбды — [&, this]
1897 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = Context.ViewModel->GetEmitterHandleViewModelForEmitter(VersionedEmitter);
1898 Если (EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterHandle() != nullptr && EmitterHandleViewModel->GetEmitterHandle()->GetEmitterMode() == ENiagaraEmitterMode::Stateless)
1902   Завершает вызов без значения
1905 Объявляет — const UNiagaraEmitter* ParentEmitter = VersionedEmitterData.VersionedParent.Emitter.Get();
1906 Если (IsValid(ParentEmitter) == false)
1908   Если (bMustHaveParentEmitter)
1910     Объявляет — FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef();
1911     Записывает в Result.Severity значение Severity
1912     Записывает в Result.SummaryText значение LOCTEXT("NoParentEmitter_Title", "No parent emitter set")
1913     Записывает в Result.Description значение LOCTEXT("NoParentEmitter_Description", "The emitter does not have a parent emitter. Please set one")
1914     Записывает в Result.SourceObject значение TWeakObjectPtr { EmitterProperties }
1916   Завершает вызов без значения
1919 Если (ObjectIsInSoftObjectArray(AllowedParentEmitters, ParentEmitter))
1921   Завершает вызов без значения
1924 Объявляет — FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef();
1925 Записывает в Result.Severity значение Severity
1926 Записывает в Result.SummaryText значение FText::Format(LOCTEXT("InvalidParentEmitter_Title", "Parent emitter '{0}' is not allowed"), FText::FromName(*GetPathNameSafe(ParentEmitter)))
1927 Записывает в Result.Description значение FText::Format(LOCTEXT("InvalidParentEmitter_Description", "Please recreate the emitter using one of the following as the parent: {0}"), AllowedParentEmittersText)
1928 Записывает в Result.SourceObject значение TWeakObjectPtr { EmitterProperties }
```

<a id="sym-387015"></a>

## UNiagaraVersionMetaData::UNiagaraVersionMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraVersionMetaData.cpp, строка 7 · function

```
UNiagaraVersionMetaData::UNiagaraVersionMetaData()
```

AST · строки 7–9

```
7 Инициализирует — : UpdateScriptExecution(ENiagaraPythonUpdateScriptReference::None)
8 Пустое тело функции.
```

<a id="sym-387016"></a>

## UNiagaraVersionMetaData::UNiagaraVersionMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraVersionMetaData.h, строка 18 · prototype

```
UNiagaraVersionMetaData::UNiagaraVersionMetaData()
```

[Разбор связанной реализации](symbols-0388.md#sym-387015)

<a id="sym-387017"></a>

## SNiagaraGraphPinNumeric::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraGraphPinNumeric.cpp, строка 6 · function

```
void SNiagaraGraphPinNumeric::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 6–9

```
8 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-387018"></a>

## SNiagaraGraphPinNumeric::GetPinColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraGraphPinNumeric.cpp, строка 11 · function

```
FSlateColor SNiagaraGraphPinNumeric::GetPinColor() const
```

AST · строки 11–47

```
13 Объявляет — FSlateColor OriginalColor = SGraphPin::GetPinColor();
15 Если (UEdGraphPin* SourcePin = GetPinObj())
17   Если (!SourcePin->IsPendingKill() && SourcePin->LinkedTo.Num() == 1)
19     Если (UEdGraphPin* ConnectedPin = SourcePin->LinkedTo[0])
21       Объявляет — FNiagaraTypeDefinition ConnectedPiNType = UEdGraphSchema_Niagara::PinTypeToTypeDefinition(ConnectedPin->PinType);
23       Если (bIsDiffHighlighted)
25         Возвращает FSlateColor(FLinearColor(0.9f, 0.2f, 0.15f))
27       Если (SourcePin->bOrphanedPin)
29         Возвращает FSlateColor(FLinearColor::Red)
31       Если (const UEdGraphSchema* Schema = SourcePin->GetSchema())
33         Если (!GetPinObj()->GetOwningNode()->IsNodeEnabled() || GetPinObj()->GetOwningNode()->IsDisplayAsDisabledForced() || !IsEditingEnabled() || GetPinObj()->GetOwningNode()->IsNodeUnrelated())
35           Возвращает Schema->GetPinTypeColor(ConnectedPin->PinType) * FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)
38         Возвращает Schema->GetPinTypeColor(ConnectedPin->PinType) * PinColorModifier
41       Возвращает FLinearColor::White
46 Возвращает OriginalColor
```

<a id="sym-387019"></a>

## SNiagaraGraphPinNumeric::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraGraphPinNumeric.h, строка 14 · function

```
SNiagaraGraphPinNumeric::SLATE_BEGIN_ARGS(SNiagaraGraphPinNumeric)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-387020"></a>

## SNiagaraGraphPinNumeric::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraGraphPinNumeric.h, строка 15 · prototype

```
SNiagaraGraphPinNumeric::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-387021"></a>

## SNiagaraGraphPinNumeric::GetPinColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraGraphPinNumeric.h, строка 20 · prototype

```
FSlateColor SNiagaraGraphPinNumeric::GetPinColor() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387018)

<a id="sym-387022"></a>

## SNiagaraParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 7 · function

```
void SNiagaraParameterEditor::Construct(const FArguments & InArgs)
```

AST · строки 7–14

```
9 Записывает в HorizontalAlignment значение InArgs._HAlign
10 Записывает в VerticalAlignment значение InArgs._VAlign
11 Записывает в MinimumDesiredWidth значение InArgs._MinimumDesiredWidth
12 Записывает в MaximumDesiredWidth значение InArgs._MaximumDesiredWidth
13 Записывает в bContinousChangeActive значение false
```

<a id="sym-387023"></a>

## SNiagaraParameterEditor::SetOnBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 16 · function

```
void SNiagaraParameterEditor::SetOnBeginValueChange(FOnValueChange InOnBeginValueChange)
```

Выполняет присваивание OnBeginValueChange из InOnBeginValueChange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в OnBeginValueChange значение InOnBeginValueChange
```

<a id="sym-387024"></a>

## SNiagaraParameterEditor::SetOnEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 21 · function

```
void SNiagaraParameterEditor::SetOnEndValueChange(FOnValueChange InOnEndValueChange)
```

Выполняет присваивание OnEndValueChange из InOnEndValueChange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в OnEndValueChange значение InOnEndValueChange
```

<a id="sym-387025"></a>

## SNiagaraParameterEditor::SetOnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 26 · function

```
void SNiagaraParameterEditor::SetOnValueChanged(FOnValueChange InOnValueChanged)
```

Выполняет присваивание OnValueChanged из InOnValueChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в OnValueChanged значение InOnValueChanged
```

<a id="sym-387026"></a>

## SNiagaraParameterEditor::GetMinimumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 31 · function

```
const TOptional<float> & SNiagaraParameterEditor::GetMinimumDesiredWidth() const
```

Границы Ctags · строки 31–34

```
33 Возвращает MinimumDesiredWidth
```

<a id="sym-387027"></a>

## SNiagaraParameterEditor::SetMinimumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 36 · function

```
void SNiagaraParameterEditor::SetMinimumDesiredWidth(TOptional<float> InMinimumDesiredWidth)
```

Выполняет присваивание MinimumDesiredWidth из InMinimumDesiredWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в MinimumDesiredWidth значение InMinimumDesiredWidth
```

<a id="sym-387028"></a>

## SNiagaraParameterEditor::GetMaximumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 41 · function

```
const TOptional<float> & SNiagaraParameterEditor::GetMaximumDesiredWidth() const
```

Границы Ctags · строки 41–44

```
43 Возвращает MaximumDesiredWidth
```

<a id="sym-387029"></a>

## SNiagaraParameterEditor::SetMaximumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 46 · function

```
void SNiagaraParameterEditor::SetMaximumDesiredWidth(TOptional<float> InMaximumDesiredWidth)
```

Выполняет присваивание MaximumDesiredWidth из InMaximumDesiredWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в MaximumDesiredWidth значение InMaximumDesiredWidth
```

<a id="sym-387030"></a>

## SNiagaraParameterEditor::GetHorizontalAlignment

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 51 · function

```
EHorizontalAlignment SNiagaraParameterEditor::GetHorizontalAlignment() const
```

AST · строки 51–54

```
53 Возвращает HorizontalAlignment
```

<a id="sym-387031"></a>

## SNiagaraParameterEditor::GetVerticalAlignment

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 56 · function

```
EVerticalAlignment SNiagaraParameterEditor::GetVerticalAlignment() const
```

AST · строки 56–59

```
58 Возвращает VerticalAlignment
```

<a id="sym-387032"></a>

## SNiagaraParameterEditor::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 61 · function

```
FVector2D SNiagaraParameterEditor::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 61–76

```
63 Объявляет — FVector2D ComputedDesiredSize = SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier);
65 Если (MinimumDesiredWidth.IsSet())
67   Записывает в ComputedDesiredSize.X значение FMath::Max(MinimumDesiredWidth.GetValue(), ComputedDesiredSize.X)
70 Если (MaximumDesiredWidth.IsSet())
72   Записывает в ComputedDesiredSize.X значение FMath::Min(MaximumDesiredWidth.GetValue(), ComputedDesiredSize.X)
75 Возвращает ComputedDesiredSize
```

<a id="sym-387033"></a>

## SNiagaraParameterEditor::GetIsEditingExclusively

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 78 · function

```
bool SNiagaraParameterEditor::GetIsEditingExclusively()
```

AST · строки 78–81

```
80 Возвращает bIsEditingExclusively
```

<a id="sym-387034"></a>

## SNiagaraParameterEditor::SetIsEditingExclusively

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 83 · function

```
void SNiagaraParameterEditor::SetIsEditingExclusively(bool bInIsEditingExclusively)
```

Выполняет присваивание bIsEditingExclusively из bInIsEditingExclusively. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в bIsEditingExclusively значение bInIsEditingExclusively
```

<a id="sym-387035"></a>

## SNiagaraParameterEditor::ExecuteOnBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 88 · function

```
void SNiagaraParameterEditor::ExecuteOnBeginValueChange()
```

AST · строки 88–92

```
90 Записывает в bContinousChangeActive значение true
91 Вызывает OnBeginValueChange.ExecuteIfBound()
```

<a id="sym-387036"></a>

## SNiagaraParameterEditor::ExecuteOnEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 94 · function

```
void SNiagaraParameterEditor::ExecuteOnEndValueChange()
```

AST · строки 94–98

```
96 Записывает в bContinousChangeActive значение false
97 Вызывает OnEndValueChange.ExecuteIfBound()
```

<a id="sym-387037"></a>

## SNiagaraParameterEditor::ExecuteOnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterEditor.cpp, строка 100 · function

```
void SNiagaraParameterEditor::ExecuteOnValueChanged()
```

AST · строки 100–111

```
102 Если (bContinousChangeActive == false)
104   Вызывает OnBeginValueChange.ExecuteIfBound()
106 Вызывает OnValueChanged.ExecuteIfBound()
107 Если (bContinousChangeActive == false)
109   Вызывает OnEndValueChange.ExecuteIfBound()
```

<a id="sym-387038"></a>

## SNiagaraParameterNamePrivate::TryResolveParameterCollectionPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 18 · function

```
void SNiagaraParameterNamePrivate::TryResolveParameterCollectionPath(FName CollectionName,FNiagaraNamespaceMetadata & NamespaceMetadata)
```

AST · строки 18–31

```
20 Цикл — for (TObjectIterator<UNiagaraParameterCollection> NPCIt; NPCIt; ++NPCIt)
22   Объявляет — UNiagaraParameterCollection* NPC = *NPCIt;
23   Если (::IsValid(NPC) && NPC->IsAsset() && (NPC->GetNamespace() == CollectionName))
25     Записывает в CollectionName значение FName(*NPC->GetPathName())
26     Выходит из ближайшего цикла или switch — break;
30 Вызывает NamespaceMetadata.SetDescription(FText::Format(NSLOCTEXT("NiagaraParameterName", "NPCAssetToolTipFormat", "References parameter collection '{0}'."), FText::FromName(CollectionName)))
```

<a id="sym-387039"></a>

## SNiagaraParameterName::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 34 · function

```
void SNiagaraParameterName::Construct(const FArguments & InArgs)
```

AST · строки 34–53

```
36 Записывает в EditableTextStyle значение InArgs._EditableTextStyle
37 Записывает в ReadOnlyTextStyle значение InArgs._ReadOnlyTextStyle
38 Записывает в ParameterName значение InArgs._ParameterName
39 Записывает в bIsReadOnly значение InArgs._IsReadOnly
40 Записывает в SingleNameDisplayMode значение InArgs._SingleNameDisplayMode
41 Записывает в HighlightText значение InArgs._HighlightText
42 Записывает в OnVerifyNameChangeDelegate значение InArgs._OnVerifyNameChange
43 Записывает в OnNameChangedDelegate значение InArgs._OnNameChanged
44 Записывает в OnDoubleClickedDelegate значение InArgs._OnDoubleClicked
45 Записывает в IsSelected значение InArgs._IsSelected
46 Записывает в DecoratorLocation значение InArgs._DecoratorLocation
47 Записывает в DecoratorHAlign значение InArgs._DecoratorHAlign
48 Записывает в DecoratorPadding значение InArgs._DecoratorPadding
49 Записывает в Decorator значение InArgs._Decorator.Widget
50 Записывает в bModifierIsPendingEdit значение false
52 Вызывает UpdateContent(ParameterName.Get())
```

<a id="sym-387040"></a>

## SNiagaraParameterName::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 55 · function

```
void SNiagaraParameterName::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 55–68

```
57 Объявляет — FName CurrentParameterName = ParameterName.Get();
58 Если (DisplayedParameterName != CurrentParameterName)
60   Вызывает UpdateContent(CurrentParameterName)
63 Если (EditableModifierTextBlock.IsValid() && bModifierIsPendingEdit)
65   Записывает в bModifierIsPendingEdit значение false
66   Вызывает EditableModifierTextBlock->EnterEditingMode()
```

<a id="sym-387041"></a>

## SNiagaraParameterName::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 70 · function

```
FReply SNiagaraParameterName::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 70–80

```
72 Если (OnDoubleClickedDelegate.IsBound())
74   Возвращает OnDoubleClickedDelegate.Execute(InMyGeometry, InMouseEvent)
76 Иначе
78   Возвращает SCompoundWidget::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-387042"></a>

## SNiagaraParameterName::CreateNamespaceWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 82 · function

```
TSharedRef<SBorder> SNiagaraParameterName::CreateNamespaceWidget(FText NamespaceDisplayName,FText NamespaceDescription,FLinearColor NamespaceBorderColor,FName NamespaceForegroundStyle)
```

AST · строки 82–96

```
84 Возвращает SNew(SBorder) .BorderImage(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.ParameterName.NamespaceBorder")) .BorderBackgroundColor(NamespaceBorderColor) .ToolTipText(NamespaceDescription) .VAlign(VAlign_Center) .Padding(FMargin(5.0f, 1.0f, 5.0f, 1.0f)) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), NamespaceForegroundStyle) .Text(NamespaceDisplayName) .HighlightText(HighlightText) ]
```

<a id="sym-387043"></a>

## SNiagaraParameterName::UpdateContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 98 · function

```
void SNiagaraParameterName::UpdateContent(FName InDisplayedParameterName,int32 InEditableNamespaceModifierIndex)
```

AST · строки 98–270

```
100 Записывает в DisplayedParameterName значение InDisplayedParameterName
101 Вызывает EditableNameTextBlock.Reset()
102 Вызывает EditableModifierTextBlock.Reset()
104 Объявляет — FString DisplayedParameterNameString = DisplayedParameterName.ToString();
105 Объявляет — TArray<FString> NamePartStrings;
106 Вызывает DisplayedParameterNameString.ParseIntoArray(NamePartStrings, TEXT("."))
108 Если (NamePartStrings.Num() == 0)
110   Завершает вызов без значения
113 Объявляет — TArray<FName> NameParts;
114 Цикл — for (int32 i = 0; i < NamePartStrings.Num(); i++)
116   Вызывает NameParts.Add(*NamePartStrings[i])
119 Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
121 Объявляет — auto AddDecorator = [this, &ContentBox](bool bShouldAdd) { if (bShouldAdd && Decorator.IsValid() && Decorator != SNullWidget::NullWidget) { ContentBox->AddSlot() .VAlign(VAlign_Center) .HAlign(DecoratorHAlign) .Padding(DecoratorPadding) [ Decorator.ToSharedRef() ]; } };
137 Вызывает AddDecorator(DecoratorLocation == ENiagaraParameterDecoratorLocation::BeforeName)
139 Объявляет — bool bAddNameWidget = true;
140 Если (NameParts.Num() > 1 || SingleNameDisplayMode == ESingleNameDisplayMode::Namespace)
142   Объявляет — FNiagaraNamespaceMetadata DefaultNamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetDefaultNamespaceMetadata();
143   Объявляет — FNiagaraNamespaceMetadata DefaultNamespaceModifierMetadata = GetDefault<UNiagaraEditorSettings>()->GetDefaultNamespaceModifierMetadata();
146   Объявляет — FNiagaraNamespaceMetadata NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces(NameParts);
147   Объявляет — int32 NamespaceNamePartCount;
148   Объявляет — TSharedPtr<SWidget> NamespaceWidget;
149   Если (NamespaceMetadata.IsValid())
151     Записывает в NamespaceNamePartCount значение NamespaceMetadata.Namespaces.Num()
152     Записывает в NamespaceWidget значение CreateNamespaceWidget( NamespaceMetadata.DisplayName.ToUpper(), NamespaceMetadata.Description, NamespaceMetadata.BackgroundColor, NamespaceMetadata.ForegroundStyle)
156   Иначе
158     Записывает в NamespaceNamePartCount значение 1
159     Объявляет — FText NamespaceDisplayName = FText::FromString(FName::NameToDisplayString(NameParts[0].ToString(), false).ToUpper());
160     Записывает в NamespaceWidget значение CreateNamespaceWidget( NamespaceDisplayName, DefaultNamespaceMetadata.Description, DefaultNamespaceMetadata.BackgroundColor, DefaultNamespaceMetadata.ForegroundStyle)
165   Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ NamespaceWidget.ToSharedRef() ]
173   Если (NamespaceNamePartCount == NameParts.Num())
175     Записывает в bAddNameWidget значение false
179   Цикл — for(int32 NamePartIndex = NamespaceNamePartCount; NamePartIndex < NameParts.Num() - 1; NamePartIndex++)
181     Если (NamePartIndex == InEditableNamespaceModifierIndex)
183       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(100) [ SAssignNew(EditableModifierTextBlock, SInlineEditableTextBlock) .Style(EditableTextStyle) .Text(FText::FromName(NameParts[NamePartIndex])) .OnVerifyTextChanged(this, &SNiagaraParameterName::VerifyNamespaceModifierTextChange, NameParts[NamePartIndex]) .OnTextCommitted(this, &SNiagaraParameterName::NamespaceModifierTextCommitted) ] ]
198       Записывает в bModifierIsPendingEdit значение true
200     Иначе
202       Объявляет — FName NamespaceModifier = NameParts[NamePartIndex];
203       Объявляет — FNiagaraNamespaceMetadata NamespaceModifierMetadata = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaceModifier(NamespaceModifier);
204       Объявляет — FText NamespaceModifierDisplayName;
205       Если (NamespaceModifierMetadata.IsValid())
207         Записывает в NamespaceModifierDisplayName значение NamespaceModifierMetadata.DisplayName.ToUpper()
209       Иначе
211         Записывает в NamespaceModifierMetadata значение DefaultNamespaceModifierMetadata
212         Записывает в NamespaceModifierDisplayName значение FText::FromString(FName::NameToDisplayString(NamespaceModifier.ToString(), false).ToUpper())
214         Если (NamePartIndex == 1 && NameParts[0] == FNiagaraConstants::ParameterCollectionNamespace)
216           Вызывает SNiagaraParameterNamePrivate::TryResolveParameterCollectionPath(NameParts[1], NamespaceModifierMetadata)
220       Объявляет — TSharedRef<SBorder> NamespaceModifierBorder = CreateNamespaceWidget( NamespaceModifierDisplayName, NamespaceModifierMetadata.Description, NamespaceModifierMetadata.BackgroundColor, NamespaceModifierMetadata.ForegroundStyle);
224       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ NamespaceModifierBorder ]
235 Если (bAddNameWidget)
237   Объявляет — TSharedPtr<SWidget> NameWidget;
238   Если (bIsReadOnly)
240     Записывает в NameWidget значение SNew(STextBlock) .TextStyle(ReadOnlyTextStyle) .Text(FText::FromName(NameParts.Last())) .HighlightText(HighlightText)
245   Иначе
247     Записывает в NameWidget значение SAssignNew(EditableNameTextBlock, SInlineEditableTextBlock) .Style(EditableTextStyle) .Text(FText::FromName(NameParts.Last())) .IsSelected(IsSelected) .OnVerifyTextChanged(this, &SNiagaraParameterName::VerifyNameTextChange, NameParts.Last()) .OnTextCommitted(this, &SNiagaraParameterName::NameTextCommitted) .HighlightText(HighlightText)
256   Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ NameWidget.ToSharedRef() ]
264 Вызывает AddDecorator(DecoratorLocation == ENiagaraParameterDecoratorLocation::AfterName)
266 Операция — ChildSlot [ ContentBox ]
```

<a id="sym-387044"></a>

## SNiagaraParameterName::UpdateContent::__anonc7d8c7f10102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 123 · function

```
SNiagaraParameterName::UpdateContent::__anonc7d8c7f10102(bool bShouldAdd)
```

Лямбда AST · строки 123–134

```
122 Захват лямбды — [this, &ContentBox]
124 Если (bShouldAdd && Decorator.IsValid() && Decorator != SNullWidget::NullWidget)
126   Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .HAlign(DecoratorHAlign) .Padding(DecoratorPadding) [ Decorator.ToSharedRef() ]
```

<a id="sym-387045"></a>

## SNiagaraParameterName::ReconstructNameFromEditText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 272 · function

```
FName SNiagaraParameterName::ReconstructNameFromEditText(const FText & InEditText)
```

AST · строки 272–281

```
274 Объявляет — FString CurrentParameterNameString = ParameterName.Get().ToString();
275 Объявляет — TArray<FString> NameParts;
276 Вызывает CurrentParameterNameString.ParseIntoArray(NameParts, TEXT("."))
278 Записывает в NameParts[NameParts.Num() - 1] значение InEditText.ToString().Replace(TEXT("."), TEXT("_"))
279 Объявляет — FString NewParameterNameString = FString::Join(NameParts, TEXT("."));
280 Возвращает *NewParameterNameString
```

<a id="sym-387046"></a>

## SNiagaraParameterName::VerifyNameTextChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 283 · function

```
bool SNiagaraParameterName::VerifyNameTextChange(const FText & InNewName,FText & OutErrorMessage,FName InOriginalName)
```

AST · строки 283–304

```
285 Если (InNewName.IsEmpty())
287   Записывает в OutErrorMessage значение NSLOCTEXT("NiagaraParameterName", "EmptyNameErrorMessage", "Parameter name can not be empty.")
288   Возвращает false
291 Объявляет — int32 NewLength = ParameterName.Get().GetStringLength() - InOriginalName.GetStringLength() + InNewName.ToString().Len();
292 Если (NewLength > FNiagaraConstants::MaxParameterLength)
294   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("NiagaraParameterName", "NameTooLongErrorFormat", "The name entered is too long.\nThe maximum parameter length is {0}."), FText::AsNumber(FNiagaraConstants::MaxParameterLength))
295   Возвращает false
298 Объявляет — FName NewParameterName = ReconstructNameFromEditText(InNewName);
299 Если (OnVerifyNameChangeDelegate.IsBound())
301   Возвращает OnVerifyNameChangeDelegate.Execute(NewParameterName, OutErrorMessage)
303 Возвращает true
```

<a id="sym-387047"></a>

## SNiagaraParameterName::NameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 306 · function

```
void SNiagaraParameterName::NameTextCommitted(const FText & InNewNameText,ETextCommit::Type CommitType)
```

AST · строки 306–313

```
308 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus)
310   Объявляет — FName NewParameterName = ReconstructNameFromEditText(InNewNameText);
311   Вызывает OnNameChangedDelegate.ExecuteIfBound(NewParameterName)
```

<a id="sym-387048"></a>

## SNiagaraParameterName::VerifyNamespaceModifierTextChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 315 · function

```
bool SNiagaraParameterName::VerifyNamespaceModifierTextChange(const FText & InNewNamespaceModifier,FText & OutErrorMessage,FName InOriginalNamespaceModifier)
```

AST · строки 315–331

```
317 Объявляет — int32 NewLength = ParameterName.Get().GetStringLength() - InOriginalNamespaceModifier.GetStringLength() + InNewNamespaceModifier.ToString().Len();
318 Если (NewLength > FNiagaraConstants::MaxParameterLength)
320   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("NiagaraParameterName", "NamespaceModifierTooLongErrorFormat", "The namespace modifier entered is too long.\nThe maximum parameter length is {0}."), FText::AsNumber(FNiagaraConstants::MaxParameterLength))
321   Возвращает false
324 Объявляет — FName NewNamespaceModifierName = *InNewNamespaceModifier.ToString().Replace(TEXT("."), TEXT(""));
325 Объявляет — FName NewParameterName = FNiagaraParameterUtilities::SetSpecificNamespaceModifier(ParameterName.Get(), NewNamespaceModifierName);
326 Если (NewParameterName != NAME_None && OnVerifyNameChangeDelegate.IsBound())
328   Возвращает OnVerifyNameChangeDelegate.Execute(NewParameterName, OutErrorMessage)
330 Возвращает true
```

<a id="sym-387049"></a>

## SNiagaraParameterName::NamespaceModifierTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 333 · function

```
void SNiagaraParameterName::NamespaceModifierTextCommitted(const FText & InNewNameText,ETextCommit::Type CommitType)
```

AST · строки 333–345

```
335 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus)
337   Объявляет — FName NewNamespaceModifier = *InNewNameText.ToString().Replace(TEXT("."), TEXT(""));
338   Объявляет — FName NewParameterName = FNiagaraParameterUtilities::SetSpecificNamespaceModifier(ParameterName.Get(), NewNamespaceModifier);
339   Если (NewParameterName != NAME_None)
341     Вызывает OnNameChangedDelegate.ExecuteIfBound(NewParameterName)
344 Вызывает UpdateContent(ParameterName.Get())
```

<a id="sym-387050"></a>

## SNiagaraParameterName::EnterEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 347 · function

```
void SNiagaraParameterName::EnterEditingMode()
```

AST · строки 347–353

```
349 Если (EditableNameTextBlock.IsValid())
351   Вызывает EditableNameTextBlock->EnterEditingMode()
```

<a id="sym-387051"></a>

## SNiagaraParameterName::EnterNamespaceModifierEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 355 · function

```
void SNiagaraParameterName::EnterNamespaceModifierEditingMode()
```

AST · строки 355–367

```
357 Объявляет — FNiagaraParameterHandle ParameterHandle(ParameterName.Get());
358 Объявляет — FNiagaraNamespaceMetadata NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces(ParameterHandle.GetHandleParts());
359 Если (NamespaceMetadata.IsValid())
361   Объявляет — int32 NamePartIndexForEditableModifier = FNiagaraParameterUtilities::GetNumberOfNamePartsBeforeEditableModifier(NamespaceMetadata);
362   Если (NamePartIndexForEditableModifier != INDEX_NONE)
364     Вызывает UpdateContent(ParameterName.Get(), NamePartIndexForEditableModifier)
```

<a id="sym-387052"></a>

## SNiagaraParameterName::UpdateDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 369 · function

```
void SNiagaraParameterName::UpdateDecorator(TSharedRef<SWidget> InDecorator)
```

AST · строки 369–373

```
371 Записывает в Decorator значение InDecorator
372 Вызывает UpdateContent(ParameterName.Get())
```

<a id="sym-387053"></a>

## SNiagaraParameterNameTextBlock::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 375 · function

```
void SNiagaraParameterNameTextBlock::Construct(const FArguments & InArgs)
```

AST · строки 375–401

```
377 Записывает в ParameterText значение InArgs._ParameterText
378 Записывает в OnVerifyNameTextChangedDelegate значение InArgs._OnVerifyTextChanged
379 Записывает в OnNameTextCommittedDelegate значение InArgs._OnTextCommitted
380 Записывает в OnDragDetectedHandlerDelegate значение InArgs._OnDragDetected
382 Операция — ChildSlot [ SAssignNew(ParameterName, SNiagaraParameterName) .EditableTextStyle(InArgs._EditableTextStyle) .ReadOnlyTextStyle(InArgs._ReadOnlyTextStyle) .ParameterName(this, &SNiagaraParameterNameTextBlock::GetParameterName) .IsReadOnly(InArgs._IsReadOnly) .HighlightText(InArgs._HighlightText) .IsSelected(InArgs._IsSelected) .OnVerifyNameChange(this, &SNiagaraParameterNameTextBlock::VerifyNameChange) .OnNameChanged(this, &SNiagaraParameterNameTextBlock::NameChanged) .DecoratorLocation(InArgs._DecoratorLocation) .DecoratorHAlign(InArgs._DecoratorHAlign) .DecoratorPadding(InArgs._DecoratorPadding) .Decorator() [ InArgs._Decorator.Widget ] ]
```

<a id="sym-387054"></a>

## SNiagaraParameterNameTextBlock::GetParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 403 · function

```
FName SNiagaraParameterNameTextBlock::GetParameterName() const
```

AST · строки 403–412

```
405 Объявляет — FText CurrentPinText = ParameterText.Get();
406 Если (CurrentPinText.IdenticalTo(DisplayedParameterTextCache) == false)
408   Записывает в DisplayedParameterTextCache значение CurrentPinText
409   Записывает в ParameterNameCache значение *DisplayedParameterTextCache.ToString()
411 Возвращает ParameterNameCache
```

<a id="sym-387055"></a>

## SNiagaraParameterNameTextBlock::VerifyNameChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 414 · function

```
bool SNiagaraParameterNameTextBlock::VerifyNameChange(FName InNewName,FText & OutErrorMessage)
```

AST · строки 414–424

```
416 Если (OnVerifyNameTextChangedDelegate.IsBound())
418   Возвращает OnVerifyNameTextChangedDelegate.Execute(FText::FromName(InNewName), OutErrorMessage)
420 Иначе
422   Возвращает true
```

<a id="sym-387056"></a>

## SNiagaraParameterNameTextBlock::NameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 426 · function

```
void SNiagaraParameterNameTextBlock::NameChanged(FName InNewName)
```

AST · строки 426–429

```
428 Вызывает OnNameTextCommittedDelegate.ExecuteIfBound(FText::FromName(InNewName), ETextCommit::OnEnter)
```

<a id="sym-387057"></a>

## SNiagaraParameterNameTextBlock::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 431 · function

```
FReply SNiagaraParameterNameTextBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 431–440

```
434 Если (OnDragDetectedHandlerDelegate.IsBound())
436   Возвращает FReply::Handled().DetectDrag(SharedThis(this), MouseEvent.GetEffectingButton())
439 Возвращает FReply::Unhandled()
```

<a id="sym-387058"></a>

## SNiagaraParameterNameTextBlock::OnDragDetected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 442 · function

```
FReply SNiagaraParameterNameTextBlock::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 442–450

```
444 Если (OnDragDetectedHandlerDelegate.IsBound())
446   Возвращает OnDragDetectedHandlerDelegate.Execute(MyGeometry, MouseEvent)
449 Возвращает FReply::Unhandled()
```

<a id="sym-387059"></a>

## SNiagaraParameterNameTextBlock::EnterEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 452 · function

```
void SNiagaraParameterNameTextBlock::EnterEditingMode()
```

Передаёт управление ParameterName->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает ParameterName->EnterEditingMode()
```

<a id="sym-387060"></a>

## SNiagaraParameterNameTextBlock::EnterNamespaceModifierEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 457 · function

```
void SNiagaraParameterNameTextBlock::EnterNamespaceModifierEditingMode()
```

Передаёт управление ParameterName->EnterNamespaceModifierEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает ParameterName->EnterNamespaceModifierEditingMode()
```

<a id="sym-387061"></a>

## SNiagaraParameterNamePinLabel::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 462 · function

```
void SNiagaraParameterNamePinLabel::Construct(const FArguments & InArgs,UEdGraphPin * InTargetPin)
```

AST · строки 462–489

```
464 Записывает в TargetPin значение InTargetPin
466 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .ForegroundColor(this, &SNiagaraParameterNamePinLabel::GetForegroundColor) [ SAssignNew(ParameterNameTextBlock, SNiagaraParameterNameTextBlock) .EditableTextStyle(InArgs._EditableTextStyle) .ParameterText(InArgs._ParameterText) .IsReadOnly(InArgs._IsReadOnly) .HighlightText(InArgs._HighlightText) .OnVerifyTextChanged(InArgs._OnVerifyTextChanged) .OnTextCommitted(InArgs._OnTextCommitted) .IsSelected(InArgs._IsSelected) .DecoratorLocation(InArgs._DecoratorLocation) .DecoratorHAlign(InArgs._DecoratorHAlign) .DecoratorPadding(InArgs._DecoratorPadding) .Decorator() [ InArgs._Decorator.Widget ] ] ]
```

<a id="sym-387062"></a>

## SNiagaraParameterNamePinLabel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 491 · function

```
void SNiagaraParameterNamePinLabel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 491–502

```
493 Объявляет — UNiagaraNodeParameterMapBase* ParameterMapNode = Cast<UNiagaraNodeParameterMapBase>(TargetPin->GetOwningNode());
494 Если (ParameterMapNode != nullptr)
496   Если (ParameterMapNode->GetIsPinEditNamespaceModifierPending(TargetPin))
498     Вызывает ParameterMapNode->SetIsPinEditNamespaceModifierPending(TargetPin, false)
499     Вызывает ParameterNameTextBlock->EnterNamespaceModifierEditingMode()
```

<a id="sym-387063"></a>

## SNiagaraParameterNamePinLabel::GetForegroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 504 · function

```
FSlateColor SNiagaraParameterNamePinLabel::GetForegroundColor() const
```

Выбирает возвращаемое выражение по условию TargetPin->bOrphanedPin. При истинном условии вычисляется FLinearColor::Red, при ложном — FLinearColor::White.

AST · строки 504–507

```
506 Возвращает TargetPin->bOrphanedPin ? FLinearColor::Red : FLinearColor::White
```

<a id="sym-387064"></a>

## SNiagaraParameterNamePinLabel::EnterEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SNiagaraParameterName.cpp, строка 509 · function

```
void SNiagaraParameterNamePinLabel::EnterEditingMode()
```

Передаёт управление ParameterNameTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает ParameterNameTextBlock->EnterEditingMode()
```

<a id="sym-387065"></a>

## UNiagaraConvertInPlace_InitializeParticle::ConvertInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraConvertInPlace_InitializeParticle.cpp, строка 12 · function

```
bool UNiagaraConvertInPlace_InitializeParticle::ConvertInputs(UNiagaraScript * InOldScript,UNiagaraClipboardContent * InOldClipboardContent,UNiagaraScript * InNewScript,UNiagaraClipboardContent * InNewClipboardContent,FText & OutMessage)
```

AST · строки 12–155

```
14 Вызывает UE_LOGFMT(LogNiagaraEditor, Log, "Converting {OldScript} to {NewScript}", InOldScript->GetPathName(), InNewScript->GetPathName())
16 Если (InOldScript->GetPathName() == TEXT("/Niagara/Modules/Spawn/Initialization/InitializeParticle.InitializeParticle") && InNewScript->GetPathName() == TEXT("/Niagara/Modules/Spawn/Initialization/V2/InitializeParticle.InitializeParticle"))
18   Объявляет — bool bCorrectInputCount = InOldClipboardContent->Functions.Num() == 1 && InNewClipboardContent->Functions.Num() == 1 && InOldClipboardContent->Functions[0] && InNewClipboardContent->Functions[0];
19   Если (!bCorrectInputCount)
21     Возвращает false
24   Объявляет — UUpgradeNiagaraScriptResults* UpgradeContext = NewObject<UUpgradeNiagaraScriptResults>();
25   Записывает в UpgradeContext->OldInputs значение GetFunctionCallInputs(InOldClipboardContent->Functions[0]->Inputs)
26   Записывает в UpgradeContext->NewInputs значение GetFunctionCallInputs(InNewClipboardContent->Functions[0]->Inputs)
27   Вызывает UpgradeContext->Init()
29   Если (UNiagaraPythonScriptModuleInput* WriteLifetime = UpgradeContext->GetOldInput("Write Lifetime"))
31     Если (WriteLifetime->IsLocalValue())
33       Если (WriteLifetime->AsBool())
35         Вызывает UpgradeContext->SetEnumInput("Lifetime Mode", "Direct Set")
36         Вызывает UpgradeContext->SetNewInput("Lifetime", UpgradeContext->GetOldInput("Lifetime"))
38       Иначе
40         Вызывает UpgradeContext->SetFloatInput("Lifetime", 1)
45   Если (UNiagaraPythonScriptModuleInput* WritePosition = UpgradeContext->GetOldInput("Write Position"))
47     Если (WritePosition->IsLocalValue())
49       Если (WritePosition->AsBool())
51         Объявляет — UNiagaraPythonScriptModuleInput* OldPos = UpgradeContext->GetOldInput("Position");
52         Если (OldPos->IsSet())
53           Вызывает UpgradeContext->SetEnumInput("Position Mode", "Direct Set")
54           Вызывает UpgradeContext->SetNewInput("Position", OldPos)
57       Иначе
59         Вызывает UpgradeContext->SetEnumInput("Position Mode", "Simulation Position")
64   Если (UNiagaraPythonScriptModuleInput* WriteMass = UpgradeContext->GetOldInput("Write Mass"))
66     Если (WriteMass->IsLocalValue())
68       Если (WriteMass->AsBool())
70         Вызывает UpgradeContext->SetEnumInput("Mass Mode", "Direct Set")
71         Вызывает UpgradeContext->SetNewInput("Mass", UpgradeContext->GetOldInput("Mass"))
73       Иначе
75         Вызывает UpgradeContext->SetEnumInput("Mass Mode", "Unset / (Mass of 1)")
80   Если (UNiagaraPythonScriptModuleInput* WriteColor = UpgradeContext->GetOldInput("Write Color"))
82     Если (WriteColor->IsLocalValue())
84       Если (WriteColor->AsBool())
86         Вызывает UpgradeContext->SetEnumInput("Color Mode", "Direct Set")
87         Вызывает UpgradeContext->SetNewInput("Color", UpgradeContext->GetOldInput("Color"))
89       Иначе
91         Вызывает UpgradeContext->SetColorInput("Color", FLinearColor::White)
96   Если (UNiagaraPythonScriptModuleInput* WriteSpriteSize = UpgradeContext->GetOldInput("Write SpriteSize"))
98     Если (WriteSpriteSize->IsLocalValue())
100       Если (WriteSpriteSize->AsBool())
102         Вызывает UpgradeContext->SetEnumInput("Sprite Size Mode", "Non-Uniform")
103         Вызывает UpgradeContext->SetNewInput("Sprite Size", UpgradeContext->GetOldInput("Sprite Size"))
105       Иначе
107         Вызывает UpgradeContext->SetEnumInput("Sprite Size Mode", "Non-Uniform")
108         Вызывает UpgradeContext->SetVec2Input("Sprite Size", FVector2D(10.0f, 10.0f))
113   Если (UNiagaraPythonScriptModuleInput* WriteSpriteRotation = UpgradeContext->GetOldInput("Write SpriteRotation"))
115     Если (WriteSpriteRotation->IsLocalValue())
117       Если (WriteSpriteRotation->AsBool())
119         Вызывает UpgradeContext->SetEnumInput("Sprite Rotation Mode", "Direct Angle (Degrees)")
120         Вызывает UpgradeContext->SetNewInput("Sprite Rotation Angle", UpgradeContext->GetOldInput("Sprite Rotation"))
122       Иначе
124         Вызывает UpgradeContext->SetEnumInput("Sprite Rotation Mode", "Unset")
129   Если (UNiagaraPythonScriptModuleInput* WriteMeshScale = UpgradeContext->GetOldInput("Write Scale"))
131     Если (WriteMeshScale->IsLocalValue())
133       Если (WriteMeshScale->AsBool())
135         Вызывает UpgradeContext->SetEnumInput("Mesh Scale Mode", "Non-Uniform")
136         Вызывает UpgradeContext->SetNewInput("Mesh Scale", UpgradeContext->GetOldInput("Mesh Scale"))
138       Иначе
140         Вызывает UpgradeContext->SetEnumInput("Mesh Scale Mode", "Unset")
145   Объявляет — UNiagaraClipboardFunction* NewClipboardFunction = const_cast<UNiagaraClipboardFunction*>(InNewClipboardContent->Functions[0].Get());
146   Вызывает NewClipboardFunction->Inputs.Empty()
147   Перебор — for (UNiagaraPythonScriptModuleInput* NewInput : UpgradeContext->NewInputs)
149     Вызывает NewClipboardFunction->Inputs.Add(NewInput->Input)
152   Возвращает true
154 Возвращает false
```

<a id="sym-387066"></a>

## UNiagaraConvertInPlace_InitializeParticle::GetFunctionCallInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraConvertInPlace_InitializeParticle.cpp, строка 157 · function

```
TArray<UNiagaraPythonScriptModuleInput * > UNiagaraConvertInPlace_InitializeParticle::GetFunctionCallInputs(const TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> & ClipboardContent)
```

AST · строки 157–173

```
159 Объявляет — TArray<UNiagaraPythonScriptModuleInput*> ScriptInputs;
161 Объявляет — TArray<const UNiagaraClipboardFunctionInput*> FunctionInputsWorkingSet = ClipboardContent;
162 Цикл — for(auto It = FunctionInputsWorkingSet.CreateIterator(); It; ++It)
164   Объявляет — UNiagaraPythonScriptModuleInput* ScriptInput = NewObject<UNiagaraPythonScriptModuleInput>();
165   Записывает в ScriptInput->Input значение *It
166   Вызывает ScriptInputs.Add(ScriptInput)
168   Вызывает FunctionInputsWorkingSet.Append((*It)->ChildrenInputs)
169   Вызывает It.RemoveCurrent()
172 Возвращает ScriptInputs
```

<a id="sym-387067"></a>

## UNiagaraConvertInPlace_InitializeParticle::UsesLegacyConversion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraConvertInPlace_InitializeParticle.h, строка 17 · function

```
bool UNiagaraConvertInPlace_InitializeParticle::UsesLegacyConversion()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-387068"></a>

## UNiagaraConvertInPlace_InitializeParticle::ConvertInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraConvertInPlace_InitializeParticle.h, строка 18 · prototype

```
bool UNiagaraConvertInPlace_InitializeParticle::ConvertInputs(UNiagaraScript * InOldScript,UNiagaraClipboardContent * InOldClipboardContent,UNiagaraScript * InNewScript,UNiagaraClipboardContent * InNewClipboardContent,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387065)

<a id="sym-387069"></a>

## UNiagaraConvertInPlace_InitializeParticle::GetFunctionCallInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraConvertInPlace_InitializeParticle.h, строка 21 · prototype

```
TArray<UNiagaraPythonScriptModuleInput * > UNiagaraConvertInPlace_InitializeParticle::GetFunctionCallInputs(const TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> & ClipboardContent)
```

[Разбор связанной реализации](symbols-0388.md#sym-387066)

<a id="sym-387070"></a>

## NiagaraVersionUpgradeHelper::GetOldInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 12 · function

```
UNiagaraPythonScriptModuleInput * NiagaraVersionUpgradeHelper::GetOldInput(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,const FName & InputName)
```

AST · строки 12–25

```
14 Объявляет — UNiagaraPythonScriptModuleInput* ScriptInput = NewObject<UNiagaraPythonScriptModuleInput>();
16 Перебор — for (UNiagaraClipboardFunctionInput* Input : OldInputs.FunctionInputs)
18   Если (Input->InputName == InputName)
20     Записывает в ScriptInput->Input значение Input
21     Выходит из ближайшего цикла или switch — break;
24 Возвращает ScriptInput
```

<a id="sym-387071"></a>

## NiagaraVersionUpgradeHelper::GetNewInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 27 · function

```
UNiagaraClipboardFunctionInput * NiagaraVersionUpgradeHelper::GetNewInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName)
```

AST · строки 27–37

```
29 Перебор — for (UNiagaraClipboardFunctionInput* Input : NewInputs.FunctionInputs)
31   Если (Input->InputName == InputName)
33     Возвращает Input
36 Возвращает nullptr
```

<a id="sym-387072"></a>

## NiagaraVersionUpgradeHelper::CreateLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 40 · function

```
const UNiagaraClipboardFunctionInput * NiagaraVersionUpgradeHelper::CreateLocalValue(UNiagaraClipboardFunctionInput * Input,T Data)
```

AST · строки 40–46

```
42 Объявляет — TArray<uint8> LocalData;
43 Вызывает LocalData.SetNumZeroed(sizeof(T))
44 Вызывает FMemory::Memcpy(LocalData.GetData(), &Data, sizeof(T))
45 Возвращает UNiagaraClipboardFunctionInput::CreateLocalValue(GetTransientPackage(), Input->InputName, Input->InputType, Input->bEditConditionValue, LocalData)
```

<a id="sym-387073"></a>

## NiagaraVersionUpgradeHelper::SetFunctionInputValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 48 · function

```
void NiagaraVersionUpgradeHelper::SetFunctionInputValues(UNiagaraClipboardFunctionInput * InputToSet,const UNiagaraClipboardFunctionInput * NewValues)
```

AST · строки 48–56

```
50 Записывает в InputToSet->ValueMode значение NewValues->ValueMode
51 Записывает в InputToSet->Local значение NewValues->Local
52 Записывает в InputToSet->Linked значение NewValues->Linked
53 Записывает в InputToSet->Data значение NewValues->Data
54 Записывает в InputToSet->Expression значение NewValues->Expression
55 Записывает в InputToSet->Dynamic значение NewValues->Dynamic
```

<a id="sym-387074"></a>

## NiagaraVersionUpgradeHelper::SetFloatInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 58 · function

```
void NiagaraVersionUpgradeHelper::SetFloatInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,float Value)
```

AST · строки 58–67

```
60 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
62   Если (Input->InputType == FNiagaraTypeDefinition::GetFloatDef())
64     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387075"></a>

## NiagaraVersionUpgradeHelper::SetIntInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 69 · function

```
void NiagaraVersionUpgradeHelper::SetIntInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,int32 Value)
```

AST · строки 69–78

```
71 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
73   Если (Input->InputType == FNiagaraTypeDefinition::GetIntDef())
75     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387076"></a>

## NiagaraVersionUpgradeHelper::SetBoolInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 80 · function

```
void NiagaraVersionUpgradeHelper::SetBoolInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,bool Value)
```

AST · строки 80–93

```
82 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
84   Если (Input->InputType == FNiagaraTypeDefinition::GetBoolDef())
86     Объявляет — const int32 BoolAsIntValue = Value ? 1 : 0;
87     Объявляет — TArray<uint8> IntValue;
88     Вызывает IntValue.AddUninitialized(Input->InputType.GetSize())
89     Вызывает FMemory::Memcpy(IntValue.GetData(), &BoolAsIntValue, Input->InputType.GetSize())
90     Вызывает SetFunctionInputValues(Input, UNiagaraClipboardFunctionInput::CreateLocalValue(GetTransientPackage(), Input->InputName, Input->InputType, Input->bEditConditionValue, IntValue))
```

<a id="sym-387077"></a>

## NiagaraVersionUpgradeHelper::SetVec2Input

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 95 · function

```
void NiagaraVersionUpgradeHelper::SetVec2Input(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,FVector2D Value)
```

AST · строки 95–104

```
97 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
99   Если (Input->InputType == FNiagaraTypeDefinition::GetVec2Def())
101     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387078"></a>

## NiagaraVersionUpgradeHelper::SetVec3Input

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 106 · function

```
void NiagaraVersionUpgradeHelper::SetVec3Input(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,FVector Value)
```

AST · строки 106–115

```
108 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
110   Если (Input->InputType == FNiagaraTypeDefinition::GetVec3Def())
112     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387079"></a>

## NiagaraVersionUpgradeHelper::SetVec4Input

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 117 · function

```
void NiagaraVersionUpgradeHelper::SetVec4Input(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,FVector4 Value)
```

AST · строки 117–126

```
119 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
121   Если (Input->InputType == FNiagaraTypeDefinition::GetVec4Def())
123     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387080"></a>

## NiagaraVersionUpgradeHelper::SetColorInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 128 · function

```
void NiagaraVersionUpgradeHelper::SetColorInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,FLinearColor Value)
```

AST · строки 128–137

```
130 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
132   Если (Input->InputType == FNiagaraTypeDefinition::GetColorDef())
134     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387081"></a>

## NiagaraVersionUpgradeHelper::SetQuatInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 139 · function

```
void NiagaraVersionUpgradeHelper::SetQuatInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,FQuat Value)
```

AST · строки 139–148

```
141 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
143   Если (Input->InputType == FNiagaraTypeDefinition::GetQuatDef())
145     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387082"></a>

## NiagaraVersionUpgradeHelper::SetEnumInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 150 · function

```
void NiagaraVersionUpgradeHelper::SetEnumInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,FString Value)
```

AST · строки 150–160

```
152 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
154   Если (Input->InputType.IsEnum())
156     Объявляет — int32 EnumValue = Input->InputType.GetEnum()->GetValueByNameString(Value, EGetByNameFlags::ErrorIfNotFound | EGetByNameFlags::CheckAuthoredName);
157     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, EnumValue))
```

<a id="sym-387083"></a>

## NiagaraVersionUpgradeHelper::SetEnumInputFromInt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 162 · function

```
void NiagaraVersionUpgradeHelper::SetEnumInputFromInt(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,int32 Value)
```

AST · строки 162–175

```
164 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
166   Если (Input->InputType.IsEnum())
168     Если (!Input->InputType.GetEnum()->IsValidEnumValue(Value))
170       Вызывает UE_LOGFMT(LogNiagaraEditor, Error, "Value {Value} is not a valid enum value for input {InputName}", Value, InputName)
172     Вызывает SetFunctionInputValues(Input, CreateLocalValue(Input, Value))
```

<a id="sym-387084"></a>

## NiagaraVersionUpgradeHelper::SetLinkedInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 177 · function

```
void NiagaraVersionUpgradeHelper::SetLinkedInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,FString Value)
```

AST · строки 177–184

```
179 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
181   Объявляет — FNiagaraVariableBase LinkedParameter = FNiagaraVariableBase(Input->InputType, *Value);
182   Вызывает SetFunctionInputValues(Input, UNiagaraClipboardFunctionInput::CreateLinkedValue(GetTransientPackage(), Input->InputName, Input->InputType, Input->bEditConditionValue, LinkedParameter))
```

<a id="sym-387085"></a>

## NiagaraVersionUpgradeHelper::SetNewInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 186 · function

```
void NiagaraVersionUpgradeHelper::SetNewInput(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName,UNiagaraClipboardFunctionInput * OldInputValue)
```

AST · строки 186–201

```
188 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
190   Если (OldInputValue && OldInputValue->InputName == InputName)
192     Если (OldInputValue->InputType.IsValid() && OldInputValue->InputType == Input->InputType)
194       Вызывает SetFunctionInputValues(Input, OldInputValue)
195     Иначе
197       Вызывает SetFunctionInputValues(Input, UNiagaraClipboardFunctionInput::CreateDefaultInputValue(GetTransientPackage(), Input->InputName, Input->InputType))
```

<a id="sym-387086"></a>

## NiagaraVersionUpgradeHelper::ResetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 203 · function

```
void NiagaraVersionUpgradeHelper::ResetToDefault(NiagaraVersionUpgrade::ScriptInputs & NewInputs,const FName & InputName)
```

AST · строки 203–209

```
205 Если (UNiagaraClipboardFunctionInput* Input = GetNewInput(NewInputs, InputName))
207   Вызывает SetFunctionInputValues(Input, UNiagaraClipboardFunctionInput::CreateDefaultInputValue(GetTransientPackage(), Input->InputName, Input->InputType))
```

<a id="sym-387087"></a>

## UNiagaraVersionUpgrade_SampleParticleFromEmitter::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 212 · function

```
bool UNiagaraVersionUpgrade_SampleParticleFromEmitter::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

AST · строки 212–236

```
215 Если (OldInputs.Version.MajorVersion == 1 && NewInputs.Version.MajorVersion == 2)
217   Вызывает NiagaraVersionUpgradeHelper::SetBoolInput(NewInputs, FName("Transform To Emitter Space"), false)
221 Если (OldInputs.Version.MajorVersion == 2 && NewInputs.Version.MajorVersion == 3)
223   Если (UNiagaraPythonScriptModuleInput* SpaceOption = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Transform To Emitter Space")))
225     Если (SpaceOption->IsLocalValue())
227       Вызывает NiagaraVersionUpgradeHelper::SetIntInput(NewInputs, FName("Transform Data Option"), 1)
229     Иначе
231       Вызывает NiagaraVersionUpgradeHelper::SetIntInput(NewInputs, FName("Transform Data Option"), SpaceOption->AsBool() ? 0 : 1)
235 Возвращает true
```

<a id="sym-387088"></a>

## UNiagaraVersionUpgrade_DynamicMaterialParameters::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 238 · function

```
bool UNiagaraVersionUpgrade_DynamicMaterialParameters::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

AST · строки 238–273

```
241 Если (OldInputs.Version.MajorVersion == 1 && OldInputs.Version.MinorVersion == 2 && NewInputs.Version.MajorVersion == 2 && NewInputs.Version.MinorVersion == 0)
243   Если (UNiagaraPythonScriptModuleInput* WriteParam = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Write Parameter Index 0")))
245     Если (WriteParam->IsLocalValue())
247       Вызывает NiagaraVersionUpgradeHelper::SetEnumInput(NewInputs, WriteParam->Input->InputName, FString(WriteParam->AsBool() ? "Float" : "Off"))
250   Если (UNiagaraPythonScriptModuleInput* WriteParam = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Write Parameter Index 1")))
252     Если (WriteParam->IsLocalValue())
254       Вызывает NiagaraVersionUpgradeHelper::SetEnumInput(NewInputs, WriteParam->Input->InputName, FString(WriteParam->AsBool() ? "Float" : "Off"))
257   Если (UNiagaraPythonScriptModuleInput* WriteParam = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Write Parameter Index 2")))
259     Если (WriteParam->IsLocalValue())
261       Вызывает NiagaraVersionUpgradeHelper::SetEnumInput(NewInputs, WriteParam->Input->InputName, FString(WriteParam->AsBool() ? "Float" : "Off"))
264   Если (UNiagaraPythonScriptModuleInput* WriteParam = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Write Parameter Index 3")))
266     Если (WriteParam->IsLocalValue())
268       Вызывает NiagaraVersionUpgradeHelper::SetEnumInput(NewInputs, WriteParam->Input->InputName, FString(WriteParam->AsBool() ? "Float" : "Off"))
272 Возвращает true
```

<a id="sym-387089"></a>

## UNiagaraVersionUpgrade_CurlNoise::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 275 · function

```
bool UNiagaraVersionUpgrade_CurlNoise::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

AST · строки 275–289

```
278 Если (OldInputs.Version.MajorVersion == 2 && NewInputs.Version.MajorVersion == 3)
280   Если (UNiagaraPythonScriptModuleInput* Remap = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Remap Range")))
282     Если (Remap->AsBool())
284       Вызывает NiagaraVersionUpgradeHelper::SetEnumInput(NewInputs, FName("Remap Output Value"), FString("Uniform"))
288 Возвращает true
```

<a id="sym-387090"></a>

## UNiagaraVersionUpgrade_PartitionParticles::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 291 · function

```
bool UNiagaraVersionUpgrade_PartitionParticles::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

AST · строки 291–305

```
294 Если (OldInputs.Version.MajorVersion == 1 && OldInputs.Version.MinorVersion == 1 && NewInputs.Version.MajorVersion == 2 && NewInputs.Version.MinorVersion == 0)
296   Если (UNiagaraPythonScriptModuleInput* Mode = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Partition Mode")))
298     Если (Mode->IsLocalValue())
300       Вызывает NiagaraVersionUpgradeHelper::SetEnumInputFromInt(NewInputs, Mode->Input->InputName, Mode->AsInt())
304 Возвращает true
```

<a id="sym-387091"></a>

## UNiagaraVersionUpgrade_Grid3DTurbulence::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.cpp, строка 307 · function

```
bool UNiagaraVersionUpgrade_Grid3DTurbulence::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

AST · строки 307–330

```
310 Если (OldInputs.Version.MajorVersion == 6 && NewInputs.Version.MajorVersion == 7)
312   Если (UNiagaraPythonScriptModuleInput* Freq = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Turbulence Frequency")))
314     Объявляет — float FreqValue = Freq->AsFloat();
315     Если (FreqValue != 0)
317       Вызывает NiagaraVersionUpgradeHelper::SetVec3Input(NewInputs, Freq->Input->InputName, FVector(FreqValue))
320   Если (UNiagaraPythonScriptModuleInput* Gain = NiagaraVersionUpgradeHelper::GetOldInput(OldInputs, FName("Turbulence Gain")))
322     Объявляет — float GainValue = Gain->AsFloat();
323     Если (GainValue != 0)
325       Вызывает NiagaraVersionUpgradeHelper::SetVec3Input(NewInputs, Gain->Input->InputName, FVector(GainValue))
329 Возвращает true
```

<a id="sym-387092"></a>

## UNiagaraVersionUpgrade_SampleParticleFromEmitter::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.h, строка 16 · prototype

```
bool UNiagaraVersionUpgrade_SampleParticleFromEmitter::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387087)

<a id="sym-387093"></a>

## UNiagaraVersionUpgrade_DynamicMaterialParameters::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.h, строка 33 · prototype

```
bool UNiagaraVersionUpgrade_DynamicMaterialParameters::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387088)

<a id="sym-387094"></a>

## UNiagaraVersionUpgrade_CurlNoise::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.h, строка 42 · prototype

```
bool UNiagaraVersionUpgrade_CurlNoise::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387089)

<a id="sym-387095"></a>

## UNiagaraVersionUpgrade_PartitionParticles::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.h, строка 51 · prototype

```
bool UNiagaraVersionUpgrade_PartitionParticles::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387090)

<a id="sym-387096"></a>

## UNiagaraVersionUpgrade_Grid3DTurbulence::ConvertScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ScriptUpgrade/NiagaraModuleVersionUpgrades.h, строка 60 · prototype

```
bool UNiagaraVersionUpgrade_Grid3DTurbulence::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387091)

<a id="sym-387097"></a>

## FNiagaraSystemSpawnSection::FNiagaraSystemSpawnSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.cpp, строка 7 · function

```
FNiagaraSystemSpawnSection::FNiagaraSystemSpawnSection(UMovieSceneSection & InSection)
```

AST · строки 7–10

```
8 Инициализирует — : Section(Cast<UMovieSceneNiagaraSystemSpawnSection>(&InSection))
9 Пустое тело функции.
```

<a id="sym-387098"></a>

## FNiagaraSystemSpawnSection::FNiagaraSystemSpawnSection::GetSectionObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.cpp, строка 12 · function

```
UMovieSceneSection * FNiagaraSystemSpawnSection::FNiagaraSystemSpawnSection::GetSectionObject()
```

Возвращает результат Section.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12–15

```
14 Возвращает Section.Get()
```

<a id="sym-387099"></a>

## FNiagaraSystemSpawnSection::OnPaintSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.cpp, строка 17 · function

```
int32 FNiagaraSystemSpawnSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

Возвращает результат InPainter.PaintSectionBackground с аргументами FLinearColor::Red. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает InPainter.PaintSectionBackground(FLinearColor::Red)
```

<a id="sym-387100"></a>

## FNiagaraSystemSpawnSection::GetSectionTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.cpp, строка 22 · function

```
FText FNiagaraSystemSpawnSection::GetSectionTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "NiagaraSystemSpawnSection", "LifeCycleLabel", "Life Cycle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает NSLOCTEXT("NiagaraSystemSpawnSection", "LifeCycleLabel", "Life Cycle")
```

<a id="sym-387101"></a>

## FNiagaraSystemSpawnSection::FNiagaraSystemSpawnSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.h, строка 13 · prototype

```
FNiagaraSystemSpawnSection::FNiagaraSystemSpawnSection(UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-0388.md#sym-387097)

<a id="sym-387102"></a>

## FNiagaraSystemSpawnSection::GetSectionObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.h, строка 16 · prototype

```
UMovieSceneSection * FNiagaraSystemSpawnSection::GetSectionObject()
```

Комментарий исходника

```
~ ISequencerSection interface
```

<a id="sym-387103"></a>

## FNiagaraSystemSpawnSection::OnPaintSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.h, строка 17 · prototype

```
int32 FNiagaraSystemSpawnSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387099)

<a id="sym-387104"></a>

## FNiagaraSystemSpawnSection::GetSectionTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemSpawnSection.h, строка 18 · prototype

```
FText FNiagaraSystemSpawnSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387100)

<a id="sym-387105"></a>

## FNiagaraSystemTrackEditor::CreateTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 25 · function

```
TSharedRef<ISequencerTrackEditor> FNiagaraSystemTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FNiagaraSystemTrackEditor(InSequencer))
```

<a id="sym-387106"></a>

## FNiagaraSystemTrackEditor::FNiagaraSystemTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 30 · function

```
FNiagaraSystemTrackEditor::FNiagaraSystemTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 30–33

```
31 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
32 Пустое тело функции.
```

<a id="sym-387107"></a>

## FNiagaraSystemTrackEditor::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 35 · function

```
FText FNiagaraSystemTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NiagaraSystemTrackEditor_DisplayName", "Niagara System". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("NiagaraSystemTrackEditor_DisplayName", "Niagara System")
```

<a id="sym-387108"></a>

## FNiagaraSystemTrackEditor::MakeSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 40 · function

```
TSharedRef<ISequencerSection> FNiagaraSystemTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 40–44

```
42 Вызывает checkf(SectionObject.GetClass()->IsChildOf<UMovieSceneNiagaraSystemSpawnSection>(), TEXT("Unsupported section."))
43 Возвращает MakeShareable(new FNiagaraSystemSpawnSection(SectionObject))
```

<a id="sym-387109"></a>

## FNiagaraSystemTrackEditor::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 46 · function

```
bool FNiagaraSystemTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 46–49

```
48 Возвращает Type == UMovieSceneNiagaraSystemTrack::StaticClass()
```

<a id="sym-387110"></a>

## HasLifeCycleTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 51 · function

```
bool HasLifeCycleTrack(UMovieScene & MovieScene,FGuid ObjectBinding)
```

AST · строки 51–64

```
53 Если (const FMovieSceneBinding* Binding = MovieScene.FindBinding(ObjectBinding))
55   Перебор — for (const UMovieSceneTrack* Track : Binding->GetTracks())
57     Если (Track->IsA<UMovieSceneNiagaraSystemTrack>())
59       Возвращает true
63 Возвращает false
```

<a id="sym-387111"></a>

## GetAnimatedParameterNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 66 · function

```
void GetAnimatedParameterNames(UMovieScene & MovieScene,FGuid ObjectBinding,TSet<FName> & AnimatedParameterNames)
```

AST · строки 66–79

```
68 Если (const FMovieSceneBinding* Binding = MovieScene.FindBinding(ObjectBinding))
70   Перебор — for (const UMovieSceneTrack* Track : Binding->GetTracks())
72     Объявляет — const UMovieSceneNiagaraParameterTrack* ParameterTrack = Cast<UMovieSceneNiagaraParameterTrack>(Track);
73     Если (ParameterTrack != nullptr)
75       Вызывает AnimatedParameterNames.Add(ParameterTrack->GetParameter().GetName())
```

<a id="sym-387112"></a>

## FNiagaraSystemTrackEditor::BuildObjectBindingTrackMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 81 · function

```
void FNiagaraSystemTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 81–142

```
83 Если (ObjectClass->IsChildOf(UNiagaraComponent::StaticClass()) && HasLifeCycleTrack(*GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectBindings[0]) == false)
85   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNiagaraSystemTrack", "Niagara System Life Cycle Track"), LOCTEXT("AddNiagaraSystemTrackToolTip", "Add a track for controlling niagara system life cycle behavior."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FNiagaraSystemTrackEditor::AddNiagaraSystemTrack, ObjectBindings)) )
93 Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = GetSequencer()->FindBoundObjects(ObjectBindings[0], GetSequencer()->GetFocusedTemplateID());
95 Объявляет — UNiagaraSystem* System = nullptr;
96 Перебор — for (TWeakObjectPtr<UObject> BoundObject : BoundObjects)
98   Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(BoundObject.Get());
99   Если (NiagaraComponent != nullptr)
101     Записывает в System значение NiagaraComponent->GetAsset()
105 Если (System != nullptr)
107   Объявляет — TArray<FNiagaraVariable> ParameterVariables;
108   Вызывает System->GetExposedParameters().GetUserParameters(ParameterVariables)
110   Объявляет — TSet<FName> AnimatedParameterNames;
111   Вызывает GetAnimatedParameterNames(*GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectBindings[0], AnimatedParameterNames)
113   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
115   Объявляет — UNiagaraComponent* NiagaraComponent = BoundObjects.Num() == 1 ? Cast<UNiagaraComponent>(BoundObjects[0].Get()) : nullptr;
116   Перебор — for (const FNiagaraVariable& ParameterVariable : ParameterVariables)
118     Если (ParameterVariable.GetType().IsDataInterface() == false && NiagaraEditorModule.CanCreateParameterTrackForType(*ParameterVariable.GetType().GetScriptStruct()) && AnimatedParameterNames.Contains(ParameterVariable.GetName()) == false)
122       Объявляет — TArray<uint8> DefaultValueData;
123       Вызывает DefaultValueData.AddZeroed(ParameterVariable.GetSizeInBytes())
124       Если (NiagaraComponent != nullptr)
126         Объявляет — const uint8* OverrideParameterData = NiagaraComponent->GetOverrideParameters().GetParameterData(ParameterVariable);
127         Если (OverrideParameterData != nullptr)
129           Вызывает FMemory::Memcpy(DefaultValueData.GetData(), OverrideParameterData, ParameterVariable.GetSizeInBytes())
133       Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("AddNiagaraParameterTrackFormat", "{0} Parameter Track"), FText::FromName(ParameterVariable.GetName())), FText::Format(LOCTEXT("AddNiagaraSystemTrackToolTipFormat", "Add a track for animating the {0} parameter."), FText::FromName(ParameterVariable.GetName())), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FNiagaraSystemTrackEditor::AddNiagaraParameterTrack, ObjectBindings, ParameterVariable, DefaultValueData)) )
```

<a id="sym-387113"></a>

## FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 144 · function

```
TSharedPtr<SWidget> FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

AST · строки 144–197

```
146 Объявляет — using namespace UE::Sequencer;
148 Объявляет — UMovieSceneTrack* Track = nullptr;
149 Если (TViewModelPtr<ITrackExtension> TrackModel = Params.ViewModel->FindAncestorOfType<ITrackExtension>(true))
151   Записывает в Track значение TrackModel->GetTrack()
154 Объявляет — UMovieSceneNiagaraSystemTrack* NiagaraSystemTrack = Cast<UMovieSceneNiagaraSystemTrack>(Track);
155 Если (!NiagaraSystemTrack)
157   Возвращает nullptr
160 Если (ColumnName == FCommonOutlinerNames::Edit)
162   Возвращает SNew(SBox) .HAlign(HAlign_Left) [ SNew(SEnumComboBox, StaticEnum<ENiagaraAgeUpdateMode>()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .CurrentValue_Lambda([NiagaraSystemTrack]() -> int32 { const TArray<UMovieSceneSection*>& Sections = NiagaraSystemTrack->GetAllSections(); UMovieSceneNiagaraSystemSpawnSection* Section = Sections.Num() == 1 ? Cast<UMovieSceneNiagaraSystemSpawnSection>(Sections[0]) : nullptr; return static_cast<int32>(Section ? Section->GetAgeUpdateMode() : ENiagaraAgeUpdateMode::TickDeltaTime); }) .OnEnumSelectionChanged_Lambda([NiagaraSystemTrack](int32 NewSelection, ESelectInfo::Type) { if (NewSelection == INDEX_NONE) { return; } TArray<UMovieSceneSection*> Sections = NiagaraSystemTrack->GetAllSections(); UMovieSceneNiagaraSystemSpawnSection* Section = Sections.Num() == 1 ? Cast<UMovieSceneNiagaraSystemSpawnSection>(Sections[0]) : nullptr; if (Section) { FScopedTransaction Transaction(LOCTEXT("ChangeValue", "Change Value")); Section->Modify(); Section->SetAgeUpdateMode(static_cast<ENiagaraAgeUpdateMode>(NewSelection)); } }) .IsEnabled_Lambda([NiagaraSystemTrack]() -> bool { TArray<UMovieSceneSection*> Sections = NiagaraSystemTrack->GetAllSections(); return Sections.Num() == 1 && Cast<UMovieSceneNiagaraSystemSpawnSection>(Sections[0]); }) ]
196 Возвращает FMovieSceneTrackEditor::BuildOutlinerColumnWidget(Params, ColumnName)
```

<a id="sym-387114"></a>

## FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget::__anonc41da3170102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 168 · function

```
int32 FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget::__anonc41da3170102()
```

Лямбда AST · строки 168–172

```
167 Захват лямбды — [NiagaraSystemTrack]
169 Объявляет — const TArray<UMovieSceneSection*>& Sections = NiagaraSystemTrack->GetAllSections();
170 Объявляет — UMovieSceneNiagaraSystemSpawnSection* Section = Sections.Num() == 1 ? Cast<UMovieSceneNiagaraSystemSpawnSection>(Sections[0]) : nullptr;
171 Возвращает static_cast<int32>(Section ? Section->GetAgeUpdateMode() : ENiagaraAgeUpdateMode::TickDeltaTime)
```

<a id="sym-387115"></a>

## FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget::__anonc41da3170202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 174 · function

```
FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget::__anonc41da3170202(int32 NewSelection, ESelectInfo::Type)
```

Лямбда AST · строки 174–188

```
173 Захват лямбды — [NiagaraSystemTrack]
175 Если (NewSelection == INDEX_NONE)
177   Завершает вызов без значения
180 Объявляет — TArray<UMovieSceneSection*> Sections = NiagaraSystemTrack->GetAllSections();
181 Объявляет — UMovieSceneNiagaraSystemSpawnSection* Section = Sections.Num() == 1 ? Cast<UMovieSceneNiagaraSystemSpawnSection>(Sections[0]) : nullptr;
182 Если (Section)
184   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeValue", "Change Value"));
185   Вызывает Section->Modify()
186   Вызывает Section->SetAgeUpdateMode(static_cast<ENiagaraAgeUpdateMode>(NewSelection))
```

<a id="sym-387116"></a>

## FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget::__anonc41da3170302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 190 · function

```
bool FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget::__anonc41da3170302()
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [NiagaraSystemTrack]
191 Объявляет — TArray<UMovieSceneSection*> Sections = NiagaraSystemTrack->GetAllSections();
192 Возвращает Sections.Num() == 1 && Cast<UMovieSceneNiagaraSystemSpawnSection>(Sections[0])
```

<a id="sym-387117"></a>

## FNiagaraSystemTrackEditor::AddDefaultSystemTracks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 199 · function

```
void FNiagaraSystemTrackEditor::AddDefaultSystemTracks(const AActor & SourceActor,const FGuid & Binding,TSharedPtr<ISequencer> Sequencer)
```

AST · строки 199–262

```
201 Объявляет — ENiagaraAddDefaultsTrackMode TrackMode = GetDefault<UNiagaraEditorSettings>()->DefaultsSequencerSubtracks;
202 Если (!SourceActor.IsA<ANiagaraActor>() || TrackMode == ENiagaraAddDefaultsTrackMode::NoSubtracks)
204   Завершает вызов без значения
207 Объявляет — const ANiagaraActor* NiagaraActor = Cast<ANiagaraActor>(&SourceActor);
208 Объявляет — UNiagaraComponent* NiagaraComponent = NiagaraActor->GetNiagaraComponent();
209 Если (NiagaraComponent && NiagaraComponent->GetAsset())
211   Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
212   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
213   Объявляет — FGuid ComponentBinding = Sequencer->GetHandleToObject(NiagaraComponent);
215   Если (MovieScene->FindSpawnable(Binding))
218     Завершает вызов без значения
221   Если (TrackMode == ENiagaraAddDefaultsTrackMode::ComponentTrackOnly)
223     Объявляет — FMovieScenePossessable* BoundComponent = MovieScene->FindPossessable(ComponentBinding);
224     Если (!BoundComponent)
226       Вызывает Sequence->CreatePossessable(NiagaraComponent)
229   Иначе
229     Если (TrackMode == ENiagaraAddDefaultsTrackMode::LifecycleTrack)
231       Объявляет — UClass* TrackClass = UMovieSceneNiagaraSystemTrack::StaticClass();
232       Объявляет — UMovieSceneTrack* NewTrack = MovieScene->FindTrack(TrackClass, ComponentBinding);
233       Если (!NewTrack)
235         Объявляет — UNiagaraSystem* System = NiagaraComponent->GetAsset();
237         Объявляет — UMovieSceneNiagaraSystemTrack* NiagaraSystemTrack = MovieScene->AddTrack<UMovieSceneNiagaraSystemTrack>(ComponentBinding);
238         Вызывает NiagaraSystemTrack->SetDisplayName(LOCTEXT("SystemLifeCycleTrackName", "System Life Cycle"))
239         Объявляет — UMovieSceneNiagaraSystemSpawnSection* SpawnSection = NewObject<UMovieSceneNiagaraSystemSpawnSection>(NiagaraSystemTrack, NAME_None, RF_Transactional);
241         Объявляет — FFrameRate FrameResolution = MovieScene->GetTickResolution();
242         Объявляет — FFrameTime SpawnSectionStartTime = Sequencer->GetLocalTime().ConvertTo(FrameResolution);
243         Объявляет — FFrameTime SpawnSectionDuration;
245         Объявляет — UNiagaraSystemEditorData* SystemEditorData = Cast<UNiagaraSystemEditorData>(System->GetEditorData());
246         Если (SystemEditorData != nullptr && SystemEditorData->GetPlaybackRange().HasLowerBound() && SystemEditorData->GetPlaybackRange().HasUpperBound())
248           Записывает в SpawnSectionDuration значение FrameResolution.AsFrameTime(SystemEditorData->GetPlaybackRange().Size<float>())
250         Иначе
252           Записывает в SpawnSectionDuration значение FrameResolution.AsFrameTime(5.0)
255         Вызывает SpawnSection->SetRange(TRange<FFrameNumber>( SpawnSectionStartTime.RoundToFrame(), (SpawnSectionStartTime + SpawnSectionDuration).RoundToFrame()))
258         Вызывает NiagaraSystemTrack->AddSection(*SpawnSection)
```

<a id="sym-387118"></a>

## FNiagaraSystemTrackEditor::AddNiagaraSystemTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 264 · function

```
void FNiagaraSystemTrackEditor::AddNiagaraSystemTrack(TArray<FGuid> ObjectBindings)
```

AST · строки 264–317

```
266 Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
267 Если (MovieScene->IsReadOnly())
269   Завершает вызов без значения
272 Объявляет — FScopedTransaction AddTrackTransaction(LOCTEXT("AddNiagaraSystemLifeCycleTrackTransaction", "Add Niagara System Life Cycle Track"));
273 Вызывает MovieScene->Modify()
275 Перебор — for (FGuid ObjectBinding : ObjectBindings)
277   Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = GetSequencer()->FindBoundObjects(ObjectBinding, GetSequencer()->GetFocusedTemplateID());
279   Объявляет — UNiagaraSystem* System = nullptr;
280   Перебор — for (TWeakObjectPtr<UObject> BoundObject : BoundObjects)
282     Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(BoundObject.Get());
283     Если (NiagaraComponent != nullptr)
285       Записывает в System значение NiagaraComponent->GetAsset()
289   Если (System != nullptr)
291     Объявляет — UMovieSceneNiagaraSystemTrack* NiagaraSystemTrack = MovieScene->AddTrack<UMovieSceneNiagaraSystemTrack>(ObjectBinding);
292     Вызывает NiagaraSystemTrack->SetDisplayName(LOCTEXT("SystemLifeCycleTrackName", "System Life Cycle"))
293     Объявляет — UMovieSceneNiagaraSystemSpawnSection* SpawnSection = NewObject<UMovieSceneNiagaraSystemSpawnSection>(NiagaraSystemTrack, NAME_None, RF_Transactional);
295     Объявляет — FFrameRate FrameResolution = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene()->GetTickResolution();
296     Объявляет — FFrameTime SpawnSectionStartTime = GetSequencer()->GetLocalTime().ConvertTo(FrameResolution);
297     Объявляет — FFrameTime SpawnSectionDuration;
299     Объявляет — UNiagaraSystemEditorData* SystemEditorData = Cast<UNiagaraSystemEditorData>(System->GetEditorData());
300     Если (SystemEditorData != nullptr && SystemEditorData->GetPlaybackRange().HasLowerBound() && SystemEditorData->GetPlaybackRange().HasUpperBound())
302       Записывает в SpawnSectionDuration значение FrameResolution.AsFrameTime(SystemEditorData->GetPlaybackRange().Size<float>())
304     Иначе
306       Записывает в SpawnSectionDuration значение FrameResolution.AsFrameTime(5.0)
309     Вызывает SpawnSection->SetRange(TRange<FFrameNumber>( SpawnSectionStartTime.RoundToFrame(), (SpawnSectionStartTime + SpawnSectionDuration).RoundToFrame()))
312     Вызывает NiagaraSystemTrack->AddSection(*SpawnSection)
316 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-387119"></a>

## FNiagaraSystemTrackEditor::AddNiagaraParameterTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.cpp, строка 319 · function

```
void FNiagaraSystemTrackEditor::AddNiagaraParameterTrack(TArray<FGuid> ObjectBindings,FNiagaraVariable Parameter,TArray<uint8> DefaultValueData)
```

AST · строки 319–349

```
321 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
322 Если (NiagaraEditorModule.CanCreateParameterTrackForType(*Parameter.GetType().GetScriptStruct()))
324   Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
325   Если (MovieScene->IsReadOnly())
327     Завершает вызов без значения
330   Объявляет — FScopedTransaction AddTrackTransaction(LOCTEXT("AddNiagaraParameterTrackTransaction", "Add Niagara Parameter Track"));
331   Вызывает MovieScene->Modify()
333   Перебор — for (FGuid ObjectBinding : ObjectBindings)
335     Объявляет — UMovieSceneNiagaraParameterTrack* ParameterTrack = NiagaraEditorModule.CreateParameterTrackForType(*Parameter.GetType().GetScriptStruct(), Parameter);
336     Вызывает MovieScene->AddGivenTrack(ParameterTrack, ObjectBinding)
338     Вызывает ParameterTrack->SetParameter(Parameter)
339     Вызывает ParameterTrack->SetDisplayName(FText::FromName(Parameter.GetName()))
341     Объявляет — UMovieSceneSection* ParameterSection = ParameterTrack->CreateNewSection();
342     Вызывает ParameterTrack->SetSectionChannelDefaults(ParameterSection, DefaultValueData)
343     Вызывает ParameterSection->SetRange(TRange<FFrameNumber>::All())
344     Вызывает ParameterTrack->AddSection(*ParameterSection)
347   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-387120"></a>

## FNiagaraSystemParameterTrackEditor::CreateTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 14 · function

```
TSharedRef<ISequencerTrackEditor> FNiagaraSystemParameterTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FNiagaraSystemParameterTrackEditor<MovieSceneTrackType, MovieSceneSectionType>(InSequencer))
```

<a id="sym-387121"></a>

## FNiagaraSystemParameterTrackEditor::FNiagaraSystemParameterTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 20 · function

```
FNiagaraSystemParameterTrackEditor::FNiagaraSystemParameterTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 20–23

```
21 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
22 Пустое тело функции.
```

<a id="sym-387122"></a>

## FNiagaraSystemParameterTrackEditor::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 25 · function

```
FText FNiagaraSystemParameterTrackEditor::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "Sequencer", "NiagaraSystemParameterTrackEditor_DisplayName", "Niagara System Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает NSLOCTEXT("Sequencer", "NiagaraSystemParameterTrackEditor_DisplayName", "Niagara System Parameter")
```

<a id="sym-387123"></a>

## FNiagaraSystemParameterTrackEditor::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 30 · function

```
bool FNiagaraSystemParameterTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 30–33

```
32 Возвращает Type == MovieSceneTrackType::StaticClass()
```

<a id="sym-387124"></a>

## FNiagaraSystemTrackEditor::CreateTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 39 · prototype

```
TSharedRef<ISequencerTrackEditor> FNiagaraSystemTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0388.md#sym-387105)

<a id="sym-387125"></a>

## FNiagaraSystemTrackEditor::AddDefaultSystemTracks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 40 · prototype

```
void FNiagaraSystemTrackEditor::AddDefaultSystemTracks(const AActor & SourceActor,const FGuid & Binding,TSharedPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0388.md#sym-387117)

<a id="sym-387126"></a>

## FNiagaraSystemTrackEditor::FNiagaraSystemTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 43 · prototype

```
FNiagaraSystemTrackEditor::FNiagaraSystemTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0388.md#sym-387106)

<a id="sym-387127"></a>

## FNiagaraSystemTrackEditor::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 46 · prototype

```
FText FNiagaraSystemTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387107)

Комментарий исходника

```
~ ISequencerTrackEditor interface
```

<a id="sym-387128"></a>

## FNiagaraSystemTrackEditor::MakeSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 47 · prototype

```
TSharedRef<ISequencerSection> FNiagaraSystemTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0388.md#sym-387108)

<a id="sym-387129"></a>

## FNiagaraSystemTrackEditor::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 48 · prototype

```
bool FNiagaraSystemTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387109)

<a id="sym-387130"></a>

## FNiagaraSystemTrackEditor::BuildObjectBindingTrackMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 49 · prototype

```
void FNiagaraSystemTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0388.md#sym-387112)

<a id="sym-387131"></a>

## FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 50 · prototype

```
TSharedPtr<SWidget> FNiagaraSystemTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387113)

<a id="sym-387132"></a>

## FNiagaraSystemTrackEditor::AddNiagaraSystemTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 53 · prototype

```
void FNiagaraSystemTrackEditor::AddNiagaraSystemTrack(TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-0388.md#sym-387118)

<a id="sym-387133"></a>

## FNiagaraSystemTrackEditor::AddNiagaraParameterTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/LevelSequence/NiagaraSystemTrackEditor.h, строка 54 · prototype

```
void FNiagaraSystemTrackEditor::AddNiagaraParameterTrack(TArray<FGuid> ObjectBindings,FNiagaraVariable Parameter,TArray<uint8> DefaultValue)
```

[Разбор связанной реализации](symbols-0388.md#sym-387119)

<a id="sym-387134"></a>

## FNiagaraInvalidSequencerSection::GetSectionObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 29 · function

```
UMovieSceneSection * FNiagaraInvalidSequencerSection::GetSectionObject()
```

AST · строки 29–33

```
31 Вызывает unimplemented()
32 Возвращает nullptr
```

<a id="sym-387135"></a>

## FNiagaraInvalidSequencerSection::OnPaintSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 35 · function

```
int32 FNiagaraInvalidSequencerSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 35–39

```
37 Вызывает unimplemented()
38 Возвращает InPainter.LayerId
```

<a id="sym-387136"></a>

## UMovieSceneNiagaraEmitterSectionBase::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 42 · function

```
void UMovieSceneNiagaraEmitterSectionBase::Initialize(FNiagaraSystemViewModel & InSystemViewModel,TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

AST · строки 42–47

```
44 Вызывает ClearFlags(RF_Transactional)
45 Записывает в SystemViewModel значение &InSystemViewModel
46 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
```

<a id="sym-387137"></a>

## UMovieSceneNiagaraEmitterSectionBase::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 49 · function

```
FNiagaraSystemViewModel & UMovieSceneNiagaraEmitterSectionBase::GetSystemViewModel() const
```

Границы Ctags · строки 49–52

```
51 Возвращает *SystemViewModel
```

<a id="sym-387138"></a>

## UMovieSceneNiagaraEmitterSectionBase::GetEmitterHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 54 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> UMovieSceneNiagaraEmitterSectionBase::GetEmitterHandleViewModel() const
```

Возвращает результат EmitterHandleViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает EmitterHandleViewModel.Pin()
```

<a id="sym-387139"></a>

## UMovieSceneNiagaraEmitterSectionBase::GetInstanceName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 59 · function

```
FName UMovieSceneNiagaraEmitterSectionBase::GetInstanceName() const
```

AST · строки 59–62

```
61 Возвращает InstanceName
```

<a id="sym-387140"></a>

## UMovieSceneNiagaraEmitterSectionBase::SetInstanceName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 64 · function

```
void UMovieSceneNiagaraEmitterSectionBase::SetInstanceName(FName InInstanceName)
```

Выполняет присваивание InstanceName из InInstanceName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в InstanceName значение InInstanceName
```

<a id="sym-387141"></a>

## UMovieSceneNiagaraEmitterSectionBase::MakeInvalidSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 69 · function

```
TSharedRef<ISequencerSection> UMovieSceneNiagaraEmitterSectionBase::MakeInvalidSectionInterface()
```

AST · строки 69–73

```
71 Вызывает checkf(false, TEXT("Invalid section interface can't be used."))
72 Возвращает MakeShared<FNiagaraInvalidSequencerSection>()
```

<a id="sym-387142"></a>

## UMovieSceneNiagaraEmitterTrack::UMovieSceneNiagaraEmitterTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 75 · function

```
UMovieSceneNiagaraEmitterTrack::UMovieSceneNiagaraEmitterTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 75–79

```
76 Инициализирует — : Super(ObjectInitializer), SystemViewModel(nullptr)
78 Записывает в bSectionsWereModified значение false
```

<a id="sym-387143"></a>

## UMovieSceneNiagaraEmitterTrack::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 81 · function

```
void UMovieSceneNiagaraEmitterTrack::Initialize(FNiagaraSystemViewModel & InSystemViewModel,TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel,const FFrameRate & InFrameResolution)
```

AST · строки 81–94

```
83 Вызывает ClearFlags(RF_Transactional)
84 Записывает в SystemViewModel значение &InSystemViewModel
85 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
86 Вызывает SetDisplayName(InEmitterHandleViewModel->GetNameText())
87 Записывает в EmitterHandleId значение InEmitterHandleViewModel->GetId()
88 Записывает в SystemPath значение SystemViewModel->GetSystem().GetPathName()
89 Вызывает SetColorTint(FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.NiagaraSequence.DefaultTrackColor").ToFColor(true))
90 Вызывает CreateSections(InFrameResolution)
93 Вызывает SystemViewModel->GetScalabilityViewModel()->OnScalabilityModeChanged().AddUObject(this, &UMovieSceneNiagaraEmitterTrack::RestoreDefaultTrackColor)
```

<a id="sym-387144"></a>

## UMovieSceneNiagaraEmitterTrack::~UMovieSceneNiagaraEmitterTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 96 · function

```
UMovieSceneNiagaraEmitterTrack::~UMovieSceneNiagaraEmitterTrack()
```

AST · строки 96–99

```
97 Пустое тело функции.
```

<a id="sym-387145"></a>

## UMovieSceneNiagaraEmitterTrack::CanRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 101 · function

```
bool UMovieSceneNiagaraEmitterTrack::CanRename() const
```

AST · строки 101–108

```
103 Если (SystemViewModel && SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
105   Возвращает true
107 Возвращает false
```

<a id="sym-387146"></a>

## UMovieSceneNiagaraEmitterTrack::ValidateDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 110 · function

```
bool UMovieSceneNiagaraEmitterTrack::ValidateDisplayName(const FText & NewDisplayName,FText & OutErrorMessage) const
```

AST · строки 110–113

```
112 Возвращает EmitterHandleViewModel.Pin()->VerifyNameTextChanged(NewDisplayName, OutErrorMessage)
```

<a id="sym-387147"></a>

## UMovieSceneNiagaraEmitterTrack::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 115 · function

```
FNiagaraSystemViewModel & UMovieSceneNiagaraEmitterTrack::GetSystemViewModel() const
```

Границы Ctags · строки 115–118

```
117 Возвращает *SystemViewModel
```

<a id="sym-387148"></a>

## UMovieSceneNiagaraEmitterTrack::GetEmitterHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 120 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> UMovieSceneNiagaraEmitterTrack::GetEmitterHandleViewModel() const
```

Возвращает результат EmitterHandleViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает EmitterHandleViewModel.Pin()
```

<a id="sym-387149"></a>

## UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterGraphChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 125 · function

```
void UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterGraphChange(const FFrameRate & InFrameResolution)
```

AST · строки 125–130

```
127 Вызывает SetDisplayName(EmitterHandleViewModel.Pin()->GetNameText())
128 Вызывает Sections.Empty()
129 Вызывает CreateSections(InFrameResolution)
```

<a id="sym-387150"></a>

## UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterParameterChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 132 · function

```
void UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterParameterChange(const FFrameRate & InFrameResolution)
```

AST · строки 132–139

```
134 Перебор — for (UMovieSceneSection* Section : Sections)
136   Вызывает CastChecked<UMovieSceneNiagaraEmitterSectionBase>(Section)->UpdateSectionFromModules(InFrameResolution)
137   Вызывает Section->SetIsActive(EmitterHandleViewModel.Pin()->GetIsEnabled())
```

<a id="sym-387151"></a>

## UMovieSceneNiagaraEmitterTrack::UpdateEmitterHandleFromTrackChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 141 · function

```
void UMovieSceneNiagaraEmitterTrack::UpdateEmitterHandleFromTrackChange(const FFrameRate & InFrameResolution)
```

AST · строки 141–173

```
143 Если (Sections.Num() > 0)
145   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModelPinned = EmitterHandleViewModel.Pin();
146   Вызывает checkf(EmitterHandleViewModelPinned.IsValid(), TEXT("Emitter handle view model is invalid while it's track is still active."))
148   Объявляет — TOptional<bool> SectionsActive = Sections[0]->IsActive();
149   Перебор — for (UMovieSceneSection* Section : Sections)
151     Вызывает CastChecked<UMovieSceneNiagaraEmitterSectionBase>(Section)->UpdateModulesFromSection(InFrameResolution)
152     Если (SectionsActive.IsSet() && Section->IsActive() != SectionsActive.GetValue())
154       Вызывает SectionsActive.Reset()
158   Если (SectionsActive.IsSet())
160     Вызывает EmitterHandleViewModelPinned->SetIsEnabled(SectionsActive.GetValue())
162   Иначе
166     Вызывает EmitterHandleViewModelPinned->SetIsEnabled(!EmitterHandleViewModelPinned->GetIsEnabled())
167     Перебор — for (UMovieSceneSection* Section : Sections)
169       Вызывает Section->SetIsActive(EmitterHandleViewModelPinned->GetIsEnabled())
```

<a id="sym-387152"></a>

## UMovieSceneNiagaraEmitterTrack::GetSectionsWereModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 175 · function

```
bool UMovieSceneNiagaraEmitterTrack::GetSectionsWereModified() const
```

AST · строки 175–178

```
177 Возвращает bSectionsWereModified
```

<a id="sym-387153"></a>

## UMovieSceneNiagaraEmitterTrack::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 180 · function

```
void UMovieSceneNiagaraEmitterTrack::Tick(float DeltaTime)
```

AST · строки 180–201

```
182 Если (!HasAnyFlags(RF_ClassDefaultObject) && bScalabilityModeActive)
184   Объявляет — bool bIsAllowedByScalability = false;
186   Если (TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterViewModel = EmitterHandleViewModel.Pin())
188     Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterViewModel->GetEmitterHandle();
189     Записывает в bIsAllowedByScalability значение EmitterHandle ? EmitterHandle->IsAllowedByScalability() : false
192   Если (bIsAllowedByScalability)
194     Вызывает SetColorTint(FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.SystemOverview.ExcludedFromScalability").ToFColor(true))
196   Иначе
198     Вызывает SetColorTint(FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.NiagaraSequence.DefaultTrackColor").ToFColor(true))
```

<a id="sym-387154"></a>

## UMovieSceneNiagaraEmitterTrack::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 203 · function

```
TStatId UMovieSceneNiagaraEmitterTrack::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает TStatId()
```

<a id="sym-387155"></a>

## UMovieSceneNiagaraEmitterTrack::HasSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 208 · function

```
bool UMovieSceneNiagaraEmitterTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает Sections.Contains(&Section)
```

<a id="sym-387156"></a>

## UMovieSceneNiagaraEmitterTrack::AddSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 213 · function

```
void UMovieSceneNiagaraEmitterTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 213–217

```
215 Вызывает Sections.Add(&Section)
216 Записывает в bSectionsWereModified значение true
```

<a id="sym-387157"></a>

## UMovieSceneNiagaraEmitterTrack::CreateNewSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 219 · function

```
UMovieSceneSection * UMovieSceneNiagaraEmitterTrack::CreateNewSection()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 219–222

```
221 Возвращает nullptr
```

<a id="sym-387158"></a>

## UMovieSceneNiagaraEmitterTrack::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 224 · function

```
bool UMovieSceneNiagaraEmitterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 224–227

```
226 Возвращает SectionClass == UMovieSceneNiagaraEmitterSection::StaticClass()
```

<a id="sym-387159"></a>

## UMovieSceneNiagaraEmitterTrack::RemoveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 229 · function

```
void UMovieSceneNiagaraEmitterTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 229–233

```
231 Вызывает Sections.Remove(&Section)
232 Записывает в bSectionsWereModified значение true
```

<a id="sym-387160"></a>

## UMovieSceneNiagaraEmitterTrack::RemoveSectionAt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 235 · function

```
void UMovieSceneNiagaraEmitterTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 235–239

```
237 Вызывает Sections.RemoveAt(SectionIndex)
238 Записывает в bSectionsWereModified значение true
```

<a id="sym-387161"></a>

## UMovieSceneNiagaraEmitterTrack::IsEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 241 · function

```
bool UMovieSceneNiagaraEmitterTrack::IsEmpty() const
```

AST · строки 241–244

```
243 Возвращает Sections.Num() == 0
```

<a id="sym-387162"></a>

## UMovieSceneNiagaraEmitterTrack::GetAllSections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 246 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneNiagaraEmitterTrack::GetAllSections() const
```

Границы Ctags · строки 246–249

```
248 Возвращает Sections
```

<a id="sym-387163"></a>

## UMovieSceneNiagaraEmitterTrack::SupportsMultipleRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 251 · function

```
bool UMovieSceneNiagaraEmitterTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–254

```
253 Возвращает true
```

<a id="sym-387164"></a>

## UMovieSceneNiagaraEmitterTrack::GetEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 256 · function

```
FGuid UMovieSceneNiagaraEmitterTrack::GetEmitterHandleId() const
```

AST · строки 256–259

```
258 Возвращает EmitterHandleId
```

<a id="sym-387165"></a>

## UMovieSceneNiagaraEmitterTrack::GetSystemPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 261 · function

```
const FString & UMovieSceneNiagaraEmitterTrack::GetSystemPath() const
```

Границы Ctags · строки 261–264

```
263 Возвращает SystemPath
```

<a id="sym-387166"></a>

## UMovieSceneNiagaraEmitterTrack::GetSectionInitializationErrors

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 266 · function

```
const TArray<FText> & UMovieSceneNiagaraEmitterTrack::GetSectionInitializationErrors() const
```

Границы Ctags · строки 266–269

```
268 Возвращает SectionInitializationErrors
```

<a id="sym-387167"></a>

## UMovieSceneNiagaraEmitterTrack::CreateSections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 271 · function

```
void UMovieSceneNiagaraEmitterTrack::CreateSections(const FFrameRate & InFrameResolution)
```

AST · строки 271–341

```
273 Вызывает SectionInitializationErrors.Empty()
275 Объявляет — const FVersionedNiagaraEmitterData* EmitterData = GetEmitterHandleViewModel()->GetEmitterHandle()->GetEmitterData();
276 Если (EmitterData == nullptr)
278   Завершает вызов без значения
281 Объявляет — UNiagaraScript* EmitterUpdateScript = EmitterData->GetScript(ENiagaraScriptUsage::EmitterUpdateScript, FGuid());
282 Объявляет — UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(EmitterUpdateScript->GetLatestSource());
283 Объявляет — UNiagaraNodeOutput* OutputNode = ScriptSource->NodeGraph->FindOutputNode(ENiagaraScriptUsage::EmitterUpdateScript);
285 Объявляет — TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> StackGroups;
286 Вызывает FNiagaraStackGraphUtilities::GetStackNodeGroups(*OutputNode, StackGroups)
287 Перебор — for (FNiagaraStackGraphUtilities::FStackNodeGroup& StackGroup : StackGroups)
289   Объявляет — UNiagaraNodeFunctionCall* FunctionNode = Cast<UNiagaraNodeFunctionCall>(StackGroup.EndNode);
290   Если (FunctionNode != nullptr && FunctionNode->FunctionScript != nullptr)
292     Если (FString* SectionClassName = FunctionNode->GetScriptData()->ScriptMetaData.Find("NiagaraTimelineSectionClass"))
294       Если (UClass* SectionClass = FindFirstObject<UClass>(**SectionClassName, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous))
296         Объявляет — UMovieSceneNiagaraEmitterSectionBase* EmitterSection = nullptr;
297         Объявляет — bool bSectionCreated = false;
299         Объявляет — TObjectPtr<UMovieSceneSection>* SharedEmitterSection = Sections.FindByPredicate([=](UMovieSceneSection* Section) { return Section->IsA(SectionClass); });
300         Если (SharedEmitterSection != nullptr)
302           Записывает в EmitterSection значение CastChecked<UMovieSceneNiagaraEmitterSectionBase>(*SharedEmitterSection)
305         Если (EmitterSection == nullptr)
307           Записывает в EmitterSection значение NewObject<UMovieSceneNiagaraEmitterSectionBase>(this, SectionClass, NAME_None, RF_Transient)
308           Вызывает EmitterSection->Initialize(*SystemViewModel, EmitterHandleViewModel.Pin().ToSharedRef())
309           Записывает в bSectionCreated значение true
312         Объявляет — FText AddError;
313         Если (EmitterSection->TryAddModule(*FunctionNode, AddError))
315           Если (bSectionCreated)
317             Вызывает EmitterSection->SetRowIndex(Sections.Num())
318             Вызывает Sections.Add(EmitterSection)
321         Иначе
323           Объявляет — FText SectionInitializationError = FText::Format(LOCTEXT("AddModuleErrorFormat", "Failed to add module {0} to section of type {1}.\nMessage: {2}"), FText::FromString(FunctionNode->GetFunctionName()), FText::FromString(*SectionClassName), AddError);
325           Вызывает SectionInitializationErrors.Add(SectionInitializationError)
328       Иначе
330         Вызывает SectionInitializationErrors.Add( FText::Format(LOCTEXT("SectionClassNotFoundErrorFormat", "Module script {0} tried to use {1} as it's timeline section class, but it could not be found."), FText::FromString(FunctionNode->FunctionScript->GetPathName()), FText::FromString(*SectionClassName)))
339 Вызывает UpdateTrackFromEmitterParameterChange(InFrameResolution)
340 Записывает в bSectionsWereModified значение false
```

<a id="sym-387168"></a>

## UMovieSceneNiagaraEmitterTrack::CreateSections::__anon7edf8d4e0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 299 · function

```
UMovieSceneNiagaraEmitterTrack::CreateSections::__anon7edf8d4e0102(UMovieSceneSection* Section)
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [=]
299 Возвращает Section->IsA(SectionClass)
```

<a id="sym-387169"></a>

## UMovieSceneNiagaraEmitterTrack::RestoreDefaultTrackColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.cpp, строка 343 · function

```
void UMovieSceneNiagaraEmitterTrack::RestoreDefaultTrackColor(bool bScalabilityModeActivated)
```

AST · строки 343–351

```
345 Записывает в bScalabilityModeActive значение bScalabilityModeActivated
347 Если (bScalabilityModeActive == false)
349   Вызывает SetColorTint(FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.NiagaraSequence.DefaultTrackColor").ToFColor(true))
```

<a id="sym-387170"></a>

## UMovieSceneNiagaraEmitterSectionBase::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 22 · prototype

```
void UMovieSceneNiagaraEmitterSectionBase::Initialize(FNiagaraSystemViewModel & InSystemViewModel,TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0388.md#sym-387136)

<a id="sym-387171"></a>

## UMovieSceneNiagaraEmitterSectionBase::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 24 · prototype

```
FNiagaraSystemViewModel & UMovieSceneNiagaraEmitterSectionBase::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387137)

<a id="sym-387172"></a>

## UMovieSceneNiagaraEmitterSectionBase::GetEmitterHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 26 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> UMovieSceneNiagaraEmitterSectionBase::GetEmitterHandleViewModel() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387138)

<a id="sym-387173"></a>

## UMovieSceneNiagaraEmitterSectionBase::GetInstanceName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 28 · prototype

```
FName UMovieSceneNiagaraEmitterSectionBase::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387139)

<a id="sym-387174"></a>

## UMovieSceneNiagaraEmitterSectionBase::SetInstanceName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 30 · prototype

```
void UMovieSceneNiagaraEmitterSectionBase::SetInstanceName(FName InInstanceName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387140)

<a id="sym-387175"></a>

## UMovieSceneNiagaraEmitterSectionBase::TryAddModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 32 · prototype

```
bool UMovieSceneNiagaraEmitterSectionBase::TryAddModule(UNiagaraNodeFunctionCall & InModule,FText & OutErrorMessage)
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-387176"></a>

## UMovieSceneNiagaraEmitterSectionBase::UpdateSectionFromModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 34 · prototype

```
void UMovieSceneNiagaraEmitterSectionBase::UpdateSectionFromModules(const FFrameRate & InFrameResolution)
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-387177"></a>

## UMovieSceneNiagaraEmitterSectionBase::UpdateModulesFromSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 36 · prototype

```
void UMovieSceneNiagaraEmitterSectionBase::UpdateModulesFromSection(const FFrameRate & InFrameResolution)
```

Явное объявление · строки 36–36

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-387178"></a>

## UMovieSceneNiagaraEmitterSectionBase::MakeSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 38 · prototype

```
TSharedRef<ISequencerSection> UMovieSceneNiagaraEmitterSectionBase::MakeSectionInterface()
```

Явное объявление · строки 38–38

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-387179"></a>

## UMovieSceneNiagaraEmitterSectionBase::MakeInvalidSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 41 · prototype

```
TSharedRef<ISequencerSection> UMovieSceneNiagaraEmitterSectionBase::MakeInvalidSectionInterface()
```

[Разбор связанной реализации](symbols-0388.md#sym-387141)

<a id="sym-387180"></a>

## UMovieSceneNiagaraEmitterTrack::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 60 · prototype

```
void UMovieSceneNiagaraEmitterTrack::Initialize(FNiagaraSystemViewModel & SystemViewModel,TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel,const FFrameRate & InFrameResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387143)

<a id="sym-387181"></a>

## UMovieSceneNiagaraEmitterTrack::~UMovieSceneNiagaraEmitterTrack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 61 · prototype

```
UMovieSceneNiagaraEmitterTrack::~UMovieSceneNiagaraEmitterTrack()
```

[Разбор связанной реализации](symbols-0388.md#sym-387144)

<a id="sym-387182"></a>

## UMovieSceneNiagaraEmitterTrack::CanRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 63 · prototype

```
bool UMovieSceneNiagaraEmitterTrack::CanRename() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387145)

<a id="sym-387183"></a>

## UMovieSceneNiagaraEmitterTrack::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 65 · prototype

```
FNiagaraSystemViewModel & UMovieSceneNiagaraEmitterTrack::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387147)

<a id="sym-387184"></a>

## UMovieSceneNiagaraEmitterTrack::GetEmitterHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 67 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> UMovieSceneNiagaraEmitterTrack::GetEmitterHandleViewModel() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387148)

<a id="sym-387185"></a>

## UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterGraphChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 69 · prototype

```
void UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterGraphChange(const FFrameRate & InFrameResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387149)

<a id="sym-387186"></a>

## UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterParameterChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 71 · prototype

```
void UMovieSceneNiagaraEmitterTrack::UpdateTrackFromEmitterParameterChange(const FFrameRate & InFrameResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387150)

<a id="sym-387187"></a>

## UMovieSceneNiagaraEmitterTrack::UpdateEmitterHandleFromTrackChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 73 · prototype

```
void UMovieSceneNiagaraEmitterTrack::UpdateEmitterHandleFromTrackChange(const FFrameRate & InFrameResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387151)

<a id="sym-387188"></a>

## UMovieSceneNiagaraEmitterTrack::GetSectionsWereModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 75 · prototype

```
bool UMovieSceneNiagaraEmitterTrack::GetSectionsWereModified() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387152)

<a id="sym-387189"></a>

## UMovieSceneNiagaraEmitterTrack::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 78 · prototype

```
void UMovieSceneNiagaraEmitterTrack::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0388.md#sym-387153)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-387190"></a>

## UMovieSceneNiagaraEmitterTrack::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 79 · prototype

```
TStatId UMovieSceneNiagaraEmitterTrack::GetStatId() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387154)

<a id="sym-387191"></a>

## UMovieSceneNiagaraEmitterTrack::RemoveAllAnimationData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 82 · function

```
void UMovieSceneNiagaraEmitterTrack::RemoveAllAnimationData()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-387192"></a>

## UMovieSceneNiagaraEmitterTrack::HasSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 83 · prototype

```
bool UMovieSceneNiagaraEmitterTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387155)

<a id="sym-387193"></a>

## UMovieSceneNiagaraEmitterTrack::AddSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 84 · prototype

```
void UMovieSceneNiagaraEmitterTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0388.md#sym-387156)

<a id="sym-387194"></a>

## UMovieSceneNiagaraEmitterTrack::CreateNewSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 85 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraEmitterTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0388.md#sym-387157)

<a id="sym-387195"></a>

## UMovieSceneNiagaraEmitterTrack::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 86 · prototype

```
bool UMovieSceneNiagaraEmitterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387158)

<a id="sym-387196"></a>

## UMovieSceneNiagaraEmitterTrack::RemoveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 87 · prototype

```
void UMovieSceneNiagaraEmitterTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0388.md#sym-387159)

<a id="sym-387197"></a>

## UMovieSceneNiagaraEmitterTrack::RemoveSectionAt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 88 · prototype

```
void UMovieSceneNiagaraEmitterTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0388.md#sym-387160)

<a id="sym-387198"></a>

## UMovieSceneNiagaraEmitterTrack::IsEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 89 · prototype

```
bool UMovieSceneNiagaraEmitterTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387161)

<a id="sym-387199"></a>

## UMovieSceneNiagaraEmitterTrack::GetAllSections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 90 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneNiagaraEmitterTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387162)

<a id="sym-387200"></a>

## UMovieSceneNiagaraEmitterTrack::SupportsMultipleRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 91 · prototype

```
bool UMovieSceneNiagaraEmitterTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387163)

<a id="sym-387201"></a>

## UMovieSceneNiagaraEmitterTrack::ValidateDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 92 · prototype

```
bool UMovieSceneNiagaraEmitterTrack::ValidateDisplayName(const FText & NewDisplayName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387146)

<a id="sym-387202"></a>

## UMovieSceneNiagaraEmitterTrack::GetEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 96 · prototype

```
FGuid UMovieSceneNiagaraEmitterTrack::GetEmitterHandleId() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387164)

Комментарий исходника

```
Gets the unique id for the emitter handle that was associated with this track; used for copy/paste detection
```

<a id="sym-387203"></a>

## UMovieSceneNiagaraEmitterTrack::GetSystemPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 99 · prototype

```
const FString & UMovieSceneNiagaraEmitterTrack::GetSystemPath() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387165)

Комментарий исходника

```
Gets the string path of the system which owns the emitter associated with this track; used for copy/paste detection
```

<a id="sym-387204"></a>

## UMovieSceneNiagaraEmitterTrack::GetSectionInitializationErrors

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 101 · prototype

```
const TArray<FText> & UMovieSceneNiagaraEmitterTrack::GetSectionInitializationErrors() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387166)

<a id="sym-387205"></a>

## UMovieSceneNiagaraEmitterTrack::CreateSections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 104 · prototype

```
void UMovieSceneNiagaraEmitterTrack::CreateSections(const FFrameRate & InFrameResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387167)

<a id="sym-387206"></a>

## UMovieSceneNiagaraEmitterTrack::RestoreDefaultTrackColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/MovieSceneNiagaraEmitterTrack.h, строка 105 · prototype

```
void UMovieSceneNiagaraEmitterTrack::RestoreDefaultTrackColor(bool bScalabilityModeActivated)
```

[Разбор связанной реализации](symbols-0388.md#sym-387169)

<a id="sym-387207"></a>

## SEmitterTrackWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 38 · function

```
SEmitterTrackWidget::SLATE_BEGIN_ARGS(SEmitterTrackWidget)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-387208"></a>

## SEmitterTrackWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 39 · prototype

```
SEmitterTrackWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-387209"></a>

## SEmitterTrackWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 41 · function

```
void SEmitterTrackWidget::Construct(const FArguments & InArgs,UMovieSceneNiagaraEmitterTrack & InEmitterTrack)
```

AST · строки 41–125

```
43 Записывает в EmitterTrack значение &InEmitterTrack
45 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
46 Объявляет — TSharedRef<SHorizontalBox> TrackBox = SNew(SHorizontalBox) // Track initialization error icon. + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SImage) .Visibility(this, &SEmitterTrackWidget::GetTrackErrorIconVisibility) .Image(FAppStyle::GetBrush("Icons.Info")) .ToolTipText(this, &SEmitterTrackWidget::GetTrackErrorIconToolTip) ] // Stack issues icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ NiagaraEditorModule.GetWidgetProvider()->CreateStackIssueIcon( *EmitterTrack->GetEmitterHandleViewModel()->GetEmitterStackViewModel(), *EmitterTrack->GetEmitterHandleViewModel()->GetEmitterStackViewModel()->GetRootEntry()) ] // Isolate toggle + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .ContentPadding(1) .ToolTipText(this, &SEmitterTrackWidget::GetToggleIsolateToolTip) .OnClicked(this, &SEmitterTrackWidget::OnToggleIsolateButtonClicked) .Visibility(this, &SEmitterTrackWidget::GetIsolateToggleVisibility) .IsFocusable(false) .Content() [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Isolate")) .ColorAndOpacity(this, &SEmitterTrackWidget::GetToggleIsolateImageColor) ] ];
91 Операция — TrackBox->AddSlot() .AutoWidth() [ SAssignNew(RenderersBox, SHorizontalBox) ]
96 Вызывает ConstructRendererWidgets()
101 Объявляет — UNiagaraEmitterBase* NiagaraEmitter = EmitterTrack->GetEmitterHandleViewModel()->GetEmitterHandle()->GetEmitterBase();
102 Записывает в WeakNiagaraEmitter значение NiagaraEmitter
103 Если (NiagaraEmitter)
105   Вызывает NiagaraEmitter->OnRenderersChanged().AddSP(this, &SEmitterTrackWidget::RefreshRenderers)
109 Операция — TrackBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EnabledTooltip", "Toggle whether or not this emitter is enabled.")) .IsChecked(this, &SEmitterTrackWidget::GetEnabledCheckState) .OnCheckStateChanged(this, &SEmitterTrackWidget::OnEnabledCheckStateChanged) .Visibility(this, &SEmitterTrackWidget::GetEnableCheckboxVisibility) ]
121 Операция — ChildSlot [ TrackBox ]
```

<a id="sym-387210"></a>

## SEmitterTrackWidget::~SEmitterTrackWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 127 · function

```
SEmitterTrackWidget::~SEmitterTrackWidget()
```

AST · строки 127–133

```
129 Если ( UNiagaraEmitterBase* NiagaraEmitter = WeakNiagaraEmitter.Get() )
131   Вызывает NiagaraEmitter->OnRenderersChanged().RemoveAll(this)
```

<a id="sym-387211"></a>

## SEmitterTrackWidget::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 136 · function

```
void SEmitterTrackWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 136–143

```
138 Если (bShouldRefreshRenderers)
140   Вызывает ConstructRendererWidgets()
141   Записывает в bShouldRefreshRenderers значение false
```

<a id="sym-387212"></a>

## SEmitterTrackWidget::ConstructRendererWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 145 · function

```
void SEmitterTrackWidget::ConstructRendererWidgets()
```

AST · строки 145–176

```
147 Вызывает RenderersBox->ClearChildren()
149 Если (EmitterTrack.IsValid())
151   Объявляет — TArray<UNiagaraStackEntry*> RendererEntryData;
152   Вызывает EmitterTrack->GetEmitterHandleViewModel()->GetRendererEntries(RendererEntryData)
153   Перебор — for (UNiagaraStackEntry* RendererEntry : RendererEntryData)
155     Если (UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(RendererEntry))
157       Объявляет — UNiagaraRendererProperties* Renderer = RendererItem->GetRendererProperties();
158       Операция — RenderersBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ToolTipText(FText::Format(LOCTEXT("RenderButtonToolTip", "{0} - Press to select."), FText::FromString(FName::NameToDisplayString(Renderer->GetName(), false)))) .OnClicked(this, &SEmitterTrackWidget::OnRenderButtonClicked, RendererEntry) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(Renderer->GetClass())) ] ]
```

<a id="sym-387213"></a>

## SEmitterTrackWidget::GetTrackErrorIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 178 · function

```
EVisibility SEmitterTrackWidget::GetTrackErrorIconVisibility() const
```

AST · строки 178–183

```
180 Возвращает EmitterTrack.IsValid() && EmitterTrack.Get()->GetSectionInitializationErrors().Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-387214"></a>

## SEmitterTrackWidget::GetTrackErrorIconToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 185 · function

```
FText SEmitterTrackWidget::GetTrackErrorIconToolTip() const
```

AST · строки 185–201

```
187 Если (TrackErrorIconToolTip.IsSet() == false && EmitterTrack.IsValid())
189   Объявляет — FString TrackErrorIconToolTipBuilder;
190   Перебор — for (const FText& SectionInitializationError : EmitterTrack.Get()->GetSectionInitializationErrors())
192     Если (TrackErrorIconToolTipBuilder.IsEmpty() == false)
194       Вызывает TrackErrorIconToolTipBuilder.Append(TEXT("\n"))
196     Вызывает TrackErrorIconToolTipBuilder.Append(SectionInitializationError.ToString())
198   Записывает в TrackErrorIconToolTip значение FText::FromString(TrackErrorIconToolTipBuilder)
200 Возвращает TrackErrorIconToolTip.GetValue()
```

<a id="sym-387215"></a>

## SEmitterTrackWidget::GetEnabledCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 203 · function

```
ECheckBoxState SEmitterTrackWidget::GetEnabledCheckState() const
```

AST · строки 203–206

```
205 Возвращает EmitterTrack.IsValid() && EmitterTrack->GetEmitterHandleViewModel()->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-387216"></a>

## SEmitterTrackWidget::OnEnabledCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 208 · function

```
void SEmitterTrackWidget::OnEnabledCheckStateChanged(ECheckBoxState InCheckState)
```

AST · строки 208–214

```
210 Если (EmitterTrack.IsValid())
212   Вызывает EmitterTrack->GetEmitterHandleViewModel()->SetIsEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-387217"></a>

## SEmitterTrackWidget::OnToggleIsolateButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 216 · function

```
FReply SEmitterTrackWidget::OnToggleIsolateButtonClicked()
```

AST · строки 216–235

```
218 Если (EmitterTrack.IsValid())
220   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterTrack->GetEmitterHandleViewModel();
221   Если (EmitterHandleViewModel.IsValid())
223     Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
226       Вызывает EmitterHandleViewModel->ToggleIsIsolated()
228     Иначе
230       Вызывает EmitterTrack->GetSystemViewModel().ToggleIsolateEmitterAndSelectedEmitters(EmitterHandleViewModel->GetId())
234 Возвращает FReply::Handled()
```

<a id="sym-387218"></a>

## SEmitterTrackWidget::GetToggleIsolateToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 237 · function

```
FText SEmitterTrackWidget::GetToggleIsolateToolTip() const
```

AST · строки 237–242

```
239 Возвращает EmitterTrack.IsValid() && EmitterTrack->GetEmitterHandleViewModel()->GetIsIsolated() ? LOCTEXT("TurnOffEmitterIsolation", "Disable emitter isolation.\nShift+click: toggle only this emitter without affecting other emitters' isolation state.") : LOCTEXT("IsolateThisEmitter", "Enable isolation for this emitter.\nShift+click: toggle only this emitter without affecting other emitters' isolation state.")
```

<a id="sym-387219"></a>

## SEmitterTrackWidget::GetToggleIsolateImageColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 244 · function

```
FSlateColor SEmitterTrackWidget::GetToggleIsolateImageColor() const
```

AST · строки 244–249

```
246 Возвращает EmitterTrack.IsValid() && EmitterTrack->GetEmitterHandleViewModel()->GetIsIsolated() ? FAppStyle::GetSlateColor("SelectionColor") : FLinearColor::Gray
```

<a id="sym-387220"></a>

## SEmitterTrackWidget::OnRenderButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 251 · function

```
FReply SEmitterTrackWidget::OnRenderButtonClicked(UNiagaraStackEntry * InRendererEntry)
```

AST · строки 251–261

```
253 Если (EmitterTrack.IsValid())
255   Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
256   Вызывает SelectedEntries.Add(InRendererEntry)
257   Объявляет — TArray<UNiagaraStackEntry*> DeselectedEntries;
258   Вызывает EmitterTrack->GetSystemViewModel().GetSelectionViewModel()->UpdateSelectedEntries(SelectedEntries, DeselectedEntries, true)
260 Возвращает FReply::Handled()
```

<a id="sym-387221"></a>

## SEmitterTrackWidget::GetEnableCheckboxVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 263 · function

```
EVisibility SEmitterTrackWidget::GetEnableCheckboxVisibility() const
```

AST · строки 263–266

```
265 Возвращает EmitterTrack.IsValid() && EmitterTrack->GetSystemViewModel().GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-387222"></a>

## SEmitterTrackWidget::GetIsolateToggleVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 268 · function

```
EVisibility SEmitterTrackWidget::GetIsolateToggleVisibility() const
```

AST · строки 268–271

```
270 Возвращает EmitterTrack.IsValid() && EmitterTrack->GetSystemViewModel().GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-387223"></a>

## SEmitterTrackWidget::RefreshRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 273 · function

```
void SEmitterTrackWidget::RefreshRenderers()
```

Выполняет присваивание bShouldRefreshRenderers из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 273–276

```
275 Записывает в bShouldRefreshRenderers значение true
```

<a id="sym-387224"></a>

## FNiagaraEmitterTrackEditor::FNiagaraEmitterTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 286 · function

```
FNiagaraEmitterTrackEditor::FNiagaraEmitterTrackEditor(TSharedPtr<ISequencer> Sequencer)
```

AST · строки 286–289

```
287 Инициализирует — : FMovieSceneTrackEditor(Sequencer.ToSharedRef())
288 Пустое тело функции.
```

<a id="sym-387225"></a>

## FNiagaraEmitterTrackEditor::CreateTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 291 · function

```
TSharedRef<ISequencerTrackEditor> FNiagaraEmitterTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 291–294

```
293 Возвращает MakeShareable(new FNiagaraEmitterTrackEditor(InSequencer))
```

<a id="sym-387226"></a>

## FNiagaraEmitterTrackEditor::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 296 · function

```
FText FNiagaraEmitterTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NiagaraEmitterTrackEditor_DisplayName", "Niagara Emitter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает LOCTEXT("NiagaraEmitterTrackEditor_DisplayName", "Niagara Emitter")
```

<a id="sym-387227"></a>

## FNiagaraEmitterTrackEditor::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 301 · function

```
bool FNiagaraEmitterTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 301–308

```
303 Если (TrackClass == UMovieSceneNiagaraEmitterTrack::StaticClass())
305   Возвращает true
307 Возвращает false
```

<a id="sym-387228"></a>

## FNiagaraEmitterTrackEditor::MakeSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 310 · function

```
TSharedRef<ISequencerSection> FNiagaraEmitterTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 310–314

```
312 Объявляет — UMovieSceneNiagaraEmitterSectionBase* EmitterSection = CastChecked<UMovieSceneNiagaraEmitterSectionBase>(&SectionObject);
313 Возвращает EmitterSection->MakeSectionInterface()
```

<a id="sym-387229"></a>

## FNiagaraEmitterTrackEditor::HandleAssetAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 316 · function

```
bool FNiagaraEmitterTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 316–325

```
318 Объявляет — UNiagaraEmitter* EmitterAsset = Cast<UNiagaraEmitter>(Asset);
319 Объявляет — UNiagaraSequence* NiagaraSequence = Cast<UNiagaraSequence>(GetSequencer()->GetRootMovieSceneSequence());
320 Если (EmitterAsset != nullptr && NiagaraSequence != nullptr && NiagaraSequence->GetSystemViewModel().GetCanModifyEmittersFromTimeline())
322   Вызывает NiagaraSequence->GetSystemViewModel().AddEmitter(*EmitterAsset, EmitterAsset->GetExposedVersion().VersionGuid)
324 Возвращает false
```

<a id="sym-387230"></a>

## FNiagaraEmitterTrackEditor::BuildTrackContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 327 · function

```
void FNiagaraEmitterTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 327–336

```
329 Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = CastChecked<UMovieSceneNiagaraEmitterTrack>(Track);
330 Объявляет — FNiagaraSystemViewModel& SystemViewModel = EmitterTrack->GetSystemViewModel();
332 Если (SystemViewModel.GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
334   Вызывает FNiagaraEditorUtilities::AddEmitterContextMenuActions(MenuBuilder, EmitterTrack->GetEmitterHandleViewModel())
```

<a id="sym-387231"></a>

## FNiagaraEmitterTrackEditor::BuildOutlinerColumnWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.cpp, строка 338 · function

```
TSharedPtr<SWidget> FNiagaraEmitterTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

AST · строки 338–371

```
340 Объявляет — using namespace UE::Sequencer;
342 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = Params.ViewModel.ImplicitCast();
343 Если (!OutlinerItem)
345   Возвращает nullptr
348 Если (ColumnName == FCommonOutlinerNames::Edit)
350   Объявляет — UMovieSceneNiagaraEmitterTrack* Track = nullptr;
351   Если (TViewModelPtr<ITrackExtension> TrackModel = Params.ViewModel->FindAncestorOfType<ITrackExtension>(true))
353     Записывает в Track значение CastChecked<UMovieSceneNiagaraEmitterTrack>(TrackModel->GetTrack())
356   Возвращает Track ? SNew(SEmitterTrackWidget, *Track) : SNullWidget::NullWidget
356   Операция — ;
359 Если (ColumnName == FCommonOutlinerNames::Label)
361   Возвращает SNew(SOutlinerItemViewBase, OutlinerItem, Params.Editor, Params.TreeViewRow)
364 Если (ColumnName == FCommonOutlinerNames::ColorPicker)
366   Возвращает SNew(SOutlinerTrackColorPicker, OutlinerItem, Params.Editor)
370 Возвращает SNullWidget::NullWidget
```

<a id="sym-387232"></a>

## FNiagaraEmitterTrackEditor::FNiagaraEmitterTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 17 · prototype

```
FNiagaraEmitterTrackEditor::FNiagaraEmitterTrackEditor(TSharedPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0388.md#sym-387224)

<a id="sym-387233"></a>

## FNiagaraEmitterTrackEditor::CreateTrackEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 19 · prototype

```
TSharedRef<ISequencerTrackEditor> FNiagaraEmitterTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0388.md#sym-387225)

<a id="sym-387234"></a>

## FNiagaraEmitterTrackEditor::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 22 · prototype

```
FText FNiagaraEmitterTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387226)

Комментарий исходника

```
~ FMovieSceneTrackEditor interface.
```

<a id="sym-387235"></a>

## FNiagaraEmitterTrackEditor::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 23 · prototype

```
bool FNiagaraEmitterTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387227)

<a id="sym-387236"></a>

## FNiagaraEmitterTrackEditor::MakeSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 24 · prototype

```
TSharedRef<ISequencerSection> FNiagaraEmitterTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0388.md#sym-387228)

<a id="sym-387237"></a>

## FNiagaraEmitterTrackEditor::HandleAssetAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 25 · prototype

```
bool FNiagaraEmitterTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0388.md#sym-387229)

<a id="sym-387238"></a>

## FNiagaraEmitterTrackEditor::BuildTrackContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 26 · prototype

```
void FNiagaraEmitterTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0388.md#sym-387230)

<a id="sym-387239"></a>

## FNiagaraEmitterTrackEditor::BuildOutlinerColumnWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 27 · prototype

```
TSharedPtr<SWidget> FNiagaraEmitterTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387231)

<a id="sym-387240"></a>

## FNiagaraEmitterTrackEditor::ToggleEmitterIsolation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 30 · prototype

```
void FNiagaraEmitterTrackEditor::ToggleEmitterIsolation(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterToIsolate)
```

Реализация для этой записи пока не установлена.

<a id="sym-387241"></a>

## FNiagaraEmitterTrackEditor::CanIsolateSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 32 · prototype

```
bool FNiagaraEmitterTrackEditor::CanIsolateSelectedEmitters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-387242"></a>

## FNiagaraEmitterTrackEditor::IsolateSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraEmitterTrackEditor.h, строка 34 · prototype

```
void FNiagaraEmitterTrackEditor::IsolateSelectedEmitters()
```

Реализация для этой записи пока не установлена.

<a id="sym-387243"></a>

## UNiagaraSequence::UNiagaraSequence

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 8 · function

```
UNiagaraSequence::UNiagaraSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer) , MovieScene(nullptr)
11 Пустое тело функции.
```

<a id="sym-387244"></a>

## UNiagaraSequence::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 13 · function

```
void UNiagaraSequence::Initialize(FNiagaraSystemViewModel * InSystemViewModel,UMovieScene * InMovieScene)
```

AST · строки 13–17

```
15 Записывает в SystemViewModel значение InSystemViewModel
16 Записывает в MovieScene значение InMovieScene
```

<a id="sym-387245"></a>

## UNiagaraSequence::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 19 · function

```
FNiagaraSystemViewModel & UNiagaraSequence::GetSystemViewModel() const
```

Границы Ctags · строки 19–23

```
21 Вызывает checkf(SystemViewModel != nullptr, TEXT("Niagara sequence not initialized"))
22 Возвращает *SystemViewModel
```

<a id="sym-387246"></a>

## UNiagaraSequence::BindPossessableObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 25 · function

```
void UNiagaraSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-387247"></a>

## UNiagaraSequence::CanPossessObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 30 · function

```
bool UNiagaraSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-387248"></a>

## UNiagaraSequence::GetMovieScene

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 35 · function

```
UMovieScene * UNiagaraSequence::GetMovieScene() const
```

AST · строки 35–39

```
37 Вызывает checkf(MovieScene != nullptr, TEXT("Niagara sequence not initialized"))
38 Возвращает MovieScene
```

<a id="sym-387249"></a>

## UNiagaraSequence::GetParentObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 42 · function

```
UObject * UNiagaraSequence::GetParentObject(UObject * Object) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–45

```
44 Возвращает nullptr
```

<a id="sym-387250"></a>

## UNiagaraSequence::UnbindPossessableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.cpp, строка 48 · function

```
void UNiagaraSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-387251"></a>

## UNiagaraSequence::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 23 · prototype

```
void UNiagaraSequence::Initialize(FNiagaraSystemViewModel * InSystemViewModel,UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-0388.md#sym-387244)

<a id="sym-387252"></a>

## UNiagaraSequence::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 25 · prototype

```
FNiagaraSystemViewModel & UNiagaraSequence::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387245)

<a id="sym-387253"></a>

## UNiagaraSequence::BindPossessableObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 28 · prototype

```
void UNiagaraSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-0388.md#sym-387246)

Комментарий исходника

```
~ UMovieSceneSequence interface
```

<a id="sym-387254"></a>

## UNiagaraSequence::CanPossessObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 29 · prototype

```
bool UNiagaraSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387247)

<a id="sym-387255"></a>

## UNiagaraSequence::LocateBoundObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 30 · function

```
void UNiagaraSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-387256"></a>

## UNiagaraSequence::GetMovieScene

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 31 · prototype

```
UMovieScene * UNiagaraSequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387248)

<a id="sym-387257"></a>

## UNiagaraSequence::GetParentObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 32 · prototype

```
UObject * UNiagaraSequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387249)

<a id="sym-387258"></a>

## UNiagaraSequence::UnbindPossessableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 33 · prototype

```
void UNiagaraSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0388.md#sym-387250)

<a id="sym-387259"></a>

## UNiagaraSequence::UnbindObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 34 · function

```
void UNiagaraSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-387260"></a>

## UNiagaraSequence::UnbindInvalidObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequence.h, строка 35 · function

```
void UNiagaraSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-387261"></a>

## FSequencerTrackFilter_NiagaraFilterCommands::FSequencerTrackFilter_NiagaraFilterCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 20 · function

```
FSequencerTrackFilter_NiagaraFilterCommands::FSequencerTrackFilter_NiagaraFilterCommands()
```

AST · строки 20–26

```
21 Инициализирует — : TCommands<FSequencerTrackFilter_NiagaraFilterCommands>( TEXT("FSequencerTrackFilter_Niagara"), LOCTEXT("FSequencerTrackFilter_Niagara", "Niagara Filters"), NAME_None, FAppStyle::GetAppStyleSetName())
26 Пустое тело функции.
```

<a id="sym-387262"></a>

## FSequencerTrackFilter_NiagaraFilterCommands::RegisterCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 30 · function

```
void FSequencerTrackFilter_NiagaraFilterCommands::RegisterCommands()
```

AST · строки 30–33

```
32 Вызывает UI_COMMAND(ToggleFilter_Niagara, "Toggle Niagara Filter", "Toggle the filter for Niagara tracks", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-387263"></a>

## FSequencerTrackFilter_Niagara::FSequencerTrackFilter_Niagara

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 42 · function

```
FSequencerTrackFilter_Niagara::FSequencerTrackFilter_Niagara(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

AST · строки 42–47

```
43 Инициализирует — : FSequencerTrackFilter(InFilterInterface, MoveTemp(InCategory)) , BindingCount(0)
46 Вызывает FSequencerTrackFilter_NiagaraFilterCommands::Register()
```

<a id="sym-387264"></a>

## FSequencerTrackFilter_Niagara::~FSequencerTrackFilter_Niagara

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 49 · function

```
FSequencerTrackFilter_Niagara::~FSequencerTrackFilter_Niagara()
```

AST · строки 49–56

```
51 Операция — BindingCount--
52 Если (BindingCount < 1)
54   Вызывает FSequencerTrackFilter_NiagaraFilterCommands::Unregister()
```

<a id="sym-387265"></a>

## FSequencerTrackFilter_Niagara::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 59 · function

```
FText FSequencerTrackFilter_Niagara::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Niagara", "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает LOCTEXT("SequencerTrackFilter_Niagara", "Niagara")
```

<a id="sym-387266"></a>

## FSequencerTrackFilter_Niagara::GetIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 60 · function

```
FSlateIcon FSequencerTrackFilter_Niagara::GetIcon() const
```

AST · строки 60–60

```
60 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PlacementBrowser.Icons.VisualEffects"))
```

<a id="sym-387267"></a>

## FSequencerTrackFilter_Niagara::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 65 · function

```
FString FSequencerTrackFilter_Niagara::GetName() const
```

Возвращает результат TEXT с аргументами "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("Niagara")
```

<a id="sym-387268"></a>

## FSequencerTrackFilter_Niagara::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 67 · function

```
bool FSequencerTrackFilter_Niagara::PassesFilter(FSequencerTrackFilterType InItem) const
```

AST · строки 67–89

```
69 Объявляет — FSequencerFilterData& FilterData = GetFilterInterface().GetFilterData();
71 Объявляет — const UObject* const BoundObject = FilterData.ResolveTrackBoundObject(GetSequencer(), InItem);
72 Если (IsValid(BoundObject))
74   Если (BoundObject->IsA(UMovieSceneNiagaraTrack::StaticClass()) || BoundObject->IsA(ANiagaraActor::StaticClass()) || BoundObject->IsA(UNiagaraComponent::StaticClass()))
78     Возвращает true
82 Объявляет — const AActor* const Actor = Cast<const AActor>(BoundObject);
83 Если (IsValid(Actor) && Actor->FindComponentByClass(UNiagaraComponent::StaticClass()))
85   Возвращает true
88 Возвращает false
```

<a id="sym-387269"></a>

## FSequencerTrackFilter_Niagara::GetDefaultToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 95 · function

```
FText FSequencerTrackFilter_Niagara::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_NiagaraToolTip", "Show only Niagara tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает LOCTEXT("SequencerTrackFilter_NiagaraToolTip", "Show only Niagara tracks")
```

<a id="sym-387270"></a>

## FSequencerTrackFilter_Niagara::GetToggleCommand

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 100 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Niagara::GetToggleCommand() const
```

AST · строки 100–103

```
102 Возвращает FSequencerTrackFilter_NiagaraFilterCommands::Get().ToggleFilter_Niagara
```

<a id="sym-387271"></a>

## FSequencerTrackFilter_Niagara::SupportsSequence

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 105 · function

```
bool FSequencerTrackFilter_Niagara::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 105–108

```
107 Возвращает IsSequenceTrackSupported<UMovieSceneNiagaraTrack>(InSequence)
```

<a id="sym-387272"></a>

## UNiagaraSequencerTrackFilter::AddTrackFilterExtensions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.cpp, строка 119 · function

```
void UNiagaraSequencerTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

AST · строки 119–122

```
121 Вызывает InOutFilterList.Add(MakeShared<FSequencerTrackFilter_Niagara>(InFilterInterface, InPreferredCategory))
```

<a id="sym-387273"></a>

## UNiagaraSequencerTrackFilter::AddTrackFilterExtensions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/NiagaraSequencerFilters.h, строка 15 · prototype

```
void UNiagaraSequencerTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387272)

Комментарий исходника

```
~ Begin USequencerTrackFilterExtension
```

<a id="sym-387274"></a>

## FMovieSceneNiagaraEmitterChannel::Evaluate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 36 · function

```
bool FMovieSceneNiagaraEmitterChannel::Evaluate(FFrameTime InTime,FNiagaraEmitterSectionKey & OutValue) const
```

AST · строки 36–46

```
38 Если (Times.Num())
40   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, InTime.FrameNumber) - 1);
41   Записывает в OutValue значение Values[Index]
42   Возвращает true
45 Возвращает false
```

<a id="sym-387275"></a>

## FMovieSceneNiagaraEmitterChannel::GetKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 48 · function

```
void FMovieSceneNiagaraEmitterChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 48–51

```
50 Возвращает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-387276"></a>

## FMovieSceneNiagaraEmitterChannel::GetKeyTimes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 53 · function

```
void FMovieSceneNiagaraEmitterChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 53–56

```
55 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-387277"></a>

## FMovieSceneNiagaraEmitterChannel::SetKeyTimes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 58 · function

```
void FMovieSceneNiagaraEmitterChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 58–61

```
60 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-387278"></a>

## FMovieSceneNiagaraEmitterChannel::DuplicateKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 63 · function

```
void FMovieSceneNiagaraEmitterChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 63–66

```
65 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-387279"></a>

## FMovieSceneNiagaraEmitterChannel::DeleteKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 68 · function

```
void FMovieSceneNiagaraEmitterChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 68–71

```
70 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-387280"></a>

## FMovieSceneNiagaraEmitterChannel::DeleteKeysFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 73 · function

```
void FMovieSceneNiagaraEmitterChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 73–86

```
76 Если (GetData().GetTimes().Num() > 0)
78   Объявляет — FNiagaraEmitterSectionKey Value;
79   Если (Evaluate(InTime, Value))
81     Вызывает GetData().UpdateOrAddKey(InTime, Value)
85 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-387281"></a>

## FMovieSceneNiagaraEmitterChannel::RemapTimes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 88 · function

```
void FMovieSceneNiagaraEmitterChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 88–91

```
90 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-387282"></a>

## FMovieSceneNiagaraEmitterChannel::ComputeEffectiveRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 93 · function

```
TRange<FFrameNumber> FMovieSceneNiagaraEmitterChannel::ComputeEffectiveRange() const
```

AST · строки 93–96

```
95 Возвращает GetData().GetTotalRange()
```

<a id="sym-387283"></a>

## FMovieSceneNiagaraEmitterChannel::GetNumKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 98 · function

```
int32 FMovieSceneNiagaraEmitterChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает Times.Num()
```

<a id="sym-387284"></a>

## FMovieSceneNiagaraEmitterChannel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 103 · function

```
void FMovieSceneNiagaraEmitterChannel::Reset()
```

AST · строки 103–108

```
105 Вызывает Times.Reset()
106 Вызывает Values.Reset()
107 Вызывает KeyHandles.Reset()
```

<a id="sym-387285"></a>

## FMovieSceneNiagaraEmitterChannel::Offset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 110 · function

```
void FMovieSceneNiagaraEmitterChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 110–113

```
112 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-387286"></a>

## GetKeyStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 115 · function

```
TSharedPtr<FStructOnScope> GetKeyStruct(TMovieSceneChannelHandle<FMovieSceneNiagaraEmitterChannel> Channel,FKeyHandle InHandle)
```

AST · строки 115–125

```
117 Объявляет — int32 KeyValueIndex = Channel.Get()->GetData().GetIndex(InHandle);
118 Если (KeyValueIndex != INDEX_NONE)
120   Объявляет — FNiagaraTypeDefinition KeyType = Channel.Get()->GetData().GetValues()[KeyValueIndex].Value.GetType();
121   Объявляет — uint8* KeyData = Channel.Get()->GetData().GetValues()[KeyValueIndex].Value.GetData();
122   Возвращает MakeShared<FStructOnScope>(KeyType.GetStruct(), KeyData)
124 Возвращает TSharedPtr<FStructOnScope>()
```

<a id="sym-387287"></a>

## UMovieSceneNiagaraEmitterSection::TryAddModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 127 · function

```
bool UMovieSceneNiagaraEmitterSection::TryAddModule(UNiagaraNodeFunctionCall & InModule,FText & OutErrorMessage)
```

AST · строки 127–151

```
129 Объявляет — FString* TimelineModeValue = InModule.GetScriptData()->ScriptMetaData.Find(TimelineModeKey);
131 Если (TimelineModeValue == nullptr)
133   Записывает в OutErrorMessage значение LOCTEXT("TimelineModeMissing", "Module script missing 'TimelineMode' meta data.")
134   Возвращает false
137 Если (*TimelineModeValue == TimeRangeTimelineModeValue)
139   Возвращает TryAddTimeRangeModule(InModule, OutErrorMessage)
141 Иначе
141   Если (*TimelineModeValue == KeyTimelineModeValue)
143     Возвращает TryAddKeyModule(InModule, OutErrorMessage)
145   Иначе
147     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InvalidTimelineModeFormat", "{0} is not a valid value for TimelineMode.  Must be {1} or {2}."), FText::FromString(*TimelineModeValue), FText::FromString(TimeRangeTimelineModeValue), FText::FromString(KeyTimelineModeValue))
149     Возвращает false
```

<a id="sym-387288"></a>

## UMovieSceneNiagaraEmitterSection::TryAddTimeRangeModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 153 · function

```
bool UMovieSceneNiagaraEmitterSection::TryAddTimeRangeModule(UNiagaraNodeFunctionCall & InModule,FText & OutErrorMessage)
```

AST · строки 153–227

```
155 Если (SectionTimingModule.IsValid())
157   Записывает в OutErrorMessage значение LOCTEXT("CanNotBeShared", "Only one module can use the time range mode.")
158   Возвращает false
161 Объявляет — const FVersionedNiagaraEmitterData* EmitterData = GetEmitterHandleViewModel()->GetEmitterHandle()->GetEmitterData();
162 Если (EmitterData == nullptr)
164   Записывает в OutErrorMessage значение LOCTEXT("EmiterNotSupport", "This emitter type is not supported for this operation.")
165   Возвращает false
168 Записывает в SectionTimingModule значение &InModule
169 Объявляет — UNiagaraScript* EmitterUpdateScript = EmitterData->GetScript(ENiagaraScriptUsage::EmitterUpdateScript, FGuid());
170 Объявляет — UNiagaraScript* SystemUpdateScript = GetSystemViewModel().GetSystem().GetSystemUpdateScript();
171 Объявляет — TArray<UNiagaraScript*> BinderDependentScripts;
172 Вызывает BinderDependentScripts.Add(SystemUpdateScript)
173 Объявляет — FCompileConstantResolver EmitterUpdateConstantResolver = FCompileConstantResolver(GetEmitterHandleViewModel()->GetEmitterHandle()->GetInstance(), EmitterUpdateScript->GetUsage());
175 Объявляет — FText UseStartTimeErrorText;
176 Объявляет — bool bUseStartTimeIsRequired = false;
177 Объявляет — bool bUseStartTime = true;
179 Если (UseStartTimeBinder.TryBind(EmitterUpdateScript, BinderDependentScripts, EmitterUpdateConstantResolver, GetEmitterHandleViewModel()->GetEmitterHandle()->GetUniqueInstanceName(), SectionTimingModule.Get(), InputUsageKey, UseStartTimeInputUsageValue, FNiagaraTypeDefinition::GetBoolDef(), bUseStartTimeIsRequired, UseStartTimeErrorText) == false)
182   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("UseStartTimeErrorFormat", "Failed to bind 'use start time' for module.  Message: {0}"), UseStartTimeErrorText)
183   Возвращает false
185 Иначе
187   Записывает в bUseStartTime значение UseStartTimeBinder.IsValid() && UseStartTimeBinder.GetValue<bool>()
190 Объявляет — FText StartTimeErrorText;
191 Объявляет — bool bStartTimeIsRequired = bUseStartTime;
192 Если (StartTimeBinder.TryBind(EmitterUpdateScript, BinderDependentScripts, EmitterUpdateConstantResolver, GetEmitterHandleViewModel()->GetEmitterHandle()->GetUniqueInstanceName(), SectionTimingModule.Get(), InputUsageKey, StartTimeInputUsageValue, FNiagaraTypeDefinition::GetFloatDef(), bStartTimeIsRequired, StartTimeErrorText) == false)
195   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("StartTimeErrorFormat", "Failed to bind 'start time' for module.  Message: {0}"), StartTimeErrorText)
196   Возвращает false
199 Объявляет — FText LengthErrorText;
200 Объявляет — bool bLengthIsRequired = true;
201 Если (LengthBinder.TryBind(EmitterUpdateScript, BinderDependentScripts, EmitterUpdateConstantResolver, GetEmitterHandleViewModel()->GetEmitterHandle()->GetUniqueInstanceName(), SectionTimingModule.Get(), InputUsageKey, LengthInputUsageValue, FNiagaraTypeDefinition::GetFloatDef(), bLengthIsRequired, LengthErrorText) == false)
204   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("LengthErrorFormat", "Failed to bind 'length' for module.  Message: {0}"), LengthErrorText)
205   Возвращает false
208 Объявляет — FText NumLoopsErrorText;
209 Объявляет — bool bNumLoopsIsRequired = false;
210 Если (NumLoopsBinder.TryBind(EmitterUpdateScript, BinderDependentScripts, EmitterUpdateConstantResolver, GetEmitterHandleViewModel()->GetEmitterHandle()->GetUniqueInstanceName(), SectionTimingModule.Get(), InputUsageKey, NumLoopsInputUsageValue, FNiagaraTypeDefinition::GetIntDef(), bNumLoopsIsRequired, NumLoopsErrorText) == false)
213   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("NumLoopsErrorFormat", "Failed to bind 'num loops' for module.  Message: {0}"), NumLoopsErrorText)
214   Возвращает false
217 Объявляет — FText StartTimeIncludedInFirstLoopOnlyErrorText;
218 Объявляет — bool bStartTimeIncludedInFirstLoopOnlyIsRequired = false;
219 Если (StartTimeIncludedInFirstLoopOnlyBinder.TryBind(EmitterUpdateScript, BinderDependentScripts, EmitterUpdateConstantResolver, GetEmitterHandleViewModel()->GetEmitterHandle()->GetUniqueInstanceName(), SectionTimingModule.Get(), InputUsageKey, StartTimeIncludedInFirstLoopOnlyInputUsageValue, FNiagaraTypeDefinition::GetBoolDef(), bStartTimeIncludedInFirstLoopOnlyIsRequired, StartTimeIncludedInFirstLoopOnlyErrorText) == false)
222   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("StartTimeIncludedInFirstLoopOnlyErrorFormat", "Failed to bind 'start time included in first loop only' for module.  Message: {0}"), StartTimeIncludedInFirstLoopOnlyErrorText)
223   Возвращает false
226 Возвращает true
```

<a id="sym-387289"></a>

## UMovieSceneNiagaraEmitterSection::TryAddKeyModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 229 · function

```
bool UMovieSceneNiagaraEmitterSection::TryAddKeyModule(UNiagaraNodeFunctionCall & InModule,FText & OutErrorMessage)
```

AST · строки 229–249

```
231 Объявляет — FModuleAndBinders ModuleAndBinders;
232 Если (TrySetupModuleAndBinders(InModule, ModuleAndBinders, OutErrorMessage) == false)
234   Возвращает false
237 Объявляет — FChannelAndModules* ChannelAndModule = ChannelsAndModules.FindByPredicate([&](FChannelAndModules& ChannelAndModules) { return ChannelAndModules.KeyedScript == InModule.FunctionScript; });
238 Если (ChannelAndModule == nullptr)
240   Записывает в ChannelAndModule значение &ChannelsAndModules.AddDefaulted_GetRef()
241   Записывает в ChannelAndModule->KeyedScript значение InModule.FunctionScript
242   Записывает в ChannelAndModule->ValueInputName значение ModuleAndBinders.ValueBinder.GetInputName()
243   Записывает в ChannelAndModule->ValueInputType значение ModuleAndBinders.ValueBinder.GetInputType()
244   Вызывает ReconstructChannelProxy()
247 Вызывает ChannelAndModule->ModulesAndBinders.Add(ModuleAndBinders)
248 Возвращает true
```

<a id="sym-387290"></a>

## UMovieSceneNiagaraEmitterSection::TryAddKeyModule::__anondb4846250102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 237 · function

```
UMovieSceneNiagaraEmitterSection::TryAddKeyModule::__anondb4846250102(FChannelAndModules& ChannelAndModules)
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [&]
237 Возвращает ChannelAndModules.KeyedScript == InModule.FunctionScript
```

<a id="sym-387291"></a>

## UMovieSceneNiagaraEmitterSection::TrySetupModuleAndBinders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 251 · function

```
bool UMovieSceneNiagaraEmitterSection::TrySetupModuleAndBinders(UNiagaraNodeFunctionCall & InModule,FModuleAndBinders & InOutModuleAndBinders,FText & OutErrorMessage)
```

AST · строки 251–287

```
253 Объявляет — const FVersionedNiagaraEmitterData* EmitterData = GetEmitterHandleViewModel()->GetEmitterHandle()->GetEmitterData();
254 Если (EmitterData == nullptr)
256   Записывает в OutErrorMessage значение LOCTEXT("EmiterNotSupport", "This emitter type is not supported for this operation.")
257   Возвращает false
260 Объявляет — UNiagaraScript* EmitterUpdateScript = EmitterData->GetScript(ENiagaraScriptUsage::EmitterUpdateScript, FGuid());
261 Объявляет — UNiagaraScript* SystemUpdateScript = GetSystemViewModel().GetSystem().GetSystemUpdateScript();
262 Объявляет — TArray<UNiagaraScript*> BinderDependentScripts;
263 Вызывает BinderDependentScripts.Add(SystemUpdateScript)
264 Объявляет — FCompileConstantResolver EmitterUpdateConstantResolver = FCompileConstantResolver(GetEmitterHandleViewModel()->GetEmitterHandle()->GetInstance(), EmitterUpdateScript->GetUsage());
266 Записывает в InOutModuleAndBinders.Module значение &InModule
268 Объявляет — bool bRequired = true;
270 Объявляет — FText TimeErrorText;
271 Если (InOutModuleAndBinders.TimeBinder.TryBind(EmitterUpdateScript, BinderDependentScripts, EmitterUpdateConstantResolver, GetEmitterHandleViewModel()->GetEmitterHandle()->GetUniqueInstanceName(), &InModule, InputUsageKey, KeyTimeInputUsageValue, FNiagaraTypeDefinition::GetFloatDef(), bRequired, TimeErrorText) == false)
274   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("TimeErrorFormat", "Failed to bind 'time' for module.\nMessage: {0}"), TimeErrorText)
275   Возвращает false
278 Объявляет — FText ValueErrorText;
279 Если (InOutModuleAndBinders.ValueBinder.TryBind(EmitterUpdateScript, BinderDependentScripts, EmitterUpdateConstantResolver, GetEmitterHandleViewModel()->GetEmitterHandle()->GetUniqueInstanceName(), &InModule, InputUsageKey, KeyValueInputUsageValue, TOptional<FNiagaraTypeDefinition>(), bRequired, ValueErrorText) == false)
282   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("ValueErrorFormat", "Failed to bind 'value' for module.\nMessage: {0}"), ValueErrorText)
283   Возвращает false
286 Возвращает true
```

<a id="sym-387292"></a>

## UMovieSceneNiagaraEmitterSection::MakeSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 289 · function

```
TSharedRef<ISequencerSection> UMovieSceneNiagaraEmitterSection::MakeSectionInterface()
```

AST · строки 289–292

```
291 Возвращает MakeShared<FNiagaraEmitterSection>(*this)
```

<a id="sym-387293"></a>

## UMovieSceneNiagaraEmitterSection::UpdateSectionFromModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 294 · function

```
void UMovieSceneNiagaraEmitterSection::UpdateSectionFromModules(const FFrameRate & InTickResolution)
```

AST · строки 294–301

```
296 Вызывает UpdateSectionFromTimeRangeModule(InTickResolution)
297 Перебор — for (FChannelAndModules& ChannelAndModules : ChannelsAndModules)
299   Вызывает UpdateSectionFromKeyModules(ChannelAndModules, InTickResolution)
```

<a id="sym-387294"></a>

## UMovieSceneNiagaraEmitterSection::UpdateSectionFromTimeRangeModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 303 · function

```
void UMovieSceneNiagaraEmitterSection::UpdateSectionFromTimeRangeModule(const FFrameRate & InTickResolution)
```

AST · строки 303–345

```
305 Объявляет — bool bUseStartTime = UseStartTimeBinder.IsValid() == false || UseStartTimeBinder.GetValue<bool>();
306 Если ((bUseStartTime == false || StartTimeBinder.IsValid()) && LengthBinder.IsValid())
308   Объявляет — float ModuleStartTime = bUseStartTime ? StartTimeBinder.GetValue<float>() : 0.0f;
309   Объявляет — float ModuleLength = LengthBinder.GetValue<float>();
311   Если (ModuleLength < 0)
314     Вызывает UE_LOGF(LogNiagaraEditor, Error, "Invalid length in niagara editor timeline.  Bound Module: %ls Bound Input: %ls", LengthBinder.GetFunctionCallNode() != nullptr ? *LengthBinder.GetFunctionCallNode()->GetFunctionName() : TEXT("Unknown"), *LengthBinder.GetInputName().ToString())
317     Записывает в ModuleLength значение 0
320   Объявляет — FFrameNumber StartFrame = (ModuleStartTime * InTickResolution).RoundToFrame();
321   Объявляет — FFrameNumber EndFrame = ((ModuleStartTime + ModuleLength) * InTickResolution).RoundToFrame();
322   Если (EndFrame < StartFrame)
326     Вызывает UE_LOGF(LogNiagaraEditor, Error, "Invalid length in niagara editor timeline.  Bound Module: %ls Bound Input: %ls", LengthBinder.GetFunctionCallNode() != nullptr ? *LengthBinder.GetFunctionCallNode()->GetFunctionName() : TEXT("Unknown"), *LengthBinder.GetInputName().ToString())
329     Записывает в EndFrame.Value значение TNumericLimits<int32>::Max()
332   Вызывает SetRange(TRange<FFrameNumber>(StartFrame, EndFrame))
334 Иначе
336   Вызывает SetRange(TRange<FFrameNumber>( TRangeBound<FFrameNumber>(FFrameNumber(0)), TRangeBound<FFrameNumber>()))
341 Записывает в NumLoops значение NumLoopsBinder.IsValid() ? NumLoopsBinder.GetValue<int32>() : 1
343 Записывает в bStartTimeIncludedInFirstLoopOnly значение StartTimeIncludedInFirstLoopOnlyBinder.IsValid() ? StartTimeIncludedInFirstLoopOnlyBinder.GetValue<bool>() : false
```

<a id="sym-387295"></a>

## UMovieSceneNiagaraEmitterSection::UpdateSectionFromKeyModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 347 · function

```
void UMovieSceneNiagaraEmitterSection::UpdateSectionFromKeyModules(FChannelAndModules & ChannelAndModules,const FFrameRate & InTickResolution)
```

AST · строки 347–368

```
349 Объявляет — TMovieSceneChannelData<FNiagaraEmitterSectionKey> ChannelData = ChannelAndModules.Channel.GetData();
350 Вызывает ChannelData.Reset()
351 Перебор — for (FModuleAndBinders& ModuleAndBinders : ChannelAndModules.ModulesAndBinders)
353   Вызывает checkf(ModuleAndBinders.TimeBinder.IsValid() && ModuleAndBinders.ValueBinder.IsValid(), TEXT("Input binders are no longer valid"))
354   Объявляет — float Time = ModuleAndBinders.TimeBinder.GetValue<float>();
356   Объявляет — TArray<uint8> Value = ModuleAndBinders.ValueBinder.GetData();
357   Объявляет — FNiagaraVariable KeyVariable(ChannelAndModules.ValueInputType, ChannelAndModules.ValueInputName);
358   Вызывает KeyVariable.SetData(Value.GetData())
360   Объявляет — FNiagaraEmitterSectionKey ModuleKey;
361   Записывает в ModuleKey.ModuleId значение ModuleAndBinders.Module->NodeGuid
362   Записывает в ModuleKey.Value значение KeyVariable
365   Объявляет — FFrameNumber KeyFrameNumber = GetInclusiveStartFrame() + (Time * InTickResolution).RoundToFrame();
366   Вызывает ChannelData.AddKey(KeyFrameNumber, ModuleKey)
```

<a id="sym-387296"></a>

## UMovieSceneNiagaraEmitterSection::UpdateModulesFromSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 370 · function

```
void UMovieSceneNiagaraEmitterSection::UpdateModulesFromSection(const FFrameRate & InTickResolution)
```

AST · строки 370–377

```
372 Вызывает UpdateTimeRangeModuleFromSection(InTickResolution)
373 Перебор — for (FChannelAndModules& ChannelAndModules : ChannelsAndModules)
375   Вызывает UpdateKeyModulesFromSection(ChannelAndModules, InTickResolution)
```

<a id="sym-387297"></a>

## UMovieSceneNiagaraEmitterSection::UpdateTimeRangeModuleFromSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 379 · function

```
void UMovieSceneNiagaraEmitterSection::UpdateTimeRangeModuleFromSection(const FFrameRate & InTickResolution)
```

AST · строки 379–423

```
381 Объявляет — bool bUseStartTime = UseStartTimeBinder.IsValid() == false || UseStartTimeBinder.GetValue<bool>();
382 Если (bUseStartTime)
384   Если (StartTimeBinder.IsValid() && LengthBinder.IsValid())
386     Объявляет — float StartTime = (float)InTickResolution.AsSeconds(GetInclusiveStartFrame());
387     Объявляет — float EndTime = (float)InTickResolution.AsSeconds(GetExclusiveEndFrame());
389     Вызывает StartTimeBinder.SetValue<float>(StartTime)
390     Вызывает LengthBinder.SetValue<float>(EndTime - StartTime)
393 Иначе
395   Если (LengthBinder.IsValid())
397     Объявляет — float StartTime = (float)InTickResolution.AsSeconds(GetInclusiveStartFrame());
398     Объявляет — float EndTime = (float)InTickResolution.AsSeconds(GetExclusiveEndFrame());
399     Объявляет — float Length = EndTime - StartTime;
400     Если (StartTime != 0.0f)
403       Объявляет — FFrameNumber StartFrame = 0;
404       Объявляет — FFrameNumber EndFrame = (LengthBinder.GetValue<float>() * InTickResolution).RoundToFrame();
405       Вызывает SetRange(TRange<FFrameNumber>(StartFrame, EndFrame))
407     Иначе
409       Вызывает LengthBinder.SetValue<float>(Length)
414 Если (NumLoopsBinder.IsValid())
416   Вызывает NumLoopsBinder.SetValue<int32>(NumLoops)
419 Если (StartTimeIncludedInFirstLoopOnlyBinder.IsValid())
421   Вызывает StartTimeIncludedInFirstLoopOnlyBinder.SetValue<bool>(bStartTimeIncludedInFirstLoopOnly)
```

<a id="sym-387298"></a>

## UMovieSceneNiagaraEmitterSection::UpdateKeyModulesFromSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 425 · function

```
void UMovieSceneNiagaraEmitterSection::UpdateKeyModulesFromSection(FChannelAndModules & ChannelAndModules,const FFrameRate & InTickResolution)
```

AST · строки 425–522

```
429 Объявляет — TArray<UNiagaraNodeFunctionCall*> ModulesWithMissingKeys;
430 Объявляет — TSet<int32> SynchronizedKeyIndices;
431 Перебор — for (FModuleAndBinders& ModuleAndBinders : ChannelAndModules.ModulesAndBinders)
433   Объявляет — bool bKeyFound = false;
434   Цикл — for (int32 i = 0; i < ChannelAndModules.Channel.GetValues().Num(); i++)
436     Если (ChannelAndModules.Channel.GetValues()[i].ModuleId == ModuleAndBinders.Module->NodeGuid)
438       Записывает в bKeyFound значение true
441       Объявляет — float ModuleTime = (float)InTickResolution.AsSeconds(ChannelAndModules.Channel.GetTimes()[i] - GetInclusiveStartFrame());
443       Вызывает ModuleAndBinders.TimeBinder.SetValue<float>(ModuleTime)
444       Вызывает ModuleAndBinders.ValueBinder.SetData(ChannelAndModules.Channel.GetValues()[i].Value.GetData(), ChannelAndModules.ValueInputType.GetSize())
445       Вызывает SynchronizedKeyIndices.Add(i)
446       Выходит из ближайшего цикла или switch — break;
450   Если (bKeyFound == false)
452     Вызывает ModulesWithMissingKeys.Add(ModuleAndBinders.Module.Get())
457 Объявляет — TArray<uint32> NewKeysIndices;
458 Цикл — for (int32 i = 0; i < ChannelAndModules.Channel.GetValues().Num(); i++)
460   Если (SynchronizedKeyIndices.Contains(i) == false)
462     Вызывает NewKeysIndices.Add(i)
467 Перебор — for (UNiagaraNodeFunctionCall* ModuleWithMissingKey : ModulesWithMissingKeys)
469   Вызывает ChannelAndModules.ModulesAndBinders.RemoveAll( [=](FModuleAndBinders& ModuleAndBinders) { return ModuleAndBinders.Module == ModuleWithMissingKey; })
471   Вызывает FNiagaraStackGraphUtilities::RemoveModuleFromStack(GetSystemViewModel().GetSystem(), GetEmitterHandleViewModel()->GetId(), *ModuleWithMissingKey)
475 Объявляет — const FVersionedNiagaraEmitterData* EmitterData = GetEmitterHandleViewModel()->GetEmitterHandle()->GetEmitterData();
476 Если (NewKeysIndices.Num() > 0 && EmitterData)
478   Объявляет — UNiagaraScript* EmitterUpdateScript = EmitterData->GetScript(ENiagaraScriptUsage::EmitterUpdateScript, FGuid());
479   Объявляет — UNiagaraScript* SystemUpdateScript = GetSystemViewModel().GetSystem().GetSystemUpdateScript();
480   Объявляет — TArray<UNiagaraScript*> BinderDependentScripts;
481   Вызывает BinderDependentScripts.Add(SystemUpdateScript)
483   Объявляет — UNiagaraScriptSource* EmitterUpdateSource = CastChecked<UNiagaraScriptSource>(EmitterUpdateScript->GetLatestSource());
484   Объявляет — UNiagaraNodeOutput* EmitterUpdateOutputNode = EmitterUpdateSource->NodeGraph->FindOutputNode(ENiagaraScriptUsage::EmitterUpdateScript);
486   Объявляет — bool bRequired = true;
487   Объявляет — FText TimeErrorText;
489   Перебор — for (int32 NewKeyIndex : NewKeysIndices)
491     Объявляет — FFrameNumber NewFrame = ChannelAndModules.Channel.GetTimes()[NewKeyIndex];
492     Объявляет — FNiagaraEmitterSectionKey NewKey = ChannelAndModules.Channel.GetValues()[NewKeyIndex];
494     Объявляет — UNiagaraNodeFunctionCall* AddedModule = FNiagaraStackGraphUtilities::AddScriptModuleToStack(ChannelAndModules.KeyedScript.Get(), *EmitterUpdateOutputNode);
495     Объявляет — FModuleAndBinders AddedModuleAndBinders;
496     Объявляет — FText UnusedError;
497     Вызывает TrySetupModuleAndBinders(*AddedModule, AddedModuleAndBinders, UnusedError)
500     Объявляет — float NewModuleTime = (float)InTickResolution.AsSeconds(NewFrame - GetInclusiveStartFrame());
501     Вызывает AddedModuleAndBinders.TimeBinder.SetValue<float>(NewModuleTime)
503     Если (NewKey.ModuleId.IsValid())
506       Вызывает AddedModuleAndBinders.ValueBinder.SetData(NewKey.Value.GetData(), NewKey.Value.GetType().GetSize())
508     Иначе
512       Вызывает NewKey.Value.SetName(ChannelAndModules.ValueInputName)
513       Вызывает NewKey.Value.SetType(ChannelAndModules.ValueInputType)
514       Вызывает NewKey.Value.SetData(AddedModuleAndBinders.ValueBinder.GetData().GetData())
517     Записывает в NewKey.ModuleId значение AddedModule->NodeGuid
518     Вызывает ChannelAndModules.Channel.GetData().UpdateOrAddKey(NewFrame, NewKey)
519     Вызывает ChannelAndModules.ModulesAndBinders.Add(AddedModuleAndBinders)
```

<a id="sym-387299"></a>

## UMovieSceneNiagaraEmitterSection::UpdateKeyModulesFromSection::__anondb4846250202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 470 · function

```
UMovieSceneNiagaraEmitterSection::UpdateKeyModulesFromSection::__anondb4846250202(FModuleAndBinders& ModuleAndBinders)
```

Лямбда AST · строки 470–470

```
470 Захват лямбды — [=]
470 Возвращает ModuleAndBinders.Module == ModuleWithMissingKey
```

<a id="sym-387300"></a>

## UMovieSceneNiagaraEmitterSection::ReconstructChannelProxy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 524 · function

```
void UMovieSceneNiagaraEmitterSection::ReconstructChannelProxy()
```

AST · строки 524–541

```
526 Объявляет — FMovieSceneChannelProxyData Channels;
527 Объявляет — int32 ChannelIndex = 0;
528 Перебор — for (FChannelAndModules& ChannelAndModules : ChannelsAndModules)
530   Объявляет — FNiagaraParameterHandle InputHandle(ChannelAndModules.ValueInputName);
531   Объявляет — FText DisplayName = FText::Format(LOCTEXT("CurveDisplayNameFormat", "{0} - {1}"), FText::FromString(FName::NameToDisplayString(ChannelAndModules.KeyedScript->GetName(), false)), FText::FromName(InputHandle.GetName()));
534   Объявляет — FMovieSceneChannelMetaData ChannelEditorData(ChannelAndModules.ValueInputName, DisplayName);
535   Записывает в ChannelEditorData.SortOrder значение ChannelIndex++
536   Записывает в ChannelEditorData.bCanCollapseToTrack значение false
537   Вызывает Channels.Add(ChannelAndModules.Channel, ChannelEditorData)
540 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-387301"></a>

## UMovieSceneNiagaraEmitterSection::GetNumLoops

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.cpp, строка 543 · function

```
int32 UMovieSceneNiagaraEmitterSection::GetNumLoops() const
```

AST · строки 543–546

```
545 Возвращает NumLoops
```

<a id="sym-387302"></a>

## MovieSceneClipboard::GetKeyTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 35 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 35–38

```
37 Возвращает "FNiagaraEmitterSectionKey"
```

<a id="sym-387303"></a>

## FMovieSceneNiagaraEmitterChannel::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 51 · function

```
TMovieSceneChannelData<FNiagaraEmitterSectionKey> FMovieSceneNiagaraEmitterChannel::GetData()
```

AST · строки 51–54

```
53 Возвращает TMovieSceneChannelData<FNiagaraEmitterSectionKey>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-387304"></a>

## FMovieSceneNiagaraEmitterChannel::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 61 · function

```
TMovieSceneChannelData<const FNiagaraEmitterSectionKey> FMovieSceneNiagaraEmitterChannel::GetData() const
```

AST · строки 61–64

```
63 Возвращает TMovieSceneChannelData<const FNiagaraEmitterSectionKey>(&Times, &Values)
```

<a id="sym-387305"></a>

## FMovieSceneNiagaraEmitterChannel::GetTimes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 69 · function

```
TArrayView<const FFrameNumber> FMovieSceneNiagaraEmitterChannel::GetTimes() const
```

AST · строки 69–72

```
71 Возвращает Times
```

<a id="sym-387306"></a>

## FMovieSceneNiagaraEmitterChannel::GetValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 77 · function

```
TArrayView<const FNiagaraEmitterSectionKey> FMovieSceneNiagaraEmitterChannel::GetValues() const
```

AST · строки 77–80

```
79 Возвращает Values
```

<a id="sym-387307"></a>

## FMovieSceneNiagaraEmitterChannel::Evaluate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 89 · prototype

```
bool FMovieSceneNiagaraEmitterChannel::Evaluate(FFrameTime InTime,FNiagaraEmitterSectionKey & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387274)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-387308"></a>

## FMovieSceneNiagaraEmitterChannel::GetKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 93 · prototype

```
void FMovieSceneNiagaraEmitterChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-0388.md#sym-387275)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-387309"></a>

## FMovieSceneNiagaraEmitterChannel::GetKeyTimes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 94 · prototype

```
void FMovieSceneNiagaraEmitterChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-0388.md#sym-387276)

<a id="sym-387310"></a>

## FMovieSceneNiagaraEmitterChannel::SetKeyTimes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 95 · prototype

```
void FMovieSceneNiagaraEmitterChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-0388.md#sym-387277)

<a id="sym-387311"></a>

## FMovieSceneNiagaraEmitterChannel::DuplicateKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 96 · prototype

```
void FMovieSceneNiagaraEmitterChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-0388.md#sym-387278)

<a id="sym-387312"></a>

## FMovieSceneNiagaraEmitterChannel::DeleteKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 97 · prototype

```
void FMovieSceneNiagaraEmitterChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-0388.md#sym-387279)

<a id="sym-387313"></a>

## FMovieSceneNiagaraEmitterChannel::DeleteKeysFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 98 · prototype

```
void FMovieSceneNiagaraEmitterChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-0388.md#sym-387280)

<a id="sym-387314"></a>

## FMovieSceneNiagaraEmitterChannel::RemapTimes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 99 · prototype

```
void FMovieSceneNiagaraEmitterChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-0388.md#sym-387281)

<a id="sym-387315"></a>

## FMovieSceneNiagaraEmitterChannel::ComputeEffectiveRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 100 · prototype

```
TRange<FFrameNumber> FMovieSceneNiagaraEmitterChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387282)

<a id="sym-387316"></a>

## FMovieSceneNiagaraEmitterChannel::GetNumKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 101 · prototype

```
int32 FMovieSceneNiagaraEmitterChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387283)

<a id="sym-387317"></a>

## FMovieSceneNiagaraEmitterChannel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 102 · prototype

```
void FMovieSceneNiagaraEmitterChannel::Reset()
```

[Разбор связанной реализации](symbols-0388.md#sym-387284)

<a id="sym-387318"></a>

## FMovieSceneNiagaraEmitterChannel::Offset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 103 · prototype

```
void FMovieSceneNiagaraEmitterChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-0388.md#sym-387285)

<a id="sym-387319"></a>

## GetKeyStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 121 · prototype

```
TSharedPtr<FStructOnScope> GetKeyStruct(TMovieSceneChannelHandle<FMovieSceneNiagaraEmitterChannel> Channel,FKeyHandle InHandle)
```

[Разбор связанной реализации](symbols-0388.md#sym-387286)

<a id="sym-387320"></a>

## UMovieSceneNiagaraEmitterSection::TryAddModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 149 · prototype

```
bool UMovieSceneNiagaraEmitterSection::TryAddModule(UNiagaraNodeFunctionCall & InModule,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387287)

<a id="sym-387321"></a>

## UMovieSceneNiagaraEmitterSection::MakeSectionInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 150 · prototype

```
TSharedRef<ISequencerSection> UMovieSceneNiagaraEmitterSection::MakeSectionInterface()
```

[Разбор связанной реализации](symbols-0388.md#sym-387292)

<a id="sym-387322"></a>

## UMovieSceneNiagaraEmitterSection::UpdateSectionFromModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 151 · prototype

```
void UMovieSceneNiagaraEmitterSection::UpdateSectionFromModules(const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387293)

<a id="sym-387323"></a>

## UMovieSceneNiagaraEmitterSection::UpdateModulesFromSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 152 · prototype

```
void UMovieSceneNiagaraEmitterSection::UpdateModulesFromSection(const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387296)

<a id="sym-387324"></a>

## UMovieSceneNiagaraEmitterSection::GetNumLoops

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 154 · prototype

```
int32 UMovieSceneNiagaraEmitterSection::GetNumLoops() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387301)

<a id="sym-387325"></a>

## UMovieSceneNiagaraEmitterSection::LoopLengthIncludesStartTimeOffset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 155 · prototype

```
bool UMovieSceneNiagaraEmitterSection::LoopLengthIncludesStartTimeOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-387326"></a>

## UMovieSceneNiagaraEmitterSection::TryAddTimeRangeModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 158 · prototype

```
bool UMovieSceneNiagaraEmitterSection::TryAddTimeRangeModule(UNiagaraNodeFunctionCall & InModule,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387288)

<a id="sym-387327"></a>

## UMovieSceneNiagaraEmitterSection::TryAddKeyModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 160 · prototype

```
bool UMovieSceneNiagaraEmitterSection::TryAddKeyModule(UNiagaraNodeFunctionCall & InModule,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387289)

<a id="sym-387328"></a>

## UMovieSceneNiagaraEmitterSection::TrySetupModuleAndBinders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 162 · prototype

```
bool UMovieSceneNiagaraEmitterSection::TrySetupModuleAndBinders(UNiagaraNodeFunctionCall & Module,FModuleAndBinders & InOutModuleAndBinders,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387291)

<a id="sym-387329"></a>

## UMovieSceneNiagaraEmitterSection::UpdateSectionFromTimeRangeModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 164 · prototype

```
void UMovieSceneNiagaraEmitterSection::UpdateSectionFromTimeRangeModule(const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387294)

<a id="sym-387330"></a>

## UMovieSceneNiagaraEmitterSection::UpdateSectionFromKeyModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 165 · prototype

```
void UMovieSceneNiagaraEmitterSection::UpdateSectionFromKeyModules(FChannelAndModules & ChannelAndModules,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387295)

<a id="sym-387331"></a>

## UMovieSceneNiagaraEmitterSection::UpdateTimeRangeModuleFromSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 167 · prototype

```
void UMovieSceneNiagaraEmitterSection::UpdateTimeRangeModuleFromSection(const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387297)

<a id="sym-387332"></a>

## UMovieSceneNiagaraEmitterSection::UpdateKeyModulesFromSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 168 · prototype

```
void UMovieSceneNiagaraEmitterSection::UpdateKeyModulesFromSection(FChannelAndModules & ChannelAndModules,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0388.md#sym-387298)

<a id="sym-387333"></a>

## UMovieSceneNiagaraEmitterSection::ReconstructChannelProxy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/MovieSceneNiagaraEmitterSection.h, строка 170 · prototype

```
void UMovieSceneNiagaraEmitterSection::ReconstructChannelProxy()
```

[Разбор связанной реализации](symbols-0388.md#sym-387300)

<a id="sym-387334"></a>

## FNiagaraEmitterSection::FNiagaraEmitterSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.cpp, строка 14 · function

```
FNiagaraEmitterSection::FNiagaraEmitterSection(UMovieSceneNiagaraEmitterSection & InEmitterSection)
```

AST · строки 14–17

```
16 Записывает в EmitterSection значение &InEmitterSection
```

<a id="sym-387335"></a>

## FNiagaraEmitterSection::GetSectionObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.cpp, строка 19 · function

```
UMovieSceneSection * FNiagaraEmitterSection::GetSectionObject(void)
```

Возвращает результат EmitterSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает EmitterSection.Get()
```

<a id="sym-387336"></a>

## FNiagaraEmitterSection::GetSectionHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.cpp, строка 24 · function

```
float FNiagaraEmitterSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

Возвращает результат ViewDensity.UniformHeight.Get с аргументами 20.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает ViewDensity.UniformHeight.Get(20.0f)
```

<a id="sym-387337"></a>

## FNiagaraEmitterSection::OnPaintSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.cpp, строка 29 · function

```
int32 FNiagaraEmitterSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

Возвращает результат InPainter.PaintSectionBackground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–70

```
31 Возвращает InPainter.PaintSectionBackground()
```

<a id="sym-387338"></a>

## FNiagaraEmitterSection::GetSectionTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.cpp, строка 72 · function

```
FText FNiagaraEmitterSection::GetSectionTitle(void) const
```

AST · строки 72–83

```
74 Если (UMovieSceneNiagaraEmitterSection* SectionObj = EmitterSection.Get())
76   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleviewModel = SectionObj->GetEmitterHandleViewModel();
77   Если (EmitterHandleviewModel.IsValid())
79     Возвращает EmitterHandleviewModel->GetNameText()
82 Возвращает FText()
```

<a id="sym-387339"></a>

## FNiagaraEmitterSection::FNiagaraEmitterSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.h, строка 15 · prototype

```
FNiagaraEmitterSection::FNiagaraEmitterSection(UMovieSceneNiagaraEmitterSection & InEmitterSection)
```

[Разбор связанной реализации](symbols-0388.md#sym-387334)

<a id="sym-387340"></a>

## FNiagaraEmitterSection::GetSectionObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.h, строка 18 · prototype

```
UMovieSceneSection * FNiagaraEmitterSection::GetSectionObject(void)
```

[Разбор связанной реализации](symbols-0388.md#sym-387335)

Комментарий исходника

```
~ ISequencerSection interface
```

<a id="sym-387341"></a>

## FNiagaraEmitterSection::OnPaintSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.h, строка 19 · prototype

```
int32 FNiagaraEmitterSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387337)

<a id="sym-387342"></a>

## FNiagaraEmitterSection::GetSectionTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.h, строка 20 · prototype

```
FText FNiagaraEmitterSection::GetSectionTitle(void) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387338)

<a id="sym-387343"></a>

## FNiagaraEmitterSection::GetSectionHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Sequencer/NiagaraSequence/Sections/NiagaraEmitterSection.h, строка 21 · prototype

```
float FNiagaraEmitterSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387336)

<a id="sym-387344"></a>

## SNiagaraDistributionIntPropertyWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 37 · function

```
SNiagaraDistributionIntPropertyWidget::SLATE_BEGIN_ARGS(SNiagaraDistributionIntPropertyWidget)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-387345"></a>

## SNiagaraDistributionIntPropertyWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 38 · prototype

```
SNiagaraDistributionIntPropertyWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-387346"></a>

## SNiagaraDistributionIntPropertyWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 40 · function

```
void SNiagaraDistributionIntPropertyWidget::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle,UObject * InOwnerObject,FNiagaraDistributionRangeInt * InDistribution)
```

AST · строки 40–81

```
42 Записывает в WeakPropertyHandle значение InPropertyHandle
43 Записывает в WeakOwnerObject значение InOwnerObject
44 Записывает в Distribution значение InDistribution
45 Записывает в WidgetCustomizationOptions значение FNiagaraInputParameterCustomization::MakeFromProperty(InPropertyHandle)
47 Объявляет — static const FName UnitsName("Units");
48 Если (InPropertyHandle->HasMetaData(UnitsName))
50   Объявляет — FString UnitString = InPropertyHandle->GetMetaData(UnitsName);
51   Объявляет — TOptional<EUnit> PropertyUnit = FUnitConversion::UnitFromString(*UnitString);
52   Записывает в DisplayUnit значение PropertyUnit.Get(EUnit::Unspecified)
55 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(FMargin(0)) .OnGetMenuContent(this, &SNiagaraDistributionIntPropertyWidget::OnGetDistributionModeMenuContent) .ButtonContent() [ SNew(SImage) .Image(this, &SNiagaraDistributionIntPropertyWidget::GetDistributionModeBrush) .ToolTipText(this, &SNiagaraDistributionIntPropertyWidget::GetDistributionModeToolTip) ] ] + SHorizontalBox::Slot() [ SAssignNew(ContentBox, SBox) [ ConstructContentForMode() ] ] ]
```

<a id="sym-387347"></a>

## SNiagaraDistributionIntPropertyWidget::~SNiagaraDistributionIntPropertyWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 83 · function

```
SNiagaraDistributionIntPropertyWidget::~SNiagaraDistributionIntPropertyWidget()
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-387348"></a>

## SNiagaraDistributionIntPropertyWidget::GetDistributionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 87 · function

```
ENiagaraDistributionEditorMode SNiagaraDistributionIntPropertyWidget::GetDistributionMode() const
```

AST · строки 87–104

```
89 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
90 Объявляет — UObject* OwnerObject = WeakOwnerObject.Get();
91 Если (PropertyHandle.IsValid() && OwnerObject && Distribution)
93   Выбор ветви — switch (Distribution->Mode)
95     Ветка ENiagaraDistributionMode::Array
95       Возвращает ENiagaraDistributionEditorMode::Array
96     Ветка ENiagaraDistributionMode::Binding
96       Возвращает ENiagaraDistributionEditorMode::Binding
98     Ветка ENiagaraDistributionMode::UniformConstant
98       Возвращает ENiagaraDistributionEditorMode::UniformConstant
99     Ветка ENiagaraDistributionMode::UniformRange
99       Возвращает ENiagaraDistributionEditorMode::UniformRange
100     Ветка default
100       Выходит из ближайшего цикла или switch — break;
103 Возвращает ENiagaraDistributionEditorMode::UniformConstant
```

<a id="sym-387349"></a>

## SNiagaraDistributionIntPropertyWidget::SetDistributionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 106 · function

```
void SNiagaraDistributionIntPropertyWidget::SetDistributionMode(ENiagaraDistributionEditorMode NewMode)
```

AST · строки 106–129

```
108 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
109 Объявляет — UObject* OwnerObject = WeakOwnerObject.Get();
110 Если (PropertyHandle.IsValid() && OwnerObject && Distribution)
112   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetDistributionMode", "Set distribution mode"));
113   Вызывает OwnerObject->Modify()
114   Вызывает PropertyHandle->NotifyPreChange()
116   Выбор ветви — switch (NewMode)
118     Ветка ENiagaraDistributionEditorMode::Array
118       Записывает в Distribution->Mode значение ENiagaraDistributionMode::Array
118       Выходит из ближайшего цикла или switch — break;
119     Ветка ENiagaraDistributionEditorMode::Binding
119       Записывает в Distribution->Mode значение ENiagaraDistributionMode::Binding
119       Выходит из ближайшего цикла или switch — break;
121     Ветка ENiagaraDistributionEditorMode::UniformConstant
121       Записывает в Distribution->Mode значение ENiagaraDistributionMode::UniformConstant
121       Выходит из ближайшего цикла или switch — break;
122     Ветка ENiagaraDistributionEditorMode::UniformRange
122       Записывает в Distribution->Mode значение ENiagaraDistributionMode::UniformRange
122       Выходит из ближайшего цикла или switch — break;
123     Ветка default
123       Выходит из ближайшего цикла или switch — break;
125   Вызывает ContentBox->SetContent(ConstructContentForMode())
127   Вызывает PropertyHandle->NotifyPostChange(bContinuousChangeActive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-387350"></a>

## SNiagaraDistributionIntPropertyWidget::IsDistributionModeSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 131 · function

```
bool SNiagaraDistributionIntPropertyWidget::IsDistributionModeSelected(ENiagaraDistributionEditorMode Mode) const
```

AST · строки 131–134

```
133 Возвращает Mode == GetDistributionMode()
```

<a id="sym-387351"></a>

## SNiagaraDistributionIntPropertyWidget::OnGetDistributionModeMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 136 · function

```
TSharedRef<SWidget> SNiagaraDistributionIntPropertyWidget::OnGetDistributionModeMenuContent()
```

AST · строки 136–182

```
138 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
140 Объявляет — TArray<ENiagaraDistributionEditorMode, TInlineAllocator<3>> SupportedModes;
142 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
143 Если (PropertyHandle.IsValid())
145   Объявляет — const FName DisableBindingDistributionName("DisableBindingDistribution");
146   Если (!PropertyHandle->HasMetaData(DisableBindingDistributionName))
148     Вызывает SupportedModes.Add(ENiagaraDistributionEditorMode::Binding)
155   Объявляет — const FName ArrayBindingDistributionName("DisableArrayDistribution");
156   Если (!PropertyHandle->HasMetaData(ArrayBindingDistributionName))
161   Вызывает SupportedModes.Add(ENiagaraDistributionEditorMode::UniformConstant)
162   Вызывает SupportedModes.Add(ENiagaraDistributionEditorMode::UniformRange)
165 Перебор — for (ENiagaraDistributionEditorMode SupportedMode : SupportedModes)
167   Вызывает MenuBuilder.AddMenuEntry( FNiagaraDistributionEditorUtilities::DistributionModeToDisplayName(SupportedMode), FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText(SupportedMode), FNiagaraDistributionEditorUtilities::DistributionModeToIcon(SupportedMode), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraDistributionIntPropertyWidget::SetDistributionMode, SupportedMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNiagaraDistributionIntPropertyWidget::IsDistributionModeSelected, SupportedMode) ), NAME_None, EUserInterfaceActionType::RadioButton )
181 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-387352"></a>

## SNiagaraDistributionIntPropertyWidget::GetDistributionModeBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 184 · function

```
const FSlateBrush * SNiagaraDistributionIntPropertyWidget::GetDistributionModeBrush() const
```

AST · строки 184–187

```
186 Возвращает FNiagaraDistributionEditorUtilities::DistributionModeToIconBrush(GetDistributionMode())
```

<a id="sym-387353"></a>

## SNiagaraDistributionIntPropertyWidget::GetDistributionModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 189 · function

```
FText SNiagaraDistributionIntPropertyWidget::GetDistributionModeToolTip() const
```

AST · строки 189–192

```
191 Возвращает FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText(GetDistributionMode())
```

<a id="sym-387354"></a>

## SNiagaraDistributionIntPropertyWidget::ConstructContentForMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 194 · function

```
TSharedRef<SWidget> SNiagaraDistributionIntPropertyWidget::ConstructContentForMode()
```

AST · строки 194–243

```
196 Объявляет — const ENiagaraDistributionEditorMode Mode = GetDistributionMode();
197 Если (Mode == ENiagaraDistributionEditorMode::Binding)
199   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ConstructBindingWidget() ]
222 Иначе
222   Если (Mode == ENiagaraDistributionEditorMode::UniformConstant)
224     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ConstructCustomizableWidget(0) ]
230   Иначе
230     Если (Mode == ENiagaraDistributionEditorMode::UniformRange)
232       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ConstructIntWidget(0, LOCTEXT("MinLabel", "Min")) ] + SHorizontalBox::Slot() [ ConstructIntWidget(1, LOCTEXT("MaxLabel", "Max")) ]
242 Возвращает SNullWidget::NullWidget
```

<a id="sym-387355"></a>

## SNiagaraDistributionIntPropertyWidget::ConstructIntWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 245 · function

```
TSharedRef<SWidget> SNiagaraDistributionIntPropertyWidget::ConstructIntWidget(int32 ValueIndex,const FText & LabelText)
```

AST · строки 245–276

```
247 Объявляет — TSharedRef<SWidget> LabelWidget = SNullWidget::NullWidget;
248 Если ( !LabelText.IsEmpty() )
250   Записывает в LabelWidget значение SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LabelText)
256 Возвращает SNew(SNumericEntryBox<int32>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value(this, &SNiagaraDistributionIntPropertyWidget::GetValue, ValueIndex) .OnValueChanged(this, &SNiagaraDistributionIntPropertyWidget::ValueChanged, ValueIndex) .OnValueCommitted(this, &SNiagaraDistributionIntPropertyWidget::ValueCommitted, ValueIndex) .OnBeginSliderMovement(this, &SNiagaraDistributionIntPropertyWidget::BeginValueSliderMovement) .OnEndSliderMovement(this, &SNiagaraDistributionIntPropertyWidget::EndValueSliderMovement) .AllowSpin(true) .MinValue(TOptional<int32>()) .MaxValue(TOptional<int32>()) .MinSliderValue(TOptional<int32>()) .MaxSliderValue(TOptional<int32>()) .BroadcastValueChangesPerKey(false) .TypeInterface(MakeShareable(new TNumericUnitTypeInterface<int32>(DisplayUnit))) .LabelVAlign(EVerticalAlignment::VAlign_Center) .MinDesiredValueWidth(30) .Label() [ LabelWidget ]
```

<a id="sym-387356"></a>

## SNiagaraDistributionIntPropertyWidget::ConstructCustomizableWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 278 · function

```
TSharedRef<SWidget> SNiagaraDistributionIntPropertyWidget::ConstructCustomizableWidget(int32 ValueIndex)
```

AST · строки 278–285

```
280 Возвращает SNew(SNiagaraIntegerParameterEditor, DisplayUnit, WidgetCustomizationOptions) .Value(this, &SNiagaraDistributionIntPropertyWidget::GetValueInt, ValueIndex) .OnValueChanged(this, &SNiagaraDistributionIntPropertyWidget::ValueChanged, ValueIndex) .OnBeginValueChange(this, &SNiagaraDistributionIntPropertyWidget::BeginValueSliderMovement) .OnEndValueChange(this, &SNiagaraDistributionIntPropertyWidget::EndValueSliderMovement)
```

<a id="sym-387357"></a>

## SNiagaraDistributionIntPropertyWidget::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 287 · function

```
TOptional<int32> SNiagaraDistributionIntPropertyWidget::GetValue(int32 ValueIndex) const
```

AST · строки 287–297

```
289 Объявляет — TOptional<int32> Value;
290 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
291 Объявляет — UObject* OwnerObject = WeakOwnerObject.Get();
292 Если (PropertyHandle.IsValid() && OwnerObject && Distribution)
294   Записывает в Value значение ValueIndex == 0 ? Distribution->Min : Distribution->Max
296 Возвращает Value
```

<a id="sym-387358"></a>

## SNiagaraDistributionIntPropertyWidget::GetValueInt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 299 · function

```
int32 SNiagaraDistributionIntPropertyWidget::GetValueInt(int32 ValueIndex) const
```

AST · строки 299–303

```
301 Объявляет — TOptional<int32> Value = GetValue(ValueIndex);
302 Возвращает Value.Get(0)
```

<a id="sym-387359"></a>

## SNiagaraDistributionIntPropertyWidget::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 305 · function

```
void SNiagaraDistributionIntPropertyWidget::ValueChanged(int32 Value,int32 ValueIndex)
```

AST · строки 305–320

```
307 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
308 Объявляет — UObject* OwnerObject = WeakOwnerObject.Get();
309 Если (PropertyHandle.IsValid() && OwnerObject && Distribution)
311   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetDistributionValue", "Set distribution value"));
312   Вызывает OwnerObject->Modify()
313   Вызывает PropertyHandle->NotifyPreChange()
315   Записывает в Distribution->Min значение (ValueIndex == 0) || Distribution->Mode == ENiagaraDistributionMode::UniformConstant ? Value : Distribution->Min
316   Записывает в Distribution->Max значение (ValueIndex != 0) || Distribution->Mode == ENiagaraDistributionMode::UniformConstant ? Value : Distribution->Max
318   Вызывает PropertyHandle->NotifyPostChange(bContinuousChangeActive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-387360"></a>

## SNiagaraDistributionIntPropertyWidget::ValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 322 · function

```
void SNiagaraDistributionIntPropertyWidget::ValueCommitted(int32 Value,ETextCommit::Type CommitInfo,int32 ValueIndex)
```

AST · строки 322–328

```
324 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
326   Вызывает ValueChanged(Value, ValueIndex)
```

<a id="sym-387361"></a>

## SNiagaraDistributionIntPropertyWidget::BeginValueSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 330 · function

```
void SNiagaraDistributionIntPropertyWidget::BeginValueSliderMovement()
```

Выполняет присваивание bContinuousChangeActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в bContinuousChangeActive значение true
```

<a id="sym-387362"></a>

## SNiagaraDistributionIntPropertyWidget::EndValueSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 335 · function

```
void SNiagaraDistributionIntPropertyWidget::EndValueSliderMovement(int32 Value)
```

Выполняет присваивание bContinuousChangeActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в bContinuousChangeActive значение false
```

<a id="sym-387363"></a>

## SNiagaraDistributionIntPropertyWidget::ConstructBindingWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 345 · function

```
TSharedRef<SWidget> SNiagaraDistributionIntPropertyWidget::ConstructBindingWidget()
```

AST · строки 345–357

```
347 Возвращает SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(FMargin(0)) .OnGetMenuContent(this, &SNiagaraDistributionIntPropertyWidget::OnGetBindingMenuContent) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &SNiagaraDistributionIntPropertyWidget::GetBindingValueName) .IsReadOnly(true) ]
```

<a id="sym-387364"></a>

## SNiagaraDistributionIntPropertyWidget::GetAvailableBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 359 · function

```
TArray<FNiagaraVariableBase> SNiagaraDistributionIntPropertyWidget::GetAvailableBindings() const
```

AST · строки 359–392

```
361 Объявляет — TArray<FNiagaraVariableBase> AvailableBindings;
363 Объявляет — UObject* OwnerObject = WeakOwnerObject.Get();
364 Объявляет — UNiagaraSystem* OwnerSystem = OwnerObject ? OwnerObject->GetTypedOuter<UNiagaraSystem>() : nullptr;
365 Объявляет — const FNiagaraTypeDefinition AllowedTypeDef = Distribution->GetBindingTypeDef();
366 Если (OwnerSystem && AllowedTypeDef.IsValid())
368   Если (UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(OwnerSystem->GetSystemUpdateScript()->GetLatestSource()))
370     Объявляет — TArray<FNiagaraParameterMapHistory> Histories = UNiagaraNodeParameterMapBase::GetParameterMaps(Source->NodeGraph);
371     Перебор — for (const FNiagaraParameterMapHistory& History : Histories)
373       Перебор — for (const FNiagaraVariable& Variable : History.Variables)
375         Если (Variable.GetType() == AllowedTypeDef && Variable.IsInNameSpace(FNiagaraConstants::SystemNamespaceString))
377           Вызывает AvailableBindings.Add(Variable)
383   Перебор — for (const FNiagaraVariableBase& Variable : OwnerSystem->GetExposedParameters().ReadParameterVariables())
385     Если (Variable.GetType() == AllowedTypeDef)
387       Вызывает AvailableBindings.Add(Variable)
391 Возвращает AvailableBindings
```

<a id="sym-387365"></a>

## SNiagaraDistributionIntPropertyWidget::OnGetBindingMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 394 · function

```
TSharedRef<SWidget> SNiagaraDistributionIntPropertyWidget::OnGetBindingMenuContent()
```

AST · строки 394–439

```
396 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
398 Объявляет — const TArray<FNiagaraVariableBase> AvailableBindings = GetAvailableBindings();
399 Если (AvailableBindings.Num() > 0)
401   Перебор — for (const FNiagaraVariableBase& Variable : AvailableBindings)
403     Объявляет — TSharedRef<SWidget> Widget = SNew(SNiagaraParameterName) .ParameterName(Variable.GetName()) .IsReadOnly(true);
407     Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &SNiagaraDistributionIntPropertyWidget::SetBindingValue, Variable) ), Widget )
415 Иначе
417   Объявляет — const FNiagaraTypeDefinition AllowedTypeDef = Distribution->GetBindingTypeDef();
418   Если (AllowedTypeDef.IsValid())
420     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("NoBindings", "No bindings of type '{0}' found"), AllowedTypeDef.GetNameText()), LOCTEXT("NoBindingsDesc", "No bindings for the property type were found."), FSlateIcon(), FUIAction() )
427   Иначе
429     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InvalidTypeDef", "Bindings Unavailable"), LOCTEXT("InvalidTypeDefDesc", "Bindings can not be set on this property."), FSlateIcon(), FUIAction() )
438 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-387366"></a>

## SNiagaraDistributionIntPropertyWidget::GetBindingValueName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 441 · function

```
FName SNiagaraDistributionIntPropertyWidget::GetBindingValueName() const
```

AST · строки 441–445

```
443 Объявляет — UObject* OwnerObject = WeakOwnerObject.Get();
444 Возвращает OwnerObject ? Distribution->ParameterBinding.GetName() : NAME_None
```

<a id="sym-387367"></a>

## SNiagaraDistributionIntPropertyWidget::SetBindingValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 447 · function

```
void SNiagaraDistributionIntPropertyWidget::SetBindingValue(FNiagaraVariableBase Binding)
```

AST · строки 447–463

```
449 Объявляет — UObject* OwnerObject = WeakOwnerObject.Get();
450 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
451 Если (OwnerObject == nullptr || !PropertyHandle.IsValid())
453   Завершает вызов без значения
456 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetBinding", "Set binding value"));
457 Вызывает OwnerObject->Modify()
458 Вызывает PropertyHandle->NotifyPreChange()
460 Записывает в Distribution->ParameterBinding значение Binding
462 Вызывает PropertyHandle->NotifyPostChange(bContinuousChangeActive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-387368"></a>

## FNiagaraDistributionIntPropertyCustomization::MakeIntInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 475 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionIntPropertyCustomization::MakeIntInstance(UObject * OptionalOuter)
```

AST · строки 475–478

```
477 Возвращает MakeShared<FNiagaraDistributionIntPropertyCustomization>(OptionalOuter)
```

<a id="sym-387369"></a>

## FNiagaraDistributionIntPropertyCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 480 · function

```
void FNiagaraDistributionIntPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 480–526

```
482 Объявляет — UObject* OwnerObject = nullptr;
483 Объявляет — FNiagaraDistributionRangeInt* Distribution = nullptr;
485 Объявляет — TArray<UObject*> OuterObjects;
486 Если (UObject* OuterObject = WeakOuterObject.Get())
488   Объявляет — TArray<TSharedPtr<FStructOnScope>> OutStructOnScopes;
489   Вызывает PropertyHandle->GetOuterStructs(OutStructOnScopes)
490   Если (OutStructOnScopes.Num() == 1)
492     Вызывает OuterObjects.Add(OuterObject)
495 Иначе
497   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
500 Если (OuterObjects.Num() == 1)
502   Если (FProperty* Property = PropertyHandle->GetProperty())
504     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
505     Если (StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf(FNiagaraDistributionRangeInt::StaticStruct()))
507       Объявляет — void* ValuePtr = nullptr;
508       Если (PropertyHandle->GetValueData(ValuePtr) == FPropertyAccess::Success)
510         Записывает в OwnerObject значение OuterObjects[0]
511         Записывает в Distribution значение static_cast<FNiagaraDistributionRangeInt*>(ValuePtr)
518 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
522 Операция — HeaderRow.ValueContent() [ SNew(SNiagaraDistributionIntPropertyWidget, PropertyHandle, OwnerObject, Distribution) ]
```

<a id="sym-387370"></a>

## FNiagaraDistributionIntPropertyCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.cpp, строка 528 · function

```
void FNiagaraDistributionIntPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 528–530

```
529 Пустое тело функции.
```

<a id="sym-387371"></a>

## FNiagaraDistributionIntPropertyCustomization::MakeIntInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionIntPropertyCustomization::MakeIntInstance(UObject * OptionalOuter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387368)

<a id="sym-387372"></a>

## FNiagaraDistributionIntPropertyCustomization::MakeIntInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionIntPropertyCustomization::MakeIntInstance()
```

Возвращает результат MakeIntInstance с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает MakeIntInstance(nullptr)
```

<a id="sym-387373"></a>

## FNiagaraDistributionIntPropertyCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.h, строка 15 · prototype

```
void FNiagaraDistributionIntPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0388.md#sym-387369)

<a id="sym-387374"></a>

## FNiagaraDistributionIntPropertyCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.h, строка 16 · prototype

```
void FNiagaraDistributionIntPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0388.md#sym-387370)

<a id="sym-387375"></a>

## FNiagaraDistributionIntPropertyCustomization::FNiagaraDistributionIntPropertyCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionIntPropertyCustomization.h, строка 18 · function

```
FNiagaraDistributionIntPropertyCustomization::FNiagaraDistributionIntPropertyCustomization(UObject * InOuterObject)
```

AST · строки 18–18

```
18 Инициализирует — : WeakOuterObject(InOuterObject)
18 Пустое тело функции.
```

<a id="sym-387376"></a>

## FNiagaraDistributionAdapter::FNiagaraDistributionAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 32 · function

```
FNiagaraDistributionAdapter::FNiagaraDistributionAdapter()
```

AST · строки 32–37

```
33 Инициализирует — : PropertyHandle(nullptr) , OwnerObjectWeak(nullptr) , SourceNumChannels(INDEX_NONE)
36 Пустое тело функции.
```

<a id="sym-387377"></a>

## FNiagaraDistributionAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 39 · function

```
void FNiagaraDistributionAdapter::Initialize(TSharedPtr<IPropertyHandle> InPropertyHandle,UObject * InOwningObject,FNiagaraDistributionBase * InDistribution,int32 InNumChannels)
```

AST · строки 39–69

```
41 Записывает в PropertyHandle значение InPropertyHandle
42 Записывает в OwnerObjectWeak значение TWeakObjectPtr<>(InOwningObject)
43 Записывает в SourceDistribution значение InDistribution
44 Записывает в SourceNumChannels значение InNumChannels
45 Если (IsValid())
48   Если (UNiagaraNotifyOnChanged* OwnerAsNotifyOnChanged = Cast<UNiagaraNotifyOnChanged>(InOwningObject))
50     Вызывает OwnerAsNotifyOnChanged->OnChanged().AddSP(AsShared(), &FNiagaraDistributionAdapter::DistributionPropertyChanged)
52   Иначе
54     Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(AsShared(), &FNiagaraDistributionAdapter::DistributionPropertyChanged))
56   Записывает в bDisplayAsColor значение InDistribution->DisplayAsColor()
57   Записывает в EditorMode значение GetDistributionEditorModeFromSourceMode(SourceNumChannels, bDisplayAsColor, SourceDistribution->Mode)
58   Записывает в EditorNumChannels значение FNiagaraDistributionEditorUtilities::IsUniform(EditorMode) ? 1 : SourceNumChannels
59   Записывает в WidgetCustomizationOptions значение FNiagaraInputParameterCustomization::MakeFromProperty(InPropertyHandle)
61   Объявляет — static const FName UnitsName("Units");
62   Если (PropertyHandle->HasMetaData(UnitsName))
64     Объявляет — FString UnitString = PropertyHandle->GetMetaData(UnitsName);
65     Объявляет — TOptional<EUnit> PropertyUnit = FUnitConversion::UnitFromString(*UnitString);
66     Записывает в DisplayUnit значение PropertyUnit.Get(EUnit::Unspecified)
```

<a id="sym-387378"></a>

## FNiagaraDistributionAdapter::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 71 · function

```
bool FNiagaraDistributionAdapter::IsValid() const
```

AST · строки 71–71

```
71 Возвращает PropertyHandle.IsValid() && SourceDistribution != nullptr
```

<a id="sym-387379"></a>

## FNiagaraDistributionAdapter::GetNumChannels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 73 · function

```
int32 FNiagaraDistributionAdapter::GetNumChannels() const
```

AST · строки 73–73

```
73 Возвращает EditorNumChannels
```

<a id="sym-387380"></a>

## FNiagaraDistributionAdapter::GetChannelDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 75 · function

```
FText FNiagaraDistributionAdapter::GetChannelDisplayName(int32 ChannelIndex) const
```

AST · строки 75–112

```
77 Если (bDisplayAsColor)
79   Выбор ветви — switch (ChannelIndex)
81     Ветка 0
82       Возвращает LOCTEXT("RChannelName", "R")
83     Ветка 1
84       Возвращает LOCTEXT("GChannelName", "G")
85     Ветка 2
86       Возвращает LOCTEXT("BChannelName", "B")
87     Ветка 3
88       Возвращает LOCTEXT("AChannelName", "A")
91 Иначе
93   Объявляет — const EAxisList::Type ComponentAxis = FNiagaraEditorUtilities::VectorComponentToAxis(EditorNumChannels, ChannelIndex);
94   Если (ComponentAxis != EAxisList::None)
96     Возвращает AxisDisplayInfo::GetAxisDisplayNameShort(ComponentAxis)
99   Выбор ветви — switch(ChannelIndex)
101     Ветка 0
102       Возвращает LOCTEXT("XChannelName", "X")
103     Ветка 1
104       Возвращает LOCTEXT("YChannelName", "Y")
105     Ветка 2
106       Возвращает LOCTEXT("ZChannelName", "Z")
107     Ветка 3
108       Возвращает LOCTEXT("WChannelName", "W")
111 Возвращает FText()
```

<a id="sym-387381"></a>

## FNiagaraDistributionAdapter::GetChannelToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 114 · function

```
FText FNiagaraDistributionAdapter::GetChannelToolTip(int32 ChannelIndex) const
```

AST · строки 114–126

```
116 Если (bDisplayAsColor == false)
118   Объявляет — const EAxisList::Type ComponentAxis = FNiagaraEditorUtilities::VectorComponentToAxis(EditorNumChannels, ChannelIndex);
119   Если (ComponentAxis != EAxisList::None)
121     Возвращает AxisDisplayInfo::GetAxisDisplayName(ComponentAxis)
125 Возвращает FText()
```

<a id="sym-387382"></a>

## FNiagaraDistributionAdapter::GetChannelColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 128 · function

```
FSlateColor FNiagaraDistributionAdapter::GetChannelColor(int32 ChannelIndex) const
```

AST · строки 128–151

```
130 Если (EditorNumChannels != 1)
132   Объявляет — EAxisList::Type ComponentAxis = bDisplayAsColor ? EAxisList::None : FNiagaraEditorUtilities::VectorComponentToAxis(EditorNumChannels, ChannelIndex);
133   Если (ComponentAxis != EAxisList::None)
135     Возвращает AxisDisplayInfo::GetAxisColor(ComponentAxis)
138   Выбор ветви — switch (ChannelIndex)
140     Ветка 0
141       Возвращает FSlateColor(EStyleColor::AccentRed)
142     Ветка 1
143       Возвращает FSlateColor(EStyleColor::AccentGreen)
144     Ветка 2
145       Возвращает FSlateColor(EStyleColor::AccentBlue)
146     Ветка 3
147       Возвращает FSlateColor(EStyleColor::AccentWhite)
150 Возвращает FSlateColor(EStyleColor::AccentWhite)
```

<a id="sym-387383"></a>

## FNiagaraDistributionAdapter::GetWidgetCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 153 · function

```
FNiagaraInputParameterCustomization FNiagaraDistributionAdapter::GetWidgetCustomization()
```

AST · строки 153–156

```
155 Возвращает WidgetCustomizationOptions
```

<a id="sym-387384"></a>

## FNiagaraDistributionAdapter::GetDisplayUnit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 158 · function

```
EUnit FNiagaraDistributionAdapter::GetDisplayUnit()
```

AST · строки 158–161

```
160 Возвращает DisplayUnit
```

<a id="sym-387385"></a>

## FNiagaraDistributionAdapter::GetSupportedDistributionModes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 163 · function

```
void FNiagaraDistributionAdapter::GetSupportedDistributionModes(TArray<ENiagaraDistributionEditorMode> & OutSupportedModes) const
```

AST · строки 163–239

```
165 Объявляет — const FProperty* Property = PropertyHandle ? PropertyHandle->GetProperty() : nullptr;
166 Если (SourceDistribution == nullptr)
168   Завершает вызов без значения
171 Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::Array, Property) )
173   Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::Array)
176 Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::Binding, Property))
178   Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::Binding)
180   Объявляет — const FNiagaraStatelessExpressionTypeData& TypeData = FNiagaraStatelessExpressionTypeData::GetTypeData(SourceDistribution->GetBindingTypeDef());
181   Если (TypeData.IsValid())
183     Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::Expression)
187 Если (bDisplayAsColor)
189   Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::NonUniformConstant, Property))
191     Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::ColorConstant)
193   Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::NonUniformRange, Property))
195     Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::ColorRange)
197   Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::ColorGradient, Property))
199     Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::ColorGradient)
201   Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::NonUniformCurve, Property))
203     Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::NonUniformCurve)
206 Иначе
208   Объявляет — const bool bSingleChannel = SourceNumChannels == 1;
210   Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::UniformConstant, Property))
212     Вызывает OutSupportedModes.Add(bSingleChannel ? ENiagaraDistributionEditorMode::Constant : ENiagaraDistributionEditorMode::UniformConstant)
214   Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::UniformRange, Property))
216     Вызывает OutSupportedModes.Add(bSingleChannel ? ENiagaraDistributionEditorMode::Range : ENiagaraDistributionEditorMode::UniformRange)
218   Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::UniformCurve, Property))
220     Вызывает OutSupportedModes.Add(bSingleChannel ? ENiagaraDistributionEditorMode::Curve : ENiagaraDistributionEditorMode::UniformCurve)
223   Если (!bSingleChannel)
225     Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::NonUniformConstant, Property))
227       Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::NonUniformConstant)
229     Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::NonUniformRange, Property))
231       Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::NonUniformRange)
233     Если (SourceDistribution->AllowDistributionMode(ENiagaraDistributionMode::NonUniformCurve, Property))
235       Вызывает OutSupportedModes.Add(ENiagaraDistributionEditorMode::NonUniformCurve)
```

<a id="sym-387386"></a>

## FNiagaraDistributionAdapter::GetDistributionEditorModeFromSourceMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 241 · function

```
ENiagaraDistributionEditorMode FNiagaraDistributionAdapter::GetDistributionEditorModeFromSourceMode(int32 InSourceNumChannels,bool bInDisplayAsColor,ENiagaraDistributionMode InSourceMode,TOptional<ENiagaraDistributionEditorMode> CurrentMode={})
```

AST · строки 241–313

```
243 Если (bInDisplayAsColor)
245   Выбор ветви — switch (InSourceMode)
247     Ветка ENiagaraDistributionMode::Array
248       Возвращает ENiagaraDistributionEditorMode::Array
249     Ветка ENiagaraDistributionMode::Binding
250       Возвращает ENiagaraDistributionEditorMode::Binding
251     Ветка ENiagaraDistributionMode::Expression
252       Возвращает ENiagaraDistributionEditorMode::Expression
253     Ветка ENiagaraDistributionMode::NonUniformConstant
254       Возвращает ENiagaraDistributionEditorMode::ColorConstant
255     Ветка ENiagaraDistributionMode::NonUniformRange
256       Возвращает ENiagaraDistributionEditorMode::ColorRange
257     Ветка ENiagaraDistributionMode::NonUniformCurve
258       Возвращает ENiagaraDistributionEditorMode::NonUniformCurve
259     Ветка ENiagaraDistributionMode::ColorGradient
260       Возвращает ENiagaraDistributionEditorMode::ColorGradient
261     Ветка default
262       Возвращает ENiagaraDistributionEditorMode::ColorConstant
265 Иначе
265   Если (InSourceNumChannels == 1)
267     Выбор ветви — switch (InSourceMode)
269       Ветка ENiagaraDistributionMode::Array
270         Возвращает ENiagaraDistributionEditorMode::Array
271       Ветка ENiagaraDistributionMode::Binding
272         Возвращает ENiagaraDistributionEditorMode::Binding
273       Ветка ENiagaraDistributionMode::Expression
274         Возвращает ENiagaraDistributionEditorMode::Expression
275       Ветка ENiagaraDistributionMode::UniformConstant
276         Возвращает ENiagaraDistributionEditorMode::Constant
277       Ветка ENiagaraDistributionMode::UniformRange
278         Возвращает ENiagaraDistributionEditorMode::Range
279       Ветка ENiagaraDistributionMode::UniformCurve
280         Возвращает ENiagaraDistributionEditorMode::Curve
281       Ветка default
282         Возвращает ENiagaraDistributionEditorMode::Constant
285   Иначе
287     Выбор ветви — switch (InSourceMode)
289       Ветка ENiagaraDistributionMode::Array
290         Возвращает ENiagaraDistributionEditorMode::Array
291       Ветка ENiagaraDistributionMode::Binding
292         Возвращает ENiagaraDistributionEditorMode::Binding
293       Ветка ENiagaraDistributionMode::Expression
294         Возвращает ENiagaraDistributionEditorMode::Expression
295       Ветка ENiagaraDistributionMode::UniformConstant
296         Возвращает ENiagaraDistributionEditorMode::UniformConstant
297       Ветка ENiagaraDistributionMode::NonUniformConstant
298         Возвращает ENiagaraDistributionEditorMode::NonUniformConstant
299       Ветка ENiagaraDistributionMode::UniformRange
300         Возвращает ENiagaraDistributionEditorMode::UniformRange
301       Ветка ENiagaraDistributionMode::NonUniformRange
302         Возвращает ENiagaraDistributionEditorMode::NonUniformRange
303       Ветка ENiagaraDistributionMode::UniformCurve
304         Возвращает ENiagaraDistributionEditorMode::UniformCurve
305       Ветка ENiagaraDistributionMode::NonUniformCurve
306         Возвращает ENiagaraDistributionEditorMode::NonUniformCurve
307       Ветка ENiagaraDistributionMode::ColorGradient
308         Возвращает ENiagaraDistributionEditorMode::ColorGradient
309       Ветка default
310         Возвращает ENiagaraDistributionEditorMode::UniformConstant
```

<a id="sym-387387"></a>

## FNiagaraDistributionAdapter::GetDistributionSourceModeFromEditorMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 315 · function

```
ENiagaraDistributionMode FNiagaraDistributionAdapter::GetDistributionSourceModeFromEditorMode(ENiagaraDistributionEditorMode InEditorMode)
```

AST · строки 315–347

```
317 Выбор ветви — switch (InEditorMode)
319   Ветка ENiagaraDistributionEditorMode::Array
320     Возвращает ENiagaraDistributionMode::Array
321   Ветка ENiagaraDistributionEditorMode::Binding
322     Возвращает ENiagaraDistributionMode::Binding
323   Ветка ENiagaraDistributionEditorMode::Expression
324     Возвращает ENiagaraDistributionMode::Expression
325   Ветка ENiagaraDistributionEditorMode::Constant
326   Ветка ENiagaraDistributionEditorMode::UniformConstant
327     Возвращает ENiagaraDistributionMode::UniformConstant
328   Ветка ENiagaraDistributionEditorMode::NonUniformConstant
329   Ветка ENiagaraDistributionEditorMode::ColorConstant
330     Возвращает ENiagaraDistributionMode::NonUniformConstant
331   Ветка ENiagaraDistributionEditorMode::Range
332   Ветка ENiagaraDistributionEditorMode::UniformRange
333     Возвращает ENiagaraDistributionMode::UniformRange
334   Ветка ENiagaraDistributionEditorMode::NonUniformRange
335   Ветка ENiagaraDistributionEditorMode::ColorRange
336     Возвращает ENiagaraDistributionMode::NonUniformRange
337   Ветка ENiagaraDistributionEditorMode::Curve
338   Ветка ENiagaraDistributionEditorMode::UniformCurve
339     Возвращает ENiagaraDistributionMode::UniformCurve
340   Ветка ENiagaraDistributionEditorMode::NonUniformCurve
341     Возвращает ENiagaraDistributionMode::NonUniformCurve
342   Ветка ENiagaraDistributionEditorMode::ColorGradient
343     Возвращает ENiagaraDistributionMode::ColorGradient
344   Ветка default
345     Возвращает ENiagaraDistributionMode::UniformConstant
```

<a id="sym-387388"></a>

## FNiagaraDistributionAdapter::GetDistributionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 349 · function

```
ENiagaraDistributionEditorMode FNiagaraDistributionAdapter::GetDistributionMode() const
```

AST · строки 349–349

```
349 Возвращает EditorMode
```

<a id="sym-387389"></a>

## FNiagaraDistributionAdapter::SetDistributionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 351 · function

```
void FNiagaraDistributionAdapter::SetDistributionMode(ENiagaraDistributionEditorMode InEditorMode)
```

AST · строки 351–400

```
353 Если (InEditorMode == EditorMode)
355   Завершает вызов без значения
358 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
359 Если (OwnerObject == nullptr)
361   Завершает вызов без значения
364 Объявляет — const ENiagaraDistributionMode NewSourceMode = GetDistributionSourceModeFromEditorMode(InEditorMode);
368 Если (InEditorMode == ENiagaraDistributionEditorMode::ColorGradient && !AreCurveKeyTimesNormalized())
370   Объявляет — const EAppReturnType::Type DialogResponse = FMessageDialog::Open( EAppMsgType::OkCancel, EAppReturnType::Ok, LOCTEXT("TrimKeysForColorGradientDesc", "The color gradient editor only allows keys with a time range between 0.0 and 1.0, your existing curve has values outside of this time range.  Would you like to trim the keys to 0.0 to 1.0 time range?"), LOCTEXT("TrimKeysForColorGradientTitle", "Trim key times 0.0 to 1.0?") );
376   Если (DialogResponse != EAppReturnType::Ok)
378     Завершает вызов без значения
382 Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingDistributionModeInternally, true);
383 Объявляет — const int32 NewEditorNumChannels = FNiagaraDistributionEditorUtilities::IsUniform(InEditorMode) ? 1 : SourceNumChannels;
385 Если (SourceDistribution->Mode != NewSourceMode)
387   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetDistributionModeTransaction", "Set distribution mode"));
388   Вызывает OwnerObject->Modify()
389   Вызывает PropertyHandle->NotifyPreChange()
391   Вызывает MigrateDataFromModeChange(NewSourceMode, NewEditorNumChannels)
392   Записывает в SourceDistribution->Mode значение NewSourceMode
394   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
397 Записывает в EditorNumChannels значение NewEditorNumChannels
398 Записывает в EditorMode значение InEditorMode
399 Вызывает OnDistributionEditorModeChangedDelegate.Broadcast()
```

<a id="sym-387390"></a>

## FNiagaraDistributionAdapter::OnDistributionEditorModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 402 · function

```
FSimpleMulticastDelegate & FNiagaraDistributionAdapter::OnDistributionEditorModeChanged()
```

Границы Ctags · строки 402–405

```
404 Возвращает OnDistributionEditorModeChangedDelegate
```

<a id="sym-387391"></a>

## FNiagaraDistributionAdapter::GetConstantOrRangeValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 407 · function

```
float FNiagaraDistributionAdapter::GetConstantOrRangeValue(int32 ChannelIndex,int32 ValueIndex) const
```

AST · строки 407–419

```
409 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
410 Объявляет — int32 DataIndex = ValueIndex * EditorNumChannels + ChannelIndex;
411 Если (OwnerObject != nullptr && SourceDistribution != nullptr && ChannelIndex < EditorNumChannels && DataIndex < SourceDistribution->ChannelConstantsAndRanges.Num())
416   Возвращает SourceDistribution->ChannelConstantsAndRanges[DataIndex]
418 Возвращает 0.0f
```

<a id="sym-387392"></a>

## FNiagaraDistributionAdapter::SetConstantOrRangeValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 421 · function

```
void FNiagaraDistributionAdapter::SetConstantOrRangeValue(int32 ChannelIndex,int32 ValueIndex,float InValue)
```

AST · строки 421–469

```
423 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
424 Если (OwnerObject == nullptr || ChannelIndex >= EditorNumChannels || GetConstantOrRangeValue(ChannelIndex, ValueIndex) == InValue)
428   Завершает вызов без значения
431 Объявляет — FText TransactionText;
432 Объявляет — int32 RequiredValueCount = 0;
433 Если (FNiagaraDistributionEditorUtilities::IsConstant(GetDistributionMode()))
435   Записывает в TransactionText значение LOCTEXT("SetConstantValueTransaction", "Set constant value")
436   Записывает в RequiredValueCount значение EditorNumChannels
438 Иначе
438   Если (FNiagaraDistributionEditorUtilities::IsRange(GetDistributionMode()))
440     Записывает в TransactionText значение ValueIndex == 0 ? LOCTEXT("SetRangeMinValueTransaction", "Set range min value") : LOCTEXT("SetRangeMaxValueTransaction", "Set range max value")
443     Записывает в RequiredValueCount значение EditorNumChannels * 2
446 Если (bContinuousTransactionPending)
448   Записывает в bContinuousTransactionPending значение false
449   Записывает в ContinuousTransactionIndex значение GEditor->BeginTransaction(TransactionText)
452 Объявляет — TGuardValue<bool> UpdateValueGuard(bUpdatingDistributionValueInternally, true);
453 Объявляет — const FScopedTransaction Transaction(TransactionText, ContinuousTransactionIndex.IsSet() == false);
455 Вызывает OwnerObject->Modify()
456 Вызывает PropertyHandle->NotifyPreChange()
458 Если (SourceDistribution->ChannelConstantsAndRanges.Num() < RequiredValueCount)
460   Вызывает SourceDistribution->ChannelConstantsAndRanges.AddZeroed(RequiredValueCount - SourceDistribution->ChannelConstantsAndRanges.Num())
462 Иначе
462   Если (SourceDistribution->ChannelConstantsAndRanges.Num() > RequiredValueCount)
464     Вызывает SourceDistribution->ChannelConstantsAndRanges.SetNum(RequiredValueCount)
467 Записывает в SourceDistribution->ChannelConstantsAndRanges[ValueIndex * EditorNumChannels + ChannelIndex] значение InValue
468 Вызывает PropertyHandle->NotifyPostChange(bContinuousChangeActive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-387393"></a>

## FNiagaraDistributionAdapter::SetConstantOrRangeValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 471 · function

```
void FNiagaraDistributionAdapter::SetConstantOrRangeValues(int32 ValueIndex,const TArray<float> & InValues)
```

AST · строки 471–535

```
473 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
474 Если (OwnerObject == nullptr || InValues.Num() != EditorNumChannels)
476   Завершает вызов без значения
479 Объявляет — bool bAllChannelsTheSame = true;
480 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ++ChannelIndex)
482   Если (GetConstantOrRangeValue(ChannelIndex, ValueIndex) != InValues[ChannelIndex])
484     Записывает в bAllChannelsTheSame значение false
485     Выходит из ближайшего цикла или switch — break;
489 Если (bAllChannelsTheSame)
491   Завершает вызов без значения
494 Объявляет — FText TransactionText;
495 Объявляет — int32 RequiredValueCount = 0;
496 Если (FNiagaraDistributionEditorUtilities::IsConstant(GetDistributionMode()))
498   Записывает в TransactionText значение LOCTEXT("SetConstantValueTransaction", "Set constant value")
499   Записывает в RequiredValueCount значение EditorNumChannels
501 Иначе
501   Если (FNiagaraDistributionEditorUtilities::IsRange(GetDistributionMode()))
503     Записывает в TransactionText значение ValueIndex == 0 ? LOCTEXT("SetRangeMinValueTransaction", "Set range min value") : LOCTEXT("SetRangeMaxValueTransaction", "Set range max value")
506     Записывает в RequiredValueCount значение EditorNumChannels * 2
509 Если (bContinuousTransactionPending)
511   Записывает в bContinuousTransactionPending значение false
512   Записывает в ContinuousTransactionIndex значение GEditor->BeginTransaction(TransactionText)
515 Объявляет — TGuardValue<bool> UpdateValueGuard(bUpdatingDistributionValueInternally, true);
516 Объявляет — const FScopedTransaction Transaction(TransactionText, ContinuousTransactionIndex.IsSet() == false);
518 Вызывает OwnerObject->Modify()
519 Вызывает PropertyHandle->NotifyPreChange()
521 Если (SourceDistribution->ChannelConstantsAndRanges.Num() < RequiredValueCount)
523   Вызывает SourceDistribution->ChannelConstantsAndRanges.AddZeroed(RequiredValueCount - SourceDistribution->ChannelConstantsAndRanges.Num())
525 Иначе
525   Если (SourceDistribution->ChannelConstantsAndRanges.Num() > RequiredValueCount)
527     Вызывает SourceDistribution->ChannelConstantsAndRanges.SetNum(RequiredValueCount)
530 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ++ChannelIndex)
532   Записывает в SourceDistribution->ChannelConstantsAndRanges[ValueIndex * EditorNumChannels + ChannelIndex] значение InValues[ChannelIndex]
534 Вызывает PropertyHandle->NotifyPostChange(bContinuousChangeActive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-387394"></a>

## FNiagaraDistributionAdapter::GetArrayValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 537 · function

```
TConstArrayView<float> FNiagaraDistributionAdapter::GetArrayValues() const
```

Возвращает результат MakeArrayView с аргументами SourceDistribution->ChannelConstantsAndRanges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает MakeArrayView(SourceDistribution->ChannelConstantsAndRanges)
```

<a id="sym-387395"></a>

## FNiagaraDistributionAdapter::SetArrayValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 542 · function

```
void FNiagaraDistributionAdapter::SetArrayValues(TConstArrayView<float> ArrayData)
```

AST · строки 542–554

```
544 Вызывает check((ArrayData.Num() % GetNumChannels()) == 0)
546 Объявляет — FText TransactionText = LOCTEXT("SetArrayValues", "Set Array Value");
547 Вызывает ExecuteTransaction( LOCTEXT("SetArrayValues", "Set Array Value"), [&]() { SourceDistribution->ChannelConstantsAndRanges = ArrayData; } )
```

<a id="sym-387396"></a>

## FNiagaraDistributionAdapter::SetArrayValues::__anon20075c010102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 550 · function

```
FNiagaraDistributionAdapter::SetArrayValues::__anon20075c010102()
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [&]
551 Записывает в SourceDistribution->ChannelConstantsAndRanges значение ArrayData
```

<a id="sym-387397"></a>

## FNiagaraDistributionAdapter::GetExpressionTypeDef

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 556 · function

```
FNiagaraTypeDefinition FNiagaraDistributionAdapter::GetExpressionTypeDef() const
```

Возвращает результат SourceDistribution->GetBindingTypeDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает SourceDistribution->GetBindingTypeDef()
```

<a id="sym-387398"></a>

## FNiagaraDistributionAdapter::GetExpressionRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 561 · function

```
FInstancedStruct & FNiagaraDistributionAdapter::GetExpressionRoot() const
```

Границы Ctags · строки 561–564

```
563 Возвращает SourceDistribution->ParameterExpression
```

<a id="sym-387399"></a>

## FNiagaraDistributionAdapter::ExecuteTransaction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 566 · function

```
void FNiagaraDistributionAdapter::ExecuteTransaction(FText TransactionText,TFunction<void ()> TransactionFunc)
```

AST · строки 566–586

```
568 Если (UObject* OwnerObject = OwnerObjectWeak.Get())
570   Если (bContinuousTransactionPending)
572     Записывает в bContinuousTransactionPending значение false
573     Записывает в ContinuousTransactionIndex значение GEditor->BeginTransaction(TransactionText)
576   Объявляет — TGuardValue<bool> UpdateValueGuard(bUpdatingDistributionValueInternally, true);
577   Объявляет — const FScopedTransaction Transaction(TransactionText, ContinuousTransactionIndex.IsSet() == false);
579   Вызывает OwnerObject->Modify()
580   Вызывает PropertyHandle->NotifyPreChange()
582   Вызывает TransactionFunc()
584   Вызывает PropertyHandle->NotifyPostChange(bContinuousChangeActive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-387400"></a>

## FNiagaraDistributionAdapter::GetBindingValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 588 · function

```
FNiagaraVariableBase FNiagaraDistributionAdapter::GetBindingValue() const
```

AST · строки 588–596

```
590 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
591 Если (OwnerObject == nullptr)
593   Возвращает FNiagaraVariableBase()
595 Возвращает SourceDistribution->ParameterBinding
```

<a id="sym-387401"></a>

## FNiagaraDistributionAdapter::SetBindingValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 598 · function

```
void FNiagaraDistributionAdapter::SetBindingValue(FNiagaraVariableBase Binding)
```

AST · строки 598–607

```
600 Вызывает ExecuteTransaction( LOCTEXT("SetBinding", "Set binding value"), [&]() { SourceDistribution->ParameterBinding = Binding; } )
```

<a id="sym-387402"></a>

## FNiagaraDistributionAdapter::SetBindingValue::__anon20075c010202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 603 · function

```
FNiagaraDistributionAdapter::SetBindingValue::__anon20075c010202()
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [&]
604 Записывает в SourceDistribution->ParameterBinding значение Binding
```

<a id="sym-387403"></a>

## FNiagaraDistributionAdapter::GetAvailableBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 609 · function

```
TArray<FNiagaraVariableBase> FNiagaraDistributionAdapter::GetAvailableBindings() const
```

AST · строки 609–654

```
611 Объявляет — TArray<FNiagaraVariableBase> AvailableBindings;
612 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
613 Объявляет — UNiagaraSystem* OwnerSystem = OwnerObject ? OwnerObject->GetTypedOuter<UNiagaraSystem>() : nullptr;
614 Объявляет — const FNiagaraTypeDefinition AllowedTypeDef = SourceDistribution->GetBindingTypeDef();
615 Если ( OwnerSystem && AllowedTypeDef.IsValid() )
617   Если (UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(OwnerSystem->GetSystemUpdateScript()->GetLatestSource()))
619     Объявляет — TArray<FNiagaraParameterMapHistory> Histories = UNiagaraNodeParameterMapBase::GetParameterMaps(Source->NodeGraph);
620     Перебор — for (const FNiagaraParameterMapHistory& History : Histories)
622       Перебор — for (const FNiagaraVariable& Variable : History.Variables)
624         Если (Variable.GetType() == AllowedTypeDef && Variable.IsInNameSpace(FNiagaraConstants::SystemNamespaceString))
626           Вызывает AvailableBindings.AddUnique(Variable)
632   Перебор — for (const FNiagaraVariableBase& Variable : OwnerSystem->GetExposedParameters().ReadParameterVariables())
634     Если (Variable.GetType() == AllowedTypeDef)
636       Вызывает AvailableBindings.AddUnique(Variable)
640   Объявляет — TArray<UNiagaraParameterCollection*> AvailableParameterCollections;
641   Вызывает FNiagaraEditorUtilities::GetAvailableParameterCollections(AvailableParameterCollections)
642   Перебор — for (UNiagaraParameterCollection* NPCollection : AvailableParameterCollections)
644     Перебор — for (const FNiagaraVariable& NPCVariable : NPCollection->GetParameters())
646       Если (NPCVariable.GetType() == AllowedTypeDef)
648         Вызывает AvailableBindings.AddUnique(NPCVariable)
653 Возвращает AvailableBindings
```

<a id="sym-387404"></a>

## FNiagaraDistributionAdapter::GetCurveValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 656 · function

```
const FRichCurve * FNiagaraDistributionAdapter::GetCurveValue(int32 ChannelIndex) const
```

AST · строки 656–663

```
658 Если (ChannelIndex < EditorNumChannels && ChannelIndex < SourceDistribution->ChannelCurves.Num())
660   Возвращает &SourceDistribution->ChannelCurves[ChannelIndex]
662 Возвращает nullptr
```

<a id="sym-387405"></a>

## FNiagaraDistributionAdapter::GetCurveValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 665 · function

```
FRichCurve * FNiagaraDistributionAdapter::GetCurveValue(int32 ChannelIndex)
```

AST · строки 665–672

```
667 Если (ChannelIndex < EditorNumChannels && ChannelIndex < SourceDistribution->ChannelCurves.Num())
669   Возвращает &SourceDistribution->ChannelCurves[ChannelIndex]
671 Возвращает nullptr
```

<a id="sym-387406"></a>

## FNiagaraDistributionAdapter::NotifyCurveValueChangedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 674 · function

```
void FNiagaraDistributionAdapter::NotifyCurveValueChangedExternally(int32 ChannelIndex)
```

AST · строки 674–680

```
676 Если (PropertyHandle.IsValid())
678   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-387407"></a>

## FNiagaraDistributionAdapter::SetCurveValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 682 · function

```
void FNiagaraDistributionAdapter::SetCurveValue(int32 ChannelIndex,const FRichCurve & InValue,bool bShouldTransact)
```

AST · строки 682–723

```
684 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
685 Объявляет — const FRichCurve* CurrentValue = GetCurveValue(ChannelIndex);
686 Если (OwnerObject != nullptr && (CurrentValue == nullptr || *CurrentValue != InValue) && ChannelIndex < EditorNumChannels)
690   Объявляет — FText TransactionText = LOCTEXT("SetCurveValueTransaction", "Set curve value");
692   Если (bContinuousTransactionPending)
694     Записывает в bContinuousTransactionPending значение false
695     Записывает в ContinuousTransactionIndex значение GEditor->BeginTransaction(TransactionText)
698   Объявляет — TGuardValue<bool> UpdateValueGuard(bUpdatingDistributionValueInternally, true);
699   Объявляет — const FScopedTransaction Transaction(TransactionText, ContinuousTransactionIndex.IsSet() == false && bShouldTransact);
701   Если (bShouldTransact)
703     Вызывает OwnerObject->Modify()
704     Вызывает PropertyHandle->NotifyPreChange()
707   Объявляет — const int32 RequiredCurveCount = EditorNumChannels;
708   Если (SourceDistribution->ChannelCurves.Num() < RequiredCurveCount)
710     Вызывает SourceDistribution->ChannelCurves.AddDefaulted(RequiredCurveCount - SourceDistribution->ChannelCurves.Num())
712   Иначе
712     Если (SourceDistribution->ChannelCurves.Num() > RequiredCurveCount)
714       Вызывает SourceDistribution->ChannelCurves.SetNum(RequiredCurveCount)
717   Записывает в SourceDistribution->ChannelCurves[ChannelIndex] значение InValue
718   Если (bShouldTransact)
720     Вызывает PropertyHandle->NotifyPostChange(bContinuousChangeActive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-387408"></a>

## FNiagaraDistributionAdapter::AllowInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 725 · function

```
bool FNiagaraDistributionAdapter::AllowInterpolationMode() const
```

AST · строки 725–728

```
727 Возвращает SourceDistribution->AllowInterpolationMode(PropertyHandle ? PropertyHandle->GetProperty() : nullptr)
```

<a id="sym-387409"></a>

## FNiagaraDistributionAdapter::GetInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 730 · function

```
ENiagaraDistributionInterpolationMode FNiagaraDistributionAdapter::GetInterpolationMode() const
```

Возвращает результат SourceDistribution->GetInterpolationMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает SourceDistribution->GetInterpolationMode()
```

<a id="sym-387410"></a>

## FNiagaraDistributionAdapter::SetInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 735 · function

```
void FNiagaraDistributionAdapter::SetInterpolationMode(ENiagaraDistributionInterpolationMode Mode)
```

AST · строки 735–744

```
737 Вызывает ExecuteTransaction( LOCTEXT("SetInterpolationMode", "Set Interpolation Mode"), [&]() { SourceDistribution->SetInterpolationMode(Mode); } )
```

<a id="sym-387411"></a>

## FNiagaraDistributionAdapter::SetInterpolationMode::__anon20075c010302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 740 · function

```
FNiagaraDistributionAdapter::SetInterpolationMode::__anon20075c010302()
```

Лямбда AST · строки 740–742

```
739 Захват лямбды — [&]
741 Вызывает SourceDistribution->SetInterpolationMode(Mode)
```

<a id="sym-387412"></a>

## FNiagaraDistributionAdapter::AllowAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 746 · function

```
bool FNiagaraDistributionAdapter::AllowAddressMode() const
```

AST · строки 746–749

```
748 Возвращает SourceDistribution->AllowAddressMode(PropertyHandle ? PropertyHandle->GetProperty() : nullptr)
```

<a id="sym-387413"></a>

## FNiagaraDistributionAdapter::GetAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 751 · function

```
ENiagaraDistributionAddressMode FNiagaraDistributionAdapter::GetAddressMode() const
```

Возвращает результат SourceDistribution->GetAddressMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает SourceDistribution->GetAddressMode()
```

<a id="sym-387414"></a>

## FNiagaraDistributionAdapter::SetAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 756 · function

```
void FNiagaraDistributionAdapter::SetAddressMode(ENiagaraDistributionAddressMode Mode)
```

AST · строки 756–765

```
758 Вызывает ExecuteTransaction( LOCTEXT("SetAddressMode", "Set Address Mode"), [&]() { SourceDistribution->SetAddressMode(Mode); } )
```

<a id="sym-387415"></a>

## FNiagaraDistributionAdapter::SetAddressMode::__anon20075c010402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 761 · function

```
FNiagaraDistributionAdapter::SetAddressMode::__anon20075c010402()
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [&]
762 Вызывает SourceDistribution->SetAddressMode(Mode)
```

<a id="sym-387416"></a>

## FNiagaraDistributionAdapter::AllowLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 767 · function

```
bool FNiagaraDistributionAdapter::AllowLookupValueMode() const
```

AST · строки 767–770

```
769 Возвращает SourceDistribution->AllowLookupValueMode(PropertyHandle ? PropertyHandle->GetProperty() : nullptr)
```

<a id="sym-387417"></a>

## FNiagaraDistributionAdapter::GetLookupValueModeEnum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 772 · function

```
const UEnum * FNiagaraDistributionAdapter::GetLookupValueModeEnum() const
```

AST · строки 772–778

```
774 Объявляет — FProperty* DistributionProperty = PropertyHandle->GetProperty();
775 Возвращает DistributionProperty != nullptr ? FNiagaraDistributionBase::GetLookupValueModeEnum(DistributionProperty) : nullptr
```

<a id="sym-387418"></a>

## FNiagaraDistributionAdapter::GetLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 780 · function

```
uint8 FNiagaraDistributionAdapter::GetLookupValueMode() const
```

Возвращает результат SourceDistribution->GetLookupValueMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает SourceDistribution->GetLookupValueMode()
```

<a id="sym-387419"></a>

## FNiagaraDistributionAdapter::SetLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 785 · function

```
void FNiagaraDistributionAdapter::SetLookupValueMode(uint8 Mode)
```

AST · строки 785–794

```
787 Вызывает ExecuteTransaction( LOCTEXT("SetLookupValueMode", "Set Lookup Value Mode"), [&]() { SourceDistribution->SetLookupValueMode(Mode); } )
```

<a id="sym-387420"></a>

## FNiagaraDistributionAdapter::SetLookupValueMode::__anon20075c010502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 790 · function

```
FNiagaraDistributionAdapter::SetLookupValueMode::__anon20075c010502()
```

Лямбда AST · строки 790–792

```
789 Захват лямбды — [&]
791 Вызывает SourceDistribution->SetLookupValueMode(Mode)
```

<a id="sym-387421"></a>

## FNiagaraDistributionAdapter::BeginContinuousChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 796 · function

```
void FNiagaraDistributionAdapter::BeginContinuousChange()
```

AST · строки 796–800

```
798 Записывает в bContinuousTransactionPending значение true
799 Записывает в bContinuousChangeActive значение true
```

<a id="sym-387422"></a>

## FNiagaraDistributionAdapter::EndContinuousChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 802 · function

```
void FNiagaraDistributionAdapter::EndContinuousChange()
```

AST · строки 802–812

```
804 Если (ContinuousTransactionIndex.IsSet())
806   Вызывает GEditor->EndTransaction()
808 Записывает в bContinuousTransactionPending значение false
809 Вызывает ContinuousTransactionIndex.Reset()
810 Записывает в bContinuousChangeActive значение false
811 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-387423"></a>

## FNiagaraDistributionAdapter::CancelContinuousChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 814 · function

```
void FNiagaraDistributionAdapter::CancelContinuousChange()
```

AST · строки 814–824

```
816 Если (ContinuousTransactionIndex.IsSet())
818   Вызывает GEditor->CancelTransaction(ContinuousTransactionIndex.GetValue())
820 Записывает в bContinuousTransactionPending значение false
821 Вызывает ContinuousTransactionIndex.Reset()
822 Записывает в bContinuousChangeActive значение false
823 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-387424"></a>

## FNiagaraDistributionAdapter::OnDistributionValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 826 · function

```
FSimpleMulticastDelegate & FNiagaraDistributionAdapter::OnDistributionValueChanged()
```

Границы Ctags · строки 826–829

```
828 Возвращает OnDistributionValueChangedDelegate
```

<a id="sym-387425"></a>

## FNiagaraDistributionAdapter::GetOwners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 831 · function

```
void FNiagaraDistributionAdapter::GetOwners(TArray<UObject * > & OutOwners) const
```

AST · строки 831–838

```
833 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
834 Если (OwnerObject != nullptr)
836   Вызывает OutOwners.AddUnique(OwnerObject)
```

<a id="sym-387426"></a>

## FNiagaraDistributionAdapter::ModifyOwners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 840 · function

```
void FNiagaraDistributionAdapter::ModifyOwners()
```

AST · строки 840–847

```
842 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
843 Если (OwnerObject != nullptr)
845   Вызывает OwnerObject->Modify()
```

<a id="sym-387427"></a>

## FNiagaraDistributionAdapter::DistributionPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 850 · function

```
void FNiagaraDistributionAdapter::DistributionPropertyChanged()
```

AST · строки 850–865

```
853 Объявляет — const ENiagaraDistributionEditorMode NewEditorMode = GetDistributionEditorModeFromSourceMode(SourceNumChannels, bDisplayAsColor, SourceDistribution->Mode, EditorMode);
854 Если (NewEditorMode != EditorMode && bUpdatingDistributionModeInternally == false)
856   Записывает в EditorMode значение NewEditorMode
857   Записывает в EditorNumChannels значение FNiagaraDistributionEditorUtilities::IsUniform(EditorMode) ? 1 : SourceNumChannels
858   Вызывает OnDistributionEditorModeChangedDelegate.Broadcast()
861 Если (bUpdatingDistributionValueInternally == false)
863   Вызывает OnDistributionValueChangedDelegate.Broadcast()
```

<a id="sym-387428"></a>

## FNiagaraDistributionAdapter::MigrateDataFromModeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 867 · function

```
void FNiagaraDistributionAdapter::MigrateDataFromModeChange(ENiagaraDistributionMode NewMode,int32 NewEditorNumChannels)
```

AST · строки 867–885

```
869 Если (NewMode == ENiagaraDistributionMode::UniformConstant || NewMode == ENiagaraDistributionMode::NonUniformConstant)
871   Вызывает MigrateDataToConstants(NewEditorNumChannels)
873 Иначе
873   Если (NewMode == ENiagaraDistributionMode::UniformRange || NewMode == ENiagaraDistributionMode::NonUniformRange)
875     Вызывает MigrateDataToRanges(NewEditorNumChannels)
877   Иначе
877     Если (NewMode == ENiagaraDistributionMode::UniformCurve || NewMode == ENiagaraDistributionMode::NonUniformCurve)
879       Вызывает MigrateDataToCurves(NewEditorNumChannels)
881     Иначе
881       Если (NewMode == ENiagaraDistributionMode::ColorGradient)
883         Вызывает MigrateDataToColorGradient()
```

<a id="sym-387429"></a>

## FNiagaraDistributionAdapter::MigrateDataToConstants

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 887 · function

```
void FNiagaraDistributionAdapter::MigrateDataToConstants(int32 NewEditorNumChannels)
```

AST · строки 887–921

```
889 Объявляет — TArray<float> ConstantValues;
890 Выбор ветви — switch (SourceDistribution->Mode)
892   Ветка ENiagaraDistributionMode::UniformConstant
893   Ветка ENiagaraDistributionMode::UniformRange
894   Ветка ENiagaraDistributionMode::NonUniformConstant
895   Ветка ENiagaraDistributionMode::NonUniformRange
896     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
898       Вызывает ConstantValues.Add(GetConstantOrRangeValue(ChannelIndex, 0))
900     Выходит из ближайшего цикла или switch — break;
901   Ветка ENiagaraDistributionMode::UniformCurve
902   Ветка ENiagaraDistributionMode::NonUniformCurve
903     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
905       Объявляет — const FRichCurve* Curve = GetCurveValue(ChannelIndex);
906       Объявляет — float ConstantValue = Curve != nullptr && Curve->GetNumKeys() > 0 ? Curve->GetFirstKey().Value : 0;
907       Вызывает ConstantValues.Add(ConstantValue)
909     Выходит из ближайшего цикла или switch — break;
910   Ветка default
911     Вызывает ConstantValues.Add(0)
914 Вызывает SourceDistribution->ChannelConstantsAndRanges.SetNum(NewEditorNumChannels)
915 Вызывает SourceDistribution->ChannelCurves.Empty()
916 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NewEditorNumChannels; ChannelIndex++)
918   Объявляет — int32 ValueIndex = ChannelIndex < ConstantValues.Num() ? ChannelIndex : 0;
919   Записывает в SourceDistribution->ChannelConstantsAndRanges[ChannelIndex] значение ConstantValues[ValueIndex]
```

<a id="sym-387430"></a>

## FNiagaraDistributionAdapter::MigrateDataToRanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 923 · function

```
void FNiagaraDistributionAdapter::MigrateDataToRanges(int32 NewEditorNumChannels)
```

AST · строки 923–980

```
925 Объявляет — TArray<float> MinValues;
926 Объявляет — TArray<float> MaxValues;
927 Выбор ветви — switch (SourceDistribution->Mode)
929   Ветка ENiagaraDistributionMode::UniformConstant
930   Ветка ENiagaraDistributionMode::NonUniformConstant
931     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
933       Объявляет — float ConstantValue = GetConstantOrRangeValue(ChannelIndex, 0);
934       Вызывает MinValues.Add(ConstantValue)
935       Вызывает MaxValues.Add(ConstantValue)
937     Выходит из ближайшего цикла или switch — break;
938   Ветка ENiagaraDistributionMode::UniformRange
939   Ветка ENiagaraDistributionMode::NonUniformRange
940     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
942       Вызывает MinValues.Add(GetConstantOrRangeValue(ChannelIndex, 0))
943       Вызывает MaxValues.Add(GetConstantOrRangeValue(ChannelIndex, 1))
945     Выходит из ближайшего цикла или switch — break;
946   Ветка ENiagaraDistributionMode::UniformCurve
947   Ветка ENiagaraDistributionMode::NonUniformCurve
948   Ветка ENiagaraDistributionMode::ColorGradient
949     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
951       Объявляет — const FRichCurve* Curve = GetCurveValue(ChannelIndex);
952       Если (Curve != nullptr && Curve->GetNumKeys() > 0)
954         Вызывает MinValues.Add(Curve->GetFirstKey().Value)
955         Вызывает MaxValues.Add(Curve->GetLastKey().Value)
957       Иначе
959         Вызывает MinValues.Add(0)
960         Вызывает MaxValues.Add(0)
963     Выходит из ближайшего цикла или switch — break;
964   Ветка default
965     Вызывает MinValues.Add(0)
966     Вызывает MaxValues.Add(0)
967     Выходит из ближайшего цикла или switch — break;
970 Вызывает SourceDistribution->ChannelConstantsAndRanges.SetNum(NewEditorNumChannels * 2)
971 Вызывает SourceDistribution->ChannelCurves.Empty()
972 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NewEditorNumChannels; ChannelIndex++)
974   Объявляет — int32 MinValueIndex = ChannelIndex < MinValues.Num() ? ChannelIndex : 0;
975   Записывает в SourceDistribution->ChannelConstantsAndRanges[ChannelIndex] значение MinValues[MinValueIndex]
977   Объявляет — int32 MaxValueIndex = ChannelIndex < MaxValues.Num() ? ChannelIndex : 0;
978   Записывает в SourceDistribution->ChannelConstantsAndRanges[NewEditorNumChannels + ChannelIndex] значение MaxValues[MaxValueIndex]
```

<a id="sym-387431"></a>

## FNiagaraDistributionAdapter::MigrateDataToCurves

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 982 · function

```
void FNiagaraDistributionAdapter::MigrateDataToCurves(int32 NewEditorNumChannels)
```

AST · строки 982–1034

```
984 Объявляет — TArray<FRichCurve> CurveValues;
985 Выбор ветви — switch (SourceDistribution->Mode)
987   Ветка ENiagaraDistributionMode::UniformConstant
988   Ветка ENiagaraDistributionMode::NonUniformConstant
989     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
991       Объявляет — FRichCurve& CurveValue = CurveValues.AddDefaulted_GetRef();
992       Вызывает CurveValue.AddKey(0, GetConstantOrRangeValue(ChannelIndex, 0))
994     Выходит из ближайшего цикла или switch — break;
995   Ветка ENiagaraDistributionMode::UniformRange
996   Ветка ENiagaraDistributionMode::NonUniformRange
997     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
999       Объявляет — FRichCurve& CurveValue = CurveValues.AddDefaulted_GetRef();
1000       Вызывает CurveValue.AddKey(0, GetConstantOrRangeValue(ChannelIndex, 0))
1001       Вызывает CurveValue.AddKey(1, GetConstantOrRangeValue(ChannelIndex, 1))
1003     Выходит из ближайшего цикла или switch — break;
1004   Ветка ENiagaraDistributionMode::UniformCurve
1005   Ветка ENiagaraDistributionMode::NonUniformCurve
1006   Ветка ENiagaraDistributionMode::ColorGradient
1007     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < EditorNumChannels; ChannelIndex++)
1009       Объявляет — const FRichCurve* Curve = GetCurveValue(ChannelIndex);
1010       Если (Curve != nullptr)
1012         Вызывает CurveValues.Add(*Curve)
1014       Иначе
1016         Объявляет — FRichCurve& CurveValue = CurveValues.AddDefaulted_GetRef();
1017         Вызывает CurveValue.AddKey(0, 0)
1020     Выходит из ближайшего цикла или switch — break;
1021   Ветка default
1022     Объявляет — FRichCurve& CurveValue = CurveValues.AddDefaulted_GetRef();
1023     Вызывает CurveValue.AddKey(0, 0)
1024     Выходит из ближайшего цикла или switch — break;
1027 Вызывает SourceDistribution->ChannelCurves.SetNum(NewEditorNumChannels)
1028 Вызывает SourceDistribution->ChannelConstantsAndRanges.Empty()
1029 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NewEditorNumChannels; ChannelIndex++)
1031   Объявляет — int32 ValueIndex = ChannelIndex < CurveValues.Num() ? ChannelIndex : 0;
1032   Записывает в SourceDistribution->ChannelCurves[ChannelIndex] значение CurveValues[ValueIndex]
```

<a id="sym-387432"></a>

## FNiagaraDistributionAdapter::MigrateDataToColorGradient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1036 · function

```
void FNiagaraDistributionAdapter::MigrateDataToColorGradient()
```

AST · строки 1036–1067

```
1038 Вызывает MigrateDataToCurves(4)
1040 Перебор — for (FRichCurve& ChannelCurve : SourceDistribution->ChannelCurves)
1042   Если (ChannelCurve.Keys.Num() == 0)
1044     Переходит к следующей итерации — continue;
1048   Если (ChannelCurve.Keys[0].Time < 0.0f)
1050     Вызывает ChannelCurve.AddKey(0.0f, ChannelCurve.Eval(0.0f, 0.0))
1051     Цикл с условием — while (ChannelCurve.Keys[0].Time < 0.0f)
1053       Вызывает ChannelCurve.Keys.RemoveAt(0)
1058   Если (ChannelCurve.Keys.Last().Time > 1.0f)
1060     Вызывает ChannelCurve.AddKey(1.0f, ChannelCurve.Eval(1.0f, 0.0))
1061     Цикл с условием — while (ChannelCurve.Keys.Last().Time > 1.0f)
1063       Вызывает ChannelCurve.Keys.RemoveAt(ChannelCurve.Keys.Num() - 1)
```

<a id="sym-387433"></a>

## FNiagaraDistributionAdapter::AreCurveKeyTimesNormalized

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1069 · function

```
bool FNiagaraDistributionAdapter::AreCurveKeyTimesNormalized() const
```

AST · строки 1069–1089

```
1071 Перебор — for (FRichCurve& ChannelCurve : SourceDistribution->ChannelCurves)
1073   Если (ChannelCurve.Keys.Num() == 0)
1075     Переходит к следующей итерации — continue;
1078   Если (ChannelCurve.Keys[0].Time < 0.0f)
1080     Возвращает false
1083   Если (ChannelCurve.Keys.Last().Time > 1.0f)
1085     Возвращает false
1088 Возвращает true
```

<a id="sym-387434"></a>

## FNiagaraDistributionAdapterRotator::GetChannelDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1118 · function

```
FText FNiagaraDistributionAdapterRotator::GetChannelDisplayName(int32 ChannelIndex) const
```

AST · строки 1118–1127

```
1120 Выбор ветви — switch (ChannelIndex)
1122   Ветка 0
1122     Возвращает LOCTEXT("RollChannelName", "Roll")
1123   Ветка 1
1123     Возвращает LOCTEXT("PitchChannelName", "Pitch")
1124   Ветка 2
1124     Возвращает LOCTEXT("YawChannelName", "Yaw")
1126 Возвращает {}
```

<a id="sym-387435"></a>

## SNiagaraDistributionPropertyWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1132 · function

```
SNiagaraDistributionPropertyWidget::SLATE_BEGIN_ARGS(SNiagaraDistributionPropertyWidget)
```

AST · строки 1132–1132

```
1132 Пустое тело функции.
```

<a id="sym-387436"></a>

## SNiagaraDistributionPropertyWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1133 · prototype

```
SNiagaraDistributionPropertyWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-387437"></a>

## SNiagaraDistributionPropertyWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1135 · function

```
void SNiagaraDistributionPropertyWidget::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InDistributionPropertyHandle,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 1135–1146

```
1137 Вызывает GEditor->RegisterForUndo(this)
1138 Записывает в DistributionPropertyHandleWeak значение InDistributionPropertyHandle
1139 Записывает в DistributionAdapter значение InDistributionAdapter
1140 Вызывает InDistributionPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SNiagaraDistributionPropertyWidget::HandleValueChanged))
1142 Операция — ChildSlot [ SNew(SNiagaraDistributionEditor, DistributionAdapter.ToSharedRef()) ]
```

<a id="sym-387438"></a>

## SNiagaraDistributionPropertyWidget::~SNiagaraDistributionPropertyWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1148 · function

```
SNiagaraDistributionPropertyWidget::~SNiagaraDistributionPropertyWidget()
```

AST · строки 1148–1154

```
1150 Если (GEditor != nullptr)
1152   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-387439"></a>

## SNiagaraDistributionPropertyWidget::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1157 · function

```
void SNiagaraDistributionPropertyWidget::PostUndo(bool bSuccess)
```

AST · строки 1157–1159

```
1158 Пустое тело функции.
```

<a id="sym-387440"></a>

## SNiagaraDistributionPropertyWidget::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1161 · function

```
void SNiagaraDistributionPropertyWidget::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1161–1161

```
1161 Вызывает PostUndo(bSuccess)
```

<a id="sym-387441"></a>

## SNiagaraDistributionPropertyWidget::HandleValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1165 · function

```
void SNiagaraDistributionPropertyWidget::HandleValueChanged()
```

AST · строки 1165–1170

```
1167 Если (bUpdatingHandle == false)
```

<a id="sym-387442"></a>

## FNiagaraDistributionPropertyCustomization::MakeFloatInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1178 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeFloatInstance(UObject * OptionalOuter)
```

AST · строки 1178–1208

```
1180 Объявляет — FPropertyHandleToDistributionAdapter FloatDistributionPropertyHandleToDistributionAdapter = FPropertyHandleToDistributionAdapter::CreateLambda([OptionalOuter](TSharedRef<IPropertyHandle> FloatDistributionPropertyHandle) { void* ValueData = nullptr; TArray<UObject*> OuterObjects; if (OptionalOuter) { TArray<TSharedPtr<FStructOnScope>> OutStructOnScopes; FloatDistributionPropertyHandle->GetOuterStructs(OutStructOnScopes); if (OutStructOnScopes.Num() == 1) { OuterObjects.Add(OptionalOuter); } } else { FloatDistributionPropertyHandle->GetOuterObjects(OuterObjects); } if (OuterObjects.Num() == 1 && FloatDistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success) { FNiagaraDistributionBase* FloatDistribution = static_cast<FNiagaraDistributionBase*>(ValueData); TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>(); DistributionAdapter->Initialize(FloatDistributionPropertyHandle, OuterObjects[0], FloatDistribution, 1); return DistributionAdapter; } return MakeShared<FNiagaraDistributionAdapter>(); });
1207 Возвращает MakeShareable<FNiagaraDistributionPropertyCustomization>(new FNiagaraDistributionPropertyCustomization(FloatDistributionPropertyHandleToDistributionAdapter))
```

<a id="sym-387443"></a>

## FNiagaraDistributionPropertyCustomization::MakeFloatInstance::__anon20075c010602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1181 · function

```
FNiagaraDistributionPropertyCustomization::MakeFloatInstance::__anon20075c010602(TSharedRef<IPropertyHandle> FloatDistributionPropertyHandle)
```

Лямбда AST · строки 1181–1205

```
1180 Захват лямбды — [OptionalOuter]
1182 Объявляет — void* ValueData = nullptr;
1183 Объявляет — TArray<UObject*> OuterObjects;
1184 Если (OptionalOuter)
1186   Объявляет — TArray<TSharedPtr<FStructOnScope>> OutStructOnScopes;
1187   Вызывает FloatDistributionPropertyHandle->GetOuterStructs(OutStructOnScopes)
1188   Если (OutStructOnScopes.Num() == 1)
1190     Вызывает OuterObjects.Add(OptionalOuter)
1193 Иначе
1195   Вызывает FloatDistributionPropertyHandle->GetOuterObjects(OuterObjects)
1197 Если (OuterObjects.Num() == 1 && FloatDistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success)
1199   Объявляет — FNiagaraDistributionBase* FloatDistribution = static_cast<FNiagaraDistributionBase*>(ValueData);
1200   Объявляет — TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>();
1201   Вызывает DistributionAdapter->Initialize(FloatDistributionPropertyHandle, OuterObjects[0], FloatDistribution, 1)
1202   Возвращает DistributionAdapter
1204 Возвращает MakeShared<FNiagaraDistributionAdapter>()
```

<a id="sym-387444"></a>

## FNiagaraDistributionPropertyCustomization::MakeFloatInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1210 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeFloatInstance()
```

Возвращает результат MakeFloatInstance с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1213

```
1212 Возвращает MakeFloatInstance(nullptr)
```

<a id="sym-387445"></a>

## FNiagaraDistributionPropertyCustomization::MakeVector2Instance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1215 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeVector2Instance()
```

AST · строки 1215–1233

```
1217 Объявляет — FPropertyHandleToDistributionAdapter Vector2DistributionPropertyHandleToDistributionAdapter = FPropertyHandleToDistributionAdapter::CreateLambda([](TSharedRef<IPropertyHandle> Vector2DistributionPropertyHandle) { void* ValueData = nullptr; TArray<UObject*> OuterObjects; Vector2DistributionPropertyHandle->GetOuterObjects(OuterObjects); if (OuterObjects.Num() == 1 && Vector2DistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success) { FNiagaraDistributionBase* Vector2Distribution = static_cast<FNiagaraDistributionBase*>(ValueData); TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>(); DistributionAdapter->Initialize(Vector2DistributionPropertyHandle, OuterObjects[0], Vector2Distribution, 2); return DistributionAdapter; } return MakeShared<FNiagaraDistributionAdapter>(); });
1232 Возвращает MakeShareable<FNiagaraDistributionPropertyCustomization>(new FNiagaraDistributionPropertyCustomization(Vector2DistributionPropertyHandleToDistributionAdapter))
```

<a id="sym-387446"></a>

## FNiagaraDistributionPropertyCustomization::MakeVector2Instance::__anon20075c010702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1218 · function

```
FNiagaraDistributionPropertyCustomization::MakeVector2Instance::__anon20075c010702(TSharedRef<IPropertyHandle> Vector2DistributionPropertyHandle)
```

Лямбда AST · строки 1218–1230

```
1217 Захват лямбды — []
1219 Объявляет — void* ValueData = nullptr;
1220 Объявляет — TArray<UObject*> OuterObjects;
1221 Вызывает Vector2DistributionPropertyHandle->GetOuterObjects(OuterObjects)
1222 Если (OuterObjects.Num() == 1 && Vector2DistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success)
1224   Объявляет — FNiagaraDistributionBase* Vector2Distribution = static_cast<FNiagaraDistributionBase*>(ValueData);
1225   Объявляет — TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>();
1226   Вызывает DistributionAdapter->Initialize(Vector2DistributionPropertyHandle, OuterObjects[0], Vector2Distribution, 2)
1227   Возвращает DistributionAdapter
1229 Возвращает MakeShared<FNiagaraDistributionAdapter>()
```

<a id="sym-387447"></a>

## FNiagaraDistributionPropertyCustomization::MakeVector3Instance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1235 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeVector3Instance()
```

AST · строки 1235–1253

```
1237 Объявляет — FPropertyHandleToDistributionAdapter Vector3DistributionPropertyHandleToDistributionAdapter = FPropertyHandleToDistributionAdapter::CreateLambda([](TSharedRef<IPropertyHandle> Vector3DistributionPropertyHandle) { void* ValueData = nullptr; TArray<UObject*> OuterObjects; Vector3DistributionPropertyHandle->GetOuterObjects(OuterObjects); if (OuterObjects.Num() == 1 && Vector3DistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success) { FNiagaraDistributionBase* Vector3Distribution = static_cast<FNiagaraDistributionBase*>(ValueData); TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>(); DistributionAdapter->Initialize(Vector3DistributionPropertyHandle, OuterObjects[0], Vector3Distribution, 3); return DistributionAdapter; } return MakeShared<FNiagaraDistributionAdapter>(); });
1252 Возвращает MakeShareable<FNiagaraDistributionPropertyCustomization>(new FNiagaraDistributionPropertyCustomization(Vector3DistributionPropertyHandleToDistributionAdapter))
```

<a id="sym-387448"></a>

## FNiagaraDistributionPropertyCustomization::MakeVector3Instance::__anon20075c010802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1238 · function

```
FNiagaraDistributionPropertyCustomization::MakeVector3Instance::__anon20075c010802(TSharedRef<IPropertyHandle> Vector3DistributionPropertyHandle)
```

Лямбда AST · строки 1238–1250

```
1237 Захват лямбды — []
1239 Объявляет — void* ValueData = nullptr;
1240 Объявляет — TArray<UObject*> OuterObjects;
1241 Вызывает Vector3DistributionPropertyHandle->GetOuterObjects(OuterObjects)
1242 Если (OuterObjects.Num() == 1 && Vector3DistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success)
1244   Объявляет — FNiagaraDistributionBase* Vector3Distribution = static_cast<FNiagaraDistributionBase*>(ValueData);
1245   Объявляет — TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>();
1246   Вызывает DistributionAdapter->Initialize(Vector3DistributionPropertyHandle, OuterObjects[0], Vector3Distribution, 3)
1247   Возвращает DistributionAdapter
1249 Возвращает MakeShared<FNiagaraDistributionAdapter>()
```

<a id="sym-387449"></a>

## FNiagaraDistributionPropertyCustomization::MakePositionInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1255 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakePositionInstance()
```

Возвращает результат MakeVector3Instance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает MakeVector3Instance()
```

<a id="sym-387450"></a>

## FNiagaraDistributionPropertyCustomization::MakeColorInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1260 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeColorInstance()
```

AST · строки 1260–1278

```
1262 Объявляет — FPropertyHandleToDistributionAdapter ColorDistributionPropertyHandleToDistributionAdapter = FPropertyHandleToDistributionAdapter::CreateLambda([](TSharedRef<IPropertyHandle> ColorDistributionPropertyHandle) { void* ValueData = nullptr; TArray<UObject*> OuterObjects; ColorDistributionPropertyHandle->GetOuterObjects(OuterObjects); if (OuterObjects.Num() == 1 && ColorDistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success) { FNiagaraDistributionBase* ColorDistribution = static_cast<FNiagaraDistributionBase*>(ValueData); TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>(); DistributionAdapter->Initialize(ColorDistributionPropertyHandle, OuterObjects[0], ColorDistribution, 4); return DistributionAdapter; } return MakeShared<FNiagaraDistributionAdapter>(); });
1277 Возвращает MakeShareable<FNiagaraDistributionPropertyCustomization>(new FNiagaraDistributionPropertyCustomization(ColorDistributionPropertyHandleToDistributionAdapter))
```

<a id="sym-387451"></a>

## FNiagaraDistributionPropertyCustomization::MakeColorInstance::__anon20075c010902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1263 · function

```
FNiagaraDistributionPropertyCustomization::MakeColorInstance::__anon20075c010902(TSharedRef<IPropertyHandle> ColorDistributionPropertyHandle)
```

Лямбда AST · строки 1263–1275

```
1262 Захват лямбды — []
1264 Объявляет — void* ValueData = nullptr;
1265 Объявляет — TArray<UObject*> OuterObjects;
1266 Вызывает ColorDistributionPropertyHandle->GetOuterObjects(OuterObjects)
1267 Если (OuterObjects.Num() == 1 && ColorDistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success)
1269   Объявляет — FNiagaraDistributionBase* ColorDistribution = static_cast<FNiagaraDistributionBase*>(ValueData);
1270   Объявляет — TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapter>();
1271   Вызывает DistributionAdapter->Initialize(ColorDistributionPropertyHandle, OuterObjects[0], ColorDistribution, 4)
1272   Возвращает DistributionAdapter
1274 Возвращает MakeShared<FNiagaraDistributionAdapter>()
```

<a id="sym-387452"></a>

## FNiagaraDistributionPropertyCustomization::MakeRotatorInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1280 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeRotatorInstance()
```

AST · строки 1280–1299

```
1282 Объявляет — FPropertyHandleToDistributionAdapter DistributionPropertyHandleToDistributionAdapter = FPropertyHandleToDistributionAdapter::CreateLambda( [](TSharedRef<IPropertyHandle> DistributionPropertyHandle) { void* ValueData = nullptr; TArray<UObject*> OuterObjects; DistributionPropertyHandle->GetOuterObjects(OuterObjects); if (OuterObjects.Num() == 1 && DistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success) { FNiagaraDistributionBase* Distribution = static_cast<FNiagaraDistributionBase*>(ValueData); TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapterRotator>(); DistributionAdapter->Initialize(DistributionPropertyHandle, OuterObjects[0], Distribution, Distribution->GetBaseNumberOfChannels()); return DistributionAdapter; } return MakeShared<FNiagaraDistributionAdapter>(); });
1298 Возвращает MakeShareable<FNiagaraDistributionPropertyCustomization>(new FNiagaraDistributionPropertyCustomization(DistributionPropertyHandleToDistributionAdapter))
```

<a id="sym-387453"></a>

## FNiagaraDistributionPropertyCustomization::MakeRotatorInstance::__anon20075c010a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1284 · function

```
FNiagaraDistributionPropertyCustomization::MakeRotatorInstance::__anon20075c010a02(TSharedRef<IPropertyHandle> DistributionPropertyHandle)
```

Лямбда AST · строки 1284–1296

```
1283 Захват лямбды — []
1285 Объявляет — void* ValueData = nullptr;
1286 Объявляет — TArray<UObject*> OuterObjects;
1287 Вызывает DistributionPropertyHandle->GetOuterObjects(OuterObjects)
1288 Если (OuterObjects.Num() == 1 && DistributionPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success)
1290   Объявляет — FNiagaraDistributionBase* Distribution = static_cast<FNiagaraDistributionBase*>(ValueData);
1291   Объявляет — TSharedRef<FNiagaraDistributionAdapter> DistributionAdapter = MakeShared<FNiagaraDistributionAdapterRotator>();
1292   Вызывает DistributionAdapter->Initialize(DistributionPropertyHandle, OuterObjects[0], Distribution, Distribution->GetBaseNumberOfChannels())
1293   Возвращает DistributionAdapter
1295 Возвращает MakeShared<FNiagaraDistributionAdapter>()
```

<a id="sym-387454"></a>

## FNiagaraDistributionPropertyCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1301 · function

```
void FNiagaraDistributionPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1301–1311

```
1303 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
1307 Операция — HeaderRow.ValueContent() [ SNew(SNiagaraDistributionPropertyWidget, PropertyHandle, PropertyHandleToDistributionAdapter.Execute(PropertyHandle)) ]
```

<a id="sym-387455"></a>

## FNiagaraDistributionPropertyCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.cpp, строка 1313 · function

```
void FNiagaraDistributionPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1313–1315

```
1314 Пустое тело функции.
```

<a id="sym-387456"></a>

## FNiagaraDistributionPropertyCustomization::MakeFloatInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeFloatInstance(UObject * OptionalOuter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387442)

<a id="sym-387457"></a>

## FNiagaraDistributionPropertyCustomization::MakeFloatInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeFloatInstance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387444)

<a id="sym-387458"></a>

## FNiagaraDistributionPropertyCustomization::MakeVector2Instance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeVector2Instance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387445)

<a id="sym-387459"></a>

## FNiagaraDistributionPropertyCustomization::MakeVector3Instance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeVector3Instance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387447)

<a id="sym-387460"></a>

## FNiagaraDistributionPropertyCustomization::MakePositionInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakePositionInstance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387449)

<a id="sym-387461"></a>

## FNiagaraDistributionPropertyCustomization::MakeColorInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeColorInstance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387450)

<a id="sym-387462"></a>

## FNiagaraDistributionPropertyCustomization::MakeRotatorInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDistributionPropertyCustomization::MakeRotatorInstance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387452)

<a id="sym-387463"></a>

## FNiagaraDistributionPropertyCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 20 · prototype

```
void FNiagaraDistributionPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0388.md#sym-387454)

<a id="sym-387464"></a>

## FNiagaraDistributionPropertyCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 22 · prototype

```
void FNiagaraDistributionPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0388.md#sym-387455)

<a id="sym-387465"></a>

## FNiagaraDistributionPropertyCustomization::FNiagaraDistributionPropertyCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraDistributionPropertyCustomization.h, строка 28 · function

```
FNiagaraDistributionPropertyCustomization::FNiagaraDistributionPropertyCustomization(FPropertyHandleToDistributionAdapter InPropertyHandleToDistributionAdapter)
```

AST · строки 28–31

```
29 Инициализирует — : PropertyHandleToDistributionAdapter(InPropertyHandleToDistributionAdapter)
30 Пустое тело функции.
```

<a id="sym-387466"></a>

## FNiagaraEmitterStatePropertyCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraEmitterStatePropertyCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FNiagaraEmitterStatePropertyCustomization>()
```

<a id="sym-387467"></a>

## FNiagaraEmitterStatePropertyCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.cpp, строка 20 · function

```
void FNiagaraEmitterStatePropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-387468"></a>

## FNiagaraEmitterStatePropertyCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.cpp, строка 24 · function

```
void FNiagaraEmitterStatePropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 24–64

```
26 Записывает в EmitterStatePropertyHandle значение StructPropertyHandle
27 Записывает в EmitterStateOwnerObject значение nullptr
29 Объявляет — TArray<UObject*> OuterObjects;
30 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
31 Записывает в EmitterStateOwnerObject значение OuterObjects.Num() == 1 ? OuterObjects[0] : nullptr
34 Если (EmitterStateOwnerObject == nullptr)
36   Завершает вызов без значения
39 Объявляет — IDetailLayoutBuilder& LayoutBuilder = ChildBuilder.GetParentCategory().GetParentLayout();
40 Вызывает LayoutBuilder.EditCategory(FName("Emitter Properties"))
42 Объявляет — uint32 NumChildren = 0;
43 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
44 Цикл — for (uint32 iChild=0; iChild < NumChildren; ++iChild)
46   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(iChild);
47   Объявляет — IDetailPropertyRow& PropertyRow = LayoutBuilder.AddPropertyToCategory(ChildHandle.ToSharedRef());
49   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
51   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraEmitterStateData, MinDistance) || PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraEmitterStateData, MaxDistance))
53     Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::CreateSP(this, &FNiagaraEmitterStatePropertyCustomization::GetEnableDistanceCullingVisibility))
55   Иначе
55     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraEmitterStateData, MinDistanceReaction))
57       Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::CreateSP(this, &FNiagaraEmitterStatePropertyCustomization::GetMinDistanceVisibility))
59     Иначе
59       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraEmitterStateData, MaxDistanceReaction))
61         Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::CreateSP(this, &FNiagaraEmitterStatePropertyCustomization::GetMaxDistanceVisibility))
```

<a id="sym-387469"></a>

## FNiagaraEmitterStatePropertyCustomization::GetEmitterState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.cpp, строка 66 · function

```
const FNiagaraEmitterStateData * FNiagaraEmitterStatePropertyCustomization::GetEmitterState() const
```

AST · строки 66–74

```
68 Объявляет — uint8* ObjectAddress = reinterpret_cast<uint8*>(EmitterStateOwnerObject.Get());
69 Если (EmitterStatePropertyHandle && ObjectAddress)
71   Возвращает reinterpret_cast<const FNiagaraEmitterStateData*>(EmitterStatePropertyHandle->GetValueBaseAddress(ObjectAddress))
73 Возвращает nullptr
```

<a id="sym-387470"></a>

## FNiagaraEmitterStatePropertyCustomization::GetEnableDistanceCullingVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.cpp, строка 76 · function

```
EVisibility FNiagaraEmitterStatePropertyCustomization::GetEnableDistanceCullingVisibility() const
```

AST · строки 76–80

```
78 Объявляет — const FNiagaraEmitterStateData* EmitterState = GetEmitterState();
79 Возвращает EmitterState && EmitterState->bEnableDistanceCulling ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-387471"></a>

## FNiagaraEmitterStatePropertyCustomization::GetMinDistanceVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.cpp, строка 82 · function

```
EVisibility FNiagaraEmitterStatePropertyCustomization::GetMinDistanceVisibility() const
```

AST · строки 82–86

```
84 Объявляет — const FNiagaraEmitterStateData* EmitterState = GetEmitterState();
85 Возвращает EmitterState && EmitterState->bEnableDistanceCulling && EmitterState->bMinDistanceEnabled ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-387472"></a>

## FNiagaraEmitterStatePropertyCustomization::GetMaxDistanceVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.cpp, строка 88 · function

```
EVisibility FNiagaraEmitterStatePropertyCustomization::GetMaxDistanceVisibility() const
```

AST · строки 88–92

```
90 Объявляет — const FNiagaraEmitterStateData* EmitterState = GetEmitterState();
91 Возвращает EmitterState && EmitterState->bEnableDistanceCulling && EmitterState->bMaxDistanceEnabled ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-387473"></a>

## FNiagaraEmitterStatePropertyCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraEmitterStatePropertyCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387466)

<a id="sym-387474"></a>

## FNiagaraEmitterStatePropertyCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.h, строка 14 · prototype

```
void FNiagaraEmitterStatePropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0388.md#sym-387467)

<a id="sym-387475"></a>

## FNiagaraEmitterStatePropertyCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.h, строка 15 · prototype

```
void FNiagaraEmitterStatePropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0388.md#sym-387468)

<a id="sym-387476"></a>

## FNiagaraEmitterStatePropertyCustomization::GetEmitterState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.h, строка 17 · prototype

```
const FNiagaraEmitterStateData * FNiagaraEmitterStatePropertyCustomization::GetEmitterState() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387469)

<a id="sym-387477"></a>

## FNiagaraEmitterStatePropertyCustomization::GetEnableDistanceCullingVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.h, строка 19 · prototype

```
EVisibility FNiagaraEmitterStatePropertyCustomization::GetEnableDistanceCullingVisibility() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387470)

<a id="sym-387478"></a>

## FNiagaraEmitterStatePropertyCustomization::GetMinDistanceVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.h, строка 20 · prototype

```
EVisibility FNiagaraEmitterStatePropertyCustomization::GetMinDistanceVisibility() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387471)

<a id="sym-387479"></a>

## FNiagaraEmitterStatePropertyCustomization::GetMaxDistanceVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraEmitterStatePropertyCustomization.h, строка 21 · prototype

```
EVisibility FNiagaraEmitterStatePropertyCustomization::GetMaxDistanceVisibility() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387472)

<a id="sym-387480"></a>

## FNiagaraSpawnInfoDetailCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraSpawnInfoPropertyCustomization.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FNiagaraSpawnInfoDetailCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FNiagaraSpawnInfoDetailCustomization>()
```

<a id="sym-387481"></a>

## FNiagaraSpawnInfoDetailCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraSpawnInfoPropertyCustomization.cpp, строка 17 · function

```
void FNiagaraSpawnInfoDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–37

```
19 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory("Spawn");
21 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
22 Вызывает DetailCategory.GetDefaultProperties(Properties, true, true)
24 Перебор — for (TSharedPtr<IPropertyHandle> Property : Properties)
26   Объявляет — IDetailPropertyRow& DetailPropertyRow = DetailCategory.AddProperty(Property);
27   Если (Property->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraStatelessSpawnInfo, LoopCountLimit))
29     Вызывает DetailPropertyRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FNiagaraSpawnInfoDetailCustomization::GetLoopCountLimitVisibility)))
31   Иначе
31     Если (Property->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraStatelessSpawnInfo, Type))
33       Записывает в SpawnTypeProperty значение Property
```

<a id="sym-387482"></a>

## FNiagaraSpawnInfoDetailCustomization::GetLoopCountLimitVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraSpawnInfoPropertyCustomization.cpp, строка 39 · function

```
EVisibility FNiagaraSpawnInfoDetailCustomization::GetLoopCountLimitVisibility() const
```

AST · строки 39–52

```
41 Если ( SpawnTypeProperty )
43   Объявляет — uint8 UntypedValue = -1;
44   Объявляет — const FPropertyAccess::Result GetResult = SpawnTypeProperty->GetValue(UntypedValue);
45   Если (GetResult == FPropertyAccess::Result::Success)
47     Возвращает ENiagaraStatelessSpawnInfoType(UntypedValue) == ENiagaraStatelessSpawnInfoType::Burst ? EVisibility::Visible : EVisibility::Hidden
51 Возвращает EVisibility::Hidden
```

<a id="sym-387483"></a>

## FNiagaraSpawnInfoDetailCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraSpawnInfoPropertyCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraSpawnInfoDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387480)

<a id="sym-387484"></a>

## FNiagaraSpawnInfoDetailCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraSpawnInfoPropertyCustomization.h, строка 14 · prototype

```
void FNiagaraSpawnInfoDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0388.md#sym-387481)

<a id="sym-387485"></a>

## FNiagaraSpawnInfoDetailCustomization::GetLoopCountLimitVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraSpawnInfoPropertyCustomization.h, строка 16 · prototype

```
EVisibility FNiagaraSpawnInfoDetailCustomization::GetLoopCountLimitVisibility() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387482)

<a id="sym-387486"></a>

## FNiagaraStatelessEmitterDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FNiagaraStatelessEmitterDetails::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FNiagaraStatelessEmitterDetails>()
```

<a id="sym-387487"></a>

## FNiagaraStatelessEmitterDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 26 · function

```
void FNiagaraStatelessEmitterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–90

```
28 Объявляет — UNiagaraStatelessEmitter* Emitter = nullptr;
30 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
31 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
32 Записывает в Emitter значение ObjectsBeingCustomized.Num() == 1 ? Cast<UNiagaraStatelessEmitter>(ObjectsBeingCustomized[0]) : nullptr
34 Если (Emitter == nullptr)
36   Завершает вызов без значения
38 Записывает в WeakEmitter значение Emitter
40 Объявляет — static const FName NAME_EmitterProperties("Emitter Properties");
41 Объявляет — static const FName NAME_FixedBounds("FixedBounds");
42 Объявляет — static const FName NAME_EmitterTemplate("EmitterTemplate");
44 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory(NAME_EmitterProperties);
46 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
47 Вызывает DetailCategory.GetDefaultProperties(CategoryProperties)
49 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
51   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
52   Если (PropertyName == NAME_FixedBounds)
54     Объявляет — IDetailPropertyRow& PropertyRow = DetailCategory.AddProperty(PropertyHandle);
55     Вызывает PropertyRow.IsEnabled(TAttribute<bool>::CreateSP(this, &FNiagaraStatelessEmitterDetails::GetFixedBoundsEnabled))
57   Иначе
57     Если (PropertyName == NAME_EmitterTemplate)
59       Объявляет — IDetailPropertyRow& PropertyRow = DetailCategory.AddProperty(PropertyHandle);
60       Операция — PropertyRow.CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraStatelessEmitterDetails::OnGetTemplateActions) .ContentPadding(1) .ToolTipText(LOCTEXT("SelectEmitterTemplate", "Select the template to use for this emitter.")) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FNiagaraStatelessEmitterDetails::GetSelectedTemplateName) ] ] ]
85     Иначе
87       Вызывает DetailCategory.AddProperty(PropertyHandle)
```

<a id="sym-387488"></a>

## FNiagaraStatelessEmitterDetails::GetFixedBoundsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 92 · function

```
bool FNiagaraStatelessEmitterDetails::GetFixedBoundsEnabled() const
```

AST · строки 92–102

```
94 Если (const UNiagaraStatelessEmitter* Emitter = WeakEmitter.Get())
96   Если (const UNiagaraSystem* System = Emitter->GetTypedOuter<UNiagaraSystem>())
98     Возвращает System->bFixedBounds == false
101 Возвращает false
```

<a id="sym-387489"></a>

## FNiagaraStatelessEmitterDetails::GetSelectedTemplateName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 104 · function

```
FText FNiagaraStatelessEmitterDetails::GetSelectedTemplateName() const
```

AST · строки 104–114

```
106 Если (const UNiagaraStatelessEmitter* Emitter = WeakEmitter.Get())
108   Если (const UNiagaraStatelessEmitterTemplate* EmitterTemplate = Emitter->GetEmitterTemplate())
110     Возвращает EmitterTemplate->IsAsset() ? FText::FromName(EmitterTemplate->GetFName()) : EmitterTemplate->GetClass()->GetDisplayNameText()
113 Возвращает FText()
```

<a id="sym-387490"></a>

## FNiagaraStatelessEmitterDetails::SetTemplate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 116 · function

```
void FNiagaraStatelessEmitterDetails::SetTemplate(UNiagaraStatelessEmitterTemplate * Template) const
```

AST · строки 116–127

```
118 Объявляет — UNiagaraStatelessEmitter* Emitter = WeakEmitter.Get();
119 Если (Template == nullptr || Emitter == nullptr)
121   Завершает вызов без значения
124 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SetEmitterTemplate", "Set Emitter Template"));
125 Вызывает Emitter->Modify()
126 Вызывает Emitter->SetEmitterTemplate(Template)
```

<a id="sym-387491"></a>

## FNiagaraStatelessEmitterDetails::SetTemplate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 129 · function

```
void FNiagaraStatelessEmitterDetails::SetTemplate(FSoftObjectPath TemplatePath) const
```

AST · строки 129–135

```
131 Если (UNiagaraStatelessEmitterTemplate* Template = Cast<UNiagaraStatelessEmitterTemplate>(TemplatePath.TryLoad()))
133   Вызывает SetTemplate(Template)
```

<a id="sym-387492"></a>

## FNiagaraStatelessEmitterDetails::OnGetTemplateActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 137 · function

```
TSharedRef<SWidget> FNiagaraStatelessEmitterDetails::OnGetTemplateActions() const
```

AST · строки 137–210

```
139 Операция — struct FMenuAction { FText Label; FText ToolTip; FUIAction Action; }
145 Объявляет — TArray<FMenuAction> Actions;
149 Объявляет — TSet<UClass*> VisitedClasses;
150 Цикл — for (TObjectIterator<UClass> It; It; ++It)
152   Объявляет — UClass* TemplateClass = *It;
153   Если (TemplateClass && TemplateClass != UNiagaraStatelessEmitterTemplate::StaticClass() && TemplateClass->IsChildOf(UNiagaraStatelessEmitterTemplate::StaticClass()))
155     Объявляет — const FText DisplayName = TemplateClass->GetDisplayNameText();
156     Объявляет — const FText AssetName = FText::FromName(TemplateClass->GetFName());
157     Вызывает Actions.Emplace( DisplayName, FText::Format(LOCTEXT("SetBuiltInTemplate", "Set to the built in template '{0}' class '{1}'"), DisplayName, AssetName), FUIAction(FExecuteAction::CreateSP(this, &FNiagaraStatelessEmitterDetails::SetTemplate, Cast<UNiagaraStatelessEmitterTemplate>(TemplateClass->GetDefaultObject()))) )
168 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
170 Объявляет — FARFilter Filter;
171 Записывает в Filter.bRecursiveClasses значение true
172 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(UNiagaraStatelessEmitterTemplate::StaticClass()))
174 Объявляет — TArray<FAssetData> TemplateAssetDatas;
175 Вызывает AssetRegistryModule.Get().GetAssets(Filter, TemplateAssetDatas)
177 Перебор — for (const FAssetData& AssetData : TemplateAssetDatas)
179   Если (UNiagaraStatelessEmitterTemplate::IsExposedToLibrary(AssetData) == false)
181     Переходит к следующей итерации — continue;
184   Объявляет — const FSoftObjectPath ObjectPath = AssetData.GetSoftObjectPath();
185   Объявляет — const FText DisplayName = FText::FromString(ObjectPath.GetAssetName());
186   Объявляет — const FText AssetName = FText::FromString(ObjectPath.ToString());
187   Вызывает Actions.Emplace( DisplayName, FText::Format(LOCTEXT("SetAssetTemplate", "Set to template '{0}' asset path '{1}'"), DisplayName, AssetName), FUIAction(FExecuteAction::CreateSP(this, &FNiagaraStatelessEmitterDetails::SetTemplate, ObjectPath)) )
196 Вызывает Algo::SortBy(Actions, [](const FMenuAction& Item) { return Item.Label; }, FText::FSortPredicate())
199 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
200 Перебор — for (const FMenuAction& Action : Actions)
202   Вызывает MenuBuilder.AddMenuEntry( Action.Label, Action.ToolTip, FSlateIcon(), Action.Action )
209 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-387493"></a>

## FNiagaraStatelessEmitterDetails::OnGetTemplateActions::__anonda4635db0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.cpp, строка 196 · function

```
FNiagaraStatelessEmitterDetails::OnGetTemplateActions::__anonda4635db0102(const FMenuAction& Item)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает Item.Label
```

<a id="sym-387494"></a>

## FNiagaraStatelessEmitterDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraStatelessEmitterDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0388.md#sym-387486)

<a id="sym-387495"></a>

## FNiagaraStatelessEmitterDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.h, строка 20 · prototype

```
void FNiagaraStatelessEmitterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0388.md#sym-387487)

Комментарий исходника

```
Begin: IDetailCustomization
```

<a id="sym-387496"></a>

## FNiagaraStatelessEmitterDetails::GetFixedBoundsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.h, строка 24 · prototype

```
bool FNiagaraStatelessEmitterDetails::GetFixedBoundsEnabled() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387488)

<a id="sym-387497"></a>

## FNiagaraStatelessEmitterDetails::GetSelectedTemplateName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.h, строка 26 · prototype

```
FText FNiagaraStatelessEmitterDetails::GetSelectedTemplateName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387489)

<a id="sym-387498"></a>

## FNiagaraStatelessEmitterDetails::SetTemplate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.h, строка 27 · prototype

```
void FNiagaraStatelessEmitterDetails::SetTemplate(UNiagaraStatelessEmitterTemplate * Template) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387490)

<a id="sym-387499"></a>

## FNiagaraStatelessEmitterDetails::SetTemplate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.h, строка 28 · prototype

```
void FNiagaraStatelessEmitterDetails::SetTemplate(FSoftObjectPath TemplatePath) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387491)

<a id="sym-387500"></a>

## FNiagaraStatelessEmitterDetails::OnGetTemplateActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterDetails.h, строка 29 · prototype

```
TSharedRef<SWidget> FNiagaraStatelessEmitterDetails::OnGetTemplateActions() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387492)

<a id="sym-387501"></a>

## FNiagaraStatelessEmitterTranslator::GetImplicitVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 20 · function

```
TConstArrayView<FNiagaraVariableBase> FNiagaraStatelessEmitterTranslator::GetImplicitVariables()
```

AST · строки 20–28

```
22 Объявляет — static TArray<FNiagaraVariableBase> ImplicitVariables = { FNiagaraStatelessGlobals::Get().MaterialRandomVariable, FNiagaraStatelessGlobals::Get().UniqueIDVariable, };
27 Возвращает ImplicitVariables
```

<a id="sym-387502"></a>

## FNiagaraStatelessEmitterTranslator::GetModuleHlslName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 30 · function

```
FString FNiagaraStatelessEmitterTranslator::GetModuleHlslName(const UClass * ModuleClass,int ModuleIndex)
```

Возвращает результат ModuleClass->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–34

```
33 Возвращает ModuleClass->GetName()
```

<a id="sym-387503"></a>

## FNiagaraStatelessEmitterTranslator::SanitizeVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 36 · function

```
FString FNiagaraStatelessEmitterTranslator::SanitizeVariableName(const FName VariableName)
```

AST · строки 36–41

```
38 Объявляет — FString SanitizedName(VariableName.ToString());
39 Вызывает SanitizedName.ReplaceInline(TEXT("."), TEXT(""))
40 Возвращает SanitizedName
```

<a id="sym-387504"></a>

## FNiagaraStatelessEmitterTranslator::GetVariableHlslType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 43 · function

```
const TCHAR * FNiagaraStatelessEmitterTranslator::GetVariableHlslType(const FNiagaraTypeDefinition & TypeDef)
```

AST · строки 43–67

```
45 Если (TypeDef == FNiagaraTypeDefinition::GetFloatDef())
47   Возвращает TEXT("float")
49 Иначе
49   Если (TypeDef == FNiagaraTypeDefinition::GetVec2Def())
51     Возвращает TEXT("float2")
53   Иначе
53     Если (TypeDef == FNiagaraTypeDefinition::GetVec3Def() || TypeDef == FNiagaraTypeDefinition::GetPositionDef())
55       Возвращает TEXT("float3")
57     Иначе
57       Если (TypeDef == FNiagaraTypeDefinition::GetVec4Def() || TypeDef == FNiagaraTypeDefinition::GetColorDef() || TypeDef == FNiagaraTypeDefinition::GetQuatDef())
59         Возвращает TEXT("float4")
61       Иначе
61         Если (TypeDef == FNiagaraTypeDefinition::GetIntDef())
63           Возвращает TEXT("int")
65 Вызывает checkNoEntry()
66 Возвращает TEXT("")
```

<a id="sym-387505"></a>

## FNiagaraStatelessEmitterTranslator::WriteHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 69 · function

```
void FNiagaraStatelessEmitterTranslator::WriteHeader(FString & HlslOutput)
```

AST · строки 69–77

```
71 Вызывает HlslOutput.Append(TEXT("// Copyright Epic Games, Inc. All Rights Reserved.\n"))
72 Вызывает HlslOutput.Append(TEXT("\n"))
73 Перебор — for (const TCHAR* Include : DefaultIncludes)
75   Вызывает HlslOutput.Appendf(TEXT("#include \"%s\"\n"), Include)
```

<a id="sym-387506"></a>

## FNiagaraStatelessEmitterTranslator::WriteParticleStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 79 · function

```
void FNiagaraStatelessEmitterTranslator::WriteParticleStruct(FString & HlslOutput,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

AST · строки 79–145

```
81 Ветка препроцессора — #if NIAGARA_STATELESS_TRANSLATION_OLD_MODE
82   Вызывает HlslOutput.Append(TEXT("\n"))
83   Вызывает HlslOutput.Append(TEXT("#define PARTICLE_ATTRIBUTES \\\n"))
85   Объявляет — TConstArrayView<FNiagaraVariableBase> ModuleVariables = EmitterTemplate->GetModuleVariables();
86   Если (ModuleVariables.Num() > 0)
88     Объявляет — TConstArrayView<FNiagaraVariableBase> ImplicitVariables = EmitterTemplate->GetImplicitVariables();
89     Перебор — for (const FNiagaraVariableBase& ParticleVariable : ImplicitVariables)
91       Объявляет — const TCHAR* HlslType = GetVariableHlslType(ParticleVariable.GetType());
92       Объявляет — const FString HlslName = SanitizeVariableName(ParticleVariable.GetName());
93       Вызывает HlslOutput.Appendf(TEXT("\tPARTICLE_ATTRIBUTE_OUTPUT_IMPLICIT(%s, %s) \\\n"), HlslType, *HlslName)
96     Перебор — for (const FNiagaraVariableBase& ParticleVariable : ModuleVariables)
98       Если (ImplicitVariables.Contains(ParticleVariable))
100         Переходит к следующей итерации — continue;
103       Объявляет — const TCHAR* HlslType = GetVariableHlslType(ParticleVariable.GetType());
104       Объявляет — const FString HlslName = SanitizeVariableName(ParticleVariable.GetName());
105       Вызывает HlslOutput.Appendf(TEXT("\tPARTICLE_ATTRIBUTE_OUTPUT(%s, %s) \\\n"), HlslType, *HlslName)
108   Ветка препроцессора — #else
109     Вызывает HlslOutput.Append(TEXT("\n"))
110     Вызывает HlslOutput.Append(TEXT("struct FStatelessParticle\n"))
111     Вызывает HlslOutput.Append(TEXT("{\n"))
112     Вызывает HlslOutput.Append(TEXT("\tbool bAlive;					// If the particle should remain alive or not (only evaluated at specific points)\n"))
113     Вызывает HlslOutput.Append(TEXT("\tuint UniqueID;				// Unique particle index, sequential based on previous spawn info accumulation\n"))
114     Вызывает HlslOutput.Append(TEXT("\tfloat MaterialRandom;			// Random float passed to materials\n"))
115     Вызывает HlslOutput.Append(TEXT("\tfloat Lifetime;					// Overall lifetime for the particle\n"))
116     Вызывает HlslOutput.Append(TEXT("\tfloat Age;						// Current age for the particle\n"))
117     Вызывает HlslOutput.Append(TEXT("\tfloat NormalizedAge;			// Current normalized age for the particle\n"))
118     Вызывает HlslOutput.Append(TEXT("\tfloat PreviousAge;				// Previous age for the particle\n"))
119     Вызывает HlslOutput.Append(TEXT("\tfloat PreviousNormalizedAge;	// Previous normalized age for the particle\n"))
120     Вызывает HlslOutput.Append(TEXT("\tfloat DeltaTime;				// Simulation DT\n"))
121     Вызывает HlslOutput.Append(TEXT("\tfloat InvDeltaTime;				// Simulation Inverse DT\n"))
123     Объявляет — TConstArrayView<FNiagaraVariableBase> ModuleVariables = EmitterTemplate->GetModuleVariables();
124     Если (ModuleVariables.Num() > 0)
126       Объявляет — TConstArrayView<FNiagaraVariableBase> ImplicitVariables = EmitterTemplate->GetImplicitVariables();
128       Вызывает HlslOutput.Append(TEXT("\n"))
129       Вызывает HlslOutput.Append(TEXT("\t// Module Variables\n"))
131       Перебор — for (const FNiagaraVariableBase& ParticleVariable : ModuleVariables)
133         Если (ImplicitVariables.Contains(ParticleVariable))
135           Переходит к следующей итерации — continue;
138         Объявляет — const TCHAR* HlslType = GetVariableHlslType(ParticleVariable.GetType());
139         Объявляет — const FString HlslName = SanitizeVariableName(ParticleVariable.GetName());
140         Вызывает HlslOutput.Appendf(TEXT("\t%s %s;\n"), HlslType, *HlslName)
143     Вызывает HlslOutput.Append(TEXT("};\n"))
```

<a id="sym-387507"></a>

## FNiagaraStatelessEmitterTranslator::WriteModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 147 · function

```
void FNiagaraStatelessEmitterTranslator::WriteModules(FString & HlslOutput,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

AST · строки 147–221

```
149 Ветка препроцессора — #if NIAGARA_STATELESS_TRANSLATION_OLD_MODE
150   Вызывает HlslOutput.Append(TEXT("\n"))
151   Вызывает HlslOutput.Append(TEXT("#define PARTICLE_MODULES \\\n"))
153   Объявляет — TConstArrayView<UClass*> Modules = EmitterTemplate->GetModules();
154   Цикл — for (int iModule = 0; iModule < Modules.Num(); ++iModule)
156     Объявляет — const UClass* ModuleClass = Modules[iModule];
157     Объявляет — const UNiagaraStatelessModule* Module = ModuleClass->GetDefaultObject<UNiagaraStatelessModule>();
158     Объявляет — const TCHAR* ModuleShaderTemplatePath = Module ? Module->GetShaderTemplatePath() : nullptr;
160     Объявляет — FString ShortClassName = ModuleClass->GetName();
161     Вызывает ShortClassName.RemoveFromStart(TEXT("NiagaraStatelessModule_"))
163     Если (ModuleShaderTemplatePath == nullptr)
165       Вызывает HlslOutput.Appendf(TEXT("\tPARTICLE_MODULE(Null) /* %s */ \\\n"), *ShortClassName)
167     Иначе
169       Вызывает HlslOutput.Appendf(TEXT("\tPARTICLE_MODULE(%s) \\\n"), *ShortClassName)
173   Вызывает HlslOutput.Append(TEXT("\n"))
174   Вызывает HlslOutput.Append(TEXT("#include \"/Plugin/FX/Niagara/Private/Stateless/Template/GenerateCS_PreModules.ush\"\n"))
175   Вызывает HlslOutput.Append(TEXT("\n"))
177   Цикл — for (int iModule = 0; iModule < Modules.Num(); ++iModule)
179     Объявляет — const UClass* ModuleClass = Modules[iModule];
180     Объявляет — const UNiagaraStatelessModule* Module = ModuleClass->GetDefaultObject<UNiagaraStatelessModule>();
181     Объявляет — const TCHAR* ModuleShaderTemplatePath = Module ? Module->GetShaderTemplatePath() : nullptr;
182     Если (ModuleShaderTemplatePath)
184       Вызывает HlslOutput.Appendf(TEXT("#include \"%s\"\n"), ModuleShaderTemplatePath)
188   Вызывает HlslOutput.Append(TEXT("\n"))
189   Вызывает HlslOutput.Append(TEXT("#include \"/Plugin/FX/Niagara/Private/Stateless/Template/GenerateCS_PostModules.ush\"\n"))
190   Ветка препроцессора — #else
191     Объявляет — TConstArrayView<UClass*> Modules = EmitterTemplate->GetModules();
192     Если (Modules.Num() == 0)
194       Завершает вызов без значения
197     Вызывает HlslOutput.Append(TEXT("\n"))
198     Цикл — for (int iModule = 0; iModule < Modules.Num(); ++iModule)
200       Объявляет — const UClass* ModuleClass = Modules[iModule];
201       Объявляет — const UNiagaraStatelessModule* Module = ModuleClass->GetDefaultObject<UNiagaraStatelessModule>();
202       Объявляет — const TCHAR* ModuleShaderTemplatePath = Module ? Module->GetShaderTemplatePath() : nullptr;
203       Если (ModuleShaderTemplatePath == nullptr)
205         Переходит к следующей итерации — continue;
208       Объявляет — FString TemplateFile;
209       Вызывает LoadShaderSourceFileChecked(ModuleShaderTemplatePath, EShaderPlatform::SP_PCD3D_SM5, TemplateFile)
214       Вызывает HlslOutput.Append(TemplateFile)
```

<a id="sym-387508"></a>

## FNiagaraStatelessEmitterTranslator::WriteSimulateFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 223 · function

```
void FNiagaraStatelessEmitterTranslator::WriteSimulateFunction(FString & HlslOutput,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

AST · строки 223–251

```
225 Ветка препроцессора — #if NIAGARA_STATELESS_TRANSLATION_OLD_MODE == 0
226   Объявляет — TConstArrayView<UClass*> Modules = EmitterTemplate->GetModules();
227   Если (Modules.Num() == 0)
229     Завершает вызов без значения
232   Вызывает HlslOutput.Append(TEXT("\n"))
233   Вызывает HlslOutput.Append(TEXT("void SimulateParticle(inout FStatelessParticle Particle, int RandomSeedOffset)\n"))
234   Вызывает HlslOutput.Append(TEXT("{\n"))
235   Цикл — for (int iModule = 0; iModule < Modules.Num(); ++iModule)
237     Объявляет — const UClass* ModuleClass = Modules[iModule];
238     Объявляет — const UNiagaraStatelessModule* Module = ModuleClass->GetDefaultObject<UNiagaraStatelessModule>();
239     Объявляет — const TCHAR* ModuleShaderTemplatePath = Module ? Module->GetShaderTemplatePath() : nullptr;
240     Если (ModuleShaderTemplatePath == nullptr)
242       Переходит к следующей итерации — continue;
245     Объявляет — const FString ModuleHLSLName = GetModuleHlslName(ModuleClass, iModule);
246     Вызывает HlslOutput.Append(TEXT("\tGRandomSeedInternal = FNiagaraStatelessDefinitions::MakeRandomSeed(Common_RandomSeed, Particle.UniqueID, RandomSeedOffset + iModule, 0);\n"))
247     Вызывает HlslOutput.Appendf(TEXT("\t%s_Simulate(Particle);\n"), *ModuleHLSLName)
249   Вызывает HlslOutput.Append(TEXT("}\n"))
```

<a id="sym-387509"></a>

## FNiagaraStatelessEmitterTranslator::WriteOutputFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 253 · function

```
void FNiagaraStatelessEmitterTranslator::WriteOutputFunction(FString & HlslOutput,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

AST · строки 253–280

```
255 Ветка препроцессора — #if NIAGARA_STATELESS_TRANSLATION_OLD_MODE == 0
256   Объявляет — TConstArrayView<FNiagaraVariableBase> ShaderOutputVariables = EmitterTemplate->GetShaderOutputVariables();
257   Если (ShaderOutputVariables.Num() == 0)
259     Завершает вызов без значения
262   Вызывает HlslOutput.Append(TEXT("\n"))
263   Вызывает HlslOutput.Appendf(TEXT("DECLARE_SCALAR_ARRAY(uint, ShaderOutputOffsets, %d);\n"), ShaderOutputVariables.Num())
265   Вызывает HlslOutput.Append(TEXT("\n"))
266   Вызывает HlslOutput.Append(TEXT("void OutputParticle(inout FStatelessParticle Particle, uint ParticleIndex)\n"))
267   Вызывает HlslOutput.Append(TEXT("{\n"))
268   Цикл — for (int i = 0; i < ShaderOutputVariables.Num(); ++i)
270     Объявляет — const FNiagaraVariableBase& ParticleVariable = ShaderOutputVariables[i];
271     Объявляет — const FString HlslName = ParticleVariable.GetName().ToString();
273     Вызывает HlslOutput.Appendf(TEXT("\tif ( IsValidComponent(GET_SCALAR_ARRAY_ELEMENT(ShaderOutputOffsets, %d)) )\n"), i)
274     Вызывает HlslOutput.Append(TEXT("\t{\n"))
275     Вызывает HlslOutput.Appendf(TEXT("\t\tOutputComponentData(OutputIndex, GET_SCALAR_ARRAY_ELEMENT(ShaderOutputOffsets, %d), Particle.%s);\n"), i, *HlslName)
276     Вызывает HlslOutput.Append(TEXT("\t}\n"))
278   Вызывает HlslOutput.Append(TEXT("}\n"))
```

<a id="sym-387510"></a>

## FNiagaraStatelessEmitterTranslator::TranslateToCompute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.cpp, строка 282 · function

```
void FNiagaraStatelessEmitterTranslator::TranslateToCompute(FString & HlslOutput,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

AST · строки 282–296

```
284 Объявляет — TConstArrayView<TObjectPtr<UClass>> Modules = EmitterTemplate->GetModules();
286 Вызывает WriteHeader(HlslOutput)
287 Вызывает WriteParticleStruct(HlslOutput, EmitterTemplate)
288 Вызывает WriteModules(HlslOutput, EmitterTemplate)
289 Вызывает WriteSimulateFunction(HlslOutput, EmitterTemplate)
290 Вызывает WriteOutputFunction(HlslOutput, EmitterTemplate)
292 Ветка препроцессора — #if NIAGARA_STATELESS_TRANSLATION_OLD_MODE == 0
293   Вызывает HlslOutput.Append(TEXT("\n"))
294   Вызывает HlslOutput.Append(TEXT("#include \"NiagaraStatelessSimulationTemplate.ush\"\n"))
```

<a id="sym-387511"></a>

## FNiagaraStatelessEmitterTranslator::TranslateToCompute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessEmitterTranslator.h, строка 11 · prototype

```
void FNiagaraStatelessEmitterTranslator::TranslateToCompute(FString & HlslOutput,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

[Разбор связанной реализации](symbols-0388.md#sym-387510)

<a id="sym-387512"></a>

## FNiagaraStatelessExpressionTypeData::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 17 · function

```
bool FNiagaraStatelessExpressionTypeData::IsValid() const
```

AST · строки 17–20

```
19 Возвращает GNiagaraStatelessExpressionsEnabled && ValueExpression.IsValid()
```

<a id="sym-387513"></a>

## FNiagaraStatelessExpressionTypeData::ContainsExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 22 · function

```
bool FNiagaraStatelessExpressionTypeData::ContainsExpression(const FInstancedStruct * Expresssion) const
```

AST · строки 22–32

```
24 Объявляет — const UScriptStruct* ExpressionType = Expresssion ? Expresssion->GetScriptStruct() : nullptr;
25 Возвращает ExpressionType != nullptr && ( ExpressionType == ValueExpression.Get() || ExpressionType == BindingExpression.Get() || OperationExpressions.Contains(ExpressionType) )
```

<a id="sym-387514"></a>

## FNiagaraStatelessExpressionTypeData::IsBindingExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 34 · function

```
bool FNiagaraStatelessExpressionTypeData::IsBindingExpression(const FInstancedStruct * Expression) const
```

AST · строки 34–37

```
36 Возвращает Expression && Expression->GetScriptStruct() == BindingExpression
```

<a id="sym-387515"></a>

## FNiagaraStatelessExpressionTypeData::IsValueExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 39 · function

```
bool FNiagaraStatelessExpressionTypeData::IsValueExpression(const FInstancedStruct * Expression) const
```

AST · строки 39–42

```
41 Возвращает Expression && Expression->GetScriptStruct() == ValueExpression
```

<a id="sym-387516"></a>

## FNiagaraStatelessExpressionTypeData::IsOperationExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 44 · function

```
bool FNiagaraStatelessExpressionTypeData::IsOperationExpression(const FInstancedStruct * Expression) const
```

AST · строки 44–47

```
46 Возвращает Expression && OperationExpressions.Contains(Expression->GetScriptStruct())
```

<a id="sym-387517"></a>

## FNiagaraStatelessExpressionTypeData::GetBindingName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 49 · function

```
FName FNiagaraStatelessExpressionTypeData::GetBindingName(const FInstancedStruct * Expression) const
```

AST · строки 49–53

```
51 Вызывает check(Expression && Expression->GetScriptStruct() == BindingExpression)
52 Возвращает BindingNameField->GetPropertyValue_InContainer(Expression->GetMemory())
```

<a id="sym-387518"></a>

## FNiagaraStatelessExpressionTypeData::MakeBindingStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 55 · function

```
FInstancedStruct FNiagaraStatelessExpressionTypeData::MakeBindingStruct(FName BindingName) const
```

AST · строки 55–60

```
57 Объявляет — FInstancedStruct NewExpression(BindingExpression.Get());
58 Вызывает BindingNameField->SetPropertyValue_InContainer(NewExpression.GetMutableMemory(), BindingName)
59 Возвращает NewExpression
```

<a id="sym-387519"></a>

## FNiagaraStatelessExpressionTypeData::GetTypeData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 62 · function

```
const FNiagaraStatelessExpressionTypeData & FNiagaraStatelessExpressionTypeData::GetTypeData(const FNiagaraTypeDefinition & TypeDef)
```

Границы Ctags · строки 62–123

```
64 Объявляет — static TMap<FNiagaraTypeDefinition, FNiagaraStatelessExpressionTypeData> TypeDefToExpressionData;
65 Если (TypeDefToExpressionData.IsEmpty())
67   Объявляет — static const FName NAME_BindingExpression("BindingExpression");
68   Объявляет — static const FName NAME_ValueExpression("ValueExpression");
69   Объявляет — static const FName NAME_OperationExpression("OperationExpression");
71   Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
73     Объявляет — UScriptStruct* ScriptStruct = *StructIt;
74     Если (!ScriptStruct || !ScriptStruct->IsChildOf<FNiagaraStatelessExpression>())
76       Переходит к следующей итерации — continue;
79     Объявляет — const bool bIsBinding = ScriptStruct->HasMetaData(NAME_BindingExpression);
80     Объявляет — const bool bIsValue = ScriptStruct->HasMetaData(NAME_ValueExpression);
81     Объявляет — const bool bIsOperation = ScriptStruct->HasMetaData(NAME_OperationExpression);
82     Объявляет — const bool bIsAny = bIsBinding || bIsValue || bIsOperation;
83     Если (!bIsAny)
85       Переходит к следующей итерации — continue;
88     Объявляет — FInstancedStruct TempStruct;
89     Вызывает TempStruct.InitializeAs(ScriptStruct, nullptr)
90     Объявляет — const FNiagaraStatelessExpression& Expression = TempStruct.Get<FNiagaraStatelessExpression>();
91     Объявляет — FNiagaraStatelessExpressionTypeData& ExpressionTypeData = TypeDefToExpressionData.FindOrAdd(Expression.GetOutputTypeDef());
92     Записывает в ExpressionTypeData.TypeDef значение Expression.GetOutputTypeDef()
94     Если (bIsBinding)
96       Объявляет — FNameProperty* NameProperty = CastField<FNameProperty>(ScriptStruct->ChildProperties);
97       Если (ensure(NameProperty && NameProperty->Next == nullptr))
99         Записывает в ExpressionTypeData.BindingExpression значение ScriptStruct
100         Записывает в ExpressionTypeData.BindingNameField значение NameProperty
103     Иначе
103       Если (bIsValue)
105         Объявляет — FProperty* ValueProperty = CastField<FProperty>(ScriptStruct->ChildProperties);
106         Если (ensure(ValueProperty && ValueProperty->Next == nullptr))
108           Если (ensure(FNiagaraTypeDefinition(ValueProperty, FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Deny) == Expression.GetOutputTypeDef()))
110             Записывает в ExpressionTypeData.ValueExpression значение ScriptStruct
111             Записывает в ExpressionTypeData.ValueProperty значение ValueProperty
115       Иначе
115         Если (bIsOperation)
117           Вызывает ExpressionTypeData.OperationExpressions.Add(ScriptStruct)
122 Возвращает TypeDefToExpressionData.FindOrAdd(TypeDef)
```

<a id="sym-387520"></a>

## FNiagaraStatelessExpressionTypeData::GetTypeData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.cpp, строка 125 · function

```
const FNiagaraStatelessExpressionTypeData & FNiagaraStatelessExpressionTypeData::GetTypeData(const FInstancedStruct * Expression)
```

Границы Ctags · строки 125–129

```
127 Вызывает check(Expression)
128 Возвращает GetTypeData(Expression->Get<const FNiagaraStatelessExpression>().GetOutputTypeDef())
```

<a id="sym-387521"></a>

## FNiagaraStatelessExpressionTypeData::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 21 · prototype

```
bool FNiagaraStatelessExpressionTypeData::IsValid() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387512)

<a id="sym-387522"></a>

## FNiagaraStatelessExpressionTypeData::ContainsExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 22 · prototype

```
bool FNiagaraStatelessExpressionTypeData::ContainsExpression(const FInstancedStruct * Expresssion) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387513)

<a id="sym-387523"></a>

## FNiagaraStatelessExpressionTypeData::IsBindingExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 24 · prototype

```
bool FNiagaraStatelessExpressionTypeData::IsBindingExpression(const FInstancedStruct * Expression) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387514)

<a id="sym-387524"></a>

## FNiagaraStatelessExpressionTypeData::IsValueExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 25 · prototype

```
bool FNiagaraStatelessExpressionTypeData::IsValueExpression(const FInstancedStruct * Expression) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387515)

<a id="sym-387525"></a>

## FNiagaraStatelessExpressionTypeData::IsOperationExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 26 · prototype

```
bool FNiagaraStatelessExpressionTypeData::IsOperationExpression(const FInstancedStruct * Expression) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387516)

<a id="sym-387526"></a>

## FNiagaraStatelessExpressionTypeData::GetBindingName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 28 · prototype

```
FName FNiagaraStatelessExpressionTypeData::GetBindingName(const FInstancedStruct * Expression) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387517)

<a id="sym-387527"></a>

## FNiagaraStatelessExpressionTypeData::MakeBindingStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 29 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionTypeData::MakeBindingStruct(FName BindingName) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387518)

<a id="sym-387528"></a>

## FNiagaraStatelessExpressionTypeData::GetTypeData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 31 · prototype

```
const FNiagaraStatelessExpressionTypeData & FNiagaraStatelessExpressionTypeData::GetTypeData(const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0388.md#sym-387519)

<a id="sym-387529"></a>

## FNiagaraStatelessExpressionTypeData::GetTypeData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/NiagaraStatelessExpressionTypeData.h, строка 32 · prototype

```
const FNiagaraStatelessExpressionTypeData & FNiagaraStatelessExpressionTypeData::GetTypeData(const FInstancedStruct * Expression)
```

[Разбор связанной реализации](symbols-0388.md#sym-387520)

<a id="sym-387530"></a>

## SNiagaraStatelessExpressionPrivate::FSelectExpressionTypeAction::FSelectExpressionTypeAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 49 · function

```
SNiagaraStatelessExpressionPrivate::FSelectExpressionTypeAction::FSelectExpressionTypeAction()
```

AST · строки 49–49

```
49 Инициализирует — : FEdGraphSchemaAction()
49 Пустое тело функции.
```

<a id="sym-387531"></a>

## SNiagaraStatelessExpressionPrivate::FSelectExpressionTypeAction::FSelectExpressionTypeAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 51 · function

```
SNiagaraStatelessExpressionPrivate::FSelectExpressionTypeAction::FSelectExpressionTypeAction(FInstancedStruct InExpressionStruct,FText InCategory,FText InDisplayName,FText InToolTipText)
```

AST · строки 51–61

```
52 Инициализирует — : FEdGraphSchemaAction( MoveTemp(InCategory), MoveTemp(InDisplayName), MoveTemp(InToolTipText), 0, FText() ) , ExpressionStruct(MoveTemp(InExpressionStruct))
60 Пустое тело функции.
```

<a id="sym-387532"></a>

## SNiagaraStatelessExpressionPrivate::FSelectExpressionTypeAction::PerformAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 64 · function

```
UEdGraphNode * SNiagaraStatelessExpressionPrivate::FSelectExpressionTypeAction::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–67

```
66 Возвращает nullptr
```

<a id="sym-387533"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 76 · function

```
SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::DECLARE_DELEGATE_OneParam(FOnActionSelected,const FInstancedStruct &)
```

Границы Ctags · строки 76–78

```
78 Пустое тело функции.
```

<a id="sym-387534"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 79 · prototype

```
SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::SLATE_ARGUMENT(FNiagaraTypeDefinition,ExpressionTypeDef)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-387535"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 84 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::Construct(const FArguments & InArgs)
```

AST · строки 84–100

```
86 Записывает в ExpressionTypeDef значение InArgs._ExpressionTypeDef
87 Записывает в ActionSelected значение InArgs._OnActionSelected
88 Записывает в GetAvailableBindings значение InArgs._OnGetAvailableBindings
90 Операция — ChildSlot [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SExpressionTypeSelector::OnGetMenuContent) .ContentPadding(2) .MenuPlacement(MenuPlacement_BelowRightAnchor) //.ToolTipText(this, &SExpressionTypeSelector::GetTooltipText) ]
```

<a id="sym-387536"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 102 · function

```
TSharedRef<SWidget> SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::OnGetMenuContent() const
```

AST · строки 102–120

```
104 Объявляет — FGraphActionMenuBuilder MenuBuilder;
106 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ SNew(SGraphActionMenu) .OnActionSelected(this, &SExpressionTypeSelector::OnActionSelected) .OnCreateWidgetForAction(this, &SExpressionTypeSelector::OnCreateWidgetForAction) .OnCollectAllActions(this, &SExpressionTypeSelector::CollectAllActions) .AutoExpandActionMenu(true) .ShowFilterTextBox(true) ] ]
```

<a id="sym-387537"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 122 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType) const
```

AST · строки 122–140

```
124 Если ((InSelectionType != ESelectInfo::OnMouseClick && InSelectionType != ESelectInfo::OnKeyPress))
126   Завершает вызов без значения
129 Вызывает FSlateApplication::Get().DismissAllMenus()
131 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& SelectedAction : SelectedActions)
133   Если (SelectedAction.IsValid() == false)
135     Переходит к следующей итерации — continue;
138   Вызывает ActionSelected.ExecuteIfBound(static_cast<FSelectExpressionTypeAction*>(SelectedAction.Get())->ExpressionStruct)
```

<a id="sym-387538"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 142 · function

```
TSharedRef<SWidget> SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData) const
```

AST · строки 142–177

```
144 Объявляет — const FNiagaraStatelessExpressionTypeData& TypeData = FNiagaraStatelessExpressionTypeData::GetTypeData(ExpressionTypeDef);
145 Если (TypeData.IsValid() == false)
147   Возвращает SNullWidget::NullWidget
150 Объявляет — FSelectExpressionTypeAction* ExpressionAction = static_cast<FSelectExpressionTypeAction*>(InCreateData->Action.Get());
151 Если (ExpressionAction->ExpressionStruct.GetScriptStruct() == TypeData.BindingExpression)
153   Объявляет — const FName BindingName = TypeData.GetBindingName(&ExpressionAction->ExpressionStruct);
155   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SNiagaraParameterName) .ParameterName(BindingName) .IsReadOnly(true) ]
165 Иначе
167   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-387539"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 179 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionTypeSelector::CollectAllActions(FGraphActionListBuilderBase & OutAllActions) const
```

AST · строки 179–240

```
181 Объявляет — const FNiagaraStatelessExpressionTypeData& TypeData = FNiagaraStatelessExpressionTypeData::GetTypeData(ExpressionTypeDef);
182 Если (TypeData.IsValid() == false)
184   Завершает вызов без значения
188 Если (UScriptStruct* ValueExpression = TypeData.ValueExpression.Get())
190   Вызывает OutAllActions.AddAction( MakeShared<FSelectExpressionTypeAction>( FInstancedStruct(ValueExpression), FText(), LOCTEXT("NewLocalValue", "New Local Value"), LOCTEXT("NewLocalValueTooltip", "Set to a constant value") ) )
201 Если (UScriptStruct* BindingExpression = TypeData.BindingExpression.Get())
203   Если (GetAvailableBindings.IsBound())
205     Объявляет — const TArray<FNiagaraVariableBase> AvailableBindings = GetAvailableBindings.Execute();
206     Перебор — for (const FNiagaraVariableBase& Binding : AvailableBindings)
208       Если (Binding.GetType() != ExpressionTypeDef)
210         Переходит к следующей итерации — continue;
213       Вызывает OutAllActions.AddAction( MakeShared<FSelectExpressionTypeAction>( TypeData.MakeBindingStruct(Binding.GetName()), LOCTEXT("LinkInput", "Link Input"), FText::FromName(Binding.GetName()), LOCTEXT("LinkInputTooltip", "Set the parameter") //-TOOD: ) )
226 Перебор — for (TWeakObjectPtr<UScriptStruct> WeakExpressionStruct : TypeData.OperationExpressions)
228   Если (UScriptStruct* ExpressionStruct = WeakExpressionStruct.Get())
230     Вызывает OutAllActions.AddAction( MakeShared<FSelectExpressionTypeAction>( FInstancedStruct(ExpressionStruct), LOCTEXT("Operation", "Operation"), ExpressionStruct->GetDisplayNameText(), ExpressionStruct->GetToolTipText() ) )
```

<a id="sym-387540"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 252 · function

```
SNiagaraStatelessExpressionPrivate::SExpressionWidget::SLATE_BEGIN_ARGS(SExpressionWidget)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-387541"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 253 · prototype

```
SNiagaraStatelessExpressionPrivate::SExpressionWidget::SLATE_EVENT(FOnGetAvailableBindings,OnGetAvailableBindings)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-387542"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 257 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionWidget::Construct(const FArguments & InArgs,FInstancedStruct * InExpressionStruct,int32 InDepth,FText InDisplayName)
```

AST · строки 257–277

```
259 Записывает в Depth значение InDepth
260 Записывает в DisplayName значение InDisplayName
261 Записывает в ExpressionStruct значение InExpressionStruct
262 Записывает в WidgetContainer значение SNew(SVerticalBox)
263 Записывает в GetAvailableBindings значение InArgs._OnGetAvailableBindings
264 Записывает в ExecuteTransaction значение InArgs._OnExecuteTransaction
266 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(10 * Depth, 0, 0, 0) [ WidgetContainer.ToSharedRef() ] ]
276 Вызывает RebuildChildren()
```

<a id="sym-387543"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 279 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionWidget::Construct(const FArguments & InArgs,FInstancedStruct * InExpressionStruct)
```

AST · строки 279–282

```
281 Вызывает Construct(InArgs, InExpressionStruct, 0, FText())
```

<a id="sym-387544"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::GetExpressionWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 285 · function

```
TSharedRef<SWidget> SNiagaraStatelessExpressionPrivate::SExpressionWidget::GetExpressionWidget() const
```

AST · строки 285–331

```
287 Объявляет — const FNiagaraStatelessExpressionTypeData& TypeData = FNiagaraStatelessExpressionTypeData::GetTypeData(ExpressionStruct);
290 Если (TypeData.IsBindingExpression(ExpressionStruct))
292   Возвращает SNew(SNiagaraParameterName) .ParameterName(TypeData.GetBindingName(ExpressionStruct)) .IsReadOnly(true)
299 Если (TypeData.IsValueExpression(ExpressionStruct))
301   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
302   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(TypeData.TypeDef);
303   Если (TypeEditorUtilities.IsValid())
305     Объявляет — TSharedRef<FStructOnScope> ValueStructOnScope = MakeShared<FStructOnScope>( TypeData.TypeDef.GetStruct(), const_cast<uint8*>(TypeData.ValueProperty->ContainerPtrToValuePtr<uint8>(ExpressionStruct->GetMemory())) //-TODO: Remove? );
310     Объявляет — FNiagaraInputParameterCustomization CustomizationOptions;
311     Записывает в CustomizationOptions.bBroadcastValueChangesOnCommitOnly значение true
312     Объявляет — TSharedPtr<SNiagaraParameterEditor> ValueParameterEditor = TypeEditorUtilities->CreateParameterEditor(TypeData.TypeDef, EUnit::Unspecified, CustomizationOptions);
313     Вызывает ValueParameterEditor->UpdateInternalValueFromStruct(ValueStructOnScope)
314     Вызывает ValueParameterEditor->SetOnValueChanged( SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &SExpressionWidget::OnValueChanged, ValueParameterEditor, ValueStructOnScope) )
318     Возвращает ValueParameterEditor.ToSharedRef()
321   Возвращает SNullWidget::NullWidget
325 Вызывает check(TypeData.IsOperationExpression(ExpressionStruct))
327 Возвращает SNew(STextBlock) .Text(ExpressionStruct->GetScriptStruct()->GetDisplayNameText()) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText")
```

<a id="sym-387545"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::CreateTypeSelector

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 333 · function

```
TSharedRef<SWidget> SNiagaraStatelessExpressionPrivate::SExpressionWidget::CreateTypeSelector()
```

AST · строки 333–341

```
335 Объявляет — const FNiagaraStatelessExpressionTypeData& TypeData = FNiagaraStatelessExpressionTypeData::GetTypeData(ExpressionStruct);
336 Возвращает SNew(SExpressionTypeSelector) .ExpressionTypeDef(TypeData.TypeDef) .OnActionSelected(this, &SExpressionWidget::OnChangeExpression) .OnGetAvailableBindings(GetAvailableBindings)
```

<a id="sym-387546"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::RebuildChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 343 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionWidget::RebuildChildren()
```

AST · строки 343–410

```
346 Вызывает WidgetContainer->ClearChildren()
350 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
352 Если (DisplayName.IsEmpty() == false)
354   Операция — HorizontalBox->AddSlot() .Padding(0, 0, 5, 0) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text(DisplayName) ]
364 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .AutoWidth() [ GetExpressionWidget() ]
371 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .AutoWidth() [ CreateTypeSelector() ]
378 Операция — WidgetContainer->AddSlot() .VAlign(VAlign_Top) .AutoHeight() [ HorizontalBox ]
387 Объявляет — const FNiagaraStatelessExpressionTypeData& TypeData = FNiagaraStatelessExpressionTypeData::GetTypeData(ExpressionStruct);
388 Если (TypeData.IsOperationExpression(ExpressionStruct))
390   Цикл — for (TFieldIterator<FProperty> PropertyIt(ExpressionStruct->GetScriptStruct()); PropertyIt; ++PropertyIt)
392     Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(*PropertyIt);
393     Если (StructProperty == nullptr || StructProperty->Struct != FInstancedStruct::StaticStruct())
395       Переходит к следующей итерации — continue;
398     Объявляет — FInstancedStruct* InnerExpressionStruct = StructProperty->ContainerPtrToValuePtr<FInstancedStruct>(ExpressionStruct->GetMutableMemory());
400     Операция — WidgetContainer->AddSlot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SExpressionWidget, InnerExpressionStruct, Depth + 1, StructProperty->GetDisplayNameText()) .OnGetAvailableBindings(GetAvailableBindings) .OnExecuteTransaction(ExecuteTransaction) ]
```

<a id="sym-387547"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnChangeExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 412 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnChangeExpression(const FInstancedStruct & NewExpression)
```

AST · строки 412–425

```
414 Вызывает WidgetContainer->ClearChildren()
416 Вызывает ExecuteTransaction.ExecuteIfBound( LOCTEXT("ChangeExpression", " Change Expression"), //-TODO: Make more verbose [&]() { ExpressionStruct->InitializeAs(NewExpression.GetScriptStruct(), NewExpression.GetMemory()); } )
424 Вызывает RebuildChildren()
```

<a id="sym-387548"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnChangeExpression::__anon1405b0420102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 419 · function

```
SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnChangeExpression::__anon1405b0420102()
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [&]
420 Вызывает ExpressionStruct->InitializeAs(NewExpression.GetScriptStruct(), NewExpression.GetMemory())
```

<a id="sym-387549"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 427 · function

```
void SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnValueChanged(TSharedPtr<SNiagaraParameterEditor> ParameterEditor,TSharedRef<FStructOnScope> ValueStructOnScope) const
```

AST · строки 427–436

```
429 Вызывает ExecuteTransaction.ExecuteIfBound( LOCTEXT("ChangeValue", " Change Expression Value"), //-TODO: Make more verbose [&]() { ParameterEditor->UpdateStructFromInternalValue(ValueStructOnScope); } )
```

<a id="sym-387550"></a>

## SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnValueChanged::__anon1405b0420202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 432 · function

```
SNiagaraStatelessExpressionPrivate::SExpressionWidget::OnValueChanged::__anon1405b0420202()
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — [&]
433 Вызывает ParameterEditor->UpdateStructFromInternalValue(ValueStructOnScope)
```

<a id="sym-387551"></a>

## SNiagaraStatelessExpressionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 450 · function

```
void SNiagaraStatelessExpressionWidget::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 450–560

```
452 Записывает в DistributionAdapter значение InDistributionAdapter
455 Объявляет — FInstancedStruct& ExpressionStruct = DistributionAdapter->GetExpressionRoot();
456 Объявляет — const FNiagaraStatelessExpressionTypeData& TypeData = FNiagaraStatelessExpressionTypeData::GetTypeData(DistributionAdapter->GetExpressionTypeDef());
457 Если (TypeData.IsValid() == false)
459   Вызывает checkNoEntry()
460   Завершает вызов без значения
464 Если (TypeData.ContainsExpression(&ExpressionStruct) == false)
466   Вызывает ExpressionStruct.InitializeAs(TypeData.ValueExpression.Get())
469 Операция — ChildSlot [ SNew(SNiagaraStatelessExpressionPrivate::SExpressionWidget, &ExpressionStruct) .OnGetAvailableBindings(this, &SNiagaraStatelessExpressionWidget::GetAvailableBindings) .OnExecuteTransaction(this, &SNiagaraStatelessExpressionWidget::ExecuteTransaction) ]
476 Ветка препроцессора — #if 0
500   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
501   Ветка препроцессора — #if 0
502     Объявляет — FPropertyRowGeneratorArgs Args;
504     Записывает в PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
505     Вызывает PropertyRowGenerator->SetStructure(InDistributionAdapter->MakeStructOnScope())
507     Объявляет — TArray<TSharedRef<IDetailTreeNode>> RootNodes = PropertyRowGenerator->GetRootTreeNodes();
508     Если (RootNodes.Num() == 1)
510       Объявляет — static TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
511       Вызывает RootNodes[0]->GetChildren(ChildNodes)
513       Объявляет — FNodeWidgets NodeWidgets = ChildNodes[1]->CreateNodeWidgets();
514       Операция — ChildSlot [ NodeWidgets.ValueWidget.ToSharedRef() ]
519     Ветка препроцессора — #else
520       Объявляет — FDetailsViewArgs DetailsViewArgs;
521       Записывает в DetailsViewArgs.bHideSelectionTip значение true
522       Записывает в DetailsViewArgs.bAllowSearch значение false
525       Объявляет — FStructureDetailsViewArgs StructureViewArgs;
526       Записывает в StructureViewArgs.bShowObjects значение true
527       Записывает в StructureViewArgs.bShowAssets значение true
528       Записывает в StructureViewArgs.bShowClasses значение true
529       Записывает в StructureViewArgs.bShowInterfaces значение true
531       Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyEditorModule.CreateStructureDetailView( DetailsViewArgs, StructureViewArgs, DistributionAdapter->MakeStructOnScope() );
535       Операция — ChildSlot [ StructureDetailsView->GetWidget().ToSharedRef() ]
```

<a id="sym-387552"></a>

## SNiagaraStatelessExpressionWidget::GetAvailableBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 562 · function

```
TArray<FNiagaraVariableBase> SNiagaraStatelessExpressionWidget::GetAvailableBindings() const
```

Возвращает результат DistributionAdapter->GetAvailableBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает DistributionAdapter->GetAvailableBindings()
```

<a id="sym-387553"></a>

## SNiagaraStatelessExpressionWidget::ExecuteTransaction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.cpp, строка 567 · function

```
void SNiagaraStatelessExpressionWidget::ExecuteTransaction(FText TransactionText,TFunction<void ()> TransactionFunc)
```

AST · строки 567–570

```
569 Вызывает DistributionAdapter->ExecuteTransaction(MoveTemp(TransactionText), MoveTemp(TransactionFunc))
```

<a id="sym-387554"></a>

## SNiagaraStatelessExpressionWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.h, строка 15 · function

```
SNiagaraStatelessExpressionWidget::SLATE_BEGIN_ARGS(SNiagaraStatelessExpressionWidget)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-387555"></a>

## SNiagaraStatelessExpressionWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.h, строка 16 · prototype

```
SNiagaraStatelessExpressionWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-387556"></a>

## SNiagaraStatelessExpressionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.h, строка 18 · prototype

```
void SNiagaraStatelessExpressionWidget::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387551)

<a id="sym-387557"></a>

## SNiagaraStatelessExpressionWidget::GetAvailableBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.h, строка 21 · prototype

```
TArray<FNiagaraVariableBase> SNiagaraStatelessExpressionWidget::GetAvailableBindings() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387552)

<a id="sym-387558"></a>

## SNiagaraStatelessExpressionWidget::ExecuteTransaction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Stateless/SNiagaraStatelessExpressionWidget.h, строка 22 · prototype

```
void SNiagaraStatelessExpressionWidget::ExecuteTransaction(FText TransactionText,TFunction<void ()> TransactionFunc)
```

[Разбор связанной реализации](symbols-0388.md#sym-387553)

<a id="sym-387559"></a>

## UE::Niagara::FEmitterScriptAdapterFactory::FEmitterScriptAdapterFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 17 · function

```
UE::Niagara::FEmitterScriptAdapterFactory::FEmitterScriptAdapterFactory(const FGuid & InEmitterHandleId,ENiagaraScriptUsage InUsage)
```

AST · строки 17–21

```
18 Инициализирует — : EmitterHandleId(InEmitterHandleId) , Usage(InUsage)
20 Пустое тело функции.
```

<a id="sym-387560"></a>

## UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 23 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapter(UNiagaraSystem * InSourceObject) const
```

Возвращает результат CreateAdapterInternal с аргументами InSourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает CreateAdapterInternal(InSourceObject)
```

<a id="sym-387561"></a>

## UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 28 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapter(const UNiagaraSystem * InSourceObject) const
```

Возвращает результат CreateAdapterInternal с аргументами InSourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает CreateAdapterInternal(InSourceObject)
```

<a id="sym-387562"></a>

## UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapterInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 35 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapterInternal(TSystem OwningSystem) const
```

AST · строки 35–59

```
37 Если (OwningSystem != nullptr)
39   Объявляет — const FNiagaraEmitterHandle* EmitterHandle = OwningSystem->GetEmitterHandles().FindByPredicate([this](const FNiagaraEmitterHandle& EmitterHandle) { return EmitterHandle.GetId() == EmitterHandleId; });
41   Если (EmitterHandle != nullptr)
43     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle->GetEmitterData();
44     Выбор ветви — switch (Usage)
46       Ветка ENiagaraScriptUsage::EmitterSpawnScript
47         Возвращает FStackScriptAdapter::Create(OwningSystem, EmitterHandleId, EmitterData->EmitterSpawnScriptProps.Script)
48       Ветка ENiagaraScriptUsage::EmitterUpdateScript
49         Возвращает FStackScriptAdapter::Create(OwningSystem, EmitterHandleId, EmitterData->EmitterUpdateScriptProps.Script)
50       Ветка ENiagaraScriptUsage::ParticleSpawnScript
51       Ветка ENiagaraScriptUsage::ParticleSpawnScriptInterpolated
52         Возвращает FStackScriptAdapter::Create(OwningSystem, EmitterHandleId, EmitterData->SpawnScriptProps.Script)
53       Ветка ENiagaraScriptUsage::ParticleUpdateScript
54         Возвращает FStackScriptAdapter::Create(OwningSystem, EmitterHandleId, EmitterData->UpdateScriptProps.Script)
58 Возвращает MakeShared<FStackScriptAdapter>()
```

<a id="sym-387563"></a>

## UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapterInternal::__anon9ad359190102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 40 · function

```
UE::Niagara::FEmitterScriptAdapterFactory::CreateAdapterInternal::__anon9ad359190102(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 40–40

```
39 Захват лямбды — [this]
40 Возвращает EmitterHandle.GetId() == EmitterHandleId
```

<a id="sym-387564"></a>

## UE::Niagara::FEmitterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 66 · function

```
TSharedRef<FEmitterAdapter> UE::Niagara::FEmitterAdapter::Create(UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

AST · строки 66–71

```
68 Объявляет — TSharedRef<FEmitterAdapter> EmitterAdapter = MakeShared<FEmitterAdapter>();
69 Вызывает EmitterAdapter->Initialize(InOwningSystem, InEmitterHandle)
70 Возвращает EmitterAdapter
```

<a id="sym-387565"></a>

## UE::Niagara::FEmitterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 73 · function

```
TSharedRef<FEmitterAdapter> UE::Niagara::FEmitterAdapter::Create(const UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

AST · строки 73–78

```
75 Объявляет — TSharedRef<FEmitterAdapter> EmitterAdapter = MakeShared<FEmitterAdapter>();
76 Вызывает EmitterAdapter->Initialize(InOwningSystem, InEmitterHandle)
77 Возвращает EmitterAdapter
```

<a id="sym-387566"></a>

## UE::Niagara::FEmitterAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 80 · function

```
TSharedRef<const FEmitterAdapter> UE::Niagara::FEmitterAdapter::CreateConst(const UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

AST · строки 80–85

```
82 Объявляет — TSharedRef<FEmitterAdapter> EmitterAdapter = MakeShared<FEmitterAdapter>();
83 Вызывает EmitterAdapter->Initialize(InOwningSystem, InEmitterHandle)
84 Возвращает EmitterAdapter
```

<a id="sym-387567"></a>

## UE::Niagara::FEmitterAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 87 · function

```
bool UE::Niagara::FEmitterAdapter::IsValidAdapter() const
```

AST · строки 87–90

```
89 Возвращает OwningSystemConstWeak.Get() != nullptr && EmitterHandleId.IsValid()
```

<a id="sym-387568"></a>

## UE::Niagara::FEmitterAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 92 · function

```
bool UE::Niagara::FEmitterAdapter::IsValidWriteAdapter() const
```

AST · строки 92–95

```
94 Возвращает OwningSystemWeak.IsSet() && OwningSystemWeak.GetValue().Get() != nullptr && EmitterHandleId.IsValid()
```

<a id="sym-387569"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 97 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript()
```

Возвращает результат EmitterSpawnScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает EmitterSpawnScript.Get()
```

<a id="sym-387570"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 102 · function

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript() const
```

Возвращает результат EmitterSpawnScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает EmitterSpawnScript.Get()
```

<a id="sym-387571"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 107 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript()
```

Возвращает результат EmitterUpdateScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает EmitterUpdateScript.Get()
```

<a id="sym-387572"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 112 · function

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript() const
```

Возвращает результат EmitterUpdateScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает EmitterUpdateScript.Get()
```

<a id="sym-387573"></a>

## UE::Niagara::FEmitterAdapter::GetParticleSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 117 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleSpawnScript()
```

Возвращает результат ParticleSpawnScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает ParticleSpawnScript.Get()
```

<a id="sym-387574"></a>

## UE::Niagara::FEmitterAdapter::GetParticleSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 122 · function

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleSpawnScript() const
```

Возвращает результат ParticleSpawnScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает ParticleSpawnScript.Get()
```

<a id="sym-387575"></a>

## UE::Niagara::FEmitterAdapter::GetParticleUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 127 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleUpdateScript()
```

Возвращает результат ParticleUpdateScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает ParticleUpdateScript.Get()
```

<a id="sym-387576"></a>

## UE::Niagara::FEmitterAdapter::GetParticleUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 132 · function

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleUpdateScript() const
```

Возвращает результат ParticleUpdateScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ParticleUpdateScript.Get()
```

<a id="sym-387577"></a>

## UE::Niagara::FEmitterAdapter::GetNumScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 138 · function

```
int32 UE::Niagara::FEmitterAdapter::GetNumScripts() const
```

AST · строки 138–141

```
140 Возвращает 4
```

<a id="sym-387578"></a>

## UE::Niagara::FEmitterAdapter::GetScriptAt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 143 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetScriptAt(int32 Index)
```

AST · строки 143–157

```
145 Вызывает checkf(Index > INDEX_NONE && Index < GetNumScripts(), TEXT("Index out of range"))
146 Выбор ветви — switch (Index)
148   Ветка 0
149     Возвращает GetEmitterSpawnScript()
150   Ветка 1
151     Возвращает GetEmitterUpdateScript()
152   Ветка 2
153     Возвращает GetParticleSpawnScript()
154   Ветка default
155     Возвращает GetParticleUpdateScript()
```

<a id="sym-387579"></a>

## UE::Niagara::FEmitterAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 159 · function

```
FScriptSharedRefCollection UE::Niagara::FEmitterAdapter::GetScripts()
```

Возвращает результат FScriptSharedRefCollection с аргументами &StackScriptAdapterCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FScriptSharedRefCollection(&StackScriptAdapterCollection)
```

<a id="sym-387580"></a>

## UE::Niagara::FEmitterAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 164 · function

```
FScriptConstSharedRefCollection UE::Niagara::FEmitterAdapter::GetScripts() const
```

Возвращает результат FScriptConstSharedRefCollection с аргументами &StackScriptAdapterCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FScriptConstSharedRefCollection(&StackScriptAdapterCollection)
```

<a id="sym-387581"></a>

## UE::Niagara::FEmitterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 169 · function

```
void UE::Niagara::FEmitterAdapter::Initialize(UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

AST · строки 169–180

```
171 Записывает в OwningSystemWeak значение InOwningSystem
172 Записывает в OwningSystemConstWeak значение InOwningSystem
173 Записывает в EmitterName значение *InEmitterHandle.GetUniqueInstanceName()
174 Записывает в EmitterHandleId значение InEmitterHandle.GetId()
175 Вызывает EmitterSpawnScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::EmitterSpawnScript))
176 Вызывает EmitterUpdateScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::EmitterUpdateScript))
177 Вызывает ParticleSpawnScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::ParticleSpawnScript))
178 Вызывает ParticleUpdateScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::ParticleUpdateScript))
179 Вызывает StackScriptAdapterCollection.Initialize(this->AsShared())
```

<a id="sym-387582"></a>

## UE::Niagara::FEmitterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/EmitterAdapter.cpp, строка 182 · function

```
void UE::Niagara::FEmitterAdapter::Initialize(const UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

AST · строки 182–192

```
184 Записывает в OwningSystemConstWeak значение InOwningSystem
185 Записывает в EmitterName значение *InEmitterHandle.GetUniqueInstanceName()
186 Записывает в EmitterHandleId значение InEmitterHandle.GetId()
187 Вызывает EmitterSpawnScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::EmitterSpawnScript))
188 Вызывает EmitterUpdateScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::EmitterUpdateScript))
189 Вызывает ParticleSpawnScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::ParticleSpawnScript))
190 Вызывает ParticleUpdateScript.Initialize(InOwningSystem, MakeShared<FEmitterScriptAdapterFactory>(EmitterHandleId, ENiagaraScriptUsage::ParticleUpdateScript))
191 Вызывает StackScriptAdapterCollection.Initialize(this->AsShared())
```

<a id="sym-387583"></a>

## UE::Niagara::FStackFunctionInputAdapterFactory::FStackFunctionInputAdapterFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 20 · function

```
UE::Niagara::FStackFunctionInputAdapterFactory::FStackFunctionInputAdapterFactory(FGuid InOwningEmitterHandleId)
```

AST · строки 20–23

```
21 Инициализирует — : OwningEmitterHandleId(InOwningEmitterHandleId)
22 Пустое тело функции.
```

<a id="sym-387584"></a>

## UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 25 · function

```
void UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdapters(UNiagaraSystem * OwningSystem,UNiagaraScript * OwningScript,UNiagaraNodeFunctionCall * OwningFunctionCallNode,TArray<TSharedRef<FStackFunctionInputAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами OwningSystem, OwningScript, OwningFunctionCallNode, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает CreateAdaptersInternal(OwningSystem, OwningScript, OwningFunctionCallNode, OutAdapters)
```

<a id="sym-387585"></a>

## UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 30 · function

```
void UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdapters(const UNiagaraSystem * OwningSystem,const UNiagaraScript * OwningScript,const UNiagaraNodeFunctionCall * OwningFunctionCallNode,TArray<TSharedRef<FStackFunctionInputAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами OwningSystem, OwningScript, OwningFunctionCallNode, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает CreateAdaptersInternal(OwningSystem, OwningScript, OwningFunctionCallNode, OutAdapters)
```

<a id="sym-387586"></a>

## UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdaptersInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 37 · function

```
void UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdaptersInternal(TSystem * OwningSystem,TScript * OwningScript,TFunction * OwningFunctionCallNode,TArray<TSharedRef<FStackFunctionInputAdapter>> & OutAdapters) const
```

AST · строки 37–62

```
39 Объявляет — using namespace UE::Niagara::TraversalCache;
40 Объявляет — FVersionedNiagaraEmitterData* OwningEmitterData = nullptr;
41 Если (OwningEmitterHandleId.IsValid())
43   Объявляет — const FNiagaraEmitterHandle* OwningEmitterHandle = OwningSystem->GetEmitterHandles().FindByPredicate([this](const FNiagaraEmitterHandle& EmitterHandle) { return EmitterHandle.GetId() == OwningEmitterHandleId; });
45   Если (OwningEmitterHandle == nullptr)
47     Завершает вызов без значения
49   Записывает в OwningEmitterData значение OwningEmitterHandle->GetEmitterData()
52 Объявляет — FTopLevelScriptStaticContext StaticContext;
53 Вызывает FStaticContextBuilder::CreateTopLevelScriptContext(*OwningSystem, OwningEmitterData, *OwningScript, StaticContext)
54 Объявляет — TArray<FNiagaraVariable> InputReads;
55 Объявляет — TSet<FNiagaraVariable> HiddenInputReads;
56 Вызывает FTraversalCache::GetStackFunctionReads(StaticContext, *OwningFunctionCallNode, InputReads, HiddenInputReads, TraversalCache::EStackFunctionReadFilterFlags::InputsOnly)
58 Перебор — for (const FNiagaraVariable& InputRead : InputReads)
60   Вызывает OutAdapters.Add(FStackFunctionInputAdapter::Create(OwningFunctionCallNode, InputRead))
```

<a id="sym-387587"></a>

## UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdaptersInternal::__anonb79364fb0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 44 · function

```
UE::Niagara::FStackFunctionInputAdapterFactory::CreateAdaptersInternal::__anonb79364fb0102(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 44–44

```
43 Захват лямбды — [this]
44 Возвращает EmitterHandle.GetId() == OwningEmitterHandleId
```

<a id="sym-387588"></a>

## UE::Niagara::FStackFunctionAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 68 · function

```
TSharedRef<FStackFunctionAdapter> UE::Niagara::FStackFunctionAdapter::Create(UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,UNiagaraScript * InOwningScript,UNiagaraNodeFunctionCall * InFunctionCallNode)
```

AST · строки 68–73

```
70 Объявляет — TSharedRef<FStackFunctionAdapter> FunctionAdapter = MakeShared<FStackFunctionAdapter>();
71 Вызывает FunctionAdapter->Initialize(InOwningSystem, InOwningEmitterHandleId, InOwningScript, InFunctionCallNode)
72 Возвращает FunctionAdapter
```

<a id="sym-387589"></a>

## UE::Niagara::FStackFunctionAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 75 · function

```
TSharedRef<FStackFunctionAdapter> UE::Niagara::FStackFunctionAdapter::Create(const UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,const UNiagaraScript * InOwningScript,const UNiagaraNodeFunctionCall * InFunctionCallNode)
```

AST · строки 75–80

```
77 Объявляет — TSharedRef<FStackFunctionAdapter> FunctionAdapter = MakeShared<FStackFunctionAdapter>();
78 Вызывает FunctionAdapter->Initialize(InOwningSystem, InOwningEmitterHandleId, InOwningScript, InFunctionCallNode)
79 Возвращает FunctionAdapter
```

<a id="sym-387590"></a>

## UE::Niagara::FStackFunctionAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 82 · function

```
TSharedRef<const FStackFunctionAdapter> UE::Niagara::FStackFunctionAdapter::CreateConst(const UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,const UNiagaraScript * InOwningScript,const UNiagaraNodeFunctionCall * InFunctionCallNode)
```

AST · строки 82–87

```
84 Объявляет — TSharedRef<FStackFunctionAdapter> FunctionAdapter = MakeShared<FStackFunctionAdapter>();
85 Вызывает FunctionAdapter->Initialize(InOwningSystem, InOwningEmitterHandleId, InOwningScript, InFunctionCallNode)
86 Возвращает FunctionAdapter
```

<a id="sym-387591"></a>

## UE::Niagara::FStackFunctionAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 89 · function

```
bool UE::Niagara::FStackFunctionAdapter::IsValidAdapter() const
```

AST · строки 89–92

```
91 Возвращает FunctionCallNodeConstWeak.Get() != nullptr
```

<a id="sym-387592"></a>

## UE::Niagara::FStackFunctionAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 94 · function

```
bool UE::Niagara::FStackFunctionAdapter::IsValidWriteAdapter() const
```

AST · строки 94–97

```
96 Возвращает FunctionCallNodeWeak.IsSet() && FunctionCallNodeWeak.GetValue().Get() != nullptr
```

<a id="sym-387593"></a>

## UE::Niagara::FStackFunctionAdapter::GetFunctionName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 99 · function

```
FString UE::Niagara::FStackFunctionAdapter::GetFunctionName() const
```

AST · строки 99–107

```
101 Объявляет — const UNiagaraNodeFunctionCall* FunctionCallNode = FunctionCallNodeConstWeak.Get();
102 Если (FunctionCallNode != nullptr)
104   Возвращает FunctionCallNode->GetFunctionName()
106 Возвращает FString()
```

<a id="sym-387594"></a>

## UE::Niagara::FStackFunctionAdapter::GetSetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 109 · function

```
void UE::Niagara::FStackFunctionAdapter::GetSetParameters(TArray<FNiagaraVariableBase> & OutParameters) const
```

AST · строки 109–119

```
111 Объявляет — const UNiagaraNodeAssignment* AssignmentNode = Cast<const UNiagaraNodeAssignment>(FunctionCallNodeConstWeak.Get());
112 Если (AssignmentNode != nullptr)
114   Перебор — for (const FNiagaraVariable& AssignmentTarget : AssignmentNode->GetAssignmentTargets())
116     Вызывает OutParameters.Add(AssignmentTarget)
```

<a id="sym-387595"></a>

## UE::Niagara::FStackFunctionAdapter::SetsParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 121 · function

```
bool UE::Niagara::FStackFunctionAdapter::SetsParameter(const FNiagaraVariableBase & InParameter) const
```

AST · строки 121–125

```
123 Объявляет — const UNiagaraNodeAssignment* AssignmentNode = Cast<const UNiagaraNodeAssignment>(FunctionCallNodeConstWeak.Get());
124 Возвращает AssignmentNode != nullptr && AssignmentNode->GetAssignmentTargets().Contains(InParameter)
```

<a id="sym-387596"></a>

## UE::Niagara::FStackFunctionAdapter::GetInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 127 · function

```
TSharedRefCollection<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::GetInputs()
```

Возвращает результат Inputs.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Inputs.Get()
```

<a id="sym-387597"></a>

## UE::Niagara::FStackFunctionAdapter::GetInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 132 · function

```
TConstSharedRefCollection<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::GetInputs() const
```

Возвращает результат Inputs.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Inputs.Get()
```

<a id="sym-387598"></a>

## UE::Niagara::FStackFunctionAdapter::FindInputByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 137 · function

```
TSharedPtr<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::FindInputByName(FName InputName)
```

AST · строки 137–141

```
139 Возвращает Inputs.Get().FindByPredicate([&InputName](const TSharedRef<FStackFunctionInputAdapter>& Input) { return Input->GetName() == InputName; })
```

<a id="sym-387599"></a>

## UE::Niagara::FStackFunctionAdapter::FindInputByName::__anonb79364fb0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 140 · function

```
UE::Niagara::FStackFunctionAdapter::FindInputByName::__anonb79364fb0202(const TSharedRef<FStackFunctionInputAdapter>& Input)
```

Лямбда AST · строки 140–140

```
139 Захват лямбды — [&InputName]
140 Возвращает Input->GetName() == InputName
```

<a id="sym-387600"></a>

## UE::Niagara::FStackFunctionAdapter::FindInputByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 143 · function

```
TSharedPtr<const FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::FindInputByName(FName InputName) const
```

AST · строки 143–147

```
145 Возвращает Inputs.Get().FindByPredicate([&InputName](const TSharedRef<const FStackFunctionInputAdapter>& Input) { return Input->GetName() == InputName; })
```

<a id="sym-387601"></a>

## UE::Niagara::FStackFunctionAdapter::FindInputByName::__anonb79364fb0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 146 · function

```
UE::Niagara::FStackFunctionAdapter::FindInputByName::__anonb79364fb0302(const TSharedRef<const FStackFunctionInputAdapter>& Input)
```

Лямбда AST · строки 146–146

```
145 Захват лямбды — [&InputName]
146 Возвращает Input->GetName() == InputName
```

<a id="sym-387602"></a>

## UE::Niagara::FStackFunctionAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 149 · function

```
void UE::Niagara::FStackFunctionAdapter::Initialize(UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,UNiagaraScript * InOwningScript,UNiagaraNodeFunctionCall * InFunctionCallNode)
```

AST · строки 149–155

```
151 Записывает в FunctionCallNodeWeak значение InFunctionCallNode
152 Записывает в FunctionCallNodeConstWeak значение InFunctionCallNode
153 Записывает в Type значение InFunctionCallNode->IsA<UNiagaraNodeAssignment>() ? EFunctionType::SetParametersModule : EFunctionType::ScriptModule
154 Вызывает Inputs.Initialize(InOwningSystem, InOwningScript, InFunctionCallNode, MakeShared<FStackFunctionInputAdapterFactory>(InOwningEmitterHandleId))
```

<a id="sym-387603"></a>

## UE::Niagara::FStackFunctionAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionAdapter.cpp, строка 157 · function

```
void UE::Niagara::FStackFunctionAdapter::Initialize(const UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,const UNiagaraScript * InOwningScript,const UNiagaraNodeFunctionCall * InFunctionCallNode)
```

AST · строки 157–162

```
159 Записывает в FunctionCallNodeConstWeak значение InFunctionCallNode
160 Записывает в Type значение InFunctionCallNode->IsA<UNiagaraNodeAssignment>() ? EFunctionType::SetParametersModule : EFunctionType::ScriptModule
161 Вызывает Inputs.Initialize(InOwningSystem, InOwningScript, InFunctionCallNode, MakeShared<FStackFunctionInputAdapterFactory>(InOwningEmitterHandleId))
```

<a id="sym-387604"></a>

## UE::Niagara::FStackFunctionInputAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 10 · function

```
TSharedRef<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionInputAdapter::Create(UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

AST · строки 10–15

```
12 Объявляет — TSharedRef<FStackFunctionInputAdapter> FunctionInputAdapter = MakeShared<FStackFunctionInputAdapter>();
13 Вызывает FunctionInputAdapter->Initialize(InFunctionCallNode, InInputParameter)
14 Возвращает FunctionInputAdapter
```

<a id="sym-387605"></a>

## UE::Niagara::FStackFunctionInputAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 17 · function

```
TSharedRef<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionInputAdapter::Create(const UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

AST · строки 17–22

```
19 Объявляет — TSharedRef<FStackFunctionInputAdapter> FunctionInputAdapter = MakeShared<FStackFunctionInputAdapter>();
20 Вызывает FunctionInputAdapter->Initialize(InFunctionCallNode, InInputParameter)
21 Возвращает FunctionInputAdapter
```

<a id="sym-387606"></a>

## UE::Niagara::FStackFunctionInputAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 24 · function

```
TSharedRef<const FStackFunctionInputAdapter> UE::Niagara::FStackFunctionInputAdapter::CreateConst(const UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

AST · строки 24–29

```
26 Объявляет — TSharedRef<FStackFunctionInputAdapter> FunctionInputAdapter = MakeShared<FStackFunctionInputAdapter>();
27 Вызывает FunctionInputAdapter->Initialize(InFunctionCallNode, InInputParameter)
28 Возвращает FunctionInputAdapter
```

<a id="sym-387607"></a>

## UE::Niagara::FStackFunctionInputAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 31 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::IsValidAdapter() const
```

AST · строки 31–34

```
33 Возвращает FunctionCallNodeConstWeak.Get() != nullptr && InputParameter.IsValid()
```

<a id="sym-387608"></a>

## UE::Niagara::FStackFunctionInputAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 36 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::IsValidWriteAdapter() const
```

AST · строки 36–39

```
38 Возвращает FunctionCallNodeWeak.IsSet() && FunctionCallNodeWeak.GetValue().Get() != nullptr && InputParameter.IsValid()
```

<a id="sym-387609"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 41 · function

```
FName UE::Niagara::FStackFunctionInputAdapter::GetName() const
```

AST · строки 41–44

```
43 Возвращает InputName
```

<a id="sym-387610"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 46 · function

```
const FNiagaraTypeDefinition & UE::Niagara::FStackFunctionInputAdapter::GetType() const
```

Возвращает результат InputParameter.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–49

```
48 Возвращает InputParameter.GetType()
```

<a id="sym-387611"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 51 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(bool & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-387612"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 56 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(int32 & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-387613"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 61 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(float & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–64

```
63 Возвращает false
```

<a id="sym-387614"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 66 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(FVector2f & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–69

```
68 Возвращает false
```

<a id="sym-387615"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 71 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(FVector3f & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-387616"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 76 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(FVector4f & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–79

```
78 Возвращает false
```

<a id="sym-387617"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 81 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValueData(TNotNull<UStruct * > ValueType,const uint8 * & OutData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-387618"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetLinkedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 86 · function

```
FNiagaraVariableBase UE::Niagara::FStackFunctionInputAdapter::GetLinkedValue() const
```

Возвращает результат FNiagaraVariableBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FNiagaraVariableBase()
```

<a id="sym-387619"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetDataValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 91 · function

```
UNiagaraDataInterface * UE::Niagara::FStackFunctionInputAdapter::GetDataValue() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 91–94

```
93 Возвращает nullptr
```

<a id="sym-387620"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetObjectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 96 · function

```
UObject * UE::Niagara::FStackFunctionInputAdapter::GetObjectValue() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 96–99

```
98 Возвращает nullptr
```

<a id="sym-387621"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetDynamicValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 101 · function

```
TSharedPtr<FStackFunctionAdapter> UE::Niagara::FStackFunctionInputAdapter::GetDynamicValue() const
```

AST · строки 101–104

```
103 Возвращает TSharedPtr<FStackFunctionAdapter>()
```

<a id="sym-387622"></a>

## UE::Niagara::FStackFunctionInputAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 106 · function

```
void UE::Niagara::FStackFunctionInputAdapter::Initialize(UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

AST · строки 106–112

```
108 Записывает в InputParameter значение InInputParameter
109 Записывает в InputName значение FNiagaraParameterHandle(InputParameter.GetName()).GetName()
110 Записывает в FunctionCallNodeWeak значение InFunctionCallNode
111 Записывает в FunctionCallNodeConstWeak значение InFunctionCallNode
```

<a id="sym-387623"></a>

## UE::Niagara::FStackFunctionInputAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackFunctionInputAdapter.cpp, строка 114 · function

```
void UE::Niagara::FStackFunctionInputAdapter::Initialize(const UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

AST · строки 114–119

```
116 Записывает в InputParameter значение InInputParameter
117 Записывает в InputName значение FNiagaraParameterHandle(InputParameter.GetName()).GetName()
118 Записывает в FunctionCallNodeConstWeak значение InFunctionCallNode
```

<a id="sym-387624"></a>

## UE::Niagara::FStackModuleAdapterFactory::FStackModuleAdapterFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 19 · function

```
UE::Niagara::FStackModuleAdapterFactory::FStackModuleAdapterFactory(FGuid InOwningEmitterHandleId)
```

AST · строки 19–22

```
20 Инициализирует — : OwningEmitterHandleId(InOwningEmitterHandleId)
21 Пустое тело функции.
```

<a id="sym-387625"></a>

## UE::Niagara::FStackModuleAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 24 · function

```
void UE::Niagara::FStackModuleAdapterFactory::CreateAdapters(UNiagaraSystem * OwningSystem,UNiagaraScript * OwningScript,TArray<TSharedRef<FStackFunctionAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами OwningSystem, OwningScript, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CreateAdaptersInternal(OwningSystem, OwningScript, OutAdapters)
```

<a id="sym-387626"></a>

## UE::Niagara::FStackModuleAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 29 · function

```
void UE::Niagara::FStackModuleAdapterFactory::CreateAdapters(const UNiagaraSystem * OwningSystem,const UNiagaraScript * OwningScript,TArray<TSharedRef<FStackFunctionAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами OwningSystem, OwningScript, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает CreateAdaptersInternal(OwningSystem, OwningScript, OutAdapters)
```

<a id="sym-387627"></a>

## UE::Niagara::FStackModuleAdapterFactory::CreateAdaptersInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 36 · function

```
void UE::Niagara::FStackModuleAdapterFactory::CreateAdaptersInternal(TSystem * OwningSystem,TScript OwningScript,TArray<TSharedRef<FStackFunctionAdapter>> & OutAdapters) const
```

AST · строки 36–53

```
38 Объявляет — const UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(OwningScript->GetLatestSource());
39 Объявляет — UNiagaraNodeOutput* OutputNode = ScriptSource->NodeGraph->FindEquivalentOutputNode(OwningScript->GetUsage(), OwningScript->GetUsageId());
40 Если (OutputNode != nullptr)
42   Объявляет — TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> StackGroups;
43   Вызывает FNiagaraStackGraphUtilities::GetStackNodeGroups(*OutputNode, StackGroups)
44   Перебор — for (const FNiagaraStackGraphUtilities::FStackNodeGroup& StackGroup : StackGroups)
46     Объявляет — UNiagaraNodeFunctionCall* ModuleNode = Cast<UNiagaraNodeFunctionCall>(StackGroup.EndNode);
47     Если (ModuleNode != nullptr)
49       Вызывает OutAdapters.Add(FStackFunctionAdapter::Create(OwningSystem, OwningEmitterHandleId, OwningScript, ModuleNode))
```

<a id="sym-387628"></a>

## UE::Niagara::FStackScriptAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 59 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FStackScriptAdapter::Create(UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,UNiagaraScript * InScript)
```

AST · строки 59–64

```
61 Объявляет — TSharedRef<FStackScriptAdapter> ScriptAdapter = MakeShared<FStackScriptAdapter>();
62 Вызывает ScriptAdapter->Initialize(InOwningSystem, InOwningEmitterHandleId, InScript)
63 Возвращает ScriptAdapter
```

<a id="sym-387629"></a>

## UE::Niagara::FStackScriptAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 66 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FStackScriptAdapter::Create(const UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,const UNiagaraScript * InScript)
```

AST · строки 66–71

```
68 Объявляет — TSharedRef<FStackScriptAdapter> ScriptAdapter = MakeShared<FStackScriptAdapter>();
69 Вызывает ScriptAdapter->Initialize(InOwningSystem, InOwningEmitterHandleId, InScript)
70 Возвращает ScriptAdapter
```

<a id="sym-387630"></a>

## UE::Niagara::FStackScriptAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 73 · function

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FStackScriptAdapter::CreateConst(const UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,const UNiagaraScript * InScript)
```

AST · строки 73–78

```
75 Объявляет — TSharedRef<FStackScriptAdapter> ScriptAdapter = MakeShared<FStackScriptAdapter>();
76 Вызывает ScriptAdapter->Initialize(InOwningSystem, InOwningEmitterHandleId, InScript)
77 Возвращает ScriptAdapter
```

<a id="sym-387631"></a>

## UE::Niagara::FStackScriptAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 80 · function

```
bool UE::Niagara::FStackScriptAdapter::IsValidAdapter() const
```

AST · строки 80–83

```
82 Возвращает ScriptConstWeak.Get() != nullptr
```

<a id="sym-387632"></a>

## UE::Niagara::FStackScriptAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 85 · function

```
bool UE::Niagara::FStackScriptAdapter::IsValidWriteAdapter() const
```

AST · строки 85–88

```
87 Возвращает ScriptWeak.IsSet() && ScriptWeak.GetValue().Get() != nullptr
```

<a id="sym-387633"></a>

## UE::Niagara::FStackScriptAdapter::GetUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 90 · function

```
ENiagaraScriptUsage UE::Niagara::FStackScriptAdapter::GetUsage() const
```

AST · строки 90–94

```
92 Объявляет — const UNiagaraScript* ConstScript = ScriptConstWeak.Get();
93 Возвращает ConstScript != nullptr ? ConstScript->GetUsage() : ENiagaraScriptUsage::Function
```

<a id="sym-387634"></a>

## UE::Niagara::FStackScriptAdapter::GetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 96 · function

```
FGuid UE::Niagara::FStackScriptAdapter::GetUsageId() const
```

AST · строки 96–100

```
98 Объявляет — const UNiagaraScript* ConstScript = ScriptConstWeak.Get();
99 Возвращает ConstScript != nullptr ? ConstScript->GetUsageId() : FGuid()
```

<a id="sym-387635"></a>

## UE::Niagara::FStackScriptAdapter::GetModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 102 · function

```
TSharedRefCollection<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::GetModules()
```

Возвращает результат Modules.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Modules.Get()
```

<a id="sym-387636"></a>

## UE::Niagara::FStackScriptAdapter::GetModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 107 · function

```
TConstSharedRefCollection<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::GetModules() const
```

Возвращает результат Modules.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Modules.Get()
```

<a id="sym-387637"></a>

## UE::Niagara::FStackScriptAdapter::FindModuleByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 112 · function

```
TSharedPtr<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindModuleByName(const FName & InName)
```

AST · строки 112–117

```
114 Объявляет — FString NameString = InName.ToString();
115 Возвращает Modules.Get().FindByPredicate([&NameString](const TSharedRef<FStackFunctionAdapter>& ModuleAdapter) { return ModuleAdapter->GetFunctionName() == NameString; })
```

<a id="sym-387638"></a>

## UE::Niagara::FStackScriptAdapter::FindModuleByName::__anon7a25e18a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 116 · function

```
UE::Niagara::FStackScriptAdapter::FindModuleByName::__anon7a25e18a0102(const TSharedRef<FStackFunctionAdapter>& ModuleAdapter)
```

Лямбда AST · строки 116–116

```
115 Захват лямбды — [&NameString]
116 Возвращает ModuleAdapter->GetFunctionName() == NameString
```

<a id="sym-387639"></a>

## UE::Niagara::FStackScriptAdapter::FindModuleByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 119 · function

```
TSharedPtr<const FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindModuleByName(const FName & InName) const
```

AST · строки 119–124

```
121 Объявляет — FString NameString = InName.ToString();
122 Возвращает Modules.Get().FindByPredicate([&NameString](TSharedRef<const FStackFunctionAdapter> ModuleAdapter) { return ModuleAdapter->GetFunctionName() == NameString; })
```

<a id="sym-387640"></a>

## UE::Niagara::FStackScriptAdapter::FindModuleByName::__anon7a25e18a0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 123 · function

```
UE::Niagara::FStackScriptAdapter::FindModuleByName::__anon7a25e18a0202(TSharedRef<const FStackFunctionAdapter> ModuleAdapter)
```

Лямбда AST · строки 123–123

```
122 Захват лямбды — [&NameString]
123 Возвращает ModuleAdapter->GetFunctionName() == NameString
```

<a id="sym-387641"></a>

## UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 126 · function

```
void UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter(const FNiagaraVariableBase & InParameter,TArray<TSharedRef<FStackFunctionAdapter>> & OutSetParametersModules)
```

AST · строки 126–130

```
128 Вызывает Modules.Get().FindAllByPredicate(OutSetParametersModules, [&InParameter](const TSharedRef<FStackFunctionAdapter>& ModuleAdapter) { return ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter); })
```

<a id="sym-387642"></a>

## UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter::__anon7a25e18a0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 129 · function

```
UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter::__anon7a25e18a0302(const TSharedRef<FStackFunctionAdapter>& ModuleAdapter)
```

Лямбда AST · строки 129–129

```
128 Захват лямбды — [&InParameter]
129 Возвращает ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter)
```

<a id="sym-387643"></a>

## UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 132 · function

```
void UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter(const FNiagaraVariableBase & InParameter,TArray<TSharedRef<const FStackFunctionAdapter>> & OutSetParametersModules) const
```

AST · строки 132–136

```
134 Вызывает Modules.Get().FindAllByPredicate(OutSetParametersModules, [&InParameter](const TSharedRef<const FStackFunctionAdapter>& ModuleAdapter) { return ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter); })
```

<a id="sym-387644"></a>

## UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter::__anon7a25e18a0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 135 · function

```
UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter::__anon7a25e18a0402(const TSharedRef<const FStackFunctionAdapter>& ModuleAdapter)
```

Лямбда AST · строки 135–135

```
134 Захват лямбды — [&InParameter]
135 Возвращает ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter)
```

<a id="sym-387645"></a>

## UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 138 · function

```
TSharedPtr<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter(const FNiagaraVariableBase & InParameter)
```

AST · строки 138–142

```
140 Возвращает Modules.Get().FindByPredicate([&InParameter](const TSharedRef<FStackFunctionAdapter>& ModuleAdapter) { return ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter); })
```

<a id="sym-387646"></a>

## UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter::__anon7a25e18a0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 141 · function

```
UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter::__anon7a25e18a0502(const TSharedRef<FStackFunctionAdapter>& ModuleAdapter)
```

Лямбда AST · строки 141–141

```
140 Захват лямбды — [&InParameter]
141 Возвращает ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter)
```

<a id="sym-387647"></a>

## UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 144 · function

```
TSharedPtr<const FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter(const FNiagaraVariableBase & InParameter) const
```

AST · строки 144–148

```
146 Возвращает Modules.Get().FindByPredicate([&InParameter](const TSharedRef<const FStackFunctionAdapter>& ModuleAdapter) { return ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter); })
```

<a id="sym-387648"></a>

## UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter::__anon7a25e18a0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 147 · function

```
UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter::__anon7a25e18a0602(const TSharedRef<const FStackFunctionAdapter>& ModuleAdapter)
```

Лямбда AST · строки 147–147

```
146 Захват лямбды — [&InParameter]
147 Возвращает ModuleAdapter->GetType() == FStackFunctionAdapter::EFunctionType::SetParametersModule && ModuleAdapter->SetsParameter(InParameter)
```

<a id="sym-387649"></a>

## UE::Niagara::FStackScriptAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 150 · function

```
void UE::Niagara::FStackScriptAdapter::Initialize(UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,UNiagaraScript * InScript)
```

AST · строки 150–155

```
152 Записывает в ScriptWeak значение InScript
153 Записывает в ScriptConstWeak значение InScript
154 Вызывает Modules.Initialize(InOwningSystem, InScript, MakeShared<FStackModuleAdapterFactory>(InOwningEmitterHandleId))
```

<a id="sym-387650"></a>

## UE::Niagara::FStackScriptAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapter.cpp, строка 157 · function

```
void UE::Niagara::FStackScriptAdapter::Initialize(const UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,const UNiagaraScript * InScript)
```

AST · строки 157–161

```
159 Записывает в ScriptConstWeak значение InScript
160 Вызывает Modules.Initialize(InOwningSystem, InScript, MakeShared<FStackModuleAdapterFactory>(InOwningEmitterHandleId))
```

<a id="sym-387651"></a>

## UE::Niagara::FStackScriptAdapterCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapterCollection.cpp, строка 7 · function

```
void UE::Niagara::FStackScriptAdapterCollection::Initialize(TSharedRef<IStackScriptAdapterOwner> InScriptOwner)
```

Выполняет присваивание ScriptOwnerWeak из InScriptOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в ScriptOwnerWeak значение InScriptOwner
```

<a id="sym-387652"></a>

## UE::Niagara::FStackScriptAdapterCollection::Num

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapterCollection.cpp, строка 12 · function

```
int32 UE::Niagara::FStackScriptAdapterCollection::Num() const
```

AST · строки 12–16

```
14 Объявляет — TSharedPtr<IStackScriptAdapterOwner> ScriptOwner = ScriptOwnerWeak.Pin();
15 Возвращает ScriptOwnerWeak.IsValid() ? ScriptOwner->GetNumScripts() : 0
```

<a id="sym-387653"></a>

## UE::Niagara::FStackScriptAdapterCollection::operator []

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/StackScriptAdapterCollection.cpp, строка 18 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FStackScriptAdapterCollection::operator [](int32 Index) const
```

AST · строки 18–23

```
20 Объявляет — TSharedPtr<IStackScriptAdapterOwner> ScriptOwner = ScriptOwnerWeak.Pin();
21 Вызывает checkf(ScriptOwner.IsValid(), TEXT("Script owner is invalid"))
22 Возвращает ScriptOwner->GetScriptAt(Index)
```

<a id="sym-387654"></a>

## UE::Niagara::FUserParameterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 12 · function

```
TSharedRef<FUserParameterAdapter> UE::Niagara::FUserParameterAdapter::Create(UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

AST · строки 12–17

```
14 Объявляет — TSharedRef<FUserParameterAdapter> UserParameterAdapter = MakeShared<FUserParameterAdapter>();
15 Вызывает UserParameterAdapter->Initialize(InSystem, InUserParameterWithOffset)
16 Возвращает UserParameterAdapter
```

<a id="sym-387655"></a>

## UE::Niagara::FUserParameterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 19 · function

```
TSharedRef<FUserParameterAdapter> UE::Niagara::FUserParameterAdapter::Create(const UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

AST · строки 19–24

```
21 Объявляет — TSharedRef<FUserParameterAdapter> UserParameterAdapter = MakeShared<FUserParameterAdapter>();
22 Вызывает UserParameterAdapter->Initialize(InSystem, InUserParameterWithOffset)
23 Возвращает UserParameterAdapter
```

<a id="sym-387656"></a>

## UE::Niagara::FUserParameterAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 26 · function

```
TSharedRef<const FUserParameterAdapter> UE::Niagara::FUserParameterAdapter::CreateConst(const UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

AST · строки 26–31

```
28 Объявляет — TSharedRef<FUserParameterAdapter> UserParameterAdapter = MakeShared<FUserParameterAdapter>();
29 Вызывает UserParameterAdapter->Initialize(InSystem, InUserParameterWithOffset)
30 Возвращает UserParameterAdapter
```

<a id="sym-387657"></a>

## UE::Niagara::FUserParameterAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 33 · function

```
bool UE::Niagara::FUserParameterAdapter::IsValidAdapter() const
```

AST · строки 33–36

```
35 Возвращает SystemConstWeak.Get() != nullptr
```

<a id="sym-387658"></a>

## UE::Niagara::FUserParameterAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 38 · function

```
bool UE::Niagara::FUserParameterAdapter::IsValidWriteAdapter() const
```

AST · строки 38–41

```
40 Возвращает SystemWeak.IsSet() && SystemWeak.GetValue().Get() != nullptr
```

<a id="sym-387659"></a>

## UE::Niagara::FUserParameterAdapter::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 43 · function

```
FName UE::Niagara::FUserParameterAdapter::GetName() const
```

AST · строки 43–52

```
45 Если (NameCache == NAME_None)
47   Объявляет — const int32 UserPrefixLength = FNiagaraConstants::UserNamespace.GetStringLength() + 1;
48   Объявляет — FString FullNameString = UserParameterWithOffset.GetName().ToString();
49   Записывает в NameCache значение FName(FullNameString.RightChop(UserPrefixLength))
51 Возвращает NameCache
```

<a id="sym-387660"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 54 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(bool & OutValue) const
```

AST · строки 54–66

```
56 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
57 Если (SystemConst != nullptr)
59   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetBoolDef())
61     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FNiagaraBool>(UserParameterWithOffset.Offset).GetValue()
62     Возвращает true
65 Возвращает false
```

<a id="sym-387661"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 68 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(int32 & OutValue) const
```

AST · строки 68–80

```
70 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
71 Если (SystemConst != nullptr)
73   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetIntDef())
75     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FNiagaraInt32>(UserParameterWithOffset.Offset).Value
76     Возвращает true
79 Возвращает false
```

<a id="sym-387662"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 82 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(float & OutValue) const
```

AST · строки 82–94

```
84 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
85 Если (SystemConst != nullptr)
87   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetFloatDef())
89     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FNiagaraFloat>(UserParameterWithOffset.Offset).Value
90     Возвращает true
93 Возвращает false
```

<a id="sym-387663"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 96 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector2f & OutValue) const
```

AST · строки 96–108

```
98 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
99 Если (SystemConst != nullptr)
101   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetVec2Def())
103     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FVector2f>(UserParameterWithOffset.Offset)
104     Возвращает true
107 Возвращает false
```

<a id="sym-387664"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 110 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector3f & OutValue) const
```

AST · строки 110–122

```
112 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
113 Если (SystemConst != nullptr)
115   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetVec3Def())
117     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FVector3f>(UserParameterWithOffset.Offset)
118     Возвращает true
121 Возвращает false
```

<a id="sym-387665"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 124 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector4f & OutValue) const
```

AST · строки 124–136

```
126 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
127 Если (SystemConst != nullptr)
129   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetVec4Def())
131     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FVector4f>(UserParameterWithOffset.Offset)
132     Возвращает true
135 Возвращает false
```

<a id="sym-387666"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 138 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector & OutValue) const
```

AST · строки 138–154

```
140 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
141 Если (SystemConst != nullptr)
143   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetPositionDef())
145     Объявляет — const FVector* Position = SystemConst->GetExposedParameters().GetPositionParameterValue(UserParameterWithOffset.GetName());
146     Если (Position != nullptr)
148       Записывает в OutValue значение *Position
149       Возвращает true
153 Возвращает false
```

<a id="sym-387667"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 156 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FLinearColor & OutValue) const
```

AST · строки 156–168

```
158 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
159 Если (SystemConst != nullptr)
161   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetColorDef())
163     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FLinearColor>(UserParameterWithOffset.Offset)
164     Возвращает true
167 Возвращает false
```

<a id="sym-387668"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 170 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FQuat4f & OutValue) const
```

AST · строки 170–182

```
172 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
173 Если (SystemConst != nullptr)
175   Если (UserParameterWithOffset.GetType() == FNiagaraTypeDefinition::GetQuatDef())
177     Записывает в OutValue значение SystemConst->GetExposedParameters().GetParameterValueFromOffset<FQuat4f>(UserParameterWithOffset.Offset)
178     Возвращает true
181 Возвращает false
```

<a id="sym-387669"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 184 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValueData(TNotNull<UStruct * > ValueType,const uint8 * & OutData) const
```

AST · строки 184–200

```
186 Объявляет — const UNiagaraSystem* SystemConst = SystemConstWeak.Get();
187 Если (SystemConst != nullptr)
189   Если (UserParameterWithOffset.GetType().GetStruct() == ValueType)
191     Объявляет — const uint8* Data = SystemConst->GetExposedParameters().GetParameterData(UserParameterWithOffset.Offset, ValueType->GetStructureSize());
192     Если (Data != nullptr)
194       Записывает в OutData значение Data
195       Возвращает true
199 Возвращает false
```

<a id="sym-387670"></a>

## UE::Niagara::FUserParameterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 202 · function

```
void UE::Niagara::FUserParameterAdapter::Initialize(UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

AST · строки 202–207

```
204 Записывает в SystemWeak значение InSystem
205 Записывает в SystemConstWeak значение InSystem
206 Записывает в UserParameterWithOffset значение InUserParameterWithOffset
```

<a id="sym-387671"></a>

## UE::Niagara::FUserParameterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 209 · function

```
void UE::Niagara::FUserParameterAdapter::Initialize(const UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

AST · строки 209–213

```
211 Записывает в SystemConstWeak значение InSystem
212 Записывает в UserParameterWithOffset значение InUserParameterWithOffset
```

<a id="sym-387672"></a>

## UE::Niagara::FUserParameterAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 218 · function

```
void UE::Niagara::FUserParameterAdapterFactory::CreateAdapters(UNiagaraSystem * SourceObject,TArray<TSharedRef<FUserParameterAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами SourceObject, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает CreateAdaptersInternal(SourceObject, OutAdapters)
```

<a id="sym-387673"></a>

## UE::Niagara::FUserParameterAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 223 · function

```
void UE::Niagara::FUserParameterAdapterFactory::CreateAdapters(const UNiagaraSystem * SourceObject,TArray<TSharedRef<FUserParameterAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами SourceObject, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает CreateAdaptersInternal(SourceObject, OutAdapters)
```

<a id="sym-387674"></a>

## UE::Niagara::FUserParameterAdapterFactory::CreateAdaptersInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 230 · function

```
void UE::Niagara::FUserParameterAdapterFactory::CreateAdaptersInternal(TSystem * SourceObject,TArray<TSharedRef<FUserParameterAdapter>> & OutAdapters)
```

AST · строки 230–239

```
232 Если (SourceObject != nullptr && SourceObject->GetExposedParameters().Num() > 0)
234   Перебор — for (const FNiagaraVariableWithOffset& UserParameter : SourceObject->GetExposedParameters().ReadParameterVariables())
236     Вызывает OutAdapters.Add(FUserParameterAdapter::Create(SourceObject, UserParameter))
```

<a id="sym-387675"></a>

## UE::Niagara::FEmitterAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 245 · function

```
void UE::Niagara::FEmitterAdapterFactory::CreateAdapters(UNiagaraSystem * InOwningSystem,TArray<TSharedRef<FEmitterAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами InOwningSystem, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает CreateAdaptersInternal(InOwningSystem, OutAdapters)
```

<a id="sym-387676"></a>

## UE::Niagara::FEmitterAdapterFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 250 · function

```
void UE::Niagara::FEmitterAdapterFactory::CreateAdapters(const UNiagaraSystem * InOwningSystem,TArray<TSharedRef<FEmitterAdapter>> & OutAdapters) const
```

Передаёт управление CreateAdaptersInternal с аргументами InOwningSystem, OutAdapters. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает CreateAdaptersInternal(InOwningSystem, OutAdapters)
```

<a id="sym-387677"></a>

## UE::Niagara::FEmitterAdapterFactory::CreateAdaptersInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 257 · function

```
void UE::Niagara::FEmitterAdapterFactory::CreateAdaptersInternal(TSystem * InOwningSystem,TArray<TSharedRef<FEmitterAdapter>> & OutAdapters)
```

AST · строки 257–267

```
259 Если (InOwningSystem == nullptr)
261   Завершает вызов без значения
263 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : InOwningSystem->GetEmitterHandles())
265   Вызывает OutAdapters.Add(FEmitterAdapter::Create(InOwningSystem, EmitterHandle))
```

<a id="sym-387678"></a>

## UE::Niagara::FSystemScriptAdapterFactory::FSystemScriptAdapterFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 273 · function

```
UE::Niagara::FSystemScriptAdapterFactory::FSystemScriptAdapterFactory(ENiagaraScriptUsage InUsage)
```

AST · строки 273–276

```
274 Инициализирует — : Usage(InUsage)
275 Пустое тело функции.
```

<a id="sym-387679"></a>

## UE::Niagara::FSystemScriptAdapterFactory::CreateAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 278 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemScriptAdapterFactory::CreateAdapter(UNiagaraSystem * InSourceObject) const
```

Возвращает результат CreateAdapterInternal с аргументами InSourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает CreateAdapterInternal(InSourceObject)
```

<a id="sym-387680"></a>

## UE::Niagara::FSystemScriptAdapterFactory::CreateAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 283 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemScriptAdapterFactory::CreateAdapter(const UNiagaraSystem * InSourceObject) const
```

Возвращает результат CreateAdapterInternal с аргументами InSourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает CreateAdapterInternal(InSourceObject)
```

<a id="sym-387681"></a>

## UE::Niagara::FSystemScriptAdapterFactory::CreateAdapterInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 290 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemScriptAdapterFactory::CreateAdapterInternal(TSystem InSystem) const
```

AST · строки 290–304

```
292 Если (InSystem != nullptr)
294   Если (Usage == ENiagaraScriptUsage::SystemSpawnScript)
296     Возвращает FStackScriptAdapter::Create(InSystem, FGuid(), InSystem->GetSystemSpawnScript())
298   Иначе
298     Если (Usage == ENiagaraScriptUsage::SystemUpdateScript)
300       Возвращает FStackScriptAdapter::Create(InSystem, FGuid(), InSystem->GetSystemUpdateScript())
303 Возвращает MakeShared<FStackScriptAdapter>()
```

<a id="sym-387682"></a>

## UE::Niagara::FSystemAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 310 · function

```
TSharedRef<FSystemAdapter> UE::Niagara::FSystemAdapter::Create(UNiagaraSystem * InSystem)
```

AST · строки 310–315

```
312 Объявляет — TSharedRef<FSystemAdapter> SystemAdapter = MakeShared<FSystemAdapter>();
313 Вызывает SystemAdapter->Initialize(InSystem)
314 Возвращает SystemAdapter
```

<a id="sym-387683"></a>

## UE::Niagara::FSystemAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 317 · function

```
TSharedRef<const FSystemAdapter> UE::Niagara::FSystemAdapter::CreateConst(const UNiagaraSystem * InSystem)
```

AST · строки 317–322

```
319 Объявляет — TSharedRef<FSystemAdapter> SystemAdapter = MakeShared<FSystemAdapter>();
320 Вызывает SystemAdapter->Initialize(InSystem)
321 Возвращает SystemAdapter
```

<a id="sym-387684"></a>

## UE::Niagara::FSystemAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 324 · function

```
bool UE::Niagara::FSystemAdapter::IsValidAdapter() const
```

AST · строки 324–327

```
326 Возвращает SystemConstWeak.Get() != nullptr
```

<a id="sym-387685"></a>

## UE::Niagara::FSystemAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 329 · function

```
bool UE::Niagara::FSystemAdapter::IsValidWriteAdapter() const
```

AST · строки 329–332

```
331 Возвращает SystemWeak.IsSet() && SystemWeak->Get() != nullptr
```

<a id="sym-387686"></a>

## UE::Niagara::FSystemAdapter::GetUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 334 · function

```
TSharedRefCollection<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameters()
```

Возвращает результат UserParameters.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает UserParameters.Get()
```

<a id="sym-387687"></a>

## UE::Niagara::FSystemAdapter::GetUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 339 · function

```
TConstSharedRefCollection<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameters() const
```

Возвращает результат UserParameters.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает UserParameters.Get()
```

<a id="sym-387688"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 344 · function

```
TSharedPtr<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByName(const FName & InName)
```

AST · строки 344–348

```
346 Возвращает UserParameters.Get().FindByPredicate([&InName](const TSharedRef<FUserParameterAdapter>& UserParameterAdapter) { return UserParameterAdapter->GetName() == InName; })
```

<a id="sym-387689"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByName::__anonc90de5e40102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 347 · function

```
UE::Niagara::FSystemAdapter::GetUserParameterByName::__anonc90de5e40102(const TSharedRef<FUserParameterAdapter>& UserParameterAdapter)
```

Лямбда AST · строки 347–347

```
346 Захват лямбды — [&InName]
347 Возвращает UserParameterAdapter->GetName() == InName
```

<a id="sym-387690"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 350 · function

```
TSharedPtr<const FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByName(const FName & InName) const
```

AST · строки 350–354

```
352 Возвращает UserParameters.Get().FindByPredicate([&InName](const TSharedRef<const FUserParameterAdapter>& UserParameterAdapter) { return UserParameterAdapter->GetName() == InName; })
```

<a id="sym-387691"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByName::__anonc90de5e40202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 353 · function

```
UE::Niagara::FSystemAdapter::GetUserParameterByName::__anonc90de5e40202(const TSharedRef<const FUserParameterAdapter>& UserParameterAdapter)
```

Лямбда AST · строки 353–353

```
352 Захват лямбды — [&InName]
353 Возвращает UserParameterAdapter->GetName() == InName
```

<a id="sym-387692"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 356 · function

```
TSharedPtr<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName(const FName & InNamespacedName)
```

AST · строки 356–360

```
358 Возвращает UserParameters.Get().FindByPredicate([&InNamespacedName](const TSharedRef<FUserParameterAdapter>& UserParameterAdapter) { return UserParameterAdapter->GetNamespacedName() == InNamespacedName; })
```

<a id="sym-387693"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName::__anonc90de5e40302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 359 · function

```
UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName::__anonc90de5e40302(const TSharedRef<FUserParameterAdapter>& UserParameterAdapter)
```

Лямбда AST · строки 359–359

```
358 Захват лямбды — [&InNamespacedName]
359 Возвращает UserParameterAdapter->GetNamespacedName() == InNamespacedName
```

<a id="sym-387694"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 362 · function

```
TSharedPtr<const FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName(const FName & InNamespacedName) const
```

AST · строки 362–366

```
364 Возвращает UserParameters.Get().FindByPredicate([&InNamespacedName](const TSharedRef<const FUserParameterAdapter>& UserParameterAdapter) { return UserParameterAdapter->GetNamespacedName() == InNamespacedName; })
```

<a id="sym-387695"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName::__anonc90de5e40402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 365 · function

```
UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName::__anonc90de5e40402(const TSharedRef<const FUserParameterAdapter>& UserParameterAdapter)
```

Лямбда AST · строки 365–365

```
364 Захват лямбды — [&InNamespacedName]
365 Возвращает UserParameterAdapter->GetNamespacedName() == InNamespacedName
```

<a id="sym-387696"></a>

## UE::Niagara::FSystemAdapter::GetEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 368 · function

```
TSharedRefCollection<FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitters()
```

Возвращает результат Emitters.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает Emitters.Get()
```

<a id="sym-387697"></a>

## UE::Niagara::FSystemAdapter::GetEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 373 · function

```
TConstSharedRefCollection<FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitters() const
```

Возвращает результат Emitters.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает Emitters.Get()
```

<a id="sym-387698"></a>

## UE::Niagara::FSystemAdapter::GetEmitterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 378 · function

```
TSharedPtr<FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitterByName(FName InEmitterName)
```

AST · строки 378–382

```
380 Возвращает Emitters.Get().FindByPredicate([&InEmitterName](const TSharedRef<FEmitterAdapter>& EmitterAdapter) { return EmitterAdapter->GetName() == InEmitterName; })
```

<a id="sym-387699"></a>

## UE::Niagara::FSystemAdapter::GetEmitterByName::__anonc90de5e40502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 381 · function

```
UE::Niagara::FSystemAdapter::GetEmitterByName::__anonc90de5e40502(const TSharedRef<FEmitterAdapter>& EmitterAdapter)
```

Лямбда AST · строки 381–381

```
380 Захват лямбды — [&InEmitterName]
381 Возвращает EmitterAdapter->GetName() == InEmitterName
```

<a id="sym-387700"></a>

## UE::Niagara::FSystemAdapter::GetEmitterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 384 · function

```
TSharedPtr<const FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitterByName(FName InEmitterName) const
```

AST · строки 384–388

```
386 Возвращает Emitters.Get().FindByPredicate([&InEmitterName](const TSharedRef<const FEmitterAdapter>& EmitterAdapter) { return EmitterAdapter->GetName() == InEmitterName; })
```

<a id="sym-387701"></a>

## UE::Niagara::FSystemAdapter::GetEmitterByName::__anonc90de5e40602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 387 · function

```
UE::Niagara::FSystemAdapter::GetEmitterByName::__anonc90de5e40602(const TSharedRef<const FEmitterAdapter>& EmitterAdapter)
```

Лямбда AST · строки 387–387

```
386 Захват лямбды — [&InEmitterName]
387 Возвращает EmitterAdapter->GetName() == InEmitterName
```

<a id="sym-387702"></a>

## UE::Niagara::FSystemAdapter::GetSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 390 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetSpawnScript()
```

Возвращает результат SpawnScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает SpawnScript.Get()
```

<a id="sym-387703"></a>

## UE::Niagara::FSystemAdapter::GetSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 395 · function

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetSpawnScript() const
```

Возвращает результат SpawnScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает SpawnScript.Get()
```

<a id="sym-387704"></a>

## UE::Niagara::FSystemAdapter::GetUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 400 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetUpdateScript()
```

Возвращает результат UpdateScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает UpdateScript.Get()
```

<a id="sym-387705"></a>

## UE::Niagara::FSystemAdapter::GetUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 405 · function

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetUpdateScript() const
```

Возвращает результат UpdateScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает UpdateScript.Get()
```

<a id="sym-387706"></a>

## UE::Niagara::FSystemAdapter::GetNumScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 410 · function

```
int32 UE::Niagara::FSystemAdapter::GetNumScripts() const
```

AST · строки 410–413

```
412 Возвращает 2
```

<a id="sym-387707"></a>

## UE::Niagara::FSystemAdapter::GetScriptAt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 415 · function

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetScriptAt(int32 Index)
```

AST · строки 415–426

```
417 Вызывает checkf(Index > INDEX_NONE && Index < GetNumScripts(), TEXT("Index out of range"))
418 Если (Index == 0)
420   Возвращает GetSpawnScript()
422 Иначе
424   Возвращает GetUpdateScript()
```

<a id="sym-387708"></a>

## UE::Niagara::FSystemAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 428 · function

```
FScriptSharedRefCollection UE::Niagara::FSystemAdapter::GetScripts()
```

Возвращает результат FScriptSharedRefCollection с аргументами &StackScriptAdapterCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает FScriptSharedRefCollection(&StackScriptAdapterCollection)
```

<a id="sym-387709"></a>

## UE::Niagara::FSystemAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 433 · function

```
FScriptConstSharedRefCollection UE::Niagara::FSystemAdapter::GetScripts() const
```

Возвращает результат FScriptConstSharedRefCollection с аргументами &StackScriptAdapterCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает FScriptConstSharedRefCollection(&StackScriptAdapterCollection)
```

<a id="sym-387710"></a>

## UE::Niagara::FSystemAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 438 · function

```
void UE::Niagara::FSystemAdapter::Initialize(UNiagaraSystem * InSystem)
```

AST · строки 438–447

```
440 Записывает в SystemWeak значение InSystem
441 Записывает в SystemConstWeak значение InSystem
442 Вызывает UserParameters.Initialize(InSystem, MakeShared<FUserParameterAdapterFactory>())
443 Вызывает Emitters.Initialize(InSystem, MakeShared<FEmitterAdapterFactory>())
444 Вызывает SpawnScript.Initialize(InSystem, MakeShared<FSystemScriptAdapterFactory>(ENiagaraScriptUsage::SystemSpawnScript))
445 Вызывает UpdateScript.Initialize(InSystem, MakeShared<FSystemScriptAdapterFactory>(ENiagaraScriptUsage::SystemUpdateScript))
446 Вызывает StackScriptAdapterCollection.Initialize(StaticCastSharedRef<IStackScriptAdapterOwner>(this->AsShared()))
```

<a id="sym-387711"></a>

## UE::Niagara::FSystemAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/SystemAdapter/SystemAdapter.cpp, строка 449 · function

```
void UE::Niagara::FSystemAdapter::Initialize(const UNiagaraSystem * InSystem)
```

AST · строки 449–457

```
451 Записывает в SystemConstWeak значение InSystem
452 Вызывает UserParameters.Initialize(InSystem, MakeShared<FUserParameterAdapterFactory>())
453 Вызывает Emitters.Initialize(InSystem, MakeShared<FEmitterAdapterFactory>())
454 Вызывает SpawnScript.Initialize(InSystem, MakeShared<FSystemScriptAdapterFactory>(ENiagaraScriptUsage::SystemSpawnScript))
455 Вызывает UpdateScript.Initialize(InSystem, MakeShared<FSystemScriptAdapterFactory>(ENiagaraScriptUsage::SystemUpdateScript))
456 Вызывает StackScriptAdapterCollection.Initialize(StaticCastSharedRef<IStackScriptAdapterOwner>(this->AsShared()))
```

<a id="sym-387712"></a>

## TNiagaraGraphPinEditableName::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 18 · function

```
TNiagaraGraphPinEditableName::SLATE_BEGIN_ARGS(TNiagaraGraphPinEditableName<BaseClass>)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-387713"></a>

## TNiagaraGraphPinEditableName::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 19 · function

```
TNiagaraGraphPinEditableName::SLATE_END_ARGS()
```

Границы Ctags с фрагментами · строки 19–25

```
23 Записывает в bPendingRename значение false
24 Фрагмент с неоднозначным синтаксисом — BaseClass::Construct(typename BaseClass::FArguments(), InGraphPinObj)
24 Операция — ;
```

<a id="sym-387714"></a>

## TNiagaraGraphPinEditableName::GetParentPinLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 28 · function

```
FText TNiagaraGraphPinEditableName::GetParentPinLabel() const
```

Возвращает результат BaseClass::GetPinLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает BaseClass::GetPinLabel()
```

<a id="sym-387715"></a>

## TNiagaraGraphPinEditableName::GetParentPinVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 33 · function

```
EVisibility TNiagaraGraphPinEditableName::GetParentPinVisibility() const
```

Возвращает результат BaseClass::GetPinLabelVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает BaseClass::GetPinLabelVisibility()
```

<a id="sym-387716"></a>

## TNiagaraGraphPinEditableName::GetParentPinTextColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 38 · function

```
FSlateColor TNiagaraGraphPinEditableName::GetParentPinTextColor() const
```

Возвращает результат BaseClass::GetPinTextColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает BaseClass::GetPinTextColor()
```

<a id="sym-387717"></a>

## TNiagaraGraphPinEditableName::OnVerifyTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 43 · function

```
bool TNiagaraGraphPinEditableName::OnVerifyTextChanged(const FText & InName,FText & OutErrorMessage) const
```

AST · строки 43–51

```
45 Объявляет — UNiagaraNode* ParentNode = Cast<UNiagaraNode>(this->GraphPinObj->GetOwningNode());
46 Если (ParentNode)
48   Возвращает ParentNode->VerifyEditablePinName(InName, OutErrorMessage, this->GraphPinObj)
50 Возвращает false
```

<a id="sym-387718"></a>

## TNiagaraGraphPinEditableName::OnTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 53 · function

```
void TNiagaraGraphPinEditableName::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 53–71

```
55 Если (!this->GraphPinObj->PinName.ToString().Equals(InText.ToString(), ESearchCase::CaseSensitive))
57   Объявляет — UNiagaraNode* ParentNode = Cast<UNiagaraNode>(this->GraphPinObj->GetOwningNode());
58   Если (ParentNode != nullptr)
60     Вызывает ParentNode->CommitEditablePinName(InText, this->GraphPinObj)
63 Иначе
65   Объявляет — UNiagaraNode* ParentNode = Cast<UNiagaraNode>(this->GraphPinObj->GetOwningNode());
66   Если (ParentNode != nullptr)
68     Вызывает ParentNode->CancelEditablePinName(InText, this->GraphPinObj)
```

<a id="sym-387719"></a>

## TNiagaraGraphPinEditableName::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 73 · function

```
void TNiagaraGraphPinEditableName::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 73–97

```
75 Если (bPendingRename == false)
77   Объявляет — UNiagaraNode* ParentNode = Cast<UNiagaraNode>(this->GraphPinObj->GetOwningNode());
78   Если (ParentNode != nullptr && ParentNode->GetIsPinRenamePending(this->GraphPinObj))
80     Записывает в bPendingRename значение true
81     Вызывает ParentNode->SetIsPinRenamePending(this->GraphPinObj, false)
84 Если (bPendingRename)
86   Если (CreatedTextBlock.IsValid())
88     Вызывает CreatedTextBlock->EnterEditingMode()
90   Иначе
90     Если (CreatedParameterNamePinLabel.IsValid())
92       Вызывает CreatedParameterNamePinLabel->EnterEditingMode()
94   Записывает в bPendingRename значение false
96 Вызывает BaseClass::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-387720"></a>

## TNiagaraGraphPinEditableName::GetLabelWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 99 · function

```
TSharedRef<SWidget> TNiagaraGraphPinEditableName::GetLabelWidget(const FName & InLabelStyle)
```

AST · строки 99–161

```
101 Объявляет — UNiagaraNode* ParentNode = Cast<UNiagaraNode>(this->GraphPinObj->GetOwningNode());
103 Если (ParentNode == nullptr)
105   Возвращает BaseClass::GetLabelWidget(InLabelStyle)
108 Объявляет — auto CreateRenamableLabelTextBlock = [&]()->TSharedRef<SWidget> { CreatedTextBlock = SNew(SInlineEditableTextBlock) .Style(&FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("Graph.Node.InlineEditablePinName")) .Text(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinLabel) .Visibility(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinVisibility) .ColorAndOpacity(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinTextColor) .OnVerifyTextChanged(this, &TNiagaraGraphPinEditableName<BaseClass>::OnVerifyTextChanged) .OnTextCommitted(this, &TNiagaraGraphPinEditableName<BaseClass>::OnTextCommitted); return CreatedTextBlock.ToSharedRef(); };
119 Объявляет — const bool bAllowPinTypeChanges = ParentNode->AllowExternalPinTypeChanges(this->GraphPinObj) && this->GraphPinObj->bOrphanedPin == false;
120 Объявляет — const bool bIsPinEditable = ParentNode->IsPinNameEditable(this->GraphPinObj);
122 Если (bIsPinEditable && ParentNode->IsPinNameEditableUponCreation(this->GraphPinObj))
124   Записывает в bPendingRename значение true
127 Если (ParentNode->IsA<UNiagaraNodeParameterMapBase>())
129   Возвращает SNew(SBox) .Padding(FMargin(0.0f, 1.0f, 0.0f, 1.0f)) [ SAssignNew(CreatedParameterNamePinLabel, SNiagaraParameterNamePinLabel, this->GraphPinObj) .EditableTextStyle(&FNiagaraEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("NiagaraEditor.Graph.Node.InlineEditablePinName")) .ParameterText(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinLabel) .IsReadOnly(bIsPinEditable == false) .Visibility(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinVisibility) .OnVerifyTextChanged(this, &TNiagaraGraphPinEditableName<BaseClass>::OnVerifyTextChanged) .OnTextCommitted(this, &TNiagaraGraphPinEditableName<BaseClass>::OnTextCommitted) ]
141 Иначе
141   Если (bIsPinEditable)
143     Возвращает CreateRenamableLabelTextBlock()
146   Иначе
146     Если (bAllowPinTypeChanges && this->GraphPinObj->Direction == EGPD_Output)
148       Объявляет — TSharedRef<SHorizontalBox> LabelWidgetContainer = SNew(SHorizontalBox);
149       Операция — LabelWidgetContainer->AddSlot().AutoWidth().Padding(3.f, 0.f) [ SNew(SNiagaraPinTypeSelector, this->GraphPinObj) ]
153       Операция — LabelWidgetContainer->AddSlot() [ BaseClass::GetLabelWidget(InLabelStyle) ]
157       Возвращает LabelWidgetContainer
160 Возвращает BaseClass::GetLabelWidget(InLabelStyle)
```

<a id="sym-387721"></a>

## TNiagaraGraphPinEditableName::GetLabelWidget::__anonff9830890102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 108 · function

```
TSharedRef<SWidget> TNiagaraGraphPinEditableName::GetLabelWidget::__anonff9830890102()
```

Лямбда AST · строки 108–117

```
108 Захват лямбды — [&]
109 Записывает в CreatedTextBlock значение SNew(SInlineEditableTextBlock) .Style(&FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("Graph.Node.InlineEditablePinName")) .Text(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinLabel) .Visibility(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinVisibility) .ColorAndOpacity(this, &TNiagaraGraphPinEditableName<BaseClass>::GetParentPinTextColor) .OnVerifyTextChanged(this, &TNiagaraGraphPinEditableName<BaseClass>::OnVerifyTextChanged) .OnTextCommitted(this, &TNiagaraGraphPinEditableName<BaseClass>::OnTextCommitted)
116 Возвращает CreatedTextBlock.ToSharedRef()
```

<a id="sym-387722"></a>

## TNiagaraGraphPinEditableName::GetDefaultValueWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TNiagaraGraphPinEditableName.h, строка 163 · function

```
TSharedRef<SWidget> TNiagaraGraphPinEditableName::GetDefaultValueWidget()
```

AST · строки 163–181

```
165 Объявляет — UNiagaraNode* ParentNode = Cast<UNiagaraNode>(this->GraphPinObj->GetOwningNode());
166 Объявляет — const bool bAllowPinTypeChanges = ParentNode->AllowExternalPinTypeChanges(this->GraphPinObj) && this->GraphPinObj->bOrphanedPin == false;
168 Объявляет — TSharedRef<SHorizontalBox> ValueWidgetContainer = SNew(SHorizontalBox);
170 Операция — ValueWidgetContainer->AddSlot()[BaseClass::GetDefaultValueWidget()]
173 Если (bAllowPinTypeChanges && this->GraphPinObj->Direction == EEdGraphPinDirection::EGPD_Input)
175   Операция — ValueWidgetContainer->AddSlot().AutoWidth().Padding(3.f, 0.f) [SNew(SNiagaraPinTypeSelector, this->GraphPinObj)]
179 Возвращает ValueWidgetContainer
```

<a id="sym-387723"></a>

## FNiagaraEditorTestUtilities::CreateEmptyTestEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.cpp, строка 16 · function

```
UNiagaraEmitter * FNiagaraEditorTestUtilities::CreateEmptyTestEmitter()
```

AST · строки 16–35

```
18 Объявляет — UNiagaraEmitter* Emitter = NewObject<UNiagaraEmitter>();
19 Вызывает Emitter->CheckVersionDataAvailable()
20 Объявляет — UNiagaraScriptSource* ScriptSource = NewObject<UNiagaraScriptSource>(Emitter);
21 Объявляет — UNiagaraGraph* Graph = NewObject<UNiagaraGraph>(ScriptSource);
23 Записывает в ScriptSource->NodeGraph значение Graph
24 Объявляет — FVersionedNiagaraEmitterData* Data = Emitter->GetLatestEmitterData();
25 Записывает в Data->GraphSource значение ScriptSource
26 Вызывает Data->SpawnScriptProps.Script->SetLatestSource(ScriptSource)
27 Вызывает Data->UpdateScriptProps.Script->SetLatestSource(ScriptSource)
29 Вызывает FNiagaraStackGraphUtilities::ResetGraphForOutput(*Graph, ENiagaraScriptUsage::EmitterSpawnScript, FGuid())
30 Вызывает FNiagaraStackGraphUtilities::ResetGraphForOutput(*Graph, ENiagaraScriptUsage::EmitterUpdateScript, FGuid())
31 Вызывает FNiagaraStackGraphUtilities::ResetGraphForOutput(*Graph, ENiagaraScriptUsage::ParticleSpawnScript, FGuid())
32 Вызывает FNiagaraStackGraphUtilities::ResetGraphForOutput(*Graph, ENiagaraScriptUsage::ParticleUpdateScript, FGuid())
34 Возвращает Emitter
```

<a id="sym-387724"></a>

## FNiagaraEditorTestUtilities::CreateTestSystemForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.cpp, строка 37 · function

```
UNiagaraSystem * FNiagaraEditorTestUtilities::CreateTestSystemForEmitter(UNiagaraEmitter * Emitter)
```

AST · строки 37–43

```
39 Объявляет — UNiagaraSystem* System = NewObject<UNiagaraSystem>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
40 Вызывает UNiagaraSystemFactoryNew::InitializeSystem(System, false)
41 Вызывает System->AddEmitterHandle(*Emitter, Emitter->GetFName(), FGuid())
42 Возвращает System
```

<a id="sym-387725"></a>

## FNiagaraEditorTestUtilities::CreateTestSystemViewModelForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.cpp, строка 45 · function

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraEditorTestUtilities::CreateTestSystemViewModelForEmitter(UNiagaraEmitter * Emitter)
```

AST · строки 45–57

```
47 Объявляет — UNiagaraSystem* System = CreateTestSystemForEmitter(Emitter);
49 Объявляет — FNiagaraSystemViewModelOptions SystemViewModelOptions;
50 Записывает в SystemViewModelOptions.bCanAutoCompile значение false
51 Записывает в SystemViewModelOptions.bCanSimulate значение false
53 Объявляет — TSharedRef<FNiagaraSystemViewModel> SystemViewModel = MakeShared<FNiagaraSystemViewModel>();
54 Вызывает SystemViewModel->Initialize(*System, SystemViewModelOptions)
56 Возвращает SystemViewModel
```

<a id="sym-387726"></a>

## FNiagaraEditorTestUtilities::LoadEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.cpp, строка 59 · function

```
UNiagaraEmitter * FNiagaraEditorTestUtilities::LoadEmitter(FString AssetPath)
```

AST · строки 59–64

```
61 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
62 Объявляет — const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(AssetPath));
63 Возвращает Cast<UNiagaraEmitter>(AssetData.GetAsset())
```

<a id="sym-387727"></a>

## FNiagaraEditorTestUtilities::CreateEmptyTestEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.h, строка 14 · prototype

```
UNiagaraEmitter * FNiagaraEditorTestUtilities::CreateEmptyTestEmitter()
```

[Разбор связанной реализации](symbols-0388.md#sym-387723)

<a id="sym-387728"></a>

## FNiagaraEditorTestUtilities::CreateTestSystemForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.h, строка 16 · prototype

```
UNiagaraSystem * FNiagaraEditorTestUtilities::CreateTestSystemForEmitter(UNiagaraEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387724)

<a id="sym-387729"></a>

## FNiagaraEditorTestUtilities::CreateTestSystemViewModelForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.h, строка 18 · prototype

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraEditorTestUtilities::CreateTestSystemViewModelForEmitter(UNiagaraEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387725)

<a id="sym-387730"></a>

## FNiagaraEditorTestUtilities::LoadEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEditorTestUtilities.h, строка 20 · prototype

```
UNiagaraEmitter * FNiagaraEditorTestUtilities::LoadEmitter(FString AssetPath)
```

[Разбор связанной реализации](symbols-0388.md#sym-387726)

<a id="sym-387731"></a>

## CheckDiffResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEmitterInheritanceTests.cpp, строка 15 · function

```
bool CheckDiffResults(const FNiagaraScriptStackDiffResults & DiffResults,int32 RemovedModuleCount,int32 AddedModuleCount,int32 MovedModuleCount,int32 RemovedInputOverrideCount,int32 AddedInputOverrideCount,int32 ModifiedInputOverrideCount,FString & ErrorMessage)
```

AST · строки 15–56

```
20 Объявляет — bool bMatches = true;
22 Если (DiffResults.RemovedBaseModules.Num() != RemovedModuleCount)
24   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nRemoved module count - Expected: %i Actual: %i"), RemovedModuleCount, DiffResults.RemovedBaseModules.Num())
25   Записывает в bMatches значение false
27 Если (DiffResults.AddedOtherModules.Num() != AddedModuleCount)
29   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nAdded module count - Expected: %i Actual: %i"), AddedModuleCount, DiffResults.AddedOtherModules.Num())
30   Записывает в bMatches значение false
32 Если (DiffResults.MovedBaseModules.Num() != MovedModuleCount || DiffResults.MovedOtherModules.Num() != MovedModuleCount)
34   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nMoved module count - Expected: %i Actual Base: %i Other Base: %i"), MovedModuleCount, DiffResults.MovedBaseModules.Num(), DiffResults.MovedOtherModules.Num())
35   Записывает в bMatches значение false
38 Если (DiffResults.RemovedBaseInputOverrides.Num() != RemovedInputOverrideCount)
40   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nRemoved input override count - Expected: %i Actual: %i"), RemovedInputOverrideCount, DiffResults.RemovedBaseInputOverrides.Num())
41   Записывает в bMatches значение false
43 Если (DiffResults.AddedOtherInputOverrides.Num() != AddedInputOverrideCount)
45   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nAdded input override count - Expected: %i Actual: %i"), AddedInputOverrideCount, DiffResults.AddedOtherInputOverrides.Num())
46   Записывает в bMatches значение false
48 Если (DiffResults.ModifiedBaseInputOverrides.Num() != ModifiedInputOverrideCount || DiffResults.ModifiedOtherInputOverrides.Num() != ModifiedInputOverrideCount)
50   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nModified input override count - Expected: %i Actual Base: %i Actual Other: %i"), ModifiedInputOverrideCount, DiffResults.ModifiedBaseInputOverrides.Num(), DiffResults.ModifiedOtherInputOverrides.Num())
52   Записывает в bMatches значение false
55 Возвращает bMatches
```

<a id="sym-387732"></a>

## CheckModuleListsMatch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Tests/NiagaraEmitterInheritanceTests.cpp, строка 58 · function

```
bool CheckModuleListsMatch(TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> ModuleListA,TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> ModuleListB,FString & ErrorMessage)
```

AST · строки 58–125

```
60 Если (ModuleListA.Num() != ModuleListB.Num())
62   Записывает в ErrorMessage значение TEXT("Module list counts don't match")
63   Возвращает false
66 Объявляет — TSharedRef<FNiagaraScriptMergeManager> MergeManager = FNiagaraScriptMergeManager::Get();
67 Цикл — for (int32 i = 0; i < ModuleListA.Num(); i++)
69   Объявляет — TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleA = ModuleListA[i];
70   Объявляет — TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleB = ModuleListB[i];
72   Если (ModuleA->GetStackIndex() != ModuleB->GetStackIndex())
74     Записывает в ErrorMessage значение FString::Printf(TEXT("Modules at list index %i had different stack indices."), i)
75     Возвращает false
78   Объявляет — UNiagaraNodeAssignment* AssignmentNodeA = Cast<UNiagaraNodeAssignment>(ModuleA->GetFunctionCallNode());
79   Объявляет — UNiagaraNodeAssignment* AssignmentNodeB = Cast<UNiagaraNodeAssignment>(ModuleB->GetFunctionCallNode());
81   Если ((AssignmentNodeA == nullptr && AssignmentNodeB != nullptr) || (AssignmentNodeA != nullptr && AssignmentNodeB == nullptr))
83     Записывает в ErrorMessage значение FString::Printf(TEXT("Modules at list index %i had different function call node types."), i)
84     Возвращает false
87   Если (AssignmentNodeA != nullptr)
90     Если (AssignmentNodeA->GetAssignmentTargets().Num() != AssignmentNodeB->GetAssignmentTargets().Num())
92       Записывает в ErrorMessage значение FString::Printf(TEXT("Modules at list index %i were assignment nodes but had different assignment target counts."), i)
93       Возвращает false
96     Цикл — for (int32 k = 0; k < AssignmentNodeA->GetAssignmentTargets().Num(); k++)
98       Если (AssignmentNodeA->GetAssignmentTarget(k) != AssignmentNodeB->GetAssignmentTarget(k))
100         Записывает в ErrorMessage значение FString::Printf(TEXT("Modules at list index %i were assignment nodes but had different assignment targets at %d."), i, k)
101         Возвращает false
105   Иначе
108     Если (ModuleA->GetFunctionCallNode()->FunctionScript != ModuleB->GetFunctionCallNode()->FunctionScript)
110       Записывает в ErrorMessage значение FString::Printf(TEXT("Modules at list index %i had different function scripts."), i)
111       Возвращает false
115   Объявляет — FNiagaraScriptStackDiffResults FunctionInputDiffResults;
116   Вызывает MergeManager->DiffFunctionInputs(ModuleA, ModuleB, FunctionInputDiffResults)
117   Объявляет — FString InputDiffErrorMessage;
118   Если (CheckDiffResults(FunctionInputDiffResults, 0, 0, 0, 0, 0, 0, InputDiffErrorMessage) == false)
120     Записывает в ErrorMessage значение InputDiffErrorMessage
121     Возвращает false
124 Возвращает true
```

<a id="sym-387733"></a>

## NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 44 · function

```
TSharedRef<IDetailCustomization> NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::MakeInstance()
```

AST · строки 44–47

```
46 Возвращает MakeShared<FNPCDetailCustomization>()
```

<a id="sym-387734"></a>

## NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 50 · function

```
void NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 50–157

```
52 Объявляет — static const FName NAME_ParameterColection("Parameter Collection");
53 Объявляет — static const FName NAME_Namespace("Namespace");
55 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory(NAME_ParameterColection);
57 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
58 Вызывает DetailCategory.GetDefaultProperties(CategoryProperties)
60 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
62   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
63   Если (PropertyName == NAME_Namespace)
65     Объявляет — TOptional<FAssetData> OwningAsset;
67     Объявляет — TArray<UObject*> OwningObjects;
68     Вызывает PropertyHandle->GetOuterObjects(OwningObjects)
70     Если (OwningObjects.Num() == 1)
72       Вызывает OwningAsset.Emplace(OwningObjects[0]->GetPackage())
77     Объявляет — IDetailPropertyRow& PropertyRow = DetailCategory.AddProperty(PropertyHandle);
78     Операция — PropertyRow.CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Text_Lambda( [PropertyHandle]() { FText Val; PropertyHandle->GetValueAsFormattedText(Val); return Val; } ) .OnTextCommitted_Lambda( [PropertyHandle, OwningAsset](const FText& NewText, ETextCommit::Type CommitType) { FText ExistingText; PropertyHandle->GetValueAsFormattedText(ExistingText); if (NewText.EqualTo(ExistingText)) { return; } // Intentionally set the value as the dialog will cause reenterance into the function and we will early out PropertyHandle->SetValueFromFormattedString(NewText.ToString()); // Look to see if any assets would be impacted by this change // If so allow the user to opt out of the change as committed would break the asset if (OwningAsset.IsSet()) { TArray<FAssetData> FoundReferencers; const int32 ReferencedAssetCount = FNiagaraEditorUtilities::GetReferencedAssetCount( OwningAsset.GetValue(), [&FoundReferencers](const FAssetData& AssetToCheck) { // Ignore any references from NPC / NPCIs but we need to include all other referencers if (AssetToCheck.GetClass() == UNiagaraParameterCollection::StaticClass() || AssetToCheck.GetClass() == UNiagaraParameterCollectionInstance::StaticClass()) { return FNiagaraEditorUtilities::ETrackAssetResult::Ignore; } FoundReferencers.Add(AssetToCheck); return FNiagaraEditorUtilities::ETrackAssetResult::Count; } ); if (ReferencedAssetCount > 0) { const EAppReturnType::Type DialogReturnValue = FMessageDialog::Open( EAppMsgType::OkCancel, FText::Format(LOCTEXT("CommitNamespaceChangeMessage", "Changing the namespace will impact {0} known asset(s), you will need to manually fix up these references.  See the log for a full list."), ReferencedAssetCount), LOCTEXT("CommitNamespaceChangeTitle", "Commit namespace change?") ); UE_LOGF(LogNiagaraEditor, Log, "Known NPC referencers..."); for (const FAssetData& FoundReferencer : FoundReferencers) { UE_LOGF(LogNiagaraEditor, Log, "\t%ls", *FoundReferencer.GetFullName()); } if (DialogReturnValue == EAppReturnType::Cancel) { PropertyHandle->SetValueFromFormattedString(ExistingText.ToString()); } } } } ) ]
152   Иначе
154     Вызывает DetailCategory.AddProperty(PropertyHandle)
```

<a id="sym-387735"></a>

## NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails::__anonc988a6770102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 88 · function

```
NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails::__anonc988a6770102()
```

Лямбда AST · строки 88–92

```
87 Захват лямбды — [PropertyHandle]
89 Объявляет — FText Val;
90 Вызывает PropertyHandle->GetValueAsFormattedText(Val)
91 Возвращает Val
```

<a id="sym-387736"></a>

## NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails::__anonc988a6770202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 96 · function

```
NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails::__anonc988a6770202(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 96–148

```
95 Захват лямбды — [PropertyHandle, OwningAsset]
97 Объявляет — FText ExistingText;
98 Вызывает PropertyHandle->GetValueAsFormattedText(ExistingText)
99 Если (NewText.EqualTo(ExistingText))
101   Завершает вызов без значения
105 Вызывает PropertyHandle->SetValueFromFormattedString(NewText.ToString())
109 Если (OwningAsset.IsSet())
111   Объявляет — TArray<FAssetData> FoundReferencers;
112   Объявляет — const int32 ReferencedAssetCount = FNiagaraEditorUtilities::GetReferencedAssetCount( OwningAsset.GetValue(), [&FoundReferencers](const FAssetData& AssetToCheck) { // Ignore any references from NPC / NPCIs but we need to include all other referencers if (AssetToCheck.GetClass() == UNiagaraParameterCollection::StaticClass() || AssetToCheck.GetClass() == UNiagaraParameterCollectionInstance::StaticClass()) { return FNiagaraEditorUtilities::ETrackAssetResult::Ignore; } FoundReferencers.Add(AssetToCheck); return FNiagaraEditorUtilities::ETrackAssetResult::Count; } );
127   Если (ReferencedAssetCount > 0)
129     Объявляет — const EAppReturnType::Type DialogReturnValue = FMessageDialog::Open( EAppMsgType::OkCancel, FText::Format(LOCTEXT("CommitNamespaceChangeMessage", "Changing the namespace will impact {0} known asset(s), you will need to manually fix up these references.  See the log for a full list."), ReferencedAssetCount), LOCTEXT("CommitNamespaceChangeTitle", "Commit namespace change?") );
136     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Known NPC referencers...")
137     Перебор — for (const FAssetData& FoundReferencer : FoundReferencers)
139       Вызывает UE_LOGF(LogNiagaraEditor, Log, "\t%ls", *FoundReferencer.GetFullName())
142     Если (DialogReturnValue == EAppReturnType::Cancel)
144       Вызывает PropertyHandle->SetValueFromFormattedString(ExistingText.ToString())
```

<a id="sym-387737"></a>

## NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails::__anonc988a6770202::__anonc988a6770302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 116 · function

```
NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::CustomizeDetails::__anonc988a6770202::__anonc988a6770302(const FAssetData& AssetToCheck)
```

Лямбда AST · строки 116–124

```
115 Захват лямбды — [&FoundReferencers]
118 Если (AssetToCheck.GetClass() == UNiagaraParameterCollection::StaticClass() || AssetToCheck.GetClass() == UNiagaraParameterCollectionInstance::StaticClass())
120   Возвращает FNiagaraEditorUtilities::ETrackAssetResult::Ignore
122 Вызывает FoundReferencers.Add(AssetToCheck)
123 Возвращает FNiagaraEditorUtilities::ETrackAssetResult::Count
```

<a id="sym-387738"></a>

## FNiagaraParameterCollectionToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 164 · function

```
void FNiagaraParameterCollectionToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 164–174

```
166 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_NiagaraParameterCollectionEditor", "Niagara Parameter Collection"))
168 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
170 Вызывает InTabManager->RegisterTabSpawner(MainTabID, FOnSpawnTab::CreateSP(this, &FNiagaraParameterCollectionToolkit::SpawnTab_Main)) .SetDisplayName(LOCTEXT("Parameters", "Parameters")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
```

<a id="sym-387739"></a>

## FNiagaraParameterCollectionToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 176 · function

```
void FNiagaraParameterCollectionToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 176–181

```
178 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
180 Вызывает InTabManager->UnregisterTabSpawner(MainTabID)
```

<a id="sym-387740"></a>

## FNiagaraParameterCollectionToolkit::~FNiagaraParameterCollectionToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 184 · function

```
FNiagaraParameterCollectionToolkit::~FNiagaraParameterCollectionToolkit()
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-387741"></a>

## FNiagaraParameterCollectionToolkit::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 188 · function

```
void FNiagaraParameterCollectionToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 188–192

```
190 Вызывает Collector.AddReferencedObject(Collection)
191 Вызывает Collector.AddReferencedObject(Instance)
```

<a id="sym-387742"></a>

## FNiagaraParameterCollectionToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 194 · function

```
void FNiagaraParameterCollectionToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraParameterCollection * InCollection)
```

AST · строки 194–224

```
196 Записывает в Collection значение InCollection
197 Вызывает checkf(Collection != nullptr, TEXT("Can not create toolkit with null parameter collection."))
198 Записывает в Instance значение Collection->GetDefaultInstance()
200 Записывает в ParameterCollectionViewModel значение MakeShareable(new FNiagaraParameterCollectionAssetViewModel(Collection, FText::FromString(Collection->GetName()), ENiagaraParameterEditMode::EditAll))
202 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_Niagara_ParameterCollection_Layout_V1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->AddTab(MainTabID, ETabState::OpenedTab) ) );
214 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
215 Объявляет — const bool bCreateDefaultToolbar = true;
216 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FNiagaraEditorModule::NiagaraEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Collection)
218 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
219 Вызывает AddMenuExtender(NiagaraEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
221 Вызывает SetupCommands()
222 Вызывает ExtendToolbar()
223 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-387743"></a>

## FNiagaraParameterCollectionToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 226 · function

```
void FNiagaraParameterCollectionToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraParameterCollectionInstance * InInstance)
```

AST · строки 226–256

```
228 Записывает в Instance значение InInstance
229 Вызывает checkf(Instance != nullptr, TEXT("Can not create toolkit with null parameter collection instance."))
230 Записывает в Collection значение Instance->GetParent()
232 Записывает в ParameterCollectionViewModel значение MakeShareable(new FNiagaraParameterCollectionAssetViewModel(InInstance, FText::FromString(InInstance->GetName()), ENiagaraParameterEditMode::EditAll))
234 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_Niagara_ParameterCollection_Layout_V1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->AddTab(MainTabID, ETabState::OpenedTab) ) );
246 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
247 Объявляет — const bool bCreateDefaultToolbar = true;
248 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FNiagaraEditorModule::NiagaraEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InInstance)
250 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
251 Вызывает AddMenuExtender(NiagaraEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
253 Вызывает SetupCommands()
254 Вызывает ExtendToolbar()
255 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-387744"></a>

## FNiagaraParameterCollectionToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 258 · function

```
FName FNiagaraParameterCollectionToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает FName("Niagara")
```

<a id="sym-387745"></a>

## FNiagaraParameterCollectionToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 263 · function

```
FText FNiagaraParameterCollectionToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает LOCTEXT("AppLabel", "Niagara")
```

<a id="sym-387746"></a>

## FNiagaraParameterCollectionToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 268 · function

```
FString FNiagaraParameterCollectionToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 268–271

```
270 Возвращает LOCTEXT("WorldCentricTabPrefix", "Niagara ").ToString()
```

<a id="sym-387747"></a>

## FNiagaraParameterCollectionToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 274 · function

```
FLinearColor FNiagaraParameterCollectionToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 274–277

```
276 Возвращает FNiagaraEditorModule::WorldCentricTabColorScale
```

<a id="sym-387748"></a>

## FNiagaraParameterCollectionToolkit::SpawnTab_Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 279 · function

```
TSharedRef<SDockTab> FNiagaraParameterCollectionToolkit::SpawnTab_Main(const FSpawnTabArgs & Args)
```

AST · строки 279–334

```
281 Вызывает check(Args.GetTabId().TabType == MainTabID)
283 Записывает в ParameterCollection значение SNew(SNiagaraParameterCollection, ParameterCollectionViewModel.ToSharedRef())
285 Объявляет — TSharedRef<SVerticalBox> Contents = SNew(SVerticalBox);
287 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
288 Объявляет — FDetailsViewArgs DetailsViewArgs;
289 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
290 Записывает в DetailsViewArgs.bHideSelectionTip значение true
291 Записывает в DetailsViewArgs.NotifyHook значение ParameterCollectionViewModel.Get()
292 Записывает в DetailsViewArgs.bAllowSearch значение false
294 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
295 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UNiagaraParameterCollection::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&NiagaraParameterCollectionToolkitPrivate::FNPCDetailCustomization::MakeInstance))
297 Если (Instance->IsDefaultInstance())
299   Вызывает DetailsView->SetObject(Collection)
301 Иначе
303   Вызывает DetailsView->SetObject(Instance)
306 Операция — Contents->AddSlot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f)) [ SNew(SSearchBox) .OnTextChanged(this, &FNiagaraParameterCollectionToolkit::OnSearchTextChanged) ]
314 Операция — Contents->AddSlot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f)) [ DetailsView ]
321 Операция — Contents->AddSlot() .Padding(FMargin(0.0f, 2.0f)) [ ParameterCollection.ToSharedRef() ]
327 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ Contents ];
333 Возвращает SpawnedTab
```

<a id="sym-387749"></a>

## FNiagaraParameterCollectionToolkit::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 336 · function

```
void FNiagaraParameterCollectionToolkit::OnSearchTextChanged(const FText & InSearchText)
```

Передаёт управление ParameterCollectionViewModel->UpdateParameterSelectionFromSearch с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает ParameterCollectionViewModel->UpdateParameterSelectionFromSearch(InSearchText)
```

<a id="sym-387750"></a>

## FNiagaraParameterCollectionToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 341 · function

```
void FNiagaraParameterCollectionToolkit::SetupCommands()
```

AST · строки 341–348

```
342 Пустое тело функции.
```

<a id="sym-387751"></a>

## FNiagaraParameterCollectionToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.cpp, строка 350 · function

```
void FNiagaraParameterCollectionToolkit::ExtendToolbar()
```

AST · строки 350–392

```
390 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
391 Вызывает AddToolbarExtender(NiagaraEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-387752"></a>

## FNiagaraParameterCollectionToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 21 · prototype

```
void FNiagaraParameterCollectionToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387738)

<a id="sym-387753"></a>

## FNiagaraParameterCollectionToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 22 · prototype

```
void FNiagaraParameterCollectionToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387739)

<a id="sym-387754"></a>

## FNiagaraParameterCollectionToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 25 · prototype

```
void FNiagaraParameterCollectionToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UNiagaraParameterCollection * InCollection)
```

[Разбор связанной реализации](symbols-0388.md#sym-387742)

Комментарий исходника

```
Edits the specified Niagara Script
```

<a id="sym-387755"></a>

## FNiagaraParameterCollectionToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 26 · prototype

```
void FNiagaraParameterCollectionToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UNiagaraParameterCollectionInstance * InInstance)
```

[Разбор связанной реализации](symbols-0388.md#sym-387743)

<a id="sym-387756"></a>

## FNiagaraParameterCollectionToolkit::~FNiagaraParameterCollectionToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 29 · prototype

```
FNiagaraParameterCollectionToolkit::~FNiagaraParameterCollectionToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387740)

Комментарий исходника

```
Destructor
```

<a id="sym-387757"></a>

## FNiagaraParameterCollectionToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 32 · prototype

```
FName FNiagaraParameterCollectionToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387744)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-387758"></a>

## FNiagaraParameterCollectionToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 33 · prototype

```
FText FNiagaraParameterCollectionToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387745)

<a id="sym-387759"></a>

## FNiagaraParameterCollectionToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 34 · prototype

```
FString FNiagaraParameterCollectionToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387746)

<a id="sym-387760"></a>

## FNiagaraParameterCollectionToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 35 · prototype

```
FLinearColor FNiagaraParameterCollectionToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387747)

<a id="sym-387761"></a>

## FNiagaraParameterCollectionToolkit::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 39 · prototype

```
void FNiagaraParameterCollectionToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0388.md#sym-387741)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-387762"></a>

## FNiagaraParameterCollectionToolkit::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 40 · function

```
FString FNiagaraParameterCollectionToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraParameterCollectionToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("FNiagaraParameterCollectionToolkit")
```

<a id="sym-387763"></a>

## FNiagaraParameterCollectionToolkit::SpawnTab_Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 47 · prototype

```
TSharedRef<SDockTab> FNiagaraParameterCollectionToolkit::SpawnTab_Main(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387748)

<a id="sym-387764"></a>

## FNiagaraParameterCollectionToolkit::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 49 · prototype

```
void FNiagaraParameterCollectionToolkit::OnSearchTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0388.md#sym-387749)

<a id="sym-387765"></a>

## FNiagaraParameterCollectionToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 52 · prototype

```
void FNiagaraParameterCollectionToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0388.md#sym-387751)

Комментарий исходника

```
Builds the toolbar widget
```

<a id="sym-387766"></a>

## FNiagaraParameterCollectionToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterCollectionToolkit.h, строка 53 · prototype

```
void FNiagaraParameterCollectionToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0388.md#sym-387750)

<a id="sym-387767"></a>

## FNiagaraParameterDefinitionsToolkit::FNiagaraParameterDefinitionsToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 31 · function

```
FNiagaraParameterDefinitionsToolkit::FNiagaraParameterDefinitionsToolkit()
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-387768"></a>

## FNiagaraParameterDefinitionsToolkit::~FNiagaraParameterDefinitionsToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 34 · function

```
FNiagaraParameterDefinitionsToolkit::~FNiagaraParameterDefinitionsToolkit()
```

AST · строки 34–44

```
36 Если (ParameterPanelViewModel.IsValid())
38   Вызывает ParameterPanelViewModel->Cleanup()
40 Если (SelectedScriptVarDetailsWidget.IsValid())
42   Вызывает SelectedScriptVarDetailsWidget->OnFinishedChangingProperties().RemoveAll(this)
```

<a id="sym-387769"></a>

## FNiagaraParameterDefinitionsToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 46 · function

```
void FNiagaraParameterDefinitionsToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 46–66

```
48 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_NiagaraEditor", "Niagara"))
50 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
52 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
54 Вызывает InTabManager->RegisterTabSpawner(ParameterDefinitionsDetailsTabId, FOnSpawnTab::CreateSP(this, &FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterDefinitionsDetails)) .SetDisplayName(LOCTEXT("ParameterDefinitionsDetailsTab", "Options")) .SetGroup(WorkspaceMenuCategoryRef)
58 Вызывает InTabManager->RegisterTabSpawner(SelectedDetailsTabId, FOnSpawnTab::CreateSP(this, &FNiagaraParameterDefinitionsToolkit::SpawnTab_SelectedScriptVarDetails)) .SetDisplayName(LOCTEXT("SelectedDetailsTab", "Selected Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
63 Вызывает InTabManager->RegisterTabSpawner(ParameterPanelTabId, FOnSpawnTab::CreateSP(this, &FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterPanel)) .SetDisplayName(LOCTEXT("ParameterPanel", "Parameters")) .SetGroup(WorkspaceMenuCategoryRef)
```

<a id="sym-387770"></a>

## FNiagaraParameterDefinitionsToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 68 · function

```
void FNiagaraParameterDefinitionsToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 68–75

```
70 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
72 Вызывает InTabManager->UnregisterTabSpawner(ParameterDefinitionsDetailsTabId)
73 Вызывает InTabManager->UnregisterTabSpawner(SelectedDetailsTabId)
74 Вызывает InTabManager->UnregisterTabSpawner(ParameterPanelTabId)
```

<a id="sym-387771"></a>

## FNiagaraParameterDefinitionsToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 77 · function

```
void FNiagaraParameterDefinitionsToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraParameterDefinitions * InParameterDefinitions)
```

AST · строки 77–146

```
79 Записывает в bChangesDiscarded значение false
80 Записывает в bEditedParameterDefinitionsHasPendingChanges значение false
82 Вызывает check(InParameterDefinitions != nullptr)
83 Записывает в ParameterDefinitionsSource значение InParameterDefinitions
86 Записывает в ParameterDefinitionsInstance значение Cast<UNiagaraParameterDefinitions>(StaticDuplicateObject(ParameterDefinitionsSource, GetTransientPackage(), NAME_None, ~RF_Standalone, UNiagaraParameterDefinitions::StaticClass()))
87 Вызывает ParameterDefinitionsInstance->ClearFlags(RF_Standalone | RF_Public)
88 Записывает в LastSyncedDefinitionsChangeIdHash значение ParameterDefinitionsInstance->GetChangeIdHash()
89 Вызывает ParameterDefinitionsInstance->GetOnParameterDefinitionsChanged().AddRaw(this, &FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsChanged)
92 Объявляет — FText DisplayName = LOCTEXT("NiagaraParameterDefinitionsDisplayName", "Niagara Parameter Definitions");
94 Записывает в DetailsScriptSelection значение MakeShareable(new FNiagaraObjectSelection())
95 Записывает в ParameterPanelViewModel значение MakeShareable(new FNiagaraParameterDefinitionsToolkitParameterPanelViewModel(ParameterDefinitionsInstance, DetailsScriptSelection))
97 Объявляет — FParameterDefinitionsToolkitUIContext UIContext = FParameterDefinitionsToolkitUIContext( FSimpleDelegate::CreateSP(ParameterPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh), FSimpleDelegate::CreateSP(DetailsScriptSelection.ToSharedRef(), &FNiagaraObjectSelection::Refresh) );
102 Вызывает ParameterPanelViewModel->Init(UIContext)
104 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_Niagara_ParameterDefinitionsLayout_v2") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.15f) ->AddTab(ParameterDefinitionsDetailsTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.85f) ->AddTab(ParameterPanelTabId, ETabState::OpenedTab) ->SetForegroundTab(ParameterPanelTabId) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(SelectedDetailsTabId, ETabState::OpenedTab) ) );
135 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
136 Объявляет — const bool bCreateDefaultToolbar = true;
137 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FNiagaraEditorModule::NiagaraEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InParameterDefinitions)
139 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
140 Вызывает AddMenuExtender(NiagaraEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
142 Вызывает SetupCommands()
143 Вызывает ExtendToolbar()
145 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-387772"></a>

## FNiagaraParameterDefinitionsToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 148 · function

```
FName FNiagaraParameterDefinitionsToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FName("Niagara")
```

<a id="sym-387773"></a>

## FNiagaraParameterDefinitionsToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 153 · function

```
FText FNiagaraParameterDefinitionsToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает LOCTEXT("AppLabel", "Niagara")
```

<a id="sym-387774"></a>

## FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 158 · function

```
FString FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 158–161

```
160 Возвращает LOCTEXT("WorldCentricTabPrefix", "Niagara ").ToString()
```

<a id="sym-387775"></a>

## FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 163 · function

```
FLinearColor FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 163–166

```
165 Возвращает FNiagaraEditorModule::WorldCentricTabColorScale
```

<a id="sym-387776"></a>

## FNiagaraParameterDefinitionsToolkit::GetSaveableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 168 · function

```
void FNiagaraParameterDefinitionsToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 168–171

```
170 Вызывает OutObjects.Add(static_cast<UObject*>(ParameterDefinitionsSource))
```

<a id="sym-387777"></a>

## FNiagaraParameterDefinitionsToolkit::SaveAsset_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 173 · function

```
void FNiagaraParameterDefinitionsToolkit::SaveAsset_Execute()
```

AST · строки 173–177

```
175 Вызывает OnApply()
176 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-387778"></a>

## FNiagaraParameterDefinitionsToolkit::SaveAssetAs_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 179 · function

```
void FNiagaraParameterDefinitionsToolkit::SaveAssetAs_Execute()
```

AST · строки 179–183

```
181 Вызывает OnApply()
182 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-387779"></a>

## FNiagaraParameterDefinitionsToolkit::OnRequestClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 185 · function

```
bool FNiagaraParameterDefinitionsToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 185–214

```
187 Если (InCloseReason != EAssetEditorCloseReason::AssetForceDeleted && bChangesDiscarded == false && OnApplyEnabled())
190   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open( EAppMsgType::YesNoCancel, LOCTEXT("Prompt_NiagaraParameterDefinitionsEditorClose", "Would you like to apply changes to these parameter definitions?\n(No will lose all changes!)"));
195   Выбор ветви — switch (YesNoCancelReply)
197     Ветка EAppReturnType::Yes
199       Вызывает OnApply()
200       Выходит из ближайшего цикла или switch — break;
202     Ветка EAppReturnType::No
204       Записывает в bChangesDiscarded значение true
205       Выходит из ближайшего цикла или switch — break;
207     Ветка EAppReturnType::Cancel
209       Возвращает false
213 Возвращает true
```

<a id="sym-387780"></a>

## FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterDefinitionsDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 216 · function

```
TSharedRef<SDockTab> FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterDefinitionsDetails(const FSpawnTabArgs & Args)
```

AST · строки 216–237

```
218 Вызывает checkf(Args.GetTabId().TabType == ParameterDefinitionsDetailsTabId, TEXT("Wrong tab ID in NiagaraParameterDefinitionsToolkit!"))
220 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
221 Объявляет — FDetailsViewArgs DetailsViewArgs;
222 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
223 Записывает в DetailsViewArgs.bLockable значение false
224 Записывает в DetailsViewArgs.bAllowSearch значение true
225 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
226 Записывает в DetailsViewArgs.bHideSelectionTip значение true
227 Записывает в ParameterDefinitionsDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
229 Вызывает ParameterDefinitionsDetailsView->SetObject(ParameterDefinitionsInstance)
231 Возвращает SNew(SDockTab) .Label(LOCTEXT("ParameterDefinitionsDetailsTabLabel", "Options")) .TabColorScale(GetTabColorScale()) [ ParameterDefinitionsDetailsView.ToSharedRef() ]
```

<a id="sym-387781"></a>

## FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 239 · function

```
TSharedRef<SDockTab> FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterPanel(const FSpawnTabArgs & Args)
```

AST · строки 239–249

```
241 Вызывает checkf(Args.GetTabId().TabType == ParameterPanelTabId, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
243 Возвращает SNew(SDockTab) [ SNew(SNiagaraParameterPanel, ParameterPanelViewModel, GetToolkitCommands()) .ShowParameterSynchronizingWithLibraryIcon(false) .ShowParameterReferenceCounter(false) ]
```

<a id="sym-387782"></a>

## FNiagaraParameterDefinitionsToolkit::SpawnTab_SelectedScriptVarDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 251 · function

```
TSharedRef<SDockTab> FNiagaraParameterDefinitionsToolkit::SpawnTab_SelectedScriptVarDetails(const FSpawnTabArgs & Args)
```

AST · строки 251–267

```
253 Вызывает checkf(Args.GetTabId().TabType == SelectedDetailsTabId, TEXT("Wrong tab ID in NiagaraParameterDefinitionsToolkit!"))
255 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("SelectedDetailsTabLabel", "Selected Details")) .TabColorScale(GetTabColorScale()) [ SAssignNew(SelectedScriptVarDetailsWidget, SNiagaraSelectedObjectsDetails, DetailsScriptSelection.ToSharedRef()) .AllowEditingLibraryScriptVariables(true) ];
264 Вызывает SelectedScriptVarDetailsWidget->OnFinishedChangingProperties().AddSP(this, &FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsPropertyFinishedChanging)
266 Возвращает DockTab
```

<a id="sym-387783"></a>

## FNiagaraParameterDefinitionsToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 269 · function

```
void FNiagaraParameterDefinitionsToolkit::ExtendToolbar()
```

AST · строки 269–302

```
271 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FNiagaraParameterDefinitionsToolkit* Toolkit) { if (Toolkit->ParameterDefinitionsSource != nullptr) { ToolbarBuilder.BeginSection("Apply"); { ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().Apply, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Apply"), FName(TEXT("ApplyNiagaraEmitter"))); } ToolbarBuilder.EndSection(); } } }
289 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
291 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, this) )
298 Вызывает AddToolbarExtender(ToolbarExtender)
300 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
301 Вызывает AddToolbarExtender(NiagaraEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-387784"></a>

## FNiagaraParameterDefinitionsToolkit::ExtendToolbar::Local::FillToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 273 · function

```
void FNiagaraParameterDefinitionsToolkit::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FNiagaraParameterDefinitionsToolkit * Toolkit)
```

AST · строки 273–286

```
275 Если (Toolkit->ParameterDefinitionsSource != nullptr)
277   Вызывает ToolbarBuilder.BeginSection("Apply")
279   Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().Apply, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Apply"), FName(TEXT("ApplyNiagaraEmitter")))
284   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-387785"></a>

## FNiagaraParameterDefinitionsToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 304 · function

```
void FNiagaraParameterDefinitionsToolkit::SetupCommands()
```

AST · строки 304–310

```
306 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().Apply, FExecuteAction::CreateSP(this, &FNiagaraParameterDefinitionsToolkit::OnApply), FCanExecuteAction::CreateSP(this, &FNiagaraParameterDefinitionsToolkit::OnApplyEnabled))
```

<a id="sym-387786"></a>

## FNiagaraParameterDefinitionsToolkit::OnApply

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 312 · function

```
void FNiagaraParameterDefinitionsToolkit::OnApply()
```

AST · строки 312–351

```
314 Объявляет — const FScopedBusyCursor BusyCursor;
315 Объявляет — const FText LocalizedScriptEditorApply = NSLOCTEXT("UnrealEd", "ToolTip_NiagaraParameterDefinitionsEditorApply", "Apply changes to parameter definitions.");
316 Вызывает GWarn->BeginSlowTask(LocalizedScriptEditorApply, true)
317 Вызывает GWarn->StatusUpdate(1, 1, LocalizedScriptEditorApply)
319 Если (ParameterDefinitionsSource->IsSelected())
321   Вызывает GEditor->GetSelectedObjects()->Deselect(ParameterDefinitionsSource)
324 Вызывает ResetLoaders(ParameterDefinitionsSource->GetOutermost())
326 Вызывает ParameterDefinitionsSource->PreEditChange(nullptr)
328 Записывает в ParameterDefinitionsSource значение (UNiagaraParameterDefinitions*)StaticDuplicateObject(ParameterDefinitionsInstance, ParameterDefinitionsSource->GetOuter(), ParameterDefinitionsSource->GetFName(), RF_AllFlags, ParameterDefinitionsSource->GetClass())
332 Вызывает ParameterDefinitionsSource->SetFlags(RF_Standalone | RF_Public)
335 Вызывает ParameterDefinitionsSource->PostEditChange()
336 Вызывает ParameterDefinitionsSource->NotifyParameterDefinitionsChanged()
339 Если (ParameterDefinitionsInstance->GetChangeIdHash() != LastSyncedDefinitionsChangeIdHash)
341   Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyParameterDefinitionsChanges", "Apply Parameter Definitions Changes"));
342   Объявляет — FRefreshAllScriptsFromExternalChangesArgs Args;
343   Записывает в Args.OriginatingParameterDefinitions значение ParameterDefinitionsSource
344   Вызывает FNiagaraEditorUtilities::RefreshAllScriptsFromExternalChanges(Args)
345   Записывает в LastSyncedDefinitionsChangeIdHash значение ParameterDefinitionsInstance->GetChangeIdHash()
348 Записывает в bEditedParameterDefinitionsHasPendingChanges значение false
349 Вызывает GWarn->EndSlowTask()
350 Вызывает FNiagaraEditorModule::Get().InvalidateCachedScriptAssetData()
```

<a id="sym-387787"></a>

## FNiagaraParameterDefinitionsToolkit::OnApplyEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 353 · function

```
bool FNiagaraParameterDefinitionsToolkit::OnApplyEnabled() const
```

AST · строки 353–356

```
355 Возвращает bEditedParameterDefinitionsHasPendingChanges
```

<a id="sym-387788"></a>

## FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsPropertyFinishedChanging

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 358 · function

```
void FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsPropertyFinishedChanging(const FPropertyChangedEvent & InEvent)
```

Выполняет присваивание bEditedParameterDefinitionsHasPendingChanges из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в bEditedParameterDefinitionsHasPendingChanges значение true
```

<a id="sym-387789"></a>

## FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.cpp, строка 363 · function

```
void FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsChanged()
```

Выполняет присваивание bEditedParameterDefinitionsHasPendingChanges из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–366

```
365 Записывает в bEditedParameterDefinitionsHasPendingChanges значение true
```

<a id="sym-387790"></a>

## FNiagaraParameterDefinitionsToolkit::FNiagaraParameterDefinitionsToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 20 · prototype

```
FNiagaraParameterDefinitionsToolkit::FNiagaraParameterDefinitionsToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387767)

<a id="sym-387791"></a>

## FNiagaraParameterDefinitionsToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 22 · prototype

```
void FNiagaraParameterDefinitionsToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387769)

<a id="sym-387792"></a>

## FNiagaraParameterDefinitionsToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 23 · prototype

```
void FNiagaraParameterDefinitionsToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387770)

<a id="sym-387793"></a>

## FNiagaraParameterDefinitionsToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 26 · prototype

```
void FNiagaraParameterDefinitionsToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraParameterDefinitions * InParameterDefinitions)
```

[Разбор связанной реализации](symbols-0388.md#sym-387771)

Комментарий исходника

```
Edits the specified Niagara Parameter Definitions
```

<a id="sym-387794"></a>

## FNiagaraParameterDefinitionsToolkit::~FNiagaraParameterDefinitionsToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 29 · prototype

```
FNiagaraParameterDefinitionsToolkit::~FNiagaraParameterDefinitionsToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387768)

Комментарий исходника

```
Destructor
```

<a id="sym-387795"></a>

## FNiagaraParameterDefinitionsToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 32 · prototype

```
FName FNiagaraParameterDefinitionsToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387772)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-387796"></a>

## FNiagaraParameterDefinitionsToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 33 · prototype

```
FText FNiagaraParameterDefinitionsToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387773)

<a id="sym-387797"></a>

## FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 34 · prototype

```
FString FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387774)

<a id="sym-387798"></a>

## FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 35 · prototype

```
FLinearColor FNiagaraParameterDefinitionsToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387775)

<a id="sym-387799"></a>

## FNiagaraParameterDefinitionsToolkit::GetSaveableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 40 · prototype

```
void FNiagaraParameterDefinitionsToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387776)

Комментарий исходника

```
~ FAssetEditorToolkit interface
```

<a id="sym-387800"></a>

## FNiagaraParameterDefinitionsToolkit::SaveAsset_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 41 · prototype

```
void FNiagaraParameterDefinitionsToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0388.md#sym-387777)

<a id="sym-387801"></a>

## FNiagaraParameterDefinitionsToolkit::SaveAssetAs_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 42 · prototype

```
void FNiagaraParameterDefinitionsToolkit::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-0388.md#sym-387778)

<a id="sym-387802"></a>

## FNiagaraParameterDefinitionsToolkit::OnRequestClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 43 · prototype

```
bool FNiagaraParameterDefinitionsToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0388.md#sym-387779)

<a id="sym-387803"></a>

## FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterDefinitionsDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 46 · prototype

```
TSharedRef<SDockTab> FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterDefinitionsDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387780)

<a id="sym-387804"></a>

## FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 47 · prototype

```
TSharedRef<SDockTab> FNiagaraParameterDefinitionsToolkit::SpawnTab_ParameterPanel(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387781)

<a id="sym-387805"></a>

## FNiagaraParameterDefinitionsToolkit::SpawnTab_SelectedScriptVarDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 48 · prototype

```
TSharedRef<SDockTab> FNiagaraParameterDefinitionsToolkit::SpawnTab_SelectedScriptVarDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387782)

<a id="sym-387806"></a>

## FNiagaraParameterDefinitionsToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 50 · prototype

```
void FNiagaraParameterDefinitionsToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0388.md#sym-387783)

<a id="sym-387807"></a>

## FNiagaraParameterDefinitionsToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 51 · prototype

```
void FNiagaraParameterDefinitionsToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0388.md#sym-387785)

<a id="sym-387808"></a>

## FNiagaraParameterDefinitionsToolkit::OnApply

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 53 · prototype

```
void FNiagaraParameterDefinitionsToolkit::OnApply()
```

[Разбор связанной реализации](symbols-0388.md#sym-387786)

<a id="sym-387809"></a>

## FNiagaraParameterDefinitionsToolkit::OnApplyEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 54 · prototype

```
bool FNiagaraParameterDefinitionsToolkit::OnApplyEnabled() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387787)

<a id="sym-387810"></a>

## FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsPropertyFinishedChanging

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 56 · prototype

```
void FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsPropertyFinishedChanging(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0388.md#sym-387788)

<a id="sym-387811"></a>

## FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraParameterDefinitionsToolkit.h, строка 57 · prototype

```
void FNiagaraParameterDefinitionsToolkit::OnEditedParameterDefinitionsChanged()
```

[Разбор связанной реализации](symbols-0388.md#sym-387789)

<a id="sym-387812"></a>

## FNiagaraScriptToolkit::FNiagaraScriptToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 69 · function

```
FNiagaraScriptToolkit::FNiagaraScriptToolkit()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-387813"></a>

## FNiagaraScriptToolkit::~FNiagaraScriptToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 73 · function

```
FNiagaraScriptToolkit::~FNiagaraScriptToolkit()
```

AST · строки 73–94

```
76 Если (ParameterPanelViewModel.IsValid())
78   Вызывает ParameterPanelViewModel->Cleanup()
80 Если (ParameterDefinitionsPanelViewModel.IsValid())
82   Вызывает ParameterDefinitionsPanelViewModel->Cleanup()
85 Вызывает ParametersHierarchyViewModel->Finalize()
86 Записывает в ParametersHierarchyViewModel значение nullptr
88 Вызывает EditedNiagaraScript.Script->OnVMScriptCompiled().RemoveAll(this)
89 Вызывает ScriptViewModel->GetGraphViewModel()->GetGraph()->RemoveOnGraphNeedsRecompileHandler(OnEditedScriptGraphChangedHandle)
91 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
92 Вызывает NiagaraEditorModule.GetOnScriptToolkitsShouldFocusGraphElement().RemoveAll(this)
93 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-387814"></a>

## FNiagaraScriptToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 96 · function

```
void FNiagaraScriptToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 96–153

```
98 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_NiagaraEditor", "Niagara"))
100 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
102 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
104 Вызывает InTabManager->RegisterTabSpawner(NodeGraphTabId, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabNodeGraph)) .SetDisplayName( LOCTEXT("NodeGraph", "Node Graph") ) .SetGroup(WorkspaceMenuCategoryRef) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
109 Вызывает InTabManager->RegisterTabSpawner(ScriptDetailsTabId, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabScriptDetails)) .SetDisplayName(LOCTEXT("ScriptDetailsTab", "Script Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
115 Вызывает InTabManager->RegisterTabSpawner(SelectedDetailsTabId, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabSelectedDetails)) .SetDisplayName(LOCTEXT("SelectedDetailsTab", "Selected Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
120 Вызывает InTabManager->RegisterTabSpawner(ParametersTabId, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabScriptParameters)) .SetDisplayName(LOCTEXT("ParametersTab", "Parameters")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Parameters"))
125 Вызывает InTabManager->RegisterTabSpawner(InputPreviewTabId, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabInputsPreview)) .SetDisplayName(LOCTEXT("InputPreviewParametersTab", "Input Preview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Parameters"))
130 Вызывает InTabManager->RegisterTabSpawner(HierarchyEditor_ParametersTabId, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabHierarchyEditor)) .SetDisplayName(LOCTEXT("HierarchyEditorTab", "Hierarchy Editor")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Parameters"))
139 Вызывает InTabManager->RegisterTabSpawner(StatsTabId, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabStats)) .SetDisplayName(LOCTEXT("StatsTab", "Stats")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
144 Вызывает InTabManager->RegisterTabSpawner(MessageLogTabID, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabMessageLog)) .SetDisplayName(LOCTEXT("NiagaraMessageLogTab", "Niagara Message Log")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Log"))
149 Вызывает InTabManager->RegisterTabSpawner(VersioningTabID, FOnSpawnTab::CreateSP(this, &FNiagaraScriptToolkit::SpawnTabVersioning)) .SetDisplayName(LOCTEXT("VersioningTab", "Versioning")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"))
```

<a id="sym-387815"></a>

## FNiagaraScriptToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 155 · function

```
void FNiagaraScriptToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 155–168

```
157 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
159 Вызывает InTabManager->UnregisterTabSpawner(NodeGraphTabId)
160 Вызывает InTabManager->UnregisterTabSpawner(ScriptDetailsTabId)
161 Вызывает InTabManager->UnregisterTabSpawner(SelectedDetailsTabId)
162 Вызывает InTabManager->UnregisterTabSpawner(ParametersTabId)
163 Вызывает InTabManager->UnregisterTabSpawner(InputPreviewTabId)
166 Вызывает InTabManager->UnregisterTabSpawner(StatsTabId)
167 Вызывает InTabManager->UnregisterTabSpawner(VersioningTabID)
```

<a id="sym-387816"></a>

## FNiagaraScriptToolkit::GetGraphEditorDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 170 · function

```
FText FNiagaraScriptToolkit::GetGraphEditorDisplayName() const
```

AST · строки 170–193

```
173 Объявляет — FText DisplayName = LOCTEXT("NiagaraScriptDisplayName", "Niagara Script");
174 Если (EditedNiagaraScript.Script->GetUsage() == ENiagaraScriptUsage::Function)
176   Записывает в DisplayName значение UAssetDefinition_NiagaraScript::FunctionScriptNameText
178 Иначе
178   Если (EditedNiagaraScript.Script->GetUsage() == ENiagaraScriptUsage::Module)
180     Записывает в DisplayName значение UAssetDefinition_NiagaraScript::ModuleScriptNameText
182   Иначе
182     Если (EditedNiagaraScript.Script->GetUsage() == ENiagaraScriptUsage::DynamicInput)
184       Записывает в DisplayName значение UAssetDefinition_NiagaraScript::DynamicInputScriptNameText
187 Объявляет — FVersionedNiagaraScriptData* ScriptData = EditedNiagaraScript.Script->GetScriptData(EditedNiagaraScript.Version);
188 Если (EditedNiagaraScript.Script->IsVersioningEnabled() && ScriptData)
190   Записывает в DisplayName значение FText::Format(FText::FromString("{0} - Version {1}.{2}"), DisplayName, ScriptData->Version.MajorVersion, ScriptData->Version.MinorVersion)
192 Возвращает DisplayName
```

<a id="sym-387817"></a>

## FNiagaraScriptToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 195 · function

```
void FNiagaraScriptToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraScript * InputScript)
```

AST · строки 195–342

```
197 Вызывает check(InputScript != NULL)
198 Объявляет — FGuid ScriptVersion = InputScript->IsVersioningEnabled() && InputScript->VersionToOpenInEditor.IsValid() ? InputScript->VersionToOpenInEditor : InputScript->GetExposedVersion().VersionGuid;
199 Записывает в OriginalNiagaraScript.Script значение InputScript
200 Записывает в OriginalNiagaraScript.Version значение ScriptVersion
202 Записывает в EditedNiagaraScript.Script значение (UNiagaraScript*)StaticDuplicateObject(InputScript, GetTransientPackage(), NAME_None, ~RF_Standalone, UNiagaraScript::StaticClass())
203 Вызывает EditedNiagaraScript.Script->OnVMScriptCompiled().AddSP(this, &FNiagaraScriptToolkit::OnVMScriptCompiled)
204 Записывает в EditedNiagaraScript.Version значение ScriptVersion
206 Объявляет — const FGuid MessageLogGuidKey = FGuid::NewGuid();
207 Записывает в NiagaraMessageLogViewModel значение MakeShared<FNiagaraMessageLogViewModel>(GetNiagaraScriptMessageLogName(EditedNiagaraScript), MessageLogGuidKey, NiagaraMessageLog)
209 Объявляет — bool bIsForDataProcessingOnly = false;
210 Записывает в ScriptViewModel значение MakeShareable(new FNiagaraStandaloneScriptViewModel(GetGraphEditorDisplayName(), ENiagaraParameterEditMode::EditAll, NiagaraMessageLogViewModel, MessageLogGuidKey, bIsForDataProcessingOnly))
211 Вызывает ScriptViewModel->Initialize(EditedNiagaraScript, OriginalNiagaraScript)
213 Записывает в ParametersHierarchyViewModel значение NewObject<UNiagaraScriptParametersHierarchyViewModel>()
214 Вызывает ParametersHierarchyViewModel->Initialize(ScriptViewModel.ToSharedRef())
215 Вызывает ParametersHierarchyViewModel->GetOnHierarchyChangedDelegate().AddSP(this, &FNiagaraScriptToolkit::OnHierarchyChanged)
217 Записывает в ParameterPanelViewModel значение MakeShareable(new FNiagaraScriptToolkitParameterPanelViewModel(ScriptViewModel))
218 Записывает в ParameterDefinitionsPanelViewModel значение MakeShareable(new FNiagaraScriptToolkitParameterDefinitionsPanelViewModel(ScriptViewModel))
220 Объявляет — FScriptToolkitUIContext UIContext = FScriptToolkitUIContext( FSimpleDelegate::CreateSP(ParameterPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh), FSimpleDelegate::CreateSP(ParameterDefinitionsPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh), FSimpleDelegate::CreateRaw(this, &FNiagaraScriptToolkit::RefreshDetailsPanel) );
225 Вызывает ParameterPanelViewModel->Init(UIContext)
226 Вызывает ParameterDefinitionsPanelViewModel->Init(UIContext)
228 Записывает в OnEditedScriptGraphChangedHandle значение ScriptViewModel->GetGraphViewModel()->GetGraph()->AddOnGraphNeedsRecompileHandler( FOnGraphChanged::FDelegate::CreateRaw(this, &FNiagaraScriptToolkit::OnEditedScriptGraphChanged))
231 Записывает в DetailsScriptSelection значение MakeShareable(new FNiagaraObjectSelection())
232 Вызывает DetailsScriptSelection->SetSelectedObject(EditedNiagaraScript.Script, &EditedNiagaraScript.Version)
234 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
235 Объявляет — FMessageLogInitializationOptions LogOptions;
237 Записывает в LogOptions.bShowPages значение false
238 Записывает в LogOptions.bShowFilters значение false
239 Записывает в LogOptions.bAllowClear значение false
240 Записывает в LogOptions.MaxPageCount значение 1
241 Записывает в StatsListing значение MessageLogModule.CreateLogListing("MaterialEditorStats", LogOptions)
242 Записывает в Stats значение MessageLogModule.CreateLogListingWidget(StatsListing.ToSharedRef())
244 Записывает в VersionMetadata значение NewObject<UNiagaraVersionMetaData>(InputScript, "VersionMetadata", RF_Transient)
245 Вызывает SAssignNew(VersionsWidget, SNiagaraScriptVersionWidget, EditedNiagaraScript.Script, VersionMetadata, InputScript->GetOutermost()->GetName()) .OnChangeToVersion(this, &FNiagaraScriptToolkit::SwitchToVersion) .OnVersionDataChanged_Lambda([this](const FPropertyChangedEvent* PropertyChangedEvent, FGuid SelectedVersion) { if (UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(EditedNiagaraScript.Script->GetSource(EditedNiagaraScript.Version))) { ScriptSource->NodeGraph->NotifyGraphChanged(); } static FProperty* VersionProperty = FindFProperty<FProperty>(UNiagaraScript::StaticClass(), FName("VersionData")); FPropertyChangedEvent ChangeEvent = PropertyChangedEvent ? *PropertyChangedEvent : FPropertyChangedEvent(VersionProperty); EditedNiagaraScript.Script->PostEditChangeVersionedProperty(ChangeEvent, SelectedVersion); })
259 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_Niagara_Layout_v13") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ScriptDetailsTabId, ETabState::OpenedTab) ->SetForegroundTab(ScriptDetailsTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(ParametersTabId, ETabState::OpenedTab) ->AddTab(InputPreviewTabId, ETabState::OpenedTab) ->SetForegroundTab(InputPreviewTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->AddTab(StatsTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.8f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(NodeGraphTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(MessageLogTabID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->AddTab(SelectedDetailsTabId, ETabState::OpenedTab) ) ) );
317 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
318 Объявляет — const bool bCreateDefaultToolbar = true;
319 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FNiagaraEditorModule::NiagaraEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InputScript )
321 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>( "NiagaraEditor" );
322 Вызывает AddMenuExtender(NiagaraEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
323 Вызывает NiagaraEditorModule.GetOnScriptToolkitsShouldFocusGraphElement().AddSP(this, &FNiagaraScriptToolkit::FocusGraphElementIfSameScriptID)
325 Вызывает SetupCommands()
326 Вызывает ExtendToolbar()
327 Вызывает RegenerateMenusAndToolbars()
329 Вызывает UpdateModuleStats()
339 Записывает в bChangesDiscarded значение false
341 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-387818"></a>

## FNiagaraScriptToolkit::Initialize::__anona7d63d5f0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 248 · function

```
FNiagaraScriptToolkit::Initialize::__anona7d63d5f0102(const FPropertyChangedEvent* PropertyChangedEvent, FGuid SelectedVersion)
```

Лямбда AST · строки 248–257

```
247 Захват лямбды — [this]
249 Если (UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(EditedNiagaraScript.Script->GetSource(EditedNiagaraScript.Version)))
251   Вызывает ScriptSource->NodeGraph->NotifyGraphChanged()
254 Объявляет — static FProperty* VersionProperty = FindFProperty<FProperty>(UNiagaraScript::StaticClass(), FName("VersionData"));
255 Объявляет — FPropertyChangedEvent ChangeEvent = PropertyChangedEvent ? *PropertyChangedEvent : FPropertyChangedEvent(VersionProperty);
256 Вызывает EditedNiagaraScript.Script->PostEditChangeVersionedProperty(ChangeEvent, SelectedVersion)
```

<a id="sym-387819"></a>

## FNiagaraScriptToolkit::InitViewWithVersionedData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 344 · function

```
void FNiagaraScriptToolkit::InitViewWithVersionedData()
```

AST · строки 344–406

```
347 Вызывает ScriptViewModel->GetGraphViewModel()->GetGraph()->RemoveOnGraphNeedsRecompileHandler(OnEditedScriptGraphChangedHandle)
350 Объявляет — const FSimpleDelegate RefreshParameterPanelDelegate = ParameterPanelViewModel.IsValid() ? FSimpleDelegate::CreateSP(ParameterPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh) : FSimpleDelegate();
351 Объявляет — const FSimpleDelegate RefreshParameterDefinitionsPanelDelegate = ParameterDefinitionsPanelViewModel.IsValid() ? FSimpleDelegate::CreateSP(ParameterDefinitionsPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh) : FSimpleDelegate();
352 Объявляет — const FSimpleDelegate RefreshDetailsPanelDelegate = FSimpleDelegate::CreateRaw(this, &FNiagaraScriptToolkit::RefreshDetailsPanel);
353 Объявляет — FScriptToolkitUIContext UIContext = FScriptToolkitUIContext( RefreshParameterPanelDelegate, RefreshParameterDefinitionsPanelDelegate, RefreshDetailsPanelDelegate );
360 Если (InputPreviewPanel)
362   Вызывает InputPreviewPanel->RemoveDelegates()
365 Вызывает ScriptViewModel->Initialize(EditedNiagaraScript, OriginalNiagaraScript)
366 Вызывает ScriptViewModel->GetGraphViewModel()->SetDisplayName(GetGraphEditorDisplayName())
367 Если (ParameterPanelViewModel)
369   Вызывает ParameterPanelViewModel->Init(UIContext)
370   Вызывает ParameterPanelViewModel->RefreshNextTick()
372 Если (ParameterDefinitionsPanelViewModel)
374   Вызывает ParameterDefinitionsPanelViewModel->Init(UIContext)
375   Вызывает ParameterDefinitionsPanelViewModel->RefreshNextTick()
377 Вызывает DetailsScriptSelection->SetSelectedObject(EditedNiagaraScript.Script, &EditedNiagaraScript.Version)
378 Если (NiagaraScriptGraphWidget)
380   Вызывает NiagaraScriptGraphWidget->UpdateViewModel(ScriptViewModel->GetGraphViewModel())
381   Вызывает NiagaraScriptGraphWidget->RecreateGraphWidget()
383 Если (DetailsView)
385   Вызывает DetailsView->SetObjects(DetailsScriptSelection->GetSelectedObjectsResolved().Array(), true)
388 Если (ParametersHierarchyViewModel)
390   Вызывает ParametersHierarchyViewModel->Finalize()
391   Вызывает ParametersHierarchyViewModel->Initialize(ScriptViewModel.ToSharedRef())
394 Если (InputPreviewPanel)
396   Вызывает InputPreviewPanel->SetupDelegates()
397   Вызывает InputPreviewPanel->Refresh()
401 Записывает в OnEditedScriptGraphChangedHandle значение ScriptViewModel->GetGraphViewModel()->GetGraph()->AddOnGraphNeedsRecompileHandler( FOnGraphChanged::FDelegate::CreateRaw(this, &FNiagaraScriptToolkit::OnEditedScriptGraphChanged))
404 Вызывает RegenerateMenusAndToolbars()
405 Вызывает UpdateModuleStats()
```

<a id="sym-387820"></a>

## FNiagaraScriptToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 408 · function

```
FName FNiagaraScriptToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "NiagaraScriptEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает FName("NiagaraScriptEditor")
```

<a id="sym-387821"></a>

## FNiagaraScriptToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 413 · function

```
FText FNiagaraScriptToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Niagara Script Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает LOCTEXT("AppLabel", "Niagara Script Editor")
```

<a id="sym-387822"></a>

## FNiagaraScriptToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 418 · function

```
FString FNiagaraScriptToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 418–421

```
420 Возвращает LOCTEXT("WorldCentricTabPrefix", "Niagara Script").ToString()
```

<a id="sym-387823"></a>

## FNiagaraScriptToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 424 · function

```
FLinearColor FNiagaraScriptToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 424–427

```
426 Возвращает FNiagaraEditorModule::WorldCentricTabColorScale
```

<a id="sym-387824"></a>

## FNiagaraScriptToolkit::SpawnTabNodeGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 429 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabNodeGraph(const FSpawnTabArgs & Args)
```

AST · строки 429–448

```
431 Вызывает checkf(Args.GetTabId().TabType == NodeGraphTabId, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
432 Вызывает checkf(ScriptViewModel.IsValid(), TEXT("NiagaraScriptToolkit - Script editor view model is invalid"))
434 Возвращает SNew(SDockTab) [ SAssignNew(NiagaraScriptGraphWidget, SNiagaraScriptGraph, ScriptViewModel->GetGraphViewModel(), FAssetData(OriginalNiagaraScript.Script)) .GraphTitle(LOCTEXT("SpawnGraphTitle", "Script")) .IsEditable(TAttribute<bool>::CreateSPLambda(this, [this]() { return GetOpenMethod() == EAssetOpenMethod::Edit; })) .DisplayAsReadOnly(TAttribute<bool>::CreateSPLambda(this, [this]() { return GetOpenMethod() == EAssetOpenMethod::View; })) ]
```

<a id="sym-387825"></a>

## FNiagaraScriptToolkit::SpawnTabNodeGraph::__anona7d63d5f0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 440 · function

```
FNiagaraScriptToolkit::SpawnTabNodeGraph::__anona7d63d5f0202()
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [this]
441 Возвращает GetOpenMethod() == EAssetOpenMethod::Edit
```

<a id="sym-387826"></a>

## FNiagaraScriptToolkit::SpawnTabNodeGraph::__anona7d63d5f0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 444 · function

```
FNiagaraScriptToolkit::SpawnTabNodeGraph::__anona7d63d5f0302()
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [this]
445 Возвращает GetOpenMethod() == EAssetOpenMethod::View
```

<a id="sym-387827"></a>

## FNiagaraScriptToolkit::OnEditedScriptPropertyFinishedChanging

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 450 · function

```
void FNiagaraScriptToolkit::OnEditedScriptPropertyFinishedChanging(const FPropertyChangedEvent & InEvent)
```

AST · строки 450–484

```
454 Если (InEvent.Property != nullptr && InEvent.Property->GetName().Equals(TEXT("Usage")))
456   Если (EditedNiagaraScript.Script && EditedNiagaraScript.Script->GetSource(EditedNiagaraScript.Version))
458     Объявляет — UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(EditedNiagaraScript.Script->GetSource(EditedNiagaraScript.Version));
459     Если (ScriptSource != nullptr)
461       Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
462       Вызывает ScriptSource->NodeGraph->FindOutputNodes(OutputNodes)
464       Объявляет — bool bChanged = false;
465       Перебор — for (UNiagaraNodeOutput* Output : OutputNodes)
467         Если (Output->GetUsage() != EditedNiagaraScript.Script->GetUsage())
469           Вызывает Output->Modify()
470           Вызывает Output->SetUsage(EditedNiagaraScript.Script->GetUsage())
471           Записывает в bChanged значение true
475       Если (bChanged)
477         Вызывает ScriptSource->NodeGraph->NotifyGraphChanged()
483 Вызывает PromptVersioningWarning()
```

<a id="sym-387828"></a>

## FNiagaraScriptToolkit::OnVMScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 486 · function

```
void FNiagaraScriptToolkit::OnVMScriptCompiled(UNiagaraScript *,const FGuid &)
```

AST · строки 486–497

```
488 Вызывает UpdateModuleStats()
489 Если (ParameterPanelViewModel.IsValid())
491   Вызывает ParameterPanelViewModel->Refresh()
493 Если (SelectedDetailsWidget.IsValid())
495   Вызывает SelectedDetailsWidget->SelectedObjectsChanged()
```

<a id="sym-387829"></a>

## FNiagaraScriptToolkit::OnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 499 · function

```
void FNiagaraScriptToolkit::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

AST · строки 499–502

```
501 Вызывает ScriptViewModel->GetStandaloneScript().GetScriptData()->GetSource()->MarkNotSynchronized("Input Hierarchy Changed")
```

<a id="sym-387830"></a>

## FNiagaraScriptToolkit::SpawnTabScriptDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 504 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabScriptDetails(const FSpawnTabArgs & Args)
```

AST · строки 504–531

```
506 Вызывает checkf(Args.GetTabId().TabType == ScriptDetailsTabId, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
507 Вызывает checkf(ScriptViewModel.IsValid(), TEXT("NiagaraScriptToolkit - Script editor view model is invalid"))
509 Объявляет — TWeakPtr<FNiagaraScriptViewModel> ScriptViewModelWeakPtr = ScriptViewModel;
511 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
512 Объявляет — FDetailsViewArgs DetailsViewArgs;
513 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
514 Записывает в DetailsViewArgs.bHideSelectionTip значение true
515 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
517 Вызывает DetailsView->OnFinishedChangingProperties().AddRaw(this, &FNiagaraScriptToolkit::OnEditedScriptPropertyFinishedChanging)
518 Вызывает DetailsView->SetObjects(DetailsScriptSelection->GetSelectedObjectsResolved().Array())
520 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([this] { return GetOpenMethod() == EAssetOpenMethod::Edit; }))
525 Возвращает SNew(SDockTab) .Label(LOCTEXT("ScriptDetailsTabLabel", "Script Details")) .TabColorScale(GetTabColorScale()) [ DetailsView.ToSharedRef() ]
```

<a id="sym-387831"></a>

## FNiagaraScriptToolkit::SpawnTabScriptDetails::__anona7d63d5f0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 521 · function

```
FNiagaraScriptToolkit::SpawnTabScriptDetails::__anona7d63d5f0402
```

Лямбда AST · строки 521–523

```
520 Захват лямбды — [this]
522 Возвращает GetOpenMethod() == EAssetOpenMethod::Edit
```

<a id="sym-387832"></a>

## FNiagaraScriptToolkit::SpawnTabSelectedDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 533 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabSelectedDetails(const FSpawnTabArgs & Args)
```

AST · строки 533–544

```
535 Вызывает checkf(Args.GetTabId().TabType == SelectedDetailsTabId, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
536 Вызывает checkf(ScriptViewModel.IsValid(), TEXT("NiagaraScriptToolkit - Script editor view model is invalid"))
538 Возвращает SNew(SDockTab) .Label(LOCTEXT("SelectedDetailsTabLabel", "Selected Details")) .TabColorScale(GetTabColorScale()) [ SAssignNew(SelectedDetailsWidget, SNiagaraSelectedObjectsDetails, ScriptViewModel->GetGraphViewModel()->GetNodeSelection(), ScriptViewModel->GetVariableSelection()) ]
```

<a id="sym-387833"></a>

## FNiagaraScriptToolkit::SpawnTabScriptParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 546 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabScriptParameters(const FSpawnTabArgs & Args)
```

AST · строки 546–567

```
548 Вызывает checkf(Args.GetTabId().TabType == ParametersTabId, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
550 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SNiagaraParameterPanel, ParameterPanelViewModel, GetToolkitCommands()) .SearchAdjacentWidget() [ SNew(SButton) .OnClicked(this, &FNiagaraScriptToolkit::SummonHierarchyEditor) .ButtonStyle(FAppStyle::Get(), "RoundButton") [ SNew(STextBlock) .Text(LOCTEXT("EditHierarchy_ScriptInputs", "Edit Input Hierarchy")) ] ] ];
566 Возвращает SpawnedTab
```

<a id="sym-387834"></a>

## FNiagaraScriptToolkit::SpawnTabInputsPreview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 569 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabInputsPreview(const FSpawnTabArgs & Args)
```

AST · строки 569–590

```
571 Вызывает checkf(Args.GetTabId().TabType == InputPreviewTabId, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
573 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .OnClicked(this, &FNiagaraScriptToolkit::SummonParametersEditor) ] + SVerticalBox::Slot() [ SAssignNew(InputPreviewPanel, SNiagaraScriptInputPreviewPanel, FNiagaraScriptToolkit::SharedThis(this), ScriptViewModel->GetVariableSelection()) ] ];
589 Возвращает SpawnedTab
```

<a id="sym-387835"></a>

## FNiagaraScriptToolkit::SpawnTabParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 592 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabParameterDefinitions(const FSpawnTabArgs & Args)
```

AST · строки 592–603

```
594 Вызывает checkf(Args.GetTabId().TabType == ParameterDefinitionsTabId, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
596 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SNiagaraParameterDefinitionsPanel, ParameterDefinitionsPanelViewModel, GetToolkitCommands()) ];
602 Возвращает SpawnedTab
```

<a id="sym-387836"></a>

## FNiagaraScriptToolkit::SpawnTabStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 605 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabStats(const FSpawnTabArgs & Args)
```

AST · строки 605–620

```
607 Вызывает check(Args.GetTabId() == StatsTabId)
609 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("ModuleStatsTitle", "Stats")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ModuleStats"))) [ Stats.ToSharedRef() ] ];
619 Возвращает SpawnedTab
```

<a id="sym-387837"></a>

## FNiagaraScriptToolkit::SpawnTabHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 622 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabHierarchyEditor(const FSpawnTabArgs & Args)
```

AST · строки 622–639

```
624 Вызывает check(Args.GetTabId().TabType == HierarchyEditor_ParametersTabId)
626 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("UserParametersHierarchyTitle", "Parameters Editor")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("UserParameters"))) [ SNew(SDataHierarchyEditor, ParametersHierarchyViewModel) .OnGenerateRowContentWidget_Static(&FNiagaraEditorUtilities::HierarchyEditor::Scripts::GenerateRowContentForScriptParameterHierarchyEditor) //.OnGenerateCustomDetailsPanelNameWidget_Static(&GenerateCustomDetailsPanelNameWidgetForUserParameterEditor) ] ];
638 Возвращает SpawnedTab
```

<a id="sym-387838"></a>

## FNiagaraScriptToolkit::SpawnTabVersioning

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 641 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabVersioning(const FSpawnTabArgs & Args)
```

AST · строки 641–656

```
643 Вызывает check(Args.GetTabId() == VersioningTabID)
645 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("ModuleVersioningTitle", "Versioning")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ModuleStats"))) [ VersionsWidget.ToSharedRef() ] ];
655 Возвращает SpawnedTab
```

<a id="sym-387839"></a>

## FNiagaraScriptToolkit::SpawnTabMessageLog

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 658 · function

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabMessageLog(const FSpawnTabArgs & Args)
```

AST · строки 658–673

```
660 Вызывает check(Args.GetTabId().TabType == MessageLogTabID)
662 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("NiagaraMessageLogTitle", "Niagara Log")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("NiagaraLog"))) [ NiagaraMessageLog.ToSharedRef() ] ];
672 Возвращает SpawnedTab
```

<a id="sym-387840"></a>

## FNiagaraScriptToolkit::SummonParametersEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 675 · function

```
FReply FNiagaraScriptToolkit::SummonParametersEditor()
```

AST · строки 675–685

```
677 Объявляет — TSharedPtr<SDockTab> DockTab = TabManager->TryInvokeTab(HierarchyEditor_ParametersTabId);
679 Если (DockTab)
681   Вызывает DockTab->FlashTab()
684 Возвращает FReply::Handled()
```

<a id="sym-387841"></a>

## FNiagaraScriptToolkit::GenerateVersioningDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 687 · function

```
TSharedRef<SWidget> FNiagaraScriptToolkit::GenerateVersioningDropdownMenu(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 687–704

```
689 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
690 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
692 Объявляет — TArray<FNiagaraAssetVersion> AssetVersions = EditedNiagaraScript.Script->GetAllAvailableVersions();
693 Перебор — for (FNiagaraAssetVersion& Version : AssetVersions)
695   Объявляет — FText Tooltip = LOCTEXT("NiagaraSelectVersion", "Select this version to edit in the module editor");
696   Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &FNiagaraScriptToolkit::SwitchToVersion, Version.VersionGuid), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraScriptToolkit::IsVersionSelected, Version));
699   Объявляет — TAttribute<FText> Label = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraScriptToolkit::GetVersionMenuLabel, Version));
700   Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
703 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-387842"></a>

## FNiagaraScriptToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 706 · function

```
void FNiagaraScriptToolkit::SetupCommands()
```

AST · строки 706–724

```
708 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().Apply, FExecuteAction::CreateSP(this, &FNiagaraScriptToolkit::OnApply), FCanExecuteAction::CreateSP(this, &FNiagaraScriptToolkit::OnApplyEnabled))
712 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().Compile, FExecuteAction::CreateRaw(this, &FNiagaraScriptToolkit::CompileScript, false))
715 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().RefreshNodes, FExecuteAction::CreateRaw(this, &FNiagaraScriptToolkit::RefreshNodes))
718 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ModuleVersioning, FExecuteAction::CreateSP(this, &FNiagaraScriptToolkit::ManageVersions))
721 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().FindInCurrentView, FExecuteAction::CreateRaw(this, &FNiagaraScriptToolkit::FindInCurrentView))
```

<a id="sym-387843"></a>

## FNiagaraScriptToolkit::GetNiagaraScriptMessageLogName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 726 · function

```
const FName FNiagaraScriptToolkit::GetNiagaraScriptMessageLogName(FVersionedNiagaraScript InScript) const
```

AST · строки 726–731

```
728 Вызывает checkf(InScript.Script, TEXT("Tried to get MessageLog name for NiagaraScript but InScript was null!"))
729 Объявляет — FName LogListingName = *FString::Printf(TEXT("%s_%s_MessageLog"), *InScript.Script->GetBaseChangeID(InScript.Version).ToString(), *InScript.Script->GetName());
730 Возвращает LogListingName
```

<a id="sym-387844"></a>

## GetNiagaraScriptToolkitFromMenuContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 733 · function

```
TSharedPtr<FNiagaraScriptToolkit> GetNiagaraScriptToolkitFromMenuContext(UAssetEditorToolkitMenuContext * InContext)
```

AST · строки 733–748

```
735 Если (InContext)
737   Если (TSharedPtr<FAssetEditorToolkit> Toolkit = InContext->Toolkit.Pin())
740     Если (Toolkit->GetToolkitFName() == TEXT("NiagaraScriptEditor"))
742       Возвращает StaticCastSharedPtr<FNiagaraScriptToolkit>(Toolkit)
747 Возвращает nullptr
```

<a id="sym-387845"></a>

## FNiagaraScriptToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 750 · function

```
void FNiagaraScriptToolkit::ExtendToolbar()
```

AST · строки 750–817

```
752 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("AssetEditor.NiagaraScriptEditor.ToolBar");
755 Объявляет — FToolMenuSection& ScriptAssetSection = Menu->AddSection("ScriptAsset");
757 Записывает в ScriptAssetSection.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
758 Вызывает ScriptAssetSection.AddDynamicEntry("ScriptAssetDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if(TSharedPtr<FNiagaraScriptToolkit> NiagaraScriptToolkit = GetNiagaraScriptToolkitFromMenuContext(InSection.FindContext<UAssetEditorToolkitMenuContext>())) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().Apply, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.Apply"))); InSection.AddDynamicEntry("CompileDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { if(TSharedPtr<FNiagaraScriptToolkit> NiagaraScriptToolkit = GetNiagaraScriptToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>())) { DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().Compile, TAttribute<FText>(), TAttribute<FText>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetCompileStatusTooltip), TAttribute<FSlateIcon>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetCompileStatusImage))); DynamicSection.AddEntry(FToolMenuEntry::InitComboButton("CompileOptions", FUIAction(), FNewToolMenuChoice(FOnGetContent::CreateRaw(NiagaraScriptToolkit.Get(), &FNiagaraScriptToolkit::GenerateCompileMenuContent)), LOCTEXT("CompileCombo_Label", "Compile options"), LOCTEXT("CompileComboToolTip", "Compile options menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Build"), true )); } })); InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().RefreshNodes, TAttribute<FText>(), TAttribute<FText>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetRefreshStatusTooltip), TAttribute<FSlateIcon>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetRefreshStatusImage))); } }))
793 Объявляет — FToolMenuSection& VersioningSection = Menu->AddSection("Versioning");
795 Вызывает VersioningSection.AddDynamicEntry("VersioningDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if(TSharedPtr<FNiagaraScriptToolkit> NiagaraScriptToolkit = GetNiagaraScriptToolkitFromMenuContext(InSection.FindContext<UAssetEditorToolkitMenuContext>())) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().ModuleVersioning, TAttribute<FText>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetVersionButtonLabel), LOCTEXT("NiagaraShowModuleVersionsTooltip", "Manage different versions of this module script."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"))); FUIAction DropdownAction; DropdownAction.IsActionVisibleDelegate = FIsActionButtonVisible::CreateLambda([WeakNiagaraScriptToolkit = NiagaraScriptToolkit.ToWeakPtr()]() { return WeakNiagaraScriptToolkit.IsValid() ? WeakNiagaraScriptToolkit.Pin()->EditedNiagaraScript.Script->GetAllAvailableVersions().Num() > 1 : false; }); InSection.AddEntry(FToolMenuEntry::InitComboButton("VersionOptions", DropdownAction, FOnGetContent::CreateSP(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GenerateVersioningDropdownMenu, NiagaraScriptToolkit->GetToolkitCommands()), TAttribute<FText>(), LOCTEXT("NiagaraShowVersions_ToolTip", "Select version to edit"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"), true )); } }))
```

<a id="sym-387846"></a>

## FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 759 · function

```
FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0502(FToolMenuSection& InSection)
```

Лямбда AST · строки 759–791

```
758 Захват лямбды — []
760 Если (TSharedPtr<FNiagaraScriptToolkit> NiagaraScriptToolkit = GetNiagaraScriptToolkitFromMenuContext(InSection.FindContext<UAssetEditorToolkitMenuContext>()))
762   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().Apply, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.Apply")))
766   Вызывает InSection.AddDynamicEntry("CompileDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { if(TSharedPtr<FNiagaraScriptToolkit> NiagaraScriptToolkit = GetNiagaraScriptToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>())) { DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().Compile, TAttribute<FText>(), TAttribute<FText>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetCompileStatusTooltip), TAttribute<FSlateIcon>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetCompileStatusImage))); DynamicSection.AddEntry(FToolMenuEntry::InitComboButton("CompileOptions", FUIAction(), FNewToolMenuChoice(FOnGetContent::CreateRaw(NiagaraScriptToolkit.Get(), &FNiagaraScriptToolkit::GenerateCompileMenuContent)), LOCTEXT("CompileCombo_Label", "Compile options"), LOCTEXT("CompileComboToolTip", "Compile options menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Build"), true )); } }))
786   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().RefreshNodes, TAttribute<FText>(), TAttribute<FText>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetRefreshStatusTooltip), TAttribute<FSlateIcon>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetRefreshStatusImage)))
```

<a id="sym-387847"></a>

## FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0502::__anona7d63d5f0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 767 · function

```
FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0502::__anona7d63d5f0602(FToolMenuSection& DynamicSection)
```

Лямбда AST · строки 767–784

```
766 Захват лямбды — []
768 Если (TSharedPtr<FNiagaraScriptToolkit> NiagaraScriptToolkit = GetNiagaraScriptToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>()))
770   Вызывает DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().Compile, TAttribute<FText>(), TAttribute<FText>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetCompileStatusTooltip), TAttribute<FSlateIcon>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetCompileStatusImage)))
775   Вызывает DynamicSection.AddEntry(FToolMenuEntry::InitComboButton("CompileOptions", FUIAction(), FNewToolMenuChoice(FOnGetContent::CreateRaw(NiagaraScriptToolkit.Get(), &FNiagaraScriptToolkit::GenerateCompileMenuContent)), LOCTEXT("CompileCombo_Label", "Compile options"), LOCTEXT("CompileComboToolTip", "Compile options menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Build"), true ))
```

<a id="sym-387848"></a>

## FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 796 · function

```
FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0702(FToolMenuSection& InSection)
```

Лямбда AST · строки 796–815

```
795 Захват лямбды — []
797 Если (TSharedPtr<FNiagaraScriptToolkit> NiagaraScriptToolkit = GetNiagaraScriptToolkitFromMenuContext(InSection.FindContext<UAssetEditorToolkitMenuContext>()))
799   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FNiagaraEditorCommands::Get().ModuleVersioning, TAttribute<FText>(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GetVersionButtonLabel), LOCTEXT("NiagaraShowModuleVersionsTooltip", "Manage different versions of this module script."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions")))
804   Объявляет — FUIAction DropdownAction;
805   Записывает в DropdownAction.IsActionVisibleDelegate значение FIsActionButtonVisible::CreateLambda([WeakNiagaraScriptToolkit = NiagaraScriptToolkit.ToWeakPtr()]() { return WeakNiagaraScriptToolkit.IsValid() ? WeakNiagaraScriptToolkit.Pin()->EditedNiagaraScript.Script->GetAllAvailableVersions().Num() > 1 : false; })
807   Вызывает InSection.AddEntry(FToolMenuEntry::InitComboButton("VersionOptions", DropdownAction, FOnGetContent::CreateSP(NiagaraScriptToolkit.ToSharedRef(), &FNiagaraScriptToolkit::GenerateVersioningDropdownMenu, NiagaraScriptToolkit->GetToolkitCommands()), TAttribute<FText>(), LOCTEXT("NiagaraShowVersions_ToolTip", "Select version to edit"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"), true ))
```

<a id="sym-387849"></a>

## FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0702::__anona7d63d5f0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 805 · function

```
FNiagaraScriptToolkit::ExtendToolbar::__anona7d63d5f0702::__anona7d63d5f0802()
```

Лямбда AST · строки 805–805

```
805 Захват лямбды — [WeakNiagaraScriptToolkit = NiagaraScriptToolkit.ToWeakPtr()]
805 Возвращает WeakNiagaraScriptToolkit.IsValid() ? WeakNiagaraScriptToolkit.Pin()->EditedNiagaraScript.Script->GetAllAvailableVersions().Num() > 1 : false
```

<a id="sym-387850"></a>

## FNiagaraScriptToolkit::GetCompileStatusImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 819 · function

```
FSlateIcon FNiagaraScriptToolkit::GetCompileStatusImage() const
```

AST · строки 819–840

```
821 Объявляет — ENiagaraScriptCompileStatus Status = ScriptViewModel->GetLatestCompileStatus(EditedNiagaraScript.Version);
822 Объявляет — static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background");
823 Объявляет — static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown");
824 Объявляет — static const FName CompileStatusError("AssetEditor.CompileStatus.Overlay.Error");
825 Объявляет — static const FName CompileStatusGood("AssetEditor.CompileStatus.Overlay.Good");
826 Объявляет — static const FName CompileStatusWarning("AssetEditor.CompileStatus.Overlay.Warning");
827 Выбор ветви — switch (Status)
829   Ветка default
830   Ветка ENiagaraScriptCompileStatus::NCS_Unknown
831   Ветка ENiagaraScriptCompileStatus::NCS_Dirty
832     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
833   Ветка ENiagaraScriptCompileStatus::NCS_Error
834     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError)
835   Ветка ENiagaraScriptCompileStatus::NCS_UpToDate
836     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood)
837   Ветка ENiagaraScriptCompileStatus::NCS_UpToDateWithWarnings
838     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusWarning)
```

<a id="sym-387851"></a>

## FNiagaraScriptToolkit::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 841 · function

```
void FNiagaraScriptToolkit::Tick(float DeltaTime)
```

AST · строки 841–849

```
843 Если (bRefreshSelected)
845   Если (SelectedDetailsWidget.IsValid())
846     Вызывает SelectedDetailsWidget->SelectedObjectsChanged()
847   Записывает в bRefreshSelected значение false
```

<a id="sym-387852"></a>

## FNiagaraScriptToolkit::IsTickable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 851 · function

```
bool FNiagaraScriptToolkit::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 851–854

```
853 Возвращает true
```

<a id="sym-387853"></a>

## FNiagaraScriptToolkit::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 856 · function

```
TStatId FNiagaraScriptToolkit::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraScriptToolkit, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 856–859

```
858 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraScriptToolkit, STATGROUP_Tickables)
```

<a id="sym-387854"></a>

## FNiagaraScriptToolkit::GetCompileStatusTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 861 · function

```
FText FNiagaraScriptToolkit::GetCompileStatusTooltip() const
```

AST · строки 861–865

```
863 Объявляет — ENiagaraScriptCompileStatus Status = ScriptViewModel->GetLatestCompileStatus(EditedNiagaraScript.Version);
864 Возвращает FNiagaraEditorUtilities::StatusToText(Status)
```

<a id="sym-387855"></a>

## FNiagaraScriptToolkit::GenerateCompileMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 867 · function

```
TSharedRef<SWidget> FNiagaraScriptToolkit::GenerateCompileMenuContent()
```

AST · строки 867–883

```
869 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
870 Объявляет — static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background");
871 Объявляет — static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown");
872 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
874 Объявляет — FUIAction ForceCompileAction( FExecuteAction::CreateRaw(this, &FNiagaraScriptToolkit::CompileScript, true));
877 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ForceCompile", "Force Compile"), LOCTEXT("ForceCompileTooltip", "Triggers a recompilation of this script, ignoring the change tracking and cached results."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown), ForceCompileAction, NAME_None, EUserInterfaceActionType::Button)
882 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-387856"></a>

## FNiagaraScriptToolkit::GetRefreshStatusImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 885 · function

```
FSlateIcon FNiagaraScriptToolkit::GetRefreshStatusImage() const
```

AST · строки 885–888

```
887 Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "FontEditor.Update")
```

<a id="sym-387857"></a>

## FNiagaraScriptToolkit::GetRefreshStatusTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 890 · function

```
FText FNiagaraScriptToolkit::GetRefreshStatusTooltip() const
```

Возвращает результат LOCTEXT с аргументами "Refresh_Status", "Currently dependencies up-to-date. Consider refreshing if status isn't accurate.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–893

```
892 Возвращает LOCTEXT("Refresh_Status", "Currently dependencies up-to-date. Consider refreshing if status isn't accurate.")
```

<a id="sym-387858"></a>

## FNiagaraScriptToolkit::GetVersionButtonLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 895 · function

```
FText FNiagaraScriptToolkit::GetVersionButtonLabel() const
```

AST · строки 895–907

```
897 Объявляет — FText BaseLabel = LOCTEXT("NiagaraShowModuleVersions", "Versioning");
898 Если (EditedNiagaraScript.Script && EditedNiagaraScript.Script->IsVersioningEnabled())
900   Если (FVersionedNiagaraScriptData* ScriptData = EditedNiagaraScript.Script->GetScriptData(EditedNiagaraScript.Version))
902     Объявляет — FNiagaraAssetVersion ExposedVersion = EditedNiagaraScript.Script->GetExposedVersion();
903     Возвращает FText::Format(FText::FromString("{0} ({1}.{2}{3})"), BaseLabel, ScriptData->Version.MajorVersion, ScriptData->Version.MinorVersion, ScriptData->Version <= ExposedVersion ? FText::FromString("*") : FText())
906 Возвращает BaseLabel
```

<a id="sym-387859"></a>

## FNiagaraScriptToolkit::CompileScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 909 · function

```
void FNiagaraScriptToolkit::CompileScript(bool bForce)
```

Передаёт управление ScriptViewModel->CompileStandaloneScript с аргументами bForce. Сам вызов записан как отдельная инструкция.

AST · строки 909–912

```
911 Вызывает ScriptViewModel->CompileStandaloneScript(bForce)
```

<a id="sym-387860"></a>

## FNiagaraScriptToolkit::RefreshNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 914 · function

```
void FNiagaraScriptToolkit::RefreshNodes()
```

Передаёт управление ScriptViewModel->RefreshNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 914–917

```
916 Вызывает ScriptViewModel->RefreshNodes()
```

<a id="sym-387861"></a>

## FNiagaraScriptToolkit::ManageVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 919 · function

```
void FNiagaraScriptToolkit::ManageVersions()
```

Передаёт управление TabManager->TryInvokeTab с аргументами VersioningTabID. Сам вызов записан как отдельная инструкция.

AST · строки 919–922

```
921 Вызывает TabManager->TryInvokeTab(VersioningTabID)
```

<a id="sym-387862"></a>

## FNiagaraScriptToolkit::FindInCurrentView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 924 · function

```
void FNiagaraScriptToolkit::FindInCurrentView() const
```

AST · строки 924–930

```
926 Если (NiagaraScriptGraphWidget.IsValid())
928   Вызывает NiagaraScriptGraphWidget->FocusGraphSearchBox()
```

<a id="sym-387863"></a>

## FNiagaraScriptToolkit::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 932 · function

```
void FNiagaraScriptToolkit::SwitchToVersion(FGuid VersionGuid)
```

AST · строки 932–937

```
934 Записывает в EditedNiagaraScript.Version значение VersionGuid
936 Вызывает InitViewWithVersionedData()
```

<a id="sym-387864"></a>

## FNiagaraScriptToolkit::IsVersionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 939 · function

```
bool FNiagaraScriptToolkit::IsVersionSelected(FNiagaraAssetVersion Version) const
```

Результат определяет оператор == для левого операнда EditedNiagaraScript.Version и правого операнда Version.VersionGuid.

AST · строки 939–942

```
941 Возвращает EditedNiagaraScript.Version == Version.VersionGuid
```

<a id="sym-387865"></a>

## FNiagaraScriptToolkit::GetVersionMenuLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 944 · function

```
FText FNiagaraScriptToolkit::GetVersionMenuLabel(FNiagaraAssetVersion Version) const
```

AST · строки 944–948

```
946 Объявляет — bool bIsExposed = Version == EditedNiagaraScript.Script->GetExposedVersion();
947 Возвращает FText::Format(FText::FromString("v{0}.{1} {2}"), Version.MajorVersion, Version.MinorVersion, bIsExposed ? LOCTEXT("NiagaraExposedVersionHint", "(exposed)") : FText())
```

<a id="sym-387866"></a>

## FNiagaraScriptToolkit::IsEditScriptDifferentFromOriginalScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 950 · function

```
bool FNiagaraScriptToolkit::IsEditScriptDifferentFromOriginalScript() const
```

AST · строки 950–953

```
952 Возвращает OriginalNiagaraScript.Script->GetBaseChangeID(EditedNiagaraScript.Version) != EditedNiagaraScript.Script->GetBaseChangeID(EditedNiagaraScript.Version)
```

<a id="sym-387867"></a>

## FNiagaraScriptToolkit::OnApply

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 955 · function

```
void FNiagaraScriptToolkit::OnApply()
```

AST · строки 955–964

```
957 Если (GetOpenMethod() == EAssetOpenMethod::Edit)
959   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_ScriptToolkit_OnApply)
960   Вызывает UE_LOGF(LogNiagaraEditor, Log, "Applying Niagara Script %ls", *GetEditingObjects()[0]->GetName())
961   Вызывает UpdateOriginalNiagaraScript()
962   Вызывает FNiagaraEditorModule::Get().ScriptApplied(OriginalNiagaraScript.Script, OriginalNiagaraScript.Version)
```

<a id="sym-387868"></a>

## FNiagaraScriptToolkit::OnApplyEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 966 · function

```
bool FNiagaraScriptToolkit::OnApplyEnabled() const
```

AST · строки 966–969

```
968 Возвращает IsEditScriptDifferentFromOriginalScript() && GetOpenMethod() == EAssetOpenMethod::Edit
```

<a id="sym-387869"></a>

## FNiagaraScriptToolkit::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 971 · function

```
void FNiagaraScriptToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 971–977

```
973 Вызывает Collector.AddReferencedObject(OriginalNiagaraScript.Script)
974 Вызывает Collector.AddReferencedObject(EditedNiagaraScript.Script)
975 Вызывает Collector.AddReferencedObject(VersionMetadata)
976 Вызывает Collector.AddReferencedObject(ParametersHierarchyViewModel)
```

<a id="sym-387870"></a>

## FNiagaraScriptToolkit::GetHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 979 · function

```
UNiagaraScriptParametersHierarchyViewModel * FNiagaraScriptToolkit::GetHierarchyViewModel() const
```

AST · строки 979–982

```
981 Возвращает ParametersHierarchyViewModel
```

<a id="sym-387871"></a>

## FNiagaraScriptToolkit::UpdateModuleStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 984 · function

```
void FNiagaraScriptToolkit::UpdateModuleStats()
```

AST · строки 984–995

```
986 Объявляет — TArray< TSharedRef<class FTokenizedMessage> > Messages;
988 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Info);
989 Объявляет — uint32 LastOpCount = EditedNiagaraScript.Script->GetVMExecutableData().LastOpCount;
990 Вызывает Line->AddToken(FTextToken::Create(FText::Format(FText::FromString("LastOpCount: {0}"), LastOpCount)))
991 Вызывает Messages.Add(Line)
993 Вызывает StatsListing->ClearMessages()
994 Вызывает StatsListing->AddMessages(Messages)
```

<a id="sym-387872"></a>

## FNiagaraScriptToolkit::MatchesContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 997 · function

```
bool FNiagaraScriptToolkit::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

AST · строки 997–1017

```
999 Объявляет — const auto* Graph = ScriptViewModel->GetGraphViewModel()->GetGraph();
1000 Объявляет — UNiagaraScriptSourceBase* Source = EditedNiagaraScript.GetScriptData() ? EditedNiagaraScript.Script->GetSource(EditedNiagaraScript.Version) : nullptr;
1001 Если (Graph || Source)
1003   Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjects)
1005     Объявляет — UObject* Object = TransactionObjectPair.Key;
1006     Цикл с условием — while (Object != nullptr)
1008       Если (Object == Graph || Object == Source)
1010         Возвращает true
1012       Записывает в Object значение Object->GetOuter()
1016 Возвращает false
```

<a id="sym-387873"></a>

## FNiagaraScriptToolkit::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1019 · function

```
void FNiagaraScriptToolkit::PostUndo(bool bSuccess)
```

AST · строки 1019–1033

```
1021 Если (EditedNiagaraScript.Version.IsValid() && EditedNiagaraScript.GetScriptData() == nullptr)
1023   Если (EditedNiagaraScript.Script && EditedNiagaraScript.Script->IsVersioningEnabled())
1025     Вызывает SwitchToVersion(EditedNiagaraScript.Script->GetExposedVersion().VersionGuid)
1027   Иначе
1029     Записывает в EditedNiagaraScript.Version значение FGuid()
1032 Вызывает PromptVersioningWarning()
```

<a id="sym-387874"></a>

## FNiagaraScriptToolkit::GetSaveableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1035 · function

```
void FNiagaraScriptToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

Передаёт управление OutObjects.Add с аргументами OriginalNiagaraScript.Script. Сам вызов записан как отдельная инструкция.

AST · строки 1035–1038

```
1037 Вызывает OutObjects.Add(OriginalNiagaraScript.Script)
```

<a id="sym-387875"></a>

## FNiagaraScriptToolkit::SaveAsset_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1041 · function

```
void FNiagaraScriptToolkit::SaveAsset_Execute()
```

AST · строки 1041–1051

```
1043 Вызывает UE_LOGF(LogNiagaraEditor, Log, "Saving and Compiling NiagaraScript %ls", *GetEditingObjects()[0]->GetName())
1045 Если (IsEditScriptDifferentFromOriginalScript())
1047   Вызывает UpdateOriginalNiagaraScript()
1050 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-387876"></a>

## FNiagaraScriptToolkit::SaveAssetAs_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1053 · function

```
void FNiagaraScriptToolkit::SaveAssetAs_Execute()
```

AST · строки 1053–1063

```
1055 Вызывает UE_LOGF(LogNiagaraEditor, Log, "Saving and Compiling NiagaraScript %ls", *GetEditingObjects()[0]->GetName())
1057 Если (IsEditScriptDifferentFromOriginalScript())
1059   Вызывает UpdateOriginalNiagaraScript()
1062 Вызывает FAssetEditorToolkit::SaveAssetAs_Execute()
```

<a id="sym-387877"></a>

## FNiagaraScriptToolkit::UpdateOriginalNiagaraScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1065 · function

```
void FNiagaraScriptToolkit::UpdateOriginalNiagaraScript()
```

AST · строки 1065–1099

```
1067 Объявляет — const FScopedBusyCursor BusyCursor;
1069 Объявляет — const FText LocalizedScriptEditorApply = NSLOCTEXT("UnrealEd", "ToolTip_NiagaraScriptEditorApply", "Apply changes to original script and its use in the world.");
1070 Вызывает GWarn->BeginSlowTask(LocalizedScriptEditorApply, true)
1071 Вызывает GWarn->StatusUpdate(1, 1, LocalizedScriptEditorApply)
1073 Если (OriginalNiagaraScript.Script->IsSelected())
1075   Вызывает GEditor->GetSelectedObjects()->Deselect(OriginalNiagaraScript.Script)
1078 Вызывает ResetLoaders(OriginalNiagaraScript.Script->GetOutermost())
1081 Вызывает ScriptViewModel->CompileStandaloneScript()
1082 Записывает в OriginalNiagaraScript.Script значение (UNiagaraScript*)StaticDuplicateObject(EditedNiagaraScript.Script, OriginalNiagaraScript.Script->GetOuter(), OriginalNiagaraScript.Script->GetFName(), RF_AllFlags, OriginalNiagaraScript.Script->GetClass())
1087 Вызывает OriginalNiagaraScript.Script->SetFlags(RF_Standalone)
1092 Объявляет — FRefreshAllScriptsFromExternalChangesArgs Args;
1093 Записывает в Args.OriginatingScript значение OriginalNiagaraScript.Script
1094 Записывает в Args.OriginatingGraph значение CastChecked<UNiagaraScriptSource>(OriginalNiagaraScript.Script->GetSource(EditedNiagaraScript.Version))->NodeGraph
1095 Вызывает FNiagaraEditorUtilities::RefreshAllScriptsFromExternalChanges(Args)
1097 Вызывает GWarn->EndSlowTask()
1098 Вызывает FNiagaraEditorModule::Get().InvalidateCachedScriptAssetData()
```

<a id="sym-387878"></a>

## FNiagaraScriptToolkit::OnRequestClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1102 · function

```
bool FNiagaraScriptToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 1102–1135

```
1104 Если (GetOpenMethod() == EAssetOpenMethod::Edit)
1106   Если (bChangesDiscarded == false && IsEditScriptDifferentFromOriginalScript())
1109     Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_NiagaraScriptEditorClose", "Would you like to apply changes to this NiagaraScript to the original NiagaraScript?\n{0}\n(No will lose all changes!)"), FText::FromString(OriginalNiagaraScript.Script->GetPathName())));
1115     Выбор ветви — switch (YesNoCancelReply)
1117       Ветка EAppReturnType::Yes
1119         Вызывает UpdateOriginalNiagaraScript()
1120         Выходит из ближайшего цикла или switch — break;
1122       Ветка EAppReturnType::No
1124         Записывает в bChangesDiscarded значение true
1125         Выходит из ближайшего цикла или switch — break;
1127       Ветка EAppReturnType::Cancel
1129         Возвращает false
1134 Возвращает true
```

<a id="sym-387879"></a>

## FNiagaraScriptToolkit::OnEditedScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1137 · function

```
void FNiagaraScriptToolkit::OnEditedScriptGraphChanged(const FEdGraphEditAction & InAction)
```

AST · строки 1137–1141

```
1139 Вызывает PromptVersioningWarning()
1140 Записывает в bRefreshSelected значение true
```

<a id="sym-387880"></a>

## FNiagaraScriptToolkit::PromptVersioningWarning

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1143 · function

```
void FNiagaraScriptToolkit::PromptVersioningWarning()
```

AST · строки 1143–1155

```
1145 Если (!bShowedEditingVersionWarning && EditedNiagaraScript.Script->IsVersioningEnabled())
1147   Объявляет — FNiagaraAssetVersion ExposedVersion = EditedNiagaraScript.Script->GetExposedVersion();
1148   Объявляет — FNiagaraAssetVersion const* VersionData = EditedNiagaraScript.Script->FindVersionData(EditedNiagaraScript.Version);
1149   Если (VersionData && *VersionData <= ExposedVersion)
1151     Записывает в bShowedEditingVersionWarning значение true
1152     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("EditingExposedAssetWarning", "Warning: you are editing an already exposed asset version. Saving these changes will force-push them out to existing usages!\nConsider creating a new version instead to make those changes."))
```

<a id="sym-387881"></a>

## FNiagaraScriptToolkit::FocusGraphElementIfSameScriptID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1157 · function

```
void FNiagaraScriptToolkit::FocusGraphElementIfSameScriptID(const FNiagaraScriptIDAndGraphFocusInfo * FocusInfo)
```

AST · строки 1157–1163

```
1159 Если (FocusInfo->GetScriptUniqueAssetID() == OriginalNiagaraScript.Script->GetUniqueID())
1161   Вызывает NiagaraScriptGraphWidget->FocusGraphElement(FocusInfo->GetScriptGraphFocusInfo().Get())
```

<a id="sym-387882"></a>

## FNiagaraScriptToolkit::SummonHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1165 · function

```
FReply FNiagaraScriptToolkit::SummonHierarchyEditor() const
```

AST · строки 1165–1169

```
1167 Вызывает TabManager->TryInvokeTab(HierarchyEditor_ParametersTabId)
1168 Возвращает FReply::Handled()
```

<a id="sym-387883"></a>

## FNiagaraScriptToolkit::RefreshDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.cpp, строка 1171 · function

```
void FNiagaraScriptToolkit::RefreshDetailsPanel()
```

AST · строки 1171–1177

```
1173 Если (SelectedDetailsWidget.IsValid())
1175   Вызывает SelectedDetailsWidget->RefreshDetails()
```

<a id="sym-387884"></a>

## FNiagaraScriptToolkit::FNiagaraScriptToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 38 · prototype

```
FNiagaraScriptToolkit::FNiagaraScriptToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387812)

<a id="sym-387885"></a>

## FNiagaraScriptToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 40 · prototype

```
void FNiagaraScriptToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387814)

<a id="sym-387886"></a>

## FNiagaraScriptToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 41 · prototype

```
void FNiagaraScriptToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387815)

<a id="sym-387887"></a>

## FNiagaraScriptToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 44 · prototype

```
void FNiagaraScriptToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraScript * Script)
```

[Разбор связанной реализации](symbols-0388.md#sym-387817)

Комментарий исходника

```
Edits the specified Niagara Script
```

<a id="sym-387888"></a>

## FNiagaraScriptToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 50 · prototype

```
FName FNiagaraScriptToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387820)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-387889"></a>

## FNiagaraScriptToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 51 · prototype

```
FText FNiagaraScriptToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387821)

<a id="sym-387890"></a>

## FNiagaraScriptToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 52 · prototype

```
FString FNiagaraScriptToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387822)

<a id="sym-387891"></a>

## FNiagaraScriptToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 53 · prototype

```
FLinearColor FNiagaraScriptToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387823)

<a id="sym-387892"></a>

## FNiagaraScriptToolkit::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 63 · prototype

```
void FNiagaraScriptToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0388.md#sym-387869)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-387893"></a>

## FNiagaraScriptToolkit::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 64 · function

```
FString FNiagaraScriptToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraScriptToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TEXT("FNiagaraScriptToolkit")
```

<a id="sym-387894"></a>

## FNiagaraScriptToolkit::GetHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 69 · prototype

```
UNiagaraScriptParametersHierarchyViewModel * FNiagaraScriptToolkit::GetHierarchyViewModel() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387870)

<a id="sym-387895"></a>

## FNiagaraScriptToolkit::UpdateModuleStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 74 · prototype

```
void FNiagaraScriptToolkit::UpdateModuleStats()
```

[Разбор связанной реализации](symbols-0388.md#sym-387871)

Комментарий исходника

```
Updates list of module info used to show stats
```

<a id="sym-387896"></a>

## FNiagaraScriptToolkit::MatchesContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 77 · prototype

```
bool FNiagaraScriptToolkit::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387872)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-387897"></a>

## FNiagaraScriptToolkit::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 78 · prototype

```
void FNiagaraScriptToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0388.md#sym-387873)

<a id="sym-387898"></a>

## FNiagaraScriptToolkit::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 79 · function

```
void FNiagaraScriptToolkit::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает PostUndo(bSuccess)
```

<a id="sym-387899"></a>

## FNiagaraScriptToolkit::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 84 · prototype

```
void FNiagaraScriptToolkit::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0388.md#sym-387851)

Комментарий исходника

```
~ FTickableEditorObject interface
```

<a id="sym-387900"></a>

## FNiagaraScriptToolkit::IsTickable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 85 · prototype

```
bool FNiagaraScriptToolkit::IsTickable() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387852)

<a id="sym-387901"></a>

## FNiagaraScriptToolkit::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 86 · prototype

```
TStatId FNiagaraScriptToolkit::GetStatId() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387853)

<a id="sym-387902"></a>

## FNiagaraScriptToolkit::GetSaveableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 89 · prototype

```
void FNiagaraScriptToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387874)

Комментарий исходника

```
~ FAssetEditorToolkit interface
```

<a id="sym-387903"></a>

## FNiagaraScriptToolkit::SaveAsset_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 90 · prototype

```
void FNiagaraScriptToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0388.md#sym-387875)

<a id="sym-387904"></a>

## FNiagaraScriptToolkit::SaveAssetAs_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 91 · prototype

```
void FNiagaraScriptToolkit::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-0388.md#sym-387876)

<a id="sym-387905"></a>

## FNiagaraScriptToolkit::OnRequestClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 92 · prototype

```
bool FNiagaraScriptToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0388.md#sym-387878)

<a id="sym-387906"></a>

## FNiagaraScriptToolkit::OnEditedScriptPropertyFinishedChanging

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 95 · prototype

```
void FNiagaraScriptToolkit::OnEditedScriptPropertyFinishedChanging(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0388.md#sym-387827)

<a id="sym-387907"></a>

## FNiagaraScriptToolkit::OnVMScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 97 · prototype

```
void FNiagaraScriptToolkit::OnVMScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0388.md#sym-387828)

<a id="sym-387908"></a>

## FNiagaraScriptToolkit::OnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 99 · prototype

```
void FNiagaraScriptToolkit::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

[Разбор связанной реализации](symbols-0388.md#sym-387829)

<a id="sym-387909"></a>

## FNiagaraScriptToolkit::SpawnTabNodeGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 102 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabNodeGraph(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387824)

Комментарий исходника

```
Spawns the tab with the update graph inside
```

<a id="sym-387910"></a>

## FNiagaraScriptToolkit::SpawnTabScriptDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 105 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabScriptDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387830)

Комментарий исходника

```
Spawns the tab with the script details inside.
```

<a id="sym-387911"></a>

## FNiagaraScriptToolkit::SpawnTabSelectedDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 108 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabSelectedDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387832)

Комментарий исходника

```
Spawns the tab with the details of the current selection.
```

<a id="sym-387912"></a>

## FNiagaraScriptToolkit::SpawnTabScriptParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 111 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabScriptParameters(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387833)

Комментарий исходника

```
Spawns the tab with the parameter view.
```

<a id="sym-387913"></a>

## FNiagaraScriptToolkit::SpawnTabInputsPreview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 112 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabInputsPreview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387834)

<a id="sym-387914"></a>

## FNiagaraScriptToolkit::SpawnTabParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 113 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabParameterDefinitions(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387835)

<a id="sym-387915"></a>

## FNiagaraScriptToolkit::SpawnTabStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 114 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabStats(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387836)

<a id="sym-387916"></a>

## FNiagaraScriptToolkit::SpawnTabHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 115 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabHierarchyEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387837)

<a id="sym-387917"></a>

## FNiagaraScriptToolkit::SpawnTabVersioning

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 118 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabVersioning(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387838)

Комментарий исходника

```
Spawns the tab with the version management.
```

<a id="sym-387918"></a>

## FNiagaraScriptToolkit::SpawnTabMessageLog

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 122 · prototype

```
TSharedRef<SDockTab> FNiagaraScriptToolkit::SpawnTabMessageLog(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387839)

<a id="sym-387919"></a>

## FNiagaraScriptToolkit::SummonParametersEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 124 · prototype

```
FReply FNiagaraScriptToolkit::SummonParametersEditor()
```

[Разбор связанной реализации](symbols-0388.md#sym-387840)

<a id="sym-387920"></a>

## FNiagaraScriptToolkit::GenerateVersioningDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 125 · prototype

```
TSharedRef<SWidget> FNiagaraScriptToolkit::GenerateVersioningDropdownMenu(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0388.md#sym-387841)

<a id="sym-387921"></a>

## FNiagaraScriptToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 128 · prototype

```
void FNiagaraScriptToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0388.md#sym-387842)

Комментарий исходника

```
Sets up commands for the toolkit toolbar.
```

<a id="sym-387922"></a>

## FNiagaraScriptToolkit::GetNiagaraScriptMessageLogName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 130 · prototype

```
const FName FNiagaraScriptToolkit::GetNiagaraScriptMessageLogName(FVersionedNiagaraScript InScript) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387843)

<a id="sym-387923"></a>

## FNiagaraScriptToolkit::GetCompileStatusImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 131 · prototype

```
FSlateIcon FNiagaraScriptToolkit::GetCompileStatusImage() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387850)

<a id="sym-387924"></a>

## FNiagaraScriptToolkit::GetCompileStatusTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 132 · prototype

```
FText FNiagaraScriptToolkit::GetCompileStatusTooltip() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387854)

<a id="sym-387925"></a>

## FNiagaraScriptToolkit::GenerateCompileMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 134 · prototype

```
TSharedRef<SWidget> FNiagaraScriptToolkit::GenerateCompileMenuContent()
```

[Разбор связанной реализации](symbols-0388.md#sym-387855)

<a id="sym-387926"></a>

## FNiagaraScriptToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 137 · prototype

```
void FNiagaraScriptToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0388.md#sym-387845)

Комментарий исходника

```
Builds the toolbar widget
```

<a id="sym-387927"></a>

## FNiagaraScriptToolkit::CompileScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 140 · prototype

```
void FNiagaraScriptToolkit::CompileScript(bool bForce)
```

[Разбор связанной реализации](symbols-0388.md#sym-387859)

Комментарий исходника

```
Compiles the script.
```

<a id="sym-387928"></a>

## FNiagaraScriptToolkit::RefreshNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 143 · prototype

```
void FNiagaraScriptToolkit::RefreshNodes()
```

[Разбор связанной реализации](symbols-0388.md#sym-387860)

Комментарий исходника

```
Refreshes the nodes in the script graph, updating the pins to match external changes.
```

<a id="sym-387929"></a>

## FNiagaraScriptToolkit::ManageVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 146 · prototype

```
void FNiagaraScriptToolkit::ManageVersions()
```

[Разбор связанной реализации](symbols-0388.md#sym-387861)

Комментарий исходника

```
Opens the module versioning tab.
```

<a id="sym-387930"></a>

## FNiagaraScriptToolkit::FindInCurrentView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 149 · prototype

```
void FNiagaraScriptToolkit::FindInCurrentView() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387862)

Комментарий исходника

```
Focuses the search bar in the graph.
```

<a id="sym-387931"></a>

## FNiagaraScriptToolkit::InitViewWithVersionedData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 151 · prototype

```
void FNiagaraScriptToolkit::InitViewWithVersionedData()
```

[Разбор связанной реализации](symbols-0388.md#sym-387819)

<a id="sym-387932"></a>

## FNiagaraScriptToolkit::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 152 · prototype

```
void FNiagaraScriptToolkit::SwitchToVersion(FGuid VersionGuid)
```

[Разбор связанной реализации](symbols-0388.md#sym-387863)

<a id="sym-387933"></a>

## FNiagaraScriptToolkit::IsVersionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 153 · prototype

```
bool FNiagaraScriptToolkit::IsVersionSelected(FNiagaraAssetVersion Version) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387864)

<a id="sym-387934"></a>

## FNiagaraScriptToolkit::GetVersionMenuLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 154 · prototype

```
FText FNiagaraScriptToolkit::GetVersionMenuLabel(FNiagaraAssetVersion Version) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387865)

<a id="sym-387935"></a>

## FNiagaraScriptToolkit::GetRefreshStatusImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 156 · prototype

```
FSlateIcon FNiagaraScriptToolkit::GetRefreshStatusImage() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387856)

<a id="sym-387936"></a>

## FNiagaraScriptToolkit::GetRefreshStatusTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 157 · prototype

```
FText FNiagaraScriptToolkit::GetRefreshStatusTooltip() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387857)

<a id="sym-387937"></a>

## FNiagaraScriptToolkit::GetVersionButtonLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 158 · prototype

```
FText FNiagaraScriptToolkit::GetVersionButtonLabel() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387858)

<a id="sym-387938"></a>

## FNiagaraScriptToolkit::IsEditScriptDifferentFromOriginalScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 160 · prototype

```
bool FNiagaraScriptToolkit::IsEditScriptDifferentFromOriginalScript() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387866)

<a id="sym-387939"></a>

## FNiagaraScriptToolkit::OnApply

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 163 · prototype

```
void FNiagaraScriptToolkit::OnApply()
```

[Разбор связанной реализации](symbols-0388.md#sym-387867)

Комментарий исходника

```
Command for the apply button
```

<a id="sym-387940"></a>

## FNiagaraScriptToolkit::OnApplyEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 164 · prototype

```
bool FNiagaraScriptToolkit::OnApplyEnabled() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387868)

<a id="sym-387941"></a>

## FNiagaraScriptToolkit::UpdateOriginalNiagaraScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 166 · prototype

```
void FNiagaraScriptToolkit::UpdateOriginalNiagaraScript()
```

[Разбор связанной реализации](symbols-0388.md#sym-387877)

<a id="sym-387942"></a>

## FNiagaraScriptToolkit::OnEditedScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 168 · prototype

```
void FNiagaraScriptToolkit::OnEditedScriptGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0388.md#sym-387879)

<a id="sym-387943"></a>

## FNiagaraScriptToolkit::PromptVersioningWarning

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 170 · prototype

```
void FNiagaraScriptToolkit::PromptVersioningWarning()
```

[Разбор связанной реализации](symbols-0388.md#sym-387880)

<a id="sym-387944"></a>

## FNiagaraScriptToolkit::FocusGraphElementIfSameScriptID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 175 · prototype

```
void FNiagaraScriptToolkit::FocusGraphElementIfSameScriptID(const FNiagaraScriptIDAndGraphFocusInfo * ElementToFocus)
```

[Разбор связанной реализации](symbols-0388.md#sym-387881)

Комментарий исходника

```
Navigates to element in graph (node, pin, etc.) 
@Param ElementToFocus Defines the graph element to navigate to and select.
```

<a id="sym-387945"></a>

## FNiagaraScriptToolkit::SummonHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 177 · prototype

```
FReply FNiagaraScriptToolkit::SummonHierarchyEditor() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387882)

<a id="sym-387946"></a>

## FNiagaraScriptToolkit::GetGraphEditorDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 214 · prototype

```
FText FNiagaraScriptToolkit::GetGraphEditorDisplayName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387816)

<a id="sym-387947"></a>

## FNiagaraScriptToolkit::RefreshDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraScriptToolkit.h, строка 216 · prototype

```
void FNiagaraScriptToolkit::RefreshDetailsPanel()
```

[Разбор связанной реализации](symbols-0388.md#sym-387883)

<a id="sym-387948"></a>

## FNiagaraSimCacheToolkit::FNiagaraSimCacheToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 26 · function

```
FNiagaraSimCacheToolkit::FNiagaraSimCacheToolkit()
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-387949"></a>

## FNiagaraSimCacheToolkit::~FNiagaraSimCacheToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 31 · function

```
FNiagaraSimCacheToolkit::~FNiagaraSimCacheToolkit()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-387950"></a>

## FNiagaraSimCacheToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 36 · function

```
void FNiagaraSimCacheToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 36–57

```
38 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_NiagaraSimCacheEditor", "Niagara"))
40 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
42 Вызывает InTabManager->RegisterTabSpawner(NiagaraSimCacheSpreadsheetTabId, FOnSpawnTab::CreateSP(this, &FNiagaraSimCacheToolkit::SpawnTab_SimCacheSpreadsheet)) .SetDisplayName(LOCTEXT("SpreadsheetTab", "Cache Spreadsheet")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
46 Вызывает InTabManager->RegisterTabSpawner(NiagaraSimCacheViewportTabId, FOnSpawnTab::CreateSP(this, &FNiagaraSimCacheToolkit::SpawnTab_SimCacheViewport)) .SetDisplayName(LOCTEXT("ViewpoirtTab", "Cache Viewport")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
50 Вызывает InTabManager->RegisterTabSpawner(NiagaraSimCachePreviewSettingsTabId, FOnSpawnTab::CreateSP(this, &FNiagaraSimCacheToolkit::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSceneSettingsTab","Preview Scene Settings")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
54 Вызывает InTabManager->RegisterTabSpawner(NiagaraSimCacheOverviewTabId, FOnSpawnTab::CreateSP(this, &FNiagaraSimCacheToolkit::SpawnTab_Overview)) .SetDisplayName(LOCTEXT("OverviewTab", "Overview")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-387951"></a>

## FNiagaraSimCacheToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 59 · function

```
void FNiagaraSimCacheToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 59–64

```
61 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
63 Вызывает InTabManager->UnregisterTabSpawner(NiagaraSimCacheSpreadsheetTabId)
```

<a id="sym-387952"></a>

## FNiagaraSimCacheToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 66 · function

```
void FNiagaraSimCacheToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraSimCache * InSimCache)
```

AST · строки 66–109

```
68 Записывает в SimCache значение InSimCache
69 Если (SimCache.IsValid())
71   Записывает в SimCacheViewModel значение MakeShared<FNiagaraSimCacheViewModel>()
73   Вызывает SimCacheViewModel->Initialize(SimCache)
76   Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_Niagara_SimCache_Layout_V1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(NiagaraSimCacheViewportTabId, ETabState::OpenedTab) ) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(NiagaraSimCacheOverviewTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(NiagaraSimCacheSpreadsheetTabId, ETabState::OpenedTab) ) );
103   Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
104   Объявляет — constexpr bool bCreateDefaultToolbar = true;
105   Вызывает InitAssetEditor(Mode, InitToolkitHost, FNiagaraEditorModule::NiagaraEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, SimCache.Get())
106   Вызывает ExtendToolbar()
107   Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-387953"></a>

## FNiagaraSimCacheToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 111 · function

```
FName FNiagaraSimCacheToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает FName("Niagara")
```

<a id="sym-387954"></a>

## FNiagaraSimCacheToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 116 · function

```
FText FNiagaraSimCacheToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает LOCTEXT("AppLabel", "Niagara")
```

<a id="sym-387955"></a>

## FNiagaraSimCacheToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 121 · function

```
FString FNiagaraSimCacheToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 121–124

```
123 Возвращает LOCTEXT("WorldCentricTabPrefix", "Niagara ").ToString()
```

<a id="sym-387956"></a>

## FNiagaraSimCacheToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 126 · function

```
FLinearColor FNiagaraSimCacheToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 126–129

```
128 Возвращает FNiagaraEditorModule::WorldCentricTabColorScale
```

<a id="sym-387957"></a>

## FNiagaraSimCacheToolkit::SpawnTab_SimCacheSpreadsheet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 131 · function

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_SimCacheSpreadsheet(const FSpawnTabArgs & Args)
```

AST · строки 131–178

```
133 Вызывает check(Args.GetTabId().TabType == NiagaraSimCacheSpreadsheetTabId)
135 Записывает в SimCacheSpreadsheetView значение SNew(SNiagaraSimCacheView) .SimCacheViewModel(SimCacheViewModel)
139 Объявляет — const TSharedRef<SVerticalBox> Contents = SNew(SVerticalBox);
141 Операция — Contents->AddSlot() .FillHeight(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SimCacheSpreadsheetView->AsShared() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SNiagaraSimCacheViewTransportControls) .WeakViewModel(SimCacheViewModel->AsWeak()) ] +SHorizontalBox::Slot() .Padding(4.0f) [ SNew(SNiagaraSimCacheViewTimeline) .WeakViewModel(SimCacheViewModel->AsWeak()) ] ] ]
171 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ Contents ];
177 Возвращает SpawnedTab
```

<a id="sym-387958"></a>

## FNiagaraSimCacheToolkit::SpawnTab_SimCacheViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 180 · function

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_SimCacheViewport(const FSpawnTabArgs & Args)
```

AST · строки 180–199

```
182 Вызывает check(Args.GetTabId().TabType == NiagaraSimCacheViewportTabId)
184 Если (!Viewport.IsValid())
186   Записывает в Viewport значение SNew(SNiagaraSimCacheViewport)
190 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ Viewport.ToSharedRef() ];
196 Вызывает Viewport->SetPreviewComponent(SimCacheViewModel->GetPreviewComponent())
198 Возвращает SpawnedTab
```

<a id="sym-387959"></a>

## FNiagaraSimCacheToolkit::SpawnTab_PreviewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 201 · function

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 201–219

```
203 Вызывает check(Args.GetTabId() == NiagaraSimCachePreviewSettingsTabId)
205 Объявляет — TSharedRef<SWidget> InWidget = SNullWidget::NullWidget;
206 Если (Viewport.IsValid())
208   Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
209   Записывает в InWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(Viewport->GetPreviewScene())
212 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ InWidget ];
218 Возвращает SpawnedTab
```

<a id="sym-387960"></a>

## FNiagaraSimCacheToolkit::SpawnTab_Overview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 221 · function

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_Overview(const FSpawnTabArgs & Args)
```

AST · строки 221–231

```
223 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("OverviewTab", "Overview")) [ SNew(SNiagaraSimCacheOverview) .SimCacheViewModel(SimCacheViewModel) ];
230 Возвращает SpawnedTab
```

<a id="sym-387961"></a>

## FNiagaraSimCacheToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 233 · function

```
void FNiagaraSimCacheToolkit::ExtendToolbar()
```

AST · строки 233–334

```
235 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FNiagaraSimCacheToolkit* Toolkit) { TSharedRef<FNiagaraSimCacheViewModel> SimCacheViewModelRef = Toolkit->SimCacheViewModel.ToSharedRef(); if (Toolkit->SimCache.IsValid() && Toolkit->SimCache->GetSystem()) { ToolbarBuilder.BeginSection("System"); { TWeakObjectPtr<UNiagaraSystem> NiagaraSystem = Toolkit->SimCache->GetSystem(); FUIAction GotoAction = FUIAction( FExecuteAction::CreateLambda([NiagaraSystem] () { if (NiagaraSystem.IsValid()) { const TArray<FAssetData>& Assets = { NiagaraSystem.Get() }; const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets(Assets); } }), FCanExecuteAction::CreateLambda([] () { return true; }) ); ToolbarBuilder.AddToolBarButton( GotoAction, NAME_None, FText::FromString(NiagaraSystem->GetName()), LOCTEXT("GotoSystem", "Browses to the associated Niagara system asset"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small") ); } } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Export"); { ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CopyActiveToClipboard), FCanExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CanCopyActiveToClipboard) ), NAME_None, LOCTEXT("CopyToCSV", "Copy to CSV"), LOCTEXT("CopyToCSVTooltip", "Copies the currently selected view to the clipboard in CSV format."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") ); ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::ExportToDisk), FCanExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CanExportToDisk) ), NAME_None, LOCTEXT("ExportToJson", "Export To Disk"), LOCTEXT("ExportToJsonTooltip", "Exports the raw data for each frame to disk. Note that data from data interfaces is only exported if they implement support for it."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save") ); ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CreateAsset), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::IsCreateAssetVisible) ), NAME_None, LOCTEXT("CreateAsset", "Create Asset"), LOCTEXT("CreateAssetTooltip", "Create an asset from this debug (transient) cache.") ); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Modify"); { ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::RemoveDebugData), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CanRemoveDebugData) ), NAME_None, LOCTEXT("RemoveDebugData", "Remove Debug Data"), LOCTEXT("RemoveDebugDataTooltip", "Remove the debug data that is present in the cache, this will reduce the file size.") ); } ToolbarBuilder.EndSection(); } }
323 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
324 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, this) )
331 Вызывает AddToolbarExtender(ToolbarExtender)
332 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
333 Вызывает AddToolbarExtender(NiagaraEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-387962"></a>

## FNiagaraSimCacheToolkit::ExtendToolbar::Local::FillToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 237 · function

```
void FNiagaraSimCacheToolkit::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FNiagaraSimCacheToolkit * Toolkit)
```

AST · строки 237–320

```
239 Объявляет — TSharedRef<FNiagaraSimCacheViewModel> SimCacheViewModelRef = Toolkit->SimCacheViewModel.ToSharedRef();
241 Если (Toolkit->SimCache.IsValid() && Toolkit->SimCache->GetSystem())
243   Вызывает ToolbarBuilder.BeginSection("System")
245   Объявляет — TWeakObjectPtr<UNiagaraSystem> NiagaraSystem = Toolkit->SimCache->GetSystem();
246   Объявляет — FUIAction GotoAction = FUIAction( FExecuteAction::CreateLambda([NiagaraSystem] () { if (NiagaraSystem.IsValid()) { const TArray<FAssetData>& Assets = { NiagaraSystem.Get() }; const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets(Assets); } }), FCanExecuteAction::CreateLambda([] () { return true; }) );
258   Вызывает ToolbarBuilder.AddToolBarButton( GotoAction, NAME_None, FText::FromString(NiagaraSystem->GetName()), LOCTEXT("GotoSystem", "Browses to the associated Niagara system asset"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small") )
267 Вызывает ToolbarBuilder.EndSection()
268 Вызывает ToolbarBuilder.BeginSection("Export")
270 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CopyActiveToClipboard), FCanExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CanCopyActiveToClipboard) ), NAME_None, LOCTEXT("CopyToCSV", "Copy to CSV"), LOCTEXT("CopyToCSVTooltip", "Copies the currently selected view to the clipboard in CSV format."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") )
281 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::ExportToDisk), FCanExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CanExportToDisk) ), NAME_None, LOCTEXT("ExportToJson", "Export To Disk"), LOCTEXT("ExportToJsonTooltip", "Exports the raw data for each frame to disk. Note that data from data interfaces is only exported if they implement support for it."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save") )
292 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CreateAsset), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::IsCreateAssetVisible) ), NAME_None, LOCTEXT("CreateAsset", "Create Asset"), LOCTEXT("CreateAssetTooltip", "Create an asset from this debug (transient) cache.") )
304 Вызывает ToolbarBuilder.EndSection()
305 Вызывает ToolbarBuilder.BeginSection("Modify")
307 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::RemoveDebugData), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CanRemoveDebugData) ), NAME_None, LOCTEXT("RemoveDebugData", "Remove Debug Data"), LOCTEXT("RemoveDebugDataTooltip", "Remove the debug data that is present in the cache, this will reduce the file size.") )
319 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-387963"></a>

## FNiagaraSimCacheToolkit::ExtendToolbar::Local::FillToolbar::__anon0e2604670102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 248 · function

```
FNiagaraSimCacheToolkit::ExtendToolbar::Local::FillToolbar::__anon0e2604670102()
```

Лямбда AST · строки 248–255

```
247 Захват лямбды — [NiagaraSystem]
249 Если (NiagaraSystem.IsValid())
251   Объявляет — const TArray<FAssetData>& Assets = { NiagaraSystem.Get() };
252   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
253   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-387964"></a>

## FNiagaraSimCacheToolkit::ExtendToolbar::Local::FillToolbar::__anon0e2604670202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.cpp, строка 256 · function

```
FNiagaraSimCacheToolkit::ExtendToolbar::Local::FillToolbar::__anon0e2604670202()
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — []
256 Возвращает true
```

<a id="sym-387965"></a>

## FNiagaraSimCacheToolkit::FNiagaraSimCacheToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 18 · prototype

```
FNiagaraSimCacheToolkit::FNiagaraSimCacheToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387948)

<a id="sym-387966"></a>

## FNiagaraSimCacheToolkit::~FNiagaraSimCacheToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 19 · prototype

```
FNiagaraSimCacheToolkit::~FNiagaraSimCacheToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387949)

<a id="sym-387967"></a>

## FNiagaraSimCacheToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 21 · prototype

```
void FNiagaraSimCacheToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387950)

<a id="sym-387968"></a>

## FNiagaraSimCacheToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 22 · prototype

```
void FNiagaraSimCacheToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387951)

<a id="sym-387969"></a>

## FNiagaraSimCacheToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 25 · prototype

```
void FNiagaraSimCacheToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraSimCache * InSimCache)
```

[Разбор связанной реализации](symbols-0388.md#sym-387952)

Комментарий исходника

```
Initialize with a sim cache to view.
```

<a id="sym-387970"></a>

## FNiagaraSimCacheToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 28 · prototype

```
FName FNiagaraSimCacheToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387953)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-387971"></a>

## FNiagaraSimCacheToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 29 · prototype

```
FText FNiagaraSimCacheToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387954)

<a id="sym-387972"></a>

## FNiagaraSimCacheToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 30 · prototype

```
FString FNiagaraSimCacheToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387955)

<a id="sym-387973"></a>

## FNiagaraSimCacheToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 31 · prototype

```
FLinearColor FNiagaraSimCacheToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387956)

<a id="sym-387974"></a>

## FNiagaraSimCacheToolkit::SpawnTab_SimCacheSpreadsheet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 40 · prototype

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_SimCacheSpreadsheet(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387957)

<a id="sym-387975"></a>

## FNiagaraSimCacheToolkit::SpawnTab_SimCacheViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 41 · prototype

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_SimCacheViewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387958)

<a id="sym-387976"></a>

## FNiagaraSimCacheToolkit::SpawnTab_PreviewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 42 · prototype

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387959)

<a id="sym-387977"></a>

## FNiagaraSimCacheToolkit::SpawnTab_Overview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 43 · prototype

```
TSharedRef<SDockTab> FNiagaraSimCacheToolkit::SpawnTab_Overview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387960)

<a id="sym-387978"></a>

## FNiagaraSimCacheToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSimCacheToolkit.h, строка 45 · prototype

```
void FNiagaraSimCacheToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0388.md#sym-387961)

<a id="sym-387979"></a>

## FNiagaraStatelessEmitterTemplateToolkit::FNiagaraStatelessEmitterTemplateToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 23 · function

```
FNiagaraStatelessEmitterTemplateToolkit::FNiagaraStatelessEmitterTemplateToolkit()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-387980"></a>

## FNiagaraStatelessEmitterTemplateToolkit::~FNiagaraStatelessEmitterTemplateToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 27 · function

```
FNiagaraStatelessEmitterTemplateToolkit::~FNiagaraStatelessEmitterTemplateToolkit()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-387981"></a>

## FNiagaraStatelessEmitterTemplateToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 31 · function

```
void FNiagaraStatelessEmitterTemplateToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

AST · строки 31–78

```
33 Объявляет — using namespace NiagaraStatelessEmitterTemplateToolkitPrivate;
35 Записывает в WeakEmitterTemplate значение EmitterTemplate
36 Если (EmitterTemplate == nullptr)
38   Завершает вызов без значения
41 Записывает в ViewModel значение MakeShared<FNiagaraStatelessEmitterTemplateViewModel>(EmitterTemplate)
43 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_Niagara_StatelessEmitterTemplateLayout_V2_Dev") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FeaturesTabID, ETabState::OpenedTab) ) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(OutputVariablesTabID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(CodeViewTabID, ETabState::OpenedTab) ->AddTab(ModulesTabID, ETabState::OpenedTab) ) );
72 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
73 Объявляет — constexpr bool bCreateDefaultToolbar = true;
74 Вызывает InitAssetEditor(Mode, InitToolkitHost, FNiagaraEditorModule::NiagaraEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, EmitterTemplate)
76 Вызывает ExtendToolbar()
77 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-387982"></a>

## FNiagaraStatelessEmitterTemplateToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 80 · function

```
void FNiagaraStatelessEmitterTemplateToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 80–112

```
82 Объявляет — using namespace NiagaraStatelessEmitterTemplateToolkitPrivate;
84 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_NiagaraStatelessEmitterTemplate", "Lightweight Emitter Template"))
86 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
88 Вызывает InTabManager->RegisterTabSpawner( FeaturesTabID, FOnSpawnTab::CreateSP(this, &FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Features)) .SetDisplayName(LOCTEXT("TemplateFeatures", "Features")) .SetGroup(WorkspaceMenuCategory.ToSharedRef() )
94 Вызывает InTabManager->RegisterTabSpawner( ModulesTabID, FOnSpawnTab::CreateSP(this, &FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Modules)) .SetDisplayName(LOCTEXT("TemplateModules", "Modules")) .SetGroup(WorkspaceMenuCategory.ToSharedRef() )
100 Вызывает InTabManager->RegisterTabSpawner( OutputVariablesTabID, FOnSpawnTab::CreateSP(this, &FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_OutputVariables)) .SetDisplayName(LOCTEXT("TemplateOutputVariables", "Output Variables")) .SetGroup(WorkspaceMenuCategory.ToSharedRef() )
106 Вызывает InTabManager->RegisterTabSpawner( CodeViewTabID, FOnSpawnTab::CreateSP(this, &FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_CodeView)) .SetDisplayName(LOCTEXT("TemplateCodeView", "Code View")) .SetGroup(WorkspaceMenuCategory.ToSharedRef() )
```

<a id="sym-387983"></a>

## FNiagaraStatelessEmitterTemplateToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 114 · function

```
void FNiagaraStatelessEmitterTemplateToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 114–123

```
116 Объявляет — using namespace NiagaraStatelessEmitterTemplateToolkitPrivate;
118 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
120 Вызывает InTabManager->UnregisterTabSpawner(FeaturesTabID)
121 Вызывает InTabManager->UnregisterTabSpawner(ModulesTabID)
122 Вызывает InTabManager->UnregisterTabSpawner(OutputVariablesTabID)
```

<a id="sym-387984"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 125 · function

```
FName FNiagaraStatelessEmitterTemplateToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FName("Niagara")
```

<a id="sym-387985"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 130 · function

```
FText FNiagaraStatelessEmitterTemplateToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает LOCTEXT("AppLabel", "Niagara")
```

<a id="sym-387986"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 135 · function

```
FString FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 135–138

```
137 Возвращает LOCTEXT("WorldCentricTabPrefix", "Niagara ").ToString()
```

<a id="sym-387987"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 140 · function

```
FLinearColor FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 140–143

```
142 Возвращает FNiagaraEditorModule::WorldCentricTabColorScale
```

<a id="sym-387988"></a>

## FNiagaraStatelessEmitterTemplateToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 145 · function

```
void FNiagaraStatelessEmitterTemplateToolkit::ExtendToolbar()
```

AST · строки 145–165

```
147 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, TSharedRef<FNiagaraStatelessEmitterTemplateViewModel> ViewModel) { // ToolbarBuilder.BeginSection("Export"); // ToolbarBuilder.EndSection(); } }
156 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
157 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, ViewModel->AsShared()) )
164 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-387989"></a>

## FNiagaraStatelessEmitterTemplateToolkit::ExtendToolbar::Local::FillToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 149 · function

```
void FNiagaraStatelessEmitterTemplateToolkit::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,TSharedRef<FNiagaraStatelessEmitterTemplateViewModel> ViewModel)
```

AST · строки 149–153

```
150 Пустое тело функции.
```

<a id="sym-387990"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Features

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 167 · function

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Features(const FSpawnTabArgs & Args)
```

AST · строки 167–175

```
169 Возвращает SNew(SDockTab) [ SNew(SNiagaraStatelessEmitterTemplateFeatures) .ViewModel(ViewModel) ]
```

<a id="sym-387991"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Modules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 177 · function

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Modules(const FSpawnTabArgs & Args)
```

AST · строки 177–185

```
179 Возвращает SNew(SDockTab) [ SNew(SNiagaraStatelessEmitterTemplateModules) .ViewModel(ViewModel) ]
```

<a id="sym-387992"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_OutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 187 · function

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_OutputVariables(const FSpawnTabArgs & Args)
```

AST · строки 187–195

```
189 Возвращает SNew(SDockTab) [ SNew(SNiagaraStatelessEmitterTemplateOutputVariables) .ViewModel(ViewModel) ]
```

<a id="sym-387993"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_CodeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.cpp, строка 197 · function

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_CodeView(const FSpawnTabArgs & Args)
```

AST · строки 197–205

```
199 Возвращает SNew(SDockTab) [ SNew(SNiagaraStatelessEmitterTemplateCodeView) .ViewModel(ViewModel) ]
```

<a id="sym-387994"></a>

## FNiagaraStatelessEmitterTemplateToolkit::FNiagaraStatelessEmitterTemplateToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 19 · prototype

```
FNiagaraStatelessEmitterTemplateToolkit::FNiagaraStatelessEmitterTemplateToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387979)

<a id="sym-387995"></a>

## FNiagaraStatelessEmitterTemplateToolkit::~FNiagaraStatelessEmitterTemplateToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 20 · prototype

```
FNiagaraStatelessEmitterTemplateToolkit::~FNiagaraStatelessEmitterTemplateToolkit()
```

[Разбор связанной реализации](symbols-0388.md#sym-387980)

<a id="sym-387996"></a>

## FNiagaraStatelessEmitterTemplateToolkit::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 23 · prototype

```
void FNiagaraStatelessEmitterTemplateToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

[Разбор связанной реализации](symbols-0388.md#sym-387981)

Комментарий исходника

```
Initialize with a sim cache to view.
```

<a id="sym-387997"></a>

## FNiagaraStatelessEmitterTemplateToolkit::RegisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 26 · prototype

```
void FNiagaraStatelessEmitterTemplateToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387982)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-387998"></a>

## FNiagaraStatelessEmitterTemplateToolkit::UnregisterTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 27 · prototype

```
void FNiagaraStatelessEmitterTemplateToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0388.md#sym-387983)

<a id="sym-387999"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 28 · prototype

```
FName FNiagaraStatelessEmitterTemplateToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387984)

<a id="sym-388000"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 29 · prototype

```
FText FNiagaraStatelessEmitterTemplateToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387985)

