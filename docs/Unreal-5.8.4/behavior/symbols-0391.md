# Записи 390001–391000

[По модулям](README.md) · [Предыдущий том](symbols-0390.md) · [Следующий том](symbols-0392.md)

<a id="sym-390001"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 699 · function

```
void INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu(FMenuBuilder & MenuBuilder,bool bDuplicateParameter,FNiagaraParameterPanelItem Item)
```

AST · строки 699–736

```
701 Объявляет — TArray<FName> OptionalNamespaceModifiers;
702 Вызывает FNiagaraParameterUtilities::GetOptionalNamespaceModifiers(Item.GetVariable().GetName(), GetParameterContext(), OptionalNamespaceModifiers)
704 Перебор — for (const FName OptionalNamespaceModifier : OptionalNamespaceModifiers)
706   Объявляет — FText SetToolTip;
707   Объявляет — bool bCanSetNamespaceModifier = GetCanSetParameterNamespaceModifierAndToolTip(Item, OptionalNamespaceModifier, bDuplicateParameter, SetToolTip);
708   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(OptionalNamespaceModifier), SetToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &INiagaraParameterPanelViewModel::SetParameterNamespaceModifier, Item, OptionalNamespaceModifier, bDuplicateParameter), FCanExecuteAction::CreateLambda([bCanSetNamespaceModifier]() {return bCanSetNamespaceModifier; })))
717 Объявляет — FText SetCustomToolTip;
718 Объявляет — bool bCanSetCustomNamespaceModifier = GetCanSetParameterCustomNamespaceModifierAndToolTip(Item, bDuplicateParameter, SetCustomToolTip);
719 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomNamespaceModifier", "Custom..."), SetCustomToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &INiagaraParameterPanelViewModel::SetParameterCustomNamespaceModifier, Item, bDuplicateParameter), FCanExecuteAction::CreateLambda([bCanSetCustomNamespaceModifier] {return bCanSetCustomNamespaceModifier; })))
727 Объявляет — FText SetNoneToolTip;
728 Объявляет — bool bCanSetEmptyNamespaceModifier = GetCanSetParameterNamespaceModifierAndToolTip(Item, FName(NAME_None), bDuplicateParameter, SetNoneToolTip);
729 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoneNamespaceModifier", "Clear"), SetNoneToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &INiagaraParameterPanelViewModel::SetParameterNamespaceModifier, Item, FName(NAME_None), bDuplicateParameter), FCanExecuteAction::CreateLambda([bCanSetEmptyNamespaceModifier] {return bCanSetEmptyNamespaceModifier; })))
```

<a id="sym-390002"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu::__anon9bb559070702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 714 · function

```
INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu::__anon9bb559070702()
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — [bCanSetNamespaceModifier]
714 Возвращает bCanSetNamespaceModifier
```

<a id="sym-390003"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu::__anon9bb559070802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 725 · function

```
INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu::__anon9bb559070802
```

Лямбда AST · строки 725–725

```
725 Захват лямбды — [bCanSetCustomNamespaceModifier]
725 Возвращает bCanSetCustomNamespaceModifier
```

<a id="sym-390004"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu::__anon9bb559070902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 735 · function

```
INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu::__anon9bb559070902
```

Лямбда AST · строки 735–735

```
735 Захват лямбды — [bCanSetEmptyNamespaceModifier]
735 Возвращает bCanSetEmptyNamespaceModifier
```

<a id="sym-390005"></a>

## INiagaraParameterPanelViewModel::OnParameterItemActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 738 · function

```
void INiagaraParameterPanelViewModel::OnParameterItemActivated(const FNiagaraParameterPanelItem & ActivatedItem) const
```

Передаёт управление ActivatedItem.RequestRename без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает ActivatedItem.RequestRename()
```

<a id="sym-390006"></a>

## INiagaraParameterPanelViewModel::GetCachedViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 743 · function

```
const TArray<FNiagaraParameterPanelItem> & INiagaraParameterPanelViewModel::GetCachedViewedParameterItems() const
```

Границы Ctags · строки 743–746

```
745 Возвращает CachedViewedItems
```

<a id="sym-390007"></a>

## INiagaraParameterPanelViewModel::SelectParameterItemByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 749 · function

```
void INiagaraParameterPanelViewModel::SelectParameterItemByName(const FName ParameterName,const bool bRequestRename)
```

AST · строки 749–799

```
751 Если (bRequestRename)
753   Вызывает OnNotifyParameterPendingRenameDelegate.ExecuteIfBound(ParameterName)
755 Иначе
757   Вызывает OnSelectParameterItemByNameDelegate.ExecuteIfBound(ParameterName)
761 Объявляет — UNiagaraScriptVariable* FoundScriptVariable = nullptr;
762 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
764   Если (UNiagaraScriptVariable* ScriptVariable = Graph->GetScriptVariable(ParameterName))
766     Записывает в FoundScriptVariable значение ScriptVariable
767     Выходит из ближайшего цикла или switch — break;
771 Если (IncludeViewItemsInSelectParameterItem() && !FoundScriptVariable)
773   Объявляет — const TArray < FNiagaraParameterPanelItem>& CachedItems = GetCachedViewedParameterItems();
774   Перебор — for (const FNiagaraParameterPanelItem& Item : CachedItems)
776     Если (Item.GetVariable().GetName() == ParameterName)
778       Записывает в FoundScriptVariable значение (UNiagaraScriptVariable*)Item.ScriptVariable
779       Выходит из ближайшего цикла или switch — break;
785 Объявляет — const TSharedPtr<FNiagaraObjectSelection>& Selection = GetVariableObjectSelection();
786 Если (Selection.IsValid() && FoundScriptVariable)
788   Вызывает Selection->SetSelectedObject(FoundScriptVariable)
792 Вызывает OnINiagaraParameterPanelViewModelSelectionChanged(FoundScriptVariable)
794 Объявляет — TSharedPtr<INiagaraParameterPanelViewModel> MainVM = MainParameterPanelViewModel.Pin();
795 Если (MainVM.IsValid())
797   Вызывает MainVM->SelectParameterItemByName(ParameterName, bRequestRename)
```

<a id="sym-390008"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::FNiagaraSystemToolkitParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 805 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::FNiagaraSystemToolkitParameterPanelViewModel(const TSharedPtr<FNiagaraSystemViewModel> & InSystemViewModel)
```

AST · строки 805–810

```
807 Записывает в SystemViewModel значение InSystemViewModel
808 Записывает в SystemGraphSelectionViewModelWeak значение InSystemViewModel->GetSystemGraphSelectionViewModel()
809 Записывает в SystemScriptGraph значение SystemViewModel->GetSystemScriptViewModel()->GetGraphViewModel()->GetGraph()
```

<a id="sym-390009"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 812 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::Cleanup()
```

AST · строки 812–874

```
814 Вызывает UnregisterViewModelWithMap(RegisteredHandle)
816 Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
818 Объявляет — auto GetGraphFromScript = [](UNiagaraScript* Script)->UNiagaraGraph* { return CastChecked<UNiagaraScriptSource>(Script->GetLatestSource())->NodeGraph; };
822 Объявляет — TSet<UNiagaraGraph*> GraphsToRemoveCallbacks;
823 Вызывает GraphsToRemoveCallbacks.Add(GetGraphFromScript(System.GetSystemSpawnScript()))
824 Вызывает GraphsToRemoveCallbacks.Add(GetGraphFromScript(System.GetSystemUpdateScript()))
825 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
827   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
828   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle ? EmitterHandle->GetEmitterData() : nullptr;
829   Если (EmitterData)
831     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
832     Объявляет — const bool bCompilableOnly = false;
833     Вызывает EmitterData->GetScripts(EmitterScripts, bCompilableOnly)
834     Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
836       Вызывает GraphsToRemoveCallbacks.Add(GetGraphFromScript(EmitterScript))
841 Перебор — for (UNiagaraGraph* Graph : GraphsToRemoveCallbacks)
843   Если (FDelegateHandle* OnGraphChangedHandle = GraphIdToOnGraphChangedHandleMap.Find(Graph->GetUniqueID()))
845     Вызывает Graph->RemoveOnGraphChangedHandler(*OnGraphChangedHandle)
849 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
851   Если (SystemGraphSelectionViewModelWeak.IsValid())
853     Вызывает SystemGraphSelectionViewModelWeak.Pin()->GetOnSelectedEmitterScriptGraphsRefreshedDelegate().RemoveAll(this)
856   Если (SystemViewModel->GetSelectionViewModel())
858     Вызывает SystemViewModel->GetSelectionViewModel()->OnSystemIsSelectedChanged().RemoveAll(this)
862 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
864   Вызывает System.GetExposedParameters().RemoveOnChangedHandler(UserParameterStoreChangedHandle)
867 Вызывает SystemViewModel->OnSystemCompiled().RemoveAll(this)
868 Вызывает SystemViewModel->OnParameterRemovedExternally().RemoveAll(this)
869 Вызывает SystemViewModel->OnParameterRenamedExternally().RemoveAll(this)
871 Вызывает SystemViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().RemoveAll(this)
872 Вызывает SystemViewModel->OnEmitterHandleViewModelsChanged().RemoveAll(this)
```

<a id="sym-390010"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::Cleanup::__anon9bb559070a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 818 · function

```
UNiagaraGraph * FNiagaraSystemToolkitParameterPanelViewModel::Cleanup::__anon9bb559070a02(UNiagaraScript* Script)
```

Лямбда AST · строки 818–820

```
818 Захват лямбды — []
819 Возвращает CastChecked<UNiagaraScriptSource>(Script->GetLatestSource())->NodeGraph
```

<a id="sym-390011"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 877 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::Init(const FSystemToolkitUIContext & InUIContext)
```

AST · строки 877–1033

```
879 Записывает в UIContext значение InUIContext
880 Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
882 Записывает в VariableObjectSelection значение MakeShared< FNiagaraObjectSelection>()
884 Записывает в ActiveSectionIndex значение 0
885 Записывает в LastActiveSystemSectionIdx значение ActiveSectionIndex
888 Записывает в ActiveSystemIdx значение Sections.Emplace(FGuid(0x7B4AFB34, 0xD0DF4618, 0x9A05349E, 0x361CE735), LOCTEXT("SectionSystemActive", "Active Overview"), LOCTEXT("SectionActiveSystemDesc", "Displays parameters that are context-sensitive to the selected items in the System Overview."))
889 Записывает в ActiveScriptIdx значение Sections.Emplace(FGuid(0x6E11F3EA, 0x5E314E82, 0xA64FEA41, 0x4F1DB891), LOCTEXT("SectionScriptActive", "Active Module"), LOCTEXT("SectionActiveScriptDesc", "Displays parameters that are context-sensitive to the active Scratch module document. Use this for renaming/editing local parameters to the module."))
892 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
893 Если (Settings)
895   Объявляет — bool bSaveConfig = false;
896   Объявляет — bool bAdded = false;
898   Объявляет — FNiagaraParameterPanelSectionStorage& ScriptStorage = Settings->FindOrAddParameterPanelSectionStorage(Sections[ActiveScriptIdx].SectionId, bAdded);
899   Если (bAdded)
901     Вызывает ScriptStorage.ExpandedCategories.Emplace(FNiagaraEditorGuids::ModuleNamespaceMetaDataGuid)
902     Записывает в bSaveConfig значение true
905   Объявляет — FNiagaraParameterPanelSectionStorage& SystemStorage = Settings->FindOrAddParameterPanelSectionStorage(Sections[ActiveSystemIdx].SectionId, bAdded);
906   Если (bAdded)
908     Вызывает SystemStorage.ExpandedCategories.Emplace(FNiagaraEditorGuids::SystemNamespaceMetaDataGuid)
909     Записывает в bSaveConfig значение true
912   Если (bSaveConfig)
914     Вызывает Settings->SaveConfig()
920 Объявляет — auto GetGraphFromScript = [](UNiagaraScript* Script)->UNiagaraGraph* { return CastChecked<UNiagaraScriptSource>(Script->GetLatestSource())->NodeGraph; };
924 Объявляет — TSet<UNiagaraGraph*> GraphsToAddCallbacks;
925 Вызывает GraphsToAddCallbacks.Add(GetGraphFromScript(System.GetSystemSpawnScript()))
926 Вызывает GraphsToAddCallbacks.Add(GetGraphFromScript(System.GetSystemUpdateScript()))
927 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
929   Если (FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle())
931     Если (EmitterHandle->GetEmitterData() == nullptr)
933       Переходит к следующей итерации — continue;
936     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
937     Объявляет — const bool bCompilableOnly = false;
938     Вызывает EmitterHandle->GetEmitterData()->GetScripts(EmitterScripts, bCompilableOnly)
939     Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
941       Вызывает GraphsToAddCallbacks.Add(GetGraphFromScript(EmitterScript))
946 Перебор — for (UNiagaraGraph* Graph : GraphsToAddCallbacks)
948   Объявляет — FDelegateHandle OnGraphChangedHandle = Graph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::OnGraphChanged));
950   Вызывает GraphIdToOnGraphChangedHandleMap.Add(Graph->GetUniqueID(), OnGraphChangedHandle)
954 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
956   Если (ensureMsgf(SystemGraphSelectionViewModelWeak.IsValid(), TEXT("SystemGraphSelectionViewModel was null for System edit mode!")))
958     Вызывает SystemGraphSelectionViewModelWeak.Pin()->GetOnSelectedEmitterScriptGraphsRefreshedDelegate().AddSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::RefreshNextTick)
961   Вызывает SystemViewModel->GetSelectionViewModel()->OnSystemIsSelectedChanged().AddSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::Refresh)
965 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
967   Записывает в UserParameterStoreChangedHandle значение System.GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::RefreshNextTick))
972 Вызывает SystemViewModel->OnSystemCompiled().AddSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::RefreshNextTick)
973 Вызывает SystemViewModel->OnParameterRemovedExternally().AddSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRemovedExternally)
974 Вызывает SystemViewModel->OnParameterRenamedExternally().AddSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally)
977 Вызывает SystemViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().AddSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::Refresh)
980 Вызывает SystemViewModel->OnEmitterHandleViewModelsChanged().AddSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::ReconcileOnGraphChangedBindings)
983 Если (DefaultCategories.Num() == 0)
985   Объявляет — TArray<FNiagaraNamespaceMetadata> NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetAllNamespaceMetadata();
986   Перебор — for (const FNiagaraNamespaceMetadata& NamespaceMetadatum : NamespaceMetadata)
988     Если (NamespaceMetadatum.Options.Contains(ENiagaraNamespaceMetadataOptions::HideInSystem) == false)
990       Если (NamespaceMetadatum.Options.Contains(ENiagaraNamespaceMetadataOptions::AdvancedInSystem))
992         Вызывает DefaultAdvancedCategories.Add(NamespaceMetadatum)
994       Иначе
996         Вызывает DefaultCategories.Add(NamespaceMetadatum)
997         Вызывает DefaultAdvancedCategories.Add(NamespaceMetadatum)
1002 Если (UserCategories.Num() == 0)
1004   Объявляет — TArray<FNiagaraNamespaceMetadata> NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetAllNamespaceMetadata();
1005   Перебор — for (const FNiagaraNamespaceMetadata& NamespaceMetadatum : NamespaceMetadata)
1007     Если (NamespaceMetadatum.GetGuid() == FNiagaraEditorGuids::UserNamespaceMetaDataGuid)
1008       Вызывает UserCategories.Add(NamespaceMetadatum)
1012 Если (DefaultScriptCategories.Num() == 0)
1014   Объявляет — TArray<FNiagaraNamespaceMetadata> NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetAllNamespaceMetadata();
1015   Перебор — for (const FNiagaraNamespaceMetadata& NamespaceMetadatum : NamespaceMetadata)
1017     Если (NamespaceMetadatum.Options.Contains(ENiagaraNamespaceMetadataOptions::HideInScript) == false)
1019       Если (NamespaceMetadatum.Options.Contains(ENiagaraNamespaceMetadataOptions::AdvancedInScript))
1021         Вызывает DefaultAdvancedScriptCategories.Add(NamespaceMetadatum)
1023       Иначе
1025         Вызывает DefaultScriptCategories.Add(NamespaceMetadatum)
1026         Вызывает DefaultAdvancedScriptCategories.Add(NamespaceMetadatum)
1032 Записывает в RegisteredHandle значение RegisterViewModelWithMap(&System, this)
```

<a id="sym-390012"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::Init::__anon9bb559070b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 920 · function

```
UNiagaraGraph * FNiagaraSystemToolkitParameterPanelViewModel::Init::__anon9bb559070b02(UNiagaraScript* Script)
```

Лямбда AST · строки 920–922

```
920 Захват лямбды — []
921 Возвращает CastChecked<UNiagaraScriptSource>(Script->GetLatestSource())->NodeGraph
```

<a id="sym-390013"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnINiagaraParameterPanelViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1036 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnINiagaraParameterPanelViewModelSelectionChanged(UNiagaraScriptVariable * InVar)
```

AST · строки 1036–1050

```
1039 Если (InVar)
1041   Записывает в SelectedVariable значение InVar->Variable
1043 Иначе
1045   Вызывает VariableObjectSelection->ClearSelectedObjects()
1046   Записывает в SelectedVariable значение FNiagaraVariable()
1049 Вызывает InvalidateCachedDependencies()
```

<a id="sym-390014"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1052 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

AST · строки 1052–1085

```
1054 Записывает в SelectedVariable значение SelectedItem.GetVariable()
1055 Объявляет — const FGuid SelectedVariableGuid = SelectedItem.GetVariableMetaData().GetVariableGuid();
1056 Объявляет — bool bFound = false;
1058 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
1060   Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>> ScriptVariables;
1061   Вызывает Graph->GetAllMetaData().GenerateValueArray(ScriptVariables)
1063   Перебор — for(TObjectPtr<UNiagaraScriptVariable> ScriptVariable : ScriptVariables)
1065     Если (ScriptVariable->Metadata.GetVariableGuid() == SelectedVariableGuid)
1067       Вызывает VariableObjectSelection->SetSelectedObject(ScriptVariable)
1068       Записывает в bFound значение true
1069       Выходит из ближайшего цикла или switch — break;
1073   Если (bFound)
1075     Выходит из ближайшего цикла или switch — break;
1079 Если (!bFound)
1081   Вызывает VariableObjectSelection->ClearSelectedObjects()
1084 Вызывает InvalidateCachedDependencies()
```

<a id="sym-390015"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::IsVariableSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1087 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::IsVariableSelected(const FNiagaraVariableBase & InVar) const
```

AST · строки 1087–1107

```
1089 Если (VariableObjectSelection.IsValid())
1091   Перебор — for (UObject* Obj : VariableObjectSelection->GetSelectedObjectsResolved())
1093     Объявляет — UNiagaraScriptVariable* ScriptVar = Cast<UNiagaraScriptVariable>(Obj);
1094     Если (ScriptVar && ScriptVar->Variable.IsEquivalent(InVar, false))
1096       Возвращает true
1101 Если (IncludeViewItemsInSelectParameterItem() && InVar == static_cast<const FNiagaraVariableBase&>(SelectedVariable))
1103   Возвращает true
1106 Возвращает false
```

<a id="sym-390016"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1108 · function

```
const TArray<UNiagaraScriptVariable * > FNiagaraSystemToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

AST · строки 1108–1120

```
1110 Объявляет — TArray<UNiagaraScriptVariable*> EditableScriptVariables;
1111 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
1113   Объявляет — UNiagaraScriptVariable* ParameterScriptVariable = Graph->GetScriptVariable(ParameterName);
1114   Если (ParameterScriptVariable != nullptr)
1116     Вызывает EditableScriptVariables.Add(ParameterScriptVariable)
1119 Возвращает EditableScriptVariables
```

<a id="sym-390017"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetSectionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1121 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetSectionEnabled(FText Section) const
```

AST · строки 1121–1130

```
1123 Если (ActiveScriptIdx != -1 && Sections.IsValidIndex(ActiveScriptIdx) && Section.IdenticalTo(Sections[ActiveScriptIdx].DisplayName))
1125   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchDocumentVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1126   Возвращает ScratchDocumentVM.IsValid()
1129 Возвращает true
```

<a id="sym-390018"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::ShouldRouteThroughScratchParameterMap

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1132 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::ShouldRouteThroughScratchParameterMap(const FNiagaraParameterPanelCategory * Category,const FNiagaraVariableBase * NewVariable)
```

AST · строки 1132–1151

```
1134 Объявляет — bool bForceScript = false;
1135 Если (ActiveSectionIndex == ActiveScriptIdx && ActiveScriptIdx != -1)
1137   Записывает в bForceScript значение true
1139 Если (NewVariable != nullptr && bForceScript)
1141   Объявляет — const FGuid NamespaceId = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(NewVariable->GetName()).GetGuid();
1150 Возвращает bForceScript
```

<a id="sym-390019"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1153 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::AddParameter(FNiagaraVariable NewVariable,const FNiagaraParameterPanelCategory Category,const bool bRequestRename,const bool bMakeUniqueName)
```

AST · строки 1153–1217

```
1155 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
1156 Объявляет — bool bSuccess = false;
1157 Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
1159 Объявляет — bool bForceScript = ShouldRouteThroughScratchParameterMap(&Category, &NewVariable);
1161 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchDocumentVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1162 Если (ScratchDocumentVM.IsValid() && bForceScript)
1164   Вызывает ScratchDocumentVM->GetParameterPanelViewModel()->AddParameter(NewVariable, Category, bRequestRename, bMakeUniqueName)
1165   Вызывает RefreshNextTick()
1166   Завершает вызов без значения
1171 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("AddSystemParameterTransaction", "Add parameter to system."));
1172 Вызывает System.Modify()
1173 Объявляет — const FGuid NamespaceId = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(NewVariable.GetName()).GetGuid();
1174 Если (NamespaceId == FNiagaraEditorGuids::UserNamespaceMetaDataGuid)
1176   Записывает в bSuccess значение FNiagaraEditorUtilities::AddParameter(NewVariable, System.GetExposedParameters(), System, nullptr)
1178 Иначе
1180   Объявляет — UNiagaraEditorParametersAdapter* EditorParametersAdapter = SystemViewModel->GetEditorOnlyParametersAdapter();
1181   Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>>& EditorOnlyScriptVars = EditorParametersAdapter->GetParameters();
1182   Объявляет — bool bNewScriptVarAlreadyExists = EditorOnlyScriptVars.ContainsByPredicate([&NewVariable](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Variable == NewVariable; });
1185   Если (bMakeUniqueName && !Category.NamespaceMetaData.Options.Contains(ENiagaraNamespaceMetadataOptions::PreventEditingName))
1187     Объявляет — TSet<FName> Names;
1188     Перебор — for (const auto& ScriptVar : EditorOnlyScriptVars)
1190       Вызывает Names.Add(ScriptVar->Variable.GetName())
1192     Вызывает NewVariable.SetName(FNiagaraUtilities::GetUniqueName(NewVariable.GetName(), Names))
1193     Записывает в bNewScriptVarAlreadyExists значение false
1196   Если (bNewScriptVarAlreadyExists == false)
1198     Вызывает EditorParametersAdapter->Modify()
1199     Объявляет — UNiagaraScriptVariable* NewScriptVar = NewObject<UNiagaraScriptVariable>(EditorParametersAdapter, FName(), RF_Transactional);
1200     Вызывает NewScriptVar->Init(NewVariable, FNiagaraVariableMetaData())
1201     Вызывает NewScriptVar->SetIsStaticSwitch(false)
1202     Вызывает NewScriptVar->SetIsSubscribedToParameterDefinitions(false)
1203     Вызывает EditorOnlyScriptVars.Add(NewScriptVar)
1204     Записывает в bSuccess значение true
1207     Вызывает FNiagaraParameterDefinitionsUtilities::TrySubscribeScriptVarToDefinitionByName(NewScriptVar, SystemViewModel.Get())
1212 Если (bSuccess)
1214   Вызывает Refresh()
1215   Вызывает SelectParameterItemByName(NewVariable.GetName(), bRequestRename)
```

<a id="sym-390020"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddParameter::__anon9bb559070c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1182 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::AddParameter::__anon9bb559070c02(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 1182–1182

```
1182 Захват лямбды — [&NewVariable]
1182 Возвращает ScriptVar->Variable == NewVariable
```

<a id="sym-390021"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1219 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::FindOrAddParameter(FNiagaraVariable Variable,const FNiagaraParameterPanelCategory Category)
```

AST · строки 1219–1263

```
1221 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
1222 Объявляет — bool bSuccess = false;
1223 Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
1225 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchDocumentVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1226 Если (ScratchDocumentVM.IsValid())
1228   Вызывает ScratchDocumentVM->GetParameterPanelViewModel()->FindOrAddParameter(Variable, Category)
1229   Завершает вызов без значения
1232 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("FindOrAddAddSystemParameterTransaction", "Add parameter to script."));
1233 Объявляет — const FGuid NamespaceId = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Variable.GetName()).GetGuid();
1234 Если (NamespaceId == FNiagaraEditorGuids::UserNamespaceMetaDataGuid)
1236   Если (System.GetExposedParameters().FindParameterVariable(Variable) == nullptr)
1238     Вызывает AddParameter(Variable, Category, false, false)
1241 Иначе
1243   Объявляет — UNiagaraEditorParametersAdapter* EditorParametersAdapter = SystemViewModel->GetEditorOnlyParametersAdapter();
1244   Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>>& EditorOnlyScriptVars = EditorParametersAdapter->GetParameters();
1245   Объявляет — bool bNewScriptVarAlreadyExists = EditorOnlyScriptVars.ContainsByPredicate([&Variable](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Variable == Variable; });
1247   Если (bNewScriptVarAlreadyExists == false)
1249     Вызывает AddParameter(Variable, Category, false, false)
1253 Если (bSuccess)
1255   Вызывает Refresh()
1257 Иначе
1259   Вызывает AddTransaction.Cancel()
1262 Вызывает SelectParameterItemByName(Variable.GetName(), false)
```

<a id="sym-390022"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::FindOrAddParameter::__anon9bb559070d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1245 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::FindOrAddParameter::__anon9bb559070d02(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 1245–1245

```
1245 Захват лямбды — [&Variable]
1245 Возвращает ScriptVar->Variable == Variable
```

<a id="sym-390023"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1265 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::SetActiveSection(int32 InSection)
```

AST · строки 1265–1283

```
1267 Вызывает INiagaraParameterPanelViewModel::SetActiveSection(InSection)
1270 Если (SystemViewModel->GetDocumentViewModel()->IsPrimaryDocumentActive())
1272   Записывает в LastActiveSystemSectionIdx значение ActiveSectionIndex
1274 Иначе
1276   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchDocumentVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1277   Если (ScratchDocumentVM.IsValid())
1279     Объявляет — TWeakPtr<INiagaraParameterPanelViewModel> WeakVM = StaticCastSharedRef< INiagaraParameterPanelViewModel>(AsShared());
1280     Вызывает ScratchDocumentVM->GetParameterPanelViewModel()->SetMainParameterPanelViewModel(WeakVM)
```

<a id="sym-390024"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1285 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

AST · строки 1285–1297

```
1288 Если (SystemViewModel && SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
1290   Если (Category.NamespaceMetaData.GetGuid() == FNiagaraEditorGuids::SystemNamespaceMetaDataGuid || Category.NamespaceMetaData.GetGuid() == FNiagaraEditorGuids::UserNamespaceMetaDataGuid)
1293     Возвращает false
1296 Возвращает GetEditableGraphsConst().Num() > 0 && Category.NamespaceMetaData.GetGuid() != FNiagaraEditorGuids::StaticSwitchNamespaceMetaDataGuid
```

<a id="sym-390025"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1299 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::DeleteParameters(const TArray<FNiagaraParameterPanelItem> & ItemsToDelete)
```

AST · строки 1299–1356

```
1301 Объявляет — bool bAnyChange = false;
1302 Объявляет — FScopedTransaction RemoveParameterTransaction(LOCTEXT("RemoveParameter", "Removed Parameter(s)"));
1306 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchDocumentVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1307 Если (ScratchDocumentVM.IsValid())
1309   Перебор — for (const FNiagaraParameterPanelItem& ItemToDelete : ItemsToDelete)
1311     Если (ItemToDelete.bExternallyReferenced)
1313       Переходит к следующей итерации — continue;
1316     Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
1318       Объявляет — UNiagaraScriptVariable* SelectedScriptVariable = Graph->GetScriptVariable(ItemToDelete.GetVariable());
1319       Если (SelectedScriptVariable && VariableObjectSelection->GetSelectedObjects().Contains(SelectedScriptVariable))
1321         Вызывает VariableObjectSelection->ClearSelectedObjects()
1323       Вызывает Graph->RemoveParameter(ItemToDelete.GetVariable())
1325       Если (!bAnyChange)
1327         Записывает в bAnyChange значение true
1332 Иначе
1334   Перебор — for (const FNiagaraParameterPanelItem& ItemToDelete : ItemsToDelete)
1336     Если (ItemToDelete.bExternallyReferenced)
1338       Переходит к следующей итерации — continue;
1341     Если (SystemViewModel->DeleteParameter(ItemToDelete.GetVariable()))
1343       Записывает в bAnyChange значение true
1348 Если (bAnyChange)
1350   Вызывает Refresh()
1352 Иначе
1354   Вызывает RemoveParameterTransaction.Cancel()
```

<a id="sym-390026"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1358 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::RenameParameter(const FNiagaraParameterPanelItem & ItemToRename,const FName NewName)
```

AST · строки 1358–1390

```
1360 Если (ensureMsgf(ItemToRename.bExternallyReferenced == false, TEXT("Can not modify an externally referenced parameter.")) == false)
1362   Завершает вызов без значения
1364 Иначе
1364   Если (ItemToRename.GetVariable().GetName() == NewName)
1366     Завершает вызов без значения
1369 Объявляет — bool bRenameSuccess = false;
1370 Объявляет — FScopedTransaction RenameParameterTransaction(LOCTEXT("RenameParameter", "Rename parameter"));
1373 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchDocumentVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1374 Если (ScratchDocumentVM.IsValid())
1376   Записывает в bRenameSuccess значение ScratchDocumentVM->RenameParameter(ItemToRename.GetVariable(), NewName)
1379 Иначе
1381   Записывает в bRenameSuccess значение SystemViewModel->RenameParameter(ItemToRename.GetVariable(), NewName, ENiagaraGetGraphParameterReferencesMode::SelectedGraphs)
1384 Если (bRenameSuccess)
1386   Вызывает Refresh()
1387   Объявляет — const bool bRequestRename = false;
1388   Вызывает SelectParameterItemByName(NewName, bRequestRename)
```

<a id="sym-390027"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1392 · function

```
FReply FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

AST · строки 1392–1412

```
1394 Если (OnGetParametersWithNamespaceModifierRenamePendingDelegate.IsBound() == false)
1396   Вызывает ensureMsgf(false, TEXT("OnGetParametersWithNamespaceModifierRenamePendingDelegate was not bound when handling parameter drag in parameter panel view model! "))
1397   Возвращает FReply::Handled()
1400 Если (DraggedItems.Num() == 1)
1402   Объявляет — const FNiagaraParameterPanelItem& DraggedItem = DraggedItems[0];
1403   Возвращает FNiagaraSystemToolkitParameterPanelUtilities::CreateDragEventForParameterItem( DraggedItem, MouseEvent, GetGraphParameterReferencesForItem(DraggedItem), OnGetParametersWithNamespaceModifierRenamePendingDelegate.Execute() )
1411 Возвращает FReply::Handled()
```

<a id="sym-390028"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1414 · function

```
TSharedPtr<SWidget> FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems(const TArray<FNiagaraParameterPanelItem> & Items,const TSharedPtr<FUICommandList> & ToolkitCommands)
```

AST · строки 1414–1493

```
1417 Если (Items.Num() == 1)
1419   Объявляет — const FNiagaraParameterPanelItem& SelectedItem = Items[0];
1420   Если (SelectedItem.ScriptVariable->GetIsStaticSwitch())
1423     Возвращает SNullWidget::NullWidget
1427   Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1428   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ToolkitCommands);
1429   Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditMenuHeader", "Edit"))
1431   Объявляет — FText CopyReferenceToolTip;
1432   Вызывает GetCanCopyParameterReferenceAndToolTip(SelectedItem, CopyReferenceToolTip)
1433   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None, LOCTEXT("CopyReference", "Copy Reference"), CopyReferenceToolTip)
1435   Объявляет — FText DeleteToolTip;
1436   Вызывает GetCanDeleteParameterAndToolTip(SelectedItem, DeleteToolTip)
1437   Вызывает MenuBuilder.AddMenuEntry(FNiagaraParameterPanelCommands::Get().DeleteItem, NAME_None, TAttribute<FText>(), DeleteToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"))
1439   Объявляет — FText RenameToolTip;
1440   Вызывает GetCanRenameParameterAndToolTip(SelectedItem, FText(), false, RenameToolTip)
1441   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("Rename", "Rename"), RenameToolTip)
1444   Вызывает MenuBuilder.AddMenuSeparator()
1446   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespace", "Change Namespace"), LOCTEXT("ChangeNamespaceToolTip", "Select a new namespace for the selected parameter."), FNewMenuDelegate::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::GetChangeNamespaceSubMenu, false, SelectedItem))
1451   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespaceModifier", "Change Namespace Modifier"), LOCTEXT("ChangeNamespaceModifierToolTip", "Edit the namespace modifier for the selected parameter."), FNewMenuDelegate::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::GetChangeNamespaceModifierSubMenu, false, SelectedItem))
1456   Вызывает MenuBuilder.AddMenuSeparator()
1457   Объявляет — bool bCanDebugParameter = GetCanDebugParameters(Items);
1458   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DebugParameter", "Watch Parameter In Niagara Debugger"), LOCTEXT("DebugParameterToolTip", "Open the Niagara Debugger and add this Parameter to the list of tracked parameters.\r\nParticles parameters will show up alongside each particle.\r\nSystem, Emitter, and User parameters will be attached to the System in the world."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::DebugParameters, Items), FCanExecuteAction::CreateLambda([bCanDebugParameter]() {return bCanDebugParameter; })))
1466   Вызывает MenuBuilder.AddMenuSeparator()
1468   Объявляет — FText DuplicateToolTip;
1469   Объявляет — bool bCanDuplicateParameter = GetCanDuplicateParameterAndToolTip(Items, DuplicateToolTip);
1470   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateParameter", "Duplicate"), DuplicateToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction( FExecuteAction::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::DuplicateParameters, Items), FCanExecuteAction::CreateLambda([bCanDuplicateParameter](){return bCanDuplicateParameter;})))
1478   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DuplicateToNewNamespace", "Duplicate to Namespace"), LOCTEXT("DuplicateToNewNamespaceToolTip", "Duplicate this parameter to a new namespace."), FNewMenuDelegate::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::GetChangeNamespaceSubMenu, true, SelectedItem))
1483   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DuplicateWithNewNamespaceModifier", "Duplicate with Namespace Modifier"), LOCTEXT("DupilcateWithNewNamespaceModifierToolTip", "Duplicate this parameter with a different namespace modifier."), FNewMenuDelegate::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::GetChangeNamespaceModifierSubMenu, true, SelectedItem))
1488   Вызывает MenuBuilder.EndSection()
1489   Возвращает MenuBuilder.MakeWidget()
1492 Возвращает SNullWidget::NullWidget
```

<a id="sym-390029"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559070e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1464 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559070e02()
```

Лямбда AST · строки 1464–1464

```
1464 Захват лямбды — [bCanDebugParameter]
1464 Возвращает bCanDebugParameter
```

<a id="sym-390030"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559070f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1476 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559070f02()
```

Лямбда AST · строки 1476–1476

```
1476 Захват лямбды — [bCanDuplicateParameter]
1476 Возвращает bCanDuplicateParameter
```

<a id="sym-390031"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetParameterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1495 · function

```
FNiagaraParameterUtilities::EParameterContext FNiagaraSystemToolkitParameterPanelViewModel::GetParameterContext() const
```

AST · строки 1495–1504

```
1497 Объявляет — TSharedPtr<class FNiagaraScratchPadScriptViewModel> ScratchPadScriptVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1498 Если (ScratchPadScriptVM.IsValid())
1500   Возвращает FNiagaraParameterUtilities::EParameterContext::Script
1503 Возвращает FNiagaraParameterUtilities::EParameterContext::System
```

<a id="sym-390032"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::DebugParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1506 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::DebugParameters(const TArray<FNiagaraParameterPanelItem> Items) const
```

AST · строки 1506–1528

```
1508 Объявляет — TArray<FNiagaraVariableBase> Attributes;
1509 Перебор — for (const FNiagaraParameterPanelItem& Item : Items)
1511   Вызывает Attributes.Emplace(Item.GetVariable())
1514 Объявляет — const TArray<FGuid> EmitterHandles = SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
1515 Объявляет — UNiagaraSystem* System = &SystemViewModel->GetSystem();
1516 Если (System)
1518   Объявляет — TArray< FNiagaraEmitterHandle> Handles;
1519   Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
1521     Если (EmitterHandles.Contains(Handle.GetId() ))
1522       Вызывает Handles.Add(Handle)
1524   Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
1525     Вызывает SNiagaraDebugger::InvokeDebugger(System, Handles, Attributes)
```

<a id="sym-390033"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1530 · function

```
const TArray<FNiagaraParameterPanelCategory> & FNiagaraSystemToolkitParameterPanelViewModel::GetDefaultCategories() const
```

Границы Ctags · строки 1530–1551

```
1533 Объявляет — bool bForceScript = false;
1534 Объявляет — bool bForceSystem = false;
1536 Если (ActiveSectionIndex == ActiveScriptIdx && ActiveScriptIdx != -1)
1537   Записывает в bForceScript значение true
1538 Иначе
1538   Если (ActiveSectionIndex == ActiveSystemIdx && ActiveSystemIdx != -1)
1539     Записывает в bForceSystem значение true
1541 Если (bForceScript)
1543   Записывает в CachedCurrentCategories значение FNiagaraSystemToolkitParameterPanelViewModel::DefaultAdvancedScriptCategories
1545 Иначе
1547   Записывает в CachedCurrentCategories значение FNiagaraSystemToolkitParameterPanelViewModel::DefaultAdvancedCategories
1550 Возвращает CachedCurrentCategories
```

<a id="sym-390034"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1553 · function

```
FMenuAndSearchBoxWidgets FNiagaraSystemToolkitParameterPanelViewModel::GetParameterMenu(FNiagaraParameterPanelCategory Category)
```

AST · строки 1553–1586

```
1555 Объявляет — const bool bRequestRename = true;
1556 Объявляет — const bool bSkipSubscribedLibraries = false;
1557 Объявляет — const bool bMakeUniqueName = true;
1560 Объявляет — TSet<FName> AdditionalCulledParameterNames;
1561 Перебор — for (UNiagaraScriptVariable* EditorOnlyScriptVar : SystemViewModel->GetEditorOnlyParametersAdapter()->GetParameters())
1563   Вызывает AdditionalCulledParameterNames.Add(EditorOnlyScriptVar->Variable.GetName())
1566 Объявляет — TSharedPtr<SNiagaraAddParameterFromPanelMenu> MenuWidget = SAssignNew(ParameterMenuWidget, SNiagaraAddParameterFromPanelMenu) .Graphs(GetEditableGraphsConst()) .AvailableParameterDefinitions(SystemViewModel->GetAvailableParameterDefinitions(bSkipSubscribedLibraries)) .SubscribedParameterDefinitions(SystemViewModel->GetSubscribedParameterDefinitions()) .OnNewParameterRequested(this, &FNiagaraSystemToolkitParameterPanelViewModel::AddParameter, Category, bRequestRename, bMakeUniqueName) .OnSpecificParameterRequested(this, &FNiagaraSystemToolkitParameterPanelViewModel::FindOrAddParameter, Category) .OnAddScriptVar(this, &FNiagaraSystemToolkitParameterPanelViewModel::AddScriptVariable) .OnAddParameterDefinitions(this, &FNiagaraSystemToolkitParameterPanelViewModel::AddParameterDefinitions) .OnAllowMakeType(this, &INiagaraParameterPanelViewModel::CanAddType, TOptional<FNiagaraParameterPanelCategory>(Category)) .NamespaceId(Category.NamespaceMetaData.GetGuid()) .ShowNamespaceCategory(false) .ShowGraphParameters(false) .AutoExpandMenu(false) .AdditionalCulledParameterNames(AdditionalCulledParameterNames);
1581 Записывает в ParameterMenuSearchBoxWidget значение MenuWidget->GetSearchBox()
1582 Объявляет — FMenuAndSearchBoxWidgets MenuAndSearchBoxWidgets;
1583 Записывает в MenuAndSearchBoxWidgets.MenuWidget значение MenuWidget
1584 Записывает в MenuAndSearchBoxWidgets.MenuSearchBoxWidget значение ParameterMenuSearchBoxWidget
1585 Возвращает MenuAndSearchBoxWidgets
```

<a id="sym-390035"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1588 · function

```
FReply FNiagaraSystemToolkitParameterPanelViewModel::HandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 1588–1610

```
1590 Объявляет — TSharedPtr<FNiagaraParameterGraphDragOperation> ParameterGraphDragDropOperation = StaticCastSharedPtr<FNiagaraParameterGraphDragOperation>(DragDropOperation);
1591 Если (ParameterGraphDragDropOperation.IsValid() == false)
1593   Возвращает FReply::Handled()
1596 Объявляет — TSharedPtr<FEdGraphSchemaAction> SourceAction = ParameterGraphDragDropOperation->GetSourceAction();
1597 Если (SourceAction.IsValid() == false)
1599   Возвращает FReply::Handled()
1602 Объявляет — TSharedPtr<FNiagaraParameterAction> SourceParameterAction = StaticCastSharedPtr<FNiagaraParameterAction>(SourceAction);
1603 Если (SourceParameterAction.IsValid() == false)
1605   Возвращает FReply::Handled()
1608 Вызывает AddScriptVariable(SourceParameterAction->GetScriptVar())
1609 Возвращает FReply::Handled()
```

<a id="sym-390036"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1612 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

AST · строки 1612–1646

```
1614 Если (DragDropOperation->IsOfType<FNiagaraParameterGraphDragOperation>() == false)
1616   Возвращает false
1618 Объявляет — TSharedPtr<FNiagaraParameterGraphDragOperation> ParameterGraphDragDropOperation = StaticCastSharedPtr<FNiagaraParameterGraphDragOperation>(DragDropOperation);
1620 Объявляет — const TSharedPtr<FEdGraphSchemaAction>& SourceAction = ParameterGraphDragDropOperation->GetSourceAction();
1621 Если (SourceAction.IsValid() == false)
1623   Возвращает false
1626 Если (SourceAction->GetTypeId() != FNiagaraEditorStrings::FNiagaraParameterActionId)
1628   Возвращает false
1630 Объявляет — const TSharedPtr<FNiagaraParameterAction>& SourceParameterAction = StaticCastSharedPtr<FNiagaraParameterAction>(SourceAction);
1632 Объявляет — const UNiagaraScriptVariable* ScriptVar = SourceParameterAction->GetScriptVar();
1633 Если (ScriptVar == nullptr)
1635   Возвращает false
1639 Объявляет — const FNiagaraVariable& Parameter = ScriptVar->Variable;
1640 Если (SystemViewModel->GetAllScriptVars().ContainsByPredicate([Parameter](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Variable == Parameter; }))
1642   Возвращает false
1645 Возвращает true
```

<a id="sym-390037"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanHandleDragDropOperation::__anon9bb559071002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1640 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetCanHandleDragDropOperation::__anon9bb559071002(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 1640–1640

```
1640 Захват лямбды — [Parameter]
1640 Возвращает ScriptVar->Variable == Parameter
```

<a id="sym-390038"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::RefreshDueToActiveDocumentChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1650 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::RefreshDueToActiveDocumentChanged()
```

AST · строки 1650–1662

```
1654 Если (SystemViewModel->GetDocumentViewModel()->IsPrimaryDocumentActive())
1656   Вызывает SetActiveSection(LastActiveSystemSectionIdx)
1658 Иначе
1660   Вызывает SetActiveSection(ActiveScriptIdx)
```

<a id="sym-390039"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1664 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip) const
```

Возвращает результат FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem с аргументами ItemToModify, NewNamespace, OutCanSetParameterNamespaceToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1664–1667

```
1666 Возвращает FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem(ItemToModify, NewNamespace, OutCanSetParameterNamespaceToolTip)
```

<a id="sym-390040"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1669 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

Возвращает результат FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem с аргументами CachedViewedItems, ItemToModify, NamespaceModifier, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1669–1672

```
1671 Возвращает FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem(CachedViewedItems, ItemToModify, NamespaceModifier, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip)
```

<a id="sym-390041"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1674 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

Возвращает результат FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem с аргументами ItemToModify, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1674–1677

```
1676 Возвращает FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem(ItemToModify, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip)
```

<a id="sym-390042"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1679 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode(UNiagaraNodeAssignment * AssignmentNode,const TSharedPtr<SComboButton> & AddButton)
```

AST · строки 1679–1757

```
1681 Объявляет — auto AddParameterLambda = [this, AssignmentNode](FNiagaraVariable NewParameter) { // If an assignment target is already setting the associated parameter, make a unique name here so that the assignment target is valid. // Because the unique name is made before calling FNiagaraSystemToolkitParameterPanelViewModel::AddParameter, pass bMakeUniqueName = false. if (AssignmentNode->GetAssignmentTargets().Contains(NewParameter)) { TSet<FName> Names; UNiagaraEditorParametersAdapter* EditorParametersAdapter = SystemViewModel->GetEditorOnlyParametersAdapter(); TArray<TObjectPtr<UNiagaraScriptVariable>>& EditorOnlyScriptVars = EditorParametersAdapter->GetParameters(); for (UNiagaraScriptVariable* ScriptVar : EditorOnlyScriptVars) { Names.Add(ScriptVar->Variable.GetName()); } NewParameter.SetName(FNiagaraUtilities::GetUniqueName(NewParameter.GetName(), Names)); } const FString VarDefaultValue = FNiagaraConstants::GetAttributeDefaultValue(NewParameter); FNiagaraParameterPanelCategory TempCategory = FNiagaraParameterPanelCategory(FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(NewParameter.GetName())); const bool bRequestRename = true; const bool bMakeUniqueName = false; AddParameter(NewParameter, TempCategory, bRequestRename, bMakeUniqueName); AssignmentNode->AddParameter(NewParameter, VarDefaultValue); };
1704 Объявляет — auto AddExistingParameterLambda = [this, AssignmentNode](const FNiagaraVariable& NewParameter) { // If an assignment target is already setting the associated parameter, we simply don't do anything if (AssignmentNode->GetAssignmentTargets().Contains(NewParameter)) { return; } const FString VarDefaultValue = FNiagaraConstants::GetAttributeDefaultValue(NewParameter); FNiagaraParameterPanelCategory TempCategory = FNiagaraParameterPanelCategory(FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(NewParameter.GetName())); FindOrAddParameter(NewParameter, TempCategory); AssignmentNode->AddParameter(NewParameter, VarDefaultValue); };
1717 Объявляет — auto AddScriptVarLambda = [this, AssignmentNode](const UNiagaraScriptVariable* NewScriptVar) { const FString VarDefaultValue = FNiagaraConstants::GetAttributeDefaultValue(NewScriptVar->Variable); AddScriptVariable(NewScriptVar); AssignmentNode->AddParameter(NewScriptVar->Variable, VarDefaultValue); };
1724 Объявляет — TArray<UNiagaraGraph*> InGraphs = { AssignmentNode->GetNiagaraGraph() };
1725 Объявляет — UNiagaraSystem* OwningSystem = AssignmentNode->GetTypedOuter<UNiagaraSystem>();
1727 Объявляет — const bool bSkipSubscribedLibraries = false;
1728 Объявляет — const bool bIsParameterRead = true;
1729 Объявляет — FGuid NamespaceId;
1732 Объявляет — TSet<FName> AdditionalCulledParameterNames;
1733 Перебор — for (const FNiagaraVariable& AssignmentTargetVar : AssignmentNode->GetAssignmentTargets())
1735   Вызывает AdditionalCulledParameterNames.Add(AssignmentTargetVar.GetName())
1738 Объявляет — TSharedRef<SNiagaraAddParameterFromPanelMenu> MenuWidget = SNew(SNiagaraAddParameterFromPanelMenu) .Graphs(InGraphs) .AvailableParameterDefinitions(SystemViewModel->GetAvailableParameterDefinitions(bSkipSubscribedLibraries)) .SubscribedParameterDefinitions(SystemViewModel->GetSubscribedParameterDefinitions()) .OnNewParameterRequested_Lambda(AddParameterLambda) .OnSpecificParameterRequested_Lambda(AddExistingParameterLambda) .OnAddScriptVar_Lambda(AddScriptVarLambda) .OnAddParameterDefinitions(this, &FNiagaraSystemToolkitParameterPanelViewModel::AddParameterDefinitions) .OnAllowMakeType(this, &INiagaraParameterPanelViewModel::CanAddType, TOptional<FNiagaraParameterPanelCategory>()) .AllowCreatingNew(true) .NamespaceId(FNiagaraEditorUtilities::GetNamespaceIdForUsage(FNiagaraStackGraphUtilities::GetOutputNodeUsage(*AssignmentNode))) .ShowNamespaceCategory(false) .ShowGraphParameters(false) .AutoExpandMenu(false) .AdditionalCulledParameterNames(AdditionalCulledParameterNames) .AssignmentNode(AssignmentNode);
1755 Вызывает AddButton->SetMenuContentWidgetToFocus(MenuWidget->GetSearchBox())
1756 Возвращает MenuWidget
```

<a id="sym-390043"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode::__anon9bb559071102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1681 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode::__anon9bb559071102(FNiagaraVariable NewParameter)
```

Лямбда AST · строки 1681–1702

```
1681 Захват лямбды — [this, AssignmentNode]
1684 Если (AssignmentNode->GetAssignmentTargets().Contains(NewParameter))
1686   Объявляет — TSet<FName> Names;
1687   Объявляет — UNiagaraEditorParametersAdapter* EditorParametersAdapter = SystemViewModel->GetEditorOnlyParametersAdapter();
1688   Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>>& EditorOnlyScriptVars = EditorParametersAdapter->GetParameters();
1689   Перебор — for (UNiagaraScriptVariable* ScriptVar : EditorOnlyScriptVars)
1691     Вызывает Names.Add(ScriptVar->Variable.GetName())
1693   Вызывает NewParameter.SetName(FNiagaraUtilities::GetUniqueName(NewParameter.GetName(), Names))
1696 Объявляет — const FString VarDefaultValue = FNiagaraConstants::GetAttributeDefaultValue(NewParameter);
1697 Объявляет — FNiagaraParameterPanelCategory TempCategory = FNiagaraParameterPanelCategory(FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(NewParameter.GetName()));
1698 Объявляет — const bool bRequestRename = true;
1699 Объявляет — const bool bMakeUniqueName = false;
1700 Вызывает AddParameter(NewParameter, TempCategory, bRequestRename, bMakeUniqueName)
1701 Вызывает AssignmentNode->AddParameter(NewParameter, VarDefaultValue)
```

<a id="sym-390044"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode::__anon9bb559071202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1704 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode::__anon9bb559071202(const FNiagaraVariable& NewParameter)
```

Лямбда AST · строки 1704–1715

```
1704 Захват лямбды — [this, AssignmentNode]
1706 Если (AssignmentNode->GetAssignmentTargets().Contains(NewParameter))
1708   Завершает вызов без значения
1711 Объявляет — const FString VarDefaultValue = FNiagaraConstants::GetAttributeDefaultValue(NewParameter);
1712 Объявляет — FNiagaraParameterPanelCategory TempCategory = FNiagaraParameterPanelCategory(FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(NewParameter.GetName()));
1713 Вызывает FindOrAddParameter(NewParameter, TempCategory)
1714 Вызывает AssignmentNode->AddParameter(NewParameter, VarDefaultValue)
```

<a id="sym-390045"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode::__anon9bb559071302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1717 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode::__anon9bb559071302(const UNiagaraScriptVariable* NewScriptVar)
```

Лямбда AST · строки 1717–1721

```
1717 Захват лямбды — [this, AssignmentNode]
1718 Объявляет — const FString VarDefaultValue = FNiagaraConstants::GetAttributeDefaultValue(NewScriptVar->Variable);
1719 Вызывает AddScriptVariable(NewScriptVar)
1720 Вызывает AssignmentNode->AddParameter(NewScriptVar->Variable, VarDefaultValue)
```

<a id="sym-390046"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1759 · function

```
TArray<FNiagaraVariable> FNiagaraSystemToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters() const
```

AST · строки 1759–1767

```
1761 Объявляет — TArray<FNiagaraVariable> OutStaticSwitchParameters;
1762 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
1764   Вызывает OutStaticSwitchParameters.Append(Graph->FindStaticSwitchInputs())
1766 Возвращает OutStaticSwitchParameters
```

<a id="sym-390047"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1769 · function

```
const TArray<FNiagaraGraphParameterReference> FNiagaraSystemToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

AST · строки 1769–1776

```
1771 Объявляет — const FNiagaraParameterPanelItem& ParameterPanelItem = static_cast<const FNiagaraParameterPanelItem&>(Item);
1772 Объявляет — bool bGetReferencesAcrossAllGraphs = ParameterPanelItem.bExternallyReferenced == false;
1774 Объявляет — ENiagaraGetGraphParameterReferencesMode GetGraphParameterReferencesMode = bGetReferencesAcrossAllGraphs ? ENiagaraGetGraphParameterReferencesMode::AllGraphs : ENiagaraGetGraphParameterReferencesMode::SelectedGraphs;
1775 Возвращает SystemViewModel->GetGraphParameterReferences(Item.GetVariable(), GetGraphParameterReferencesMode)
```

<a id="sym-390048"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1778 · function

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraSystemToolkitParameterPanelViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

Возвращает результат SystemViewModel->GetAvailableParameterDefinitions с аргументами bSkipSubscribedParameterDefinitions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1778–1781

```
1780 Возвращает SystemViewModel->GetAvailableParameterDefinitions(bSkipSubscribedParameterDefinitions)
```

<a id="sym-390049"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::UpdateCategoryExpansionState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1783 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::UpdateCategoryExpansionState(const FNiagaraParameterPanelCategory & Category,bool bIsExpanded)
```

AST · строки 1783–1801

```
1786 Если (Sections.IsValidIndex(ActiveSectionIndex))
1788   Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
1789   Объявляет — bool bAdded = false;
1790   Объявляет — FNiagaraParameterPanelSectionStorage& Storage = Settings->FindOrAddParameterPanelSectionStorage(Sections[ActiveSectionIndex].SectionId, bAdded);
1791   Если (bIsExpanded)
1793     Вызывает Storage.ExpandedCategories.AddUnique(Category.NamespaceMetaData.GetGuid())
1795   Иначе
1797     Вызывает Storage.ExpandedCategories.Remove(Category.NamespaceMetaData.GetGuid())
1799   Вызывает Settings->SaveConfig()
```

<a id="sym-390050"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::IsCategoryExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1803 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::IsCategoryExpandedByDefault(const FNiagaraParameterPanelCategory & Category) const
```

AST · строки 1803–1817

```
1806 Если (Sections.IsValidIndex(ActiveSectionIndex))
1808   Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
1809   Объявляет — bool bAdded = false;
1810   Объявляет — FNiagaraParameterPanelSectionStorage& Storage = Settings->FindOrAddParameterPanelSectionStorage(Sections[ActiveSectionIndex].SectionId, bAdded);
1811   Если (Storage.ExpandedCategories.Contains(Category.NamespaceMetaData.GetGuid()))
1813     Возвращает true
1816 Возвращает false
```

<a id="sym-390051"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetAllGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1819 · function

```
const TArray<UNiagaraGraph * > FNiagaraSystemToolkitParameterPanelViewModel::GetAllGraphsConst() const
```

Возвращает результат SystemViewModel->GetAllGraphs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает SystemViewModel->GetAllGraphs()
```

<a id="sym-390052"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1824 · function

```
TArray<UNiagaraGraph * > FNiagaraSystemToolkitParameterPanelViewModel::GetEditableGraphs() const
```

Возвращает результат SystemViewModel->GetSelectedGraphs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1824–1827

```
1826 Возвращает SystemViewModel->GetSelectedGraphs()
```

<a id="sym-390053"></a>

## INiagaraParameterPanelViewModel::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1829 · function

```
void INiagaraParameterPanelViewModel::SetActiveSection(int32 InSection)
```

AST · строки 1829–1843

```
1831 Объявляет — int32 OldActiveSectionIndex = ActiveSectionIndex;
1833 Если (Sections.IsValidIndex(InSection))
1835   Записывает в ActiveSectionIndex значение InSection
1839 Если (OldActiveSectionIndex != ActiveSectionIndex)
1841   Вызывает RefreshFullNextTick(true)
```

<a id="sym-390054"></a>

## INiagaraParameterPanelViewModel::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1845 · function

```
void INiagaraParameterPanelViewModel::SetActiveSection(FText & InSection)
```

AST · строки 1845–1855

```
1847 Цикл — for (int32 Idx = 0; Idx <Sections.Num(); Idx++)
1849   Если (Sections[Idx].DisplayName.EqualTo(InSection))
1851     Вызывает SetActiveSection(Idx)
1852     Завершает вызов без значения
```

<a id="sym-390055"></a>

## INiagaraParameterPanelViewModel::GetTooltipForSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1857 · function

```
FText INiagaraParameterPanelViewModel::GetTooltipForSection(FText & InSection) const
```

AST · строки 1857–1866

```
1859 Цикл — for (int32 i = 0; i < Sections.Num(); i++)
1861   Если (Sections[i].DisplayName.EqualTo(InSection))
1862     Возвращает Sections[i].Description
1865 Возвращает FText::GetEmpty()
```

<a id="sym-390056"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1867 · function

```
TArray<FNiagaraParameterPanelItem> FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems() const
```

AST · строки 1867–2393

```
1869 Объявляет — bool bForceScript = false;
1870 Объявляет — bool bForceSystem = false;
1871 Если (ActiveSectionIndex == ActiveScriptIdx && ActiveScriptIdx != -1)
1872   Записывает в bForceScript значение true
1873 Иначе
1873   Если (ActiveSectionIndex == ActiveSystemIdx && ActiveSystemIdx != -1)
1874     Записывает в bForceSystem значение true
1879 Если (CachedCurrentCategories.Num() == 0)
1881   Вызывает GetDefaultCategories()
1885 Объявляет — TMap<FNiagaraVariable, FNiagaraParameterPanelItem> VisitedParameterToItemMap;
1886 Объявляет — TMap<FNiagaraVariable, TObjectPtr<UNiagaraScriptVariable>> ParameterToScriptVariableMap;
1887 Объявляет — TArray<UNiagaraGraph*> EditableGraphs = GetEditableGraphsConst();
1888 Объявляет — TArray<UNiagaraGraph*> AllGraphs = GetAllGraphsConst();
1890 Объявляет — TArray<UNiagaraGraph*> GraphsToCheck;
1892 Объявляет — UNiagaraSystemSelectionViewModel* SelectionViewModel = SystemViewModel->GetSelectionViewModel();
1893 Если (SelectionViewModel->GetSystemIsSelected() == false && SelectionViewModel->GetSelectedEmitterHandleIds().Num() == 0)
1895   Записывает в GraphsToCheck значение AllGraphs
1897 Иначе
1899   Записывает в GraphsToCheck значение EditableGraphs
1903 Перебор — for (const UNiagaraGraph* GraphToCheck : GraphsToCheck)
1905   Вызывает ParameterToScriptVariableMap.Append(GraphToCheck->GetAllMetaData())
1907 Вызывает ParameterToScriptVariableMap.Append(TransientParameterToScriptVarMap)
1910 Объявляет — auto CollectParamStore = [this, &ParameterToScriptVariableMap, &VisitedParameterToItemMap](const FNiagaraParameterStore* ParamStore){ TArray<FNiagaraVariable> Vars; ParamStore->GetParameters(Vars); for (const FNiagaraVariable& Var : Vars) { UNiagaraScriptVariable* ScriptVar = FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(Var, SystemViewModel); FNiagaraParameterPanelItem Item; Item.ScriptVariable = ScriptVar; Item.NamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Var.GetName()); // Determine whether the item is name aliasing a parameter definition's parameter. Item.DefinitionMatchState = FNiagaraParameterDefinitionsUtilities::GetDefinitionMatchStateForParameter(ScriptVar->Variable); VisitedParameterToItemMap.Add(Var, Item); } };
1929 Если (bForceSystem)
1931   Вызывает CollectParamStore(&SystemViewModel->GetSystem().GetExposedParameters())
1934 Если (bForceSystem)
1937   Перебор — for (UNiagaraScriptVariable* EditorOnlyScriptVar : SystemViewModel->GetEditorOnlyParametersAdapter()->GetParameters())
1939     Вызывает ParameterToScriptVariableMap.Add(EditorOnlyScriptVar->Variable, EditorOnlyScriptVar)
1941     Объявляет — const FNiagaraVariable& Var = EditorOnlyScriptVar->Variable;
1942     Объявляет — FNiagaraParameterPanelItem Item;
1943     Записывает в Item.ScriptVariable значение EditorOnlyScriptVar
1944     Записывает в Item.NamespaceMetaData значение FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Var.GetName())
1947     Записывает в Item.DefinitionMatchState значение FNiagaraParameterDefinitionsUtilities::GetDefinitionMatchStateForParameter(EditorOnlyScriptVar->Variable)
1949     Вызывает VisitedParameterToItemMap.Add(Var, Item)
1953 Если (bForceSystem)
1956   Объявляет — TArray<FNiagaraVariable> VisitedInvalidParameters;
1959   Перебор — for (const UNiagaraGraph* GraphToCheck : GraphsToCheck)
1961     Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
1962     Вызывает GraphToCheck->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
1963     Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
1965       Объявляет — UNiagaraNode* NodeToTraverse = OutputNode;
1966       Если (OutputNode->GetUsage() == ENiagaraScriptUsage::SystemSpawnScript || OutputNode->GetUsage() == ENiagaraScriptUsage::SystemUpdateScript)
1969         Объявляет — UEdGraphPin* InputPin = FNiagaraStackGraphUtilities::GetParameterMapInputPin(*NodeToTraverse);
1970         Цикл с условием — while (NodeToTraverse != nullptr && InputPin != nullptr && InputPin->LinkedTo.Num() == 1 && (NodeToTraverse->IsA<UNiagaraNodeOutput>() || NodeToTraverse->IsA<UNiagaraNodeEmitter>()))
1973           Записывает в NodeToTraverse значение Cast<UNiagaraNode>(InputPin->LinkedTo[0]->GetOwningNode())
1974           Записывает в InputPin значение NodeToTraverse != nullptr ? FNiagaraStackGraphUtilities::GetParameterMapInputPin(*NodeToTraverse) : nullptr
1978       Если (NodeToTraverse == nullptr)
1980         Переходит к следующей итерации — continue;
1983       Объявляет — bool bIgnoreDisabled = true;
1984       Объявляет — FNiagaraParameterMapHistoryBuilder Builder;
1985       Объявляет — FVersionedNiagaraEmitter GraphOwningEmitter = GraphToCheck->GetOwningEmitter();
1986       Объявляет — FCompileConstantResolver ConstantResolver = GraphOwningEmitter.Emitter != nullptr ? FCompileConstantResolver(GraphOwningEmitter, OutputNode->GetUsage()) : FCompileConstantResolver();
1990       Вызывает Builder.SetIgnoreDisabled(bIgnoreDisabled)
1991       Записывает в *Builder.ConstantResolver значение ConstantResolver
1992       Объявляет — FName StageName;
1993       Объявляет — ENiagaraScriptUsage StageUsage = OutputNode->GetUsage();
1994       Если (StageUsage == ENiagaraScriptUsage::ParticleSimulationStageScript && GraphOwningEmitter.Emitter)
1996         Объявляет — UNiagaraSimulationStageBase* Base = GraphOwningEmitter.GetEmitterData()->GetSimulationStageById(OutputNode->GetUsageId());
1997         Если (Base)
1999           Записывает в StageName значение Base->GetStackContextReplacementName()
2002       Вызывает Builder.BeginUsage(StageUsage, StageName)
2003       Вызывает NodeToTraverse->BuildParameterMapHistory(Builder, true, true)
2004       Вызывает Builder.EndUsage()
2006       Если (Builder.Histories.Num() != 1)
2009         Вызывает ensureMsgf(false, TEXT("Encountered '%d' parameter map history when collecting parameters for system parameter panel view model, we expect only 1!"), Builder.Histories.Num())
2011       Если (Builder.Histories.Num() == 0)
2013         Переходит к следующей итерации — continue;
2017       Объявляет — TSet<UNiagaraGraph*> VisitedExternalGraphs;
2018       Перебор — for (const UEdGraphPin* MapPin : Builder.Histories[0].MapPinHistory)
2020         Объявляет — const UNiagaraNodeFunctionCall* MapPinOuterFunctionCallNode = Cast<UNiagaraNodeFunctionCall>(MapPin->GetOuter());
2021         Если (MapPinOuterFunctionCallNode != nullptr)
2023           Объявляет — UNiagaraGraph* VisitedExternalGraph = MapPinOuterFunctionCallNode->GetCalledGraph();
2024           Если (VisitedExternalGraph != nullptr)
2026             Вызывает VisitedExternalGraphs.Add(VisitedExternalGraph)
2030       Перебор — for (const UNiagaraGraph* VisitedExternalGraph : VisitedExternalGraphs)
2032         Вызывает ParameterToScriptVariableMap.Append(VisitedExternalGraph->GetAllMetaData())
2035       Объявляет — auto AddReadReference = [GraphToCheck](const FNiagaraParameterMapHistory::FReadHistory& History, FNiagaraParameterPanelItem& Item) { FNiagaraParameterReferencePath Source; Source.SourceObject = GraphToCheck; Source.ModuleName = History.ReadPin.ModuleName; if (Source.ModuleName == NAME_None && History.ReadPin.Pin->LinkedTo.Num() > 0) { // use the name of the module input for usages as stack function inputs Source.ModuleName = History.ReadPin.Pin->LinkedTo[0]->PinName; // find the name of the module this belongs to when used in a dynamic input TArray<UEdGraphNode*> NodesToCheck; NodesToCheck.Add(History.ReadPin.Pin->LinkedTo[0]->GetOwningNode()); int32 NodeIndex = 0; while (NodesToCheck.IsValidIndex(NodeIndex)) { if (UNiagaraNode* Node = Cast<UNiagaraNode>(NodesToCheck[NodeIndex])) { if (UNiagaraNodeFunctionCall* FunctionNode = Cast<UNiagaraNodeFunctionCall>(Node)) { const bool bIsModuleFunctionScript = FunctionNode->FunctionScript && FunctionNode->FunctionScript->IsModuleScript(); if (FunctionNode->IsNodeEnabled() && bIsModuleFunctionScript) { // Found the module FString CurrentName = Source.ModuleName.ToString(); if (!CurrentName.StartsWith(FunctionNode->GetFunctionName())) { Source.ModuleName = FName("[" + FunctionNode->GetFunctionName() + "] " + CurrentName); } break; } } if (UEdGraphPin* OutputPin = FNiagaraStackGraphUtilities::GetParameterMapOutputPin(*Node)) { for (UEdGraphPin* LinkedPin : OutputPin->LinkedTo) { NodesToCheck.AddUnique(LinkedPin->GetOwningNode()); } } } NodeIndex++; } } Item.AddToReadCount(Source); };
2080       Объявляет — auto AddWriteReference = [GraphToCheck](const FNiagaraParameterMapHistory::FModuleScopedPin& History, FNiagaraParameterPanelItem& Item) { if (Cast<UNiagaraNodeParameterMapGet>(History.Pin->GetOwningNode())) { // ignore writes from map get nodes, as it's just the default value pin return; } Item.AddToWriteCount(FNiagaraParameterReferencePath(GraphToCheck, History.ModuleName)); };
2090       Объявляет — const TArray<FName>& CustomIterationSourceNamespaces = Builder.Histories[0].IterationNamespaceOverridesEncountered;
2091       Цикл — for (int32 VariableIndex = 0; VariableIndex < Builder.Histories[0].Variables.Num(); VariableIndex++)
2093         Объявляет — const FNiagaraVariable& Var = Builder.Histories[0].Variables[VariableIndex];
2095         Если (VisitedInvalidParameters.Contains(Var))
2097           Переходит к следующей итерации — continue;
2100         Объявляет — TArray<TNiagaraParameterMapHistory<FNiagaraCompilationGraphBridge>::FReadHistory> ReadHistory = Builder.Histories[0].PerVariableReadHistory[VariableIndex];
2101         Объявляет — TArray<TModuleScopedPin<UEdGraphPin>> WriteHistory = Builder.Histories[0].PerVariableWriteHistory[VariableIndex];
2102         Объявляет — FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(Var);
2104         Если (ItemPtr == nullptr)
2108           Объявляет — FNiagaraNamespaceMetadata CandidateNamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Var.GetName());
2109           Если (CachedCurrentCategories.Contains(FNiagaraParameterPanelCategory(CandidateNamespaceMetaData)) == false)
2111             Вызывает VisitedInvalidParameters.Add(Var)
2112             Переходит к следующей итерации — continue;
2116           Объявляет — TObjectPtr<UNiagaraScriptVariable> const* ScriptVarPtr = ParameterToScriptVariableMap.Find(Var);
2117           Объявляет — UNiagaraScriptVariable* ScriptVar;
2118           Если (ScriptVarPtr != nullptr)
2120             Записывает в ScriptVar значение *ScriptVarPtr
2122           Иначе
2125             Записывает в ScriptVar значение NewObject<UNiagaraScriptVariable>(GetTransientPackage())
2126             Вызывает ScriptVar->AddToRoot()
2127             Вызывает ScriptVar->Init(Var, FNiagaraVariableMetaData())
2128             Вызывает TransientParameterToScriptVarMap.Add(Var, ScriptVar)
2131           Объявляет — FNiagaraParameterPanelItem Item = FNiagaraParameterPanelItem();
2132           Записывает в Item.ScriptVariable значение ScriptVar
2133           Записывает в Item.NamespaceMetaData значение CandidateNamespaceMetaData
2134           Записывает в Item.bExternallyReferenced значение false
2137           Записывает в Item.bSourcedFromCustomStackContext значение false
2138           Перебор — for (const FName CustomIterationNamespace : CustomIterationSourceNamespaces)
2140             Если (Var.IsInNameSpace(CustomIterationNamespace))
2142               Записывает в Item.bSourcedFromCustomStackContext значение true
2143               Выходит из ближайшего цикла или switch — break;
2148           Записывает в Item.DefinitionMatchState значение FNiagaraParameterDefinitionsUtilities::GetDefinitionMatchStateForParameter(Item.ScriptVariable->Variable)
2150           Записывает в ItemPtr значение &VisitedParameterToItemMap.Add(Var, Item)
2153         Если (!ItemPtr->bExternallyReferenced)
2155           Объявляет — bool bVarOnlyInTopLevelGraph = true;
2156           Если (!bForceScript)
2158             Перебор — for (FNiagaraParameterMapHistory::FModuleScopedPin& WritePin : WriteHistory)
2160               Объявляет — UEdGraphNode* VariableOwningNode = WritePin.Pin->GetOwningNode();
2161               Обновляет bVarOnlyInTopLevelGraph операцией &= с AllGraphs.Contains(static_cast<const UNiagaraGraph*>(VariableOwningNode->GetGraph()))
2163             Перебор — for (FNiagaraParameterMapHistory::FReadHistory& ReadPins : ReadHistory)
2165               Объявляет — UEdGraphNode* VariableOwningNode = ReadPins.ReadPin.Pin->GetOwningNode();
2166               Обновляет bVarOnlyInTopLevelGraph операцией &= с !AllGraphs.Contains(static_cast<const UNiagaraGraph*>(VariableOwningNode->GetGraph()))
2170           Записывает в ItemPtr->bExternallyReferenced значение !bVarOnlyInTopLevelGraph
2174         Перебор — for (const FNiagaraParameterMapHistory::FReadHistory& History : ReadHistory)
2176           Вызывает AddReadReference(History, *ItemPtr)
2178         Перебор — for (const FNiagaraParameterMapHistory::FModuleScopedPin& History : WriteHistory)
2180           Вызывает AddWriteReference(History, *ItemPtr)
2187   Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterViewModel : SystemViewModel->GetEmitterHandleViewModels())
2189     Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterViewModel->GetEmitterHandle();
2190     Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle && EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless ? EmitterHandle->GetStatelessEmitter() : nullptr;
2191     Если (StatelessEmitter == nullptr)
2193       Переходит к следующей итерации — continue;
2196     Если (SelectionViewModel->GetSelectedEmitterHandleIds().Num() != 0)
2198       Если (!SelectionViewModel->GetSelectedEmitterHandleIds().Contains(EmitterHandle->GetId()))
2200         Переходит к следующей итерации — continue;
2204     Вызывает StatelessEmitter->GatherSimulationAttributeReferences( [&](FName OwnerName, const FNiagaraVariableBase& Variable, bool bRead, bool bWrite) { if (VisitedInvalidParameters.Contains(Variable)) { return; } FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(Variable); if (ItemPtr == nullptr) { UNiagaraScriptVariable* ScriptVariable = NewObject<UNiagaraScriptVariable>(GetTransientPackage()); ScriptVariable->AddToRoot(); ScriptVariable->Init(Variable, FNiagaraVariableMetaData()); TransientParameterToScriptVarMap.Add(Variable, ScriptVariable); FNiagaraNamespaceMetadata CandidateNamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Variable.GetName()); if (CachedCurrentCategories.Contains(FNiagaraParameterPanelCategory(CandidateNamespaceMetaData)) == false) { VisitedInvalidParameters.Add(Variable); return; } FNiagaraParameterPanelItem Item; Item.ScriptVariable = ScriptVariable; Item.NamespaceMetaData = CandidateNamespaceMetaData; ItemPtr = &VisitedParameterToItemMap.Add(Variable, Item); } if (bRead) { ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(StatelessEmitter, OwnerName)); } if (bWrite) { ItemPtr->AddToWriteCount(FNiagaraParameterReferencePath(StatelessEmitter, OwnerName)); } } )
2246   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterVMS : SystemViewModel->GetEmitterHandleViewModels())
2248     Если (!EmitterVMS.Get().IsValid() || !EmitterVMS.Get().GetIsEnabled() || !EmitterVMS.Get().GetEmitterHandle())
2250       Переходит к следующей итерации — continue;
2253     Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterVMS.Get().GetEmitterHandle();
2254     Объявляет — UObject* SourceObject = EmitterHandle->GetEmitterBase();
2255     Если (const FVersionedNiagaraEmitterData* EmitterData = EmitterVMS.Get().GetEmitterHandle()->GetEmitterData())
2257       Если (UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(EmitterData->GraphSource))
2259         Записывает в SourceObject значение ScriptSource->NodeGraph
2263     Объявляет — FNiagaraAliasContext ResolveAliasesContext(FNiagaraAliasContext::ERapidIterationParameterMode::EmitterOrParticleScript);
2264     Вызывает ResolveAliasesContext.ChangeEmitterNameToEmitter(EmitterHandle->GetUniqueInstanceName())
2266     Вызывает EmitterHandle->ForEachEnabledRendererWithIndex( [&](const UNiagaraRendererProperties* RenderProperties, int32 RendererIndex) { TArray<FNiagaraVariable> BoundAttributes = RenderProperties->GetBoundAttributes(); // Find attributes first for (const FNiagaraVariableAttributeBinding* AttributeBinding : RenderProperties->GetAttributeBindings()) { const FNiagaraVariable BoundAttribute = RenderProperties->GetBoundAttribute(AttributeBinding); if (BoundAttribute.IsValid() == false) { continue; } BoundAttributes.RemoveSwap(BoundAttribute, EAllowShrinking::No); const FNiagaraVariable ResolvedAttribute = FNiagaraUtilities::ResolveAliases(BoundAttribute, ResolveAliasesContext); if (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ResolvedAttribute)) { const FName SourceModuleName(RenderProperties->GetWidgetDisplayName().ToString() + " (" + AttributeBinding->GetDataSetBindableVariable().GetName().ToString() + " Binding)"); ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(SourceObject, SourceModuleName)); } } // Add remaining bindings for (const FNiagaraVariable& BoundAttribute : BoundAttributes) { if (BoundAttribute.IsValid() == false) { continue; } const FNiagaraVariable ResolvedAttribute = FNiagaraUtilities::ResolveAliases(BoundAttribute, ResolveAliasesContext); if (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ResolvedAttribute)) { const FName SourceModuleName(*RenderProperties->GetWidgetDisplayName().ToString()); ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(SourceObject, SourceModuleName)); } } } )
2310   Объявляет — TSet<UNiagaraDataInterface*> DiscoveredDIs;
2311   Объявляет — const auto FindDataInterfaceBindings = [&](const UObject* Context, UNiagaraDataInterface* DataInterface, const FNiagaraVariableBase& Variable) { if (!DataInterface || DiscoveredDIs.Contains(DataInterface)) { return true; } DiscoveredDIs.Add(DataInterface); for (TFieldIterator<FStructProperty> PropertyIt(DataInterface->GetClass()); PropertyIt; ++PropertyIt) { FStructProperty* StructProperty = *PropertyIt; if (!StructProperty || !StructProperty->Struct) { continue; } if (StructProperty->Struct->IsChildOf(FNiagaraUserParameterBinding::StaticStruct())) { FNiagaraUserParameterBinding* ParameterBinding = StructProperty->ContainerPtrToValuePtr<FNiagaraUserParameterBinding>(DataInterface); if (ParameterBinding->Parameter.IsValid()) { if (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ParameterBinding->Parameter)) { ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(Context, Variable.GetName())); } } } else if (StructProperty->Struct->IsChildOf(FNiagaraParameterBinding::StaticStruct())) { FNiagaraParameterBinding* ParameterBinding = StructProperty->ContainerPtrToValuePtr<FNiagaraParameterBinding>(DataInterface); if (ParameterBinding->ResolvedParameter.IsValid()) { if (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ParameterBinding->ResolvedParameter)) { ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(Context, Variable.GetName())); } } } } return true; };
2355   Объявляет — const FNiagaraParameterStore& UserParameterStore = SystemViewModel->GetSystem().GetExposedParameters();
2356   Перебор — for (const FNiagaraVariableWithOffset& UserVariable : UserParameterStore.ReadParameterVariables())
2358     Если (UserVariable.GetType().IsDataInterface() == false)
2360       Переходит к следующей итерации — continue;
2362     Вызывает FindDataInterfaceBindings(&SystemViewModel->GetSystem(), UserParameterStore.GetDataInterface(UserVariable.Offset), UserVariable)
2366   Вызывает FNiagaraDataInterfaceUtilities::ForEachDataInterface( &SystemViewModel->GetSystem(), [&](const FNiagaraDataInterfaceUtilities::FDataInterfaceUsageContext& UsageContext) { FindDataInterfaceBindings(UsageContext.OwnerObject, UsageContext.DataInterface, UsageContext.Variable); return true; } )
2376 Иначе
2376   Если (bForceScript)
2378     Объявляет — TSharedPtr<class FNiagaraScratchPadScriptViewModel> ScratchPadScriptVM = SystemViewModel->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
2379     Если (ScratchPadScriptVM.IsValid())
2381       Объявляет — TSharedPtr<INiagaraParameterPanelViewModel> ParamPanelForScriptVM = ScratchPadScriptVM->GetParameterPanelViewModel();
2382       Если (ParamPanelForScriptVM.IsValid())
2384         Записывает в CachedViewedItems значение ParamPanelForScriptVM->GetViewedParameterItems()
2385         Возвращает CachedViewedItems
2391 Вызывает VisitedParameterToItemMap.GenerateValueArray(CachedViewedItems)
2392 Возвращает CachedViewedItems
```

<a id="sym-390057"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 1910 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071402(const FNiagaraParameterStore* ParamStore)
```

Лямбда AST · строки 1910–1926

```
1910 Захват лямбды — [this, &ParameterToScriptVariableMap, &VisitedParameterToItemMap]
1911 Объявляет — TArray<FNiagaraVariable> Vars;
1912 Вызывает ParamStore->GetParameters(Vars)
1913 Перебор — for (const FNiagaraVariable& Var : Vars)
1915   Объявляет — UNiagaraScriptVariable* ScriptVar = FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(Var, SystemViewModel);
1917   Объявляет — FNiagaraParameterPanelItem Item;
1918   Записывает в Item.ScriptVariable значение ScriptVar
1919   Записывает в Item.NamespaceMetaData значение FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Var.GetName())
1922   Записывает в Item.DefinitionMatchState значение FNiagaraParameterDefinitionsUtilities::GetDefinitionMatchStateForParameter(ScriptVar->Variable)
1924   Вызывает VisitedParameterToItemMap.Add(Var, Item)
```

<a id="sym-390058"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2036 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071502(const FNiagaraParameterMapHistory::FReadHistory& History, FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 2036–2079

```
2035 Захват лямбды — [GraphToCheck]
2037 Объявляет — FNiagaraParameterReferencePath Source;
2038 Записывает в Source.SourceObject значение GraphToCheck
2039 Записывает в Source.ModuleName значение History.ReadPin.ModuleName
2040 Если (Source.ModuleName == NAME_None && History.ReadPin.Pin->LinkedTo.Num() > 0)
2043   Записывает в Source.ModuleName значение History.ReadPin.Pin->LinkedTo[0]->PinName
2046   Объявляет — TArray<UEdGraphNode*> NodesToCheck;
2047   Вызывает NodesToCheck.Add(History.ReadPin.Pin->LinkedTo[0]->GetOwningNode())
2048   Объявляет — int32 NodeIndex = 0;
2049   Цикл с условием — while (NodesToCheck.IsValidIndex(NodeIndex))
2051     Если (UNiagaraNode* Node = Cast<UNiagaraNode>(NodesToCheck[NodeIndex]))
2053       Если (UNiagaraNodeFunctionCall* FunctionNode = Cast<UNiagaraNodeFunctionCall>(Node))
2055         Объявляет — const bool bIsModuleFunctionScript = FunctionNode->FunctionScript && FunctionNode->FunctionScript->IsModuleScript();
2056         Если (FunctionNode->IsNodeEnabled() && bIsModuleFunctionScript)
2059           Объявляет — FString CurrentName = Source.ModuleName.ToString();
2060           Если (!CurrentName.StartsWith(FunctionNode->GetFunctionName()))
2062             Записывает в Source.ModuleName значение FName("[" + FunctionNode->GetFunctionName() + "] " + CurrentName)
2064           Выходит из ближайшего цикла или switch — break;
2067       Если (UEdGraphPin* OutputPin = FNiagaraStackGraphUtilities::GetParameterMapOutputPin(*Node))
2069         Перебор — for (UEdGraphPin* LinkedPin : OutputPin->LinkedTo)
2071           Вызывает NodesToCheck.AddUnique(LinkedPin->GetOwningNode())
2075     Операция — NodeIndex++
2078 Вызывает Item.AddToReadCount(Source)
```

<a id="sym-390059"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2081 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071602(const FNiagaraParameterMapHistory::FModuleScopedPin& History, FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 2081–2088

```
2080 Захват лямбды — [GraphToCheck]
2082 Если (Cast<UNiagaraNodeParameterMapGet>(History.Pin->GetOwningNode()))
2085   Завершает вызов без значения
2087 Вызывает Item.AddToWriteCount(FNiagaraParameterReferencePath(GraphToCheck, History.ModuleName))
```

<a id="sym-390060"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2206 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071702(FName OwnerName, const FNiagaraVariableBase& Variable, bool bRead, bool bWrite)
```

Лямбда AST · строки 2206–2241

```
2205 Захват лямбды — [&]
2207 Если (VisitedInvalidParameters.Contains(Variable))
2209   Завершает вызов без значения
2212 Объявляет — FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(Variable);
2213 Если (ItemPtr == nullptr)
2215   Объявляет — UNiagaraScriptVariable* ScriptVariable = NewObject<UNiagaraScriptVariable>(GetTransientPackage());
2216   Вызывает ScriptVariable->AddToRoot()
2217   Вызывает ScriptVariable->Init(Variable, FNiagaraVariableMetaData())
2218   Вызывает TransientParameterToScriptVarMap.Add(Variable, ScriptVariable)
2220   Объявляет — FNiagaraNamespaceMetadata CandidateNamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Variable.GetName());
2221   Если (CachedCurrentCategories.Contains(FNiagaraParameterPanelCategory(CandidateNamespaceMetaData)) == false)
2223     Вызывает VisitedInvalidParameters.Add(Variable)
2224     Завершает вызов без значения
2227   Объявляет — FNiagaraParameterPanelItem Item;
2228   Записывает в Item.ScriptVariable значение ScriptVariable
2229   Записывает в Item.NamespaceMetaData значение CandidateNamespaceMetaData
2230   Записывает в ItemPtr значение &VisitedParameterToItemMap.Add(Variable, Item)
2233 Если (bRead)
2235   Вызывает ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(StatelessEmitter, OwnerName))
2237 Если (bWrite)
2239   Вызывает ItemPtr->AddToWriteCount(FNiagaraParameterReferencePath(StatelessEmitter, OwnerName))
```

<a id="sym-390061"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2268 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071802(const UNiagaraRendererProperties* RenderProperties, int32 RendererIndex)
```

Лямбда AST · строки 2268–2304

```
2267 Захват лямбды — [&]
2269 Объявляет — TArray<FNiagaraVariable> BoundAttributes = RenderProperties->GetBoundAttributes();
2272 Перебор — for (const FNiagaraVariableAttributeBinding* AttributeBinding : RenderProperties->GetAttributeBindings())
2274   Объявляет — const FNiagaraVariable BoundAttribute = RenderProperties->GetBoundAttribute(AttributeBinding);
2275   Если (BoundAttribute.IsValid() == false)
2277     Переходит к следующей итерации — continue;
2279   Вызывает BoundAttributes.RemoveSwap(BoundAttribute, EAllowShrinking::No)
2281   Объявляет — const FNiagaraVariable ResolvedAttribute = FNiagaraUtilities::ResolveAliases(BoundAttribute, ResolveAliasesContext);
2282   Если (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ResolvedAttribute))
2284     Объявляет — const FName SourceModuleName(RenderProperties->GetWidgetDisplayName().ToString() + " (" + AttributeBinding->GetDataSetBindableVariable().GetName().ToString() + " Binding)");
2285     Вызывает ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(SourceObject, SourceModuleName))
2290 Перебор — for (const FNiagaraVariable& BoundAttribute : BoundAttributes)
2292   Если (BoundAttribute.IsValid() == false)
2294     Переходит к следующей итерации — continue;
2297   Объявляет — const FNiagaraVariable ResolvedAttribute = FNiagaraUtilities::ResolveAliases(BoundAttribute, ResolveAliasesContext);
2298   Если (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ResolvedAttribute))
2300     Объявляет — const FName SourceModuleName(*RenderProperties->GetWidgetDisplayName().ToString());
2301     Вызывает ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(SourceObject, SourceModuleName))
```

<a id="sym-390062"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2313 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071902(const UObject* Context, UNiagaraDataInterface* DataInterface, const FNiagaraVariableBase& Variable)
```

Лямбда AST · строки 2313–2352

```
2312 Захват лямбды — [&]
2314 Если (!DataInterface || DiscoveredDIs.Contains(DataInterface))
2316   Возвращает true
2318 Вызывает DiscoveredDIs.Add(DataInterface)
2320 Цикл — for (TFieldIterator<FStructProperty> PropertyIt(DataInterface->GetClass()); PropertyIt; ++PropertyIt)
2322   Объявляет — FStructProperty* StructProperty = *PropertyIt;
2323   Если (!StructProperty || !StructProperty->Struct)
2325     Переходит к следующей итерации — continue;
2328   Если (StructProperty->Struct->IsChildOf(FNiagaraUserParameterBinding::StaticStruct()))
2330     Объявляет — FNiagaraUserParameterBinding* ParameterBinding = StructProperty->ContainerPtrToValuePtr<FNiagaraUserParameterBinding>(DataInterface);
2331     Если (ParameterBinding->Parameter.IsValid())
2333       Если (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ParameterBinding->Parameter))
2335         Вызывает ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(Context, Variable.GetName()))
2339   Иначе
2339     Если (StructProperty->Struct->IsChildOf(FNiagaraParameterBinding::StaticStruct()))
2341       Объявляет — FNiagaraParameterBinding* ParameterBinding = StructProperty->ContainerPtrToValuePtr<FNiagaraParameterBinding>(DataInterface);
2342       Если (ParameterBinding->ResolvedParameter.IsValid())
2344         Если (FNiagaraParameterPanelItem* ItemPtr = VisitedParameterToItemMap.Find(ParameterBinding->ResolvedParameter))
2346           Вызывает ItemPtr->AddToReadCount(FNiagaraParameterReferencePath(Context, Variable.GetName()))
2351 Возвращает true
```

<a id="sym-390063"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2369 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems::__anon9bb559071a02(const FNiagaraDataInterfaceUtilities::FDataInterfaceUsageContext& UsageContext)
```

Лямбда AST · строки 2369–2372

```
2368 Захват лямбды — [&]
2370 Вызывает FindDataInterfaceBindings(UsageContext.OwnerObject, UsageContext.DataInterface, UsageContext.Variable)
2371 Возвращает true
```

<a id="sym-390064"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterScriptGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2395 · function

```
TArray<TWeakObjectPtr<UNiagaraGraph>> FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterScriptGraphs() const
```

AST · строки 2395–2410

```
2397 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset && ensureMsgf(SystemGraphSelectionViewModelWeak.IsValid(), TEXT("SystemGraphSelectionViewModel was null for System edit mode!")))
2399   Возвращает SystemGraphSelectionViewModelWeak.Pin()->GetSelectedEmitterScriptGraphs()
2401 Иначе
2403   Объявляет — TArray<TWeakObjectPtr<UNiagaraGraph>> EditableEmitterScriptGraphs;
2404   Если (FVersionedNiagaraEmitterData* EmitterData = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterHandle()->GetEmitterData())
2406     Вызывает EditableEmitterScriptGraphs.Add(static_cast<UNiagaraScriptSource*>(EmitterData->GraphSource)->NodeGraph)
2408   Возвращает EditableEmitterScriptGraphs
```

<a id="sym-390065"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterHandles

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2412 · function

```
TArray<FNiagaraEmitterHandle * > FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterHandles() const
```

AST · строки 2412–2426

```
2414 Объявляет — TArray<FNiagaraEmitterHandle*> EditableEmitterHandles;
2415 Объявляет — const TArray<FGuid>& SelectedEmitterHandleIds = SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
2417 Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = SystemViewModel->GetEmitterHandleViewModels();
2418 Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
2420   Если (SelectedEmitterHandleIds.Contains(EmitterHandleViewModel->GetId()))
2422     Вызывает EditableEmitterHandles.Add(EmitterHandleViewModel->GetEmitterHandle())
2425 Возвращает EditableEmitterHandles
```

<a id="sym-390066"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2428 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::AddScriptVariable(const UNiagaraScriptVariable * NewScriptVar)
```

AST · строки 2428–2472

```
2430 Если (NewScriptVar == nullptr)
2432   Вызывает ensureMsgf(false, TEXT("Encounted null script variable when adding parameter!"))
2433   Завершает вызов без значения
2436 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
2437 Объявляет — bool bSuccess = false;
2438 Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
2440 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("AddSystemParameterTransaction", "Add parameter to system."));
2441 Вызывает System.Modify()
2442 Объявляет — const FGuid NamespaceId = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(NewScriptVar->Variable.GetName()).GetGuid();
2443 Если (NamespaceId == FNiagaraEditorGuids::UserNamespaceMetaDataGuid)
2445   Объявляет — FNiagaraVariable NewParameter = FNiagaraVariable(NewScriptVar->Variable);
2446   Записывает в bSuccess значение FNiagaraEditorUtilities::AddParameter(NewParameter, System.GetExposedParameters(), System, nullptr)
2448 Иначе
2450   Объявляет — UNiagaraEditorParametersAdapter* EditorParametersAdapter = SystemViewModel->GetEditorOnlyParametersAdapter();
2451   Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>>& EditorOnlyScriptVars = EditorParametersAdapter->GetParameters();
2452   Объявляет — const FGuid& NewScriptVarId = NewScriptVar->Metadata.GetVariableGuid();
2453   Объявляет — bool bNewScriptVarAlreadyExists = EditorOnlyScriptVars.ContainsByPredicate([&NewScriptVarId](const UNiagaraScriptVariable* ScriptVar){ return ScriptVar->Metadata.GetVariableGuid() == NewScriptVarId; });
2454   Если (bNewScriptVarAlreadyExists == false)
2456     Вызывает EditorParametersAdapter->Modify()
2457     Объявляет — UNiagaraScriptVariable* DupeNewScriptVar = CastChecked<UNiagaraScriptVariable>(StaticDuplicateObject(NewScriptVar, EditorParametersAdapter, FName()));
2458     Вызывает DupeNewScriptVar->SetFlags(RF_Transactional)
2459     Вызывает EditorOnlyScriptVars.Add(DupeNewScriptVar)
2460     Записывает в bSuccess значение true
2464 Если (bSuccess)
2466   Если (SystemViewModel->GetSystemStackViewModel())
2467     Вызывает SystemViewModel->GetSystemStackViewModel()->InvalidateCachedParameterUsage()
2468   Вызывает Refresh()
2469   Объявляет — const bool bRequestRename = false;
2470   Вызывает SelectParameterItemByName(NewScriptVar->Variable.GetName(), bRequestRename)
```

<a id="sym-390067"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddScriptVariable::__anon9bb559071b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2453 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::AddScriptVariable::__anon9bb559071b02(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 2453–2453

```
2453 Захват лямбды — [&NewScriptVarId]
2453 Возвращает ScriptVar->Metadata.GetVariableGuid() == NewScriptVarId
```

<a id="sym-390068"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2474 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

AST · строки 2474–2479

```
2476 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("AddParameterDefinitions", "Add parameter definitions."));
2477 Вызывает SystemViewModel->GetSystem().Modify()
2478 Вызывает SystemViewModel->SubscribeToParameterDefinitions(NewParameterDefinitions)
```

<a id="sym-390069"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2481 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::RemoveParameterDefinitions(const FGuid & ParameterDefinitionsToRemoveId) const
```

AST · строки 2481–2488

```
2483 Объявляет — FScopedTransaction RemoveTransaction(LOCTEXT("RemoveParameterDefinitions", "Remove parameter definitions."));
2484 Вызывает SystemViewModel->GetSystem().Modify()
2485 Вызывает SystemViewModel->UnsubscribeFromParameterDefinitions(ParameterDefinitionsToRemoveId)
2486 Вызывает Refresh()
2487 Вызывает UIContext.RefreshParameterDefinitionsPanel()
```

<a id="sym-390070"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2490 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction) const
```

Передаёт управление RefreshNextTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2490–2493

```
2492 Вызывает RefreshNextTick()
```

<a id="sym-390071"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2495 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally(const FNiagaraVariableBase & InOldVar,const FNiagaraVariableBase & InNewVar,UNiagaraEmitter * InOptionalEmitter)
```

AST · строки 2495–2578

```
2500 Если (InOldVar.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString) || InOldVar.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString))
2503   Объявляет — const TArray<FGuid>& SelectedEmitterHandleIds = SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
2506   Если (SelectedEmitterHandleIds.Num() > 0)
2508     Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = SystemViewModel->GetEmitterHandleViewModels();
2509     Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
2511       Если (SelectedEmitterHandleIds.Contains(EmitterHandleViewModel->GetId()))
2513         Объявляет — bool bFound = false;
2514         Объявляет — FVersionedNiagaraEmitter VersionedEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetInstance();
2515         Объявляет — UNiagaraGraph* Graph = static_cast<UNiagaraScriptSource*>(VersionedEmitter.GetEmitterData()->GraphSource)->NodeGraph;
2516         Если (Graph)
2518           Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& RefMap = Graph->GetParameterReferenceMap();
2519           Объявляет — const FNiagaraGraphParameterReferenceCollection* Coll = RefMap.Find(InOldVar);
2520           Если (Coll)
2522             Записывает в bFound значение true
2523             Выходит из ближайшего цикла или switch — break;
2527         Если (!bFound)
2529           Если (const FNiagaraParameterPanelItem* FoundItemPtr = CachedViewedItems.FindByPredicate([&InOldVar](const FNiagaraParameterPanelItem& Item) { return static_cast<const FNiagaraVariableBase&>(Item.GetVariable()) == InOldVar; }))
2531             Вызывает RenameParameter(*FoundItemPtr, InNewVar.GetName())
2539 Иначе
2539   Если (InOldVar.IsInNameSpace(FNiagaraConstants::UserNamespaceString) || InOldVar.IsInNameSpace(FNiagaraConstants::SystemNamespaceString))
2542     Объявляет — TArray<UNiagaraGraph*> Graphs;
2543     Вызывает Graphs.Add(SystemScriptGraph.Get())
2545     Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = SystemViewModel->GetEmitterHandleViewModels();
2546     Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
2548       Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleViewModel->GetEmitterHandle()->GetEmitterData();
2549       Объявляет — UNiagaraGraph* Graph = EmitterData ? CastChecked<UNiagaraScriptSource>(EmitterData->GraphSource)->NodeGraph : nullptr;
2550       Если (Graph)
2552         Вызывает Graphs.Add(Graph)
2556     Объявляет — bool bFound = false;
2557     Перебор — for (UNiagaraGraph* Graph : Graphs)
2559       Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& RefMap = Graph->GetParameterReferenceMap();
2560       Объявляет — const FNiagaraGraphParameterReferenceCollection* Coll = RefMap.Find(InOldVar);
2561       Если (Coll)
2563         Записывает в bFound значение true
2564         Выходит из ближайшего цикла или switch — break;
2568     Если (!bFound)
2570       Если (const FNiagaraParameterPanelItem* FoundItemPtr = CachedViewedItems.FindByPredicate([&InOldVar](const FNiagaraParameterPanelItem& Item) { return static_cast<const FNiagaraVariableBase&>(Item.GetVariable()) == InOldVar; }))
2572         Вызывает RenameParameter(*FoundItemPtr, InNewVar.GetName())
2577 Вызывает Refresh()
```

<a id="sym-390072"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally::__anon9bb559071c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2529 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally::__anon9bb559071c02(const FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 2529–2529

```
2529 Захват лямбды — [&InOldVar]
2529 Возвращает static_cast<const FNiagaraVariableBase&>(Item.GetVariable()) == InOldVar
```

<a id="sym-390073"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally::__anon9bb559071d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2570 · function

```
FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally::__anon9bb559071d02(const FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 2570–2570

```
2570 Захват лямбды — [&InOldVar]
2570 Возвращает static_cast<const FNiagaraVariableBase&>(Item.GetVariable()) == InOldVar
```

<a id="sym-390074"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRemovedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2580 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRemovedExternally(const FNiagaraVariableBase & InOldVar,UNiagaraEmitter * InOptionalEmitter)
```

AST · строки 2580–2659

```
2585 Если (InOldVar.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString) || InOldVar.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString))
2588   Объявляет — const TArray<FGuid>& SelectedEmitterHandleIds = SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
2591   Если (SelectedEmitterHandleIds.Num() > 0)
2593     Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = SystemViewModel->GetEmitterHandleViewModels();
2594     Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
2596       Если (SelectedEmitterHandleIds.Contains(EmitterHandleViewModel->GetId()))
2598         Объявляет — bool bFound = false;
2599         Объявляет — FVersionedNiagaraEmitter VersionedEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetInstance();
2600         Объявляет — UNiagaraGraph* Graph = static_cast<UNiagaraScriptSource*>(VersionedEmitter.GetEmitterData()->GraphSource)->NodeGraph;
2601         Если (Graph)
2603           Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& RefMap = Graph->GetParameterReferenceMap();
2604           Объявляет — const FNiagaraGraphParameterReferenceCollection* Coll = RefMap.Find(InOldVar);
2605           Если (Coll)
2607             Записывает в bFound значение true
2608             Выходит из ближайшего цикла или switch — break;
2612         Если (!bFound)
2614           Вызывает VersionedEmitter.Emitter->HandleVariableRemoved(InOldVar, true, VersionedEmitter.Version)
2621 Иначе
2621   Если (InOldVar.IsInNameSpace(FNiagaraConstants::UserNamespaceString) || InOldVar.IsInNameSpace(FNiagaraConstants::SystemNamespaceString))
2624     Объявляет — TArray<UNiagaraGraph*> Graphs;
2625     Вызывает Graphs.Add(SystemScriptGraph.Get())
2627     Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = SystemViewModel->GetEmitterHandleViewModels();
2628     Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
2630       Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleViewModel->GetEmitterHandle()->GetEmitterData();
2631       Если (EmitterData && EmitterData->GraphSource)
2633         Если (UNiagaraGraph* Graph = static_cast<UNiagaraScriptSource*>(EmitterData->GraphSource)->NodeGraph)
2635           Вызывает Graphs.Add(Graph)
2640     Объявляет — bool bFound = false;
2641     Перебор — for (UNiagaraGraph* Graph : Graphs)
2643       Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& RefMap = Graph->GetParameterReferenceMap();
2644       Объявляет — const FNiagaraGraphParameterReferenceCollection* Coll = RefMap.Find(InOldVar);
2645       Если (Coll)
2647         Записывает в bFound значение true
2648         Выходит из ближайшего цикла или switch — break;
2652     Если (!bFound)
2654       Вызывает SystemViewModel->GetSystem().HandleVariableRemoved(InOldVar, true)
2658 Вызывает Refresh()
```

<a id="sym-390075"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::ReconcileOnGraphChangedBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2661 · function

```
void FNiagaraSystemToolkitParameterPanelViewModel::ReconcileOnGraphChangedBindings()
```

AST · строки 2661–2707

```
2663 Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
2665 Объявляет — auto GetGraphFromScript = [](UNiagaraScript* Script)->UNiagaraGraph* { return CastChecked<UNiagaraScriptSource>(Script->GetLatestSource())->NodeGraph; };
2669 Объявляет — TSet<uint32> UnvisitedGraphIds;
2670 Вызывает GraphIdToOnGraphChangedHandleMap.GetKeys(UnvisitedGraphIds)
2671 Вызывает UnvisitedGraphIds.Remove(GetGraphFromScript(System.GetSystemSpawnScript())->GetUniqueID())
2672 Вызывает UnvisitedGraphIds.Remove(GetGraphFromScript(System.GetSystemUpdateScript())->GetUniqueID())
2674 Объявляет — TSet<UNiagaraGraph*> GraphsToAddCallbacks;
2675 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
2677   Если (FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle())
2679     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
2680     Объявляет — const bool bCompilableOnly = false;
2681     Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandle->GetEmitterData())
2683       Вызывает EmitterData->GetScripts(EmitterScripts, bCompilableOnly)
2684       Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
2686         Вызывает GraphsToAddCallbacks.Add(GetGraphFromScript(EmitterScript))
2692 Перебор — for (UNiagaraGraph* Graph : GraphsToAddCallbacks)
2694   Вызывает UnvisitedGraphIds.Remove(Graph->GetUniqueID())
2695   Если (GraphIdToOnGraphChangedHandleMap.Find(Graph->GetUniqueID()) == nullptr)
2697     Объявляет — FDelegateHandle OnGraphChangedHandle = Graph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraSystemToolkitParameterPanelViewModel::OnGraphChanged));
2699     Вызывает GraphIdToOnGraphChangedHandleMap.Add(Graph->GetUniqueID(), OnGraphChangedHandle)
2703 Перебор — for (const uint32& UnvisitedGraphId : UnvisitedGraphIds)
2705   Вызывает GraphIdToOnGraphChangedHandleMap.Remove(UnvisitedGraphId)
```

<a id="sym-390076"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::ReconcileOnGraphChangedBindings::__anon9bb559071e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2665 · function

```
UNiagaraGraph * FNiagaraSystemToolkitParameterPanelViewModel::ReconcileOnGraphChangedBindings::__anon9bb559071e02(UNiagaraScript* Script)
```

Лямбда AST · строки 2665–2667

```
2665 Захват лямбды — []
2666 Возвращает CastChecked<UNiagaraScriptSource>(Script->GetLatestSource())->NodeGraph
```

<a id="sym-390077"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::FNiagaraScriptToolkitParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2713 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::FNiagaraScriptToolkitParameterPanelViewModel(TSharedPtr<FNiagaraScriptViewModel> InScriptViewModel)
```

AST · строки 2713–2719

```
2715 Записывает в ScriptViewModel значение InScriptViewModel
2716 Записывает в VariableObjectSelection значение ScriptViewModel->GetVariableSelection()
2718 Записывает в RegisteredHandle значение RegisterViewModelWithMap(InScriptViewModel->GetStandaloneScript().Script, this)
```

<a id="sym-390078"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2721 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::Cleanup()
```

AST · строки 2721–2731

```
2723 Вызывает UnregisterViewModelWithMap(RegisteredHandle)
2725 Объявляет — UNiagaraGraph* NiagaraGraph = static_cast<UNiagaraGraph*>(ScriptViewModel->GetGraphViewModel()->GetGraph());
2726 Вызывает NiagaraGraph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
2727 Вызывает NiagaraGraph->RemoveOnGraphNeedsRecompileHandler(OnGraphNeedsRecompileHandle)
2728 Вызывает NiagaraGraph->OnSubObjectSelectionChanged().Remove(OnSubObjectSelectionHandle)
2730 Вызывает ScriptViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().RemoveAll(this)
```

<a id="sym-390079"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2733 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::Init(const FScriptToolkitUIContext & InUIContext)
```

AST · строки 2733–2767

```
2735 Записывает в UIContext значение InUIContext
2738 Объявляет — UNiagaraGraph* NiagaraGraph = static_cast<UNiagaraGraph*>(ScriptViewModel->GetGraphViewModel()->GetGraph());
2739 Записывает в OnGraphChangedHandle значение NiagaraGraph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::OnGraphChanged))
2741 Записывает в OnGraphNeedsRecompileHandle значение NiagaraGraph->AddOnGraphNeedsRecompileHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::OnGraphChanged))
2743 Записывает в OnSubObjectSelectionHandle значение NiagaraGraph->OnSubObjectSelectionChanged().AddSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::OnGraphSubObjectSelectionChanged)
2745 Вызывает ScriptViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().AddSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::Refresh)
2748 Если (DefaultCategories.Num() == 0)
2750   Объявляет — TArray<FNiagaraNamespaceMetadata> NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetAllNamespaceMetadata();
2751   Перебор — for (const FNiagaraNamespaceMetadata& NamespaceMetadatum : NamespaceMetadata)
2753     Если (NamespaceMetadatum.Options.Contains(ENiagaraNamespaceMetadataOptions::HideInScript) == false)
2755       Если (NamespaceMetadatum.Options.Contains(ENiagaraNamespaceMetadataOptions::AdvancedInScript))
2757         Вызывает DefaultAdvancedCategories.Add(NamespaceMetadatum)
2759       Иначе
2761         Вызывает DefaultCategories.Add(NamespaceMetadatum)
2762         Вызывает DefaultAdvancedCategories.Add(NamespaceMetadatum)
```

<a id="sym-390080"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2769 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::AddParameter(FNiagaraVariable NewVariable,const FNiagaraParameterPanelCategory Category,const bool bRequestRename,const bool bMakeUniqueName)
```

AST · строки 2769–2804

```
2771 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
2772 Объявляет — bool bSuccess = false;
2774 Если (bMakeUniqueName)
2776   Объявляет — TSet<FName> Names;
2777   Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
2779     Цикл — for (auto It = Graph->GetParameterReferenceMap().CreateConstIterator(); It; ++It)
2781       Вызывает Names.Add(It.Key().GetName())
2784   Объявляет — const FName NewUniqueName = FNiagaraUtilities::GetUniqueName(NewVariable.GetName(), Names);
2785   Вызывает NewVariable.SetName(NewUniqueName)
2788 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("AddScriptParameterTransaction", "Add parameter to script."));
2789 Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
2791   Вызывает Graph->Modify()
2792   Объявляет — UNiagaraScriptVariable* NewScriptVar = Graph->AddParameter(NewVariable);
2793   Записывает в bSuccess значение true
2796   Вызывает FNiagaraParameterDefinitionsUtilities::TrySubscribeScriptVarToDefinitionByName(NewScriptVar, ScriptViewModel.Get())
2799 Если (bSuccess)
2801   Вызывает Refresh()
2802   Вызывает SelectParameterItemByName(NewVariable.GetName(), bRequestRename)
```

<a id="sym-390081"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2806 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::FindOrAddParameter(FNiagaraVariable Variable,const FNiagaraParameterPanelCategory Category)
```

AST · строки 2806–2831

```
2808 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
2809 Объявляет — bool bSuccess = false;
2811 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("FindOrAddScriptParameterTransaction", "Add parameter to script."));
2812 Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
2814   Вызывает Graph->Modify()
2815   Объявляет — UNiagaraScriptVariable* NewScriptVar = Graph->AddParameter(Variable);
2816   Записывает в bSuccess значение true
2819   Вызывает FNiagaraParameterDefinitionsUtilities::TrySubscribeScriptVarToDefinitionByName(NewScriptVar, ScriptViewModel.Get())
2822 Если (bSuccess)
2824   Вызывает Refresh()
2825   Вызывает SelectParameterItemByName(Variable.GetName(), false)
2827 Иначе
2829   Вызывает AddTransaction.Cancel()
```

<a id="sym-390082"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2833 · function

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

AST · строки 2833–2836

```
2835 Возвращает GetEditableGraphsConst().Num() > 0 && Category.NamespaceMetaData.GetGuid() != FNiagaraEditorGuids::StaticSwitchNamespaceMetaDataGuid
```

<a id="sym-390083"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2838 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::DeleteParameters(const TArray<FNiagaraParameterPanelItem> & ItemsToDelete)
```

AST · строки 2838–2875

```
2840 Объявляет — bool bAnyChange = false;
2841 Объявляет — FScopedTransaction RemoveParametersWithPins(LOCTEXT("RemoveParametersWithPins", "Removed parameter(s) and referenced pins"));
2842 Перебор — for(const FNiagaraParameterPanelItem& ItemToDelete : ItemsToDelete)
2844   Если (ItemToDelete.bExternallyReferenced)
2846     Переходит к следующей итерации — continue;
2849   Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
2851     Объявляет — UNiagaraScriptVariable* SelectedScriptVariable = Graph->GetScriptVariable(ItemToDelete.GetVariable());
2852     Если (SelectedScriptVariable && VariableObjectSelection->GetSelectedObjects().Contains(SelectedScriptVariable))
2854       Вызывает VariableObjectSelection->ClearSelectedObjects()
2856     Вызывает Graph->Modify()
2857     Вызывает Graph->RemoveParameter(ItemToDelete.GetVariable())
2859     Если (!bAnyChange)
2861       Записывает в bAnyChange значение true
2866 Если (bAnyChange)
2868   Вызывает Refresh()
2869   Вызывает UIContext.RefreshSelectionDetailsViewPanel()
2871 Иначе
2873   Вызывает RemoveParametersWithPins.Cancel()
```

<a id="sym-390084"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2877 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter(const FNiagaraParameterPanelItem & ItemToRename,const FName NewName)
```

AST · строки 2877–2889

```
2879 Если (ensureMsgf(ItemToRename.bExternallyReferenced == false, TEXT("Can not modify an externally referenced parameter.")) == false)
2881   Завершает вызов без значения
2883 Иначе
2883   Если (ItemToRename.GetVariable().GetName() == NewName)
2885     Завершает вызов без значения
2888 Вызывает RenameParameter(ItemToRename.ScriptVariable, NewName)
```

<a id="sym-390085"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::ChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2891 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::ChangeParameterType(const TArray<FNiagaraParameterPanelItem> ItemsToModify,const FNiagaraTypeDefinition NewType)
```

AST · строки 2891–2912

```
2893 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeParameterTypeTransaction", "Change parameter type"));
2895 Объявляет — TArray<FNiagaraVariable> VariablesToModify;
2897 Перебор — for (const FNiagaraParameterPanelItem& PanelItem : ItemsToModify)
2899   Вызывает VariablesToModify.Add(PanelItem.GetVariable())
2902 Вызывает ScriptViewModel->GetStandaloneScript().Script->Modify()
2904 Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
2906   Вызывает Graph->Modify()
2907   Вызывает Graph->ChangeParameterType(VariablesToModify, NewType, true)
2910 Вызывает UIContext.RefreshSelectionDetailsViewPanel()
2911 Вызывает Refresh()
```

<a id="sym-390086"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2914 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter(const UNiagaraScriptVariable * ScriptVarToRename,const FName NewName)
```

AST · строки 2914–2926

```
2916 Объявляет — FScopedTransaction RenameTransaction(LOCTEXT("RenameParameterTransaction", "Rename parameter"));
2918 Объявляет — bool bSuccess = ScriptViewModel->RenameParameter(ScriptVarToRename->Variable, NewName);
2920 Если (bSuccess)
2922   Вызывает Refresh()
2923   Объявляет — const bool bRequestRename = false;
2924   Вызывает SelectParameterItemByName(NewName, bRequestRename)
```

<a id="sym-390087"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2928 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter(const FNiagaraVariable & VariableToRename,const FName NewName)
```

AST · строки 2928–2938

```
2930 Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
2932   Если (TObjectPtr<UNiagaraScriptVariable> const* FoundScriptVarToRenamePtr = Graph->GetAllMetaData().Find(VariableToRename))
2934     Вызывает RenameParameter(*FoundScriptVarToRenamePtr, NewName)
2935     Завершает вызов без значения
```

<a id="sym-390088"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::DuplicateParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2940 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::DuplicateParameters(const TArray<FNiagaraParameterPanelItem> ItemsToDuplicate)
```

AST · строки 2940–2989

```
2942 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateParameterTransaction", "Duplicate parameter"));
2943 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
2944 Объявляет — bool bSuccess = false;
2946 Объявляет — FName SingleVariableName = NAME_None;
2947 Перебор — for(const FNiagaraParameterPanelItem& ItemToDuplicate : ItemsToDuplicate)
2949   Объявляет — TSet<FName> Names;
2950   Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
2952     Цикл — for (auto It = Graph->GetParameterReferenceMap().CreateConstIterator(); It; ++It)
2954       Вызывает Names.Add(It.Key().GetName())
2957   Объявляет — const FName NewUniqueName = FNiagaraUtilities::GetUniqueName(ItemToDuplicate.GetVariable().GetName(), Names);
2959   Если (ItemsToDuplicate.Num() == 1 && SingleVariableName == NAME_None)
2961     Записывает в SingleVariableName значение NewUniqueName
2964   Объявляет — FNiagaraVariable NewVariable(ItemToDuplicate.GetVariable().GetType(), NewUniqueName);
2965   Объявляет — FNiagaraVariableMetaData ParameterMetadata = ItemToDuplicate.ScriptVariable ? ItemToDuplicate.ScriptVariable->Metadata : FNiagaraVariableMetaData();
2966   Вызывает ParameterMetadata.CreateNewGuid()
2968   Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
2970     Вызывает Graph->Modify()
2971     Вызывает Graph->AddParameter(NewVariable, ParameterMetadata, false, false)
2972     Записывает в bSuccess значение true
2976 Если (bSuccess)
2978   Вызывает Refresh()
2980   Если (SingleVariableName != NAME_None)
2982     Вызывает SelectParameterItemByName(SingleVariableName, true)
2985 Иначе
2987   Вызывает Transaction.Cancel()
```

<a id="sym-390089"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 2991 · function

```
FReply FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

AST · строки 2991–3011

```
2993 Если (OnGetParametersWithNamespaceModifierRenamePendingDelegate.IsBound() == false)
2995   Вызывает ensureMsgf(false, TEXT("OnGetParametersWithNamespaceModifierRenamePendingDelegate was not bound when handling parameter drag in parameter panel view model! "))
2996   Возвращает FReply::Handled()
2999 Если (DraggedItems.Num() == 1)
3001   Объявляет — const FNiagaraParameterPanelItemBase& DraggedItem = DraggedItems[0];
3002   Возвращает FNiagaraScriptToolkitParameterPanelUtilities::CreateDragEventForParameterItem( DraggedItem, MouseEvent, GetGraphParameterReferencesForItem(DraggedItem), OnGetParametersWithNamespaceModifierRenamePendingDelegate.Execute() )
3010 Возвращает FReply::Handled()
```

<a id="sym-390090"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3013 · function

```
TSharedPtr<SWidget> FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems(const TArray<FNiagaraParameterPanelItem> & Items,const TSharedPtr<FUICommandList> & ToolkitCommands)
```

AST · строки 3013–3140

```
3015 Если (Items.Num() == 0)
3017   Возвращает nullptr
3021 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
3022 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ToolkitCommands);
3024 Объявляет — const FNiagaraParameterPanelItem& SelectedItem = Items[0];
3025 Объявляет — const FNiagaraParameterPanelItemBase& SelectedItemBase = Items[0];
3027 Объявляет — FUIAction SingleItemAction;
3028 Объявляет — bool bSingleItemSelected = Items.Num() == 1;
3029 Записывает в SingleItemAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([=]() { return bSingleItemSelected; })
3035 Объявляет — auto AddMetaDataContextMenuEntries = [this, &MenuBuilder, &Items, &SelectedItem, &SelectedItemBase, SingleItemAction]() { FText CopyParameterMetaDataToolTip; const bool bCanCopyParameterMetaData = GetCanCopyParameterMetaDataAndToolTip(SelectedItem, CopyParameterMetaDataToolTip) && SingleItemAction.CanExecute(); MenuBuilder.AddMenuEntry( LOCTEXT("CopyParameterMetadata", "Copy Metadata"), CopyParameterMetaDataToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &INiagaraImmutableParameterPanelViewModel::CopyParameterMetaData, SelectedItemBase), FCanExecuteAction::CreateLambda([bCanCopyParameterMetaData]() { return bCanCopyParameterMetaData; }))); FText PasteParameterMetaDataToolTip; const bool bCanPasteParameterMetaData = GetCanPasteParameterMetaDataAndToolTip(PasteParameterMetaDataToolTip) && SingleItemAction.CanExecute(); MenuBuilder.AddMenuEntry( LOCTEXT("PasteParameterMetadata", "Paste Metadata"), PasteParameterMetaDataToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSP(this, &INiagaraParameterPanelViewModel::PasteParameterMetaData, Items), FCanExecuteAction::CreateLambda([bCanPasteParameterMetaData]() { return bCanPasteParameterMetaData; }))); };
3057 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditMenuHeader", "Edit"))
3059 Если (SelectedItem.ScriptVariable->GetIsStaticSwitch())
3062   Вызывает AddMetaDataContextMenuEntries()
3064 Иначе
3066   Объявляет — FText CopyReferenceToolTip;
3067   Вызывает GetCanCopyParameterReferenceAndToolTip(SelectedItem, CopyReferenceToolTip)
3068   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None, LOCTEXT("CopyReference", "Copy Reference"), CopyReferenceToolTip)
3070   Объявляет — FText DeleteToolTip;
3071   Вызывает GetCanDeleteParameterAndToolTip(SelectedItem, DeleteToolTip)
3072   Вызывает MenuBuilder.AddMenuEntry(FNiagaraParameterPanelCommands::Get().DeleteItem, NAME_None, TAttribute<FText>(), DeleteToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"))
3074   Объявляет — FText RenameToolTip;
3075   Вызывает GetCanRenameParameterAndToolTip(SelectedItem, FText(), false, RenameToolTip)
3076   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("Rename", "Rename"), RenameToolTip)
3079   Вызывает MenuBuilder.AddMenuSeparator()
3081   Вызывает AddMetaDataContextMenuEntries()
3084   Вызывает MenuBuilder.AddMenuSeparator()
3086   Объявляет — FText CanChangeTooltip;
3087   Объявляет — bool bCanChangeType = GetCanChangeParameterType(Items, CanChangeTooltip);
3088   Объявляет — FUIAction CanChangeTypeAction;
3089   Записывает в CanChangeTypeAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanChangeType]() { return bCanChangeType; })
3094   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeType", "Change Type"), CanChangeTooltip, FNewMenuDelegate::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::GetChangeTypeSubMenu, Items), CanChangeTypeAction, NAME_None, EUserInterfaceActionType::Button)
3100   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespace", "Change Namespace"), LOCTEXT("ChangeNamespaceToolTip", "Select a new namespace for the selected parameter."), FNewMenuDelegate::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::GetChangeNamespaceSubMenu, false, SelectedItem), SingleItemAction, NAME_None, EUserInterfaceActionType::None)
3106   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespaceModifier", "Change Namespace Modifier"), LOCTEXT("ChangeNamespaceModifierToolTip", "Edit the namespace modifier for the selected parameter."), FNewMenuDelegate::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::GetChangeNamespaceModifierSubMenu, false, SelectedItem), SingleItemAction, NAME_None, EUserInterfaceActionType::None)
3112   Вызывает MenuBuilder.AddMenuSeparator()
3114   Объявляет — FText DuplicateToolTip;
3115   Объявляет — bool bCanDuplicateParameter = GetCanDuplicateParameterAndToolTip(Items, DuplicateToolTip);
3116   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateParameter", "Duplicate"), DuplicateToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::DuplicateParameters, Items), FCanExecuteAction::CreateLambda([bCanDuplicateParameter]() {return bCanDuplicateParameter; })))
3124   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DuplicateToNewNamespace", "Duplicate to Namespace"), LOCTEXT("DuplicateToNewNamespaceToolTip", "Duplicate this parameter to a new namespace."), FNewMenuDelegate::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::GetChangeNamespaceSubMenu, true, SelectedItem), SingleItemAction, NAME_None, EUserInterfaceActionType::None)
3130   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DuplicateWithNewNamespaceModifier", "Duplicate with Namespace Modifier"), LOCTEXT("DupilcateWithNewNamespaceModifierToolTip", "Duplicate this parameter with a different namespace modifier."), FNewMenuDelegate::CreateSP(this, &FNiagaraScriptToolkitParameterPanelViewModel::GetChangeNamespaceModifierSubMenu, true, SelectedItem), SingleItemAction, NAME_None, EUserInterfaceActionType::None)
3138 Вызывает MenuBuilder.EndSection()
3139 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-390091"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559071f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3030 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559071f02()
```

Лямбда AST · строки 3030–3032

```
3029 Захват лямбды — [=]
3031 Возвращает bSingleItemSelected
```

<a id="sym-390092"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3035 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072002()
```

Лямбда AST · строки 3035–3055

```
3035 Захват лямбды — [this, &MenuBuilder, &Items, &SelectedItem, &SelectedItemBase, SingleItemAction]
3036 Объявляет — FText CopyParameterMetaDataToolTip;
3037 Объявляет — const bool bCanCopyParameterMetaData = GetCanCopyParameterMetaDataAndToolTip(SelectedItem, CopyParameterMetaDataToolTip) && SingleItemAction.CanExecute();
3038 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyParameterMetadata", "Copy Metadata"), CopyParameterMetaDataToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &INiagaraImmutableParameterPanelViewModel::CopyParameterMetaData, SelectedItemBase), FCanExecuteAction::CreateLambda([bCanCopyParameterMetaData]() { return bCanCopyParameterMetaData; })))
3046 Объявляет — FText PasteParameterMetaDataToolTip;
3047 Объявляет — const bool bCanPasteParameterMetaData = GetCanPasteParameterMetaDataAndToolTip(PasteParameterMetaDataToolTip) && SingleItemAction.CanExecute();
3048 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteParameterMetadata", "Paste Metadata"), PasteParameterMetaDataToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSP(this, &INiagaraParameterPanelViewModel::PasteParameterMetaData, Items), FCanExecuteAction::CreateLambda([bCanPasteParameterMetaData]() { return bCanPasteParameterMetaData; })))
```

<a id="sym-390093"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072002::__anon9bb559072102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3044 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072002::__anon9bb559072102()
```

Лямбда AST · строки 3044–3044

```
3044 Захват лямбды — [bCanCopyParameterMetaData]
3044 Возвращает bCanCopyParameterMetaData
```

<a id="sym-390094"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072002::__anon9bb559072202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3054 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072002::__anon9bb559072202()
```

Лямбда AST · строки 3054–3054

```
3054 Захват лямбды — [bCanPasteParameterMetaData]
3054 Возвращает bCanPasteParameterMetaData
```

<a id="sym-390095"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3090 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072302()
```

Лямбда AST · строки 3090–3092

```
3089 Захват лямбды — [bCanChangeType]
3091 Возвращает bCanChangeType
```

<a id="sym-390096"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3122 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072402()
```

Лямбда AST · строки 3122–3122

```
3122 Захват лямбды — [bCanDuplicateParameter]
3122 Возвращает bCanDuplicateParameter
```

<a id="sym-390097"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetParameterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3142 · function

```
FNiagaraParameterUtilities::EParameterContext FNiagaraScriptToolkitParameterPanelViewModel::GetParameterContext() const
```

AST · строки 3142–3145

```
3144 Возвращает FNiagaraParameterUtilities::EParameterContext::Script
```

<a id="sym-390098"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3147 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

AST · строки 3147–3157

```
3149 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
3151   Если (UNiagaraScriptVariable* SelectedScriptVariable = Graph->GetScriptVariable(SelectedItem.GetVariable()))
3153     Вызывает VariableObjectSelection->SetSelectedObject(SelectedScriptVariable)
3154     Завершает вызов без значения
```

<a id="sym-390099"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3159 · function

```
const TArray<FNiagaraParameterPanelCategory> & FNiagaraScriptToolkitParameterPanelViewModel::GetDefaultCategories() const
```

Границы Ctags · строки 3159–3172

```
3170 Записывает в CachedCurrentCategories значение FNiagaraScriptToolkitParameterPanelViewModel::DefaultAdvancedCategories
3171 Возвращает CachedCurrentCategories
```

<a id="sym-390100"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3174 · function

```
FMenuAndSearchBoxWidgets FNiagaraScriptToolkitParameterPanelViewModel::GetParameterMenu(FNiagaraParameterPanelCategory Category)
```

AST · строки 3174–3201

```
3176 Объявляет — const bool bRequestRename = true;
3177 Объявляет — const bool bSkipSubscribedLibraries = false;
3178 Объявляет — const bool bMakeUniqueName = true;
3180 Объявляет — TSharedPtr<SNiagaraAddParameterFromPanelMenu> MenuWidget = SAssignNew(ParameterMenuWidget, SNiagaraAddParameterFromPanelMenu) .Graphs(GetEditableGraphsConst()) .AvailableParameterDefinitions(ScriptViewModel->GetAvailableParameterDefinitions(bSkipSubscribedLibraries)) .SubscribedParameterDefinitions(ScriptViewModel->GetSubscribedParameterDefinitions()) .OnNewParameterRequested(this, &FNiagaraScriptToolkitParameterPanelViewModel::AddParameter, Category, bRequestRename, bMakeUniqueName) .OnSpecificParameterRequested(this, &FNiagaraScriptToolkitParameterPanelViewModel::FindOrAddParameter, Category) .OnAddScriptVar(this, &FNiagaraScriptToolkitParameterPanelViewModel::AddScriptVariable) .OnAddParameterDefinitions(this, &FNiagaraScriptToolkitParameterPanelViewModel::AddParameterDefinitions) .OnAllowMakeType(this, &INiagaraParameterPanelViewModel::CanAddType, TOptional<FNiagaraParameterPanelCategory>(Category)) .NamespaceId(Category.NamespaceMetaData.GetGuid()) .ShowNamespaceCategory(false) .ShowGraphParameters(false) .AutoExpandMenu(false) .CullParameterActionsAlreadyInGraph(true);
3195 Записывает в ParameterMenuSearchBoxWidget значение MenuWidget->GetSearchBox()
3196 Объявляет — FMenuAndSearchBoxWidgets MenuAndSearchBoxWidgets;
3197 Записывает в MenuAndSearchBoxWidgets.MenuWidget значение MenuWidget
3198 Записывает в MenuAndSearchBoxWidgets.MenuSearchBoxWidget значение ParameterMenuSearchBoxWidget
3200 Возвращает MenuAndSearchBoxWidgets
```

<a id="sym-390101"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3203 · function

```
FReply FNiagaraScriptToolkitParameterPanelViewModel::HandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 3203–3225

```
3205 Объявляет — TSharedPtr<FNiagaraParameterGraphDragOperation> ParameterGraphDragDropOperation = StaticCastSharedPtr<FNiagaraParameterGraphDragOperation>(DragDropOperation);
3206 Если (ParameterGraphDragDropOperation.IsValid() == false)
3208   Возвращает FReply::Handled()
3211 Объявляет — TSharedPtr<FEdGraphSchemaAction> SourceAction = ParameterGraphDragDropOperation->GetSourceAction();
3212 Если (SourceAction.IsValid() == false)
3214   Возвращает FReply::Handled()
3217 Объявляет — TSharedPtr<FNiagaraParameterAction> SourceParameterAction = StaticCastSharedPtr<FNiagaraParameterAction>(SourceAction);
3218 Если (SourceParameterAction.IsValid() == false)
3220   Возвращает FReply::Handled()
3223 Вызывает AddScriptVariable(SourceParameterAction->GetScriptVar())
3224 Возвращает FReply::Handled()
```

<a id="sym-390102"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3227 · function

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

AST · строки 3227–3261

```
3229 Если (DragDropOperation->IsOfType<FNiagaraParameterGraphDragOperation>() == false)
3231   Возвращает false
3233 Объявляет — TSharedPtr<FNiagaraParameterGraphDragOperation> ParameterGraphDragDropOperation = StaticCastSharedPtr<FNiagaraParameterGraphDragOperation>(DragDropOperation);
3235 Объявляет — const TSharedPtr<FEdGraphSchemaAction>& SourceAction = ParameterGraphDragDropOperation->GetSourceAction();
3236 Если (SourceAction.IsValid() == false)
3238   Возвращает false
3241 Если (SourceAction->GetTypeId() != FNiagaraEditorStrings::FNiagaraParameterActionId)
3243   Возвращает false
3245 Объявляет — const TSharedPtr<FNiagaraParameterAction>& SourceParameterAction = StaticCastSharedPtr<FNiagaraParameterAction>(SourceAction);
3247 Объявляет — const UNiagaraScriptVariable* ScriptVar = SourceParameterAction->GetScriptVar();
3248 Если (ScriptVar == nullptr)
3250   Возвращает false
3254 Объявляет — const FNiagaraVariable& Parameter = ScriptVar->Variable;
3255 Если (ScriptViewModel->GetAllScriptVars().ContainsByPredicate([Parameter](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Variable == Parameter; }))
3257   Возвращает false
3260 Возвращает true
```

<a id="sym-390103"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanHandleDragDropOperation::__anon9bb559072502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3255 · function

```
FNiagaraScriptToolkitParameterPanelViewModel::GetCanHandleDragDropOperation::__anon9bb559072502(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 3255–3255

```
3255 Захват лямбды — [Parameter]
3255 Возвращает ScriptVar->Variable == Parameter
```

<a id="sym-390104"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3263 · function

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip) const
```

Возвращает результат FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem с аргументами ItemToModify, NewNamespace, OutCanSetParameterNamespaceToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3263–3266

```
3265 Возвращает FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem(ItemToModify, NewNamespace, OutCanSetParameterNamespaceToolTip)
```

<a id="sym-390105"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3268 · function

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

Возвращает результат FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem с аргументами CachedViewedItems, ItemToModify, NamespaceModifier, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3268–3271

```
3270 Возвращает FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem(CachedViewedItems, ItemToModify, NamespaceModifier, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip)
```

<a id="sym-390106"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3273 · function

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

Возвращает результат FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem с аргументами ItemToModify, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3273–3276

```
3275 Возвращает FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem(ItemToModify, bDuplicateParameter, OutCanSetParameterNamespaceModifierToolTip)
```

<a id="sym-390107"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::SetParameterIsOverridingLibraryDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3278 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::SetParameterIsOverridingLibraryDefaultValue(const FNiagaraParameterPanelItem ItemToModify,const bool bOverriding)
```

AST · строки 3278–3292

```
3280 Если (ensureMsgf(ItemToModify.bExternallyReferenced == false, TEXT("Cannot modify an externally referenced parameter.")) == false)
3282   Завершает вызов без значения
3285 Объявляет — const FText TransactionText = bOverriding ? LOCTEXT("OverrideParameterDefinitionDefaulValue", "Override Parameter Definition Default") : LOCTEXT("UseParameterDefinitionDefaultValue", "Stop Overriding Parameter Definition Default");
3286 Объявляет — FScopedTransaction OverrideTransaction(TransactionText);
3287 Вызывает ScriptViewModel->GetStandaloneScript().Script->Modify()
3288 Вызывает ScriptViewModel->SetParameterIsOverridingLibraryDefaultValue(ItemToModify.ScriptVariable->Metadata.GetVariableGuid(), bOverriding)
3289 Вызывает Refresh()
3290 Вызывает UIContext.RefreshParameterDefinitionsPanel()
3291 Вызывает UIContext.RefreshSelectionDetailsViewPanel()
```

<a id="sym-390108"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetEditableGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3294 · function

```
TArray<UNiagaraGraph * > FNiagaraScriptToolkitParameterPanelViewModel::GetEditableGraphs() const
```

AST · строки 3294–3302

```
3296 Объявляет — TArray<UNiagaraGraph*> EditableGraphs;
3297 Если (UNiagaraGraph* Graph = ScriptViewModel->GetGraphViewModel()->GetGraph())
3299   Вызывает EditableGraphs.Add(Graph)
3301 Возвращает EditableGraphs
```

<a id="sym-390109"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3304 · function

```
const TArray<UNiagaraScriptVariable * > FNiagaraScriptToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

AST · строки 3304–3316

```
3306 Объявляет — TArray<UNiagaraScriptVariable*> EditableScriptVariables;
3307 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
3309   Объявляет — UNiagaraScriptVariable* ParameterScriptVariable = Graph->GetScriptVariable(ParameterName);
3310   Если (ParameterScriptVariable != nullptr)
3312     Вызывает EditableScriptVariables.Add(ParameterScriptVariable)
3315 Возвращает EditableScriptVariables
```

<a id="sym-390110"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3318 · function

```
TArray<FNiagaraVariable> FNiagaraScriptToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters() const
```

AST · строки 3318–3326

```
3320 Объявляет — TArray<FNiagaraVariable> OutStaticSwitchParameters;
3321 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
3323   Вызывает OutStaticSwitchParameters.Append(Graph->FindStaticSwitchInputs())
3325 Возвращает OutStaticSwitchParameters
```

<a id="sym-390111"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3328 · function

```
const TArray<FNiagaraGraphParameterReference> FNiagaraScriptToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

AST · строки 3328–3340

```
3330 Объявляет — TArray<FNiagaraGraphParameterReference> ParameterReferences;
3331 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
3333   Объявляет — const FNiagaraGraphParameterReferenceCollection* GraphParameterReferenceCollectionPtr = Graph->GetParameterReferenceMap().Find(Item.GetVariable());
3334   Если (GraphParameterReferenceCollectionPtr)
3336     Вызывает ParameterReferences.Append(GraphParameterReferenceCollectionPtr->ParameterReferences)
3339 Возвращает ParameterReferences
```

<a id="sym-390112"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3342 · function

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraScriptToolkitParameterPanelViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

Возвращает результат ScriptViewModel->GetAvailableParameterDefinitions с аргументами bSkipSubscribedParameterDefinitions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3342–3345

```
3344 Возвращает ScriptViewModel->GetAvailableParameterDefinitions(bSkipSubscribedParameterDefinitions)
```

<a id="sym-390113"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3347 · function

```
TArray<FNiagaraParameterPanelItem> FNiagaraScriptToolkitParameterPanelViewModel::GetViewedParameterItems() const
```

AST · строки 3347–3425

```
3352 Если (CachedCurrentCategories.Num() == 0)
3354   Вызывает GetDefaultCategories()
3357 Объявляет — TMap<FNiagaraVariable, FNiagaraParameterPanelItem> VisitedParameterToItemMap;
3358 Объявляет — TArray<FNiagaraVariable> VisitedInvalidParameters;
3360 Объявляет — TArray<UNiagaraGraph*> EditableGraphs = GetEditableGraphsConst();
3361 Перебор — for(UNiagaraGraph* Graph : EditableGraphs)
3363   Объявляет — const TMap<FNiagaraVariable, TObjectPtr<UNiagaraScriptVariable>>& ParameterMetaData = Graph->GetAllMetaData();
3364   Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& ReferenceCollection = Graph->GetParameterReferenceMap();
3366   Перебор — for(const auto& ParameterMetaDataPair : ParameterMetaData)
3368     Объявляет — const FNiagaraVariable Parameter = ParameterMetaDataPair.Key;
3369     Объявляет — const UNiagaraScriptVariable* ScriptVariable = ParameterMetaDataPair.Value;
3372     Если (VisitedInvalidParameters.Contains(Parameter))
3374       Переходит к следующей итерации — continue;
3378     Объявляет — FNiagaraNamespaceMetadata CandidateNamespaceMetaData;
3379     Если (ScriptVariable->GetIsStaticSwitch())
3381       Записывает в CandidateNamespaceMetaData значение FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::StaticSwitchNamespaceMetaDataGuid)
3383     Иначе
3385       Записывает в CandidateNamespaceMetaData значение FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(Parameter.GetName())
3388     Если (CachedCurrentCategories.Contains(FNiagaraParameterPanelCategory(CandidateNamespaceMetaData)) == false)
3390       Вызывает VisitedInvalidParameters.Add(Parameter)
3391       Переходит к следующей итерации — continue;
3394     Объявляет — FNiagaraParameterPanelItem Item;
3395     Записывает в Item.ScriptVariable значение ScriptVariable
3396     Записывает в Item.NamespaceMetaData значение CandidateNamespaceMetaData
3399     Записывает в Item.DefinitionMatchState значение FNiagaraParameterDefinitionsUtilities::GetDefinitionMatchStateForParameter(Parameter)
3403     Если (ReferenceCollection.Contains(Parameter))
3405       Перебор — for (const FNiagaraGraphParameterReference& Reference : ReferenceCollection[Parameter].ParameterReferences)
3407         Если (Cast<UNiagaraNodeParameterMapGet>(Reference.Value.Get()))
3409           Операция — Item.ReadReferenceCount++
3411         Иначе
3413           Операция — Item.WriteReferenceCount++
3418     Вызывает VisitedParameterToItemMap.Add(Parameter, Item)
3423 Вызывает VisitedParameterToItemMap.GenerateValueArray(CachedViewedItems)
3424 Возвращает CachedViewedItems
```

<a id="sym-390114"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::AddScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3427 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::AddScriptVariable(const UNiagaraScriptVariable * NewScriptVar)
```

AST · строки 3427–3444

```
3429 Объявляет — bool bSuccess = false;
3430 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("AddScriptParameterTransaction", "Add parameter to script."));
3431 Перебор — for (UNiagaraGraph* Graph : GetEditableGraphs())
3433   Вызывает Graph->Modify()
3434   Вызывает Graph->AddParameter(NewScriptVar)
3435   Записывает в bSuccess значение true
3438 Если (bSuccess)
3440   Вызывает Refresh()
3441   Объявляет — const bool bRequestRename = false;
3442   Вызывает SelectParameterItemByName(NewScriptVar->Variable.GetName(), bRequestRename)
```

<a id="sym-390115"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3446 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

AST · строки 3446–3452

```
3448 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("AddParameterDefinitions", "Add parameter definitions."));
3449 Вызывает ScriptViewModel->GetStandaloneScript().Script->Modify()
3450 Вызывает ScriptViewModel->SubscribeToParameterDefinitions(NewParameterDefinitions)
3451 Вызывает UIContext.RefreshParameterDefinitionsPanel()
```

<a id="sym-390116"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3454 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::RemoveParameterDefinitions(const FGuid & ParameterDefinitionsToRemoveId) const
```

AST · строки 3454–3461

```
3456 Объявляет — FScopedTransaction RemoveTransaction(LOCTEXT("RemoveParameterDefinitions", "Remove parameter definitions."));
3457 Вызывает ScriptViewModel->GetStandaloneScript().Script->Modify()
3458 Вызывает ScriptViewModel->UnsubscribeFromParameterDefinitions(ParameterDefinitionsToRemoveId)
3459 Вызывает Refresh()
3460 Вызывает UIContext.RefreshParameterDefinitionsPanel()
```

<a id="sym-390117"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3463 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction) const
```

Передаёт управление RefreshNextTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3463–3466

```
3465 Вызывает RefreshNextTick()
```

<a id="sym-390118"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnGraphSubObjectSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3468 · function

```
void FNiagaraScriptToolkitParameterPanelViewModel::OnGraphSubObjectSelectionChanged(const UObject * Obj) const
```

Передаёт управление OnParameterPanelViewModelExternalSelectionChangedDelegate.Broadcast с аргументами Obj. Сам вызов записан как отдельная инструкция.

AST · строки 3468–3471

```
3470 Вызывает OnParameterPanelViewModelExternalSelectionChangedDelegate.Broadcast(Obj)
```

<a id="sym-390119"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FNiagaraParameterDefinitionsToolkitParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3477 · function

```
FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FNiagaraParameterDefinitionsToolkitParameterPanelViewModel(UNiagaraParameterDefinitions * InParameterDefinitions,const TSharedPtr<FNiagaraObjectSelection> & InObjectSelection)
```

AST · строки 3477–3481

```
3479 Записывает в ParameterDefinitionsWeak значение InParameterDefinitions
3480 Записывает в VariableObjectSelection значение InObjectSelection
```

<a id="sym-390120"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3483 · function

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Init(const FParameterDefinitionsToolkitUIContext & InUIContext)
```

AST · строки 3483–3496

```
3485 Записывает в UIContext значение InUIContext
3487 Вызывает ParameterDefinitionsWeak.Get()->GetOnParameterDefinitionsChanged().AddSP(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Refresh)
3490 Если (DefaultCategories.Num() == 0)
3492   Вызывает DefaultCategories.Add(FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::SystemNamespaceMetaDataGuid))
3493   Вызывает DefaultCategories.Add(FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::EmitterNamespaceMetaDataGuid))
3494   Вызывает DefaultCategories.Add(FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::ParticleAttributeNamespaceMetaDataGuid))
```

<a id="sym-390121"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3498 · function

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Cleanup()
```

AST · строки 3498–3504

```
3500 Если (ParameterDefinitionsWeak.IsValid())
3502   Вызывает ParameterDefinitionsWeak.Get()->GetOnParameterDefinitionsChanged().RemoveAll(this)
```

<a id="sym-390122"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3506 · function

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::AddParameter(FNiagaraVariable NewVariable,const FNiagaraParameterPanelCategory Category,const bool bRequestRename,const bool bMakeUniqueName)
```

AST · строки 3506–3524

```
3508 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
3510 Если (bMakeUniqueName)
3512   Объявляет — TSet<FName> Names;
3513   Перебор — for (const UNiagaraScriptVariable* ScriptVar : ParameterDefinitionsWeak.Get()->GetParametersConst())
3515     Вызывает Names.Add(ScriptVar->Variable.GetName())
3517   Объявляет — const FName NewUniqueName = FNiagaraUtilities::GetUniqueName(NewVariable.GetName(), Names);
3518   Вызывает NewVariable.SetName(NewUniqueName)
3521 Вызывает ParameterDefinitionsWeak.Get()->AddParameter(NewVariable)
3522 Вызывает SelectParameterItemByName(NewVariable.GetName(), bRequestRename)
```

<a id="sym-390123"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3526 · function

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FindOrAddParameter(FNiagaraVariable Variable,const FNiagaraParameterPanelCategory Category)
```

AST · строки 3526–3536

```
3528 Объявляет — TGuardValue<bool> AddParameterRefreshGuard(bIsAddingParameter, true);
3530 Если (!ParameterDefinitionsWeak.Get()->HasParameter(Variable))
3532   Вызывает ParameterDefinitionsWeak.Get()->FindOrAddParameter(Variable)
3535 Вызывает SelectParameterItemByName(Variable.GetName(), false)
```

<a id="sym-390124"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3538 · function

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3538–3541

```
3540 Возвращает true
```

<a id="sym-390125"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3543 · function

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::DeleteParameters(const TArray<FNiagaraParameterPanelItem> & ItemsToDelete)
```

AST · строки 3543–3553

```
3545 Объявляет — FScopedTransaction RemoveParameter(LOCTEXT("ParameterDefinitionsToolkitParameterPanelViewModel_RemoveParameter", "Removed Parameter(s)"));
3547 Перебор — for(const FNiagaraParameterPanelItem& ItemToDelete : ItemsToDelete)
3549   Вызывает ParameterDefinitionsWeak.Get()->RemoveParameter(ItemToDelete.GetVariable())
3551 Вызывает VariableObjectSelection->ClearSelectedObjects()
3552 Вызывает UIContext.RefreshSelectionDetailsViewPanel()
```

<a id="sym-390126"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3555 · function

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::RenameParameter(const FNiagaraParameterPanelItem & ItemToRename,const FName NewName)
```

AST · строки 3555–3559

```
3557 Объявляет — FScopedTransaction RenameParameter(LOCTEXT("ParameterDefinitionsToolkitParameterPanelViewModel_RenameParameter", "Rename Parameter"));
3558 Вызывает ParameterDefinitionsWeak.Get()->RenameParameter(ItemToRename.GetVariable(), NewName)
```

<a id="sym-390127"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::CreateContextMenuForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3561 · function

```
TSharedPtr<SWidget> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::CreateContextMenuForItems(const TArray<FNiagaraParameterPanelItem> & Items,const TSharedPtr<FUICommandList> & ToolkitCommands)
```

AST · строки 3561–3626

```
3564 Если (Items.Num() == 1)
3566   Объявляет — const FNiagaraParameterPanelItem& SelectedItem = Items[0];
3569   Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
3570   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ToolkitCommands);
3571   Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditMenuHeader", "Edit"))
3573   Объявляет — FText CopyReferenceToolTip;
3574   Вызывает GetCanCopyParameterReferenceAndToolTip(SelectedItem, CopyReferenceToolTip)
3575   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None, LOCTEXT("CopyReference", "Copy Reference"), CopyReferenceToolTip)
3577   Объявляет — FText DeleteToolTip;
3578   Вызывает GetCanDeleteParameterAndToolTip(SelectedItem, DeleteToolTip)
3579   Вызывает MenuBuilder.AddMenuEntry(FNiagaraParameterPanelCommands::Get().DeleteItem, NAME_None, TAttribute<FText>(), DeleteToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"))
3581   Объявляет — FText RenameToolTip;
3582   Вызывает GetCanRenameParameterAndToolTip(SelectedItem, FText(), false, RenameToolTip)
3583   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("Rename", "Rename"), RenameToolTip)
3586   Вызывает MenuBuilder.AddMenuSeparator()
3588   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespace", "Change Namespace"), LOCTEXT("ChangeNamespaceToolTip", "Select a new namespace for the selected parameter."), FNewMenuDelegate::CreateSP(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetChangeNamespaceSubMenu, false, SelectedItem))
3593   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespaceModifier", "Change Namespace Modifier"), LOCTEXT("ChangeNamespaceModifierToolTip", "Edit the namespace modifier for the selected parameter."), FNewMenuDelegate::CreateSP(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetChangeNamespaceModifierSubMenu, false, SelectedItem))
3599   Вызывает MenuBuilder.AddMenuSeparator()
3601   Объявляет — FText DuplicateToolTip;
3602   Объявляет — bool bCanDuplicateParameter = GetCanDuplicateParameterAndToolTip(Items, DuplicateToolTip);
3603   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateParameter", "Duplicate"), DuplicateToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction( FExecuteAction::CreateSP(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::DuplicateParameters, Items), FCanExecuteAction::CreateLambda([bCanDuplicateParameter]() {return bCanDuplicateParameter; })))
3611   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DuplicateToNewNamespace", "Duplicate to Namespace"), LOCTEXT("DuplicateToNewNamespaceToolTip", "Duplicate this parameter to a new namespace."), FNewMenuDelegate::CreateSP(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetChangeNamespaceSubMenu, true, SelectedItem))
3616   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DuplicateWithNewNamespaceModifier", "Duplicate with Namespace Modifier"), LOCTEXT("DupilcateWithNewNamespaceModifierToolTip", "Duplicate this parameter with a different namespace modifier."), FNewMenuDelegate::CreateSP(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetChangeNamespaceModifierSubMenu, true, SelectedItem))
3621   Вызывает MenuBuilder.EndSection()
3622   Возвращает MenuBuilder.MakeWidget()
3625 Возвращает SNullWidget::NullWidget
```

<a id="sym-390128"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3609 · function

```
FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::CreateContextMenuForItems::__anon9bb559072602()
```

Лямбда AST · строки 3609–3609

```
3609 Захват лямбды — [bCanDuplicateParameter]
3609 Возвращает bCanDuplicateParameter
```

<a id="sym-390129"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3628 · function

```
FNiagaraParameterUtilities::EParameterContext FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterContext() const
```

AST · строки 3628–3631

```
3630 Возвращает FNiagaraParameterUtilities::EParameterContext::Definitions
```

<a id="sym-390130"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3633 · function

```
const TArray<UNiagaraScriptVariable * > FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

AST · строки 3633–3637

```
3635 Объявляет — const TArray<UNiagaraScriptVariable*>& LibraryParameters = ParameterDefinitionsWeak.Get()->GetParametersConst();
3636 Возвращает LibraryParameters.FilterByPredicate([ParameterName](const UNiagaraScriptVariable* ScriptVariable){return ScriptVariable->Variable.GetName() == ParameterName;})
```

<a id="sym-390131"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName::__anon9bb559072702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3636 · function

```
FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName::__anon9bb559072702(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 3636–3636

```
3636 Захват лямбды — [ParameterName]
3636 Возвращает ScriptVariable->Variable.GetName() == ParameterName
```

<a id="sym-390132"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3639 · function

```
const TArray<FNiagaraGraphParameterReference> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

AST · строки 3639–3642

```
3641 Возвращает TArray<FNiagaraGraphParameterReference>()
```

<a id="sym-390133"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3644 · function

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

AST · строки 3644–3648

```
3647 Возвращает TArray<UNiagaraParameterDefinitions*>()
```

<a id="sym-390134"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3650 · function

```
TArray<FNiagaraVariable> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters() const
```

AST · строки 3650–3654

```
3653 Возвращает TArray<FNiagaraVariable>()
```

<a id="sym-390135"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3656 · function

```
TArray<FNiagaraParameterPanelItem> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetViewedParameterItems() const
```

AST · строки 3656–3668

```
3658 Вызывает CachedViewedItems.Reset()
3659 Перебор — for (const UNiagaraScriptVariable* const& ScriptVar : ParameterDefinitionsWeak.Get()->GetParametersConst())
3661   Объявляет — FNiagaraParameterPanelItem& Item = CachedViewedItems.AddDefaulted_GetRef();
3662   Записывает в Item.ScriptVariable значение ScriptVar
3663   Записывает в Item.NamespaceMetaData значение FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(ScriptVar->Variable.GetName())
3664   Записывает в Item.ReadReferenceCount значение 1
3665   Записывает в Item.DefinitionMatchState значение EParameterDefinitionMatchState::MatchingOneDefinition
3667 Возвращает CachedViewedItems
```

<a id="sym-390136"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanRenameParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3670 · function

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanRenameParameterAndToolTip(const FNiagaraParameterPanelItem & ItemToRename,const FText & NewVariableNameText,bool bCheckEmptyNameText,FText & OutCanRenameParameterToolTip) const
```

AST · строки 3670–3700

```
3672 Объявляет — const FName NewVariableName = FName(*NewVariableNameText.ToString());
3673 Если (ItemToRename.GetVariable().GetName() != NewVariableName)
3675   Если (CachedViewedItems.ContainsByPredicate([NewVariableName](const FNiagaraParameterPanelItem& Item) {return Item.GetVariable().GetName() == NewVariableName; }))
3677     Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelLibraryViewModel_RenameParameter_NameAlias", "Cannot Rename Parameter: A Parameter with this name already exists in this definition asset.")
3678     Возвращает false
3680   Иначе
3680     Если (FNiagaraParameterDefinitionsUtilities::GetNumParametersReservedForName(NewVariableName) > 0)
3682       Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelLibraryViewModel_RenameParameter_ReservedDefinitionName", "Cannot Rename Parameter: A Parameter with this name already exists in another definition asset.")
3683       Возвращает false
3687 Если (bCheckEmptyNameText && NewVariableNameText.IsEmptyOrWhitespace())
3690   Объявляет — const FNiagaraParameterHandle NewVariableNameHandle = FNiagaraParameterHandle(NewVariableName);
3691   Если (NewVariableNameHandle.GetName().IsNone())
3693     Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelLibraryViewModel_RenameParameter_NameNone", "Parameter must have a name.")
3694     Возвращает false
3698 Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelViewModel_RenameParameter_CreatedInDefinition", "Rename this Parameter for all Systems, Emitters and Scripts using this Definition.")
3699 Возвращает true
```

<a id="sym-390137"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanRenameParameterAndToolTip::__anon9bb559072802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3675 · function

```
FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanRenameParameterAndToolTip::__anon9bb559072802(const FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 3675–3675

```
3675 Захват лямбды — [NewVariableName]
3675 Возвращает Item.GetVariable().GetName() == NewVariableName
```

<a id="sym-390138"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3702 · function

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3702–3705

```
3704 Возвращает true
```

<a id="sym-390139"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3707 · function

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

AST · строки 3707–3728

```
3709 Если (FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage(ItemToModify.GetVariable().GetName(), NamespaceModifier, OutCanSetParameterNamespaceModifierToolTip) == false)
3711   Возвращает false
3714 Если (bDuplicateParameter == false)
3716   Если (NamespaceModifier != NAME_None)
3718     Объявляет — FName NewName = FNiagaraParameterUtilities::SetSpecificNamespaceModifier(ItemToModify.GetVariable().GetName(), NamespaceModifier);
3719     Если (CachedViewedItems.ContainsByPredicate([NewName](const FNiagaraParameterPanelItem& CachedViewedItem) {return CachedViewedItem.GetVariable().GetName() == NewName; }))
3721       Записывает в OutCanSetParameterNamespaceModifierToolTip значение LOCTEXT("CantChangeNamespaceModifierAlreadyExits", "Can't set this namespace modifier because it would create a parameter that already exists.")
3722       Возвращает false
3727 Возвращает true
```

<a id="sym-390140"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip::__anon9bb559072902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3719 · function

```
FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip::__anon9bb559072902(const FNiagaraParameterPanelItem& CachedViewedItem)
```

Лямбда AST · строки 3719–3719

```
3719 Захват лямбды — [NewName]
3719 Возвращает CachedViewedItem.GetVariable().GetName() == NewName
```

<a id="sym-390141"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3730 · function

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

AST · строки 3730–3738

```
3732 Если (FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage(ItemToModify.GetVariable().GetName(), OutCanSetParameterNamespaceModifierToolTip) == false)
3734   Возвращает false
3737 Возвращает true
```

<a id="sym-390142"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3740 · function

```
const TArray<FNiagaraParameterPanelCategory> & FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetDefaultCategories() const
```

Границы Ctags · строки 3740–3743

```
3742 Возвращает FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::DefaultCategories
```

<a id="sym-390143"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3745 · function

```
FMenuAndSearchBoxWidgets FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterMenu(FNiagaraParameterPanelCategory Category)
```

AST · строки 3745–3764

```
3747 Объявляет — const bool bRequestRename = true;
3748 Объявляет — const bool bMakeUniqueName = true;
3750 Объявляет — TSharedPtr<SNiagaraAddParameterFromPanelMenu> MenuWidget = SAssignNew(ParameterMenuWidget, SNiagaraAddParameterFromPanelMenu) .OnNewParameterRequested(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::AddParameter, Category, bRequestRename, bMakeUniqueName) .OnSpecificParameterRequested(this, &FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FindOrAddParameter, Category) .OnAllowMakeType(this, &INiagaraParameterPanelViewModel::CanAddType, TOptional<FNiagaraParameterPanelCategory>(Category)) .NamespaceId(Category.NamespaceMetaData.GetGuid()) .ShowNamespaceCategory(false) .ShowGraphParameters(false) .AutoExpandMenu(false);
3759 Записывает в ParameterMenuSearchBoxWidget значение MenuWidget->GetSearchBox()
3760 Объявляет — FMenuAndSearchBoxWidgets MenuAndSearchBoxWidgets;
3761 Записывает в MenuAndSearchBoxWidgets.MenuWidget значение MenuWidget
3762 Записывает в MenuAndSearchBoxWidgets.MenuSearchBoxWidget значение ParameterMenuSearchBoxWidget
3763 Возвращает MenuAndSearchBoxWidgets
```

<a id="sym-390144"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3766 · function

```
FReply FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::HandleDragDropOperation(TSharedPtr<FDragDropOperation> DropOperation)
```

AST · строки 3766–3770

```
3768 Вызывает ensureMsgf(false, TEXT("Tried to handle drag drop op in parameter definitions parameter panel viewmodel!"))
3769 Возвращает FReply::Handled()
```

<a id="sym-390145"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3772 · function

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3772–3775

```
3774 Возвращает false
```

<a id="sym-390146"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 3777 · function

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

AST · строки 3777–3783

```
3779 Если (UNiagaraScriptVariable* SelectedScriptVariable = ParameterDefinitionsWeak.Get()->GetScriptVariable(SelectedItem.GetVariable()))
3781   Вызывает VariableObjectSelection->SetSelectedObject(SelectedScriptVariable)
```

<a id="sym-390147"></a>

## FNiagaraParameterViewModel::FNiagaraParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 5 · function

```
FNiagaraParameterViewModel::FNiagaraParameterViewModel(ENiagaraParameterEditMode InParameterEditMode)
```

AST · строки 5–9

```
6 Инициализирует — : ParameterEditMode(InParameterEditMode), bIsEditingEnabled(true)
8 Пустое тело функции.
```

<a id="sym-390148"></a>

## FNiagaraParameterViewModel::CanRenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 11 · function

```
bool FNiagaraParameterViewModel::CanRenameParameter() const
```

Результат определяет оператор == для левого операнда ParameterEditMode и правого операнда ENiagaraParameterEditMode::EditAll.

AST · строки 11–14

```
13 Возвращает ParameterEditMode == ENiagaraParameterEditMode::EditAll
```

<a id="sym-390149"></a>

## FNiagaraParameterViewModel::GetNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 16 · function

```
FText FNiagaraParameterViewModel::GetNameText() const
```

AST · строки 16–19

```
18 Возвращает FText::FromName(GetName())
```

<a id="sym-390150"></a>

## FNiagaraParameterViewModel::CanChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 21 · function

```
bool FNiagaraParameterViewModel::CanChangeParameterType() const
```

Результат определяет оператор == для левого операнда ParameterEditMode и правого операнда ENiagaraParameterEditMode::EditAll.

AST · строки 21–24

```
23 Возвращает ParameterEditMode == ENiagaraParameterEditMode::EditAll
```

<a id="sym-390151"></a>

## FNiagaraParameterViewModel::CanChangeSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 26 · function

```
bool FNiagaraParameterViewModel::CanChangeSortOrder() const
```

Результат определяет оператор == для левого операнда ParameterEditMode и правого операнда ENiagaraParameterEditMode::EditAll.

AST · строки 26–29

```
28 Возвращает ParameterEditMode == ENiagaraParameterEditMode::EditAll
```

<a id="sym-390152"></a>

## FNiagaraParameterViewModel::OnDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 31 · function

```
FNiagaraParameterViewModel::FOnDefaultValueChanged & FNiagaraParameterViewModel::OnDefaultValueChanged()
```

Границы Ctags · строки 31–34

```
33 Возвращает OnDefaultValueChangedDelegate
```

<a id="sym-390153"></a>

## FNiagaraParameterViewModel::GetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 36 · function

```
FText FNiagaraParameterViewModel::GetTooltip() const
```

AST · строки 36–46

```
38 Если (TooltipOverride.IsEmpty())
40   Возвращает GetNameText()
42 Иначе
44   Возвращает TooltipOverride
```

<a id="sym-390154"></a>

## FNiagaraParameterViewModel::SetTooltipOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.cpp, строка 48 · function

```
void FNiagaraParameterViewModel::SetTooltipOverride(const FText & InTooltipOverride)
```

Выполняет присваивание TooltipOverride из InTooltipOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в TooltipOverride значение InTooltipOverride
```

<a id="sym-390155"></a>

## INiagaraParameterViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 20 · prototype

```
INiagaraParameterViewModel::DECLARE_MULTICAST_DELEGATE(FOnDefaultValueChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDefaultValueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-390156"></a>

## INiagaraParameterViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 21 · prototype

```
INiagaraParameterViewModel::DECLARE_MULTICAST_DELEGATE(FOnTypeChanged)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTypeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-390157"></a>

## INiagaraParameterViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 22 · prototype

```
INiagaraParameterViewModel::DECLARE_MULTICAST_DELEGATE(FOnProvidedChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProvidedChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-390158"></a>

## INiagaraParameterViewModel::~INiagaraParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 35 · prototype

```
INiagaraParameterViewModel::~INiagaraParameterViewModel()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-390159"></a>

## INiagaraParameterViewModel::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 37 · prototype

```
FNiagaraVariable INiagaraParameterViewModel::GetVariable() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390160"></a>

## INiagaraParameterViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 40 · prototype

```
FName INiagaraParameterViewModel::GetName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390161"></a>

## INiagaraParameterViewModel::CanRenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 43 · prototype

```
bool INiagaraParameterViewModel::CanRenameParameter() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390162"></a>

## INiagaraParameterViewModel::GetNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 46 · prototype

```
FText INiagaraParameterViewModel::GetNameText() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390163"></a>

## INiagaraParameterViewModel::NameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 49 · prototype

```
void INiagaraParameterViewModel::NameTextCommitted(const FText & Name,ETextCommit::Type CommitInfo)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390164"></a>

## INiagaraParameterViewModel::VerifyNodeNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 52 · prototype

```
bool INiagaraParameterViewModel::VerifyNodeNameTextChanged(const FText & NewText,FText & OutErrorMessage)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390165"></a>

## INiagaraParameterViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 55 · prototype

```
FText INiagaraParameterViewModel::GetTypeDisplayName() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390166"></a>

## INiagaraParameterViewModel::CanChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 58 · prototype

```
bool INiagaraParameterViewModel::CanChangeParameterType() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390167"></a>

## INiagaraParameterViewModel::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 61 · prototype

```
FNiagaraTypeDefinition INiagaraParameterViewModel::GetType() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390168"></a>

## INiagaraParameterViewModel::SelectedTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 64 · prototype

```
void INiagaraParameterViewModel::SelectedTypeChanged(TSharedPtr<FNiagaraTypeDefinition> Item,ESelectInfo::Type SelectionType)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390169"></a>

## INiagaraParameterViewModel::GetDefaultValueType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 67 · prototype

```
EDefaultValueType INiagaraParameterViewModel::GetDefaultValueType()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390170"></a>

## INiagaraParameterViewModel::GetDefaultValueStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 70 · prototype

```
TSharedRef<FStructOnScope> INiagaraParameterViewModel::GetDefaultValueStruct()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390171"></a>

## INiagaraParameterViewModel::GetDefaultValueDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 73 · prototype

```
UNiagaraDataInterface * INiagaraParameterViewModel::GetDefaultValueDataInterface()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390172"></a>

## INiagaraParameterViewModel::GetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 76 · prototype

```
TObjectPtr<UObject> INiagaraParameterViewModel::GetDefaultValueObjectAsset()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390173"></a>

## INiagaraParameterViewModel::SetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 78 · prototype

```
void INiagaraParameterViewModel::SetDefaultValueObjectAsset(TObjectPtr<UObject>)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390174"></a>

## INiagaraParameterViewModel::NotifyDefaultValuePropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 81 · prototype

```
void INiagaraParameterViewModel::NotifyDefaultValuePropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390175"></a>

## INiagaraParameterViewModel::NotifyBeginDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 84 · prototype

```
void INiagaraParameterViewModel::NotifyBeginDefaultValueChange()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390176"></a>

## INiagaraParameterViewModel::NotifyEndDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 87 · prototype

```
void INiagaraParameterViewModel::NotifyEndDefaultValueChange()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390177"></a>

## INiagaraParameterViewModel::NotifyDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 90 · prototype

```
void INiagaraParameterViewModel::NotifyDefaultValueChanged()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390178"></a>

## INiagaraParameterViewModel::OnDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 93 · prototype

```
FOnDefaultValueChanged & INiagaraParameterViewModel::OnDefaultValueChanged()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390179"></a>

## INiagaraParameterViewModel::OnTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 96 · prototype

```
FOnTypeChanged & INiagaraParameterViewModel::OnTypeChanged()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390180"></a>

## INiagaraParameterViewModel::OnProvidedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 99 · prototype

```
FOnProvidedChanged & INiagaraParameterViewModel::OnProvidedChanged()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390181"></a>

## INiagaraParameterViewModel::IsEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 102 · prototype

```
bool INiagaraParameterViewModel::IsEditingEnabled() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390182"></a>

## INiagaraParameterViewModel::SetEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 105 · prototype

```
void INiagaraParameterViewModel::SetEditingEnabled(bool bEnabled)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390183"></a>

## INiagaraParameterViewModel::GetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 108 · prototype

```
FText INiagaraParameterViewModel::GetTooltip() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390184"></a>

## INiagaraParameterViewModel::SetTooltipOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 111 · prototype

```
void INiagaraParameterViewModel::SetTooltipOverride(const FText & InTooltipOverride)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390185"></a>

## INiagaraParameterViewModel::GetTooltipOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 114 · prototype

```
const FText & INiagaraParameterViewModel::GetTooltipOverride() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390186"></a>

## INiagaraParameterViewModel::CanChangeSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 117 · prototype

```
bool INiagaraParameterViewModel::CanChangeSortOrder() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390187"></a>

## INiagaraParameterViewModel::GetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 120 · prototype

```
int32 INiagaraParameterViewModel::GetSortOrder() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390188"></a>

## INiagaraParameterViewModel::SetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 123 · prototype

```
void INiagaraParameterViewModel::SetSortOrder(int32 SortOrder)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390189"></a>

## INiagaraParameterViewModel::IsOptional

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 126 · prototype

```
bool INiagaraParameterViewModel::IsOptional() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390190"></a>

## INiagaraParameterViewModel::IsProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 129 · prototype

```
ECheckBoxState INiagaraParameterViewModel::IsProvided() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390191"></a>

## INiagaraParameterViewModel::SetProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 132 · prototype

```
void INiagaraParameterViewModel::SetProvided(ECheckBoxState CheckboxState)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-390192"></a>

## FNiagaraParameterViewModel::FNiagaraParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 140 · prototype

```
FNiagaraParameterViewModel::FNiagaraParameterViewModel(ENiagaraParameterEditMode ParameterEditMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390147)

<a id="sym-390193"></a>

## FNiagaraParameterViewModel::CanRenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 143 · prototype

```
bool FNiagaraParameterViewModel::CanRenameParameter() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390148)

Комментарий исходника

```
~ INiagaraParameterViewModel interface
```

<a id="sym-390194"></a>

## FNiagaraParameterViewModel::GetNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 144 · prototype

```
FText FNiagaraParameterViewModel::GetNameText() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390149)

<a id="sym-390195"></a>

## FNiagaraParameterViewModel::CanChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 145 · prototype

```
bool FNiagaraParameterViewModel::CanChangeParameterType() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390150)

<a id="sym-390196"></a>

## FNiagaraParameterViewModel::CanChangeSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 146 · prototype

```
bool FNiagaraParameterViewModel::CanChangeSortOrder() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390151)

<a id="sym-390197"></a>

## FNiagaraParameterViewModel::OnDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 147 · prototype

```
FOnDefaultValueChanged & FNiagaraParameterViewModel::OnDefaultValueChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390152)

<a id="sym-390198"></a>

## FNiagaraParameterViewModel::OnTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 148 · function

```
FOnTypeChanged & FNiagaraParameterViewModel::OnTypeChanged()
```

Границы Ctags · строки 148–148

```
148 Возвращает OnTypeChangedDelegate
```

<a id="sym-390199"></a>

## FNiagaraParameterViewModel::OnProvidedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 149 · function

```
FOnProvidedChanged & FNiagaraParameterViewModel::OnProvidedChanged()
```

Границы Ctags · строки 149–149

```
149 Возвращает OnProvidedChangedDelegate
```

<a id="sym-390200"></a>

## FNiagaraParameterViewModel::IsEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 150 · function

```
bool FNiagaraParameterViewModel::IsEditingEnabled() const
```

AST · строки 150–150

```
150 Возвращает bIsEditingEnabled
```

<a id="sym-390201"></a>

## FNiagaraParameterViewModel::SetEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 151 · function

```
void FNiagaraParameterViewModel::SetEditingEnabled(bool bEnabled)
```

Выполняет присваивание bIsEditingEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в bIsEditingEnabled значение bEnabled
```

<a id="sym-390202"></a>

## FNiagaraParameterViewModel::GetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 152 · prototype

```
FText FNiagaraParameterViewModel::GetTooltip() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390153)

<a id="sym-390203"></a>

## FNiagaraParameterViewModel::SetTooltipOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 153 · prototype

```
void FNiagaraParameterViewModel::SetTooltipOverride(const FText & InTooltipOverride)
```

[Разбор связанной реализации](symbols-0391.md#sym-390154)

<a id="sym-390204"></a>

## FNiagaraParameterViewModel::GetTooltipOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 154 · function

```
const FText & FNiagaraParameterViewModel::GetTooltipOverride() const
```

Границы Ctags · строки 154–154

```
154 Возвращает TooltipOverride
```

<a id="sym-390205"></a>

## FNiagaraParameterViewModel::IsOptional

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 155 · function

```
bool FNiagaraParameterViewModel::IsOptional() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-390206"></a>

## FNiagaraParameterViewModel::IsProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 156 · function

```
ECheckBoxState FNiagaraParameterViewModel::IsProvided() const
```

AST · строки 156–156

```
156 Возвращает ECheckBoxState::Checked
```

<a id="sym-390207"></a>

## FNiagaraParameterViewModel::SetProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterViewModel.h, строка 157 · function

```
void FNiagaraParameterViewModel::SetProvided(ECheckBoxState CheckboxState)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-390208"></a>

## FNiagaraPlaceholderDataInterfaceManager::FNiagaraPlaceholderDataInterfaceManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 10 · function

```
FNiagaraPlaceholderDataInterfaceManager::FNiagaraPlaceholderDataInterfaceManager(TSharedRef<FNiagaraSystemViewModel> InOwningSystemViewModel)
```

Выполняет присваивание OwningSystemViewModelWeak из InOwningSystemViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в OwningSystemViewModelWeak значение InOwningSystemViewModel
```

<a id="sym-390209"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetOrCreatePlaceholderDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 15 · function

```
TSharedRef<FNiagaraPlaceholderDataInterfaceHandle> FNiagaraPlaceholderDataInterfaceManager::GetOrCreatePlaceholderDataInterface(const FGuid & OwningEmitterHandleId,UNiagaraNodeFunctionCall & OwningFunctionCall,const FNiagaraParameterHandle & InputHandle,const UClass * DataInterfaceClass)
```

AST · строки 15–47

```
21 Объявляет — FPlaceholderDataInterfaceInfo* PlaceholderDataInterfaceInfo = GetPlaceholderDataInterfaceInfo(OwningEmitterHandleId, OwningFunctionCall, InputHandle);
22 Если (PlaceholderDataInterfaceInfo == nullptr)
24   Записывает в PlaceholderDataInterfaceInfo значение &PlaceholderDataInterfaceInfos.AddDefaulted_GetRef()
25   Записывает в PlaceholderDataInterfaceInfo->OwningEmitterHandleId значение OwningEmitterHandleId
26   Записывает в PlaceholderDataInterfaceInfo->OwningFunctionCall значение &OwningFunctionCall
27   Записывает в PlaceholderDataInterfaceInfo->InputHandle значение InputHandle
30 Если (PlaceholderDataInterfaceInfo->PlaceholderDataInterface.IsValid() == false)
33   Записывает в PlaceholderDataInterfaceInfo->PlaceholderDataInterface значение NewObject<UNiagaraDataInterface>(&OwningFunctionCall, DataInterfaceClass, NAME_None, RF_Transactional | RF_Transient)
34   Вызывает PlaceholderDataInterfaceInfo->PlaceholderDataInterface->OnChanged().AddSP( this, &FNiagaraPlaceholderDataInterfaceManager::PlaceholderDataInterfaceChanged, PlaceholderDataInterfaceInfo->PlaceholderDataInterface)
38 Объявляет — TSharedPtr<FNiagaraPlaceholderDataInterfaceHandle> PlaceholderDataInterfaceHandle = PlaceholderDataInterfaceInfo->PlaceholderDataInterfaceHandleWeak.Pin();
39 Если (PlaceholderDataInterfaceHandle.IsValid() == false || PlaceholderDataInterfaceHandle->DataInterface.HasSameIndexAndSerialNumber(PlaceholderDataInterfaceInfo->PlaceholderDataInterface) == false)
41   Записывает в PlaceholderDataInterfaceHandle значение MakeShareable<FNiagaraPlaceholderDataInterfaceHandle>(new FNiagaraPlaceholderDataInterfaceHandle(*this, *PlaceholderDataInterfaceInfo->PlaceholderDataInterface, FSimpleDelegate::CreateSP(this->AsShared(), &FNiagaraPlaceholderDataInterfaceManager::PlaceholderHandleDeleted, PlaceholderDataInterfaceInfo->PlaceholderDataInterface)))
43   Записывает в PlaceholderDataInterfaceInfo->PlaceholderDataInterfaceHandleWeak значение PlaceholderDataInterfaceHandle
46 Возвращает PlaceholderDataInterfaceHandle.ToSharedRef()
```

<a id="sym-390210"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 49 · function

```
TSharedPtr<FNiagaraPlaceholderDataInterfaceHandle> FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterface(const FGuid & OwningEmitterHandleId,UNiagaraNodeFunctionCall & OwningFunctionCall,const FNiagaraParameterHandle & InputHandle)
```

AST · строки 49–63

```
54 Объявляет — FPlaceholderDataInterfaceInfo* PlaceholderDataInterfaceInfo = GetPlaceholderDataInterfaceInfo(OwningEmitterHandleId, OwningFunctionCall, InputHandle);
55 Объявляет — bool bHasValidPlaceholderAndHandle = PlaceholderDataInterfaceInfo != nullptr && PlaceholderDataInterfaceInfo->PlaceholderDataInterface.IsValid() && PlaceholderDataInterfaceInfo->PlaceholderDataInterfaceHandleWeak.IsValid() && PlaceholderDataInterfaceInfo->PlaceholderDataInterfaceHandleWeak.Pin()->DataInterface.HasSameIndexAndSerialNumber(PlaceholderDataInterfaceInfo->PlaceholderDataInterface);
60 Возвращает bHasValidPlaceholderAndHandle ? PlaceholderDataInterfaceInfo->PlaceholderDataInterfaceHandleWeak.Pin() : TSharedPtr<FNiagaraPlaceholderDataInterfaceHandle>()
```

<a id="sym-390211"></a>

## FNiagaraPlaceholderDataInterfaceManager::TryGetOwnerInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 65 · function

```
bool FNiagaraPlaceholderDataInterfaceManager::TryGetOwnerInformation(UNiagaraDataInterface * InDataInterface,FGuid & OutOwningEmitterHandleId,UNiagaraNodeFunctionCall * & OutOwningFunctionCallNode)
```

AST · строки 65–77

```
67 Перебор — for (const FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo : PlaceholderDataInterfaceInfos)
69   Если (PlaceholderDataInterfaceInfo.PlaceholderDataInterface == InDataInterface)
71     Записывает в OutOwningEmitterHandleId значение PlaceholderDataInterfaceInfo.OwningEmitterHandleId
72     Записывает в OutOwningFunctionCallNode значение PlaceholderDataInterfaceInfo.OwningFunctionCall.Get()
73     Возвращает true
76 Возвращает false
```

<a id="sym-390212"></a>

## FNiagaraPlaceholderDataInterfaceManager::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 79 · function

```
void FNiagaraPlaceholderDataInterfaceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 79–85

```
81 Перебор — for (FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo : PlaceholderDataInterfaceInfos)
83   Вызывает Collector.AddReferencedObject(PlaceholderDataInterfaceInfo.PlaceholderDataInterface)
```

<a id="sym-390213"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterfaceInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 87 · function

```
FNiagaraPlaceholderDataInterfaceManager::FPlaceholderDataInterfaceInfo * FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterfaceInfo(const FGuid & OwningEmitterHandleId,UNiagaraNodeFunctionCall & OwningFunctionCall,const FNiagaraParameterHandle & InputHandle)
```

AST · строки 87–99

```
92 Возвращает PlaceholderDataInterfaceInfos.FindByPredicate([OwningEmitterHandleId, &OwningFunctionCall, InputHandle](const FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo) { return PlaceholderDataInterfaceInfo.OwningEmitterHandleId == OwningEmitterHandleId && PlaceholderDataInterfaceInfo.OwningFunctionCall.Get() == &OwningFunctionCall && PlaceholderDataInterfaceInfo.InputHandle == InputHandle; })
```

<a id="sym-390214"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterfaceInfo::__anonc169a5930102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 93 · function

```
FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterfaceInfo::__anonc169a5930102(const FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo)
```

Лямбда AST · строки 93–98

```
92 Захват лямбды — [OwningEmitterHandleId, &OwningFunctionCall, InputHandle]
94 Возвращает PlaceholderDataInterfaceInfo.OwningEmitterHandleId == OwningEmitterHandleId && PlaceholderDataInterfaceInfo.OwningFunctionCall.Get() == &OwningFunctionCall && PlaceholderDataInterfaceInfo.InputHandle == InputHandle
```

<a id="sym-390215"></a>

## FNiagaraPlaceholderDataInterfaceManager::PlaceholderDataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 101 · function

```
void FNiagaraPlaceholderDataInterfaceManager::PlaceholderDataInterfaceChanged(TWeakObjectPtr<UNiagaraDataInterface> PlaceholderDataInterfaceWeak)
```

AST · строки 101–162

```
103 Объявляет — UNiagaraDataInterface* PlaceholderDataInterface = PlaceholderDataInterfaceWeak.Get();
104 Если (PlaceholderDataInterface == nullptr)
106   Завершает вызов без значения
109 Объявляет — FPlaceholderDataInterfaceInfo* PlaceholderDataInterfaceInfo = PlaceholderDataInterfaceInfos.FindByPredicate([PlaceholderDataInterface](const FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo) { return PlaceholderDataInterfaceInfo.PlaceholderDataInterface == PlaceholderDataInterface; });
112 Если (PlaceholderDataInterfaceInfo != nullptr && PlaceholderDataInterfaceInfo->OwningFunctionCall.IsValid())
114   Объявляет — UNiagaraDataInterface* OverrideDataInterface = nullptr;
115   Если (PlaceholderDataInterfaceInfo->OwningFunctionCall->GetNiagaraGraph()->GetChangeID() == PlaceholderDataInterfaceInfo->OverrideDataInterfaceGraphChangeId)
118     Записывает в OverrideDataInterface значение PlaceholderDataInterfaceInfo->CachedOverrideDataInterface.Get()
121   Если (OverrideDataInterface == nullptr)
123     Объявляет — FNiagaraParameterHandle AliasedInputParameterHandle = FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(PlaceholderDataInterfaceInfo->InputHandle, PlaceholderDataInterfaceInfo->OwningFunctionCall.Get());
124     Объявляет — FNiagaraVariable ParameterVariable(FNiagaraTypeDefinition(PlaceholderDataInterface->GetClass()), PlaceholderDataInterfaceInfo->InputHandle.GetParameterHandleString());
125     Объявляет — TOptional<FNiagaraVariableMetaData> ParameterMetaData = PlaceholderDataInterfaceInfo->OwningFunctionCall->GetNiagaraGraph()->GetMetaData(ParameterVariable);
126     Объявляет — FGuid ParameterVariableGuid = ParameterMetaData.IsSet() ? ParameterMetaData->GetVariableGuid() : FGuid();
127     Объявляет — UEdGraphPin& OverridePin = FNiagaraStackGraphUtilities::GetOrCreateStackFunctionInputOverridePin( *PlaceholderDataInterfaceInfo->OwningFunctionCall.Get(), AliasedInputParameterHandle, FNiagaraTypeDefinition(PlaceholderDataInterface->GetClass()), ParameterVariableGuid, FGuid());
131     Если (OverridePin.LinkedTo.Num() == 1)
134       Объявляет — UNiagaraNodeInput* InputNode = Cast<UNiagaraNodeInput>(OverridePin.LinkedTo[0]->GetOwningNode());
135       Если (InputNode != nullptr && InputNode->GetDataInterface() != nullptr)
137         Записывает в OverrideDataInterface значение InputNode->GetDataInterface()
141     Если (OverrideDataInterface == nullptr)
144       Если (OverridePin.LinkedTo.Num() > 0)
146         Вызывает FNiagaraStackGraphUtilities::RemoveNodesForStackFunctionInputOverridePin(OverridePin)
148       Вызывает FNiagaraStackGraphUtilities::SetDataInterfaceValueForFunctionInput(OverridePin, PlaceholderDataInterface->GetClass(), AliasedInputParameterHandle.GetParameterHandleString().ToString(), OverrideDataInterface)
149       Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*PlaceholderDataInterfaceInfo->OwningFunctionCall->GetNiagaraGraph())
152     Записывает в PlaceholderDataInterfaceInfo->CachedOverrideDataInterface значение OverrideDataInterface
153     Записывает в PlaceholderDataInterfaceInfo->OverrideDataInterfaceGraphChangeId значение PlaceholderDataInterfaceInfo->OwningFunctionCall->GetNiagaraGraph()->GetChangeID()
156   Вызывает OverrideDataInterface->Modify()
157   Вызывает PlaceholderDataInterface->CopyTo(OverrideDataInterface)
158   Объявляет — TArray<UObject*> ChangedObjects;
159   Вызывает ChangedObjects.Add(OverrideDataInterface)
160   Вызывает OwningSystemViewModelWeak.Pin()->NotifyDataObjectChanged(ChangedObjects, ENiagaraDataObjectChange::Changed)
```

<a id="sym-390216"></a>

## FNiagaraPlaceholderDataInterfaceManager::PlaceholderDataInterfaceChanged::__anonc169a5930202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 109 · function

```
FNiagaraPlaceholderDataInterfaceManager::PlaceholderDataInterfaceChanged::__anonc169a5930202(const FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo)
```

Лямбда AST · строки 109–110

```
109 Захват лямбды — [PlaceholderDataInterface]
110 Возвращает PlaceholderDataInterfaceInfo.PlaceholderDataInterface == PlaceholderDataInterface
```

<a id="sym-390217"></a>

## FNiagaraPlaceholderDataInterfaceManager::PlaceholderHandleDeleted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 164 · function

```
void FNiagaraPlaceholderDataInterfaceManager::PlaceholderHandleDeleted(TWeakObjectPtr<UNiagaraDataInterface> PlaceholderDataInterfaceWeak)
```

AST · строки 164–177

```
166 Объявляет — int32 PlaceholderDataInterfaceInfoIndex = PlaceholderDataInterfaceInfos.IndexOfByPredicate([PlaceholderDataInterfaceWeak](const FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo) { return PlaceholderDataInterfaceInfo.PlaceholderDataInterface.HasSameIndexAndSerialNumber(PlaceholderDataInterfaceWeak); });
169 Если (PlaceholderDataInterfaceInfoIndex != INDEX_NONE)
171   Если (PlaceholderDataInterfaceWeak.IsValid())
173     Вызывает PlaceholderDataInterfaceWeak->OnChanged().RemoveAll(this)
175   Вызывает PlaceholderDataInterfaceInfos.RemoveAtSwap(PlaceholderDataInterfaceInfoIndex)
```

<a id="sym-390218"></a>

## FNiagaraPlaceholderDataInterfaceManager::PlaceholderHandleDeleted::__anonc169a5930302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 166 · function

```
FNiagaraPlaceholderDataInterfaceManager::PlaceholderHandleDeleted::__anonc169a5930302(const FPlaceholderDataInterfaceInfo& PlaceholderDataInterfaceInfo)
```

Лямбда AST · строки 166–167

```
166 Захват лямбды — [PlaceholderDataInterfaceWeak]
167 Возвращает PlaceholderDataInterfaceInfo.PlaceholderDataInterface.HasSameIndexAndSerialNumber(PlaceholderDataInterfaceWeak)
```

<a id="sym-390219"></a>

## FNiagaraPlaceholderDataInterfaceHandle::~FNiagaraPlaceholderDataInterfaceHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 179 · function

```
FNiagaraPlaceholderDataInterfaceHandle::~FNiagaraPlaceholderDataInterfaceHandle()
```

Передаёт управление OnDeleted.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает OnDeleted.ExecuteIfBound()
```

<a id="sym-390220"></a>

## FNiagaraPlaceholderDataInterfaceHandle::GetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 184 · function

```
UNiagaraDataInterface * FNiagaraPlaceholderDataInterfaceHandle::GetDataInterface() const
```

Возвращает результат DataInterface.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает DataInterface.Get()
```

<a id="sym-390221"></a>

## FNiagaraPlaceholderDataInterfaceHandle::FNiagaraPlaceholderDataInterfaceHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.cpp, строка 189 · function

```
FNiagaraPlaceholderDataInterfaceHandle::FNiagaraPlaceholderDataInterfaceHandle(FNiagaraPlaceholderDataInterfaceManager & InOwningManager,UNiagaraDataInterface & InDataInterface,FSimpleDelegate InOnDeleted)
```

AST · строки 189–194

```
191 Записывает в OwningManager значение &InOwningManager
192 Записывает в DataInterface значение &InDataInterface
193 Записывает в OnDeleted значение InOnDeleted
```

<a id="sym-390222"></a>

## FNiagaraPlaceholderDataInterfaceManager::FNiagaraPlaceholderDataInterfaceManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 41 · prototype

```
FNiagaraPlaceholderDataInterfaceManager::FNiagaraPlaceholderDataInterfaceManager(TSharedRef<FNiagaraSystemViewModel> InOwningSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390208)

<a id="sym-390223"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetOrCreatePlaceholderDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 49 · prototype

```
TSharedRef<FNiagaraPlaceholderDataInterfaceHandle> FNiagaraPlaceholderDataInterfaceManager::GetOrCreatePlaceholderDataInterface(const FGuid & OwningEmitterHandleId,UNiagaraNodeFunctionCall & OwningFunctionCall,const FNiagaraParameterHandle & InputHandle,const UClass * DataInterfaceClass)
```

[Разбор связанной реализации](symbols-0391.md#sym-390209)

Комментарий исходника

```
Gets or creates a placeholder data interface for the specified input on the specified function.  This should only be called
once it's been determined that the stack graph doesn't already have an override data interface defined.  The handle returned by this 
function is used to track the lifetime of the placeholder data interface and must be referenced while the placeholder data
interface is in use.
```

<a id="sym-390224"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 60 · prototype

```
TSharedPtr<FNiagaraPlaceholderDataInterfaceHandle> FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterface(const FGuid & OwningEmitterHandleId,UNiagaraNodeFunctionCall & OwningFunctionCall,const FNiagaraParameterHandle & InputHandle)
```

[Разбор связанной реализации](symbols-0391.md#sym-390210)

Комментарий исходника

```
Gets an existing placeholder data interface for the specified input on the specified function if it exists.  If a place holder
is not active for the input the pointer to the handle will be invalid.  The handle returned by this function is used to track
the lifetime of the placeholder data interface and must be referenced while the placeholder data interface is in use.
```

<a id="sym-390225"></a>

## FNiagaraPlaceholderDataInterfaceManager::TryGetOwnerInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 68 · prototype

```
bool FNiagaraPlaceholderDataInterfaceManager::TryGetOwnerInformation(UNiagaraDataInterface * InDataInterface,FGuid & OutOwningEmitterHandleId,UNiagaraNodeFunctionCall * & OutOwningFunctionCallNode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390211)

Комментарий исходника

```
Tries to get owner information for a managed data interfaces.
```

<a id="sym-390226"></a>

## FNiagaraPlaceholderDataInterfaceManager::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 70 · prototype

```
void FNiagaraPlaceholderDataInterfaceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0391.md#sym-390212)

<a id="sym-390227"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 71 · function

```
FString FNiagaraPlaceholderDataInterfaceManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraPlaceholderDataInterfaceManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает TEXT("FNiagaraPlaceholderDataInterfaceManager")
```

<a id="sym-390228"></a>

## FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterfaceInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 77 · prototype

```
FPlaceholderDataInterfaceInfo * FNiagaraPlaceholderDataInterfaceManager::GetPlaceholderDataInterfaceInfo(const FGuid & OwningEmitterHandleId,UNiagaraNodeFunctionCall & OwningFunctionCall,const FNiagaraParameterHandle & InputHandle)
```

[Разбор связанной реализации](symbols-0391.md#sym-390213)

<a id="sym-390229"></a>

## FNiagaraPlaceholderDataInterfaceManager::PlaceholderDataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 78 · prototype

```
void FNiagaraPlaceholderDataInterfaceManager::PlaceholderDataInterfaceChanged(TWeakObjectPtr<UNiagaraDataInterface> PlaceholderDataInterfaceWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390215)

<a id="sym-390230"></a>

## FNiagaraPlaceholderDataInterfaceManager::PlaceholderHandleDeleted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 79 · prototype

```
void FNiagaraPlaceholderDataInterfaceManager::PlaceholderHandleDeleted(TWeakObjectPtr<UNiagaraDataInterface> PlaceholderDataInterfaceWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390217)

<a id="sym-390231"></a>

## FNiagaraPlaceholderDataInterfaceHandle::~FNiagaraPlaceholderDataInterfaceHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 92 · prototype

```
FNiagaraPlaceholderDataInterfaceHandle::~FNiagaraPlaceholderDataInterfaceHandle()
```

[Разбор связанной реализации](symbols-0391.md#sym-390219)

<a id="sym-390232"></a>

## FNiagaraPlaceholderDataInterfaceHandle::GetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 95 · prototype

```
UNiagaraDataInterface * FNiagaraPlaceholderDataInterfaceHandle::GetDataInterface() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390220)

Комментарий исходника

```
Gets the data interface referenced by this handle.
```

<a id="sym-390233"></a>

## FNiagaraPlaceholderDataInterfaceHandle::FNiagaraPlaceholderDataInterfaceHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraPlaceholderDataInterfaceManager.h, строка 98 · prototype

```
FNiagaraPlaceholderDataInterfaceHandle::FNiagaraPlaceholderDataInterfaceHandle(FNiagaraPlaceholderDataInterfaceManager & InOwningManager,UNiagaraDataInterface & InDataInterface,FSimpleDelegate InOnDeleted)
```

[Разбор связанной реализации](symbols-0391.md#sym-390221)

<a id="sym-390234"></a>

## FNiagaraScratchPadScriptViewModel::FNiagaraScratchPadScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 25 · function

```
FNiagaraScratchPadScriptViewModel::FNiagaraScratchPadScriptViewModel(bool bInIsForDataProcessingOnly)
```

AST · строки 25–32

```
26 Инициализирует — : FNiagaraScriptViewModel(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FNiagaraScratchPadScriptViewModel::GetDisplayNameInternal)), ENiagaraParameterEditMode::EditAll, bInIsForDataProcessingOnly) , bIsPendingRename(false) , bIsPinned(false) , EditorHeight(300) , bHasPendingChanges(false)
31 Пустое тело функции.
```

<a id="sym-390235"></a>

## FNiagaraScratchPadScriptViewModel::~FNiagaraScratchPadScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 34 · function

```
FNiagaraScratchPadScriptViewModel::~FNiagaraScratchPadScriptViewModel()
```

AST · строки 34–49

```
36 Если (EditScript.Script != nullptr)
38   Если (EditScript.Script->GetLatestSource() != nullptr)
40     Объявляет — UNiagaraScriptSource* EditScriptSource = CastChecked<UNiagaraScriptSource>(EditScript.Script->GetLatestSource());
41     Если (EditScriptSource->NodeGraph != nullptr)
43       Вызывает EditScriptSource->NodeGraph->RemoveOnGraphNeedsRecompileHandler(OnGraphNeedsRecompileHandle)
46   Вызывает EditScript.Script->OnPropertyChanged().RemoveAll(this)
47   Записывает в EditScript.Script значение nullptr
```

<a id="sym-390236"></a>

## FNiagaraScratchPadScriptViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 51 · function

```
void FNiagaraScratchPadScriptViewModel::Initialize(UNiagaraScript * Script,UNiagaraScript * InEditScript,TWeakPtr<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 51–88

```
53 Записывает в OriginalScript значение Script
54 Записывает в SystemViewModel значение InSystemViewModel
58 Если (InEditScript)
60   Записывает в EditScript.Script значение InEditScript
61   Вызывает SetScript(EditScript)
63 Иначе
65   Записывает в EditScript.Script значение CastChecked<UNiagaraScript>(StaticDuplicateObject(Script, GetTransientPackage()))
66   Вызывает SetScript(EditScript)
68 Записывает в LastAppliedChangeID значение GetScriptChangeID()
70 Объявляет — UNiagaraScriptSource* EditScriptSource = CastChecked<UNiagaraScriptSource>(EditScript.Script->GetLatestSource());
71 Записывает в OnGraphNeedsRecompileHandle значение EditScriptSource->NodeGraph->AddOnGraphNeedsRecompileHandler(FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScratchPadScriptViewModel::OnScriptGraphChanged))
72 Вызывает EditScript.Script->OnPropertyChanged().AddSP(this, &FNiagaraScratchPadScriptViewModel::OnScriptPropertyChanged)
73 Записывает в ParameterPanelCommands значение MakeShared<FUICommandList>()
75 Записывает в ParameterPaneViewModel значение MakeShared<FNiagaraScriptToolkitParameterPanelViewModel>(this->AsShared())
76 Записывает в ExternalSelectionChangedDelegate значение ParameterPaneViewModel->GetOnExternalSelectionChangedDelegate().AddRaw(this, &FNiagaraScratchPadScriptViewModel::OnGraphSubObjectSelectionChanged)
77 Объявляет — FScriptToolkitUIContext UIContext = FScriptToolkitUIContext( FSimpleDelegate::CreateSP(ParameterPaneViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh), FSimpleDelegate(), //@todo(ng) skip binding refresh parameter definitions panel as scratchpad does not have a parameter definitions panel currently FSimpleDelegate::CreateSP(GetVariableSelection(), &FNiagaraObjectSelection::Refresh) );
82 Вызывает ParameterPaneViewModel->Init(UIContext)
84 Записывает в ScriptHierarchyViewModel значение NewObject<UNiagaraScriptParametersHierarchyViewModel>()
85 Вызывает ScriptHierarchyViewModel->Initialize(AsShared())
87 Вызывает ScriptHierarchyViewModel->GetOnHierarchyChangedDelegate().AddSP(this, &FNiagaraScratchPadScriptViewModel::OnHierarchyChanged)
```

<a id="sym-390237"></a>

## FNiagaraScratchPadScriptViewModel::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 90 · function

```
TSharedPtr<IAssetReferenceFilter> FNiagaraScratchPadScriptViewModel::MakeAssetReferenceFilter() const
```

AST · строки 90–100

```
92 Если (OriginalScript && GEditor)
94   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
95   Вызывает AssetReferenceFilterContext.AddReferencingAsset(OriginalScript)
96   Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
99 Возвращает {}
```

<a id="sym-390238"></a>

## FNiagaraScratchPadScriptViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 102 · function

```
bool FNiagaraScratchPadScriptViewModel::IsValid() const
```

AST · строки 102–105

```
104 Возвращает EditScript.Script != nullptr && GraphViewModel->GetScriptSource() != nullptr
```

<a id="sym-390239"></a>

## FNiagaraScratchPadScriptViewModel::OnGraphSubObjectSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 107 · function

```
void FNiagaraScratchPadScriptViewModel::OnGraphSubObjectSelectionChanged(const UObject * Obj)
```

AST · строки 107–110

```
109 Вызывает OnGraphSelectionChanged().Broadcast(Obj)
```

<a id="sym-390240"></a>

## FNiagaraScratchPadScriptViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 112 · function

```
void FNiagaraScratchPadScriptViewModel::Finalize()
```

AST · строки 112–126

```
115 Если (ParameterPaneViewModel.IsValid())
117   Вызывает ParameterPaneViewModel->GetOnExternalSelectionChangedDelegate().Remove(ExternalSelectionChangedDelegate)
118   Вызывает ParameterPaneViewModel.Reset()
121 Если (ScriptHierarchyViewModel != nullptr)
123   Вызывает ScriptHierarchyViewModel->Finalize()
124   Записывает в ScriptHierarchyViewModel значение nullptr
```

<a id="sym-390241"></a>

## FNiagaraScratchPadScriptViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 128 · function

```
void FNiagaraScratchPadScriptViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 128–132

```
130 Вызывает Collector.AddReferencedObject(EditScript.Script)
131 Вызывает Collector.AddReferencedObject(ScriptHierarchyViewModel)
```

<a id="sym-390242"></a>

## FNiagaraScratchPadScriptViewModel::GetOriginalScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 134 · function

```
UNiagaraScript * FNiagaraScratchPadScriptViewModel::GetOriginalScript() const
```

AST · строки 134–137

```
136 Возвращает OriginalScript
```

<a id="sym-390243"></a>

## FNiagaraScratchPadScriptViewModel::GetEditScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 139 · function

```
const FVersionedNiagaraScript & FNiagaraScratchPadScriptViewModel::GetEditScript() const
```

Границы Ctags · строки 139–142

```
141 Возвращает EditScript
```

<a id="sym-390244"></a>

## FNiagaraScratchPadScriptViewModel::GetEditableGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 144 · function

```
TArray<UNiagaraGraph * > FNiagaraScratchPadScriptViewModel::GetEditableGraphs()
```

AST · строки 144–152

```
146 Объявляет — TArray<UNiagaraGraph*> EditableGraphs;
147 Если (UNiagaraGraph* Graph = GetGraphViewModel()->GetGraph())
149   Вызывает EditableGraphs.Add(Graph)
151 Возвращает EditableGraphs
```

<a id="sym-390245"></a>

## FNiagaraScratchPadScriptViewModel::GetHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 154 · function

```
UNiagaraScriptParametersHierarchyViewModel * FNiagaraScratchPadScriptViewModel::GetHierarchyViewModel()
```

AST · строки 154–157

```
156 Возвращает ScriptHierarchyViewModel
```

<a id="sym-390246"></a>

## FNiagaraScratchPadScriptViewModel::GetParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 159 · function

```
TSharedPtr<INiagaraParameterPanelViewModel> FNiagaraScratchPadScriptViewModel::GetParameterPanelViewModel() const
```

AST · строки 159–162

```
161 Возвращает ParameterPaneViewModel
```

<a id="sym-390247"></a>

## FNiagaraScratchPadScriptViewModel::GetParameterPanelCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 164 · function

```
TSharedPtr<FUICommandList> FNiagaraScratchPadScriptViewModel::GetParameterPanelCommands() const
```

AST · строки 164–167

```
166 Возвращает ParameterPanelCommands
```

<a id="sym-390248"></a>

## FNiagaraScratchPadScriptViewModel::GetToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 169 · function

```
FText FNiagaraScratchPadScriptViewModel::GetToolTip() const
```

AST · строки 169–174

```
171 Возвращает FText::Format(LOCTEXT("ScratchPadScriptToolTipFormat", "Description: {0}{1}"), EditScript.GetScriptData()->Description.IsEmptyOrWhitespace() ? LOCTEXT("NoDescription", "(none)") : EditScript.GetScriptData()->Description, bHasPendingChanges ? LOCTEXT("HasPendingChangesStatus", "\n* Has pending changes to apply") : FText())
```

<a id="sym-390249"></a>

## FNiagaraScratchPadScriptViewModel::GetIsPendingRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 176 · function

```
bool FNiagaraScratchPadScriptViewModel::GetIsPendingRename() const
```

AST · строки 176–179

```
178 Возвращает bIsPendingRename
```

<a id="sym-390250"></a>

## FNiagaraScratchPadScriptViewModel::SetIsPendingRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 181 · function

```
void FNiagaraScratchPadScriptViewModel::SetIsPendingRename(bool bInIsPendingRename)
```

Выполняет присваивание bIsPendingRename из bInIsPendingRename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в bIsPendingRename значение bInIsPendingRename
```

<a id="sym-390251"></a>

## FNiagaraScratchPadScriptViewModel::SetScriptName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 186 · function

```
void FNiagaraScratchPadScriptViewModel::SetScriptName(FText InScriptName)
```

AST · строки 186–213

```
188 Объявляет — FString NewName = FNiagaraUtilities::SanitizeNameForObjectsAndPackages(InScriptName.ToString());
189 Если (OriginalScript->GetName() != NewName)
191   Объявляет — FScopedTransaction RenameTransaction(LOCTEXT("RenameScriptTransaction", "Rename scratch pad script."));
193   Объявляет — FName NewUniqueName = FNiagaraEditorUtilities::GetUniqueObjectName<UNiagaraScript>(OriginalScript->GetOuter(), *NewName);
195   Если (OriginalScript->HasAnyFlags(RF_Transactional) == false)
197     Вызывает OriginalScript->SetFlags(RF_Transactional)
200   Вызывает OriginalScript->Modify()
201   Вызывает OriginalScript->Rename(*NewUniqueName.ToString(), nullptr, REN_DontCreateRedirectors)
203   Объявляет — TArray<UNiagaraNodeFunctionCall*> ReferencingFunctionCallNodes;
204   Вызывает FNiagaraEditorUtilities::GetReferencingFunctionCallNodes(OriginalScript, ReferencingFunctionCallNodes)
205   Перебор — for(UNiagaraNodeFunctionCall* ReferencingFunctionCallNode : ReferencingFunctionCallNodes)
207     Вызывает FNiagaraScratchPadUtilities::FixFunctionInputsFromFunctionScriptRename(*ReferencingFunctionCallNode, NewUniqueName)
208     Вызывает ReferencingFunctionCallNode->MarkNodeRequiresSynchronization(TEXT("ScratchPad script renamed"), true)
211   Вызывает OnRenamedDelegate.Broadcast()
```

<a id="sym-390252"></a>

## FNiagaraScratchPadScriptViewModel::GetIsPinned

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 215 · function

```
bool FNiagaraScratchPadScriptViewModel::GetIsPinned() const
```

AST · строки 215–218

```
217 Возвращает bIsPinned
```

<a id="sym-390253"></a>

## FNiagaraScratchPadScriptViewModel::SetIsPinned

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 220 · function

```
void FNiagaraScratchPadScriptViewModel::SetIsPinned(bool bInIsPinned)
```

AST · строки 220–227

```
222 Если (bIsPinned != bInIsPinned)
224   Записывает в bIsPinned значение bInIsPinned
225   Вызывает OnPinnedChangedDelegate.Broadcast()
```

<a id="sym-390254"></a>

## FNiagaraScratchPadScriptViewModel::TransferFromOldWhenDoingApply

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 229 · function

```
void FNiagaraScratchPadScriptViewModel::TransferFromOldWhenDoingApply(TSharedPtr<FNiagaraScratchPadScriptViewModel> InOldScriptVM)
```

AST · строки 229–237

```
233 Если (InOldScriptVM.IsValid())
235   Записывает в bHasPendingChanges значение InOldScriptVM->bHasPendingChanges
```

<a id="sym-390255"></a>

## FNiagaraScratchPadScriptViewModel::GetEditorHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 240 · function

```
float FNiagaraScratchPadScriptViewModel::GetEditorHeight() const
```

AST · строки 240–243

```
242 Возвращает EditorHeight
```

<a id="sym-390256"></a>

## FNiagaraScratchPadScriptViewModel::SetEditorHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 245 · function

```
void FNiagaraScratchPadScriptViewModel::SetEditorHeight(float InEditorHeight)
```

Выполняет присваивание EditorHeight из InEditorHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в EditorHeight значение InEditorHeight
```

<a id="sym-390257"></a>

## FNiagaraScratchPadScriptViewModel::HasUnappliedChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 250 · function

```
bool FNiagaraScratchPadScriptViewModel::HasUnappliedChanges() const
```

AST · строки 250–253

```
252 Возвращает bHasPendingChanges || (LastAppliedChangeID.IsValid() && LastAppliedChangeID != GetScriptChangeID())
```

<a id="sym-390258"></a>

## FNiagaraScratchPadScriptViewModel::ApplyChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 255 · function

```
void FNiagaraScratchPadScriptViewModel::ApplyChanges()
```

AST · строки 255–276

```
257 Вызывает ResetLoaders(OriginalScript->GetOutermost())
259 Записывает в OriginalScript значение Cast<UNiagaraScript>(StaticDuplicateObject(EditScript.Script, OriginalScript->GetOuter(), OriginalScript->GetFName(), RF_AllFlags, OriginalScript->GetClass()))
260 Записывает в bHasPendingChanges значение false
261 Записывает в LastAppliedChangeID значение GetScriptChangeID()
263 Объявляет — TArray<UNiagaraNodeFunctionCall*> FunctionCallNodesToRefresh;
264 Вызывает FNiagaraEditorUtilities::GetReferencingFunctionCallNodes(OriginalScript, FunctionCallNodesToRefresh)
266 Перебор — for (UNiagaraNodeFunctionCall* FunctionCallNodeToRefresh : FunctionCallNodesToRefresh)
268   Вызывает FunctionCallNodeToRefresh->RefreshFromExternalChanges()
269   Вызывает FunctionCallNodeToRefresh->MarkNodeRequiresSynchronization(TEXT("ScratchPadChangesApplied"), true)
272 Объявляет — TSharedRef<FNiagaraScriptViewModel> ViewModel = AsShared();
273 Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel = StaticCastSharedRef<FNiagaraScratchPadScriptViewModel>(ViewModel);
274 Вызывает OnHasUnappliedChangesChangedDelegate.Broadcast()
275 Вызывает OnChangesAppliedDelegate.Broadcast(ScratchPadScriptViewModel)
```

<a id="sym-390259"></a>

## FNiagaraScratchPadScriptViewModel::ApplyChangesAndSave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 278 · function

```
void FNiagaraScratchPadScriptViewModel::ApplyChangesAndSave()
```

AST · строки 278–285

```
280 Вызывает ApplyChanges()
282 Объявляет — const bool bCheckDirty = false;
283 Объявляет — const bool bPromptToSave = false;
284 Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ OriginalScript->GetPackage() }, bCheckDirty, bPromptToSave)
```

<a id="sym-390260"></a>

## FNiagaraScratchPadScriptViewModel::DiscardChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 287 · function

```
void FNiagaraScratchPadScriptViewModel::DiscardChanges()
```

Передаёт управление OnRequestDiscardChangesDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает OnRequestDiscardChangesDelegate.ExecuteIfBound()
```

<a id="sym-390261"></a>

## FNiagaraScratchPadScriptViewModel::OnRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 292 · function

```
FNiagaraScratchPadScriptViewModel::FOnRenamed & FNiagaraScratchPadScriptViewModel::OnRenamed()
```

Границы Ctags · строки 292–295

```
294 Возвращает OnRenamedDelegate
```

<a id="sym-390262"></a>

## FNiagaraScratchPadScriptViewModel::OnPinnedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 297 · function

```
FNiagaraScratchPadScriptViewModel::FOnPinnedChanged & FNiagaraScratchPadScriptViewModel::OnPinnedChanged()
```

Границы Ctags · строки 297–300

```
299 Возвращает OnPinnedChangedDelegate
```

<a id="sym-390263"></a>

## FNiagaraScratchPadScriptViewModel::OnHasUnappliedChangesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 302 · function

```
FNiagaraScratchPadScriptViewModel::FOnHasUnappliedChangesChanged & FNiagaraScratchPadScriptViewModel::OnHasUnappliedChangesChanged()
```

Границы Ctags · строки 302–305

```
304 Возвращает OnHasUnappliedChangesChangedDelegate
```

<a id="sym-390264"></a>

## FNiagaraScratchPadScriptViewModel::OnChangesApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 307 · function

```
FNiagaraScratchPadScriptViewModel::FOnChangesApplied & FNiagaraScratchPadScriptViewModel::OnChangesApplied()
```

Границы Ctags · строки 307–310

```
309 Возвращает OnChangesAppliedDelegate
```

<a id="sym-390265"></a>

## FNiagaraScratchPadScriptViewModel::OnRequestDiscardChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 312 · function

```
FSimpleDelegate & FNiagaraScratchPadScriptViewModel::OnRequestDiscardChanges()
```

Границы Ctags · строки 312–315

```
314 Возвращает OnRequestDiscardChangesDelegate
```

<a id="sym-390266"></a>

## FNiagaraScratchPadScriptViewModel::OnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 317 · function

```
void FNiagaraScratchPadScriptViewModel::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

AST · строки 317–324

```
319 Если (bHasPendingChanges == false)
321   Записывает в bHasPendingChanges значение true
322   Вызывает OnHasUnappliedChangesChangedDelegate.Broadcast()
```

<a id="sym-390267"></a>

## FNiagaraScratchPadScriptViewModel::GetDisplayNameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 326 · function

```
FText FNiagaraScratchPadScriptViewModel::GetDisplayNameInternal() const
```

AST · строки 326–329

```
328 Возвращает FText::FromString(OriginalScript->GetName())
```

<a id="sym-390268"></a>

## FNiagaraScratchPadScriptViewModel::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 331 · function

```
void FNiagaraScratchPadScriptViewModel::OnScriptGraphChanged(const FEdGraphEditAction & Action)
```

AST · строки 331–338

```
333 Если (bHasPendingChanges == false)
335   Записывает в bHasPendingChanges значение true
336   Вызывает OnHasUnappliedChangesChangedDelegate.Broadcast()
```

<a id="sym-390269"></a>

## FNiagaraScratchPadScriptViewModel::OnScriptPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 340 · function

```
void FNiagaraScratchPadScriptViewModel::OnScriptPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 340–347

```
342 Если (bHasPendingChanges == false)
344   Записывает в bHasPendingChanges значение true
345   Вызывает OnHasUnappliedChangesChangedDelegate.Broadcast()
```

<a id="sym-390270"></a>

## FNiagaraScratchPadScriptViewModel::GetScriptChangeID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 349 · function

```
FGuid FNiagaraScratchPadScriptViewModel::GetScriptChangeID() const
```

AST · строки 349–356

```
351 Если (Source.IsValid() && Source->NodeGraph)
353   Возвращает Source->NodeGraph->GetChangeID()
355 Возвращает FGuid()
```

<a id="sym-390271"></a>

## FNiagaraScratchPadScriptViewModel::OnNodeIDFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 358 · function

```
FNiagaraScratchPadScriptViewModel::FOnNodeIDFocusRequested & FNiagaraScratchPadScriptViewModel::OnNodeIDFocusRequested()
```

Границы Ctags · строки 358–361

```
360 Возвращает OnNodeIDFocusRequestedDelegate
```

<a id="sym-390272"></a>

## FNiagaraScratchPadScriptViewModel::OnPinIDFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 362 · function

```
FNiagaraScratchPadScriptViewModel::FOnPinIDFocusRequested & FNiagaraScratchPadScriptViewModel::OnPinIDFocusRequested()
```

Границы Ctags · строки 362–365

```
364 Возвращает OnPinIDFocusRequestedDelegate
```

<a id="sym-390273"></a>

## FNiagaraScratchPadScriptViewModel::RaisePinFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 367 · function

```
void FNiagaraScratchPadScriptViewModel::RaisePinFocusRequested(FNiagaraScriptIDAndGraphFocusInfo * InFocusInfo)
```

Передаёт управление OnNodeIDFocusRequestedDelegate.Broadcast с аргументами InFocusInfo. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает OnNodeIDFocusRequestedDelegate.Broadcast(InFocusInfo)
```

<a id="sym-390274"></a>

## FNiagaraScratchPadScriptViewModel::RaiseNodeFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadScriptViewModel.cpp, строка 371 · function

```
void FNiagaraScratchPadScriptViewModel::RaiseNodeFocusRequested(FNiagaraScriptIDAndGraphFocusInfo * InFocusInfo)
```

Передаёт управление OnPinIDFocusRequestedDelegate.Broadcast с аргументами InFocusInfo. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает OnPinIDFocusRequestedDelegate.Broadcast(InFocusInfo)
```

<a id="sym-390275"></a>

## FNiagaraScratchPadUtilities::FixFunctionInputsFromFunctionScriptRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadUtilities.cpp, строка 12 · function

```
void FNiagaraScratchPadUtilities::FixFunctionInputsFromFunctionScriptRename(UNiagaraNodeFunctionCall & FunctionCallNode,FName NewScriptName)
```

AST · строки 12–26

```
14 Объявляет — FString OldFunctionName = FunctionCallNode.GetFunctionName();
15 Если (OldFunctionName == NewScriptName.ToString())
17   Завершает вызов без значения
20 Вызывает FunctionCallNode.Modify()
21 Вызывает FunctionCallNode.SuggestName(FString())
22 Объявляет — const FString NewFunctionName = FunctionCallNode.GetFunctionName();
23 Объявляет — UNiagaraSystem* System = FunctionCallNode.GetTypedOuter<UNiagaraSystem>();
24 Объявляет — FVersionedNiagaraEmitter Emitter = FunctionCallNode.GetNiagaraGraph()->GetOwningEmitter();
25 Вызывает FNiagaraStackGraphUtilities::RenameReferencingParameters(System, Emitter, FunctionCallNode, OldFunctionName, NewFunctionName)
```

<a id="sym-390276"></a>

## FNiagaraScratchPadUtilities::FixExternalScratchPadScriptsForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadUtilities.cpp, строка 28 · function

```
void FNiagaraScratchPadUtilities::FixExternalScratchPadScriptsForEmitter(UNiagaraSystem & SourceSystem,const FVersionedNiagaraEmitter & TargetEmitter)
```

AST · строки 28–118

```
30 Если ( TargetEmitter.Emitter == nullptr )
32   Завершает вызов без значения
35 Объявляет — UNiagaraSystem* TargetSystem = TargetEmitter.Emitter->GetTypedOuter<UNiagaraSystem>();
36 Объявляет — FVersionedNiagaraEmitterData* EmitterData = TargetEmitter.GetEmitterData();
37 Если (EmitterData && TargetSystem != &SourceSystem)
39   Объявляет — UNiagaraScriptSource* EmitterScriptSource = Cast<UNiagaraScriptSource>(EmitterData->GraphSource);
40   Если (ensureMsgf(EmitterScriptSource != nullptr, TEXT("Emitter script source was null. Target Emitter: %s"), *TargetEmitter.Emitter->GetPathName()))
43     Объявляет — TArray<UNiagaraNodeFunctionCall*> AllFunctionCallNodes;
44     Вызывает EmitterScriptSource->NodeGraph->GetNodesOfClass<UNiagaraNodeFunctionCall>(AllFunctionCallNodes)
46     Объявляет — TArray<UNiagaraNodeFunctionCall*> ExternalScratchFunctionCallNodes;
47     Перебор — for (UNiagaraNodeFunctionCall* FunctionCallNode : AllFunctionCallNodes)
49       Если (FunctionCallNode->IsA<UNiagaraNodeAssignment>() == false && FunctionCallNode->FunctionScript != nullptr && FunctionCallNode->FunctionScript->IsAsset() == false)
53         Объявляет — UNiagaraSystem* ScriptOwningSystem = FunctionCallNode->FunctionScript->GetTypedOuter<UNiagaraSystem>();
54         Если (ScriptOwningSystem == &SourceSystem)
56           Вызывает ExternalScratchFunctionCallNodes.Add(FunctionCallNode)
62     Объявляет — UObject* TargetScratchPadScriptOuter = nullptr;
63     Операция — using ScriptArrayType = decltype(EmitterData->ScratchPads->Scripts);
64     Объявляет — ScriptArrayType* TargetScratchPadScriptArray = nullptr;
65     Если (TargetSystem != nullptr)
67       Записывает в TargetScratchPadScriptOuter значение TargetSystem
68       Записывает в TargetScratchPadScriptArray значение &TargetSystem->ScratchPadScripts
70     Иначе
72       Записывает в TargetScratchPadScriptOuter значение TargetEmitter.Emitter
73       Записывает в TargetScratchPadScriptArray значение &EmitterData->ScratchPads->Scripts
77     Если (ensureMsgf(TargetScratchPadScriptOuter != nullptr && TargetScratchPadScriptArray != nullptr, TEXT("Failed to find target outer and array for fixing up  external scratch pad scripts.  Target Emitter: %s"), *TargetEmitter.Emitter->GetPathName()))
81       Объявляет — TMap<UNiagaraScript*, TArray<UNiagaraNodeFunctionCall*>> ExternalScratchPadScriptToFunctionCallNodes;
82       Перебор — for (UNiagaraNodeFunctionCall* ExternalScratchFunctionCallNode : ExternalScratchFunctionCallNodes)
84         Объявляет — TArray<UNiagaraNodeFunctionCall*>& FunctionCallNodesForScript = ExternalScratchPadScriptToFunctionCallNodes.FindOrAdd(ExternalScratchFunctionCallNode->FunctionScript);
85         Вызывает FunctionCallNodesForScript.Add(ExternalScratchFunctionCallNode)
89       Объявляет — TSet<FName> ExistingScratchPadScriptNames;
90       Перебор — for (UNiagaraScript* ExistingScratchPadScript : (*TargetScratchPadScriptArray))
92         Вызывает ExistingScratchPadScriptNames.Add(*ExistingScratchPadScript->GetName())
96       Перебор — for (TPair<UNiagaraScript*, TArray<UNiagaraNodeFunctionCall*>> ExternalScratchPadScriptFunctionCallNodesPair : ExternalScratchPadScriptToFunctionCallNodes)
98         Объявляет — UNiagaraScript* ExternalScratchPadScript = ExternalScratchPadScriptFunctionCallNodesPair.Key;
99         Объявляет — TArray<UNiagaraNodeFunctionCall*>& FunctionCallNodes = ExternalScratchPadScriptFunctionCallNodesPair.Value;
101         Объявляет — FName TargetName = *ExternalScratchPadScript->GetName();
102         Объявляет — FName UniqueTargetName = FNiagaraEditorUtilities::GetUniqueObjectName<UNiagaraScript>(TargetScratchPadScriptOuter, TargetName.ToString());
103         Объявляет — UNiagaraScript* TargetScratchPadScriptCopy = CastChecked<UNiagaraScript>(StaticDuplicateObject(ExternalScratchPadScript, TargetScratchPadScriptOuter, UniqueTargetName));
104         Вызывает TargetScratchPadScriptArray->Add(TargetScratchPadScriptCopy)
106         Перебор — for (UNiagaraNodeFunctionCall* FunctionCallNode : FunctionCallNodes)
108           Записывает в FunctionCallNode->FunctionScript значение TargetScratchPadScriptCopy
109           Вызывает FixFunctionInputsFromFunctionScriptRename(*FunctionCallNode, UniqueTargetName)
110           Вызывает FunctionCallNode->MarkNodeRequiresSynchronization(TEXT("Fix externally referenced scratch pad scripts."), true)
113         Вызывает ExistingScratchPadScriptNames.Add(UniqueTargetName)
```

<a id="sym-390277"></a>

## FNiagaraScratchPadUtilities::FixFunctionInputsFromFunctionScriptRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadUtilities.h, строка 15 · prototype

```
void FNiagaraScratchPadUtilities::FixFunctionInputsFromFunctionScriptRename(UNiagaraNodeFunctionCall & FunctionCallNode,FName NewScriptName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390275)

Комментарий исходника

```
Fixes parameter map pins and rapid iteration parameters which are used to configure inputs for modules and dynamic inputs after 
the scratch pad script a function call node references is renamed.
```

<a id="sym-390278"></a>

## FNiagaraScratchPadUtilities::FixExternalScratchPadScriptsForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadUtilities.h, строка 19 · prototype

```
void FNiagaraScratchPadUtilities::FixExternalScratchPadScriptsForEmitter(UNiagaraSystem & SourceSystem,const FVersionedNiagaraEmitter & TargetEmitter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390276)

Комментарий исходника

```
Fixes function call nodes in an emitter which reference scratch pad scripts from another system which can happen when copying
and pasting emitters between systems, and when saving system emitters as assets.
```

<a id="sym-390279"></a>

## UNiagaraScratchPadViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 40 · function

```
void UNiagaraScratchPadViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 40–50

```
42 Записывает в SystemViewModelWeak значение InSystemViewModel
43 Записывает в ObjectSelection значение MakeShared<FNiagaraObjectSelection>()
44 Вызывает RefreshScriptViewModels()
45 Если (ScriptViewModels.Num() > 0)
47   Вызывает SetActiveScriptViewModel(ScriptViewModels[0])
49 Записывает в AvailableUsages значение { ENiagaraScriptUsage::DynamicInput, ENiagaraScriptUsage::Module }
```

<a id="sym-390280"></a>

## UNiagaraScratchPadViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 52 · function

```
void UNiagaraScratchPadViewModel::Finalize()
```

AST · строки 52–62

```
54 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel : ScriptViewModels)
56   Вызывает TearDownScriptViewModel(ScriptViewModel)
58 Вызывает ScriptViewModels.Empty()
59 Вызывает PinnedScriptViewModels.Empty()
60 Вызывает EditScriptViewModels.Empty()
61 Вызывает ActiveScriptViewModel.Reset()
```

<a id="sym-390281"></a>

## GetOuterAndTargetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 64 · function

```
void GetOuterAndTargetScripts(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,UObject * & OutOuter,TArray<TObjectPtr<UNiagaraScript>> * & OutTargetScripts)
```

AST · строки 64–86

```
66 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
68   Записывает в OutOuter значение &SystemViewModel->GetSystem()
69   Записывает в OutTargetScripts значение &SystemViewModel->GetSystem().ScratchPadScripts
71 Иначе
73   Если (SystemViewModel->GetSystem().GetEmitterHandles().Num() == 1)
75     Объявляет — FVersionedNiagaraEmitter TargetEmitter = SystemViewModel->GetSystem().GetEmitterHandles()[0].GetInstance();
76     Объявляет — FVersionedNiagaraEmitterData* EmitterData = TargetEmitter.GetEmitterData();
77     Записывает в OutOuter значение EmitterData->ScratchPads
78     Записывает в OutTargetScripts значение &EmitterData->ScratchPads->Scripts
80   Иначе
82     Записывает в OutOuter значение nullptr
83     Записывает в OutTargetScripts значение nullptr
```

<a id="sym-390282"></a>

## UpdateChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 88 · function

```
void UpdateChangeId(TSharedRef<FNiagaraSystemViewModel> SystemViewModel)
```

AST · строки 88–98

```
90 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
92   Если (SystemViewModel->GetSystem().GetEmitterHandles().Num() == 1)
94     Объявляет — UNiagaraEmitter* TargetEmitter = SystemViewModel->GetSystem().GetEmitterHandles()[0].GetInstance().Emitter;
95     Вызывает TargetEmitter->NotifyScratchPadScriptsChanged()
```

<a id="sym-390283"></a>

## UNiagaraScratchPadViewModel::RefreshScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 100 · function

```
void UNiagaraScratchPadViewModel::RefreshScriptViewModels()
```

AST · строки 100–236

```
102 Объявляет — TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> OldScriptViewModelsRemaining = ScriptViewModels;
103 Вызывает ScriptViewModels.Empty()
104 Вызывает bHasUnappliedChangesCache.Reset()
106 Объявляет — bool bViewModelsChanged = false;
108 Объявляет — UObject* ScriptOuter;
109 Объявляет — TArray<TObjectPtr<UNiagaraScript>>* TargetScripts;
110 Вызывает GetOuterAndTargetScripts(GetSystemViewModel(), ScriptOuter, TargetScripts)
112 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ForceSetActiveDocumentAtEnd;
114 Объявляет — TArray<UNiagaraGraph*> GraphsToClose;
115 Объявляет — TArray<UNiagaraGraph*> GraphsToOpen;
116 Если (ScriptOuter != nullptr && TargetScripts != nullptr)
118   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ActiveScratchViewModel = GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
119   Цикл — for (int32 i = 0; i < (*TargetScripts).Num(); i++)
121     Объявляет — UNiagaraScript* ScratchPadScript = (*TargetScripts)[i];
122     Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModel;
124     Если (GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
127       Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel>* OldScriptViewModel = OldScriptViewModelsRemaining.FindByPredicate( [ScratchPadScript](TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel) { return ScriptViewModel->GetOriginalScript() == ScratchPadScript; });
129       Если (OldScriptViewModel != nullptr)
131         Записывает в ScriptViewModel значение *OldScriptViewModel
132         Вызывает OldScriptViewModelsRemaining.Remove(ScriptViewModel.ToSharedRef())
134       Иначе
136         Записывает в ScriptViewModel значение CreateAndSetupScriptviewModel(ScratchPadScript, nullptr)
137         Записывает в bViewModelsChanged значение true
140     Иначе
145       Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel>* OldScriptViewModelRef = OldScriptViewModelsRemaining.FindByPredicate( [ScratchPadScript](TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel) { return ScriptViewModel->GetOriginalScript()->GetFName() == ScratchPadScript->GetFName(); });
149       Если (OldScriptViewModelRef != nullptr)
151         Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> OldScriptViewModel = (*OldScriptViewModelRef);
153         Записывает в ScriptViewModel значение CreateAndSetupScriptviewModel(ScratchPadScript, OldScriptViewModel->GetEditScript().Script)
155         Вызывает ScriptViewModel->TransferFromOldWhenDoingApply(OldScriptViewModel)
158         Если (ActiveScratchViewModel == OldScriptViewModel)
160           Записывает в ForceSetActiveDocumentAtEnd значение ScriptViewModel
164         Вызывает GetSystemViewModel()->GetDocumentViewModel()->SwapEditableScripts(OldScriptViewModel, ScriptViewModel)
166         Вызывает OldScriptViewModel->SetScript(FVersionedNiagaraScript())
167         Вызывает OldScriptViewModelsRemaining.Remove(OldScriptViewModel.ToSharedRef())
168         Вызывает OldScriptViewModel.Reset()
170       Иначе
172         Записывает в ScriptViewModel значение CreateAndSetupScriptviewModel(ScratchPadScript, nullptr)
174       Записывает в bViewModelsChanged значение true
176     Вызывает ScriptViewModels.Add(ScriptViewModel.ToSharedRef())
180 Если (OldScriptViewModelsRemaining.Num() > 0)
182   Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> OldScriptViewModel : OldScriptViewModelsRemaining)
184     Вызывает TearDownScriptViewModel(OldScriptViewModel)
186   Записывает в bViewModelsChanged значение true
189 Объявляет — bool bEditViewModelsChanged = false;
190 Если (ActiveScriptViewModel.IsValid() && ScriptViewModels.Contains(ActiveScriptViewModel.ToSharedRef()) == false)
192   Объявляет — bool bRefreshEditScriptViewModels = false;
193   Вызывает ResetActiveScriptViewModelInternal(bRefreshEditScriptViewModels)
194   Записывает в bEditViewModelsChanged значение true
197 Объявляет — TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> OldPinnedScriptViewModels = PinnedScriptViewModels;
198 Вызывает PinnedScriptViewModels.Empty()
199 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> OldPinnedScriptViewModel : OldPinnedScriptViewModels)
202   Если (ScriptViewModels.Contains(OldPinnedScriptViewModel))
204     Вызывает PinnedScriptViewModels.Add(OldPinnedScriptViewModel)
206   Иначе
208     Записывает в bEditViewModelsChanged значение true
212 Если (bEditViewModelsChanged)
214   Вызывает RefreshEditScriptViewModels()
218 Цикл — for (int32 i = 0; i < ScriptViewModels.Num(); i++)
220   Объявляет — TArray<TSharedPtr<FNiagaraScriptViewModel>> ExistingViewModels;
221   Вызывает TNiagaraViewModelManager<UNiagaraScript, FNiagaraScriptViewModel>::GetAllViewModelsForObject(ScriptViewModels[i]->GetEditScript().Script, ExistingViewModels)
223   Операция — (ensureMsgf(ExistingViewModels.Num() == 1, TEXT("Missing or duplicate script view models detected.  Can not create script details customization.")))
227 Если (bViewModelsChanged)
229   Вызывает OnScriptViewModelsChangedDelegate.Broadcast()
232 Если (ForceSetActiveDocumentAtEnd.IsValid())
234   Вызывает FocusScratchPadScriptViewModel(ForceSetActiveDocumentAtEnd.ToSharedRef())
```

<a id="sym-390284"></a>

## UNiagaraScratchPadViewModel::RefreshScriptViewModels::__anon5cd0ca330102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 128 · function

```
UNiagaraScratchPadViewModel::RefreshScriptViewModels::__anon5cd0ca330102(TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [ScratchPadScript]
128 Возвращает ScriptViewModel->GetOriginalScript() == ScratchPadScript
```

<a id="sym-390285"></a>

## UNiagaraScratchPadViewModel::RefreshScriptViewModels::__anon5cd0ca330202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 146 · function

```
UNiagaraScratchPadViewModel::RefreshScriptViewModels::__anon5cd0ca330202(TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [ScratchPadScript]
146 Возвращает ScriptViewModel->GetOriginalScript()->GetFName() == ScratchPadScript->GetFName()
```

<a id="sym-390286"></a>

## UNiagaraScratchPadViewModel::ApplyScratchPadChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 238 · function

```
void UNiagaraScratchPadViewModel::ApplyScratchPadChanges()
```

AST · строки 238–247

```
240 Перебор — for(const TSharedRef<FNiagaraScratchPadScriptViewModel>& ScriptViewModel : ScriptViewModels)
242   Если (ScriptViewModel->HasUnappliedChanges())
244     Вызывает ScriptViewModel->ApplyChanges()
```

<a id="sym-390287"></a>

## UNiagaraScratchPadViewModel::GetScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 249 · function

```
const TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> & UNiagaraScratchPadViewModel::GetScriptViewModels() const
```

Границы Ctags · строки 249–252

```
251 Возвращает ScriptViewModels
```

<a id="sym-390288"></a>

## UNiagaraScratchPadViewModel::GetEditScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 254 · function

```
const TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> & UNiagaraScratchPadViewModel::GetEditScriptViewModels() const
```

Границы Ctags · строки 254–257

```
256 Возвращает EditScriptViewModels
```

<a id="sym-390289"></a>

## UNiagaraScratchPadViewModel::GetViewModelForScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 259 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetViewModelForScript(UNiagaraScript * InScript)
```

AST · строки 259–267

```
261 Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel>* ViewModelForScript = ScriptViewModels.FindByPredicate([InScript](TSharedRef<FNiagaraScratchPadScriptViewModel>& ScriptViewModel) { return ScriptViewModel->GetOriginalScript() == InScript; });
262 Если (ViewModelForScript != nullptr)
264   Возвращает *ViewModelForScript
266 Возвращает TSharedPtr<FNiagaraScratchPadScriptViewModel>()
```

<a id="sym-390290"></a>

## UNiagaraScratchPadViewModel::GetViewModelForScript::__anon5cd0ca330302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 261 · function

```
UNiagaraScratchPadViewModel::GetViewModelForScript::__anon5cd0ca330302(TSharedRef<FNiagaraScratchPadScriptViewModel>& ScriptViewModel)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [InScript]
261 Возвращает ScriptViewModel->GetOriginalScript() == InScript
```

<a id="sym-390291"></a>

## UNiagaraScratchPadViewModel::GetViewModelForScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 269 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetViewModelForScript(FName InScriptName)
```

AST · строки 269–277

```
271 Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel>* ViewModelForScript = ScriptViewModels.FindByPredicate([InScriptName](TSharedRef<FNiagaraScratchPadScriptViewModel>& ScriptViewModel) { return ScriptViewModel->GetOriginalScript()->GetFName().IsEqual(InScriptName, ENameCase::IgnoreCase, false); });
272 Если (ViewModelForScript != nullptr)
274   Возвращает *ViewModelForScript
276 Возвращает TSharedPtr<FNiagaraScratchPadScriptViewModel>()
```

<a id="sym-390292"></a>

## UNiagaraScratchPadViewModel::GetViewModelForScript::__anon5cd0ca330402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 271 · function

```
UNiagaraScratchPadViewModel::GetViewModelForScript::__anon5cd0ca330402(TSharedRef<FNiagaraScratchPadScriptViewModel>& ScriptViewModel)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [InScriptName]
271 Возвращает ScriptViewModel->GetOriginalScript()->GetFName().IsEqual(InScriptName, ENameCase::IgnoreCase, false)
```

<a id="sym-390293"></a>

## UNiagaraScratchPadViewModel::GetViewModelForEditScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 281 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetViewModelForEditScript(UNiagaraScript * InEditScript)
```

AST · строки 281–289

```
283 Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel>* ViewModelForEditScript = ScriptViewModels.FindByPredicate([InEditScript](TSharedRef<FNiagaraScratchPadScriptViewModel>& ScriptViewModel) { return ScriptViewModel->GetEditScript().Script == InEditScript; });
284 Если (ViewModelForEditScript != nullptr)
286   Возвращает *ViewModelForEditScript
288 Возвращает TSharedPtr<FNiagaraScratchPadScriptViewModel>()
```

<a id="sym-390294"></a>

## UNiagaraScratchPadViewModel::GetViewModelForEditScript::__anon5cd0ca330502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 283 · function

```
UNiagaraScratchPadViewModel::GetViewModelForEditScript::__anon5cd0ca330502(TSharedRef<FNiagaraScratchPadScriptViewModel>& ScriptViewModel)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [InEditScript]
283 Возвращает ScriptViewModel->GetEditScript().Script == InEditScript
```

<a id="sym-390295"></a>

## UNiagaraScratchPadViewModel::GetAvailableUsages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 291 · function

```
const TArray<ENiagaraScriptUsage> & UNiagaraScratchPadViewModel::GetAvailableUsages() const
```

Границы Ctags · строки 291–294

```
293 Возвращает AvailableUsages
```

<a id="sym-390296"></a>

## UNiagaraScratchPadViewModel::GetDisplayNameForUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 296 · function

```
FText UNiagaraScratchPadViewModel::GetDisplayNameForUsage(ENiagaraScriptUsage InUsage) const
```

AST · строки 296–309

```
298 Выбор ветви — switch (InUsage)
300   Ветка ENiagaraScriptUsage::DynamicInput
301     Возвращает LOCTEXT("DynamicInputDisplayName", "Dynamic Inputs")
302   Ветка ENiagaraScriptUsage::Module
303     Возвращает LOCTEXT("ModuleDisplayName", "Modules")
304   Ветка ENiagaraScriptUsage::Function
305     Возвращает LOCTEXT("FunctionDisplayName", "Functions")
306   Ветка default
307     Возвращает LOCTEXT("InvalidUsageDisplayName", "Invalid")
```

<a id="sym-390297"></a>

## UNiagaraScratchPadViewModel::GetObjectSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 311 · function

```
TSharedRef<FNiagaraObjectSelection> UNiagaraScratchPadViewModel::GetObjectSelection()
```

Возвращает результат ObjectSelection.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает ObjectSelection.ToSharedRef()
```

<a id="sym-390298"></a>

## UNiagaraScratchPadViewModel::GetActiveScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 316 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetActiveScriptViewModel()
```

AST · строки 316–319

```
318 Возвращает ActiveScriptViewModel
```

<a id="sym-390299"></a>

## UNiagaraScratchPadViewModel::SetActiveScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 321 · function

```
void UNiagaraScratchPadViewModel::SetActiveScriptViewModel(TSharedRef<FNiagaraScratchPadScriptViewModel> InActiveScriptViewModel)
```

AST · строки 321–331

```
323 Если (ensureMsgf(ScriptViewModels.Contains(InActiveScriptViewModel), TEXT("Can only set an active view model from this scratch pad view model.")))
325   Записывает в ActiveScriptViewModel значение InActiveScriptViewModel
326   Объявляет — const FVersionedNiagaraScript& EditScript = ActiveScriptViewModel->GetEditScript();
327   Вызывает ObjectSelection->SetSelectedObject(EditScript.Script, &EditScript.Version)
328   Вызывает RefreshEditScriptViewModels()
329   Вызывает OnActiveScriptChangedDelegate.Broadcast()
```

<a id="sym-390300"></a>

## UNiagaraScratchPadViewModel::FocusScratchPadScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 333 · function

```
void UNiagaraScratchPadViewModel::FocusScratchPadScriptViewModel(TSharedRef<FNiagaraScratchPadScriptViewModel> InScriptViewModel)
```

AST · строки 333–340

```
335 Если (ensureMsgf(ScriptViewModels.Contains(InScriptViewModel), TEXT("Can only focus a view model from this scratch pad view model.")))
337   Вызывает SetActiveScriptViewModel(InScriptViewModel)
338   Вызывает GetSystemViewModel()->GetDocumentViewModel()->OpenChildScript(InScriptViewModel->GetGraphViewModel()->GetGraph())
```

<a id="sym-390301"></a>

## UNiagaraScratchPadViewModel::ResetActiveScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 342 · function

```
void UNiagaraScratchPadViewModel::ResetActiveScriptViewModel()
```

AST · строки 342–346

```
344 Объявляет — bool bRefreshEditScriptViewModels = true;
345 Вызывает ResetActiveScriptViewModelInternal(bRefreshEditScriptViewModels)
```

<a id="sym-390302"></a>

## UNiagaraScratchPadViewModel::ResetActiveScriptViewModelInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 348 · function

```
void UNiagaraScratchPadViewModel::ResetActiveScriptViewModelInternal(bool bRefreshEditScriptViewModels)
```

AST · строки 348–362

```
350 Если (ActiveScriptViewModel.IsValid())
352   Вызывает ActiveScriptViewModel.Reset()
353   Вызывает ObjectSelection->ClearSelectedObjects()
355   Если (bRefreshEditScriptViewModels)
357     Вызывает RefreshEditScriptViewModels()
360   Вызывает OnActiveScriptChangedDelegate.Broadcast()
```

<a id="sym-390303"></a>

## UNiagaraScratchPadViewModel::CopyActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 364 · function

```
void UNiagaraScratchPadViewModel::CopyActiveScript()
```

AST · строки 364–372

```
366 Если (ActiveScriptViewModel.IsValid())
368   Объявляет — UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create();
369   Вызывает ClipboardContent->Scripts.Add(CastChecked<UNiagaraScript>(StaticDuplicateObject(ActiveScriptViewModel->GetOriginalScript(), ClipboardContent)))
370   Вызывает FNiagaraEditorModule::Get().GetClipboard().SetClipboardContent(ClipboardContent)
```

<a id="sym-390304"></a>

## GetScriptsFromClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 374 · function

```
void GetScriptsFromClipboard(TArray<const UNiagaraScript * > & OutScripts,const TArray<ENiagaraScriptUsage> & AvailableUsages)
```

AST · строки 374–409

```
376 Объявляет — const UNiagaraClipboardContent* ClipboardContent = FNiagaraEditorModule::Get().GetClipboard().GetClipboardContent();
377 Если (ClipboardContent != nullptr)
379   Вызывает OutScripts.Append(ClipboardContent->Scripts)
381 Иначе
383   Объявляет — FString ClipboardString;
384   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardString)
385   Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
386   Если (ClipboardString.IsEmpty() == false && ClipboardString.Len() < NAME_SIZE && AssetRegistry != nullptr)
388     Объявляет — TArray<FAssetData> Assets;
389     Объявляет — FAssetData AssetFoundByObjectPath = AssetRegistry->GetAssetByObjectPath(FSoftObjectPath(ClipboardString));
390     Если (AssetFoundByObjectPath.IsValid())
392       Вызывает Assets.Add(AssetFoundByObjectPath)
394     Иначе
396       Вызывает AssetRegistry->GetAssetsByPackageName(*ClipboardString, Assets)
399     Перебор — for (const FAssetData& Asset : Assets)
401       Объявляет — UNiagaraScript* Script = Cast<UNiagaraScript>(Asset.GetAsset());
402       Если (Script != nullptr && AvailableUsages.Contains(Script->GetUsage()))
404         Вызывает OutScripts.Add(Script)
```

<a id="sym-390305"></a>

## UNiagaraScratchPadViewModel::CanPasteScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 411 · function

```
bool UNiagaraScratchPadViewModel::CanPasteScript() const
```

AST · строки 411–416

```
413 Объявляет — TArray<const UNiagaraScript*> ClipboardScripts;
414 Вызывает GetScriptsFromClipboard(ClipboardScripts, AvailableUsages)
415 Возвращает ClipboardScripts.Num() > 0
```

<a id="sym-390306"></a>

## UNiagaraScratchPadViewModel::PasteScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 418 · function

```
void UNiagaraScratchPadViewModel::PasteScript()
```

AST · строки 418–432

```
420 Объявляет — TArray<const UNiagaraScript*> ClipboardScripts;
421 Вызывает GetScriptsFromClipboard(ClipboardScripts, AvailableUsages)
422 Если (ClipboardScripts.Num() > 0)
424   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteScratchPadScriptTransaction", "Paste the scripts from the system clipboard."));
425   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> PastedScriptViewModel;
426   Перебор — for(const UNiagaraScript* ClipboardScript : ClipboardScripts)
428     Записывает в PastedScriptViewModel значение CreateNewScriptAsDuplicate(ClipboardScript)
430   Вызывает SetActiveScriptViewModel(PastedScriptViewModel.ToSharedRef())
```

<a id="sym-390307"></a>

## UNiagaraScratchPadViewModel::DeleteActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 434 · function

```
void UNiagaraScratchPadViewModel::DeleteActiveScript()
```

AST · строки 434–464

```
436 Если (ActiveScriptViewModel.IsValid())
438   Объявляет — UNiagaraScript* ActiveScript = ActiveScriptViewModel->GetOriginalScript();
439   Объявляет — FScopedTransaction DeleteTransaction(LOCTEXT("DeleteScratchPadScriptTransaction", "Delete scratch pad script."));
440   Цикл — for (TObjectIterator<UNiagaraNodeFunctionCall> It; It; ++It)
442     Объявляет — UNiagaraNodeFunctionCall* FunctionCallNode = *It;
443     Если (FunctionCallNode->FunctionScript == ActiveScript)
445       Вызывает FunctionCallNode->Modify()
446       Записывает в FunctionCallNode->FunctionScript значение nullptr
451   Вызывает GetSystemViewModel()->GetDocumentViewModel()->CloseChildScript(ActiveScriptViewModel->GetGraphViewModel()->GetGraph())
453   Объявляет — UObject* ScriptOuter;
454   Объявляет — TArray<TObjectPtr<UNiagaraScript>>* TargetScripts;
455   Вызывает GetOuterAndTargetScripts(GetSystemViewModel(), ScriptOuter, TargetScripts)
457   Вызывает ScriptOuter->Modify()
458   Вызывает TargetScripts->Remove(ActiveScript)
460   Вызывает OnScriptDeletedDelegate.Broadcast()
461   Вызывает RefreshScriptViewModels()
462   Вызывает UpdateChangeId(GetSystemViewModel())
```

<a id="sym-390308"></a>

## GetUniqueScriptName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 466 · function

```
FName GetUniqueScriptName(UObject * Outer,const FString & CandidateName)
```

AST · строки 466–469

```
468 Возвращает FNiagaraEditorUtilities::GetUniqueObjectName<UNiagaraScript>(Outer, CandidateName)
```

<a id="sym-390309"></a>

## UNiagaraScratchPadViewModel::CreateNewScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 471 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::CreateNewScript(ENiagaraScriptUsage InScriptUsage,ENiagaraScriptUsage InTargetSupportedUsage,FNiagaraTypeDefinition InOutputType)
```

AST · строки 471–544

```
473 Объявляет — UObject* ScriptOuter;
474 Объявляет — TArray<TObjectPtr<UNiagaraScript>>* TargetScripts;
475 Вызывает GetOuterAndTargetScripts(GetSystemViewModel(), ScriptOuter, TargetScripts)
478 Если (ScriptOuter->HasAnyFlags(RF_Transactional) == false)
480   Вызывает ScriptOuter->SetFlags(RF_Transactional)
482 Вызывает ScriptOuter->Modify()
484 Объявляет — UNiagaraScript* NewScript = nullptr;
485 Выбор ветви — switch (InScriptUsage)
487   Ветка ENiagaraScriptUsage::DynamicInput
489     Объявляет — UNiagaraScript* DefaultDynamicInput = Cast<UNiagaraScript>(GetDefault<UNiagaraEditorSettings>()->DefaultDynamicInputScript.TryLoad());
490     Если (DefaultDynamicInput != nullptr && Cast<UNiagaraScriptSource>(DefaultDynamicInput->GetLatestSource()) != nullptr && Cast<UNiagaraScriptSource>(DefaultDynamicInput->GetLatestSource())->NodeGraph != nullptr)
494       Записывает в NewScript значение CastChecked<UNiagaraScript>(StaticDuplicateObject(DefaultDynamicInput, ScriptOuter, GetUniqueScriptName(ScriptOuter, TEXT("ScratchDynamicInput"))))
495       Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
496       Вызывает CastChecked<UNiagaraScriptSource>(NewScript->GetLatestSource())->NodeGraph->GetNodesOfClass(OutputNodes)
497       Если (OutputNodes.Num() == 1)
499         Если (InOutputType.IsValid())
501           Объявляет — UNiagaraNodeOutput* DynamicInputOutputNode = OutputNodes[0];
504           Вызывает DynamicInputOutputNode->BreakAllNodeLinks()
507           Вызывает DynamicInputOutputNode->Outputs.Empty()
508           Вызывает DynamicInputOutputNode->Outputs.Add(FNiagaraVariable(InOutputType, "Output"))
509           Объявляет — FPropertyChangedEvent OutputsChangedEvent(FindFieldChecked<FProperty>(UNiagaraNodeOutput::StaticClass(), GET_MEMBER_NAME_CHECKED(UNiagaraNodeOutput, Outputs)));
510           Вызывает DynamicInputOutputNode->PostEditChangeProperty(OutputsChangedEvent)
514     Выходит из ближайшего цикла или switch — break;
516   Ветка ENiagaraScriptUsage::Module
518     Объявляет — UNiagaraScript* DefaultModule = Cast<UNiagaraScript>(GetDefault<UNiagaraEditorSettings>()->DefaultModuleScript.TryLoad());
519     Если (DefaultModule != nullptr && Cast<UNiagaraScriptSource>(DefaultModule->GetLatestSource()) != nullptr && Cast<UNiagaraScriptSource>(DefaultModule->GetLatestSource())->NodeGraph != nullptr)
523       Записывает в NewScript значение CastChecked<UNiagaraScript>(StaticDuplicateObject(DefaultModule, ScriptOuter, GetUniqueScriptName(ScriptOuter, TEXT("ScratchModule"))))
525     Выходит из ближайшего цикла или switch — break;
529 Если (NewScript == nullptr)
531   Записывает в NewScript значение NewObject<UNiagaraScript>(ScriptOuter)
532   Записывает в NewScript->Usage значение InScriptUsage
533   Вызывает UNiagaraScriptFactoryNew::InitializeScript(NewScript)
536 Вызывает NewScript->ClearFlags(RF_Public | RF_Standalone)
537 Вызывает ScriptOuter->Modify()
538 Вызывает TargetScripts->Add(NewScript)
539 Обновляет NewScript->GetLatestScriptData()->ModuleUsageBitmask операцией |= с (1 << (int32)InTargetSupportedUsage)
540 Вызывает RefreshScriptViewModels()
541 Вызывает UpdateChangeId(GetSystemViewModel())
543 Возвращает GetViewModelForScript(NewScript)
```

<a id="sym-390310"></a>

## UNiagaraScratchPadViewModel::CreateNewScriptAsDuplicate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 546 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::CreateNewScriptAsDuplicate(const UNiagaraScript * ScriptToDuplicate)
```

AST · строки 546–560

```
548 Объявляет — UObject* ScriptOuter;
549 Объявляет — TArray<TObjectPtr<UNiagaraScript>>* TargetScripts;
550 Вызывает GetOuterAndTargetScripts(GetSystemViewModel(), ScriptOuter, TargetScripts)
552 Объявляет — UNiagaraScript* NewScript = CastChecked<UNiagaraScript>(StaticDuplicateObject(ScriptToDuplicate, ScriptOuter, GetUniqueScriptName(ScriptOuter, *ScriptToDuplicate->GetFName().ToString())));
553 Вызывает NewScript->ClearFlags(RF_Public | RF_Standalone)
554 Вызывает ScriptOuter->Modify()
555 Вызывает TargetScripts->Add(NewScript)
556 Вызывает RefreshScriptViewModels()
557 Вызывает UpdateChangeId(GetSystemViewModel())
559 Возвращает GetViewModelForScript(NewScript)
```

<a id="sym-390311"></a>

## UNiagaraScratchPadViewModel::CreateAssetFromActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 562 · function

```
void UNiagaraScratchPadViewModel::CreateAssetFromActiveScript()
```

AST · строки 562–591

```
564 Если (ActiveScriptViewModel.IsValid())
566   Если (ActiveScriptViewModel->HasUnappliedChanges())
568     Объявляет — EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNoCancel, EAppReturnType::Cancel, LOCTEXT("ScriptHasUnappliedChangesMessage", "The selected scratch pad script has unapplied changes.\nWould you like to apply the changes before saving?\n"), LOCTEXT("ScriptHasUnappliedchangesLabel", "Apply Changes?"));
571     Если (DialogResult == EAppReturnType::Cancel)
573       Завершает вызов без значения
575     Иначе
575       Если (DialogResult == EAppReturnType::Yes)
577         Вызывает ActiveScriptViewModel->ApplyChanges()
581   Объявляет — UNiagaraScript* ScriptToCopy = ActiveScriptViewModel->GetOriginalScript();
582   Объявляет — const FString StartingPath = FPackageName::GetLongPackagePath(ScriptToCopy->GetOutermost()->GetName());
583   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
584   Объявляет — UNiagaraScript* NewAssetScript = Cast<UNiagaraScript>(AssetToolsModule.Get().DuplicateAssetWithDialogAndTitle( ScriptToCopy->GetName(), StartingPath, ScriptToCopy, LOCTEXT("CreateScriptAssetTitle", "Create Script As")));
586   Если (NewAssetScript != nullptr)
588     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAssetScript)
```

<a id="sym-390312"></a>

## UNiagaraScratchPadViewModel::OpenEditorForActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 593 · function

```
void UNiagaraScratchPadViewModel::OpenEditorForActive()
```

AST · строки 593–603

```
595 Если (ActiveScriptViewModel.IsValid())
597   Объявляет — UEdGraph* Graph = ActiveScriptViewModel->GetGraphViewModel()->GetGraph();
598   Если (Graph)
600     Вызывает GetSystemViewModel()->GetDocumentViewModel()->OpenChildScript(Graph)
```

<a id="sym-390313"></a>

## UNiagaraScratchPadViewModel::CanSelectNextUsageForActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 605 · function

```
bool UNiagaraScratchPadViewModel::CanSelectNextUsageForActiveScript()
```

AST · строки 605–614

```
607 Если (ActiveScriptViewModel.IsValid())
609   Объявляет — TArray<UNiagaraNodeFunctionCall*> ReferencingFunctionCallNodes;
610   Вызывает FNiagaraEditorUtilities::GetReferencingFunctionCallNodes(ActiveScriptViewModel->GetOriginalScript(), ReferencingFunctionCallNodes)
611   Возвращает ReferencingFunctionCallNodes.Num() > 0
613 Возвращает false
```

<a id="sym-390314"></a>

## UNiagaraScratchPadViewModel::SelectNextUsageForActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 616 · function

```
void UNiagaraScratchPadViewModel::SelectNextUsageForActiveScript()
```

AST · строки 616–671

```
618 Если (ActiveScriptViewModel.IsValid())
620   Объявляет — UNiagaraScript* OriginalScript = ActiveScriptViewModel->GetOriginalScript();
621   Объявляет — TArray<UNiagaraStackEntry*> ReferencingSelectableEntries;
622   Если (OriginalScript->GetUsage() == ENiagaraScriptUsage::Module)
624     Цикл — for (TObjectIterator<UNiagaraStackModuleItem> It; It; ++It)
626       Объявляет — UNiagaraStackModuleItem* ModuleItem = *It;
627       Если (ModuleItem->GetModuleNode().FunctionScript == OriginalScript)
629         Вызывает ReferencingSelectableEntries.Add(ModuleItem)
633   Иначе
633     Если (OriginalScript->GetUsage() == ENiagaraScriptUsage::DynamicInput)
635       Цикл — for (TObjectIterator<UNiagaraStackFunctionInput> It; It; ++It)
637         Объявляет — UNiagaraStackFunctionInput* FunctionInput = *It;
638         Если (FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic && FunctionInput->GetDynamicInputNode()->FunctionScript == OriginalScript)
641           Объявляет — UNiagaraStackModuleItem* OwningModuleItem = FunctionInput->GetTypedOuter<UNiagaraStackModuleItem>();
642           Если (OwningModuleItem != nullptr)
644             Вызывает ReferencingSelectableEntries.Add(OwningModuleItem)
650   Если (ReferencingSelectableEntries.Num() > 0)
652     Объявляет — int32 CurrentIndex = INDEX_NONE;
653     Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
654     Вызывает GetSystemViewModel()->GetSelectionViewModel()->GetSelectedEntries(SelectedEntries)
655     Если (SelectedEntries.Num() == 1)
657       Записывает в CurrentIndex значение ReferencingSelectableEntries.IndexOfByKey(SelectedEntries[0])
660     Операция — CurrentIndex++
661     Если (CurrentIndex >= ReferencingSelectableEntries.Num())
663       Записывает в CurrentIndex значение 0
666     Объявляет — TArray<UNiagaraStackEntry*> NewSelectedEntries;
667     Вызывает NewSelectedEntries.Add(ReferencingSelectableEntries[CurrentIndex])
668     Вызывает GetSystemViewModel()->GetSelectionViewModel()->UpdateSelectedEntries(NewSelectedEntries, SelectedEntries, true)
```

<a id="sym-390315"></a>

## UNiagaraScratchPadViewModel::HasUnappliedChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 673 · function

```
bool UNiagaraScratchPadViewModel::HasUnappliedChanges() const
```

AST · строки 673–685

```
675 Если (bHasUnappliedChangesCache.IsSet() == false)
677   Объявляет — bool bHasUnappliedChanges = false;
678   Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel : ScriptViewModels)
680     Обновляет bHasUnappliedChanges операцией |= с ScriptViewModel->HasUnappliedChanges()
682   Записывает в bHasUnappliedChangesCache значение bHasUnappliedChanges
684 Возвращает bHasUnappliedChangesCache.GetValue()
```

<a id="sym-390316"></a>

## UNiagaraScratchPadViewModel::OnScriptViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 687 · function

```
UNiagaraScratchPadViewModel::FOnScriptViewModelsChanged & UNiagaraScratchPadViewModel::OnScriptViewModelsChanged()
```

Границы Ctags · строки 687–690

```
689 Возвращает OnScriptViewModelsChangedDelegate
```

<a id="sym-390317"></a>

## UNiagaraScratchPadViewModel::OnEditScriptViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 692 · function

```
UNiagaraScratchPadViewModel::FOnScriptViewModelsChanged & UNiagaraScratchPadViewModel::OnEditScriptViewModelsChanged()
```

Границы Ctags · строки 692–695

```
694 Возвращает OnEditScriptViewModelsChangedDelegate
```

<a id="sym-390318"></a>

## UNiagaraScratchPadViewModel::OnActiveScriptChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 697 · function

```
UNiagaraScratchPadViewModel::FOnActiveScriptChanged & UNiagaraScratchPadViewModel::OnActiveScriptChanged()
```

Границы Ctags · строки 697–700

```
699 Возвращает OnActiveScriptChangedDelegate
```

<a id="sym-390319"></a>

## UNiagaraScratchPadViewModel::OnScriptRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 702 · function

```
UNiagaraScratchPadViewModel::FOnScriptRenamed & UNiagaraScratchPadViewModel::OnScriptRenamed()
```

Границы Ctags · строки 702–705

```
704 Возвращает OnScriptRenamedDelegate
```

<a id="sym-390320"></a>

## UNiagaraScratchPadViewModel::OnScriptDeleted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 707 · function

```
UNiagaraScratchPadViewModel::FOnScriptDeleted & UNiagaraScratchPadViewModel::OnScriptDeleted()
```

Границы Ctags · строки 707–710

```
709 Возвращает OnScriptDeletedDelegate
```

<a id="sym-390321"></a>

## UNiagaraScratchPadViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 712 · function

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraScratchPadViewModel::GetSystemViewModel()
```

AST · строки 712–717

```
714 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
715 Вызывает checkf(SystemViewModel.IsValid(), TEXT("SystemViewModel destroyed before scratch pad view model."))
716 Возвращает SystemViewModel.ToSharedRef()
```

<a id="sym-390322"></a>

## UNiagaraScratchPadViewModel::CreateAndSetupScriptviewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 719 · function

```
TSharedRef<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::CreateAndSetupScriptviewModel(UNiagaraScript * ScratchPadScript,UNiagaraScript * ScratchPadEditScript)
```

AST · строки 719–732

```
721 Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel = MakeShared<FNiagaraScratchPadScriptViewModel>(GetSystemViewModel()->GetIsForDataProcessingOnly());
722 Вызывает ScriptViewModel->Initialize(ScratchPadScript, ScratchPadEditScript, SystemViewModelWeak)
723 Вызывает ScriptViewModel->GetGraphViewModel()->GetNodeSelection()->OnSelectedObjectsChanged().AddUObject(this, &UNiagaraScratchPadViewModel::ScriptGraphNodeSelectionChanged, TWeakPtr<FNiagaraScratchPadScriptViewModel>(ScriptViewModel))
724 Вызывает ScriptViewModel->OnRenamed().AddUObject(this, &UNiagaraScratchPadViewModel::ScriptViewModelScriptRenamed, TWeakPtr<FNiagaraScratchPadScriptViewModel>(ScriptViewModel))
725 Вызывает ScriptViewModel->OnGraphSelectionChanged().AddUObject(this, &UNiagaraScratchPadViewModel::ScriptViewModelGraphSelectionChanged, TWeakPtr<FNiagaraScratchPadScriptViewModel>(ScriptViewModel))
726 Вызывает ScriptViewModel->OnPinnedChanged().AddUObject(this, &UNiagaraScratchPadViewModel::ScriptViewModelPinnedChanged, TWeakPtr<FNiagaraScratchPadScriptViewModel>(ScriptViewModel))
727 Вызывает ScriptViewModel->OnHasUnappliedChangesChanged().AddUObject(this, &UNiagaraScratchPadViewModel::ScriptViewModelHasUnappliedChangesChanged)
728 Вызывает ScriptViewModel->OnChangesApplied().AddUObject(this, &UNiagaraScratchPadViewModel::ScriptViewModelChangesApplied)
729 Вызывает ScriptViewModel->OnRequestDiscardChanges().BindUObject(this, &UNiagaraScratchPadViewModel::ScriptViewModelRequestDiscardChanges, TWeakPtr<FNiagaraScratchPadScriptViewModel>(ScriptViewModel))
730 Вызывает ScriptViewModel->GetVariableSelection()->OnSelectedObjectsChanged().AddUObject(this, &UNiagaraScratchPadViewModel::ScriptViewModelVariableSelectionChanged, TWeakPtr<FNiagaraScratchPadScriptViewModel>(ScriptViewModel))
731 Возвращает ScriptViewModel
```

<a id="sym-390323"></a>

## UNiagaraScratchPadViewModel::TearDownScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 734 · function

```
void UNiagaraScratchPadViewModel::TearDownScriptViewModel(TSharedRef<FNiagaraScratchPadScriptViewModel> InScriptViewModel)
```

AST · строки 734–745

```
736 Вызывает InScriptViewModel->GetGraphViewModel()->GetNodeSelection()->OnSelectedObjectsChanged().RemoveAll(this)
737 Вызывает InScriptViewModel->OnRenamed().RemoveAll(this)
738 Вызывает InScriptViewModel->OnGraphSelectionChanged().RemoveAll(this)
739 Вызывает InScriptViewModel->OnPinnedChanged().RemoveAll(this)
740 Вызывает InScriptViewModel->OnHasUnappliedChangesChanged().RemoveAll(this)
741 Вызывает InScriptViewModel->OnChangesApplied().RemoveAll(this)
742 Вызывает InScriptViewModel->OnRequestDiscardChanges().Unbind()
743 Вызывает InScriptViewModel->GetVariableSelection()->OnSelectedObjectsChanged().RemoveAll(this)
744 Вызывает InScriptViewModel->Finalize()
```

<a id="sym-390324"></a>

## UNiagaraScratchPadViewModel::RefreshEditScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 747 · function

```
void UNiagaraScratchPadViewModel::RefreshEditScriptViewModels()
```

AST · строки 747–756

```
749 Вызывает EditScriptViewModels.Empty()
750 Вызывает EditScriptViewModels.Append(PinnedScriptViewModels)
751 Если (ActiveScriptViewModel.IsValid())
753   Вызывает EditScriptViewModels.AddUnique(ActiveScriptViewModel.ToSharedRef())
755 Вызывает OnEditScriptViewModelsChangedDelegate.Broadcast()
```

<a id="sym-390325"></a>

## UNiagaraScratchPadViewModel::ScriptGraphNodeSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 758 · function

```
void UNiagaraScratchPadViewModel::ScriptGraphNodeSelectionChanged(TWeakPtr<FNiagaraScratchPadScriptViewModel> InScriptViewModelWeak)
```

AST · строки 758–778

```
760 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> InScriptViewModel = InScriptViewModelWeak.Pin();
761 Если (InScriptViewModel.IsValid())
763   Объявляет — TSet<UObject*> SelectedNodes = InScriptViewModel->GetGraphViewModel()->GetNodeSelection()->GetSelectedObjectsResolved();
764   Если (SelectedNodes.Num() > 0)
766     Вызывает ObjectSelection->SetSelectedObjects(SelectedNodes)
768   Иначе
768     Если (ActiveScriptViewModel.IsValid())
770       Объявляет — const FVersionedNiagaraScript& EditScript = ActiveScriptViewModel->GetEditScript();
771       Вызывает ObjectSelection->SetSelectedObject(EditScript.Script, &EditScript.Version)
773     Иначе
775       Вызывает ObjectSelection->ClearSelectedObjects()
```

<a id="sym-390326"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelScriptRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 780 · function

```
void UNiagaraScratchPadViewModel::ScriptViewModelScriptRenamed(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

AST · строки 780–784

```
782 Вызывает UpdateChangeId(GetSystemViewModel())
783 Вызывает OnScriptRenamed().Broadcast()
```

<a id="sym-390327"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelGraphSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 786 · function

```
void UNiagaraScratchPadViewModel::ScriptViewModelGraphSelectionChanged(const UObject * Obj,TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

AST · строки 786–793

```
788 Объявляет — const UNiagaraScriptVariable* Var = Cast<UNiagaraScriptVariable>(Obj);
789 Если (Var)
791   Вызывает GetSystemViewModel()->GetParameterPanelViewModel()->SelectParameterItemByName(Var->Variable.GetName(), false)
```

<a id="sym-390328"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelPinnedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 795 · function

```
void UNiagaraScratchPadViewModel::ScriptViewModelPinnedChanged(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

AST · строки 795–837

```
797 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModel = ScriptViewModelWeak.Pin();
798 Объявляет — bool bPinnedCollectionChanged = false;
799 Если (ScriptViewModel.IsValid())
801   Если (ScriptViewModel->GetIsPinned())
803     Вызывает PinnedScriptViewModels.AddUnique(ScriptViewModel.ToSharedRef())
804     Если (ActiveScriptViewModel != ScriptViewModel)
806       Вызывает SetActiveScriptViewModel(ScriptViewModel.ToSharedRef())
808     Иначе
810       Вызывает RefreshEditScriptViewModels()
813   Иначе
815     Вызывает PinnedScriptViewModels.Remove(ScriptViewModel.ToSharedRef())
816     Если (PinnedScriptViewModels.Num() == 0)
818       Если (ActiveScriptViewModel.IsValid() == false)
821         Вызывает SetActiveScriptViewModel(ScriptViewModel.ToSharedRef())
824     Иначе
826       Если (ActiveScriptViewModel == ScriptViewModel)
828         Вызывает SetActiveScriptViewModel(PinnedScriptViewModels.Last())
830       Иначе
832         Вызывает RefreshEditScriptViewModels()
```

<a id="sym-390329"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelHasUnappliedChangesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 839 · function

```
void UNiagaraScratchPadViewModel::ScriptViewModelHasUnappliedChangesChanged()
```

Передаёт управление bHasUnappliedChangesCache.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает bHasUnappliedChangesCache.Reset()
```

<a id="sym-390330"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelChangesApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 844 · function

```
void UNiagaraScratchPadViewModel::ScriptViewModelChangesApplied(TSharedRef<FNiagaraScratchPadScriptViewModel> ViewModel)
```

AST · строки 844–848

```
846 Вызывает UpdateChangeId(GetSystemViewModel())
847 Вызывает FNiagaraEditorModule::Get().ScriptApplied(ViewModel->GetOriginalScript(), FGuid())
```

<a id="sym-390331"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelRequestDiscardChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 850 · function

```
void UNiagaraScratchPadViewModel::ScriptViewModelRequestDiscardChanges(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

AST · строки 850–879

```
852 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModel = ScriptViewModelWeak.Pin();
853 Если (ScriptViewModel.IsValid() && ScriptViewModel->HasUnappliedChanges())
855   Объявляет — EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::No, LOCTEXT("DiscardChangesMessage", "Are you sure you want to discard changes?\nThis operation can not be undone."), LOCTEXT("DiscardChangesTitle", "Discard Changes?"));
858   Если (DialogResult == EAppReturnType::No)
860     Завершает вызов без значения
863   Объявляет — int32 ViewModelIndex = ScriptViewModels.IndexOfByKey(ScriptViewModel.ToSharedRef());
864   Если (ensureMsgf(ViewModelIndex != INDEX_NONE, TEXT("Active script view model wasn't in script view model collection!")))
866     Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel> NewScriptViewModel = CreateAndSetupScriptviewModel(ScriptViewModel->GetOriginalScript(), nullptr);
867     Записывает в ScriptViewModels[ViewModelIndex] значение NewScriptViewModel
869     Объявляет — int32 PinnedViewModelIndex = PinnedScriptViewModels.IndexOfByKey(ScriptViewModel.ToSharedRef());
870     Если (PinnedViewModelIndex != INDEX_NONE)
872       Записывает в PinnedScriptViewModels[PinnedViewModelIndex] значение NewScriptViewModel
875     Вызывает OnScriptViewModelsChangedDelegate.Broadcast()
876     Вызывает SetActiveScriptViewModel(NewScriptViewModel)
```

<a id="sym-390332"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelVariableSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScratchPadViewModel.cpp, строка 881 · function

```
void UNiagaraScratchPadViewModel::ScriptViewModelVariableSelectionChanged(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

AST · строки 881–888

```
883 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModel = ScriptViewModelWeak.Pin();
884 Если (ScriptViewModel.IsValid())
886   Вызывает ObjectSelection->SetSelectedObjects(ScriptViewModel->GetVariableSelection()->GetSelectedObjectsResolved())
```

<a id="sym-390333"></a>

## FNiagaraScriptGraphViewModel::FNiagaraScriptGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 30 · function

```
FNiagaraScriptGraphViewModel::FNiagaraScriptGraphViewModel(TAttribute<FText> InDisplayName,bool bInIsForDataProcessingOnly)
```

AST · строки 30–46

```
31 Инициализирует — : DisplayName(InDisplayName) , Commands(MakeShareable(new FUICommandList())) , NodeSelection(MakeShareable(new FNiagaraObjectSelection())) , PreviewMovieViewModel(MakeShared<FNiagaraPreviewMovieViewModel>()) , bIsForDataProcessingOnly(bInIsForDataProcessingOnly)
37 Если (bIsForDataProcessingOnly == false)
39   Вызывает SetupCommands()
40   Вызывает GEditor->RegisterForUndo(this)
43 Записывает в ErrorColor значение FAppStyle::GetColor("ErrorReporting.BackgroundColor")
45 Вызывает PreviewMovieViewModel->Initialize()
```

<a id="sym-390334"></a>

## FNiagaraScriptGraphViewModel::~FNiagaraScriptGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 48 · function

```
FNiagaraScriptGraphViewModel::~FNiagaraScriptGraphViewModel()
```

AST · строки 48–54

```
50 Если (bIsForDataProcessingOnly == false && GEditor != nullptr)
52   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-390335"></a>

## FNiagaraScriptGraphViewModel::SetScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 56 · function

```
void FNiagaraScriptGraphViewModel::SetScriptSource(UNiagaraScriptSource * InScriptSrc)
```

AST · строки 56–61

```
58 Вызывает NodeSelection->ClearSelectedObjects()
59 Записывает в ScriptSource значение InScriptSrc
60 Вызывает OnGraphChangedDelegate.Broadcast()
```

<a id="sym-390336"></a>

## FNiagaraScriptGraphViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 63 · function

```
FText FNiagaraScriptGraphViewModel::GetDisplayName() const
```

Возвращает результат DisplayName.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает DisplayName.Get()
```

<a id="sym-390337"></a>

## FNiagaraScriptGraphViewModel::SetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 68 · function

```
void FNiagaraScriptGraphViewModel::SetDisplayName(FText NewName)
```

Передаёт управление DisplayName.Set с аргументами NewName. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает DisplayName.Set(NewName)
```

<a id="sym-390338"></a>

## FNiagaraScriptGraphViewModel::GetScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 73 · function

```
UNiagaraScriptSource * FNiagaraScriptGraphViewModel::GetScriptSource()
```

Возвращает результат ScriptSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ScriptSource.Get()
```

<a id="sym-390339"></a>

## FNiagaraScriptGraphViewModel::GetGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 78 · function

```
UNiagaraGraph * FNiagaraScriptGraphViewModel::GetGraph() const
```

AST · строки 78–85

```
80 Если (ScriptSource.IsValid() && ScriptSource != nullptr)
82   Возвращает ScriptSource->NodeGraph
84 Возвращает nullptr
```

<a id="sym-390340"></a>

## FNiagaraScriptGraphViewModel::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 87 · function

```
TSharedRef<FUICommandList> FNiagaraScriptGraphViewModel::GetCommands()
```

AST · строки 87–90

```
89 Возвращает Commands
```

<a id="sym-390341"></a>

## FNiagaraScriptGraphViewModel::GetNodeSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 92 · function

```
TSharedRef<FNiagaraObjectSelection> FNiagaraScriptGraphViewModel::GetNodeSelection()
```

AST · строки 92–95

```
94 Возвращает NodeSelection
```

<a id="sym-390342"></a>

## FNiagaraScriptGraphViewModel::OnNodesPasted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 97 · function

```
FNiagaraScriptGraphViewModel::FOnNodesPasted & FNiagaraScriptGraphViewModel::OnNodesPasted()
```

Границы Ctags · строки 97–100

```
99 Возвращает OnNodesPastedDelegate
```

<a id="sym-390343"></a>

## FNiagaraScriptGraphViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 102 · function

```
FNiagaraScriptGraphViewModel::FOnGraphChanged & FNiagaraScriptGraphViewModel::OnGraphChanged()
```

Границы Ctags · строки 102–105

```
104 Возвращает OnGraphChangedDelegate
```

<a id="sym-390344"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorTextVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 107 · function

```
EVisibility FNiagaraScriptGraphViewModel::GetGraphErrorTextVisible() const
```

AST · строки 107–110

```
109 Возвращает ErrorMsg.Len() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-390345"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 112 · function

```
FText FNiagaraScriptGraphViewModel::GetGraphErrorText() const
```

Возвращает результат LOCTEXT с аргументами "GraphErrorText", "ERROR". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает LOCTEXT("GraphErrorText", "ERROR")
```

<a id="sym-390346"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 117 · function

```
FSlateColor FNiagaraScriptGraphViewModel::GetGraphErrorColor() const
```

AST · строки 117–120

```
119 Возвращает ErrorColor
```

<a id="sym-390347"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorMsgToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 122 · function

```
FText FNiagaraScriptGraphViewModel::GetGraphErrorMsgToolTip() const
```

Возвращает результат FText::FromString с аргументами ErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FText::FromString(ErrorMsg)
```

<a id="sym-390348"></a>

## FNiagaraScriptGraphViewModel::SetErrorTextToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 127 · function

```
void FNiagaraScriptGraphViewModel::SetErrorTextToolTip(FString ErrorMsgToolTip)
```

Выполняет присваивание ErrorMsg из ErrorMsgToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в ErrorMsg значение ErrorMsgToolTip
```

<a id="sym-390349"></a>

## FNiagaraScriptGraphViewModel::GetPreviewMovieViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 132 · function

```
TSharedPtr<FNiagaraPreviewMovieViewModel> FNiagaraScriptGraphViewModel::GetPreviewMovieViewModel()
```

AST · строки 132–135

```
134 Возвращает PreviewMovieViewModel
```

<a id="sym-390350"></a>

## FNiagaraScriptGraphViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 137 · function

```
void FNiagaraScriptGraphViewModel::PostUndo(bool bSuccess)
```

AST · строки 137–146

```
141 Объявляет — UNiagaraGraph* Graph = GetGraph();
142 Если (Graph != nullptr)
144   Вызывает Graph->NotifyGraphChanged()
```

<a id="sym-390351"></a>

## FNiagaraScriptGraphViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 148 · function

```
void FNiagaraScriptGraphViewModel::SetupCommands()
```

AST · строки 148–178

```
150 Вызывает Commands->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::SelectAllNodes))
154 Вызывает Commands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::DeleteSelectedNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::CanDeleteNodes))
159 Вызывает Commands->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::CopySelectedNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::CanCopyNodes))
164 Вызывает Commands->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::CutSelectedNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::CanCutNodes))
169 Вызывает Commands->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::PasteNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::CanPasteNodes))
174 Вызывает Commands->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::DuplicateNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraScriptGraphViewModel::CanDuplicateNodes))
```

<a id="sym-390352"></a>

## FNiagaraScriptGraphViewModel::SelectAllNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 180 · function

```
void FNiagaraScriptGraphViewModel::SelectAllNodes()
```

AST · строки 180–191

```
182 Объявляет — UNiagaraGraph* Graph = GetGraph();
183 Если (Graph != nullptr)
185   Объявляет — TArray<UObject*> AllNodes;
186   Вызывает Graph->GetNodesOfClass<UObject>(AllNodes)
187   Объявляет — TSet<UObject*> AllNodeSet;
188   Вызывает AllNodeSet.Append(AllNodes)
189   Вызывает NodeSelection->SetSelectedObjects(AllNodeSet)
```

<a id="sym-390353"></a>

## FNiagaraScriptGraphViewModel::DeleteSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 193 · function

```
void FNiagaraScriptGraphViewModel::DeleteSelectedNodes()
```

AST · строки 193–214

```
195 Объявляет — UNiagaraGraph* Graph = GetGraph();
196 Если (Graph != nullptr)
198   Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Delete->GetDescription());
199   Вызывает Graph->Modify()
201   Объявляет — TSet<UObject*> NodesToDelete = NodeSelection->GetSelectedObjectsResolved();
202   Вызывает NodeSelection->ClearSelectedObjects()
204   Перебор — for (UObject* NodeToDelete : NodesToDelete)
206     Объявляет — UEdGraphNode* GraphNodeToDelete = Cast<UEdGraphNode>(NodeToDelete);
207     Если (GraphNodeToDelete != nullptr && GraphNodeToDelete->CanUserDeleteNode())
209       Вызывает GraphNodeToDelete->Modify()
210       Вызывает GraphNodeToDelete->DestroyNode()
```

<a id="sym-390354"></a>

## FNiagaraScriptGraphViewModel::CanDeleteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 216 · function

```
bool FNiagaraScriptGraphViewModel::CanDeleteNodes() const
```

AST · строки 216–231

```
218 Объявляет — UNiagaraGraph* Graph = GetGraph();
219 Если (Graph != nullptr)
221   Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
223     Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
224     Если (SelectedGraphNode != nullptr && SelectedGraphNode->CanUserDeleteNode())
226       Возвращает true
230 Возвращает false
```

<a id="sym-390355"></a>

## FNiagaraScriptGraphViewModel::CutSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 233 · function

```
void FNiagaraScriptGraphViewModel::CutSelectedNodes()
```

AST · строки 233–259

```
236 Объявляет — TSet<UObject*> CanBeDuplicatedAndDeleted;
237 Объявляет — TSet<UObject*> CanNotBeDuplicatedAndDeleted;
238 Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
240   Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
241   Если (SelectedGraphNode != nullptr)
243     Если (SelectedGraphNode->CanDuplicateNode() && SelectedGraphNode->CanUserDeleteNode())
245       Вызывает CanBeDuplicatedAndDeleted.Add(SelectedNode)
247     Иначе
249       Вызывает CanNotBeDuplicatedAndDeleted.Add(SelectedNode)
255 Вызывает NodeSelection->SetSelectedObjects(CanBeDuplicatedAndDeleted)
256 Вызывает CopySelectedNodes()
257 Вызывает DeleteSelectedNodes()
258 Вызывает NodeSelection->SetSelectedObjects(CanNotBeDuplicatedAndDeleted)
```

<a id="sym-390356"></a>

## FNiagaraScriptGraphViewModel::CanCutNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 261 · function

```
bool FNiagaraScriptGraphViewModel::CanCutNodes() const
```

AST · строки 261–264

```
263 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-390357"></a>

## FNiagaraScriptGraphViewModel::CopySelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 266 · function

```
void FNiagaraScriptGraphViewModel::CopySelectedNodes()
```

AST · строки 266–321

```
268 Объявляет — UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create();
271 Объявляет — TSet<UObject*> CachedNodes;
272 Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
274   Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
275   Если (SelectedGraphNode != nullptr)
277     Если (SelectedGraphNode->CanDuplicateNode())
279       Вызывает SelectedGraphNode->PrepareForCopying()
280       Вызывает CachedNodes.Add(SelectedGraphNode)
285 Объявляет — FString ExportedNodesText;
286 Вызывает FEdGraphUtilities::ExportNodesToText(CachedNodes, ExportedNodesText)
288 Записывает в ClipboardContent->ExportedNodes значение FBase64::Encode(ExportedNodesText)
291 Объявляет — TSet<FNiagaraVariable> Variables;
292 Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& ParameterReferenceMap = GetGraph()->GetParameterReferenceMap();
293 Перебор — for(auto& VariableData : ParameterReferenceMap)
295   Перебор — for(auto& ParameterReference : VariableData.Value.ParameterReferences)
297     Если (CachedNodes.Find(ParameterReference.Value.Get()))
299       Вызывает Variables.Add(VariableData.Key)
300       Выходит из ближайшего цикла или switch — break;
305 Перебор — for(FNiagaraVariable& Var : Variables)
307   Объявляет — UNiagaraScriptVariable* ScriptVariable = GetGraph()->GetScriptVariable(Var);
309   Если (ScriptVariable)
311     Объявляет — UNiagaraScriptVariable* CopiedVariable = Cast<UNiagaraScriptVariable>(StaticDuplicateObject(ScriptVariable, ClipboardContent));
312     Вызывает ClipboardContent->ScriptVariables.AddUnique({*CopiedVariable})
314   Иначе
316     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Variable %ls was encountered as parameter during a copy nodes operation, but the corresponding script variable could not be found.", *(Var.GetName().ToString()))
320 Вызывает FNiagaraEditorModule::Get().GetClipboard().SetClipboardContent(ClipboardContent)
```

<a id="sym-390358"></a>

## FNiagaraScriptGraphViewModel::CanCopyNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 323 · function

```
bool FNiagaraScriptGraphViewModel::CanCopyNodes() const
```

AST · строки 323–338

```
325 Объявляет — UNiagaraGraph* Graph = GetGraph();
326 Если (Graph != nullptr)
328   Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
330     Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
331     Если (SelectedGraphNode != nullptr && SelectedGraphNode->CanDuplicateNode())
333       Возвращает true
337 Возвращает false
```

<a id="sym-390359"></a>

## FNiagaraScriptGraphViewModel::PasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 341 · function

```
void FNiagaraScriptGraphViewModel::PasteNodes()
```

AST · строки 341–466

```
343 Объявляет — UEdGraph* Graph = GetGraph();
344 Если (Graph == nullptr)
346   Завершает вызов без значения
349 Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
349 Операция — ;
350 Вызывает Graph->Modify()
352 Вызывает NodeSelection->ClearSelectedObjects()
354 Объявляет — const UNiagaraClipboardContent* ClipboardContent = FNiagaraEditorModule::Get().GetClipboard().GetClipboardContent();
356 Если (ClipboardContent == nullptr)
358   Завершает вызов без значения
361 Объявляет — TSet<UEdGraphNode*> PastedNodes;
362 Объявляет — FString ExportedNodesText;
363 Вызывает FBase64::Decode(ClipboardContent->ExportedNodes, ExportedNodesText)
364 Вызывает FEdGraphUtilities::ImportNodesFromText(Graph, ExportedNodesText, PastedNodes)
366 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
368   Вызывает PastedNode->CreateNewGuid()
369   Объявляет — UNiagaraNode* Node = Cast<UNiagaraNode>(PastedNode);
370   Если (Node)
371     Вызывает Node->MarkNodeRequiresSynchronization(__FUNCTION__, false)
374 Вызывает Graph->NotifyGraphChanged()
375 Объявляет — UNiagaraGraph* NiagaraGraph = CastChecked<UNiagaraGraph>(Graph);
378 Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& ParameterReferenceMap = NiagaraGraph->GetParameterReferenceMap();
381 Объявляет — TArray<FNiagaraVariable> VarsToAdd;
382 Перебор — for (auto& ParameterToReferences : ParameterReferenceMap)
384   Объявляет — UNiagaraScriptVariable* Variable = NiagaraGraph->GetScriptVariable(ParameterToReferences.Key.GetName());
385   Если (Variable == nullptr)
387     Вызывает VarsToAdd.Add(ParameterToReferences.Key)
391 Объявляет — TArray<FNiagaraVariable> StaticSwitchInputs = NiagaraGraph->FindStaticSwitchInputs();
393 Перебор — for(const FNiagaraClipboardScriptVariable& ClipboardScriptVariable : ClipboardContent->ScriptVariables)
395   Объявляет — const UNiagaraScriptVariable* ScriptVariable = ClipboardScriptVariable.ScriptVariable;
400   Если (ScriptVariable == nullptr)
402     Переходит к следующей итерации — continue;
406   Если (UNiagaraScriptVariable* ExistingScriptVariable = NiagaraGraph->GetScriptVariable(ScriptVariable->Variable))
410     Если (ExistingScriptVariable->GetChangeId() == ClipboardScriptVariable.OriginalChangeId)
412       Переходит к следующей итерации — continue;
416     Объявляет — FNotificationInfo Info(FText::GetEmpty());
417     Записывает в Info.ExpireDuration значение 5.0f
418     Записывает в Info.bFireAndForget значение true
421     Объявляет — TSharedRef<SWidget> NotificationWidget = SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SNiagaraParameterNameTextBlock) .ParameterText(FText::FromName(ExistingScriptVariable->Variable.GetName())) .IsReadOnly(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3.f) [ SNew(STextBlock) .Text(LOCTEXT("SkippedPastingMetaDataForDuplicateVariable", "Skipped pasting meta data for parameter.\nParameter already existed.")) ];
436     Объявляет — TSharedRef<FNiagaraParameterNotificationWidgetProvider> WidgetProvider = MakeShared<FNiagaraParameterNotificationWidgetProvider>(NotificationWidget);
437     Записывает в Info.ContentWidget значение WidgetProvider
439     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
441   Иначе
444     Объявляет — UNiagaraScriptVariable* NewScriptVariable = NiagaraGraph->AddParameter(ScriptVariable->Variable, StaticSwitchInputs.Contains(ScriptVariable->Variable));
445     Вызывает NewScriptVariable->InitFrom(ScriptVariable)
447     Вызывает NewScriptVariable->SetChangeId(ClipboardScriptVariable.OriginalChangeId)
454 Вызывает FNiagaraEditorUtilities::FixUpPastedNodes(Graph, PastedNodes)
456 Вызывает OnNodesPastedDelegate.Broadcast(PastedNodes)
458 Объявляет — TSet<UObject*> PastedObjects;
459 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
461   Вызывает PastedObjects.Add(PastedNode)
464 Вызывает NodeSelection->SetSelectedObjects(PastedObjects)
465 Вызывает NiagaraGraph->NotifyGraphNeedsRecompile()
```

<a id="sym-390360"></a>

## FNiagaraScriptGraphViewModel::CanPasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 468 · function

```
bool FNiagaraScriptGraphViewModel::CanPasteNodes() const
```

AST · строки 468–483

```
470 Объявляет — UNiagaraGraph* Graph = GetGraph();
471 Если (Graph == nullptr)
473   Возвращает false
476 Объявляет — const UNiagaraClipboardContent* ClipboardContent = FNiagaraEditorModule::Get().GetClipboard().GetClipboardContent();
477 Объявляет — FString ExportedNodesText;
478 Если (ClipboardContent)
480   Вызывает FBase64::Decode(ClipboardContent->ExportedNodes, ExportedNodesText)
482 Возвращает ClipboardContent ? FEdGraphUtilities::CanImportNodesFromText(Graph, ExportedNodesText) : false
```

<a id="sym-390361"></a>

## FNiagaraScriptGraphViewModel::DuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 485 · function

```
void FNiagaraScriptGraphViewModel::DuplicateNodes()
```

AST · строки 485–489

```
487 Вызывает CopySelectedNodes()
488 Вызывает PasteNodes()
```

<a id="sym-390362"></a>

## FNiagaraScriptGraphViewModel::CanDuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.cpp, строка 491 · function

```
bool FNiagaraScriptGraphViewModel::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает CanCopyNodes()
```

<a id="sym-390363"></a>

## FNiagaraScriptGraphViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 20 · prototype

```
FNiagaraScriptGraphViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodesPasted,const TSet<UEdGraphNode * > &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodesPasted,const TSet<UEdGraphNode * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-390364"></a>

## FNiagaraScriptGraphViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 22 · prototype

```
FNiagaraScriptGraphViewModel::DECLARE_MULTICAST_DELEGATE(FOnGraphChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-390365"></a>

## FNiagaraScriptGraphViewModel::FNiagaraScriptGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 26 · prototype

```
FNiagaraScriptGraphViewModel::FNiagaraScriptGraphViewModel(TAttribute<FText> InDisplayName,bool bInIsForDataProcessingOnly)
```

[Разбор связанной реализации](symbols-0391.md#sym-390333)

Комментарий исходника

```
Create a new view model with the supplied  display name.
```

<a id="sym-390366"></a>

## FNiagaraScriptGraphViewModel::~FNiagaraScriptGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 28 · prototype

```
FNiagaraScriptGraphViewModel::~FNiagaraScriptGraphViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390334)

<a id="sym-390367"></a>

## FNiagaraScriptGraphViewModel::SetScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 31 · prototype

```
void FNiagaraScriptGraphViewModel::SetScriptSource(UNiagaraScriptSource * InScriptSource)
```

[Разбор связанной реализации](symbols-0391.md#sym-390335)

Комментарий исходника

```
Sets this view model to a new script.
```

<a id="sym-390368"></a>

## FNiagaraScriptGraphViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 34 · prototype

```
FText FNiagaraScriptGraphViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390336)

Комментарий исходника

```
Gets the display text for this graph.
```

<a id="sym-390369"></a>

## FNiagaraScriptGraphViewModel::SetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 37 · prototype

```
void FNiagaraScriptGraphViewModel::SetDisplayName(FText NewName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390337)

Комментарий исходника

```
Sets the display text for this graph.
```

<a id="sym-390370"></a>

## FNiagaraScriptGraphViewModel::GetScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 40 · prototype

```
UNiagaraScriptSource * FNiagaraScriptGraphViewModel::GetScriptSource()
```

[Разбор связанной реализации](symbols-0391.md#sym-390338)

Комментарий исходника

```
Gets the script displayed and edited by this view model.
```

<a id="sym-390371"></a>

## FNiagaraScriptGraphViewModel::GetGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 43 · prototype

```
UNiagaraGraph * FNiagaraScriptGraphViewModel::GetGraph() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390339)

Комментарий исходника

```
Gets the graph which is used to edit, view, and compile the script.
```

<a id="sym-390372"></a>

## FNiagaraScriptGraphViewModel::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 46 · prototype

```
TSharedRef<FUICommandList> FNiagaraScriptGraphViewModel::GetCommands()
```

[Разбор связанной реализации](symbols-0391.md#sym-390340)

Комментарий исходника

```
Gets commands used for editing the graph.
```

<a id="sym-390373"></a>

## FNiagaraScriptGraphViewModel::GetNodeSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 49 · prototype

```
TSharedRef<FNiagaraObjectSelection> FNiagaraScriptGraphViewModel::GetNodeSelection()
```

[Разбор связанной реализации](symbols-0391.md#sym-390341)

Комментарий исходника

```
Gets the currently selected graph nodes.
```

<a id="sym-390374"></a>

## FNiagaraScriptGraphViewModel::SetSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 52 · prototype

```
void FNiagaraScriptGraphViewModel::SetSelectedNodes(const TSet<UObject * > & InSelectedNodes)
```

Комментарий исходника

```
Sets the currently selected graph nodes.
```

<a id="sym-390375"></a>

## FNiagaraScriptGraphViewModel::ClearSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 55 · prototype

```
void FNiagaraScriptGraphViewModel::ClearSelectedNodes()
```

Комментарий исходника

```
Clears the currently selected graph nodes.
```

<a id="sym-390376"></a>

## FNiagaraScriptGraphViewModel::OnNodesPasted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 58 · prototype

```
FOnNodesPasted & FNiagaraScriptGraphViewModel::OnNodesPasted()
```

[Разбор связанной реализации](symbols-0391.md#sym-390342)

Комментарий исходника

```
Gets a multicast delegate which is called any time nodes are pasted in the graph.
```

<a id="sym-390377"></a>

## FNiagaraScriptGraphViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 61 · prototype

```
FOnGraphChanged & FNiagaraScriptGraphViewModel::OnGraphChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390343)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the graph object is changed to a different graph.
```

<a id="sym-390378"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorTextVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 63 · prototype

```
EVisibility FNiagaraScriptGraphViewModel::GetGraphErrorTextVisible() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390344)

<a id="sym-390379"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 64 · prototype

```
FText FNiagaraScriptGraphViewModel::GetGraphErrorText() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390345)

<a id="sym-390380"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 65 · prototype

```
FSlateColor FNiagaraScriptGraphViewModel::GetGraphErrorColor() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390346)

<a id="sym-390381"></a>

## FNiagaraScriptGraphViewModel::GetGraphErrorMsgToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 66 · prototype

```
FText FNiagaraScriptGraphViewModel::GetGraphErrorMsgToolTip() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390347)

<a id="sym-390382"></a>

## FNiagaraScriptGraphViewModel::SetErrorTextToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 68 · prototype

```
void FNiagaraScriptGraphViewModel::SetErrorTextToolTip(FString ErrorMsgToolTip)
```

[Разбор связанной реализации](symbols-0391.md#sym-390348)

<a id="sym-390383"></a>

## FNiagaraScriptGraphViewModel::GetPreviewMovieViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 70 · prototype

```
TSharedPtr<FNiagaraPreviewMovieViewModel> FNiagaraScriptGraphViewModel::GetPreviewMovieViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390349)

<a id="sym-390384"></a>

## FNiagaraScriptGraphViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 73 · prototype

```
void FNiagaraScriptGraphViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0391.md#sym-390350)

Комментарий исходника

```
~ FEditorUndoClient interface.
```

<a id="sym-390385"></a>

## FNiagaraScriptGraphViewModel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 74 · function

```
void FNiagaraScriptGraphViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает PostUndo(bSuccess)
```

<a id="sym-390386"></a>

## FNiagaraScriptGraphViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 77 · prototype

```
void FNiagaraScriptGraphViewModel::SetupCommands()
```

[Разбор связанной реализации](symbols-0391.md#sym-390351)

<a id="sym-390387"></a>

## FNiagaraScriptGraphViewModel::SelectAllNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 79 · prototype

```
void FNiagaraScriptGraphViewModel::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0391.md#sym-390352)

<a id="sym-390388"></a>

## FNiagaraScriptGraphViewModel::DeleteSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 80 · prototype

```
void FNiagaraScriptGraphViewModel::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0391.md#sym-390353)

<a id="sym-390389"></a>

## FNiagaraScriptGraphViewModel::CanDeleteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 81 · prototype

```
bool FNiagaraScriptGraphViewModel::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390354)

<a id="sym-390390"></a>

## FNiagaraScriptGraphViewModel::CutSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 82 · prototype

```
void FNiagaraScriptGraphViewModel::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0391.md#sym-390355)

<a id="sym-390391"></a>

## FNiagaraScriptGraphViewModel::CanCutNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 83 · prototype

```
bool FNiagaraScriptGraphViewModel::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390356)

<a id="sym-390392"></a>

## FNiagaraScriptGraphViewModel::CopySelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 84 · prototype

```
void FNiagaraScriptGraphViewModel::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0391.md#sym-390357)

<a id="sym-390393"></a>

## FNiagaraScriptGraphViewModel::CanCopyNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 85 · prototype

```
bool FNiagaraScriptGraphViewModel::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390358)

<a id="sym-390394"></a>

## FNiagaraScriptGraphViewModel::PasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 86 · prototype

```
void FNiagaraScriptGraphViewModel::PasteNodes()
```

[Разбор связанной реализации](symbols-0391.md#sym-390359)

<a id="sym-390395"></a>

## FNiagaraScriptGraphViewModel::CanPasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 87 · prototype

```
bool FNiagaraScriptGraphViewModel::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390360)

<a id="sym-390396"></a>

## FNiagaraScriptGraphViewModel::DuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 88 · prototype

```
void FNiagaraScriptGraphViewModel::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0391.md#sym-390361)

<a id="sym-390397"></a>

## FNiagaraScriptGraphViewModel::CanDuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptGraphViewModel.h, строка 89 · prototype

```
bool FNiagaraScriptGraphViewModel::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390362)

<a id="sym-390398"></a>

## FNiagaraScriptInputCollectionViewModel::FNiagaraScriptInputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 19 · function

```
FNiagaraScriptInputCollectionViewModel::FNiagaraScriptInputCollectionViewModel(TAttribute<FText> InDisplayName,ENiagaraParameterEditMode InParameterEditMode)
```

AST · строки 19–24

```
20 Инициализирует — : FNiagaraParameterCollectionViewModel(InParameterEditMode) , DisplayName(InDisplayName) , bCanHaveNumericParameters(true)
23 Пустое тело функции.
```

<a id="sym-390399"></a>

## FNiagaraScriptInputCollectionViewModel::~FNiagaraScriptInputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 26 · function

```
FNiagaraScriptInputCollectionViewModel::~FNiagaraScriptInputCollectionViewModel()
```

AST · строки 26–46

```
28 Цикл — for (int32 i = 0; i < ParameterViewModels.Num(); i++)
30   Объявляет — FNiagaraScriptParameterViewModel* ParameterViewModel = (FNiagaraScriptParameterViewModel*)(&ParameterViewModels[i].Get());
31   Если (ParameterViewModel != nullptr)
33     Вызывает ParameterViewModel->Reset()
34     Вызывает ParameterViewModel->OnNameChanged().RemoveAll(this)
35     Вызывает ParameterViewModel->OnTypeChanged().RemoveAll(this)
36     Вызывает ParameterViewModel->OnDefaultValueChanged().RemoveAll(this)
39 Вызывает ParameterViewModels.Empty()
41 Если (Graph.IsValid())
43   Вызывает Graph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
44   Вызывает Graph->RemoveOnGraphNeedsRecompileHandler(OnRecompileHandle)
```

<a id="sym-390400"></a>

## FNiagaraScriptInputCollectionViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 48 · function

```
void FNiagaraScriptInputCollectionViewModel::SetScripts(TArray<FVersionedNiagaraScript> & InScripts)
```

AST · строки 48–79

```
50 Если (Graph.IsValid())
52   Вызывает Graph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
53   Вызывает Graph->RemoveOnGraphNeedsRecompileHandler(OnRecompileHandle)
56 Вызывает Scripts.Empty()
57 Перебор — for (FVersionedNiagaraScript& Script : InScripts)
59   Вызывает Scripts.Add(Script.ToWeakPtr())
60   Вызывает check(Script.Script->GetSource(Script.Version) == InScripts[0].Script->GetSource(InScripts[0].Version))
63 Если (InScripts.Num() != 0 && Scripts[0].Script.IsValid() && Scripts[0].Script->GetSource(Scripts[0].Version))
65   Записывает в Graph значение Cast<UNiagaraScriptSource>(Scripts[0].Script->GetSource(Scripts[0].Version))->NodeGraph
66   Записывает в OnGraphChangedHandle значение Graph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScriptInputCollectionViewModel::OnGraphChanged))
68   Записывает в OnRecompileHandle значение Graph->AddOnGraphNeedsRecompileHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScriptInputCollectionViewModel::OnGraphChanged))
70   Записывает в bCanHaveNumericParameters значение Scripts[0].Script->IsStandaloneScript()
72 Иначе
74   Записывает в Graph значение nullptr
75   Записывает в bCanHaveNumericParameters значение true
78 Вызывает RefreshParameterViewModels()
```

<a id="sym-390401"></a>

## FNiagaraScriptInputCollectionViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 81 · function

```
FText FNiagaraScriptInputCollectionViewModel::GetDisplayName() const
```

AST · строки 81–84

```
83 Возвращает FText::Format(DisplayNameFormat, DisplayName.Get())
```

<a id="sym-390402"></a>

## GetNewNodeLocation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 86 · function

```
FVector2D GetNewNodeLocation(UNiagaraGraph * Graph,UNiagaraNode * NewInputNode,float VerticalNodeOffset,float HorizontalNodeOffset)
```

AST · строки 86–136

```
88 Объявляет — FVector2D PlacementLocation = FVector2D::ZeroVector;
89 Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
90 Вызывает Graph->GetNodesOfClass(InputNodes)
91 Если (InputNodes.Num() > 1)
94   Объявляет — UNiagaraNodeInput* LowestNode = nullptr;
95   Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
97     Если (InputNode->Usage == ENiagaraInputNodeUsage::Parameter && InputNode != NewInputNode && (LowestNode == nullptr || InputNode->NodePosY > LowestNode->NodePosY))
99       Записывает в LowestNode значение InputNode
103   Если (LowestNode)
105     Записывает в PlacementLocation значение FVector2D( LowestNode->NodePosX, LowestNode->NodePosY + VerticalNodeOffset)
109   Иначе
111     Записывает в PlacementLocation значение FVector2D(0.0f, 0.0f)
114 Иначе
116   Объявляет — TArray<UNiagaraNode*> Nodes;
117   Вызывает Graph->GetNodesOfClass(Nodes)
118   Если (Nodes.Num() > 0)
121     Объявляет — UNiagaraNode* LeftmostNode = nullptr;
122     Перебор — for (UNiagaraNode* Node : Nodes)
124       Если (Node != NewInputNode && (LeftmostNode == nullptr || Node->NodePosX < LeftmostNode->NodePosX))
126         Записывает в LeftmostNode значение Node
129     Вызывает check(LeftmostNode)
130     Записывает в PlacementLocation значение FVector2D( LeftmostNode->NodePosX - HorizontalNodeOffset, LeftmostNode->NodePosY)
135 Возвращает PlacementLocation
```

<a id="sym-390403"></a>

## FNiagaraScriptInputCollectionViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 138 · function

```
void FNiagaraScriptInputCollectionViewModel::AddParameter(TSharedPtr<FNiagaraTypeDefinition> ParameterType)
```

AST · строки 138–169

```
140 Если (Graph.IsValid())
142   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AddScriptInput", "Add script input"));
143   Вызывает Graph->Modify()
144   Объявляет — FGraphNodeCreator<UNiagaraNodeInput> InputNodeCreator(*Graph);
145   Объявляет — UNiagaraNodeInput* InputNode = InputNodeCreator.CreateNode();
147   Вызывает FNiagaraEditorUtilities::InitializeParameterInputNode(*InputNode, *ParameterType.Get(), Graph.Get())
149   Объявляет — FVector2D PlacementLocation = GetNewNodeLocation(Graph.Get(), InputNode, 100, 150);
150   Записывает в InputNode->NodePosX значение PlacementLocation.X
151   Записывает в InputNode->NodePosY значение PlacementLocation.Y
153   Вызывает InputNodeCreator.Finalize()
158   Вызывает Graph->NotifyGraphChanged()
160   Перебор — for (TSharedRef<INiagaraParameterViewModel> ParameterViewModel : ParameterViewModels)
162     Если (ParameterViewModel->GetName() == InputNode->Input.GetName())
164       Вызывает GetSelection().SetSelectedObject(ParameterViewModel)
165       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-390404"></a>

## FNiagaraScriptInputCollectionViewModel::DeleteSelectedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 171 · function

```
void FNiagaraScriptInputCollectionViewModel::DeleteSelectedParameters()
```

AST · строки 171–183

```
173 Если (GetSelection().GetSelectedObjects().Num() > 0)
175   Объявляет — TSet<FNiagaraVariable> VariablesToDelete;
176   Перебор — for (TSharedRef<INiagaraParameterViewModel> InputParameter : GetSelection().GetSelectedObjects())
178     Вызывает VariablesToDelete.Add(InputParameter->GetVariable())
180   Вызывает GetSelection().ClearSelectedObjects()
181   Вызывает DeleteParameters(VariablesToDelete.Array())
```

<a id="sym-390405"></a>

## FNiagaraScriptInputCollectionViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 185 · function

```
void FNiagaraScriptInputCollectionViewModel::DeleteParameters(TArray<FNiagaraVariable> ParametersToDelete)
```

AST · строки 185–203

```
187 Если (Graph.IsValid())
189   Объявляет — FScopedTransaction ScopedTransaction(NSLOCTEXT("NiagaraEmitterInputEditor", "DeletedSelectedNodes", "Delete selected nodes"));
190   Вызывает Graph->Modify()
192   Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
193   Вызывает Graph->GetNodesOfClass(InputNodes)
194   Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
196     Если (ParametersToDelete.Contains(InputNode->Input))
198       Вызывает InputNode->Modify()
199       Вызывает InputNode->DestroyNode()
```

<a id="sym-390406"></a>

## FNiagaraScriptInputCollectionViewModel::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 205 · function

```
const TArray<TSharedRef<INiagaraParameterViewModel>> & FNiagaraScriptInputCollectionViewModel::GetParameters()
```

Границы Ctags · строки 205–208

```
207 Возвращает ParameterViewModels
```

<a id="sym-390407"></a>

## FNiagaraScriptInputCollectionViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 210 · function

```
void FNiagaraScriptInputCollectionViewModel::RefreshParameterViewModels()
```

AST · строки 210–319

```
212 Цикл — for (int32 i = 0; i < ParameterViewModels.Num(); i++)
214   Объявляет — FNiagaraScriptParameterViewModel* ParameterViewModel = (FNiagaraScriptParameterViewModel*)(&ParameterViewModels[i].Get());
215   Если (ParameterViewModel != nullptr)
217     Вызывает ParameterViewModel->Reset()
218     Вызывает ParameterViewModel->OnNameChanged().RemoveAll(this)
219     Вызывает ParameterViewModel->OnTypeChanged().RemoveAll(this)
220     Вызывает ParameterViewModel->OnDefaultValueChanged().RemoveAll(this)
224 Вызывает ParameterViewModels.Empty()
226 Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
228 Если (Graph.IsValid())
230   Объявляет — UNiagaraGraph::FFindInputNodeOptions Options;
231   Записывает в Options.bSort значение true
232   Вызывает Graph->FindInputNodes(InputNodes, Options)
235 Объявляет — TSet<FName> AddedInputNames;
236 Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
238   Если (0 == Scripts.Num())
240     Переходит к следующей итерации — continue;
244   Если (InputNode->Usage == ENiagaraInputNodeUsage::Parameter && AddedInputNames.Contains(InputNode->Input.GetName()) == false)
246     Объявляет — FNiagaraVariable& GraphVariable = InputNode->Input;
247     Объявляет — TSharedPtr<FNiagaraScriptParameterViewModel> ParameterViewModel;
248     Если (GraphVariable.GetType().GetScriptStruct() != nullptr)
250       Объявляет — FNiagaraVariable* EmitterVariable = nullptr;
251       Объявляет — UNiagaraScript* Script = nullptr;
252       Перебор — for (FVersionedNiagaraScriptWeakPtr& ScriptWeakPtr : Scripts)
254         Если (!ScriptWeakPtr.Script.IsValid() || !ScriptWeakPtr.Script->GetVMExecutableData().IsValid())
256           Переходит к следующей итерации — continue;
258         Если (EmitterVariable != nullptr)
260           Выходит из ближайшего цикла или switch — break;
263         Перебор — for (FNiagaraVariable& EmitterVariableToCheck : ScriptWeakPtr.Script->GetVMExecutableData().Parameters.Parameters)
269           Если (EmitterVariableToCheck.GetName() == GraphVariable.GetName())
271             Записывает в EmitterVariable значение &EmitterVariableToCheck
272             Записывает в Script значение ScriptWeakPtr.Script.Get()
273             Выходит из ближайшего цикла или switch — break;
277       Записывает в ParameterViewModel значение MakeShareable(new FNiagaraScriptParameterViewModel(GraphVariable, *InputNode, EmitterVariable, Script, ParameterEditMode))
280     Иначе
280       Если (InputNode->Input.IsDataInterface())
282         Объявляет — UNiagaraDataInterface* EmitterDataInterface = InputNode->GetDataInterface();
283         Перебор — for (FVersionedNiagaraScriptWeakPtr& ScriptWeakPtr : Scripts)
285           Если (EmitterDataInterface != nullptr)
287             Выходит из ближайшего цикла или switch — break;
290           Перебор — for (FNiagaraScriptDataInterfaceInfo& DataInterfaceInfoItem : ScriptWeakPtr.Script->GetCachedDefaultDataInterfaces())
292             Если (DataInterfaceInfoItem.Name == InputNode->Input.GetName())
294               Записывает в EmitterDataInterface значение DataInterfaceInfoItem.DataInterface
295               Выходит из ближайшего цикла или switch — break;
299         Записывает в ParameterViewModel значение MakeShareable(new FNiagaraScriptParameterViewModel(GraphVariable, *InputNode, EmitterDataInterface, ParameterEditMode))
301       Иначе
301         Если (InputNode->Input.IsUObject())
303           Объявляет — UObject* ObjectAsset = InputNode->GetObjectAsset();
304           Записывает в ParameterViewModel значение MakeShareable(new FNiagaraScriptParameterViewModel(GraphVariable, *InputNode, ObjectAsset, ParameterEditMode))
307     Если (ParameterViewModel)
309       Вызывает ParameterViewModel->OnNameChanged().AddSP(this, &FNiagaraScriptInputCollectionViewModel::OnParameterNameChanged, TWeakObjectPtr<UNiagaraNodeInput>(InputNode))
310       Вызывает ParameterViewModel->OnTypeChanged().AddSP(this, &FNiagaraScriptInputCollectionViewModel::OnParameterTypeChanged, &GraphVariable)
311       Вызывает ParameterViewModel->OnDefaultValueChanged().AddSP(this, &FNiagaraScriptInputCollectionViewModel::OnParameterValueChangedInternal, ParameterViewModel.ToSharedRef())
312       Вызывает ParameterViewModels.Add(ParameterViewModel.ToSharedRef())
313       Вызывает AddedInputNames.Add(InputNode->Input.GetName())
318 Вызывает OnCollectionChangedDelegate.Broadcast()
```

<a id="sym-390408"></a>

## FNiagaraScriptInputCollectionViewModel::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 321 · function

```
bool FNiagaraScriptInputCollectionViewModel::SupportsType(const FNiagaraTypeDefinition & Type) const
```

AST · строки 321–352

```
329 Если (Type.IsStatic())
331   Возвращает true
334 Если (Type.IsInternalType())
336   Возвращает false
339 Если (Scripts.Num() == 1 && Scripts[0].Script.IsValid())
342   Если (Scripts[0].Script->GetUsage() == ENiagaraScriptUsage::DynamicInput || Scripts[0].Script->GetUsage() == ENiagaraScriptUsage::Module)
344     Если (Type != FNiagaraTypeDefinition::GetParameterMapDef() && !Type.IsDataInterface() && !Type.IsUObject())
346       Возвращает false
351 Возвращает bCanHaveNumericParameters || Type != FNiagaraTypeDefinition::GetGenericNumericDef()
```

<a id="sym-390409"></a>

## FNiagaraScriptInputCollectionViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 354 · function

```
void FNiagaraScriptInputCollectionViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction)
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 354–357

```
356 Записывает в bNeedsRefresh значение true
```

<a id="sym-390410"></a>

## FNiagaraScriptInputCollectionViewModel::OnParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 359 · function

```
void FNiagaraScriptInputCollectionViewModel::OnParameterNameChanged(FName OldName,FName NewName,TWeakObjectPtr<UNiagaraNodeInput> InputNodeWeak)
```

AST · строки 359–367

```
361 Объявляет — UNiagaraNodeInput* InputNode = InputNodeWeak.Get();
362 Если (InputNode != nullptr)
364   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditInputName", "Edit input name"));
365   Вызывает InputNode->OnRenameNode(NewName.ToString())
```

<a id="sym-390411"></a>

## FNiagaraScriptInputCollectionViewModel::SetAllParametersEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 369 · function

```
void FNiagaraScriptInputCollectionViewModel::SetAllParametersEditingEnabled(bool bInEnabled)
```

AST · строки 369–375

```
371 Перебор — for (TSharedRef<INiagaraParameterViewModel>& ParameterViewModel : ParameterViewModels)
373   Вызывает ParameterViewModel->SetEditingEnabled(bInEnabled)
```

<a id="sym-390412"></a>

## FNiagaraScriptInputCollectionViewModel::SetAllParametersTooltipOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 377 · function

```
void FNiagaraScriptInputCollectionViewModel::SetAllParametersTooltipOverrides(const FText & Override)
```

AST · строки 377–383

```
379 Перебор — for (TSharedRef<INiagaraParameterViewModel>& ParameterViewModel : ParameterViewModels)
381   Вызывает ParameterViewModel->SetTooltipOverride(Override)
```

<a id="sym-390413"></a>

## FNiagaraScriptInputCollectionViewModel::GetParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 385 · function

```
TSharedPtr<INiagaraParameterViewModel> FNiagaraScriptInputCollectionViewModel::GetParameterViewModel(const FName & Name)
```

AST · строки 385–395

```
387 Перебор — for (TSharedRef<INiagaraParameterViewModel>& ParameterViewModel : ParameterViewModels)
389   Если (ParameterViewModel->GetName() == Name)
391     Возвращает TSharedPtr<INiagaraParameterViewModel>(ParameterViewModel)
394 Возвращает TSharedPtr<INiagaraParameterViewModel>()
```

<a id="sym-390414"></a>

## FNiagaraScriptInputCollectionViewModel::OnParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 398 · function

```
void FNiagaraScriptInputCollectionViewModel::OnParameterTypeChanged(FNiagaraVariable * ParameterVariable)
```

AST · строки 398–454

```
400 Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
401 Объявляет — TArray<UNiagaraNodeInput*> InputNodesToUpdate;
403 Если (Graph.IsValid())
405   Вызывает Graph->GetNodesOfClass(InputNodes)
408 Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
410   Если (InputNode->Usage == ENiagaraInputNodeUsage::Parameter && InputNode->Input.GetName() == ParameterVariable->GetName())
412     Вызывает InputNodesToUpdate.Add(InputNode)
416 Если (InputNodesToUpdate.Num() > 0)
419   Объявляет — UNiagaraNodeInput* FirstNodeToUpdate = InputNodesToUpdate[0];
420   Вызывает FirstNodeToUpdate->Modify()
421   Объявляет — TSet<FName> EmptyNames;
422   Вызывает FNiagaraEditorUtilities::InitializeParameterInputNode(*FirstNodeToUpdate, ParameterVariable->GetType(), nullptr, FirstNodeToUpdate->Input.GetName())
423   Вызывает FirstNodeToUpdate->NotifyInputTypeChanged()
426   Цикл — for (int32 i = 1; i < InputNodesToUpdate.Num(); ++i)
428     Объявляет — UNiagaraNodeInput* InputNodeToUpdate = InputNodesToUpdate[i];
429     Вызывает InputNodeToUpdate->Modify()
430     Записывает в InputNodeToUpdate->Input значение FirstNodeToUpdate->Input
431     Вызывает InputNodeToUpdate->SetDataInterface(FirstNodeToUpdate->GetDataInterface())
432     Вызывает InputNodeToUpdate->SetObjectAsset(FirstNodeToUpdate->GetObjectAsset())
433     Вызывает InputNodeToUpdate->NotifyInputTypeChanged()
438 Перебор — for (FVersionedNiagaraScriptWeakPtr& VersionedScript : Scripts)
440   Если (!VersionedScript.Script.IsValid() || !VersionedScript.Script->GetVMExecutableData().IsValid())
442     Переходит к следующей итерации — continue;
444   Перебор — for (FNiagaraVariable& EmitterVariableToCheck : VersionedScript.Script->GetVMExecutableData().Parameters.Parameters)
446     Если (EmitterVariableToCheck.GetName() == ParameterVariable->GetName() && ParameterVariable != &EmitterVariableToCheck)
448       Записывает в EmitterVariableToCheck значение *ParameterVariable
449       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-390415"></a>

## FNiagaraScriptInputCollectionViewModel::OnParameterValueChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.cpp, строка 456 · function

```
void FNiagaraScriptInputCollectionViewModel::OnParameterValueChangedInternal(TSharedRef<FNiagaraScriptParameterViewModel> ChangedParameter)
```

AST · строки 456–567

```
460 Если (ChangedParameter->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::Struct || ChangedParameter->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::DataInterface || ChangedParameter->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::ObjectAsset)
464   Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
465   Объявляет — TArray<UNiagaraNodeInput*> InputNodesToUpdate;
467   Если (Graph.IsValid())
469     Вызывает Graph->GetNodesOfClass(InputNodes)
472   Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
476     Если (InputNode->Usage == ENiagaraInputNodeUsage::Parameter && InputNode->Input.GetName() == ChangedParameter->GetName())
478       Если (ensureMsgf(InputNode->Input.GetType() == ChangedParameter->GetType(), TEXT("Can not propagate variable values when the types don't match.")))
480         Вызывает InputNodesToUpdate.Add(InputNode)
485   Если (ChangedParameter->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::Struct)
487     Перебор — for (UNiagaraNodeInput* InputNodeToUpdate : InputNodesToUpdate)
489       Вызывает InputNodeToUpdate->Modify()
490       Вызывает InputNodeToUpdate->Input.AllocateData()
491       Вызывает InputNodeToUpdate->Input.SetData(ChangedParameter->GetDefaultValueStruct()->GetStructMemory())
495     Перебор — for (FVersionedNiagaraScriptWeakPtr& VersionedScript : Scripts)
497       Если (!VersionedScript.Script.IsValid() || !VersionedScript.Script->GetVMExecutableData().IsValid())
499         Переходит к следующей итерации — continue;
502       Перебор — for (FNiagaraVariable& EmitterVariableToCheck : VersionedScript.Script->GetVMExecutableData().Parameters.Parameters)
504         Если (EmitterVariableToCheck.GetName() == ChangedParameter->GetName())
506           Записывает в EmitterVariableToCheck значение InputNodesToUpdate[0]->Input
507           Выходит из ближайшего цикла или switch — break;
512   Иначе
512     Если (ChangedParameter->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::DataInterface)
514       Объявляет — UNiagaraDataInterface* DataInterface = ChangedParameter->GetDefaultValueDataInterface();
515       Если (DataInterface != nullptr)
517         Объявляет — TSet<UNiagaraDataInterface*> DataInterfacesToUpdate;
518         Перебор — for (UNiagaraNodeInput* InputNodeToUpdate : InputNodesToUpdate)
520           Вызывает DataInterfacesToUpdate.Add(InputNodeToUpdate->GetDataInterface())
523         Перебор — for (UNiagaraDataInterface* DataInterfaceToUpdate : DataInterfacesToUpdate)
525           Если (DataInterfaceToUpdate->Equals(DataInterface) == false)
527             Вызывает DataInterfaceToUpdate->Modify()
528             Вызывает DataInterface->CopyTo(DataInterfaceToUpdate)
533         Перебор — for (FVersionedNiagaraScriptWeakPtr& VersionedScript : Scripts)
535           Если (!VersionedScript.Script.IsValid() || !VersionedScript.Script->GetVMExecutableData().IsValid())
537             Переходит к следующей итерации — continue;
539           Перебор — for (FNiagaraScriptDataInterfaceInfo& Info : VersionedScript.Script->GetCachedDefaultDataInterfaces())
541             Если (Info.Name == ChangedParameter->GetName() && DataInterface != Info.DataInterface)
543               Вызывает DataInterface->CopyTo(Info.DataInterface)
544               Выходит из ближайшего цикла или switch — break;
550     Иначе
550       Если (ChangedParameter->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::ObjectAsset)
552         Объявляет — TObjectPtr<UObject> NewObject = ChangedParameter->GetDefaultValueObjectAsset();
554         Перебор — for (UNiagaraNodeInput* InputNodeToUpdate : InputNodesToUpdate)
556           Вызывает InputNodeToUpdate->Modify()
557           Вызывает InputNodeToUpdate->SetObjectAsset(NewObject)
560       Иначе
562         Вызывает checkNoEntry()
566 Вызывает OnParameterValueChanged().Broadcast({ ChangedParameter->GetName() })
```

<a id="sym-390416"></a>

## FNiagaraScriptInputCollectionViewModel::FNiagaraScriptInputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 19 · prototype

```
FNiagaraScriptInputCollectionViewModel::FNiagaraScriptInputCollectionViewModel(TAttribute<FText> InDisplayName,ENiagaraParameterEditMode InParameterEditMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390398)

<a id="sym-390417"></a>

## FNiagaraScriptInputCollectionViewModel::~FNiagaraScriptInputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 21 · prototype

```
FNiagaraScriptInputCollectionViewModel::~FNiagaraScriptInputCollectionViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390399)

<a id="sym-390418"></a>

## FNiagaraScriptInputCollectionViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 24 · prototype

```
void FNiagaraScriptInputCollectionViewModel::SetScripts(TArray<FVersionedNiagaraScript> & InScripts)
```

[Разбор связанной реализации](symbols-0391.md#sym-390400)

Комментарий исходника

```
Sets the view model to a new script.
```

<a id="sym-390419"></a>

## FNiagaraScriptInputCollectionViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 27 · prototype

```
FText FNiagaraScriptInputCollectionViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390401)

Комментарий исходника

```
~ INiagaraParameterCollectionViewModel interface
```

<a id="sym-390420"></a>

## FNiagaraScriptInputCollectionViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 28 · prototype

```
void FNiagaraScriptInputCollectionViewModel::AddParameter(TSharedPtr<FNiagaraTypeDefinition> ParameterType)
```

[Разбор связанной реализации](symbols-0391.md#sym-390403)

<a id="sym-390421"></a>

## FNiagaraScriptInputCollectionViewModel::DeleteSelectedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 29 · prototype

```
void FNiagaraScriptInputCollectionViewModel::DeleteSelectedParameters()
```

[Разбор связанной реализации](symbols-0391.md#sym-390404)

<a id="sym-390422"></a>

## FNiagaraScriptInputCollectionViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 30 · prototype

```
void FNiagaraScriptInputCollectionViewModel::DeleteParameters(TArray<FNiagaraVariable> ParametersToDelete)
```

[Разбор связанной реализации](symbols-0391.md#sym-390405)

<a id="sym-390423"></a>

## FNiagaraScriptInputCollectionViewModel::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 31 · prototype

```
const TArray<TSharedRef<INiagaraParameterViewModel>> & FNiagaraScriptInputCollectionViewModel::GetParameters()
```

[Разбор связанной реализации](symbols-0391.md#sym-390406)

<a id="sym-390424"></a>

## FNiagaraScriptInputCollectionViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 34 · prototype

```
void FNiagaraScriptInputCollectionViewModel::RefreshParameterViewModels()
```

[Разбор связанной реализации](symbols-0391.md#sym-390407)

Комментарий исходника

```
Rebuilds the parameter view models.
```

<a id="sym-390425"></a>

## FNiagaraScriptInputCollectionViewModel::GetParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 37 · prototype

```
TSharedPtr<INiagaraParameterViewModel> FNiagaraScriptInputCollectionViewModel::GetParameterViewModel(const FName & Name)
```

[Разбор связанной реализации](symbols-0391.md#sym-390413)

Комментарий исходника

```
Gets the parameter view model associated with a given Id.
```

<a id="sym-390426"></a>

## FNiagaraScriptInputCollectionViewModel::SetAllParametersEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 40 · prototype

```
void FNiagaraScriptInputCollectionViewModel::SetAllParametersEditingEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0391.md#sym-390411)

Комментарий исходника

```
Sets all parameter view models editable state to the input value.
```

<a id="sym-390427"></a>

## FNiagaraScriptInputCollectionViewModel::SetAllParametersTooltipOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 43 · prototype

```
void FNiagaraScriptInputCollectionViewModel::SetAllParametersTooltipOverrides(const FText & Override)
```

[Разбор связанной реализации](symbols-0391.md#sym-390412)

Комментарий исходника

```
Sets the tooltip overrides on all parameters.
```

<a id="sym-390428"></a>

## FNiagaraScriptInputCollectionViewModel::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 47 · prototype

```
bool FNiagaraScriptInputCollectionViewModel::SupportsType(const FNiagaraTypeDefinition & Type) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390408)

Комментарий исходника

```
~ FNiagaraParameterCollectionViewModel interface.
```

<a id="sym-390429"></a>

## FNiagaraScriptInputCollectionViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 51 · prototype

```
void FNiagaraScriptInputCollectionViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0391.md#sym-390409)

Комментарий исходника

```
Handles when the graph for the script changes.
```

<a id="sym-390430"></a>

## FNiagaraScriptInputCollectionViewModel::OnParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 54 · prototype

```
void FNiagaraScriptInputCollectionViewModel::OnParameterNameChanged(FName OldName,FName NewName,TWeakObjectPtr<UNiagaraNodeInput> InputNodeWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390410)

Комментарий исходника

```
Handles when the name on a parameter changes.
```

<a id="sym-390431"></a>

## FNiagaraScriptInputCollectionViewModel::OnParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 57 · prototype

```
void FNiagaraScriptInputCollectionViewModel::OnParameterTypeChanged(FNiagaraVariable * ParameterVariable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390414)

Комментарий исходника

```
Handles when the type on a parameter changes.
```

<a id="sym-390432"></a>

## FNiagaraScriptInputCollectionViewModel::OnParameterValueChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptInputCollectionViewModel.h, строка 60 · prototype

```
void FNiagaraScriptInputCollectionViewModel::OnParameterValueChangedInternal(TSharedRef<FNiagaraScriptParameterViewModel> ChangedParameter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390415)

Комментарий исходника

```
Handles when the default value on a parameter changes.
```

<a id="sym-390433"></a>

## FNiagaraScriptOutputCollectionViewModel::FNiagaraScriptOutputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 15 · function

```
FNiagaraScriptOutputCollectionViewModel::FNiagaraScriptOutputCollectionViewModel(ENiagaraParameterEditMode InParameterEditMode)
```

AST · строки 15–20

```
16 Инициализирует — : FNiagaraParameterCollectionViewModel(InParameterEditMode) , DisplayName(LOCTEXT("DisplayName", "Outputs")) , bCanHaveNumericParameters(true)
19 Пустое тело функции.
```

<a id="sym-390434"></a>

## FNiagaraScriptOutputCollectionViewModel::~FNiagaraScriptOutputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 22 · function

```
FNiagaraScriptOutputCollectionViewModel::~FNiagaraScriptOutputCollectionViewModel()
```

AST · строки 22–40

```
24 Цикл — for (int32 i = 0; i < ParameterViewModels.Num(); i++)
26   Объявляет — FNiagaraScriptParameterViewModel* ParameterViewModel = (FNiagaraScriptParameterViewModel*)(&ParameterViewModels[i].Get());
27   Если (ParameterViewModel != nullptr)
29     Вызывает ParameterViewModel->Reset()
30     Вызывает ParameterViewModel->OnNameChanged().RemoveAll(this)
31     Вызывает ParameterViewModel->OnTypeChanged().RemoveAll(this)
35 Если (Graph.IsValid())
37   Вызывает Graph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
38   Вызывает Graph->RemoveOnGraphNeedsRecompileHandler(OnRecompileHandle)
```

<a id="sym-390435"></a>

## FNiagaraScriptOutputCollectionViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 42 · function

```
void FNiagaraScriptOutputCollectionViewModel::SetScripts(TArray<FVersionedNiagaraScript> & InScripts)
```

AST · строки 42–90

```
45 Если (Graph.IsValid())
47   Вызывает Graph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
48   Вызывает Graph->RemoveOnGraphNeedsRecompileHandler(OnRecompileHandle)
51 Вызывает Scripts.Empty()
52 Перебор — for (FVersionedNiagaraScript& VersionedScript : InScripts)
54   Вызывает Scripts.Add(VersionedScript.ToWeakPtr())
55   Вызывает check(VersionedScript.Script->GetSource(VersionedScript.Version) == InScripts[0].Script->GetSource(InScripts[0].Version))
58 Записывает в OutputNode значение nullptr
59 Если (Scripts.Num() > 0 && Scripts[0].Script.IsValid() && Scripts[0].Script->GetSource(Scripts[0].Version))
61   Записывает в Graph значение Cast<UNiagaraScriptSource>(Scripts[0].Script->GetSource(Scripts[0].Version))->NodeGraph
62   Записывает в OnGraphChangedHandle значение Graph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScriptOutputCollectionViewModel::OnGraphChanged))
64   Записывает в OnRecompileHandle значение Graph->AddOnGraphNeedsRecompileHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScriptOutputCollectionViewModel::OnGraphChanged))
66   Записывает в bCanHaveNumericParameters значение Scripts[0].Script->IsStandaloneScript()
68   Если (Scripts.Num() == 1)
70     Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
71     Вызывает Graph->GetNodesOfClass(OutputNodes)
72     Если (OutputNodes.Num() == 1)
74       Записывает в OutputNode значение OutputNodes[0]
77   Иначе
79     Записывает в OutputNode значение Graph->FindOutputNode(ENiagaraScriptUsage::ParticleSpawnScript)
82 Иначе
84   Записывает в Graph значение nullptr
85   Записывает в OutputNode значение nullptr
86   Записывает в bCanHaveNumericParameters значение true
89 Вызывает RefreshParameterViewModels()
```

<a id="sym-390436"></a>

## FNiagaraScriptOutputCollectionViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 92 · function

```
FText FNiagaraScriptOutputCollectionViewModel::GetDisplayName() const
```

AST · строки 92–95

```
94 Возвращает DisplayName
```

<a id="sym-390437"></a>

## FNiagaraScriptOutputCollectionViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 97 · function

```
void FNiagaraScriptOutputCollectionViewModel::AddParameter(TSharedPtr<FNiagaraTypeDefinition> ParameterType)
```

AST · строки 97–122

```
99 Если (Graph.IsValid() == false)
101   Завершает вызов без значения
104 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
105 Вызывает Graph->FindOutputNodes(OutputNodes)
106 Если (OutputNodes.Num() == 0)
108   Завершает вызов без значения
111 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AddScriptOutput", "Add script output"));
112 Объявляет — FName OutputName = FNiagaraUtilities::GetUniqueName(FName(TEXT("NewOutput")), GetParameterNames());
113 Перебор — for (UNiagaraNodeOutput* OtherOutputNode : OutputNodes)
115   Вызывает OtherOutputNode->Modify()
116   Вызывает OtherOutputNode->Outputs.Add(FNiagaraVariable(*ParameterType.Get(), OutputName))
118   Вызывает OtherOutputNode->NotifyOutputVariablesChanged()
120 Вызывает Graph->MarkGraphRequiresSynchronization(TEXT("Ouptut parameter added"))
121 Вызывает OnOutputParametersChangedDelegate.Broadcast()
```

<a id="sym-390438"></a>

## FNiagaraScriptOutputCollectionViewModel::CanDeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 124 · function

```
bool FNiagaraScriptOutputCollectionViewModel::CanDeleteParameters() const
```

AST · строки 124–127

```
126 Возвращает GetSelection().GetSelectedObjects().Num() > 0
```

<a id="sym-390439"></a>

## FNiagaraScriptOutputCollectionViewModel::DeleteSelectedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 129 · function

```
void FNiagaraScriptOutputCollectionViewModel::DeleteSelectedParameters()
```

AST · строки 129–147

```
131 Если (Graph.IsValid() == false)
133   Завершает вызов без значения
136 Если (GetSelection().GetSelectedObjects().Num() > 0)
138   Объявляет — TSet<FNiagaraVariable> VariablesToDelete;
139   Перебор — for (TSharedRef<INiagaraParameterViewModel> OutputParameter : GetSelection().GetSelectedObjects())
141     Вызывает VariablesToDelete.Add(OutputParameter->GetVariable())
143   Вызывает GetSelection().ClearSelectedObjects()
145   Вызывает DeleteParameters(VariablesToDelete.Array())
```

<a id="sym-390440"></a>

## FNiagaraScriptOutputCollectionViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 149 · function

```
void FNiagaraScriptOutputCollectionViewModel::DeleteParameters(TArray<FNiagaraVariable> ParametersToDelete)
```

AST · строки 149–171

```
151 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
152 Вызывает Graph->FindOutputNodes(OutputNodes)
153 Если (OutputNodes.Num() == 0)
155   Завершает вызов без значения
158 Объявляет — auto DeletePredicate = [&ParametersToDelete] (FNiagaraVariable& OutputVariable) { return ParametersToDelete.Contains(OutputVariable); };
163 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("DeletedSelectedNodes", "Delete selected nodes"));
164 Перебор — for (UNiagaraNodeOutput* OtherOutputNode : OutputNodes)
166   Вызывает OtherOutputNode->Modify()
167   Вызывает OtherOutputNode->Outputs.RemoveAll(DeletePredicate)
168   Вызывает OtherOutputNode->NotifyOutputVariablesChanged()
170 Вызывает OnOutputParametersChangedDelegate.Broadcast()
```

<a id="sym-390441"></a>

## FNiagaraScriptOutputCollectionViewModel::DeleteParameters::__anon15a194c80102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 159 · function

```
FNiagaraScriptOutputCollectionViewModel::DeleteParameters::__anon15a194c80102(FNiagaraVariable& OutputVariable)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [&ParametersToDelete]
160 Возвращает ParametersToDelete.Contains(OutputVariable)
```

<a id="sym-390442"></a>

## FNiagaraScriptOutputCollectionViewModel::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 173 · function

```
const TArray<TSharedRef<INiagaraParameterViewModel>> & FNiagaraScriptOutputCollectionViewModel::GetParameters()
```

Границы Ctags · строки 173–176

```
175 Возвращает ParameterViewModels
```

<a id="sym-390443"></a>

## FNiagaraScriptOutputCollectionViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 178 · function

```
void FNiagaraScriptOutputCollectionViewModel::RefreshParameterViewModels()
```

AST · строки 178–204

```
180 Цикл — for (int32 i = 0; i < ParameterViewModels.Num(); i++)
182   Объявляет — FNiagaraScriptParameterViewModel* ParameterViewModel = (FNiagaraScriptParameterViewModel*)(&ParameterViewModels[i].Get());
183   Если (ParameterViewModel != nullptr)
185     Вызывает ParameterViewModel->Reset()
186     Вызывает ParameterViewModel->OnNameChanged().RemoveAll(this)
187     Вызывает ParameterViewModel->OnTypeChanged().RemoveAll(this)
190 Вызывает ParameterViewModels.Empty()
192 Если (OutputNode.IsValid())
194   Перебор — for (FNiagaraVariable& OutputVariable : OutputNode->Outputs)
196     Объявляет — TSharedRef<FNiagaraScriptParameterViewModel> ParameterViewModel = MakeShareable(new FNiagaraScriptParameterViewModel(OutputVariable, *OutputNode, nullptr, nullptr, ParameterEditMode));
197     Вызывает ParameterViewModel->OnNameChanged().AddSP(this, &FNiagaraScriptOutputCollectionViewModel::OnParameterNameChanged, &OutputVariable)
198     Вызывает ParameterViewModel->OnTypeChanged().AddSP(this, &FNiagaraScriptOutputCollectionViewModel::OnParameterTypeChanged, &OutputVariable)
199     Вызывает ParameterViewModels.Add(ParameterViewModel)
203 Вызывает OnCollectionChangedDelegate.Broadcast()
```

<a id="sym-390444"></a>

## FNiagaraScriptOutputCollectionViewModel::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 206 · function

```
bool FNiagaraScriptOutputCollectionViewModel::SupportsType(const FNiagaraTypeDefinition & Type) const
```

AST · строки 206–225

```
208 Если (Type.IsInternalType())
210   Возвращает false
213 Если (Scripts.Num() == 1 && Scripts[0].Script.IsValid())
216   Если (Scripts[0].Script->GetUsage() == ENiagaraScriptUsage::Module)
218     Если (Type != FNiagaraTypeDefinition::GetParameterMapDef())
220       Возвращает false
224 Возвращает Type.GetScriptStruct() != nullptr && (bCanHaveNumericParameters || Type != FNiagaraTypeDefinition::GetGenericNumericDef())
```

<a id="sym-390445"></a>

## FNiagaraScriptOutputCollectionViewModel::OnOutputParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 227 · function

```
FNiagaraScriptOutputCollectionViewModel::FOnOutputParametersChanged & FNiagaraScriptOutputCollectionViewModel::OnOutputParametersChanged()
```

Границы Ctags · строки 227–230

```
229 Возвращает OnOutputParametersChangedDelegate
```

<a id="sym-390446"></a>

## FNiagaraScriptOutputCollectionViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 232 · function

```
void FNiagaraScriptOutputCollectionViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction)
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в bNeedsRefresh значение true
```

<a id="sym-390447"></a>

## FNiagaraScriptOutputCollectionViewModel::OnParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 237 · function

```
void FNiagaraScriptOutputCollectionViewModel::OnParameterNameChanged(FName OldName,FName NewName,FNiagaraVariable * ParameterVariable)
```

AST · строки 237–275

```
239 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditOutputName", "Edit output name"));
241 Если (OutputNode.IsValid() == false)
243   Завершает вызов без значения
246 Вызывает ParameterVariable->SetName(NewName)
250 Объявляет — UEdGraphPin* FoundPin = OutputNode->FindPin(OldName, EEdGraphPinDirection::EGPD_Input);
251 Если (FoundPin)
253   Вызывает FoundPin->Modify()
254   Записывает в FoundPin->PinName значение NewName
258 Вызывает OutputNode->NotifyOutputVariablesChanged()
261 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
262 Вызывает Graph->GetNodesOfClass(OutputNodes)
263 Перебор — for (UNiagaraNodeOutput* GraphOutputNode : OutputNodes)
265   Если (GraphOutputNode == OutputNode.Get())
267     Переходит к следующей итерации — continue;
270   Вызывает GraphOutputNode->Modify()
271   Записывает в GraphOutputNode->Outputs значение OutputNode->Outputs
272   Вызывает GraphOutputNode->NotifyOutputVariablesChanged()
274 Вызывает OnOutputParametersChangedDelegate.Broadcast()
```

<a id="sym-390448"></a>

## FNiagaraScriptOutputCollectionViewModel::OnParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 277 · function

```
void FNiagaraScriptOutputCollectionViewModel::OnParameterTypeChanged(FNiagaraVariable * ParameterVariable)
```

AST · строки 277–301

```
279 Если (OutputNode.IsValid() == false)
281   Завершает вызов без значения
283 Вызывает OutputNode->NotifyOutputVariablesChanged()
286 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
287 Вызывает Graph->GetNodesOfClass(OutputNodes)
288 Перебор — for (UNiagaraNodeOutput* GraphOutputNode : OutputNodes)
290   Если (GraphOutputNode == OutputNode.Get())
292     Переходит к следующей итерации — continue;
295   Вызывает GraphOutputNode->Modify()
296   Записывает в GraphOutputNode->Outputs значение OutputNode->Outputs
297   Вызывает GraphOutputNode->NotifyOutputVariablesChanged()
300 Вызывает OnOutputParametersChangedDelegate.Broadcast()
```

<a id="sym-390449"></a>

## FNiagaraScriptOutputCollectionViewModel::OnParameterValueChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.cpp, строка 303 · function

```
void FNiagaraScriptOutputCollectionViewModel::OnParameterValueChangedInternal(FNiagaraVariable * ParameterVariable)
```

AST · строки 303–328

```
305 Если (OutputNode.IsValid() == false)
307   Завершает вызов без значения
309 Вызывает OutputNode->NotifyOutputVariablesChanged()
310 Вызывает OnOutputParametersChangedDelegate.Broadcast()
313 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
314 Вызывает Graph->GetNodesOfClass(OutputNodes)
315 Перебор — for (UNiagaraNodeOutput* GraphOutputNode : OutputNodes)
317   Если (GraphOutputNode == OutputNode.Get())
319     Переходит к следующей итерации — continue;
322   Вызывает GraphOutputNode->Modify()
323   Записывает в GraphOutputNode->Outputs значение OutputNode->Outputs
324   Вызывает GraphOutputNode->NotifyOutputVariablesChanged()
327 Вызывает OnParameterValueChanged().Broadcast({ ParameterVariable->GetName() })
```

<a id="sym-390450"></a>

## FNiagaraScriptOutputCollectionViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 17 · prototype

```
FNiagaraScriptOutputCollectionViewModel::DECLARE_MULTICAST_DELEGATE(FOnOutputParametersChanged)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutputParametersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-390451"></a>

## FNiagaraScriptOutputCollectionViewModel::FNiagaraScriptOutputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 20 · prototype

```
FNiagaraScriptOutputCollectionViewModel::FNiagaraScriptOutputCollectionViewModel(ENiagaraParameterEditMode InParameterEditMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390433)

<a id="sym-390452"></a>

## FNiagaraScriptOutputCollectionViewModel::~FNiagaraScriptOutputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 22 · prototype

```
FNiagaraScriptOutputCollectionViewModel::~FNiagaraScriptOutputCollectionViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390434)

<a id="sym-390453"></a>

## FNiagaraScriptOutputCollectionViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 25 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::SetScripts(TArray<FVersionedNiagaraScript> & InScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390435)

Комментарий исходника

```
Sets this view model to a new script.
```

<a id="sym-390454"></a>

## FNiagaraScriptOutputCollectionViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 29 · prototype

```
FText FNiagaraScriptOutputCollectionViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390436)

Комментарий исходника

```
~ INiagaraParameterCollectionViewModel interface
```

<a id="sym-390455"></a>

## FNiagaraScriptOutputCollectionViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 30 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::AddParameter(TSharedPtr<FNiagaraTypeDefinition> ParameterType)
```

[Разбор связанной реализации](symbols-0391.md#sym-390437)

<a id="sym-390456"></a>

## FNiagaraScriptOutputCollectionViewModel::CanDeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 31 · prototype

```
bool FNiagaraScriptOutputCollectionViewModel::CanDeleteParameters() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390438)

<a id="sym-390457"></a>

## FNiagaraScriptOutputCollectionViewModel::DeleteSelectedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 32 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::DeleteSelectedParameters()
```

[Разбор связанной реализации](symbols-0391.md#sym-390439)

<a id="sym-390458"></a>

## FNiagaraScriptOutputCollectionViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 33 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::DeleteParameters(TArray<FNiagaraVariable> ParametersToDelete)
```

[Разбор связанной реализации](symbols-0391.md#sym-390440)

<a id="sym-390459"></a>

## FNiagaraScriptOutputCollectionViewModel::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 34 · prototype

```
const TArray<TSharedRef<INiagaraParameterViewModel>> & FNiagaraScriptOutputCollectionViewModel::GetParameters()
```

[Разбор связанной реализации](symbols-0391.md#sym-390442)

<a id="sym-390460"></a>

## FNiagaraScriptOutputCollectionViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 37 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::RefreshParameterViewModels()
```

[Разбор связанной реализации](symbols-0391.md#sym-390443)

Комментарий исходника

```
Rebuilds the parameter view models.
```

<a id="sym-390461"></a>

## FNiagaraScriptOutputCollectionViewModel::OnOutputParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 41 · prototype

```
FOnOutputParametersChanged & FNiagaraScriptOutputCollectionViewModel::OnOutputParametersChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390445)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the output parameter collection is changed, or when
a paramter in the collection is changed.
```

<a id="sym-390462"></a>

## FNiagaraScriptOutputCollectionViewModel::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 45 · prototype

```
bool FNiagaraScriptOutputCollectionViewModel::SupportsType(const FNiagaraTypeDefinition & Type) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390444)

Комментарий исходника

```
~ FNiagaraParameterCollectionViewModel interface
```

<a id="sym-390463"></a>

## FNiagaraScriptOutputCollectionViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 49 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0391.md#sym-390446)

Комментарий исходника

```
Handles the graph changing .
```

<a id="sym-390464"></a>

## FNiagaraScriptOutputCollectionViewModel::OnParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 52 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::OnParameterNameChanged(FName OldName,FName NewName,FNiagaraVariable * ParameterVariable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390447)

Комментарий исходника

```
Handles the name on a parameter changing .
```

<a id="sym-390465"></a>

## FNiagaraScriptOutputCollectionViewModel::OnParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 55 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::OnParameterTypeChanged(FNiagaraVariable * ParameterVariable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390448)

Комментарий исходника

```
Handles the type on a parameter changing .
```

<a id="sym-390466"></a>

## FNiagaraScriptOutputCollectionViewModel::OnParameterValueChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptOutputCollectionViewModel.h, строка 58 · prototype

```
void FNiagaraScriptOutputCollectionViewModel::OnParameterValueChangedInternal(FNiagaraVariable * ParameterVariable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390449)

Комментарий исходника

```
Handles the value of a parameter changing .
```

<a id="sym-390467"></a>

## FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 13 · function

```
FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel(FNiagaraVariable & InGraphVariable,UObject & InGraphVariableOwner,FNiagaraVariable * InCompiledVariable,UObject * InCompiledVariableOwner,ENiagaraParameterEditMode ParameterEditMode)
```

AST · строки 13–26

```
14 Инициализирует — : FNiagaraParameterViewModel(ParameterEditMode) , GraphVariable(&InGraphVariable) , CompiledVariable(InCompiledVariable) , CompiledVariableOwner(InCompiledVariableOwner)
19 Записывает в GraphVariableOwner значение &InGraphVariableOwner
20 Объявляет — bool bUsingCompiledVariable = InCompiledVariable != nullptr;
21 Вызывает checkf(bUsingCompiledVariable == false || InCompiledVariableOwner != nullptr, TEXT("When using a compiled variable, it's owner must not be null"))
22 Записывает в DefaultValueType значение INiagaraParameterViewModel::EDefaultValueType::Struct
23 Вызывает RefreshParameterValue()
24 Записывает в DebugName значение GraphVariable->GetName().ToString()
```

<a id="sym-390468"></a>

## FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 28 · function

```
FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel(FNiagaraVariable & InGraphVariable,UObject & InGraphVariableOwner,UObject * InValueObject,ENiagaraParameterEditMode ParameterEditMode)
```

AST · строки 28–46

```
29 Инициализирует — : FNiagaraParameterViewModel(ParameterEditMode) , GraphVariable(&InGraphVariable)
32 Записывает в GraphVariableOwner значение &InGraphVariableOwner
33 Записывает в DebugName значение GraphVariable->GetName().ToString()
34 Если (InGraphVariable.IsDataInterface())
36   Записывает в ValueDataInterface значение Cast<UNiagaraDataInterface>(InValueObject)
37   Записывает в DefaultValueType значение INiagaraParameterViewModel::EDefaultValueType::DataInterface
39 Иначе
41   Записывает в ValueObjectAsset значение InValueObject
42   Записывает в DefaultValueType значение INiagaraParameterViewModel::EDefaultValueType::ObjectAsset
```

<a id="sym-390469"></a>

## FNiagaraScriptParameterViewModel::~FNiagaraScriptParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 48 · function

```
FNiagaraScriptParameterViewModel::~FNiagaraScriptParameterViewModel()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-390470"></a>

## FNiagaraScriptParameterViewModel::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 53 · function

```
FNiagaraVariable FNiagaraScriptParameterViewModel::GetVariable() const
```

AST · строки 53–57

```
55 Вызывает check(GraphVariable)
56 Возвращает *GraphVariable
```

<a id="sym-390471"></a>

## FNiagaraScriptParameterViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 59 · function

```
void FNiagaraScriptParameterViewModel::Reset()
```

AST · строки 59–69

```
61 Записывает в GraphVariableOwner значение nullptr
62 Записывает в GraphVariable значение nullptr
63 Записывает в CompiledVariable значение nullptr
64 Записывает в CompiledVariableOwner значение nullptr
65 Записывает в ValueVariable значение nullptr
66 Записывает в ValueVariableOwner значение nullptr
67 Записывает в ValueDataInterface значение nullptr
68 Записывает в ValueObjectAsset значение nullptr
```

<a id="sym-390472"></a>

## FNiagaraScriptParameterViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 72 · function

```
FName FNiagaraScriptParameterViewModel::GetName() const
```

AST · строки 72–79

```
74 Если (GraphVariable == nullptr)
76   Возвращает NAME_None
78 Возвращает GraphVariable->GetName()
```

<a id="sym-390473"></a>

## FNiagaraScriptParameterViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 81 · function

```
FText FNiagaraScriptParameterViewModel::GetTypeDisplayName() const
```

AST · строки 81–88

```
83 Если (GraphVariable == nullptr)
85   Возвращает FText()
87 Возвращает FText::Format(LOCTEXT("TypeTextFormat", "Type: {0}"), GraphVariable->GetType().GetNameText())
```

<a id="sym-390474"></a>

## FNiagaraScriptParameterViewModel::NameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 90 · function

```
void FNiagaraScriptParameterViewModel::NameTextCommitted(const FText & Name,ETextCommit::Type CommitInfo)
```

AST · строки 90–99

```
92 Вызывает check(GraphVariable)
93 Объявляет — FName NewName = *Name.ToString();
94 Объявляет — FName OldName = GraphVariable->GetName();
95 Если (!OldName.IsEqual(NewName, ENameCase::CaseSensitive))
97   Вызывает OnNameChangedDelegate.Broadcast(OldName, NewName)
```

<a id="sym-390475"></a>

## FNiagaraScriptParameterViewModel::VerifyNodeNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 101 · function

```
bool FNiagaraScriptParameterViewModel::VerifyNodeNameTextChanged(const FText & NewText,FText & OutErrorMessage)
```

AST · строки 101–105

```
103 Объявляет — UNiagaraNode* OwningNode = Cast<UNiagaraNode>(GraphVariableOwner);
104 Возвращает OwningNode == nullptr || FNiagaraEditorUtilities::VerifyNameChangeForInputOrOutputNode(*OwningNode, GraphVariable->GetName(), NewText.ToString(), OutErrorMessage)
```

<a id="sym-390476"></a>

## FNiagaraScriptParameterViewModel::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 107 · function

```
FNiagaraTypeDefinition FNiagaraScriptParameterViewModel::GetType() const
```

AST · строки 107–111

```
109 Вызывает check(GraphVariable)
110 Возвращает GraphVariable->GetType()
```

<a id="sym-390477"></a>

## FNiagaraScriptParameterViewModel::CanChangeSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 113 · function

```
bool FNiagaraScriptParameterViewModel::CanChangeSortOrder() const
```

AST · строки 113–116

```
115 Возвращает Cast<UNiagaraNodeInput>(GraphVariableOwner.Get()) != nullptr && FNiagaraParameterViewModel::CanChangeSortOrder()
```

<a id="sym-390478"></a>

## FNiagaraScriptParameterViewModel::GetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 118 · function

```
int32 FNiagaraScriptParameterViewModel::GetSortOrder() const
```

AST · строки 118–129

```
120 Объявляет — UNiagaraNodeInput* InputNode = Cast<UNiagaraNodeInput>(GraphVariableOwner.Get());
121 Если (InputNode != nullptr)
123   Возвращает InputNode->CallSortPriority
125 Иначе
127   Возвращает 0
```

<a id="sym-390479"></a>

## FNiagaraScriptParameterViewModel::SetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 131 · function

```
void FNiagaraScriptParameterViewModel::SetSortOrder(int32 SortOrder)
```

AST · строки 131–140

```
133 Объявляет — UNiagaraNodeInput* InputNode = Cast<UNiagaraNodeInput>(GraphVariableOwner.Get());
134 Если (InputNode != nullptr && SortOrder != InputNode->CallSortPriority)
136   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditInputSortPriority", "Edit input sort priority"));
137   Вызывает InputNode->Modify()
138   Записывает в InputNode->CallSortPriority значение SortOrder
```

<a id="sym-390480"></a>

## FNiagaraScriptParameterViewModel::SelectedTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 142 · function

```
void FNiagaraScriptParameterViewModel::SelectedTypeChanged(TSharedPtr<FNiagaraTypeDefinition> Item,ESelectInfo::Type SelectionType)
```

AST · строки 142–152

```
144 Если (Item.IsValid() && GraphVariable && GraphVariable->GetType() != *Item)
146   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditInputType", "Edit input type"));
147   Вызывает GraphVariableOwner->Modify()
148   Вызывает GraphVariable->SetType(*Item)
149   Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(*GraphVariable)
150   Вызывает OnTypeChangedDelegate.Broadcast()
```

<a id="sym-390481"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 154 · function

```
INiagaraParameterViewModel::EDefaultValueType FNiagaraScriptParameterViewModel::GetDefaultValueType()
```

AST · строки 154–157

```
156 Возвращает DefaultValueType
```

<a id="sym-390482"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 159 · function

```
TSharedRef<FStructOnScope> FNiagaraScriptParameterViewModel::GetDefaultValueStruct()
```

Возвращает результат ParameterValue.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает ParameterValue.ToSharedRef()
```

<a id="sym-390483"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 164 · function

```
UNiagaraDataInterface * FNiagaraScriptParameterViewModel::GetDefaultValueDataInterface()
```

AST · строки 164–167

```
166 Возвращает ValueDataInterface
```

<a id="sym-390484"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 169 · function

```
TObjectPtr<UObject> FNiagaraScriptParameterViewModel::GetDefaultValueObjectAsset()
```

AST · строки 169–172

```
171 Возвращает ValueObjectAsset
```

<a id="sym-390485"></a>

## FNiagaraScriptParameterViewModel::SetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 174 · function

```
void FNiagaraScriptParameterViewModel::SetDefaultValueObjectAsset(TObjectPtr<UObject> Object)
```

AST · строки 174–178

```
176 Записывает в ValueObjectAsset значение Object
177 Вызывает OnDefaultValueChangedDelegate.Broadcast()
```

<a id="sym-390486"></a>

## FNiagaraScriptParameterViewModel::NotifyDefaultValuePropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 180 · function

```
void FNiagaraScriptParameterViewModel::NotifyDefaultValuePropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 180–189

```
182 Если (DefaultValueType == INiagaraParameterViewModel::EDefaultValueType::Struct)
184   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditParameterValueProperty", "Edit parameter value"));
185   Вызывает ValueVariableOwner->Modify()
186   Вызывает ValueVariable->SetData(ParameterValue->GetStructMemory())
188 Вызывает OnDefaultValueChangedDelegate.Broadcast()
```

<a id="sym-390487"></a>

## FNiagaraScriptParameterViewModel::NotifyBeginDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 191 · function

```
void FNiagaraScriptParameterViewModel::NotifyBeginDefaultValueChange()
```

AST · строки 191–195

```
193 Вызывает GEditor->BeginTransaction(LOCTEXT("BeginEditParameterValue", "Edit parameter value"))
194 Вызывает ValueVariableOwner->Modify()
```

<a id="sym-390488"></a>

## FNiagaraScriptParameterViewModel::NotifyEndDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 197 · function

```
void FNiagaraScriptParameterViewModel::NotifyEndDefaultValueChange()
```

AST · строки 197–203

```
199 Если (GEditor->IsTransactionActive())
201   Вызывает GEditor->EndTransaction()
```

<a id="sym-390489"></a>

## FNiagaraScriptParameterViewModel::NotifyDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 205 · function

```
void FNiagaraScriptParameterViewModel::NotifyDefaultValueChanged()
```

AST · строки 205–214

```
207 Если (ValueVariable != nullptr && ParameterValue.IsValid() && !FNiagaraEditorUtilities::DataMatches(*ValueVariable, *ParameterValue.Get()))
209   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditParameterValue", "Edit parameter value"));
210   Вызывает ValueVariableOwner->Modify()
211   Вызывает ValueVariable->SetData(ParameterValue->GetStructMemory())
213 Вызывает OnDefaultValueChangedDelegate.Broadcast()
```

<a id="sym-390490"></a>

## FNiagaraScriptParameterViewModel::OnNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 216 · function

```
FNiagaraScriptParameterViewModel::FOnNameChanged & FNiagaraScriptParameterViewModel::OnNameChanged()
```

Границы Ctags · строки 216–219

```
218 Возвращает OnNameChangedDelegate
```

<a id="sym-390491"></a>

## FNiagaraScriptParameterViewModel::RefreshParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.cpp, строка 221 · function

```
void FNiagaraScriptParameterViewModel::RefreshParameterValue()
```

AST · строки 221–242

```
223 Вызывает check(GraphVariable)
224 Если (CompiledVariable != nullptr && CompiledVariable->GetType().GetStruct() == GraphVariable->GetType().GetStruct())
228   Записывает в ValueVariable значение CompiledVariable
229   Записывает в ValueVariableOwner значение CompiledVariableOwner
231 Иначе
235   Записывает в ValueVariable значение GraphVariable
236   Записывает в ValueVariableOwner значение GraphVariableOwner.Get()
238 Записывает в ParameterValue значение MakeShareable(new FStructOnScope(GraphVariable->GetType().GetStruct()))
239 Вызывает ValueVariable->AllocateData()
240 Вызывает ValueVariable->CopyTo(ParameterValue->GetStructMemory())
241 Вызывает OnDefaultValueChangedDelegate.Broadcast()
```

<a id="sym-390492"></a>

## FNiagaraScriptParameterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 15 · prototype

```
FNiagaraScriptParameterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNameChanged,FName,FName)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNameChanged,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-390493"></a>

## FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 26 · prototype

```
FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel(FNiagaraVariable & InGraphVariable,UObject & InGraphVariableOwner,FNiagaraVariable * InCompiledVariable,UObject * InCompiledVariableOwner,ENiagaraParameterEditMode ParameterEditMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390467)

Комментарий исходника

```
Create a new script parameter view model.
@param InGraphVariable The variable which is owned by the graph which provides the data for this parameter.
@param InGraphVariableOwner The UObject that owns the graph variable, for property undo transactions.
@param InCompiledVariable An optional compiled version of the variable.  When this version is valid changes to
       parameter value will be made to the compiled variable instead of the graph variable.
@param InCompiledVariableOwner The UObject that owns the compiled variable.  This object must be provided if the compiled variable is provided.
```

<a id="sym-390494"></a>

## FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 34 · prototype

```
FNiagaraScriptParameterViewModel::FNiagaraScriptParameterViewModel(FNiagaraVariable & InGraphVariable,UObject & InGraphVariableOwner,UObject * InValueObject,ENiagaraParameterEditMode ParameterEditMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390468)

Комментарий исходника

```
Create a new script parameter view model.
@param InGraphVariable The variable which is owned by the graph which provides the data for this parameter.
@param InGraphVariableOwner The UObject that owns the graph variable, for property undo transactions.
@param InValueObject The UObject which is providing the value for this parameter.
```

<a id="sym-390495"></a>

## FNiagaraScriptParameterViewModel::~FNiagaraScriptParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 36 · prototype

```
FNiagaraScriptParameterViewModel::~FNiagaraScriptParameterViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390469)

<a id="sym-390496"></a>

## FNiagaraScriptParameterViewModel::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 39 · prototype

```
FNiagaraVariable FNiagaraScriptParameterViewModel::GetVariable() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390470)

Комментарий исходника

```
~ INiagaraParameterViewmodel interface.
```

<a id="sym-390497"></a>

## FNiagaraScriptParameterViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 40 · prototype

```
FName FNiagaraScriptParameterViewModel::GetName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390472)

<a id="sym-390498"></a>

## FNiagaraScriptParameterViewModel::NameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 41 · prototype

```
void FNiagaraScriptParameterViewModel::NameTextCommitted(const FText & Name,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0391.md#sym-390474)

<a id="sym-390499"></a>

## FNiagaraScriptParameterViewModel::VerifyNodeNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 42 · prototype

```
bool FNiagaraScriptParameterViewModel::VerifyNodeNameTextChanged(const FText & NewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0391.md#sym-390475)

<a id="sym-390500"></a>

## FNiagaraScriptParameterViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 43 · prototype

```
FText FNiagaraScriptParameterViewModel::GetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390473)

<a id="sym-390501"></a>

## FNiagaraScriptParameterViewModel::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 44 · prototype

```
FNiagaraTypeDefinition FNiagaraScriptParameterViewModel::GetType() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390476)

<a id="sym-390502"></a>

## FNiagaraScriptParameterViewModel::SelectedTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 45 · prototype

```
void FNiagaraScriptParameterViewModel::SelectedTypeChanged(TSharedPtr<FNiagaraTypeDefinition> Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0391.md#sym-390480)

<a id="sym-390503"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 46 · prototype

```
EDefaultValueType FNiagaraScriptParameterViewModel::GetDefaultValueType()
```

[Разбор связанной реализации](symbols-0391.md#sym-390481)

<a id="sym-390504"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 47 · prototype

```
TSharedRef<FStructOnScope> FNiagaraScriptParameterViewModel::GetDefaultValueStruct()
```

[Разбор связанной реализации](symbols-0391.md#sym-390482)

<a id="sym-390505"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 48 · prototype

```
UNiagaraDataInterface * FNiagaraScriptParameterViewModel::GetDefaultValueDataInterface()
```

[Разбор связанной реализации](symbols-0391.md#sym-390483)

<a id="sym-390506"></a>

## FNiagaraScriptParameterViewModel::GetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 49 · prototype

```
TObjectPtr<UObject> FNiagaraScriptParameterViewModel::GetDefaultValueObjectAsset()
```

[Разбор связанной реализации](symbols-0391.md#sym-390484)

<a id="sym-390507"></a>

## FNiagaraScriptParameterViewModel::SetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 50 · prototype

```
void FNiagaraScriptParameterViewModel::SetDefaultValueObjectAsset(TObjectPtr<UObject>)
```

[Разбор связанной реализации](symbols-0391.md#sym-390485)

<a id="sym-390508"></a>

## FNiagaraScriptParameterViewModel::NotifyDefaultValuePropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 51 · prototype

```
void FNiagaraScriptParameterViewModel::NotifyDefaultValuePropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0391.md#sym-390486)

<a id="sym-390509"></a>

## FNiagaraScriptParameterViewModel::NotifyBeginDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 52 · prototype

```
void FNiagaraScriptParameterViewModel::NotifyBeginDefaultValueChange()
```

[Разбор связанной реализации](symbols-0391.md#sym-390487)

<a id="sym-390510"></a>

## FNiagaraScriptParameterViewModel::NotifyEndDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 53 · prototype

```
void FNiagaraScriptParameterViewModel::NotifyEndDefaultValueChange()
```

[Разбор связанной реализации](symbols-0391.md#sym-390488)

<a id="sym-390511"></a>

## FNiagaraScriptParameterViewModel::NotifyDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 54 · prototype

```
void FNiagaraScriptParameterViewModel::NotifyDefaultValueChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390489)

<a id="sym-390512"></a>

## FNiagaraScriptParameterViewModel::CanChangeSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 55 · prototype

```
bool FNiagaraScriptParameterViewModel::CanChangeSortOrder() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390477)

<a id="sym-390513"></a>

## FNiagaraScriptParameterViewModel::GetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 56 · prototype

```
int32 FNiagaraScriptParameterViewModel::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390478)

<a id="sym-390514"></a>

## FNiagaraScriptParameterViewModel::SetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 57 · prototype

```
void FNiagaraScriptParameterViewModel::SetSortOrder(int32 SortOrder)
```

[Разбор связанной реализации](symbols-0391.md#sym-390479)

<a id="sym-390515"></a>

## FNiagaraScriptParameterViewModel::OnNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 60 · prototype

```
FOnNameChanged & FNiagaraScriptParameterViewModel::OnNameChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390490)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the name of this parameter changes.
```

<a id="sym-390516"></a>

## FNiagaraScriptParameterViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 62 · prototype

```
void FNiagaraScriptParameterViewModel::Reset()
```

[Разбор связанной реализации](symbols-0391.md#sym-390471)

<a id="sym-390517"></a>

## FNiagaraScriptParameterViewModel::RefreshParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptParameterViewModel.h, строка 66 · prototype

```
void FNiagaraScriptParameterViewModel::RefreshParameterValue()
```

[Разбор связанной реализации](symbols-0391.md#sym-390491)

Комментарий исходника

```
Refreshes the parameter value struct from the variable data.
```

<a id="sym-390518"></a>

## NiagaraScriptStatsLocal::GetVMScriptStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 40 · function

```
void NiagaraScriptStatsLocal::GetVMScriptStatus(TConstArrayView<UNiagaraScript * > NiagaraScripts,bool & bOutIsCompiling,bool & bOutHasError,FString & OutStatus)
```

AST · строки 40–90

```
42 Объявляет — bool bHasError = false;
43 Перебор — for ( UNiagaraScript* Script : NiagaraScripts )
45   Если ( !Script->IsReadyToRun(ENiagaraSimTarget::CPUSim) )
47     Записывает в bOutIsCompiling значение true
48     Записывает в bOutHasError значение false
49     Записывает в OutStatus значение GCompilingString
50     Завершает вызов без значения
52   Обновляет bHasError операцией |= с Script->GetVMExecutableData().LastCompileStatus == ENiagaraScriptCompileStatus::NCS_Error
55 Записывает в bOutIsCompiling значение false
56 Записывает в bOutHasError значение bHasError
58 Вызывает OutStatus.Reset()
59 Если (bHasError)
61   Перебор — for (UNiagaraScript* Script : NiagaraScripts)
63     Объявляет — const FNiagaraVMExecutableData& VMData = Script->GetVMExecutableData();
64     Если ( VMData.ErrorMsg.Len() > 0 )
66       Вызывает OutStatus.Appendf(TEXT("%s = %s\n"), *Script->GetName(), *VMData.ErrorMsg)
70 Иначе
72   Перебор — for (UNiagaraScript* Script : NiagaraScripts)
74     Объявляет — const FNiagaraVMExecutableData& VMData = Script->GetVMExecutableData();
75     Если (!OutStatus.IsEmpty())
77       Вызывает OutStatus.AppendChar(TEXT('\n'))
79     Вызывает OutStatus.Appendf(TEXT("VM: %s\n"), *Script->GetName())
80     Если (VMData.LastOpCount > 0)
82       Вызывает OutStatus.Appendf(TEXT("- Op Count = %u"), VMData.LastOpCount)
84     Иначе
86       Вызывает OutStatus.Append(TEXT("- Data missing please force a recompile"))
```

<a id="sym-390519"></a>

## NiagaraScriptStatsLocal::ScriptStatusToColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 92 · function

```
FColor NiagaraScriptStatsLocal::ScriptStatusToColor(bool bIsCompiling,bool bHasError)
```

AST · строки 92–99

```
94 Если (bIsCompiling)
96   Возвращает FColor::Yellow
98 Возвращает bHasError ? FColor::Orange : FColor::Green
```

<a id="sym-390520"></a>

## NiagaraScriptStatsLocal::ScriptStatusToWrapText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 101 · function

```
bool NiagaraScriptStatsLocal::ScriptStatusToWrapText(bool bIsCompiling,bool bHasError)
```

AST · строки 101–104

```
103 Возвращает bHasError
```

<a id="sym-390521"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptSafeDelete::operator ()

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 109 · function

```
void NiagaraScriptStatsLocal::FNiagaraScriptSafeDelete::operator ()(FNiagaraShaderScript * Ptr) const
```

AST · строки 109–120

```
111 Вызывает Ptr->CancelCompilation()
112 Вызывает FNiagaraShaderMap::RemovePendingScript(Ptr)
114 Вызывает ENQUEUE_RENDER_COMMAND(ScriptSafeDelete)( [RT_Ptr=Ptr](FRHICommandListImmediate& RHICmdList) { AsyncTask(ENamedThreads::GameThread, [GT_Ptr=RT_Ptr]() { delete GT_Ptr; }); } )
```

<a id="sym-390522"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptSafeDelete::operator ()::__anon9500989a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 116 · function

```
NiagaraScriptStatsLocal::FNiagaraScriptSafeDelete::operator ()::__anon9500989a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [RT_Ptr=Ptr]
117 Вызывает AsyncTask(ENamedThreads::GameThread, [GT_Ptr=RT_Ptr]() { delete GT_Ptr; })
```

<a id="sym-390523"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptSafeDelete::operator ()::__anon9500989a0102::__anon9500989a0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 117 · function

```
NiagaraScriptStatsLocal::FNiagaraScriptSafeDelete::operator ()::__anon9500989a0102::__anon9500989a0202()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [GT_Ptr=RT_Ptr]
117 Операция — delete GT_Ptr
```

<a id="sym-390524"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::FNiagaraScriptStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 125 · function

```
NiagaraScriptStatsLocal::FNiagaraScriptStats::FNiagaraScriptStats(const FGuid & InGuid,const FNiagaraEmitterHandle & EmitterHandle,EShaderPlatform ShaderPlatform)
```

AST · строки 125–131

```
127 Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
129 Записывает в EmitterId значение InGuid
130 Записывает в bIsGPU значение EmitterData && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-390525"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 133 · function

```
void NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatus(EShaderPlatform ShaderPlatform,const FNiagaraEmitterHandle & EmitterHandle)
```

AST · строки 133–158

```
135 Если ( bIsCompiling == false )
137   Завершает вызов без значения
140 Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
141 Если (EmitterHandle.GetEmitterMode() != ENiagaraEmitterMode::Standard || EmitterData == nullptr)
143   Записывает в ResultsString значение TEXT("N/A")
144   Записывает в bIsCompiling значение false
145   Завершает вызов без значения
148 Если ( bIsGPU )
150   Вызывает UpdateStatusGPU(ShaderPlatform, EmitterData)
152 Иначе
154   Объявляет — TArray<UNiagaraScript*> NiagaraScripts;
155   Вызывает EmitterData->GetScripts(NiagaraScripts)
156   Вызывает GetVMScriptStatus(MakeArrayView(NiagaraScripts), bIsCompiling, bHasError, ResultsString)
```

<a id="sym-390526"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 160 · function

```
void NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU(EShaderPlatform ShaderPlatform,FVersionedNiagaraEmitterData * EmitterData)
```

AST · строки 160–257

```
162 Записывает в bHasError значение false
165 Если ( ShaderScripts.Num() == 0 )
167   Объявляет — bool bScriptsValid = true;
168   Вызывает EmitterData->ForEachScript( [&](UNiagaraScript* NiagaraScript) { if ( !NiagaraScript->GetVMExecutableDataCompilationId().CompilerVersionID.IsValid() || !NiagaraScript->GetVMExecutableDataCompilationId().BaseScriptCompileHash.IsValid() ) { bScriptsValid = false; } } )
178   Если (!bScriptsValid)
180     Завершает вызов без значения
183   Вызывает EmitterData->ForEachScript( [&](UNiagaraScript* NiagaraScript) { TArray<TUniquePtr<FNiagaraShaderScript>> NewResources; NiagaraScript->CacheResourceShadersForCooking(ShaderPlatform, NewResources); if (NewResources.Num() > 0) { ensure(NewResources.Num() == 1); FNiagaraShaderScript* ShaderScript = NewResources[0].Release(); ShaderScripts.Emplace(ShaderScript); } } )
196   Завершает вызов без значения
200 Перебор — for ( const auto& ShaderScript : ShaderScripts)
202   Если ( !ShaderScript->IsCompilationFinished() )
204     Завершает вызов без значения
206   Обновляет bHasError операцией |= с ShaderScript->GetCompileErrors().Num() > 0
210 Записывает в bIsCompiling значение false
212 Вызывает ResultsString.Reset()
213 Если ( bHasError )
215   Перебор — for (const auto& ShaderScript : ShaderScripts)
217     Перебор — for ( const FString& ErrorString : ShaderScript->GetCompileErrors() )
219       Вызывает ResultsString.Append(ErrorString)
220       Вызывает ResultsString.AppendChar(TEXT('\n'))
224 Иначе
226   Перебор — for (const auto& ShaderScript : ShaderScripts)
228     Объявляет — TConstArrayView<FSimulationStageMetaData> SimulationStageMetaData = ShaderScript->GetBaseVMScript()->GetSimulationStageMetaData();
229     Цикл — for (int32 iSimStageIndex=0; iSimStageIndex < SimulationStageMetaData.Num(); ++iSimStageIndex)
231       Объявляет — FNiagaraShaderRef Shader = ShaderScript->GetShaderGameThread(iSimStageIndex);
232       Если ( Shader.IsValid() )
234         Если (!ResultsString.IsEmpty())
236           Вызывает ResultsString.AppendChar(TEXT('\n'))
238         Вызывает ResultsString.Appendf(TEXT("GPU: %s"), *SimulationStageMetaData[iSimStageIndex].SimulationStageName.ToString())
239         Если (Shader->GetNumInstructions() > 0)
241           Вызывает ResultsString.Appendf(TEXT("\n- Num Instructions = %d"), Shader->GetNumInstructions())
243         Ветка препроцессора — #if WITH_EDITORONLY_DATA
244           Объявляет — TStringBuilder<2048> ShaderStatsBuilder;
245           Объявляет — const TArray<FGenericShaderStat> ShaderStats = ShaderScript->GetGameThreadShaderMap()->GetShaderStatistics(Shader->GetType(ShaderScript->GetGameThreadShaderMap()->GetPointerTable()));
246           Перебор — for (const auto& ShaderStat : ShaderStats)
248             Операция — ShaderStatsBuilder << TEXT("\n- ") << ShaderStat.StatName << TEXT(" = ")
249             Вызывает Visit([&ShaderStatsBuilder](auto& StoredValue) { ShaderStatsBuilder << StoredValue; }, ShaderStat.Value)
251           Вызывает ResultsString.Append(ShaderStatsBuilder.ToString())
```

<a id="sym-390527"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU::__anon9500989a0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 170 · function

```
NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU::__anon9500989a0302(UNiagaraScript* NiagaraScript)
```

Лямбда AST · строки 170–175

```
169 Захват лямбды — [&]
171 Если ( !NiagaraScript->GetVMExecutableDataCompilationId().CompilerVersionID.IsValid() || !NiagaraScript->GetVMExecutableDataCompilationId().BaseScriptCompileHash.IsValid() )
173   Записывает в bScriptsValid значение false
```

<a id="sym-390528"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU::__anon9500989a0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 185 · function

```
NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU::__anon9500989a0402(UNiagaraScript* NiagaraScript)
```

Лямбда AST · строки 185–194

```
184 Захват лямбды — [&]
186 Объявляет — TArray<TUniquePtr<FNiagaraShaderScript>> NewResources;
187 Вызывает NiagaraScript->CacheResourceShadersForCooking(ShaderPlatform, NewResources)
188 Если (NewResources.Num() > 0)
190   Вызывает ensure(NewResources.Num() == 1)
191   Объявляет — FNiagaraShaderScript* ShaderScript = NewResources[0].Release();
192   Вызывает ShaderScripts.Emplace(ShaderScript)
```

<a id="sym-390529"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU::__anon9500989a0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 249 · function

```
NiagaraScriptStatsLocal::FNiagaraScriptStats::UpdateStatusGPU::__anon9500989a0502(auto& StoredValue)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [&ShaderStatsBuilder]
249 Операция — ShaderStatsBuilder << StoredValue
```

<a id="sym-390530"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::CancelCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 259 · function

```
void NiagaraScriptStatsLocal::FNiagaraScriptStats::CancelCompilation()
```

AST · строки 259–265

```
261 Перебор — for (auto& Script : ShaderScripts)
263   Вызывает Script->CancelCompilation()
```

<a id="sym-390531"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::GetEmitterId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 267 · function

```
const FGuid & NiagaraScriptStatsLocal::FNiagaraScriptStats::GetEmitterId() const
```

Границы Ctags · строки 267–267

```
267 Возвращает EmitterId
```

<a id="sym-390532"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::GetCellColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 269 · function

```
FColor NiagaraScriptStatsLocal::FNiagaraScriptStats::GetCellColor() const
```

Возвращает результат ScriptStatusToColor с аргументами bIsCompiling, bHasError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает ScriptStatusToColor(bIsCompiling, bHasError)
```

<a id="sym-390533"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::GetCellString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 271 · function

```
FString NiagaraScriptStatsLocal::FNiagaraScriptStats::GetCellString() const
```

Выбирает возвращаемое выражение по условию bIsCompiling. При истинном условии вычисляется GCompilingString, при ложном — ResultsString.

AST · строки 271–271

```
271 Возвращает bIsCompiling ? GCompilingString : ResultsString
```

<a id="sym-390534"></a>

## NiagaraScriptStatsLocal::FNiagaraScriptStats::GetCellWrapText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 273 · function

```
bool NiagaraScriptStatsLocal::FNiagaraScriptStats::GetCellWrapText() const
```

Возвращает результат ScriptStatusToWrapText с аргументами bIsCompiling, bHasError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает ScriptStatusToWrapText(bIsCompiling, bHasError)
```

<a id="sym-390535"></a>

## UNiagaraScripStatsViewModelSettings::UNiagaraScripStatsViewModelSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 287 · function

```
UNiagaraScripStatsViewModelSettings::UNiagaraScripStatsViewModelSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 287–291

```
288 Инициализирует — : Super(ObjectInitializer)
290 Вызывает EnabledPlatforms.Add(static_cast<int32>(GMaxRHIShaderPlatform))
```

<a id="sym-390536"></a>

## SNiagaraScriptStatsViewRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 298 · function

```
SNiagaraScriptStatsViewRow::SLATE_BEGIN_ARGS(SNiagaraScriptStatsViewRow)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-390537"></a>

## SNiagaraScriptStatsViewRow::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 299 · function

```
SNiagaraScriptStatsViewRow::SLATE_ARGUMENT(TSharedPtr<FGuid>,PtrRowID)
```

Границы Ctags · строки 299–314

```
306 Записывает в PtrRowID значение InArgs._PtrRowID
307 Записывает в WeakViewModel значение InArgs._WeakViewModel
309 Вызывает SMultiColumnTableRow<TSharedPtr<FGuid>>::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView )
```

<a id="sym-390538"></a>

## SNiagaraScriptStatsViewRow::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 317 · function

```
TSharedRef<SWidget> SNiagaraScriptStatsViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 317–334

```
319 Объявляет — const EHorizontalAlignment HAlign = EHorizontalAlignment::HAlign_Left;
320 Объявляет — const EVerticalAlignment VALign = EVerticalAlignment::VAlign_Center;
322 Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) .HAlign(HAlign) .VAlign(VALign) [ SNew(STextBlock) .ColorAndOpacity(this, &SNiagaraScriptStatsViewRow::GetCellColor, ColumnName) .Text(this, &SNiagaraScriptStatsViewRow::GetCellText, ColumnName, false) .AutoWrapText(this, &SNiagaraScriptStatsViewRow::GetCellWrapText, ColumnName) .ShadowOffset(FVector2D::UnitVector) .ShadowColorAndOpacity(FLinearColor::Black) ]
```

<a id="sym-390539"></a>

## SNiagaraScriptStatsViewRow::GetCellText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 336 · function

```
FText SNiagaraScriptStatsViewRow::GetCellText(const FName ColumnName,const bool bToolTip) const
```

AST · строки 336–345

```
338 Объявляет — auto ViewModel = WeakViewModel.Pin();
339 Если ( ViewModel.IsValid() && PtrRowID.IsValid() )
341   Объявляет — auto CellDetails = ViewModel->GetCellDetails(ColumnName, *PtrRowID);
342   Возвращает CellDetails.CellText
344 Возвращает FText()
```

<a id="sym-390540"></a>

## SNiagaraScriptStatsViewRow::GetCellColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 347 · function

```
FSlateColor SNiagaraScriptStatsViewRow::GetCellColor(const FName ColumnName) const
```

AST · строки 347–357

```
349 Объявляет — auto ViewModel = WeakViewModel.Pin();
350 Если (ViewModel.IsValid() && PtrRowID.IsValid())
352   Объявляет — auto CellDetails = ViewModel->GetCellDetails(ColumnName, *PtrRowID);
353   Возвращает CellDetails.CellColor
356 Возвращает FLinearColor::White
```

<a id="sym-390541"></a>

## SNiagaraScriptStatsViewRow::GetCellWrapText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 359 · function

```
bool SNiagaraScriptStatsViewRow::GetCellWrapText(const FName ColumnName) const
```

AST · строки 359–369

```
361 Объявляет — auto ViewModel = WeakViewModel.Pin();
362 Если (ViewModel.IsValid() && PtrRowID.IsValid())
364   Объявляет — auto CellDetails = ViewModel->GetCellDetails(ColumnName, *PtrRowID);
365   Возвращает CellDetails.CellWrapText
368 Возвращает false
```

<a id="sym-390542"></a>

## SNiagaraScriptStatsListView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 381 · function

```
SNiagaraScriptStatsListView::SLATE_BEGIN_ARGS(SNiagaraScriptStatsListView)
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-390543"></a>

## SNiagaraScriptStatsListView::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 382 · function

```
SNiagaraScriptStatsListView::SLATE_ARGUMENT(TWeakPtr<FNiagaraScriptStatsViewModel>,WeakViewModel)
```

Границы Ctags · строки 382–399

```
388 Записывает в WeakViewModel значение InArgs._WeakViewModel
390 Объявляет — auto ViewModel = WeakViewModel.Pin();
391 Вызывает check(ViewModel != nullptr)
393 Вызывает SListView::Construct(SListView::FArguments() .ListItemsSource(ViewModel->GetGridRowIDs()) .OnGenerateRow(this, &SNiagaraScriptStatsListView::MakeRowWidget) .Visibility(EVisibility::Visible) .HeaderRow(InArgs._HeaderRow) )
```

<a id="sym-390544"></a>

## SNiagaraScriptStatsListView::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 401 · function

```
TSharedRef<ITableRow> SNiagaraScriptStatsListView::MakeRowWidget(const TSharedPtr<FGuid> PtrRowID,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 401–406

```
403 Возвращает SNew(SNiagaraScriptStatsViewRow, OwnerTable) .PtrRowID(PtrRowID) .WeakViewModel(WeakViewModel)
```

<a id="sym-390545"></a>

## SNiagaraScriptStatsWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 417 · function

```
SNiagaraScriptStatsWidget::SLATE_BEGIN_ARGS(SNiagaraScriptStatsWidget)
```

AST · строки 417–417

```
417 Пустое тело функции.
```

<a id="sym-390546"></a>

## SNiagaraScriptStatsWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 418 · function

```
SNiagaraScriptStatsWidget::SLATE_ARGUMENT(TWeakPtr<FNiagaraScriptStatsViewModel>,WeakViewModel)
```

Границы Ctags · строки 418–533

```
423 Записывает в WeakViewModel значение InArgs._WeakViewModel
424 Записывает в PlatformColumnHeader значение SNew(SHeaderRow)
426 Объявляет — auto ViewModel = WeakViewModel.Pin();
427 Если (!ViewModel.IsValid())
429   Завершает вызов без значения
432 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "ToolbarComboButton") .ForegroundColor(FLinearColor::White) .ContentPadding(0) .OnGetMenuContent(this, &SNiagaraScriptStatsWidget::MakePlatformsWidget) .ButtonContent() [ SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("LevelEditor.Tabs.StatsViewer")) ] // Text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Text(LOCTEXT("PlatformsButton", "Platforms")) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked(this, &SNiagaraScriptStatsWidget::OnForceRecompile) .Text(LOCTEXT("Recompile", "Recompile")) .ToolTipText(LOCTEXT("RecompileTooltip", "Forces a recompile to run")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked(this, &SNiagaraScriptStatsWidget::OnCopyToClipboard) .Text(LOCTEXT("CopyToCSV", "Copy To CSV")) .ToolTipText(LOCTEXT("CopyToCSVTooltip", "Copies the data to the clipboard, formatted as CSV")) ] ] ] // this will contain the stats grid + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.f) .Padding(5, 0) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() [ SAssignNew(StatsInfoList, SNiagaraScriptStatsListView) .WeakViewModel(WeakViewModel) .HeaderRow(PlatformColumnHeader) ] ] ] ] ] ] ] ]
```

<a id="sym-390547"></a>

## SNiagaraScriptStatsWidget::MakePlatformsWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 535 · function

```
TSharedRef<SWidget> SNiagaraScriptStatsWidget::MakePlatformsWidget()
```

AST · строки 535–594

```
537 Объявляет — FMenuBuilder Builder(false, nullptr);
539 Объявляет — TSharedPtr<FNiagaraScriptStatsViewModel> ViewModel = WeakViewModel.Pin();
540 Если (ViewModel.IsValid())
542   Перебор — for (const auto& Details : ViewModel->GetShaderPlatformDetails())
544     Объявляет — auto SPCheckState = [WeakViewModel=WeakViewModel, Details=Details]() { auto ViewModel = WeakViewModel.Pin(); if (ViewModel.IsValid()) { return ViewModel->IsEnabled(Details.ShaderPlatform) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; };
555     Объявляет — auto SPCheckStateChanged = [WeakViewModel=WeakViewModel, Details=Details, Owner=this](const ECheckBoxState NewState) { auto ViewModel = WeakViewModel.Pin(); if (ViewModel.IsValid()) { const bool bEnabled = NewState == ECheckBoxState::Checked; ViewModel->SetEnabled(Details.ShaderPlatform, bEnabled); UNiagaraScripStatsViewModelSettings* Settings = GetMutableDefault<UNiagaraScripStatsViewModelSettings>(); if (bEnabled) { Owner->AddColumn(Details.DisplayName); Settings->EnabledPlatforms.AddUnique(Details.ShaderPlatform); } else { Owner->RemoveColumn(Details.DisplayName); Settings->EnabledPlatforms.Remove(Details.ShaderPlatform); } Settings->SaveConfig(); } Owner->RequestRefresh(); };
579     Объявляет — auto PlatformWidget = SNew(SCheckBox) .OnCheckStateChanged_Lambda(SPCheckStateChanged) .IsChecked_Lambda(SPCheckState) .Content() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "RichTextBlock.Bold") .Text(FText::FromName(Details.DisplayName)) .Margin(FMargin(2.0f, 2.0f, 4.0f, 2.0f)) ];
589     Вызывает Builder.AddMenuEntry(FUIAction(), PlatformWidget)
593 Возвращает Builder.MakeWidget()
```

<a id="sym-390548"></a>

## SNiagaraScriptStatsWidget::MakePlatformsWidget::__anon9500989a0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 545 · function

```
SNiagaraScriptStatsWidget::MakePlatformsWidget::__anon9500989a0602()
```

Лямбда AST · строки 545–553

```
544 Захват лямбды — [WeakViewModel=WeakViewModel, Details=Details]
546 Объявляет — auto ViewModel = WeakViewModel.Pin();
547 Если (ViewModel.IsValid())
549   Возвращает ViewModel->IsEnabled(Details.ShaderPlatform) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
552 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-390549"></a>

## SNiagaraScriptStatsWidget::MakePlatformsWidget::__anon9500989a0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 556 · function

```
SNiagaraScriptStatsWidget::MakePlatformsWidget::__anon9500989a0702(const ECheckBoxState NewState)
```

Лямбда AST · строки 556–577

```
555 Захват лямбды — [WeakViewModel=WeakViewModel, Details=Details, Owner=this]
557 Объявляет — auto ViewModel = WeakViewModel.Pin();
558 Если (ViewModel.IsValid())
560   Объявляет — const bool bEnabled = NewState == ECheckBoxState::Checked;
561   Вызывает ViewModel->SetEnabled(Details.ShaderPlatform, bEnabled)
562   Объявляет — UNiagaraScripStatsViewModelSettings* Settings = GetMutableDefault<UNiagaraScripStatsViewModelSettings>();
563   Если (bEnabled)
565     Вызывает Owner->AddColumn(Details.DisplayName)
566     Вызывает Settings->EnabledPlatforms.AddUnique(Details.ShaderPlatform)
568   Иначе
570     Вызывает Owner->RemoveColumn(Details.DisplayName)
571     Вызывает Settings->EnabledPlatforms.Remove(Details.ShaderPlatform)
573   Вызывает Settings->SaveConfig()
576 Вызывает Owner->RequestRefresh()
```

<a id="sym-390550"></a>

## SNiagaraScriptStatsWidget::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 596 · function

```
TSharedRef<ITableRow> SNiagaraScriptStatsWidget::MakeRowWidget(const TSharedPtr<FGuid> PtrRowID,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 596–601

```
598 Возвращает SNew(SNiagaraScriptStatsViewRow, OwnerTable) .PtrRowID(PtrRowID) .WeakViewModel(WeakViewModel)
```

<a id="sym-390551"></a>

## SNiagaraScriptStatsWidget::AddColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 603 · function

```
void SNiagaraScriptStatsWidget::AddColumn(const FName & ColumnName)
```

AST · строки 603–620

```
605 Объявляет — FLinearColor Color = FLinearColor::Gray;
607 Объявляет — FText ColumnText = FText::FromName(ColumnName);
608 Объявляет — const auto ColumnArgs = SHeaderRow::Column(ColumnName) .DefaultLabel(ColumnText) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .ManualWidth(this, &SNiagaraScriptStatsWidget::GetColumnSize, ColumnName) .HeaderContent() [ SNew(STextBlock) .ColorAndOpacity(Color) .Text(ColumnText) ];
619 Вызывает PlatformColumnHeader->AddColumn(ColumnArgs)
```

<a id="sym-390552"></a>

## SNiagaraScriptStatsWidget::RemoveColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 622 · function

```
void SNiagaraScriptStatsWidget::RemoveColumn(const FName & ColumnName)
```

Передаёт управление PlatformColumnHeader->RemoveColumn с аргументами ColumnName. Сам вызов записан как отдельная инструкция.

AST · строки 622–625

```
624 Вызывает PlatformColumnHeader->RemoveColumn(ColumnName)
```

<a id="sym-390553"></a>

## SNiagaraScriptStatsWidget::RequestRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 627 · function

```
void SNiagaraScriptStatsWidget::RequestRefresh()
```

Передаёт управление StatsInfoList->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает StatsInfoList->RequestListRefresh()
```

<a id="sym-390554"></a>

## SNiagaraScriptStatsWidget::GetColumnSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 632 · function

```
float SNiagaraScriptStatsWidget::GetColumnSize(const FName ColumnName) const
```

AST · строки 632–639

```
634 Если (ColumnName == NiagaraScriptStatsLocal::GScriptSourceName)
636   Возвращает 300.0f
638 Возвращает 200.0f
```

<a id="sym-390555"></a>

## SNiagaraScriptStatsWidget::OnForceRecompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 641 · function

```
FReply SNiagaraScriptStatsWidget::OnForceRecompile()
```

AST · строки 641–649

```
643 Объявляет — auto ViewModel = WeakViewModel.Pin();
644 Если (ViewModel.IsValid())
646   Вызывает ViewModel->OnForceRecompile()
648 Возвращает FReply::Handled()
```

<a id="sym-390556"></a>

## SNiagaraScriptStatsWidget::OnCopyToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 651 · function

```
FReply SNiagaraScriptStatsWidget::OnCopyToClipboard() const
```

AST · строки 651–670

```
653 Объявляет — auto ViewModel = WeakViewModel.Pin();
654 Если (ViewModel.IsValid())
656   Объявляет — FString ClipboardString;
658   Перебор — for (const TSharedPtr<FGuid>& RowID : *ViewModel->GetGridRowIDs())
660     Перебор — for (const SHeaderRow::FColumn& Column : PlatformColumnHeader->GetColumns())
662       Объявляет — const auto CellDetails = ViewModel->GetCellDetails(Column.ColumnId, *RowID);
663       Вызывает ClipboardString.Append(CellDetails.CellText.ToString())
664       Вызывает ClipboardString.Append("\n")
667   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
669 Возвращает FReply::Handled()
```

<a id="sym-390557"></a>

## FNiagaraScriptStatsViewModel::FNiagaraScriptStatsViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 680 · function

```
FNiagaraScriptStatsViewModel::FNiagaraScriptStatsViewModel()
```

Передаёт управление BuildShaderPlatformDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 680–683

```
682 Вызывает BuildShaderPlatformDetails()
```

<a id="sym-390558"></a>

## FNiagaraScriptStatsViewModel::~FNiagaraScriptStatsViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 685 · function

```
FNiagaraScriptStatsViewModel::~FNiagaraScriptStatsViewModel()
```

Передаёт управление CancelCompilations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 685–688

```
687 Вызывает CancelCompilations()
```

<a id="sym-390559"></a>

## FNiagaraScriptStatsViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 690 · function

```
void FNiagaraScriptStatsViewModel::Initialize(TWeakPtr<FNiagaraSystemViewModel> InWeakSystemViewModel)
```

AST · строки 690–716

```
692 Записывает в WeakSystemViewModel значение InWeakSystemViewModel
694 Если (auto SystemViewModel = WeakSystemViewModel.Pin())
696   Вызывает SystemViewModel->OnEmitterHandleViewModelsChanged().AddSP(this, &FNiagaraScriptStatsViewModel::RefreshView)
697   Вызывает SystemViewModel->GetSelectionViewModel()->OnSystemIsSelectedChanged().AddSP(this, &FNiagaraScriptStatsViewModel::RefreshView)
698   Вызывает SystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().AddSP(this, &FNiagaraScriptStatsViewModel::RefreshView)
699   Вызывает SystemViewModel->OnSystemCompiled().AddSP(this, &FNiagaraScriptStatsViewModel::OnSystemCompiled)
702 Вызывает RefreshView()
704 Записывает в Widget значение SNew(SNiagaraScriptStatsWidget) .WeakViewModel(this->AsShared())
707 Вызывает Widget->AddColumn(NiagaraScriptStatsLocal::GScriptSourceName)
709 Перебор — for (auto Details : ShaderPlatforms )
711   Если (Details.bEnabled)
713     Вызывает Widget->AddColumn(Details.DisplayName)
```

<a id="sym-390560"></a>

## FNiagaraScriptStatsViewModel::RefreshView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 718 · function

```
void FNiagaraScriptStatsViewModel::RefreshView()
```

AST · строки 718–743

```
720 Вызывает RowIDs.Reset()
721 Если (auto SystemViewModel = WeakSystemViewModel.Pin())
723   Объявляет — UNiagaraSystem* NiagaraSystem = &SystemViewModel->GetSystem();
725   Вызывает RowIDs.Emplace(MakeShareable(new FGuid(NiagaraSystem->GetAssetGuid())))
727   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles())
729     Если (EmitterHandle.IsValid() && EmitterHandle.GetIsEnabled())
731       Если (UNiagaraEmitter* NiagaraEmitter = EmitterHandle.GetInstance().Emitter)
733         Вызывает RowIDs.Emplace(MakeShareable(new FGuid(EmitterHandle.GetId())))
739 Если (Widget.IsValid())
741   Вызывает Widget->RequestRefresh()
```

<a id="sym-390561"></a>

## FNiagaraScriptStatsViewModel::GetWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 745 · function

```
TSharedPtr<class SWidget> FNiagaraScriptStatsViewModel::GetWidget()
```

AST · строки 745–748

```
747 Возвращает Widget
```

<a id="sym-390562"></a>

## FNiagaraScriptStatsViewModel::IsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 750 · function

```
bool FNiagaraScriptStatsViewModel::IsEnabled(EShaderPlatform SP) const
```

AST · строки 750–757

```
752 Если (const FShaderPlatformDetails* FoundDetails = ShaderPlatforms.FindByPredicate([&SP](const FShaderPlatformDetails& InDetails) { return InDetails.ShaderPlatform == SP; }))
754   Возвращает FoundDetails->bEnabled
756 Возвращает false
```

<a id="sym-390563"></a>

## FNiagaraScriptStatsViewModel::IsEnabled::__anon9500989a0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 752 · function

```
FNiagaraScriptStatsViewModel::IsEnabled::__anon9500989a0802(const FShaderPlatformDetails& InDetails)
```

Лямбда AST · строки 752–752

```
752 Захват лямбды — [&SP]
752 Возвращает InDetails.ShaderPlatform == SP
```

<a id="sym-390564"></a>

## FNiagaraScriptStatsViewModel::SetEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 759 · function

```
void FNiagaraScriptStatsViewModel::SetEnabled(EShaderPlatform SP,bool bEnabled)
```

AST · строки 759–765

```
761 Если (FShaderPlatformDetails* FoundDetails = ShaderPlatforms.FindByPredicate([&SP](const FShaderPlatformDetails& InDetails) { return InDetails.ShaderPlatform == SP; }))
763   Записывает в FoundDetails->bEnabled значение bEnabled
```

<a id="sym-390565"></a>

## FNiagaraScriptStatsViewModel::SetEnabled::__anon9500989a0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 761 · function

```
FNiagaraScriptStatsViewModel::SetEnabled::__anon9500989a0902(const FShaderPlatformDetails& InDetails)
```

Лямбда AST · строки 761–761

```
761 Захват лямбды — [&SP]
761 Возвращает InDetails.ShaderPlatform == SP
```

<a id="sym-390566"></a>

## FNiagaraScriptStatsViewModel::GetGridRowIDs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 767 · function

```
const TArray<TSharedPtr<FGuid>> * FNiagaraScriptStatsViewModel::GetGridRowIDs() const
```

Применяет унарный оператор & к RowIDs и возвращает результат.

AST · строки 767–770

```
769 Возвращает &RowIDs
```

<a id="sym-390567"></a>

## FNiagaraScriptStatsViewModel::GetCellDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 772 · function

```
FNiagaraScriptStatsViewModel::FGridCellDetails FNiagaraScriptStatsViewModel::GetCellDetails(const FName & ColumnName,const FGuid & RowID)
```

AST · строки 772–852

```
774 Объявляет — FGridCellDetails Details;
775 Записывает в Details.CellText значение FText::FromString(FString("Invalid"))
776 Записывает в Details.CellColor значение FColorList::Red
777 Записывает в Details.CellWrapText значение false
780 Объявляет — auto SystemViewModel = WeakSystemViewModel.Pin();
781 Если (!SystemViewModel.IsValid())
783   Возвращает Details
787 Объявляет — UNiagaraSystem* NiagaraSystem = &SystemViewModel->GetSystem();
788 Если ( RowID == NiagaraSystem->GetAssetGuid() )
790   Если (ColumnName == NiagaraScriptStatsLocal::GScriptSourceName)
792     Записывает в Details.CellText значение FText::FromString(FString(TEXT("System")))
793     Записывает в Details.CellColor значение FColorList::White
795   Иначе
797     Объявляет — TArray<UNiagaraScript*> NiagaraScripts;
798     Вызывает NiagaraScripts.Add(NiagaraSystem->GetSystemSpawnScript())
799     Вызывает NiagaraScripts.Add(NiagaraSystem->GetSystemUpdateScript())
801     Объявляет — bool bIsCompiling = false;
802     Объявляет — bool bHasError = false;
803     Объявляет — FString ResultsString;
804     Вызывает NiagaraScriptStatsLocal::GetVMScriptStatus(MakeArrayView(NiagaraScripts), bIsCompiling, bHasError, ResultsString)
806     Записывает в Details.CellText значение FText::FromString(ResultsString)
807     Записывает в Details.CellColor значение NiagaraScriptStatsLocal::ScriptStatusToColor(bIsCompiling, bHasError)
808     Записывает в Details.CellWrapText значение NiagaraScriptStatsLocal::ScriptStatusToWrapText(bIsCompiling, bHasError)
809     Возвращает Details
814 Объявляет — const int32 EmitterHandleIndex = NiagaraSystem->GetEmitterHandles().IndexOfByPredicate([&RowID](const FNiagaraEmitterHandle& InHandle) { return InHandle.GetId() == RowID; });
815 Если (EmitterHandleIndex == INDEX_NONE)
817   Возвращает Details
821 Если (ColumnName == NiagaraScriptStatsLocal::GScriptSourceName)
823   Записывает в Details.CellText значение FText::FromString(NiagaraSystem->GetEmitterHandle(EmitterHandleIndex).GetUniqueInstanceName())
824   Записывает в Details.CellColor значение FColorList::White
825   Возвращает Details
829 Объявляет — const EShaderPlatform ShaderPlatform = ColumnNameToShaderPlatform(ColumnName);
830 Если ( ShaderPlatform == SP_NumPlatforms )
832   Возвращает Details
835 Объявляет — auto& AllEmitterScripts = PerPlatformScripts.FindOrAdd(ShaderPlatform);
836 Объявляет — const FNiagaraEmitterHandle& EmitterHandle = NiagaraSystem->GetEmitterHandle(EmitterHandleIndex);
838 Объявляет — auto* EmitterScriptsPtr = AllEmitterScripts.FindByPredicate([&RowID](const auto& InScripts) { return InScripts->GetEmitterId() == RowID; });
839 Если (EmitterScriptsPtr == nullptr)
841   Записывает в EmitterScriptsPtr значение &AllEmitterScripts.AddDefaulted_GetRef()
842   Вызывает EmitterScriptsPtr->Reset(new NiagaraScriptStatsLocal::FNiagaraScriptStats(RowID, EmitterHandle, ShaderPlatform))
844 Объявляет — NiagaraScriptStatsLocal::FNiagaraScriptStats* EmitterScripts = EmitterScriptsPtr->Get();
846 Вызывает EmitterScripts->UpdateStatus(ShaderPlatform, EmitterHandle)
848 Записывает в Details.CellText значение FText::FromString(EmitterScripts->GetCellString())
849 Записывает в Details.CellColor значение EmitterScripts->GetCellColor()
850 Записывает в Details.CellWrapText значение EmitterScripts->GetCellWrapText()
851 Возвращает Details
```

<a id="sym-390568"></a>

## FNiagaraScriptStatsViewModel::GetCellDetails::__anon9500989a0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 814 · function

```
FNiagaraScriptStatsViewModel::GetCellDetails::__anon9500989a0a02(const FNiagaraEmitterHandle& InHandle)
```

Лямбда AST · строки 814–814

```
814 Захват лямбды — [&RowID]
814 Возвращает InHandle.GetId() == RowID
```

<a id="sym-390569"></a>

## FNiagaraScriptStatsViewModel::GetCellDetails::__anon9500989a0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 838 · function

```
FNiagaraScriptStatsViewModel::GetCellDetails::__anon9500989a0b02(const auto& InScripts)
```

Лямбда AST · строки 838–838

```
838 Захват лямбды — [&RowID]
838 Возвращает InScripts->GetEmitterId() == RowID
```

<a id="sym-390570"></a>

## FNiagaraScriptStatsViewModel::ColumnNameToShaderPlatform

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 854 · function

```
EShaderPlatform FNiagaraScriptStatsViewModel::ColumnNameToShaderPlatform(const FName & ColumnName) const
```

AST · строки 854–866

```
856 Перебор — for (const FShaderPlatformDetails& Details : ShaderPlatforms)
858   Если ( Details.DisplayName == ColumnName )
860     Возвращает Details.ShaderPlatform
864 Вызывает ensureMsgf(false, TEXT("Failed to find ShaderPlatform for ColumnName %s"), *ColumnName.ToString())
865 Возвращает SP_NumPlatforms
```

<a id="sym-390571"></a>

## FNiagaraScriptStatsViewModel::BuildShaderPlatformDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 868 · function

```
void FNiagaraScriptStatsViewModel::BuildShaderPlatformDetails()
```

AST · строки 868–932

```
870 Объявляет — TArray<EShaderPlatform, TInlineAllocator<SP_StaticPlatform_Last + 1>> StaticShaderPlatforms;
871 Ветка препроцессора — #if PLATFORM_WINDOWS
872   Вызывает StaticShaderPlatforms.Add(SP_PCD3D_SM5)
873   Вызывает StaticShaderPlatforms.Add(SP_PCD3D_SM6)
874   Вызывает StaticShaderPlatforms.Add(SP_PCD3D_ES3_1)
876 Вызывает StaticShaderPlatforms.Add(SP_VULKAN_SM5)
877 Вызывает StaticShaderPlatforms.Add(SP_VULKAN_SM6)
878 Вызывает StaticShaderPlatforms.Add(SP_OPENGL_ES3_1_ANDROID)
879 Вызывает StaticShaderPlatforms.Add(SP_VULKAN_ES3_1_ANDROID)
880 Вызывает StaticShaderPlatforms.Add(SP_VULKAN_SM5_ANDROID)
881 Вызывает StaticShaderPlatforms.Add(SP_METAL_SM5)
882 Вызывает StaticShaderPlatforms.Add(SP_METAL_SM6)
883 Вызывает StaticShaderPlatforms.Add(SP_METAL_ES3_1_IOS)
884 Вызывает StaticShaderPlatforms.Add(SP_METAL_SM5_IOS)
885 Вызывает StaticShaderPlatforms.Add(SP_METAL_SM6_IOS)
887 Объявляет — TArray<EShaderPlatform, TInlineAllocator<SP_StaticPlatform_Last + 1>> ValidShaderPlatforms;
888 Перебор — for (EShaderPlatform StaticShaderPlatform : StaticShaderPlatforms)
890   Если (FDataDrivenShaderPlatformInfo::IsValid(StaticShaderPlatform))
892     Вызывает ValidShaderPlatforms.Add(StaticShaderPlatform)
896 Цикл — for (int32 iPlatform = SP_StaticPlatform_First; iPlatform <= SP_StaticPlatform_Last; ++iPlatform)
898   Объявляет — const EShaderPlatform ShaderPlatform = (EShaderPlatform)iPlatform;
899   Если ( FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform) )
901     Вызывает ValidShaderPlatforms.Add(ShaderPlatform)
906 Вызывает ShaderPlatforms.Reset(ValidShaderPlatforms.Num())
908 Объявляет — ITargetPlatformManagerModule& TPM = GetTargetPlatformManagerRef();
909 Объявляет — const UNiagaraScripStatsViewModelSettings* Settings = GetDefault<UNiagaraScripStatsViewModelSettings>();
910 Перебор — for (const EShaderPlatform ShaderPlatform : ValidShaderPlatforms)
912   Объявляет — const FName ShaderFormat = LegacyShaderPlatformToShaderFormat(ShaderPlatform);
913   Если (TPM.FindShaderFormat(ShaderFormat) == nullptr)
915     Переходит к следующей итерации — continue;
918   Объявляет — FShaderPlatformDetails& Details = ShaderPlatforms.AddDefaulted_GetRef();
919   Записывает в Details.ShaderPlatform значение ShaderPlatform
920   Записывает в Details.ShaderFormatName значение LegacyShaderPlatformToShaderFormat(ShaderPlatform)
921   Записывает в Details.ShaderPlatformName значение ShaderPlatformToPlatformName(ShaderPlatform)
922   Записывает в Details.DisplayName значение Details.ShaderFormatName
923   Записывает в Details.bEnabled значение Settings->EnabledPlatforms.Contains(ShaderPlatform)
926 Вызывает ShaderPlatforms.Sort( [](const FShaderPlatformDetails& lhs, const FShaderPlatformDetails& rhs) { return lhs.DisplayName.LexicalLess(rhs.DisplayName); } )
```

<a id="sym-390572"></a>

## FNiagaraScriptStatsViewModel::BuildShaderPlatformDetails::__anon9500989a0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 928 · function

```
FNiagaraScriptStatsViewModel::BuildShaderPlatformDetails::__anon9500989a0c02(const FShaderPlatformDetails& lhs, const FShaderPlatformDetails& rhs)
```

Лямбда AST · строки 928–930

```
927 Захват лямбды — []
929 Возвращает lhs.DisplayName.LexicalLess(rhs.DisplayName)
```

<a id="sym-390573"></a>

## FNiagaraScriptStatsViewModel::CancelCompilations

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 934 · function

```
void FNiagaraScriptStatsViewModel::CancelCompilations()
```

AST · строки 934–945

```
936 Цикл — for (auto it = PerPlatformScripts.CreateIterator(); it; ++it)
938   Перебор — for (auto& EmitterScripts : it.Value())
940     Вызывает EmitterScripts->CancelCompilation()
944 Вызывает PerPlatformScripts.Empty()
```

<a id="sym-390574"></a>

## FNiagaraScriptStatsViewModel::OnForceRecompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 947 · function

```
void FNiagaraScriptStatsViewModel::OnForceRecompile()
```

AST · строки 947–956

```
949 Вызывает CancelCompilations()
951 Если (auto SystemViewModel = WeakSystemViewModel.Pin())
953   Объявляет — UNiagaraSystem* NiagaraSystem = &SystemViewModel->GetSystem();
954   Вызывает NiagaraSystem->UNiagaraSystem::RequestCompile(true)
```

<a id="sym-390575"></a>

## FNiagaraScriptStatsViewModel::OnSystemCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.cpp, строка 958 · function

```
void FNiagaraScriptStatsViewModel::OnSystemCompiled()
```

AST · строки 958–962

```
960 Вызывает PerPlatformScripts.Empty()
961 Вызывает RefreshView()
```

<a id="sym-390576"></a>

## FNiagaraScriptStatsViewModel::FNiagaraScriptStatsViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 47 · prototype

```
FNiagaraScriptStatsViewModel::FNiagaraScriptStatsViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390557)

<a id="sym-390577"></a>

## FNiagaraScriptStatsViewModel::~FNiagaraScriptStatsViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 48 · prototype

```
FNiagaraScriptStatsViewModel::~FNiagaraScriptStatsViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390558)

<a id="sym-390578"></a>

## FNiagaraScriptStatsViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 50 · prototype

```
void FNiagaraScriptStatsViewModel::Initialize(TWeakPtr<FNiagaraSystemViewModel> WeakSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390559)

<a id="sym-390579"></a>

## FNiagaraScriptStatsViewModel::RefreshView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 51 · prototype

```
void FNiagaraScriptStatsViewModel::RefreshView()
```

[Разбор связанной реализации](symbols-0391.md#sym-390560)

<a id="sym-390580"></a>

## FNiagaraScriptStatsViewModel::GetWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 53 · prototype

```
TSharedPtr<class SWidget> FNiagaraScriptStatsViewModel::GetWidget()
```

[Разбор связанной реализации](symbols-0391.md#sym-390561)

<a id="sym-390581"></a>

## FNiagaraScriptStatsViewModel::GetShaderPlatformDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 55 · function

```
TConstArrayView<FShaderPlatformDetails> FNiagaraScriptStatsViewModel::GetShaderPlatformDetails() const
```

Возвращает результат MakeArrayView с аргументами ShaderPlatforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает MakeArrayView(ShaderPlatforms)
```

<a id="sym-390582"></a>

## FNiagaraScriptStatsViewModel::IsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 57 · prototype

```
bool FNiagaraScriptStatsViewModel::IsEnabled(EShaderPlatform SP) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390562)

<a id="sym-390583"></a>

## FNiagaraScriptStatsViewModel::SetEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 58 · prototype

```
void FNiagaraScriptStatsViewModel::SetEnabled(EShaderPlatform SP,bool bEnabled)
```

[Разбор связанной реализации](symbols-0391.md#sym-390564)

<a id="sym-390584"></a>

## FNiagaraScriptStatsViewModel::GetGridRowIDs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 60 · prototype

```
const TArray<TSharedPtr<FGuid>> * FNiagaraScriptStatsViewModel::GetGridRowIDs() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390566)

<a id="sym-390585"></a>

## FNiagaraScriptStatsViewModel::GetCellDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 62 · prototype

```
FGridCellDetails FNiagaraScriptStatsViewModel::GetCellDetails(const FName & ColumnName,const FGuid & RowID)
```

[Разбор связанной реализации](symbols-0391.md#sym-390567)

<a id="sym-390586"></a>

## FNiagaraScriptStatsViewModel::ColumnNameToShaderPlatform

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 64 · prototype

```
EShaderPlatform FNiagaraScriptStatsViewModel::ColumnNameToShaderPlatform(const FName & ColumnName) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390570)

<a id="sym-390587"></a>

## FNiagaraScriptStatsViewModel::CancelCompilations

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 66 · prototype

```
void FNiagaraScriptStatsViewModel::CancelCompilations()
```

[Разбор связанной реализации](symbols-0391.md#sym-390573)

<a id="sym-390588"></a>

## FNiagaraScriptStatsViewModel::OnForceRecompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 68 · prototype

```
void FNiagaraScriptStatsViewModel::OnForceRecompile()
```

[Разбор связанной реализации](symbols-0391.md#sym-390574)

<a id="sym-390589"></a>

## FNiagaraScriptStatsViewModel::OnSystemCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 70 · prototype

```
void FNiagaraScriptStatsViewModel::OnSystemCompiled()
```

[Разбор связанной реализации](symbols-0391.md#sym-390575)

<a id="sym-390590"></a>

## FNiagaraScriptStatsViewModel::BuildShaderPlatformDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptStatsViewModel.h, строка 73 · prototype

```
void FNiagaraScriptStatsViewModel::BuildShaderPlatformDetails()
```

[Разбор связанной реализации](symbols-0391.md#sym-390571)

<a id="sym-390591"></a>

## FNiagaraScriptViewModel::FNiagaraScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 19 · function

```
FNiagaraScriptViewModel::FNiagaraScriptViewModel(TAttribute<FText> DisplayName,ENiagaraParameterEditMode InParameterEditMode,bool bInIsForDataProcessingOnly)
```

AST · строки 19–36

```
20 Инициализирует — : InputCollectionViewModel(MakeShareable(new FNiagaraScriptInputCollectionViewModel(DisplayName, InParameterEditMode))) , OutputCollectionViewModel(MakeShareable(new FNiagaraScriptOutputCollectionViewModel(InParameterEditMode))) , GraphViewModel(MakeShareable(new FNiagaraScriptGraphViewModel(DisplayName, bInIsForDataProcessingOnly))) , VariableSelection(MakeShareable(new FNiagaraObjectSelection())) , bUpdatingSelectionInternally(false) , LastCompileStatus(ENiagaraScriptCompileStatus::NCS_Unknown) , bIsForDataProcessingOnly(bInIsForDataProcessingOnly)
28 Вызывает InputCollectionViewModel->GetSelection().OnSelectedObjectsChanged().AddRaw(this, &FNiagaraScriptViewModel::InputViewModelSelectionChanged)
29 Вызывает InputCollectionViewModel->OnParameterValueChanged().AddRaw(this, &FNiagaraScriptViewModel::InputParameterValueChanged)
30 Вызывает OutputCollectionViewModel->OnParameterValueChanged().AddRaw(this, &FNiagaraScriptViewModel::OutputParameterValueChanged)
31 Вызывает GraphViewModel->GetNodeSelection()->OnSelectedObjectsChanged().AddRaw(this, &FNiagaraScriptViewModel::GraphViewModelSelectedNodesChanged)
32 Если (bIsForDataProcessingOnly == false)
34   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-390592"></a>

## FNiagaraScriptViewModel::OnVMScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 38 · function

```
void FNiagaraScriptViewModel::OnVMScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

AST · строки 38–66

```
40 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
42   Объявляет — FVersionedNiagaraScript VersionedScript = Scripts[i].Pin();
43   Если (VersionedScript.Script == InScript && InScript->IsStandaloneScript())
45     Если (InScript->GetVMExecutableData().IsValid() == false)
47       Переходит к следующей итерации — continue;
50     Записывает в LastCompileStatus значение InScript->GetVMExecutableData().LastCompileStatus
52     Если (InScript->GetVMExecutableData().LastCompileStatus == ENiagaraScriptCompileStatus::NCS_Error)
54       Объявляет — const FString& ErrorMsg = InScript->GetVMExecutableData().ErrorMsg;
55       Вызывает GraphViewModel->SetErrorTextToolTip(ErrorMsg + "\n(These same errors are also in the log)")
57     Иначе
59       Вызывает GraphViewModel->SetErrorTextToolTip("")
62     Вызывает InputCollectionViewModel->RefreshParameterViewModels()
63     Вызывает OutputCollectionViewModel->RefreshParameterViewModels()
```

<a id="sym-390593"></a>

## FNiagaraScriptViewModel::OnGPUScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 68 · function

```
void FNiagaraScriptViewModel::OnGPUScriptCompiled(UNiagaraScript *,const FGuid &)
```

AST · строки 68–71

```
69 Пустое тело функции.
```

<a id="sym-390594"></a>

## FNiagaraScriptViewModel::IsGraphDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 73 · function

```
bool FNiagaraScriptViewModel::IsGraphDirty(FGuid VersionGuid) const
```

AST · строки 73–88

```
75 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
77   Если (!Scripts[i].Script.IsValid())
79     Переходит к следующей итерации — continue;
82   Если (Scripts[i].Script->IsCompilable() && !Scripts[i].Script->AreScriptAndSourceSynchronized(VersionGuid))
84     Возвращает true
87 Возвращает false
```

<a id="sym-390595"></a>

## FNiagaraScriptViewModel::~FNiagaraScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 91 · function

```
FNiagaraScriptViewModel::~FNiagaraScriptViewModel()
```

AST · строки 91–125

```
93 Вызывает InputCollectionViewModel->GetSelection().OnSelectedObjectsChanged().RemoveAll(this)
94 Вызывает GraphViewModel->GetNodeSelection()->OnSelectedObjectsChanged().RemoveAll(this)
96 Если (Source.IsValid() && Source != nullptr)
98   Объявляет — UNiagaraGraph* Graph = Source->NodeGraph;
99   Если (Graph != nullptr)
101     Вызывает Graph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
105 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
107   Если (Scripts[i].Script.IsValid())
109     Вызывает Scripts[i].Script->OnVMScriptCompiled().RemoveAll(this)
110     Вызывает Scripts[i].Script->OnGPUScriptCompiled().RemoveAll(this)
114 Если (bIsForDataProcessingOnly == false && GEditor != nullptr)
116   Вызывает GEditor->UnregisterForUndo(this)
119 Перебор — for (TNiagaraViewModelManager<UNiagaraScript, FNiagaraScriptViewModel>::Handle RegisteredHandle : RegisteredHandles)
121   Вызывает UnregisterViewModelWithMap(RegisteredHandle)
```

<a id="sym-390596"></a>

## FNiagaraScriptViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 127 · function

```
INiagaraParameterDefinitionsSubscriber * FNiagaraScriptViewModel::GetParameterDefinitionsSubscriber()
```

AST · строки 127–132

```
129 Вызывает checkf(bIsForDataProcessingOnly, TEXT("Tried to get parameter definitions subscriber for scriptviewmodel not being used strictly for data processing! When not for data processing, this must be a standalone or scratch scriptviewmodel!"))
130 Вызывает checkf(Scripts.Num() == 1, TEXT("Tried to get parameter definitions subscriber for scriptviewmodel but there was more than one script!"))
131 Возвращает &Scripts[0]
```

<a id="sym-390597"></a>

## FNiagaraScriptViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 134 · function

```
FText FNiagaraScriptViewModel::GetDisplayName() const
```

Возвращает результат GraphViewModel->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает GraphViewModel->GetDisplayName()
```

<a id="sym-390598"></a>

## FNiagaraScriptViewModel::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 139 · function

```
const TArray<FVersionedNiagaraScriptWeakPtr> & FNiagaraScriptViewModel::GetScripts() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Scripts
```

<a id="sym-390599"></a>

## FNiagaraScriptViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 144 · function

```
void FNiagaraScriptViewModel::SetScripts(UNiagaraScriptSource * InScriptSource,TArray<FVersionedNiagaraScript> & InScripts)
```

AST · строки 144–240

```
147 Если (Source.IsValid())
149   Объявляет — UNiagaraGraph* Graph = Source->NodeGraph;
150   Если (Graph != nullptr)
152     Вызывает Graph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
155 Иначе
157   Записывает в Source значение nullptr
160 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
162   Если (Scripts[i].Script.IsValid())
164     Вызывает Scripts[i].Script->OnVMScriptCompiled().RemoveAll(this)
165     Вызывает Scripts[i].Script->OnGPUScriptCompiled().RemoveAll(this)
169 Перебор — for (TNiagaraViewModelManager<UNiagaraScript, FNiagaraScriptViewModel>::Handle RegisteredHandle : RegisteredHandles)
171   Вызывает UnregisterViewModelWithMap(RegisteredHandle)
173 Вызывает RegisteredHandles.Empty()
175 Вызывает Scripts.Empty()
176 Перебор — for (FVersionedNiagaraScript& VersionedScript : InScripts)
178   Объявляет — int32 i = Scripts.Add(VersionedScript.ToWeakPtr());
179   Вызывает check(VersionedScript.Script->GetSource(VersionedScript.Version) == InScriptSource)
180   Вызывает Scripts[i].Script->OnVMScriptCompiled().AddSP(this, &FNiagaraScriptViewModel::OnVMScriptCompiled)
181   Вызывает Scripts[i].Script->OnGPUScriptCompiled().AddSP(this, &FNiagaraScriptViewModel::OnGPUScriptCompiled)
183 Записывает в Source значение InScriptSource
185 Вызывает InputCollectionViewModel->SetScripts(InScripts)
186 Вызывает OutputCollectionViewModel->SetScripts(InScripts)
187 Вызывает GraphViewModel->SetScriptSource(Source.Get())
190 Записывает в LastCompileStatus значение ENiagaraScriptCompileStatus::NCS_UpToDate
192 Вызывает CompileStatuses.Empty()
193 Вызывает CompileErrors.Empty()
194 Вызывает CompilePaths.Empty()
196 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
198   Объявляет — FString Message;
199   Объявляет — FVersionedNiagaraScript VersionedScript = Scripts[i].Pin();
200   Объявляет — UNiagaraScript* Script = VersionedScript.Script;
201   Вызывает check(Script)
202   Объявляет — ENiagaraScriptCompileStatus ScriptStatus = Script->GetLastCompileStatus();
203   Если (Script->IsCompilable() && Script->GetVMExecutableData().IsValid() && !Script->GetVMExecutableData().ByteCode.HasByteCode())
205     Записывает в Message значение TEXT("Please recompile for full error stack.")
206     Вызывает GraphViewModel->SetErrorTextToolTip(Message)
208   Иначе
210     Если (Script->IsCompilable() && Script->AreScriptAndSourceSynchronized())
212       Записывает в LastCompileStatus значение FNiagaraEditorUtilities::UnionCompileStatus(LastCompileStatus, Script->GetLastCompileStatus())
214     Иначе
214       Если (Script->IsCompilable())
217         Записывает в ScriptStatus значение ENiagaraScriptCompileStatus::NCS_UpToDate
219       Иначе
221         Записывает в LastCompileStatus значение FNiagaraEditorUtilities::UnionCompileStatus(LastCompileStatus, ENiagaraScriptCompileStatus::NCS_Error)
222         Записывает в ScriptStatus значение ENiagaraScriptCompileStatus::NCS_Error
223         Записывает в Message значение TEXT("Please recompile for full error stack.")
224         Вызывает GraphViewModel->SetErrorTextToolTip(Message)
228   Вызывает CompilePaths.Add(Script->GetPathName())
229   Вызывает CompileErrors.Add(Message)
230   Вызывает CompileStatuses.Add(ScriptStatus)
231   Вызывает RegisteredHandles.Add(RegisterViewModelWithMap(Script, this))
234 Вызывает CompileTypes.SetNum(CompileStatuses.Num())
235 Цикл — for (int32 i = 0; i < CompileStatuses.Num(); i++)
237   Записывает в CompileTypes[i].Key значение Scripts[i].Script->GetUsage()
238   Записывает в CompileTypes[i].Value значение Scripts[i].Script->GetUsageId()
```

<a id="sym-390600"></a>

## FNiagaraScriptViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 242 · function

```
void FNiagaraScriptViewModel::SetScripts(FVersionedNiagaraEmitter InEmitter)
```

AST · строки 242–263

```
244 Объявляет — FVersionedNiagaraEmitterData* EmitterData = InEmitter.GetEmitterData();
245 Если (EmitterData == nullptr)
247   Объявляет — TArray<FVersionedNiagaraScript> EmptyScripts;
248   Вызывает SetScripts(nullptr, EmptyScripts)
250 Иначе
252   Объявляет — TArray<UNiagaraScript*> InScripts;
253   Вызывает EmitterData->GetScripts(InScripts)
255   Объявляет — TArray<FVersionedNiagaraScript> EmitterScripts;
256   Перебор — for (UNiagaraScript* Script : InScripts)
258     Записывает в EmitterScripts.AddDefaulted_GetRef().Script значение Script
261   Вызывает SetScripts(Cast<UNiagaraScriptSource>(EmitterData->GraphSource), EmitterScripts)
```

<a id="sym-390601"></a>

## FNiagaraScriptViewModel::SetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 265 · function

```
void FNiagaraScriptViewModel::SetScript(FVersionedNiagaraScript InScript)
```

AST · строки 265–275

```
267 Объявляет — TArray<FVersionedNiagaraScript> InScripts;
268 Объявляет — UNiagaraScriptSource* InSource = nullptr;
269 Если (InScript.Script)
271   Вызывает InScripts.Add(InScript)
272   Записывает в InSource значение Cast<UNiagaraScriptSource>(InScript.Script->GetSource(InScript.Version))
274 Вызывает SetScripts(InSource, InScripts)
```

<a id="sym-390602"></a>

## FNiagaraScriptViewModel::MarkAllDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 277 · function

```
void FNiagaraScriptViewModel::MarkAllDirty(FString Reason)
```

AST · строки 277–287

```
279 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
281   Объявляет — auto VersionedScript = Scripts[i];
282   Если (VersionedScript.Script.IsValid() && VersionedScript.Script->IsCompilable())
284     Вызывает VersionedScript.Script->MarkScriptAndSourceDesynchronized(Reason, VersionedScript.Version)
```

<a id="sym-390603"></a>

## FNiagaraScriptViewModel::GetInputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 289 · function

```
TSharedRef<FNiagaraScriptInputCollectionViewModel> FNiagaraScriptViewModel::GetInputCollectionViewModel()
```

AST · строки 289–292

```
291 Возвращает InputCollectionViewModel
```

<a id="sym-390604"></a>

## FNiagaraScriptViewModel::GetOutputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 295 · function

```
TSharedRef<FNiagaraScriptOutputCollectionViewModel> FNiagaraScriptViewModel::GetOutputCollectionViewModel()
```

AST · строки 295–298

```
297 Возвращает OutputCollectionViewModel
```

<a id="sym-390605"></a>

## FNiagaraScriptViewModel::GetGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 300 · function

```
TSharedRef<FNiagaraScriptGraphViewModel> FNiagaraScriptViewModel::GetGraphViewModel()
```

AST · строки 300–303

```
302 Возвращает GraphViewModel
```

<a id="sym-390606"></a>

## FNiagaraScriptViewModel::GetVariableSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 305 · function

```
TSharedRef<FNiagaraObjectSelection> FNiagaraScriptViewModel::GetVariableSelection()
```

AST · строки 305–308

```
307 Возвращает VariableSelection
```

<a id="sym-390607"></a>

## FNiagaraScriptViewModel::GetStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 310 · function

```
FVersionedNiagaraScript FNiagaraScriptViewModel::GetStandaloneScript()
```

AST · строки 310–321

```
312 Если (Scripts.Num() == 1)
314   Объявляет — FVersionedNiagaraScript ScriptOutput = Scripts[0].Pin();
315   Если (ScriptOutput.Script && ScriptOutput.Script->IsStandaloneScript())
317     Возвращает ScriptOutput
320 Возвращает FVersionedNiagaraScript()
```

<a id="sym-390608"></a>

## FNiagaraScriptViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 323 · function

```
bool FNiagaraScriptViewModel::RenameParameter(const FNiagaraVariable TargetParameter,const FName NewName)
```

AST · строки 323–338

```
325 Вызывает GetStandaloneScript().Script->Modify()
326 Объявляет — UNiagaraGraph* Graph = GetGraphViewModel()->GetGraph();
328 Вызывает Graph->Modify()
329 Если (Graph->RenameParameter(TargetParameter, NewName))
331   Объявляет — UNiagaraScriptVariable* RenamedScriptVar = Graph->GetScriptVariable(NewName);
334   Вызывает FNiagaraParameterDefinitionsUtilities::TrySubscribeScriptVarToDefinitionByName(RenamedScriptVar, this)
337 Возвращает true
```

<a id="sym-390609"></a>

## FNiagaraScriptViewModel::UpdateCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 340 · function

```
void FNiagaraScriptViewModel::UpdateCompileStatus(ENiagaraScriptCompileStatus InAggregateCompileStatus,const FString & InAggregateCompileErrorString,const TArray<ENiagaraScriptCompileStatus> & InCompileStatuses,const TArray<FString> & InCompileErrors,const TArray<FString> & InCompilePaths,const TArray<UNiagaraScript * > & InCompileSources)
```

AST · строки 340–371

```
344 Если (Source.IsValid() && Source != nullptr)
346   Записывает в CompileStatuses значение InCompileStatuses
347   Записывает в CompileErrors значение InCompileErrors
348   Записывает в CompilePaths значение InCompilePaths
350   Вызывает CompileTypes.SetNum(CompileStatuses.Num())
351   Цикл — for (int32 i = 0; i < CompileStatuses.Num(); i++)
353     Записывает в CompileTypes[i].Key значение InCompileSources[i]->GetUsage()
354     Записывает в CompileTypes[i].Value значение InCompileSources[i]->GetUsageId()
357   Записывает в LastCompileStatus значение InAggregateCompileStatus
359   Если (LastCompileStatus == ENiagaraScriptCompileStatus::NCS_Error)
361     Вызывает GraphViewModel->SetErrorTextToolTip(InAggregateCompileErrorString + "\n(These same errors are also in the log)")
363   Иначе
365     Вызывает GraphViewModel->SetErrorTextToolTip("")
368   Вызывает InputCollectionViewModel->RefreshParameterViewModels()
369   Вызывает OutputCollectionViewModel->RefreshParameterViewModels()
```

<a id="sym-390610"></a>

## FNiagaraScriptViewModel::GetScriptCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 373 · function

```
ENiagaraScriptCompileStatus FNiagaraScriptViewModel::GetScriptCompileStatus(ENiagaraScriptUsage InUsage,FGuid InUsageId) const
```

AST · строки 373–384

```
375 Объявляет — ENiagaraScriptCompileStatus Status = ENiagaraScriptCompileStatus::NCS_Unknown;
376 Цикл — for (int32 i = 0; i < CompileTypes.Num(); i++)
378   Если (UNiagaraScript::IsEquivalentUsage(CompileTypes[i].Key, InUsage) && CompileTypes[i].Value == InUsageId)
380     Возвращает CompileStatuses[i]
383 Возвращает Status
```

<a id="sym-390611"></a>

## FNiagaraScriptViewModel::GetScriptErrors

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 386 · function

```
FText FNiagaraScriptViewModel::GetScriptErrors(ENiagaraScriptUsage InUsage,FGuid InUsageId) const
```

AST · строки 386–397

```
388 Объявляет — FText Text = FText::GetEmpty();
389 Цикл — for (int32 i = 0; i < CompileTypes.Num(); i++)
391   Если (UNiagaraScript::IsEquivalentUsage(CompileTypes[i].Key, InUsage) && CompileTypes[i].Value == InUsageId)
393     Возвращает FText::FromString(CompileErrors[i])
396 Возвращает Text
```

<a id="sym-390612"></a>

## FNiagaraScriptViewModel::GetContainerScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 399 · function

```
UNiagaraScript * FNiagaraScriptViewModel::GetContainerScript(ENiagaraScriptUsage InUsage,FGuid InUsageId)
```

AST · строки 399–409

```
401 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
403   Если (Scripts[i].Script->ContainsUsage(InUsage) && Scripts[i].Script->GetUsageId() == InUsageId)
405     Возвращает Scripts[i].Script.Get()
408 Возвращает nullptr
```

<a id="sym-390613"></a>

## FNiagaraScriptViewModel::GetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 411 · function

```
UNiagaraScript * FNiagaraScriptViewModel::GetScript(ENiagaraScriptUsage InUsage,FGuid InUsageId)
```

AST · строки 411–421

```
413 Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
415   Если (Scripts[i].Script->IsEquivalentUsage(InUsage) && Scripts[i].Script->GetUsageId() == InUsageId)
417     Возвращает Scripts[i].Script.Get()
420 Возвращает nullptr
```

<a id="sym-390614"></a>

## FNiagaraScriptViewModel::CompileStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 423 · function

```
void FNiagaraScriptViewModel::CompileStandaloneScript(bool bForceCompile)
```

AST · строки 423–446

```
425 Если (Source.IsValid() && Scripts.Num() == 1 && Scripts[0].Script.IsValid())
427   Объявляет — FVersionedNiagaraScriptWeakPtr VersionedScript = Scripts[0];
428   Если (VersionedScript.Script->IsStandaloneScript() && VersionedScript.Script->IsCompilable())
430     Вызывает VersionedScript.SynchronizeWithParameterDefinitions()
431     Вызывает VersionedScript.Script->RequestCompile(VersionedScript.Version, bForceCompile)
433   Иначе
433     Если (!VersionedScript.Script->IsCompilable())
437     Иначе
439       Вызывает ensure(0)
442 Иначе
444   Вызывает ensure(0)
```

<a id="sym-390615"></a>

## FNiagaraScriptViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 449 · function

```
ENiagaraScriptCompileStatus FNiagaraScriptViewModel::GetLatestCompileStatus(FGuid VersionGuid)
```

AST · строки 449–456

```
451 Если (GraphViewModel->GetGraph() && IsGraphDirty(VersionGuid))
453   Возвращает ENiagaraScriptCompileStatus::NCS_Dirty
455 Возвращает LastCompileStatus
```

<a id="sym-390616"></a>

## FNiagaraScriptViewModel::RefreshNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 458 · function

```
void FNiagaraScriptViewModel::RefreshNodes()
```

AST · строки 458–479

```
460 Если (GraphViewModel->GetGraph())
462   Объявляет — TArray<UNiagaraNode*> NiagaraNodes;
463   Вызывает GraphViewModel->GetGraph()->GetNodesOfClass<UNiagaraNode>(NiagaraNodes)
464   Перебор — for (UNiagaraNode* NiagaraNode : NiagaraNodes)
466     Если (NiagaraNode->RefreshFromExternalChanges())
468       Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
470         Объявляет — auto VersionedScript = Scripts[i];
471         Если (VersionedScript.Script.IsValid() && VersionedScript.Script->IsCompilable())
473           Вызывает VersionedScript.Script->MarkScriptAndSourceDesynchronized(TEXT("Nodes manually refreshed"), VersionedScript.Version)
```

<a id="sym-390617"></a>

## FNiagaraScriptViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 481 · function

```
void FNiagaraScriptViewModel::PostUndo(bool bSuccess)
```

AST · строки 481–485

```
483 Вызывает InputCollectionViewModel->RefreshParameterViewModels()
484 Вызывает OutputCollectionViewModel->RefreshParameterViewModels()
```

<a id="sym-390618"></a>

## FNiagaraScriptViewModel::GraphViewModelSelectedNodesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 487 · function

```
void FNiagaraScriptViewModel::GraphViewModelSelectedNodesChanged()
```

AST · строки 487–516

```
489 Если (bUpdatingSelectionInternally == false)
491   Записывает в bUpdatingSelectionInternally значение true
493   Объявляет — TSet<FName> SelectedInputIds;
494   Перебор — for (UObject* SelectedObject : GraphViewModel->GetNodeSelection()->GetSelectedObjectsResolved())
496     Объявляет — UNiagaraNodeInput* InputNode = Cast<UNiagaraNodeInput>(SelectedObject);
497     Если (InputNode != nullptr)
499       Вызывает SelectedInputIds.Add(InputNode->Input.GetName())
503   Объявляет — TSet<TSharedRef<INiagaraParameterViewModel>> ParametersToSelect;
504   Перебор — for (TSharedRef<INiagaraParameterViewModel> Parameter : InputCollectionViewModel->GetParameters())
506     Если (SelectedInputIds.Contains(Parameter->GetName()))
508       Вызывает ParametersToSelect.Add(Parameter)
512   Вызывает InputCollectionViewModel->GetSelection().SetSelectedObjects(ParametersToSelect)
514   Записывает в bUpdatingSelectionInternally значение false
```

<a id="sym-390619"></a>

## FNiagaraScriptViewModel::InputViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 518 · function

```
void FNiagaraScriptViewModel::InputViewModelSelectionChanged()
```

AST · строки 518–548

```
520 Если (bUpdatingSelectionInternally == false)
522   Записывает в bUpdatingSelectionInternally значение true
524   Объявляет — TSet<FName> SelectedInputIds;
525   Перебор — for (TSharedRef<INiagaraParameterViewModel> SelectedParameter : InputCollectionViewModel->GetSelection().GetSelectedObjects())
527     Вызывает SelectedInputIds.Add(SelectedParameter->GetName())
530   Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
531   Если (GraphViewModel->GetGraph())
533     Вызывает GraphViewModel->GetGraph()->GetNodesOfClass(InputNodes)
535   Объявляет — TSet<UObject*> NodesToSelect;
536   Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
538     Если (SelectedInputIds.Contains(InputNode->Input.GetName()))
540       Вызывает NodesToSelect.Add(InputNode)
544   Вызывает GraphViewModel->GetNodeSelection()->SetSelectedObjects(NodesToSelect)
546   Записывает в bUpdatingSelectionInternally значение false
```

<a id="sym-390620"></a>

## FNiagaraScriptViewModel::InputParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 550 · function

```
void FNiagaraScriptViewModel::InputParameterValueChanged(TConstArrayView<FName> ParameterName)
```

AST · строки 550–553

```
552 Вызывает MarkAllDirty(TEXT("Input parameter value changed"))
```

<a id="sym-390621"></a>

## FNiagaraScriptViewModel::OutputParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraScriptViewModel.cpp, строка 555 · function

```
void FNiagaraScriptViewModel::OutputParameterValueChanged(TConstArrayView<FName> ParameterName)
```

AST · строки 555–558

```
557 Вызывает MarkAllDirty(TEXT("Output parameter value changed"))
```

<a id="sym-390622"></a>

## NiagaraSimCacheViewModelPrivate::FindComponentFilteredState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 30 · function

```
TOptional<bool> NiagaraSimCacheViewModelPrivate::FindComponentFilteredState(FName ComponentName,TArray<FNiagaraSimCacheViewModel::FComponentInfo> Components)
```

AST · строки 30–40

```
32 Перебор — for (const FNiagaraSimCacheViewModel::FComponentInfo& Component : Components)
34   Если (Component.Name == ComponentName)
36     Возвращает Component.bIsFiltered
39 Возвращает {}
```

<a id="sym-390623"></a>

## NiagaraSimCacheViewModelPrivate::TraverseStructItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 42 · function

```
void NiagaraSimCacheViewModelPrivate::TraverseStructItems(const FString & StructPath,const FNiagaraTypeDefinition & StructTypeDef,const TFunction<void (const FString &,const FNiagaraTypeDefinition &)> & ItemCallback)
```

AST · строки 42–75

```
44 Объявляет — UScriptStruct* Struct = StructTypeDef.GetScriptStruct();
45 Если (Struct == nullptr)
47   Завершает вызов без значения
50 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
52   Объявляет — const FProperty* Property = *PropertyIt;
53   Объявляет — const FString PropertyPath = StructPath + "." + Property->GetName();
55   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
57     Если (UScriptStruct* FriendlyStruct = FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(StructProperty->Struct, ENiagaraStructConversion::Simulation))
59       Вызывает TraverseStructItems(PropertyPath, FNiagaraTypeDefinition(FriendlyStruct), ItemCallback)
62   Если (Property->IsA(FIntProperty::StaticClass()))
64     Вызывает ItemCallback(PropertyPath, FNiagaraTypeDefinition::GetIntDef())
66   Иначе
66     Если (Property->IsA(FFloatProperty::StaticClass()))
68       Вызывает ItemCallback(PropertyPath, FNiagaraTypeDefinition::GetFloatDef())
70     Иначе
70       Если (Property->IsA(FBoolProperty::StaticClass()))
72         Вызывает ItemCallback(PropertyPath, FNiagaraTypeDefinition::GetBoolDef())
```

<a id="sym-390624"></a>

## NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTreeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 79 · function

```
void NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTreeInternal(TWeakPtr<SNiagaraSimCacheTreeView> WeakOwnerTreeView,TArray<TSharedRef<FNiagaraSimCacheTreeItem>> & ComponentTreeItems,FString ComponentPath,const FNiagaraTypeDefinition ComponentType)
```

AST · строки 79–122

```
81 Объявляет — TSharedPtr<FNiagaraSimCacheTreeItem> ParentItem = ComponentTreeItems[0];
83 Объявляет — FString CurrentPath;
85 Объявляет — TArray<FString> ComponentPathParts;
86 Вызывает ComponentPath.ParseIntoArray(ComponentPathParts, TEXT("."))
88 Цикл — for (int32 i = 0; i < ComponentPathParts.Num(); ++i)
90   Объявляет — const FString PathPart = ComponentPathParts[i];
91   Если (CurrentPath.Len() > 0)
93     Вызывает CurrentPath.AppendChar('.')
95   Вызывает CurrentPath.Append(PathPart)
97   Объявляет — TSharedRef<FNiagaraSimCacheTreeItem>* CurrentPathItem = ComponentTreeItems.FindByPredicate( [&CurrentPath](const TSharedPtr<FNiagaraSimCacheTreeItem>& Item) { return Item->GetFilterName() == CurrentPath; } );
104   Если (CurrentPathItem == nullptr)
106     Объявляет — TSharedRef<FNiagaraSimCacheComponentTreeItem> NewItem = MakeShared<FNiagaraSimCacheComponentTreeItem>(WeakOwnerTreeView);
107     Вызывает NewItem->SetDisplayName(FText::FromString(PathPart))
108     Вызывает NewItem->SetFilterName(CurrentPath)
110     Объявляет — const bool bIsLastPart = i == ComponentPathParts.Num() - 1;
111     Если (bIsLastPart)
113       Записывает в NewItem->TypeDef значение ComponentType
116     Вызывает ComponentTreeItems.Emplace(NewItem)
117     Записывает в CurrentPathItem значение &ComponentTreeItems.Last()
119   Вызывает ParentItem->AddChild(*CurrentPathItem)
120   Записывает в ParentItem значение *CurrentPathItem
```

<a id="sym-390625"></a>

## NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTreeInternal::__anondf6aec330102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 99 · function

```
NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTreeInternal::__anondf6aec330102(const TSharedPtr<FNiagaraSimCacheTreeItem>& Item)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&CurrentPath]
100 Возвращает Item->GetFilterName() == CurrentPath
```

<a id="sym-390626"></a>

## NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 124 · function

```
void NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTree(TWeakPtr<SNiagaraSimCacheTreeView> WeakOwnerTreeView,TArray<TSharedRef<FNiagaraSimCacheTreeItem>> & ComponentTreeItems,const FNiagaraSimCacheVariable & Variable)
```

AST · строки 124–141

```
126 Объявляет — const FNiagaraTypeDefinition VariableTypeDef = Variable.Variable.GetType();
127 Объявляет — const FString VariableName = Variable.Variable.GetName().ToString();
129 Вызывает AddItemToTreeInternal(WeakOwnerTreeView, ComponentTreeItems, VariableName, VariableTypeDef)
130 Если (!VariableTypeDef.IsEnum() && !FNiagaraTypeDefinition::IsScalarDefinition(VariableTypeDef))
132   Вызывает TraverseStructItems( VariableName, VariableTypeDef, [&WeakOwnerTreeView, &ComponentTreeItems](const FString& StructPath, const FNiagaraTypeDefinition& StructTypeDef) { AddItemToTreeInternal(WeakOwnerTreeView, ComponentTreeItems, StructPath, StructTypeDef); } )
```

<a id="sym-390627"></a>

## NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTree::__anondf6aec330202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 136 · function

```
NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTree::__anondf6aec330202(const FString& StructPath, const FNiagaraTypeDefinition& StructTypeDef)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&WeakOwnerTreeView, &ComponentTreeItems]
137 Вызывает AddItemToTreeInternal(WeakOwnerTreeView, ComponentTreeItems, StructPath, StructTypeDef)
```

<a id="sym-390628"></a>

## NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTreeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 146 · function

```
TSharedRef<FNiagaraSimCacheTreeItem> NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTreeInternal(TWeakPtr<SNiagaraSimCacheTreeView> WeakOwnerTreeView,const TArray<TSharedRef<FNiagaraSimCacheTreeItem>> & ComponentTreeItems,FString ComponentPath,const FNiagaraTypeDefinition ComponentType)
```

AST · строки 146–166

```
148 Объявляет — TSharedPtr<FNiagaraSimCacheTreeItem> ParentItem = ComponentTreeItems.Last();
150 Объявляет — TSharedRef<FNiagaraSimCacheComponentTreeItem> NewItem = MakeShared<FNiagaraSimCacheComponentTreeItem>(WeakOwnerTreeView);
151 Вызывает NewItem->SetFilterName(ComponentPath)
152 Записывает в NewItem->TypeDef значение ComponentType
154 Если (ComponentTreeItems.Num() > 1)
156   Объявляет — const FString DisplayPath = ComponentPath.Mid(ParentItem->GetFilterName().Len() + 1);
157   Вызывает NewItem->SetDisplayName(FText::FromString(DisplayPath))
159 Иначе
161   Вызывает NewItem->SetDisplayName(FText::FromString(ComponentPath))
164 Вызывает ParentItem->AddChild(NewItem)
165 Возвращает NewItem
```

<a id="sym-390629"></a>

## NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 168 · function

```
void NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTree(TWeakPtr<SNiagaraSimCacheTreeView> WeakOwnerTreeView,TArray<TSharedRef<FNiagaraSimCacheTreeItem>> & ComponentTreeItems,const FNiagaraSimCacheVariable & Variable)
```

AST · строки 168–187

```
170 Объявляет — const FNiagaraTypeDefinition VariableTypeDef = Variable.Variable.GetType();
171 Объявляет — const FString VariableName = Variable.Variable.GetName().ToString();
173 Объявляет — TSharedRef<FNiagaraSimCacheTreeItem> ParentItem = AddItemToTreeInternal(WeakOwnerTreeView, ComponentTreeItems, VariableName, VariableTypeDef);
174 Если (!VariableTypeDef.IsEnum() && !FNiagaraTypeDefinition::IsScalarDefinition(VariableTypeDef))
176   Вызывает ComponentTreeItems.Add(ParentItem)
177   Вызывает TraverseStructItems( VariableName, VariableTypeDef, [&WeakOwnerTreeView, &ComponentTreeItems, &ParentItem](const FString& StructPath, const FNiagaraTypeDefinition& StructTypeDef) { AddItemToTreeInternal(WeakOwnerTreeView, ComponentTreeItems, StructPath, StructTypeDef); } )
185   Вызывает ComponentTreeItems.Pop()
```

<a id="sym-390630"></a>

## NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTree::__anondf6aec330302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 181 · function

```
NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTree::__anondf6aec330302(const FString& StructPath, const FNiagaraTypeDefinition& StructTypeDef)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [&WeakOwnerTreeView, &ComponentTreeItems, &ParentItem]
182 Вызывает AddItemToTreeInternal(WeakOwnerTreeView, ComponentTreeItems, StructPath, StructTypeDef)
```

<a id="sym-390631"></a>

## FNiagaraSimCacheViewModel::FNiagaraSimCacheViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 192 · function

```
FNiagaraSimCacheViewModel::FNiagaraSimCacheViewModel()
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-390632"></a>

## FNiagaraSimCacheViewModel::~FNiagaraSimCacheViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 196 · function

```
FNiagaraSimCacheViewModel::~FNiagaraSimCacheViewModel()
```

AST · строки 196–202

```
198 Вызывает UNiagaraSimCache::OnCacheEndWrite.RemoveAll(this)
199 Записывает в bDelegatesAdded значение false
200 Записывает в SimCache значение nullptr
201 Записывает в PreviewComponent значение nullptr
```

<a id="sym-390633"></a>

## FNiagaraSimCacheViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 204 · function

```
void FNiagaraSimCacheViewModel::Initialize(TWeakObjectPtr<UNiagaraSimCache> InSimCache)
```

AST · строки 204–223

```
206 Если (bDelegatesAdded == false)
208   Записывает в bDelegatesAdded значение true
209   Вызывает UNiagaraSimCache::OnCacheEndWrite.AddSP(this, &FNiagaraSimCacheViewModel::OnCacheModified)
212 Если (InSimCache.IsValid())
214   Записывает в SimCache значение InSimCache.Get()
217 Вызывает UpdateComponentInfos()
218 Вызывает UpdateCachedFrame()
219 Вызывает SetupPreviewComponentAndInstance()
221 Вызывает OnSimCacheChangedDelegate.Broadcast()
222 Вызывает OnViewDataChangedDelegate.Broadcast(true)
```

<a id="sym-390634"></a>

## FNiagaraSimCacheViewModel::SetupPreviewComponentAndInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 225 · function

```
void FNiagaraSimCacheViewModel::SetupPreviewComponentAndInstance()
```

AST · строки 225–244

```
227 Объявляет — UNiagaraSystem* System = SimCache ? SimCache->GetSystem(true) : nullptr;
229 Если (SimCache && System)
231   Записывает в PreviewComponent значение NewObject<UNiagaraComponent>(GetTransientPackage(), NAME_None, RF_Transient)
232   Записывает в PreviewComponent->CastShadow значение 1
233   Записывает в PreviewComponent->bCastDynamicShadow значение 1
234   Вызывает PreviewComponent->SetAllowScalability(false)
235   Вызывает PreviewComponent->SetAsset(System)
236   Вызывает PreviewComponent->SetForceSolo(true)
237   Вызывает PreviewComponent->SetAgeUpdateMode(ENiagaraAgeUpdateMode::DesiredAge)
238   Вызывает PreviewComponent->SetCanRenderWhileSeeking(false)
239   Вызывает PreviewComponent->Activate(true)
240   Вызывает PreviewComponent->SetSimCache(SimCache)
241   Вызывает PreviewComponent->SetRelativeLocation(FVector::ZeroVector)
242   Вызывает PreviewComponent->SetDesiredAge(SimCache->GetStartSeconds())
```

<a id="sym-390635"></a>

## FNiagaraSimCacheViewModel::GetMutableSelectedComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 246 · function

```
TArrayView<FNiagaraSimCacheViewModel::FComponentInfo> FNiagaraSimCacheViewModel::GetMutableSelectedComponentInfos()
```

AST · строки 246–260

```
248 Если (SelectionMode == ESelectionMode::SystemInstance)
250   Возвращает SystemComponentInfos
252 Иначе
252   Если (SelectionMode == ESelectionMode::Emitter)
254     Если (TArray<FComponentInfo>* ComponentInfos = EmitterComponentInfos.Find(SelectedEmitterName))
256       Возвращает *ComponentInfos
259 Возвращает MakeArrayView<FComponentInfo>(nullptr, 0)
```

<a id="sym-390636"></a>

## FNiagaraSimCacheViewModel::GetSelectedComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 262 · function

```
TConstArrayView<FNiagaraSimCacheViewModel::FComponentInfo> FNiagaraSimCacheViewModel::GetSelectedComponentInfos() const
```

AST · строки 262–265

```
264 Возвращает const_cast<FNiagaraSimCacheViewModel*>(this)->GetMutableSelectedComponentInfos()
```

<a id="sym-390637"></a>

## FNiagaraSimCacheViewModel::GetComponentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 267 · function

```
FText FNiagaraSimCacheViewModel::GetComponentText(const FName ComponentName,const int32 InstanceIndex) const
```

AST · строки 267–304

```
269 Объявляет — const FComponentInfo* ComponentInfo = GetSelectedComponentInfos().FindByPredicate([ComponentName](const FComponentInfo& FoundInfo) { return FoundInfo.Name == ComponentName; });
271 Если (ComponentInfo)
273   Если (InstanceIndex >= 0 && InstanceIndex < NumInstances)
275     Если (ComponentInfo->bIsFloat)
277       Объявляет — const float Value = FloatComponents[(ComponentInfo->ComponentOffset * NumInstances) + InstanceIndex];
278       Возвращает FText::AsNumber(Value)
280     Иначе
280       Если (ComponentInfo->bIsHalf)
282         Объявляет — const FFloat16 Value = HalfComponents[(ComponentInfo->ComponentOffset * NumInstances) + InstanceIndex];
283         Возвращает FText::AsNumber(Value.GetFloat())
285       Иначе
285         Если (ComponentInfo->bIsInt32)
287           Объявляет — const int32 Value = Int32Components[(ComponentInfo->ComponentOffset * NumInstances) + InstanceIndex];
288           Если (ComponentInfo->bShowAsBool)
290             Возвращает Value == 0 ? LOCTEXT("False", "False") : LOCTEXT("True", "True")
292           Иначе
292             Если (ComponentInfo->Enum != nullptr)
294               Возвращает ComponentInfo->Enum->GetDisplayNameTextByValue(Value)
296             Иначе
298               Возвращает FText::AsNumber(Value)
303 Возвращает LOCTEXT("Error", "Error")
```

<a id="sym-390638"></a>

## FNiagaraSimCacheViewModel::GetComponentText::__anondf6aec330402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 269 · function

```
FNiagaraSimCacheViewModel::GetComponentText::__anondf6aec330402(const FComponentInfo& FoundInfo)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [ComponentName]
269 Возвращает FoundInfo.Name == ComponentName
```

<a id="sym-390639"></a>

## FNiagaraSimCacheViewModel::CompareComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 306 · function

```
bool FNiagaraSimCacheViewModel::CompareComponent(int32 ComponentIndex,int32 LhsInstance,int32 RhsInstance,bool bAscending) const
```

AST · строки 306–355

```
308 Объявляет — bool bResult = bAscending ? LhsInstance < RhsInstance : LhsInstance > RhsInstance;
310 Объявляет — TConstArrayView<FNiagaraSimCacheViewModel::FComponentInfo> ComponentInfos = GetSelectedComponentInfos();
311 Если (ComponentInfos.IsValidIndex(ComponentIndex) && LhsInstance >= 0 && LhsInstance < NumInstances && RhsInstance >= 0 && RhsInstance < NumInstances)
313   Объявляет — const FComponentInfo* ComponentInfo = &ComponentInfos[ComponentIndex];
314   Если (ComponentInfo->bIsFloat)
316     Объявляет — const float LhsValue = FloatComponents[(ComponentInfo->ComponentOffset * NumInstances) + LhsInstance];
317     Объявляет — const float RhsValue = FloatComponents[(ComponentInfo->ComponentOffset * NumInstances) + RhsInstance];
318     Если ( LhsValue != RhsValue )
320       Записывает в bResult значение bAscending ? LhsValue < RhsValue : LhsValue > RhsValue
323   Иначе
323     Если (ComponentInfo->bIsHalf)
325       Объявляет — const float LhsValue = HalfComponents[(ComponentInfo->ComponentOffset * NumInstances) + LhsInstance].GetFloat();
326       Объявляет — const float RhsValue = HalfComponents[(ComponentInfo->ComponentOffset * NumInstances) + RhsInstance].GetFloat();
327       Если (LhsValue != RhsValue)
329         Записывает в bResult значение bAscending ? LhsValue < RhsValue : LhsValue > RhsValue
332     Иначе
332       Если (ComponentInfo->bIsInt32)
334         Объявляет — const int32 LhsValue = Int32Components[(ComponentInfo->ComponentOffset * NumInstances) + LhsInstance];
335         Объявляет — const int32 RhsValue = Int32Components[(ComponentInfo->ComponentOffset * NumInstances) + RhsInstance];
336         Если (ComponentInfo->bShowAsBool)
338           Объявляет — const int32 bLhsValue = LhsValue != 0;
339           Объявляет — const int32 bRhsValue = RhsValue != 0;
340           Если (bLhsValue != bRhsValue)
342             Записывает в bResult значение bAscending ? bLhsValue < bRhsValue : bLhsValue > bRhsValue
345         Иначе
347           Если (LhsValue != RhsValue)
349             Записывает в bResult значение bAscending ? LhsValue < RhsValue : LhsValue > RhsValue
354 Возвращает bResult
```

<a id="sym-390640"></a>

## FNiagaraSimCacheViewModel::GetNumFrames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 357 · function

```
int32 FNiagaraSimCacheViewModel::GetNumFrames() const
```

AST · строки 357–361

```
360 Возвращает SimCache ? SimCache->GetNumFrames() : 0
```

<a id="sym-390641"></a>

## FNiagaraSimCacheViewModel::SetFrameIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 363 · function

```
void FNiagaraSimCacheViewModel::SetFrameIndex(const int32 InFrameIndex)
```

AST · строки 363–380

```
365 Записывает в FrameIndex значение InFrameIndex
366 Вызывает UpdateCachedFrame()
367 Если (PreviewComponent && SimCache)
369   Объявляет — const float Duration = SimCache->GetDurationSeconds();
370   Объявляет — const int NumFrames = SimCache->GetNumFrames();
371   Объявляет — const float StartSeconds = SimCache->GetStartSeconds();
373   Объявляет — const float NormalizedFrame = FMath::Clamp( NumFrames == 0 ? 0.0f : float(InFrameIndex) / float(NumFrames - 1), 0.0f, 1.0f );
374   Объявляет — const float DesiredAge = FMath::Clamp(StartSeconds + (Duration * NormalizedFrame), StartSeconds, StartSeconds + Duration);
376   Вызывает PreviewComponent->Activate()
377   Вызывает PreviewComponent->SetDesiredAge(DesiredAge)
379 Вызывает OnViewDataChangedDelegate.Broadcast(false)
```

<a id="sym-390642"></a>

## FNiagaraSimCacheViewModel::GetSelectedText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 382 · function

```
FText FNiagaraSimCacheViewModel::GetSelectedText() const
```

AST · строки 382–414

```
384 Если (SimCache && SimCache->IsCacheValid())
386   Выбор ветви — switch (SelectionMode)
388     Ветка ESelectionMode::SystemInstance
389       Возвращает LOCTEXT("SystemInstance", "System Instance")
391     Ветка ESelectionMode::Emitter
392       Возвращает FText::FromName(SelectedEmitterName)
394     Ветка ESelectionMode::DataInterface
395       Если ( SelectedDataInterface.IsValid() )
398         Объявляет — constexpr int32 MaxStringLength = 32;
399         Объявляет — FString DataInterfaceName = SelectedDataInterface.GetName().ToString();
400         Если (DataInterfaceName.Len() > MaxStringLength)
402           Вызывает DataInterfaceName.RightChopInline(DataInterfaceName.Len() - MaxStringLength, EAllowShrinking::No)
403           Вызывает DataInterfaceName.InsertAt(0, TEXT("..."))
405         Возвращает FText::FromString(DataInterfaceName)
407       Выходит из ближайшего цикла или switch — break;
409     Ветка ESelectionMode::DebugData
410       Возвращает LOCTEXT("DebugData", "Debug Data")
413 Возвращает FText()
```

<a id="sym-390643"></a>

## FNiagaraSimCacheViewModel::GetSelectedDataInterfaceStorage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 416 · function

```
const UObject * FNiagaraSimCacheViewModel::GetSelectedDataInterfaceStorage() const
```

AST · строки 416–423

```
418 Если (SelectionMode == ESelectionMode::DataInterface && SimCache)
420   Возвращает SimCache->GetDataInterfaceStorageObject(SelectedDataInterface)
422 Возвращает nullptr
```

<a id="sym-390644"></a>

## FNiagaraSimCacheViewModel::SetSelectedSystemInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 425 · function

```
void FNiagaraSimCacheViewModel::SetSelectedSystemInstance()
```

AST · строки 425–432

```
427 Записывает в SelectionMode значение ESelectionMode::SystemInstance
428 Записывает в SelectedEmitterName значение NAME_None
429 Записывает в SelectedDataInterface значение FNiagaraVariableBase()
431 Вызывает RefreshFromSelectionChanged()
```

<a id="sym-390645"></a>

## FNiagaraSimCacheViewModel::SetSelectedEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 434 · function

```
void FNiagaraSimCacheViewModel::SetSelectedEmitter(FName EmitterName)
```

AST · строки 434–441

```
436 Записывает в SelectionMode значение ESelectionMode::Emitter
437 Записывает в SelectedEmitterName значение EmitterName
438 Записывает в SelectedDataInterface значение FNiagaraVariableBase()
440 Вызывает RefreshFromSelectionChanged()
```

<a id="sym-390646"></a>

## FNiagaraSimCacheViewModel::SetSelectedDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 443 · function

```
void FNiagaraSimCacheViewModel::SetSelectedDataInterface(FNiagaraVariableBase DIVariable)
```

AST · строки 443–450

```
445 Записывает в SelectionMode значение ESelectionMode::DataInterface
446 Записывает в SelectedEmitterName значение NAME_None
447 Записывает в SelectedDataInterface значение DIVariable
449 Вызывает RefreshFromSelectionChanged()
```

<a id="sym-390647"></a>

## FNiagaraSimCacheViewModel::SetSelectedDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 452 · function

```
void FNiagaraSimCacheViewModel::SetSelectedDebugData()
```

AST · строки 452–459

```
454 Записывает в SelectionMode значение ESelectionMode::DebugData
455 Записывает в SelectedEmitterName значение NAME_None
456 Записывает в SelectedDataInterface значение FNiagaraVariableBase()
458 Вызывает RefreshFromSelectionChanged()
```

<a id="sym-390648"></a>

## FNiagaraSimCacheViewModel::IsComponentFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 461 · function

```
bool FNiagaraSimCacheViewModel::IsComponentFilterActive() const
```

AST · строки 461–464

```
463 Возвращает SelectionMode == ESelectionMode::SystemInstance || SelectionMode == ESelectionMode::Emitter
```

<a id="sym-390649"></a>

## FNiagaraSimCacheViewModel::IsComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 466 · function

```
bool FNiagaraSimCacheViewModel::IsComponentFiltered(FName ComponentName) const
```

AST · строки 466–476

```
468 Перебор — for (const FComponentInfo& ComponentInfo : GetSelectedComponentInfos())
470   Если (ComponentInfo.Name == ComponentName)
472     Возвращает ComponentInfo.bIsFiltered
475 Возвращает false
```

<a id="sym-390650"></a>

## FNiagaraSimCacheViewModel::IsComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 478 · function

```
bool FNiagaraSimCacheViewModel::IsComponentFiltered(const FString & ComponentNameString) const
```

AST · строки 478–481

```
480 Возвращает IsComponentFiltered(FName(*ComponentNameString))
```

<a id="sym-390651"></a>

## FNiagaraSimCacheViewModel::SetComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 483 · function

```
void FNiagaraSimCacheViewModel::SetComponentFiltered(const FString & ComponentNameString,bool bFiltered)
```

AST · строки 483–495

```
485 Объявляет — const FName ComponentName(*ComponentNameString);
486 Перебор — for (FComponentInfo& ComponentInfo : GetMutableSelectedComponentInfos())
488   Если (ComponentInfo.Name == ComponentName)
490     Записывает в ComponentInfo.bIsFiltered значение bFiltered
491     Вызывает OnViewDataChangedDelegate.Broadcast(true)
492     Завершает вызов без значения
```

<a id="sym-390652"></a>

## FNiagaraSimCacheViewModel::ToggleComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 497 · function

```
void FNiagaraSimCacheViewModel::ToggleComponentFiltered(const FString & ComponentNameString)
```

AST · строки 497–509

```
499 Объявляет — const FName ComponentName(*ComponentNameString);
500 Перебор — for (FComponentInfo& ComponentInfo : GetMutableSelectedComponentInfos())
502   Если (ComponentInfo.Name == ComponentName)
504     Записывает в ComponentInfo.bIsFiltered значение !ComponentInfo.bIsFiltered
505     Вызывает OnViewDataChangedDelegate.Broadcast(true)
506     Завершает вызов без значения
```

<a id="sym-390653"></a>

## FNiagaraSimCacheViewModel::SetAllComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 511 · function

```
void FNiagaraSimCacheViewModel::SetAllComponentFiltered(bool bFiltered)
```

AST · строки 511–518

```
513 Перебор — for (FComponentInfo& ComponentInfo : GetMutableSelectedComponentInfos())
515   Записывает в ComponentInfo.bIsFiltered значение bFiltered
517 Вызывает OnViewDataChangedDelegate.Broadcast(true)
```

<a id="sym-390654"></a>

## FNiagaraSimCacheViewModel::RefreshSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 520 · function

```
void FNiagaraSimCacheViewModel::RefreshSelection()
```

AST · строки 520–554

```
522 Объявляет — bool bSelectionValid = false;
523 Если (SimCache && SimCache->IsCacheValid())
525   Выбор ветви — switch (SelectionMode)
527     Ветка ESelectionMode::SystemInstance
528       Записывает в bSelectionValid значение true
529       Выходит из ближайшего цикла или switch — break;
531     Ветка ESelectionMode::Emitter
532       Записывает в bSelectionValid значение SimCache->GetEmitterIndex(SelectedEmitterName) != INDEX_NONE
533       Выходит из ближайшего цикла или switch — break;
535     Ветка ESelectionMode::DataInterface
536       Записывает в bSelectionValid значение SimCache->GetDataInterfaceStorageObject(SelectedDataInterface) != nullptr
537       Выходит из ближайшего цикла или switch — break;
539     Ветка ESelectionMode::DebugData
540       Записывает в bSelectionValid значение SimCache->GetDebugData() != nullptr
541       Выходит из ближайшего цикла или switch — break;
545 Если (!bSelectionValid)
547   Вызывает SetSelectedSystemInstance()
550 Вызывает UpdateCachedFrame()
551 Вызывает UpdateCurrentEntries()
552 Вызывает OnBufferChangedDelegate.Broadcast()
553 Вызывает OnViewDataChangedDelegate.Broadcast(true)
```

<a id="sym-390655"></a>

## FNiagaraSimCacheViewModel::RefreshFromSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 556 · function

```
void FNiagaraSimCacheViewModel::RefreshFromSelectionChanged()
```

AST · строки 556–562

```
558 Вызывает UpdateCachedFrame()
559 Вызывает UpdateCurrentEntries()
560 Вызывает OnBufferChangedDelegate.Broadcast()
561 Вызывает OnViewDataChangedDelegate.Broadcast(true)
```

<a id="sym-390656"></a>

## FNiagaraSimCacheViewModel::IsCacheValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 564 · function

```
bool FNiagaraSimCacheViewModel::IsCacheValid() const
```

AST · строки 564–567

```
566 Возвращает SimCache ? SimCache->IsCacheValid() : false
```

<a id="sym-390657"></a>

## FNiagaraSimCacheViewModel::GetNumEmitterLayouts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 569 · function

```
int32 FNiagaraSimCacheViewModel::GetNumEmitterLayouts() const
```

AST · строки 569–572

```
571 Возвращает SimCache ? SimCache->GetNumEmitters() : 0
```

<a id="sym-390658"></a>

## FNiagaraSimCacheViewModel::GetEmitterLayoutName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 574 · function

```
FName FNiagaraSimCacheViewModel::GetEmitterLayoutName(const int32 Index) const
```

AST · строки 574–577

```
576 Возвращает SimCache ? SimCache->GetEmitterName(Index) : NAME_None
```

<a id="sym-390659"></a>

## FNiagaraSimCacheViewModel::GetCacheDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 579 · function

```
const UNiagaraSimCacheDebugData * FNiagaraSimCacheViewModel::GetCacheDebugData() const
```

AST · строки 579–582

```
581 Возвращает SimCache ? SimCache->GetDebugData() : nullptr
```

<a id="sym-390660"></a>

## FNiagaraSimCacheViewModel::OnViewDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 584 · function

```
FNiagaraSimCacheViewModel::FOnViewDataChanged & FNiagaraSimCacheViewModel::OnViewDataChanged()
```

Границы Ctags · строки 584–587

```
586 Возвращает OnViewDataChangedDelegate
```

<a id="sym-390661"></a>

## FNiagaraSimCacheViewModel::OnSimCacheChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 589 · function

```
FNiagaraSimCacheViewModel::FOnSimCacheChanged & FNiagaraSimCacheViewModel::OnSimCacheChanged()
```

Границы Ctags · строки 589–592

```
591 Возвращает OnSimCacheChangedDelegate
```

<a id="sym-390662"></a>

## FNiagaraSimCacheViewModel::OnBufferChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 594 · function

```
FNiagaraSimCacheViewModel::FOnBufferChanged & FNiagaraSimCacheViewModel::OnBufferChanged()
```

Границы Ctags · строки 594–597

```
596 Возвращает OnBufferChangedDelegate
```

<a id="sym-390663"></a>

## FNiagaraSimCacheViewModel::OnCacheModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 599 · function

```
void FNiagaraSimCacheViewModel::OnCacheModified(UNiagaraSimCache * InSimCache)
```

AST · строки 599–612

```
601 Если ( SimCache )
603   Если ( SimCache == InSimCache )
605     Вызывает SetFrameIndex(0)
606     Вызывает UpdateComponentInfos()
607     Вызывает UpdateCachedFrame()
608     Вызывает OnSimCacheChangedDelegate.Broadcast()
609     Вызывает OnViewDataChangedDelegate.Broadcast(true)
```

<a id="sym-390664"></a>

## FNiagaraSimCacheViewModel::UpdateCachedFrame

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 614 · function

```
void FNiagaraSimCacheViewModel::UpdateCachedFrame()
```

AST · строки 614–673

```
616 Записывает в NumInstances значение 0
617 Вызывает FloatComponents.Empty()
618 Вызывает HalfComponents.Empty()
619 Вызывает Int32Components.Empty()
621 Если (SimCache == nullptr)
623   Завершает вызов без значения
626 Если ( FrameIndex < 0 || FrameIndex >= SimCache->GetNumFrames() )
628   Завершает вызов без значения
632 Объявляет — TOptional<int32> EmitterIndex;
633 Выбор ветви — switch (SelectionMode)
635   Ветка ESelectionMode::SystemInstance
636     Записывает в NumInstances значение 1
637     Записывает в EmitterIndex значение INDEX_NONE
638     Выходит из ближайшего цикла или switch — break;
640   Ветка ESelectionMode::Emitter
642     Объявляет — const int32 FoundEmitterIndex = SimCache->GetEmitterIndex(SelectedEmitterName);
643     Если (FoundEmitterIndex != INDEX_NONE)
645       Записывает в EmitterIndex значение FoundEmitterIndex
646       Записывает в NumInstances значение SimCache->GetEmitterNumInstances(FoundEmitterIndex, FrameIndex)
648     Выходит из ближайшего цикла или switch — break;
651   Ветка ESelectionMode::DataInterface
652   Ветка ESelectionMode::DebugData
653     Записывает в NumInstances значение 1
654     Выходит из ближайшего цикла или switch — break;
658 Если (EmitterIndex.IsSet())
660   Объявляет — const FName EmitterName = EmitterIndex.GetValue() == INDEX_NONE ? NAME_None : SimCache->GetEmitterName(EmitterIndex.GetValue());
662   Вызывает SimCache->ForEachEmitterAttribute( EmitterIndex.GetValue(), [&](const FNiagaraSimCacheVariable& Variable) { // Pull in data SimCache->ReadAttribute(FloatComponents, HalfComponents, Int32Components, Variable.Variable.GetName(), EmitterName, FrameIndex); return true; } )
```

<a id="sym-390665"></a>

## FNiagaraSimCacheViewModel::UpdateCachedFrame::__anondf6aec330502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 665 · function

```
FNiagaraSimCacheViewModel::UpdateCachedFrame::__anondf6aec330502(const FNiagaraSimCacheVariable& Variable)
```

Лямбда AST · строки 665–670

```
664 Захват лямбды — [&]
667 Вызывает SimCache->ReadAttribute(FloatComponents, HalfComponents, Int32Components, Variable.Variable.GetName(), EmitterName, FrameIndex)
669 Возвращает true
```

<a id="sym-390666"></a>

## FNiagaraSimCacheViewModel::UpdateComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 675 · function

```
void FNiagaraSimCacheViewModel::UpdateComponentInfos()
```

AST · строки 675–767

```
678 Объявляет — TArray<FComponentInfo> TempSystemComponentInfos;
679 Объявляет — TMap<FName, TArray<FComponentInfo>> TempEmitterComponentInfos;
680 Вызывает Swap(TempSystemComponentInfos, SystemComponentInfos)
681 Вызывает Swap(TempEmitterComponentInfos, EmitterComponentInfos)
684 Вызывает SystemComponentInfos.Empty()
685 Вызывает EmitterComponentInfos.Empty()
686 Записывает в FoundFloatComponents значение 0
687 Записывает в FoundHalfComponents значение 0
688 Записывает в FoundInt32Components значение 0
689 Если (SimCache == nullptr)
691   Завершает вызов без значения
694 Вызывает SimCache->ForEachEmitterAttribute(INDEX_NONE, [&](const FNiagaraSimCacheVariable& Variable) { // Build component info const FNiagaraTypeDefinition& TypeDef = Variable.Variable.GetType(); if (TypeDef.IsEnum()) { FComponentInfo& ComponentInfo = SystemComponentInfos.AddDefaulted_GetRef(); ComponentInfo.Name = Variable.Variable.GetName(); ComponentInfo.ComponentOffset = FoundInt32Components++; ComponentInfo.bIsInt32 = true; ComponentInfo.Enum = TypeDef.GetEnum(); } else { BuildComponentInfos(Variable.Variable.GetName(), TypeDef.GetScriptStruct(), SystemComponentInfos); } return true; } )
716 Цикл — for (int32 iEmitter=0; iEmitter < SimCache->GetNumEmitters(); ++iEmitter)
718   Объявляет — TArray<FComponentInfo>& CurrentComponentInfos = EmitterComponentInfos.Add(SimCache->GetEmitterName(iEmitter));
720   Записывает в FoundFloatComponents значение 0
721   Записывает в FoundHalfComponents значение 0
722   Записывает в FoundInt32Components значение 0
724   Вызывает SimCache->ForEachEmitterAttribute( iEmitter, [&](const FNiagaraSimCacheVariable& Variable) { // Build component info const FNiagaraTypeDefinition& TypeDef = Variable.Variable.GetType(); if (TypeDef.IsEnum()) { FComponentInfo& ComponentInfo = CurrentComponentInfos.AddDefaulted_GetRef(); ComponentInfo.Name = Variable.Variable.GetName(); ComponentInfo.ComponentOffset = FoundInt32Components++; ComponentInfo.bIsInt32 = true; ComponentInfo.Enum = TypeDef.GetEnum(); } else { BuildComponentInfos(Variable.Variable.GetName(), TypeDef.GetScriptStruct(), CurrentComponentInfos); } return true; } )
749 Перебор — for (FComponentInfo& ComponentInfo : SystemComponentInfos)
751   Записывает в ComponentInfo.bIsFiltered значение NiagaraSimCacheViewModelPrivate::FindComponentFilteredState(ComponentInfo.Name, TempSystemComponentInfos).Get(true)
754 Цикл — for (auto EmitterIt=EmitterComponentInfos.CreateIterator(); EmitterIt; ++EmitterIt)
756   Объявляет — TArray<FComponentInfo>* TempEmitterComponents = TempEmitterComponentInfos.Find(EmitterIt->Key);
757   Если (TempEmitterComponents == nullptr)
759     Переходит к следующей итерации — continue;
762   Перебор — for (FComponentInfo& ComponentInfo : EmitterIt->Value)
764     Записывает в ComponentInfo.bIsFiltered значение NiagaraSimCacheViewModelPrivate::FindComponentFilteredState(ComponentInfo.Name, *TempEmitterComponents).Get(true)
```

<a id="sym-390667"></a>

## FNiagaraSimCacheViewModel::UpdateComponentInfos::__anondf6aec330602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 696 · function

```
FNiagaraSimCacheViewModel::UpdateComponentInfos::__anondf6aec330602(const FNiagaraSimCacheVariable& Variable)
```

Лямбда AST · строки 696–713

```
695 Захват лямбды — [&]
698 Объявляет — const FNiagaraTypeDefinition& TypeDef = Variable.Variable.GetType();
699 Если (TypeDef.IsEnum())
701   Объявляет — FComponentInfo& ComponentInfo = SystemComponentInfos.AddDefaulted_GetRef();
702   Записывает в ComponentInfo.Name значение Variable.Variable.GetName()
703   Записывает в ComponentInfo.ComponentOffset значение FoundInt32Components++
704   Записывает в ComponentInfo.bIsInt32 значение true
705   Записывает в ComponentInfo.Enum значение TypeDef.GetEnum()
707 Иначе
709   Вызывает BuildComponentInfos(Variable.Variable.GetName(), TypeDef.GetScriptStruct(), SystemComponentInfos)
712 Возвращает true
```

<a id="sym-390668"></a>

## FNiagaraSimCacheViewModel::UpdateComponentInfos::__anondf6aec330702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 727 · function

```
FNiagaraSimCacheViewModel::UpdateComponentInfos::__anondf6aec330702(const FNiagaraSimCacheVariable& Variable)
```

Лямбда AST · строки 727–744

```
726 Захват лямбды — [&]
729 Объявляет — const FNiagaraTypeDefinition& TypeDef = Variable.Variable.GetType();
730 Если (TypeDef.IsEnum())
732   Объявляет — FComponentInfo& ComponentInfo = CurrentComponentInfos.AddDefaulted_GetRef();
733   Записывает в ComponentInfo.Name значение Variable.Variable.GetName()
734   Записывает в ComponentInfo.ComponentOffset значение FoundInt32Components++
735   Записывает в ComponentInfo.bIsInt32 значение true
736   Записывает в ComponentInfo.Enum значение TypeDef.GetEnum()
738 Иначе
740   Вызывает BuildComponentInfos(Variable.Variable.GetName(), TypeDef.GetScriptStruct(), CurrentComponentInfos)
743 Возвращает true
```

<a id="sym-390669"></a>

## FNiagaraSimCacheViewModel::BuildTreeItemChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 769 · function

```
void FNiagaraSimCacheViewModel::BuildTreeItemChildren(TSharedPtr<FNiagaraSimCacheTreeItem> TreeItem,TWeakPtr<SNiagaraSimCacheTreeView> OwningTreeView)
```

AST · строки 769–816

```
771 Если (!TreeItem || !SimCache)
773   Завершает вызов без значения
776 Объявляет — TOptional<int32> CacheEmitterIndex;
777 Выбор ветви — switch (TreeItem->GetType())
779   Ветка ENiagaraSimCacheOverviewItemType::System
780     Записывает в CacheEmitterIndex значение INDEX_NONE
781     Выходит из ближайшего цикла или switch — break;
783   Ветка ENiagaraSimCacheOverviewItemType::Emitter
785     Объявляет — const FName EmitterName = TreeItem->GetEmitterName();
786     Объявляет — const int32 EmitterIndex = SimCache->GetEmitterIndex(EmitterName);
787     Если (EmitterIndex != INDEX_NONE)
789       Записывает в CacheEmitterIndex значение EmitterIndex
791     Выходит из ближайшего цикла или switch — break;
795 Если (CacheEmitterIndex.IsSet())
797   Объявляет — TArray<TSharedRef<FNiagaraSimCacheTreeItem>> ComponentTreeItems;
798   Вызывает ComponentTreeItems.Emplace(TreeItem.ToSharedRef())
800   Вызывает SimCache->ForEachEmitterAttribute( CacheEmitterIndex.GetValue(), [OwningTreeView, &ComponentTreeItems](const FNiagaraSimCacheVariable& Variable) { if (NiagaraSimCacheViewModelPrivate::bNamespaceGroupingEnabled) { NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTree(OwningTreeView, ComponentTreeItems, Variable); } else { NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTree(OwningTreeView, ComponentTreeItems, Variable); } return true; } )
```

<a id="sym-390670"></a>

## FNiagaraSimCacheViewModel::BuildTreeItemChildren::__anondf6aec330802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 803 · function

```
FNiagaraSimCacheViewModel::BuildTreeItemChildren::__anondf6aec330802(const FNiagaraSimCacheVariable& Variable)
```

Лямбда AST · строки 803–813

```
802 Захват лямбды — [OwningTreeView, &ComponentTreeItems]
804 Если (NiagaraSimCacheViewModelPrivate::bNamespaceGroupingEnabled)
806   Вызывает NiagaraSimCacheViewModelPrivate::NamespaceGroupedTree::AddItemToTree(OwningTreeView, ComponentTreeItems, Variable)
808 Иначе
810   Вызывает NiagaraSimCacheViewModelPrivate::TypeGroupedTree::AddItemToTree(OwningTreeView, ComponentTreeItems, Variable)
812 Возвращает true
```

<a id="sym-390671"></a>

## FNiagaraSimCacheViewModel::BuildEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 818 · function

```
void FNiagaraSimCacheViewModel::BuildEntries(TWeakPtr<SNiagaraSimCacheTreeView> OwningTreeView)
```

AST · строки 818–895

```
820 Вызывает RootEntries.Empty()
821 Вызывает BufferEntries.Empty()
823 Объявляет — const TSharedRef<FNiagaraSimCacheTreeItem> SharedSystemTreeItem = MakeShared<FNiagaraSimCacheTreeItem>(OwningTreeView);
824 Объявляет — const TSharedRef<FNiagaraSimCacheOverviewSystemItem> SharedSystemBufferItem = MakeShared<FNiagaraSimCacheOverviewSystemItem>();
826 Если (IsCacheValid())
828   Вызывает SharedSystemTreeItem->SetDisplayName(LOCTEXT("SystemInstance", "System Instance"))
829   Вызывает SharedSystemBufferItem->SetDisplayName(LOCTEXT("SystemInstance", "System Instance"))
831 Иначе
833   Вызывает SharedSystemTreeItem->SetDisplayName(LOCTEXT("InvalidCache", "Invalid Cache"))
834   Вызывает SharedSystemBufferItem->SetDisplayName(LOCTEXT("InvalidCache", "Invalid Cache"))
837 Вызывает RootEntries.Add(SharedSystemTreeItem)
838 Вызывает BufferEntries.Add(SharedSystemBufferItem)
840 Если (!IsCacheValid())
842   Вызывает UpdateCurrentEntries()
843   Завершает вызов без значения
846 Вызывает BuildTreeItemChildren(SharedSystemTreeItem, OwningTreeView)
848 Цикл — for(int32 i = 0; i < GetNumEmitterLayouts(); i++)
850   Объявляет — const TSharedRef<FNiagaraSimCacheEmitterTreeItem> CurrentEmitterItem = MakeShared<FNiagaraSimCacheEmitterTreeItem>(OwningTreeView);
851   Объявляет — const TSharedRef<FNiagaraSimCacheOverviewEmitterItem> CurrentEmitterBufferItem = MakeShared<FNiagaraSimCacheOverviewEmitterItem>();
852   Объявляет — const FName EmitterName = GetEmitterLayoutName(i);
854   Вызывает CurrentEmitterItem->SetDisplayName(FText::FromName(EmitterName))
855   Вызывает CurrentEmitterBufferItem->SetDisplayName(FText::FromName(EmitterName))
857   Вызывает CurrentEmitterItem->SetEmitterName(EmitterName)
858   Вызывает CurrentEmitterBufferItem->SetEmitterName(EmitterName)
860   Вызывает RootEntries.Add(CurrentEmitterItem)
861   Вызывает BufferEntries.Add(CurrentEmitterBufferItem)
863   Вызывает BuildTreeItemChildren(CurrentEmitterItem, OwningTreeView)
865 Если (SimCache)
867   Перебор — for (const FNiagaraVariableBase& Var : SimCache->GetStoredDataInterfaces())
869     Объявляет — const TSharedRef<FNiagaraSimCacheDataInterfaceTreeItem> CurrentDataInterfaceItem = MakeShared<FNiagaraSimCacheDataInterfaceTreeItem>(OwningTreeView);
870     Объявляет — const TSharedRef<FNiagaraSimCacheOverviewDataInterfaceItem> CurrentDataInterfaceBufferItem = MakeShared<FNiagaraSimCacheOverviewDataInterfaceItem>();
872     Вызывает CurrentDataInterfaceItem->SetDisplayName(FText::FromName(Var.GetName()))
873     Записывает в CurrentDataInterfaceItem->DataInterfaceReference значение Var
874     Вызывает CurrentDataInterfaceBufferItem->SetDisplayName(FText::FromName(Var.GetName()))
875     Записывает в CurrentDataInterfaceBufferItem->DataInterfaceReference значение Var
877     Вызывает RootEntries.Add(CurrentDataInterfaceItem)
878     Вызывает BufferEntries.Add(CurrentDataInterfaceBufferItem)
881   Если (SimCache->GetDebugData() != nullptr)
883     Объявляет — const TSharedRef<FNiagaraSimCacheDebugDataTreeItem> TreeItem = MakeShared<FNiagaraSimCacheDebugDataTreeItem>(OwningTreeView);
884     Объявляет — const TSharedRef<FNiagaraSimCacheOverviewDebugDataItem> DataItem = MakeShared<FNiagaraSimCacheOverviewDebugDataItem>();
885     Объявляет — const FText DisplayNameText = LOCTEXT("DebugData", "Debug Data");
886     Вызывает TreeItem->SetDisplayName(DisplayNameText)
887     Вызывает DataItem->SetDisplayName(DisplayNameText)
889     Вызывает RootEntries.Add(TreeItem)
890     Вызывает BufferEntries.Add(DataItem)
894 Вызывает UpdateCurrentEntries()
```

<a id="sym-390672"></a>

## FNiagaraSimCacheViewModel::UpdateCurrentEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 897 · function

```
void FNiagaraSimCacheViewModel::UpdateCurrentEntries()
```

AST · строки 897–926

```
899 Вызывает SelectedRootEntries.Empty()
900 Выбор ветви — switch (SelectionMode)
902   Ветка ESelectionMode::SystemInstance
903     Вызывает SelectedRootEntries.Add(RootEntries[0])
904     Завершает вызов без значения
906   Ветка ESelectionMode::Emitter
908     Объявляет — TSharedRef<FNiagaraSimCacheTreeItem>* EmitterItem = RootEntries.FindByPredicate( [EmitterName=SelectedEmitterName](const TSharedRef<FNiagaraSimCacheTreeItem>& TreeItem) { return (TreeItem->GetType() == ENiagaraSimCacheOverviewItemType::Emitter) && (TreeItem->GetEmitterName() == EmitterName); } );
915     Если (EmitterItem)
917       Вызывает SelectedRootEntries.Add(*EmitterItem)
919     Завершает вызов без значения
922   Ветка default
924     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-390673"></a>

## FNiagaraSimCacheViewModel::UpdateCurrentEntries::__anondf6aec330902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 910 · function

```
FNiagaraSimCacheViewModel::UpdateCurrentEntries::__anondf6aec330902(const TSharedRef<FNiagaraSimCacheTreeItem>& TreeItem)
```

Лямбда AST · строки 910–912

```
909 Захват лямбды — [EmitterName=SelectedEmitterName]
911 Возвращает (TreeItem->GetType() == ENiagaraSimCacheOverviewItemType::Emitter) && (TreeItem->GetEmitterName() == EmitterName)
```

<a id="sym-390674"></a>

## FNiagaraSimCacheViewModel::GetSelectedRootEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 928 · function

```
TArray<TSharedRef<FNiagaraSimCacheTreeItem>> * FNiagaraSimCacheViewModel::GetSelectedRootEntries()
```

Применяет унарный оператор & к SelectedRootEntries и возвращает результат.

AST · строки 928–931

```
930 Возвращает &SelectedRootEntries
```

<a id="sym-390675"></a>

## FNiagaraSimCacheViewModel::GetBufferEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 933 · function

```
TArray<TSharedRef<FNiagaraSimCacheOverviewItem>> * FNiagaraSimCacheViewModel::GetBufferEntries()
```

Применяет унарный оператор & к BufferEntries и возвращает результат.

AST · строки 933–936

```
935 Возвращает &BufferEntries
```

<a id="sym-390676"></a>

## FNiagaraSimCacheViewModel::CanCopyActiveToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 938 · function

```
bool FNiagaraSimCacheViewModel::CanCopyActiveToClipboard() const
```

AST · строки 938–941

```
940 Возвращает IsCacheValid() && (SelectionMode == ESelectionMode::SystemInstance || SelectionMode == ESelectionMode::Emitter)
```

<a id="sym-390677"></a>

## FNiagaraSimCacheViewModel::CopyActiveToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 943 · function

```
void FNiagaraSimCacheViewModel::CopyActiveToClipboard() const
```

AST · строки 943–972

```
945 Если (!CanCopyActiveToClipboard())
947   Завершает вызов без значения
950 Объявляет — FString ClipboardString;
951 Объявляет — TConstArrayView<FComponentInfo> ComponentInfos = GetSelectedComponentInfos();
953 Вызывает ClipboardString.Append(TEXT("Instance"))
954 Цикл — for ( int iComponent=0; iComponent < ComponentInfos.Num(); ++iComponent)
956   Вызывает ClipboardString.AppendChar(TEXT(','))
957   Вызывает ComponentInfos[iComponent].Name.AppendString(ClipboardString)
960 Цикл — for (int32 iInstance=0; iInstance < NumInstances; ++iInstance)
962   Вызывает ClipboardString.AppendChar(TEXT('\n'))
963   Вызывает ClipboardString.AppendInt(iInstance)
965   Цикл — for (int iComponent = 0; iComponent < ComponentInfos.Num(); ++iComponent)
967     Вызывает ClipboardString.AppendChar(TEXT(','))
968     Вызывает ClipboardString.Append(GetComponentText(ComponentInfos[iComponent].Name, iInstance).ToString())
971 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
```

<a id="sym-390678"></a>

## FNiagaraSimCacheViewModel::CanExportToDisk

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 974 · function

```
bool FNiagaraSimCacheViewModel::CanExportToDisk() const
```

Возвращает результат IsCacheValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает IsCacheValid()
```

<a id="sym-390679"></a>

## FNiagaraSimCacheViewModel::ExportToDisk

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 979 · function

```
void FNiagaraSimCacheViewModel::ExportToDisk() const
```

AST · строки 979–986

```
981 Если (!IsCacheValid())
983   Завершает вызов без значения
985 Вызывает FNiagaraEditorSimCacheUtils::ExportToDisk(SimCache.Get())
```

<a id="sym-390680"></a>

## FNiagaraSimCacheViewModel::IsCreateAssetVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 988 · function

```
bool FNiagaraSimCacheViewModel::IsCreateAssetVisible() const
```

AST · строки 988–995

```
990 Если (SimCache)
992   Возвращает SimCache->IsAsset() == false
994 Возвращает false
```

<a id="sym-390681"></a>

## FNiagaraSimCacheViewModel::CreateAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 997 · function

```
void FNiagaraSimCacheViewModel::CreateAsset()
```

AST · строки 997–1019

```
999 Если (SimCache == nullptr)
1001   Завершает вызов без значения
1004 Вызывает SimCache->SetFlags(RF_Public | RF_Standalone)
1006 Объявляет — TArray<UObject*> AssetsToSave = { SimCache };
1007 Объявляет — TArray<UObject*> SavedAssets;
1008 Вызывает FEditorFileUtils::SaveAssetsAs(AssetsToSave, SavedAssets)
1010 Если (SavedAssets.Num() == 0 || SavedAssets[0] == nullptr || SavedAssets[0] == AssetsToSave[0])
1012   Вызывает SimCache->ClearFlags(RF_Public | RF_Standalone)
1013   Завершает вызов без значения
1016 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1017 Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(AssetsToSave[0])
1018 Вызывает AssetEditorSubsystem->OpenEditorForAssets_Advanced(SavedAssets, EToolkitMode::Standalone)
```

<a id="sym-390682"></a>

## FNiagaraSimCacheViewModel::CanRemoveDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 1021 · function

```
bool FNiagaraSimCacheViewModel::CanRemoveDebugData() const
```

AST · строки 1021–1024

```
1023 Возвращает SimCache && SimCache->GetDebugData() != nullptr
```

<a id="sym-390683"></a>

## FNiagaraSimCacheViewModel::RemoveDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 1026 · function

```
void FNiagaraSimCacheViewModel::RemoveDebugData()
```

AST · строки 1026–1034

```
1028 Если (SimCache == nullptr)
1030   Завершает вызов без значения
1033 Вызывает SimCache->RemoveDebugData()
```

<a id="sym-390684"></a>

## FNiagaraSimCacheViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 1036 · function

```
void FNiagaraSimCacheViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1036–1047

```
1038 Если (SimCache != nullptr)
1040   Вызывает Collector.AddReferencedObject(SimCache)
1043 Если (PreviewComponent != nullptr)
1045   Вызывает Collector.AddReferencedObject(PreviewComponent)
```

<a id="sym-390685"></a>

## FNiagaraSimCacheViewModel::BuildComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSimCacheViewModel.cpp, строка 1049 · function

```
void FNiagaraSimCacheViewModel::BuildComponentInfos(const FName Name,const UScriptStruct * Struct,TArray<FComponentInfo> & InComponentInfos)
```

AST · строки 1049–1109

```
1051 Объявляет — int32 NumProperties = 0;
1052 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
1054   Операция — ++NumProperties
1057 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
1059   Объявляет — FProperty* Property = *PropertyIt;
1060   Объявляет — const FName PropertyName = NumProperties > 1 ? FName(*FString::Printf(TEXT("%s.%s"), *Name.ToString(), *Property->GetName())) : Name;
1061   Если (Property->IsA(FFloatProperty::StaticClass()))
1063     Объявляет — FComponentInfo& ComponentInfo = InComponentInfos.AddDefaulted_GetRef();
1064     Записывает в ComponentInfo.Name значение PropertyName
1065     Записывает в ComponentInfo.ComponentOffset значение FoundFloatComponents++
1066     Записывает в ComponentInfo.bIsFloat значение true
1068   Иначе
1068     Если (Property->IsA(FUInt16Property::StaticClass()))
1070       Объявляет — FComponentInfo& ComponentInfo = InComponentInfos.AddDefaulted_GetRef();
1071       Записывает в ComponentInfo.Name значение PropertyName
1072       Записывает в ComponentInfo.ComponentOffset значение FoundHalfComponents++
1073       Записывает в ComponentInfo.bIsHalf значение true
1075     Иначе
1075       Если (Property->IsA(FIntProperty::StaticClass()))
1077         Объявляет — FComponentInfo& ComponentInfo = InComponentInfos.AddDefaulted_GetRef();
1078         Записывает в ComponentInfo.Name значение PropertyName
1079         Записывает в ComponentInfo.ComponentOffset значение FoundInt32Components++
1080         Записывает в ComponentInfo.bIsInt32 значение true
1081         Записывает в ComponentInfo.bShowAsBool значение (NumProperties == 1) && (Struct == FNiagaraTypeDefinition::GetBoolStruct())
1083       Иначе
1083         Если (Property->IsA(FBoolProperty::StaticClass()))
1085           Объявляет — FComponentInfo& ComponentInfo = InComponentInfos.AddDefaulted_GetRef();
1086           Записывает в ComponentInfo.Name значение PropertyName
1087           Записывает в ComponentInfo.ComponentOffset значение FoundInt32Components++
1088           Записывает в ComponentInfo.bIsInt32 значение true
1089           Записывает в ComponentInfo.bShowAsBool значение true
1091         Иначе
1091           Если (Property->IsA(FEnumProperty::StaticClass()))
1093             Объявляет — FComponentInfo& ComponentInfo = InComponentInfos.AddDefaulted_GetRef();
1094             Записывает в ComponentInfo.Name значение PropertyName
1095             Записывает в ComponentInfo.ComponentOffset значение FoundInt32Components++
1096             Записывает в ComponentInfo.bIsInt32 значение true
1097             Записывает в ComponentInfo.Enum значение CastFieldChecked<FEnumProperty>(Property)->GetEnum()
1099           Иначе
1099             Если (Property->IsA(FStructProperty::StaticClass()))
1101               Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
1102               Вызывает BuildComponentInfos(PropertyName, FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(StructProperty->Struct, ENiagaraStructConversion::Simulation), InComponentInfos)
1104             Иначе
```

<a id="sym-390686"></a>

## FNiagaraStandaloneScriptViewModel::FNiagaraStandaloneScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 14 · function

```
FNiagaraStandaloneScriptViewModel::FNiagaraStandaloneScriptViewModel(FText DisplayName,ENiagaraParameterEditMode InParameterEditMode,TSharedPtr<FNiagaraMessageLogViewModel> InNiagaraMessageLogViewModel,const FGuid & InSourceScriptObjKey,bool bInIsForDataProcessingOnly)
```

AST · строки 14–25

```
21 Инициализирует — : FNiagaraScriptViewModel(DisplayName, InParameterEditMode, bInIsForDataProcessingOnly) , NiagaraMessageLogViewModel(InNiagaraMessageLogViewModel) , ScriptMessageLogGuidKey(InSourceScriptObjKey)
24 Пустое тело функции.
```

<a id="sym-390687"></a>

## FNiagaraStandaloneScriptViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 27 · function

```
void FNiagaraStandaloneScriptViewModel::Initialize(FVersionedNiagaraScript & InScript,const FVersionedNiagaraScript & InSourceScript)
```

AST · строки 27–33

```
29 Вызывает SetScript(InScript)
30 Записывает в SourceScript значение InSourceScript
32 Вызывает SendLastCompileMessages(SourceScript)
```

<a id="sym-390688"></a>

## FNiagaraStandaloneScriptViewModel::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 35 · function

```
TSharedPtr<IAssetReferenceFilter> FNiagaraStandaloneScriptViewModel::MakeAssetReferenceFilter() const
```

AST · строки 35–45

```
37 Если (SourceScript.Script && GEditor)
39   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
40   Вызывает AssetReferenceFilterContext.AddReferencingAsset(SourceScript.Script)
41   Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
44 Возвращает {}
```

<a id="sym-390689"></a>

## FNiagaraStandaloneScriptViewModel::GetStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 47 · function

```
FVersionedNiagaraScript FNiagaraStandaloneScriptViewModel::GetStandaloneScript()
```

AST · строки 47–51

```
49 Вызывает checkf(Scripts.Num() == 1, TEXT("StandaloneScriptViewModel did not have exactly one script!"))
50 Возвращает Scripts[0].Pin()
```

<a id="sym-390690"></a>

## FNiagaraStandaloneScriptViewModel::GetStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 53 · function

```
const FVersionedNiagaraScript FNiagaraStandaloneScriptViewModel::GetStandaloneScript() const
```

AST · строки 53–56

```
55 Возвращает const_cast<FNiagaraStandaloneScriptViewModel*>(this)->GetStandaloneScript()
```

<a id="sym-390691"></a>

## FNiagaraStandaloneScriptViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 58 · function

```
INiagaraParameterDefinitionsSubscriber * FNiagaraStandaloneScriptViewModel::GetParameterDefinitionsSubscriber()
```

AST · строки 58–62

```
60 Вызывает checkf(Scripts.Num() == 1, TEXT("StandaloneScriptViewModel did not have exactly one script!"))
61 Возвращает &Scripts[0]
```

<a id="sym-390692"></a>

## FNiagaraStandaloneScriptViewModel::OnVMScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 64 · function

```
void FNiagaraStandaloneScriptViewModel::OnVMScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

AST · строки 64–68

```
66 Вызывает FNiagaraScriptViewModel::OnVMScriptCompiled(InScript, ScriptVersion)
67 Вызывает SendLastCompileMessages(FVersionedNiagaraScript(InScript, ScriptVersion))
```

<a id="sym-390693"></a>

## FNiagaraStandaloneScriptViewModel::SendLastCompileMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.cpp, строка 70 · function

```
void FNiagaraStandaloneScriptViewModel::SendLastCompileMessages(const FVersionedNiagaraScript & InScript)
```

AST · строки 70–99

```
72 Объявляет — FNiagaraMessageManager* MessageManager = FNiagaraMessageManager::Get();
73 Вызывает MessageManager->ClearAssetMessagesForTopic(ScriptMessageLogGuidKey, FNiagaraMessageTopics::CompilerTopicName)
75 Объявляет — int32 ErrorCount = 0;
76 Объявляет — int32 WarningCount = 0;
78 Объявляет — const TArray<FNiagaraCompileEvent>& CurrentCompileEvents = InScript.Script->GetVMExecutableData().LastCompileEvents;
81 Цикл — for (int i = CurrentCompileEvents.Num() - 1; i >= 0; --i)
83   Объявляет — const FNiagaraCompileEvent& CompileEvent = CurrentCompileEvents[i];
84   Если (CompileEvent.Severity == FNiagaraCompileEventSeverity::Error)
86     Операция — ErrorCount++
88   Иначе
88     Если (CompileEvent.Severity == FNiagaraCompileEventSeverity::Warning)
90       Операция — WarningCount++
93   Вызывает MessageManager->AddMessageJob(MakeUnique<FNiagaraMessageJobCompileEvent>(CompileEvent, TWeakObjectPtr<const UNiagaraScript>(InScript.Script), InScript.Version, TOptional<const FString>(), SourceScript.Script->GetPathName()), ScriptMessageLogGuidKey)
96 Объявляет — const FText PostCompileSummaryText = FNiagaraMessageUtilities::MakePostCompileSummaryText(FText::FromString("Script"), GetLatestCompileStatus(), WarningCount, ErrorCount);
97 Объявляет — TSharedRef<const FNiagaraMessageText> PostCompileSummaryMessage = MakeShared<FNiagaraMessageText>(PostCompileSummaryText, EMessageSeverity::Info, FNiagaraMessageTopics::CompilerTopicName);
98 Вызывает MessageManager->AddMessage(PostCompileSummaryMessage, ScriptMessageLogGuidKey)
```

<a id="sym-390694"></a>

## FNiagaraStandaloneScriptViewModel::FNiagaraStandaloneScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 17 · prototype

```
FNiagaraStandaloneScriptViewModel::FNiagaraStandaloneScriptViewModel(FText DisplayName,ENiagaraParameterEditMode InParameterEditMode,TSharedPtr<FNiagaraMessageLogViewModel> InNiagaraMessageLogViewModel,const FGuid & InMessageLogGuidKey,bool bInIsForDataProcessingOnly)
```

[Разбор связанной реализации](symbols-0391.md#sym-390686)

<a id="sym-390695"></a>

## FNiagaraStandaloneScriptViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 25 · prototype

```
void FNiagaraStandaloneScriptViewModel::Initialize(FVersionedNiagaraScript & InScript,const FVersionedNiagaraScript & InSourceScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390687)

<a id="sym-390696"></a>

## FNiagaraStandaloneScriptViewModel::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 27 · prototype

```
TSharedPtr<IAssetReferenceFilter> FNiagaraStandaloneScriptViewModel::MakeAssetReferenceFilter() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390688)

<a id="sym-390697"></a>

## FNiagaraStandaloneScriptViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 31 · prototype

```
INiagaraParameterDefinitionsSubscriber * FNiagaraStandaloneScriptViewModel::GetParameterDefinitionsSubscriber()
```

[Разбор связанной реализации](symbols-0391.md#sym-390691)

<a id="sym-390698"></a>

## FNiagaraStandaloneScriptViewModel::GetStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 35 · prototype

```
FVersionedNiagaraScript FNiagaraStandaloneScriptViewModel::GetStandaloneScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390689)

<a id="sym-390699"></a>

## FNiagaraStandaloneScriptViewModel::GetStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 36 · prototype

```
const FVersionedNiagaraScript FNiagaraStandaloneScriptViewModel::GetStandaloneScript() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390690)

<a id="sym-390700"></a>

## FNiagaraStandaloneScriptViewModel::OnVMScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 39 · prototype

```
void FNiagaraStandaloneScriptViewModel::OnVMScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0391.md#sym-390692)

<a id="sym-390701"></a>

## FNiagaraStandaloneScriptViewModel::SendLastCompileMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStandaloneScriptViewModel.h, строка 42 · prototype

```
void FNiagaraStandaloneScriptViewModel::SendLastCompileMessages(const FVersionedNiagaraScript & InScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390693)

Комментарий исходника

```
Sends messages to FNiagaraMessageManager for all compile events from the last compile.
```

<a id="sym-390702"></a>

## FNiagaraStatelessEmitterTemplateViewModel::FNiagaraStatelessEmitterTemplateViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 16 · function

```
FNiagaraStatelessEmitterTemplateViewModel::FNiagaraStatelessEmitterTemplateViewModel(UNiagaraStatelessEmitterTemplate * InEmitterTemplate)
```

AST · строки 16–27

```
17 Инициализирует — : EmitterTemplate(InEmitterTemplate)
19 Объявляет — FObjectDuplicationParameters DuplicateParameters(InEmitterTemplate, GetTransientPackage());
20 Записывает в DuplicateParameters.FlagMask значение InEmitterTemplate->GetFlags() & ~(RF_Standalone | RF_Public)
21 Записывает в DuplicateParameters.ApplyFlags значение RF_Transactional | RF_Transient
22 Вызывает EmitterTemplateForEdit.Reset(Cast<UNiagaraStatelessEmitterTemplate>(StaticDuplicateObjectEx(DuplicateParameters)))
24 Вызывает FEditorDelegates::PostUndoRedo.AddRaw(this, &FNiagaraStatelessEmitterTemplateViewModel::PostUndoRedo)
26 Вызывает BuildOutputVariables()
```

<a id="sym-390703"></a>

## FNiagaraStatelessEmitterTemplateViewModel::~FNiagaraStatelessEmitterTemplateViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 29 · function

```
FNiagaraStatelessEmitterTemplateViewModel::~FNiagaraStatelessEmitterTemplateViewModel()
```

Передаёт управление FEditorDelegates::PostUndoRedo.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает FEditorDelegates::PostUndoRedo.RemoveAll(this)
```

<a id="sym-390704"></a>

## FNiagaraStatelessEmitterTemplateViewModel::PostUndoRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 34 · function

```
void FNiagaraStatelessEmitterTemplateViewModel::PostUndoRedo()
```

Передаёт управление OnTemplateChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает OnTemplateChangedDelegate.Broadcast()
```

<a id="sym-390705"></a>

## FNiagaraStatelessEmitterTemplateViewModel::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 39 · function

```
void FNiagaraStatelessEmitterTemplateViewModel::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-390706"></a>

## FNiagaraStatelessEmitterTemplateViewModel::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 43 · function

```
void FNiagaraStatelessEmitterTemplateViewModel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 43–50

```
45 Вызывает EmitterTemplate->ModifyTemplate(EmitterTemplateForEdit.Get())
47 Вызывает BuildOutputVariables()
49 Вызывает OnTemplateChangedDelegate.Broadcast()
```

<a id="sym-390707"></a>

## FNiagaraStatelessEmitterTemplateViewModel::GetOututputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 52 · function

```
TConstArrayView<FNiagaraStatelessEmitterTemplateViewModel::FOutputVariable> FNiagaraStatelessEmitterTemplateViewModel::GetOututputVariables() const
```

AST · строки 52–55

```
54 Возвращает OutputVariables
```

<a id="sym-390708"></a>

## FNiagaraStatelessEmitterTemplateViewModel::GetFeatureMaskRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 57 · function

```
TPair<ENiagaraStatelessFeatureMask,ENiagaraStatelessFeatureMask> FNiagaraStatelessEmitterTemplateViewModel::GetFeatureMaskRange() const
```

AST · строки 57–85

```
59 Объявляет — ENiagaraStatelessFeatureMask MinMask = ENiagaraStatelessFeatureMask::All;
60 Объявляет — ENiagaraStatelessFeatureMask MaxMask = ENiagaraStatelessFeatureMask::All;
62 Если (EmitterTemplate->GetSimulationShader().IsNull())
64   Обновляет MinMask операцией &= с ~ENiagaraStatelessFeatureMask::ExecuteGPU
65   Обновляет MaxMask операцией &= с ~ENiagaraStatelessFeatureMask::ExecuteGPU
68 Перебор — for (UClass* ModuleClass : EmitterTemplate->GetModules())
70   Объявляет — UNiagaraStatelessModule* Module = ModuleClass ? Cast<UNiagaraStatelessModule>(ModuleClass->GetDefaultObject()) : nullptr;
71   Если (Module == nullptr)
73     Переходит к следующей итерации — continue;
76   Объявляет — const ENiagaraStatelessFeatureMask ModuleMask = Module->GetFeatureMask();
77   Обновляет MinMask операцией &= с ModuleMask
78   Если ( Module->CanDisableModule() == false )
80     Обновляет MaxMask операцией &= с ModuleMask
84 Возвращает {MinMask, MaxMask}
```

<a id="sym-390709"></a>

## FNiagaraStatelessEmitterTemplateViewModel::GenerateComputeTemplateHLSL

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 87 · function

```
FString FNiagaraStatelessEmitterTemplateViewModel::GenerateComputeTemplateHLSL() const
```

AST · строки 87–92

```
89 Объявляет — FString HlslOutput;
90 Вызывает FNiagaraStatelessEmitterTranslator::TranslateToCompute(HlslOutput, EmitterTemplate.Get())
91 Возвращает MoveTemp(HlslOutput)
```

<a id="sym-390710"></a>

## FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 94 · function

```
void FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables()
```

AST · строки 94–138

```
96 Объявляет — auto FindOrAddOutputVariable = [this](const FNiagaraVariableBase& Variable) -> FOutputVariable& { for (FOutputVariable& Existing : OutputVariables) { if (Existing.Variable == Variable) { return Existing; } } FOutputVariable& NewOutput = OutputVariables.AddDefaulted_GetRef(); NewOutput.Variable = Variable; return NewOutput; };
112 Вызывает OutputVariables.Reset()
113 Перебор — for (const FNiagaraVariableBase& Variable : EmitterTemplate->GetImplicitVariables())
115   Объявляет — FOutputVariable& Output = FindOrAddOutputVariable(Variable);
116   Записывает в Output.bIsImplicit значение true
119 Перебор — for (const FNiagaraVariableBase& Variable : EmitterTemplate->GetModuleVariables())
121   Объявляет — FOutputVariable& Output = FindOrAddOutputVariable(Variable);
122   Записывает в Output.bIsModule значение true
125 Перебор — for (const FNiagaraVariableBase& Variable : EmitterTemplate->GetShaderOutputVariables())
127   Объявляет — FOutputVariable& Output = FindOrAddOutputVariable(Variable);
128   Записывает в Output.bIsShader значение true
131 Вызывает Algo::Sort( OutputVariables, [](const FOutputVariable& Lhs, const FOutputVariable& Rhs) { return Lhs.Variable.GetName().LexicalLess(Rhs.Variable.GetName()); } )
```

<a id="sym-390711"></a>

## FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables::__anond857d7040102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 98 · function

```
FOutputVariable & FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables::__anond857d7040102(const FNiagaraVariableBase& Variable)
```

Лямбда AST · строки 98–109

```
97 Захват лямбды — [this]
99 Перебор — for (FOutputVariable& Existing : OutputVariables)
101   Если (Existing.Variable == Variable)
103     Возвращает Existing
106 Объявляет — FOutputVariable& NewOutput = OutputVariables.AddDefaulted_GetRef();
107 Записывает в NewOutput.Variable значение Variable
108 Возвращает NewOutput
```

<a id="sym-390712"></a>

## FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables::__anond857d7040202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraStatelessEmitterTemplateViewModel.cpp, строка 134 · function

```
FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables::__anond857d7040202(const FOutputVariable& Lhs, const FOutputVariable& Rhs)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — []
135 Возвращает Lhs.Variable.GetName().LexicalLess(Rhs.Variable.GetName())
```

<a id="sym-390713"></a>

## UNiagaraSystemEditorDocumentsViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 45 · function

```
void UNiagaraSystemEditorDocumentsViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

Выполняет присваивание SystemViewModelWeak из InSystemViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в SystemViewModelWeak значение InSystemViewModel
```

<a id="sym-390714"></a>

## UNiagaraSystemEditorDocumentsViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 50 · function

```
void UNiagaraSystemEditorDocumentsViewModel::Finalize()
```

AST · строки 50–55

```
52 Вызывает DocumentManager.Reset()
53 Вызывает TabManager.Reset()
54 Вызывает ActiveDocumentTabScriptViewModel.Reset()
```

<a id="sym-390715"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForActiveScriptDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 57 · function

```
TArray<UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForActiveScriptDocument()
```

AST · строки 57–76

```
59 Если (ActiveDocumentTabScriptViewModel.IsValid())
61   Возвращает ActiveDocumentTabScriptViewModel->GetEditableGraphs()
63 Иначе
63   Если (ActiveDocumentTab.IsValid())
65     Если (ActiveDocumentTab.Pin()->GetLayoutIdentifier().TabType != PrimaryDocumentTabId)
67       Записывает в ActiveDocumentTabScriptViewModel значение GetActiveScratchPadViewModelIfSet()
69       Если (ActiveDocumentTabScriptViewModel.IsValid())
71         Возвращает ActiveDocumentTabScriptViewModel->GetEditableGraphs()
75 Возвращает TArray<UNiagaraGraph*>()
```

<a id="sym-390716"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForActiveScriptDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 78 · function

```
TArray<UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForActiveScriptDocument()
```

AST · строки 78–98

```
80 Если (ActiveDocumentTabScriptViewModel.IsValid())
82   Возвращает ActiveDocumentTabScriptViewModel->GetEditableGraphs()
84 Иначе
84   Если (ActiveDocumentTab.IsValid())
86     Если (ActiveDocumentTab.Pin()->GetLayoutIdentifier().TabType != PrimaryDocumentTabId)
88       Записывает в ActiveDocumentTabScriptViewModel значение GetActiveScratchPadViewModelIfSet()
90       Если (ActiveDocumentTabScriptViewModel.IsValid())
92         Возвращает ActiveDocumentTabScriptViewModel->GetEditableGraphs()
97 Возвращает TArray<UNiagaraGraph*>()
```

<a id="sym-390717"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForPrimaryDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 100 · function

```
TArray<UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForPrimaryDocument()
```

AST · строки 100–144

```
102 Объявляет — TArray<UNiagaraGraph*> OutGraphs;
105 Объявляет — auto AddToOutGraphsChecked = [&OutGraphs](const TWeakObjectPtr<UNiagaraGraph>& WeakGraph) { UNiagaraGraph* Graph = WeakGraph.Get(); if (Graph == nullptr) { ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!")); return; } OutGraphs.Add(Graph); };
114 Объявляет — TSharedRef<FNiagaraSystemViewModel> SystemViewModel = GetSystemViewModel();
115 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
117   Объявляет — TArray<UNiagaraGraph*> Graphs;
118   Вызывает AddToOutGraphsChecked(SystemViewModel->GetSystemScriptViewModel()->GetGraphViewModel()->GetGraph())
120   Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = SystemViewModel->GetEmitterHandleViewModels();
121   Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
123     Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
124     Если (EmitterHandle == nullptr)
126       Переходит к следующей итерации — continue;
128     Объявляет — UNiagaraGraph* Graph = Cast<UNiagaraScriptSource>(EmitterHandle->GetEmitterData()->GraphSource)->NodeGraph;
129     Если (Graph)
131       Вызывает OutGraphs.Add(Graph)
135 Иначе
137   Объявляет — FNiagaraEmitterHandle* EmitterHandle = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterHandle();
138   Если (EmitterHandle != nullptr)
140     Вызывает OutGraphs.Add(Cast<UNiagaraScriptSource>(EmitterHandle->GetEmitterData()->GraphSource)->NodeGraph)
143 Возвращает OutGraphs
```

<a id="sym-390718"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForPrimaryDocument::__anonde1fb5940102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 105 · function

```
UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForPrimaryDocument::__anonde1fb5940102(const TWeakObjectPtr<UNiagaraGraph>& WeakGraph)
```

Лямбда AST · строки 105–113

```
105 Захват лямбды — [&OutGraphs]
106 Объявляет — UNiagaraGraph* Graph = WeakGraph.Get();
107 Если (Graph == nullptr)
109   Вызывает ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!"))
110   Завершает вызов без значения
112 Вызывает OutGraphs.Add(Graph)
```

<a id="sym-390719"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForPrimaryDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 146 · function

```
TArray<UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForPrimaryDocument()
```

AST · строки 146–180

```
149 Объявляет — TArray<UNiagaraGraph*> EditableGraphs;
152 Объявляет — auto AddToEditableGraphChecked = [&EditableGraphs](const TWeakObjectPtr<UNiagaraGraph>& WeakGraph) { UNiagaraGraph* Graph = WeakGraph.Get(); if (Graph == nullptr) { ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!")); return; } EditableGraphs.Add(Graph); };
162 Объявляет — TSharedRef<FNiagaraSystemViewModel> SystemViewModel = GetSystemViewModel();
163 Если (SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset && ensureMsgf(SystemGraphSelectionVMWeak.IsValid(), TEXT("SystemGraphSelectionViewModel was null for System edit mode!")))
165   Перебор — for (const TWeakObjectPtr<UNiagaraGraph>& WeakGraph : SystemGraphSelectionVMWeak.Pin()->GetSelectedEmitterScriptGraphs())
167     Вызывает AddToEditableGraphChecked(WeakGraph)
169   Вызывает AddToEditableGraphChecked(SystemViewModel->GetSystemScriptViewModel()->GetGraphViewModel()->GetGraph())
171 Иначе
173   Если (FVersionedNiagaraEmitterData* EmitterData = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterHandle()->GetEmitterData())
175     Вызывает EditableGraphs.Add(CastChecked<UNiagaraScriptSource>(EmitterData->GraphSource)->NodeGraph)
179 Возвращает EditableGraphs
```

<a id="sym-390720"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForPrimaryDocument::__anonde1fb5940202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 152 · function

```
UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForPrimaryDocument::__anonde1fb5940202(const TWeakObjectPtr<UNiagaraGraph>& WeakGraph)
```

Лямбда AST · строки 152–160

```
152 Захват лямбды — [&EditableGraphs]
153 Объявляет — UNiagaraGraph* Graph = WeakGraph.Get();
154 Если (Graph == nullptr)
156   Вызывает ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!"))
157   Завершает вызов без значения
159 Вызывает EditableGraphs.Add(Graph)
```

<a id="sym-390721"></a>

## UNiagaraSystemEditorDocumentsViewModel::OpenChildScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 182 · function

```
void UNiagaraSystemEditorDocumentsViewModel::OpenChildScript(UEdGraph * InGraph)
```

AST · строки 182–198

```
184 Объявляет — TArray< TSharedPtr<SDockTab> > Results;
185 Если (!FindOpenTabsContainingDocument(InGraph, Results))
187   Вызывает OpenDocument(InGraph, FDocumentTracker::EOpenDocumentCause::ForceOpenNewDocument)
189 Иначе
189   Если (Results.Num() > 0)
191     Если (Results[0].IsValid() && TabManager.IsValid())
193       Вызывает TabManager->DrawAttention(Results[0].ToSharedRef())
194       Вызывает Results[0]->ActivateInParent(ETabActivationCause::SetDirectly)
195       Вызывает SetActiveDocumentTab(Results[0])
```

<a id="sym-390722"></a>

## UNiagaraSystemEditorDocumentsViewModel::SwapEditableScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 200 · function

```
void UNiagaraSystemEditorDocumentsViewModel::SwapEditableScripts(TSharedPtr<class FNiagaraScratchPadScriptViewModel> OldScriptViewModel,TSharedPtr<class FNiagaraScratchPadScriptViewModel> NewScriptViewModel)
```

AST · строки 200–227

```
205 Если (OldScriptViewModel.IsValid())
207   Объявляет — TArray< TSharedPtr<SDockTab> > Results;
208   Объявляет — UEdGraph* OldGraph = OldScriptViewModel->GetGraphViewModel()->GetGraph();
209   Если (FindOpenTabsContainingDocument(OldGraph, Results))
211     Перебор — for (TSharedPtr<SDockTab> Tab : Results)
213       Если (Tab.IsValid() && Tab->GetLayoutIdentifier().TabType == TEXT("Document"))
215         Объявляет — TSharedRef<SNiagaraScratchPadScriptEditor> GraphEditor = StaticCastSharedRef<SNiagaraScratchPadScriptEditor>(Tab->GetContent());
216         Вызывает GraphEditor->SetViewModel(NewScriptViewModel)
218         Если (ActiveDocumentTabScriptViewModel == OldScriptViewModel)
220           Записывает в ActiveDocumentTabScriptViewModel значение NewScriptViewModel
```

<a id="sym-390723"></a>

## UNiagaraSystemEditorDocumentsViewModel::CleanInvalidTabs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 229 · function

```
void UNiagaraSystemEditorDocumentsViewModel::CleanInvalidTabs() const
```

AST · строки 229–235

```
231 Если (DocumentManager.IsValid())
233   Вызывает DocumentManager->CleanInvalidTabs()
```

<a id="sym-390724"></a>

## UNiagaraSystemEditorDocumentsViewModel::CloseChildScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 238 · function

```
void UNiagaraSystemEditorDocumentsViewModel::CloseChildScript(UEdGraph * InGraph)
```

Передаёт управление CloseDocumentTab с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает CloseDocumentTab(InGraph)
```

<a id="sym-390725"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 244 · function

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraSystemEditorDocumentsViewModel::GetSystemViewModel() const
```

AST · строки 244–249

```
246 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
247 Вызывает checkf(SystemViewModel.IsValid(), TEXT("SystemViewModel destroyed before system editor document view model."))
248 Возвращает SystemViewModel.ToSharedRef()
```

<a id="sym-390726"></a>

## UNiagaraSystemEditorDocumentsViewModel::InitializePreTabManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 251 · function

```
void UNiagaraSystemEditorDocumentsViewModel::InitializePreTabManager(TSharedPtr<FNiagaraSystemToolkit> InToolkit)
```

AST · строки 251–269

```
253 Записывает в DocumentManager значение MakeShareable(new FDocumentTracker)
254 Вызывает DocumentManager->Initialize(InToolkit)
260 Объявляет — TSharedRef<FDocumentTabFactory> GraphEditorFactory = MakeShared<FDocumentTabFactory_NiagaraScratchPad>( InToolkit, FDocumentTabFactory_NiagaraScratchPad::FOnCreateGraphEditorWidget::CreateUObject(this, &UNiagaraSystemEditorDocumentsViewModel::CreateGraphEditorWidget) );
266 Записывает в GraphEditorTabFactoryPtr значение GraphEditorFactory
267 Вызывает DocumentManager->RegisterDocumentFactory(GraphEditorFactory)
```

<a id="sym-390727"></a>

## UNiagaraSystemEditorDocumentsViewModel::InitializePostTabManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 271 · function

```
void UNiagaraSystemEditorDocumentsViewModel::InitializePostTabManager(TSharedPtr<FNiagaraSystemToolkit> InToolkit)
```

AST · строки 271–280

```
273 Записывает в TabManager значение InToolkit->GetTabManager()
275 Если (DocumentManager.IsValid())
277   Вызывает DocumentManager->SetTabManager(InToolkit->GetTabManager().ToSharedRef())
279 Записывает в SystemGraphSelectionVMWeak значение InToolkit->GetSystemGraphSelectionViewModel()
```

<a id="sym-390728"></a>

## UNiagaraSystemEditorDocumentsViewModel::DrawAttentionToPrimaryDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 282 · function

```
void UNiagaraSystemEditorDocumentsViewModel::DrawAttentionToPrimaryDocument()
```

AST · строки 282–298

```
285 Объявляет — TSharedPtr<SDockTab> ActiveTab = GetActiveDocumentTab().Pin();
286 Если (ActiveTab.IsValid())
288   Если (ActiveTab->GetLayoutIdentifier().TabType != PrimaryDocumentTabId && TabManager.IsValid())
290     Объявляет — TSharedPtr<SDockTab> FoundPrimaryDocumentTab = TabManager->FindExistingLiveTab(PrimaryDocumentTabId);
291     Если (FoundPrimaryDocumentTab.IsValid())
293       Вызывает FoundPrimaryDocumentTab->DrawAttention()
294       Вызывает FoundPrimaryDocumentTab->ActivateInParent(ETabActivationCause::SetDirectly)
```

<a id="sym-390729"></a>

## UNiagaraSystemEditorDocumentsViewModel::CreateGraphEditorWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 301 · function

```
TSharedRef<SNiagaraScratchPadScriptEditor> UNiagaraSystemEditorDocumentsViewModel::CreateGraphEditorWidget(TSharedRef<FTabInfo> InTabInfo,UEdGraph * InGraph)
```

AST · строки 301–318

```
303 Объявляет — TSharedRef<FNiagaraScratchPadScriptViewModel> GraphViewModel = MakeShared<FNiagaraScratchPadScriptViewModel>(false);
305 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchPadViewModel : GetSystemViewModel()->GetScriptScratchPadViewModel()->GetScriptViewModels())
307   Если (ScratchPadViewModel->GetGraphViewModel()->GetGraph() == InGraph)
309     Записывает в GraphViewModel значение ScratchPadViewModel
310     Выходит из ближайшего цикла или switch — break;
314 Объявляет — TSharedRef<SNiagaraScratchPadScriptEditor> Editor = SNew(SNiagaraScratchPadScriptEditor, GraphViewModel);
316 Вызывает Editor->SetTag(FName("ScratchPadScriptEditor"))
317 Возвращает Editor
```

<a id="sym-390730"></a>

## UNiagaraSystemEditorDocumentsViewModel::OpenDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 322 · function

```
TSharedPtr<SDockTab> UNiagaraSystemEditorDocumentsViewModel::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

AST · строки 322–333

```
324 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
325 Если (DocumentManager.IsValid())
327   Возвращает DocumentManager->OpenDocument(Payload, Cause)
329 Иначе
331   Возвращает nullptr
```

<a id="sym-390731"></a>

## UNiagaraSystemEditorDocumentsViewModel::NavigateTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 335 · function

```
void UNiagaraSystemEditorDocumentsViewModel::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

Передаёт управление OpenDocument с аргументами nullptr, InCause. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает OpenDocument(nullptr, InCause)
```

<a id="sym-390732"></a>

## UNiagaraSystemEditorDocumentsViewModel::CloseDocumentTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 340 · function

```
void UNiagaraSystemEditorDocumentsViewModel::CloseDocumentTab(const UObject * DocumentID)
```

AST · строки 340–348

```
342 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
343 Если (DocumentManager.IsValid())
345   Вызывает DocumentManager->CloseTab(Payload)
346   Вызывает DocumentManager->CleanInvalidTabs()
```

<a id="sym-390733"></a>

## UNiagaraSystemEditorDocumentsViewModel::FindOpenTabsContainingDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 351 · function

```
bool UNiagaraSystemEditorDocumentsViewModel::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

AST · строки 351–363

```
353 Объявляет — int32 StartingCount = Results.Num();
355 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
356 Если (DocumentManager.IsValid())
358   Вызывает DocumentManager->FindMatchingTabs(Payload, /*inout*/ Results)
362 Возвращает (StartingCount != Results.Num())
```

<a id="sym-390734"></a>

## UNiagaraSystemEditorDocumentsViewModel::SetActiveDocumentTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 365 · function

```
void UNiagaraSystemEditorDocumentsViewModel::SetActiveDocumentTab(TSharedPtr<SDockTab> Tab)
```

AST · строки 365–381

```
367 Если (ActiveDocumentTab != Tab)
369   Записывает в ActiveDocumentTab значение Tab
370   Записывает в ActiveDocumentTabScriptViewModel значение GetActiveScratchPadViewModelIfSet()
372   Вызывает ActiveDocChangedDelegate.Broadcast(Tab)
375   Объявляет — INiagaraParameterPanelViewModel* PanelVM = GetSystemViewModel()->GetParameterPanelViewModel();
376   Если (PanelVM)
378     Вызывает PanelVM->RefreshNextTick()
```

<a id="sym-390735"></a>

## UNiagaraSystemEditorDocumentsViewModel::IsPrimaryDocumentActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 383 · function

```
bool UNiagaraSystemEditorDocumentsViewModel::IsPrimaryDocumentActive() const
```

AST · строки 383–391

```
385 Объявляет — TSharedPtr<SDockTab> Tab = ActiveDocumentTab.Pin();
386 Если (Tab.IsValid() && (Tab->GetLayoutIdentifier().TabType == PrimaryDocumentTabId || PrimaryDocumentTabId.IsNone()))
388   Возвращает true
390 Возвращает false
```

<a id="sym-390736"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetScratchPadViewModelFromGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 394 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraSystemEditorDocumentsViewModel::GetScratchPadViewModelFromGraph(FNiagaraSystemViewModel * InSysViewModel,UEdGraph * InTargetGraph)
```

AST · строки 394–422

```
396 Если (InSysViewModel && InTargetGraph)
398   Объявляет — UNiagaraScript* Script = InTargetGraph->GetTypedOuter<UNiagaraScript>();
399   Объявляет — UNiagaraScratchPadViewModel* ScratchViewModel = InSysViewModel->GetScriptScratchPadViewModel();
400   Если (ScratchViewModel && Script)
402     Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchScriptViewModel : ScratchViewModel->GetScriptViewModels())
404       Если (ScratchScriptViewModel->IsValid() == false)
406         Переходит к следующей итерации — continue;
409       Объявляет — UNiagaraScript* EditScript = ScratchScriptViewModel->GetGraphViewModel()->GetScriptSource()->GetTypedOuter<UNiagaraScript>();
410       Если (EditScript == Script)
412         Возвращает ScratchScriptViewModel
414       Иначе
414         Если (ScratchScriptViewModel->GetOriginalScript() == Script)
416           Возвращает ScratchScriptViewModel
421 Возвращает nullptr
```

<a id="sym-390737"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetActiveScratchPadViewModelIfSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemEditorDocumentsViewModel.cpp, строка 425 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraSystemEditorDocumentsViewModel::GetActiveScratchPadViewModelIfSet()
```

AST · строки 425–440

```
427 Объявляет — TSharedPtr<SDockTab> Tab = ActiveDocumentTab.Pin();
429 Если (Tab.IsValid() && Tab->GetContent()->GetTag() == "ScratchPadScriptEditor")
431   Объявляет — TSharedRef<SNiagaraScratchPadScriptEditor> GraphEditor = StaticCastSharedRef<SNiagaraScratchPadScriptEditor>(Tab->GetContent());
432   Если (GraphEditor->GetGraphEditor())
434     Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemVM = SystemViewModelWeak.Pin();
435     Возвращает GetScratchPadViewModelFromGraph(SystemVM.Get(), GraphEditor->GetGraphEditor()->GetCurrentGraph())
439 Возвращает nullptr
```

<a id="sym-390738"></a>

## FNiagaraSystemGraphSelectionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemGraphSelectionViewModel.cpp, строка 15 · function

```
void FNiagaraSystemGraphSelectionViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 15–21

```
17 Записывает в SystemViewModelWeak значение InSystemViewModel
18 Вызывает InSystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().AddSP(this, &FNiagaraSystemGraphSelectionViewModel::RefreshSelectedEmitterScriptGraphs)
19 Вызывает InSystemViewModel->OnEmitterHandleViewModelsChanged().AddSP(this, &FNiagaraSystemGraphSelectionViewModel::RefreshSelectedEmitterScriptGraphs)
20 Вызывает RefreshSelectedEmitterScriptGraphs()
```

<a id="sym-390739"></a>

## FNiagaraSystemGraphSelectionViewModel::GetSelectedEmitterScriptGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemGraphSelectionViewModel.cpp, строка 23 · function

```
const TArray<TWeakObjectPtr<UNiagaraGraph>> FNiagaraSystemGraphSelectionViewModel::GetSelectedEmitterScriptGraphs() const
```

AST · строки 23–26

```
25 Возвращает SelectedEmitterScriptGraphs
```

<a id="sym-390740"></a>

## FNiagaraSystemGraphSelectionViewModel::RefreshSelectedEmitterScriptGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemGraphSelectionViewModel.cpp, строка 28 · function

```
void FNiagaraSystemGraphSelectionViewModel::RefreshSelectedEmitterScriptGraphs()
```

AST · строки 28–50

```
30 Вызывает SelectedEmitterScriptGraphs.Reset()
32 Объявляет — const TArray<FGuid>& SelectedEmitterHandleIds = GetSystemSelectionViewModel()->GetSelectedEmitterHandleIds();
34 Если (SelectedEmitterHandleIds.Num() > 0)
36   Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = GetSystemViewModel()->GetEmitterHandleViewModels();
37   Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
39     Если (SelectedEmitterHandleIds.Contains(EmitterHandleViewModel->GetId()))
41       Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandleViewModel->GetEmitterHandle()->GetEmitterData())
43         Вызывает SelectedEmitterScriptGraphs.Add(static_cast<UNiagaraScriptSource*>(EmitterData->GraphSource)->NodeGraph)
49 Вызывает OnSelectedEmitterScriptGraphsRefreshedDelegate.Broadcast()
```

<a id="sym-390741"></a>

## FNiagaraSystemGraphSelectionViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemGraphSelectionViewModel.cpp, строка 52 · function

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraSystemGraphSelectionViewModel::GetSystemViewModel()
```

AST · строки 52–57

```
54 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
55 Вызывает checkf(SystemViewModel.IsValid(), TEXT("Owning system viewmodel destroyed before system graph selection viewmodel."))
56 Возвращает SystemViewModel.ToSharedRef()
```

<a id="sym-390742"></a>

## FNiagaraSystemGraphSelectionViewModel::GetSystemSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemGraphSelectionViewModel.cpp, строка 59 · function

```
UNiagaraSystemSelectionViewModel * FNiagaraSystemGraphSelectionViewModel::GetSystemSelectionViewModel()
```

AST · строки 59–62

```
61 Возвращает GetSystemViewModel()->GetSelectionViewModel()
```

<a id="sym-390743"></a>

## UNiagaraSystemScalabilityViewModel::UNiagaraSystemScalabilityViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScalabilityViewModel.cpp, строка 19 · function

```
UNiagaraSystemScalabilityViewModel::UNiagaraSystemScalabilityViewModel()
```

AST · строки 19–22

```
20 Инициализирует — : SystemViewModel(nullptr)
21 Пустое тело функции.
```

<a id="sym-390744"></a>

## UNiagaraSystemScalabilityViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScalabilityViewModel.cpp, строка 24 · function

```
void UNiagaraSystemScalabilityViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 24–29

```
26 Записывает в SystemViewModel значение InSystemViewModel
28 Записывает в PreviewPlatforms значение MakeShared<FNiagaraPlatformSet>(FNiagaraPlatformSet::CreateQualityLevelMask(3))
```

<a id="sym-390745"></a>

## UNiagaraSystemScalabilityViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScalabilityViewModel.cpp, строка 31 · function

```
bool UNiagaraSystemScalabilityViewModel::IsValid() const
```

Результат определяет оператор != для левого операнда SystemViewModel и правого операнда nullptr.

AST · строки 31–34

```
33 Возвращает SystemViewModel != nullptr
```

<a id="sym-390746"></a>

## UNiagaraSystemScalabilityViewModel::IsActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScalabilityViewModel.cpp, строка 36 · function

```
bool UNiagaraSystemScalabilityViewModel::IsActive() const
```

AST · строки 36–39

```
38 Возвращает GetSystemViewModel().Pin()->GetWorkflowMode() == FNiagaraSystemToolkitModeBase::ScalabilityModeName
```

<a id="sym-390747"></a>

## UNiagaraSystemScalabilityViewModel::UpdatePreviewDeviceProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScalabilityViewModel.cpp, строка 41 · function

```
void UNiagaraSystemScalabilityViewModel::UpdatePreviewDeviceProfile(UDeviceProfile * DeviceProfile)
```

AST · строки 41–57

```
43 Если (DeviceProfile)
45   Записывает в PreviewDeviceProfile значение DeviceProfile
47 Иначе
49   Вызывает PreviewDeviceProfile.Reset()
52 Вызывает FNiagaraPlatformSet::InvalidateCachedData()
53 Вызывает GetSystemViewModel().Pin()->GetSystem().UpdateScalability()
56 Вызывает GetSystemViewModel().Pin()->ResetSystem(FNiagaraSystemViewModel::ETimeResetMode::AllowResetTime, FNiagaraSystemViewModel::EMultiResetMode::ResetThisInstance, FNiagaraSystemViewModel::EReinitMode::ReinitializeSystem)
```

<a id="sym-390748"></a>

## UNiagaraSystemScalabilityViewModel::UpdatePreviewQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScalabilityViewModel.cpp, строка 59 · function

```
void UNiagaraSystemScalabilityViewModel::UpdatePreviewQualityLevel(int32 QualityLevel)
```

AST · строки 59–69

```
61 Записывает в PreviewPlatforms->QualityLevelMask значение 0
62 Вызывает PreviewPlatforms->SetEnabledForEffectQuality(QualityLevel, true)
64 Вызывает FNiagaraPlatformSet::InvalidateCachedData()
65 Вызывает GetSystemViewModel().Pin()->GetSystem().UpdateScalability()
68 Вызывает GetSystemViewModel().Pin()->ResetSystem(FNiagaraSystemViewModel::ETimeResetMode::AllowResetTime, FNiagaraSystemViewModel::EMultiResetMode::ResetThisInstance, FNiagaraSystemViewModel::EReinitMode::ReinitializeSystem)
```

<a id="sym-390749"></a>

## UNiagaraSystemScalabilityViewModel::IsPlatformActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScalabilityViewModel.cpp, строка 71 · function

```
bool UNiagaraSystemScalabilityViewModel::IsPlatformActive(const FNiagaraPlatformSet & PlatformSet)
```

AST · строки 71–77

```
73 Объявляет — TOptional<TObjectPtr<UDeviceProfile>> DeviceProfile = GetPreviewDeviceProfile();
74 Объявляет — UDeviceProfileManager& DeviceProfileManager = UDeviceProfileManager::Get();
75 Объявляет — int32 PreviewQualityLevel = FNiagaraPlatformSet::QualityLevelFromMask(PreviewPlatforms->QualityLevelMask);
76 Возвращает PlatformSet.IsEnabled(DeviceProfile.Get(DeviceProfileManager.GetActiveProfile()), PreviewQualityLevel, true).bIsActive
```

<a id="sym-390750"></a>

## FNiagaraSystemScriptViewModel::FNiagaraSystemScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 17 · function

```
FNiagaraSystemScriptViewModel::FNiagaraSystemScriptViewModel(bool bInIsForDataProcessingOnly)
```

AST · строки 17–20

```
18 Инициализирует — : FNiagaraScriptViewModel(NSLOCTEXT("SystemScriptViewModel", "GraphName", "System"), ENiagaraParameterEditMode::EditAll, bInIsForDataProcessingOnly)
19 Пустое тело функции.
```

<a id="sym-390751"></a>

## FNiagaraSystemScriptViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 22 · function

```
void FNiagaraSystemScriptViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 22–32

```
24 Записывает в SystemViewModelWeak значение InSystemViewModel
26 Объявляет — UNiagaraSystem* System = GetSystem();
27 Если (ensure(System))
29   Вызывает SetScript(FVersionedNiagaraScript(System->GetSystemSpawnScript()))
30   Вызывает System->OnSystemCompiled().AddSP(this, &FNiagaraSystemScriptViewModel::OnSystemVMCompiled)
```

<a id="sym-390752"></a>

## FNiagaraSystemScriptViewModel::~FNiagaraSystemScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 34 · function

```
FNiagaraSystemScriptViewModel::~FNiagaraSystemScriptViewModel()
```

AST · строки 34–40

```
36 Если (UNiagaraSystem* System = GetSystem())
38   Вызывает System->OnSystemCompiled().RemoveAll(this)
```

<a id="sym-390753"></a>

## FNiagaraSystemScriptViewModel::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 42 · function

```
TSharedPtr<IAssetReferenceFilter> FNiagaraSystemScriptViewModel::MakeAssetReferenceFilter() const
```

AST · строки 42–55

```
44 Если (const UNiagaraSystem* System = GetSystem())
46   Если (GEditor)
48     Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
49     Вызывает AssetReferenceFilterContext.AddReferencingAsset(System)
50     Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
54 Возвращает {}
```

<a id="sym-390754"></a>

## FNiagaraSystemScriptViewModel::OnSystemVMCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 57 · function

```
void FNiagaraSystemScriptViewModel::OnSystemVMCompiled(UNiagaraSystem * InSystem)
```

AST · строки 57–167

```
60 Объявляет — UNiagaraSystem* System = GetSystem();
61 Если (!ensure(System) || InSystem != System)
63   Завершает вызов без значения
67 Объявляет — TArray<ENiagaraScriptCompileStatus> InCompileStatuses;
68 Объявляет — TArray<FString> InCompileErrors;
69 Объявляет — TArray<FString> InCompilePaths;
70 Объявляет — TArray<TPair<ENiagaraScriptUsage, int32> > InUsages;
72 Объявляет — ENiagaraScriptCompileStatus AggregateStatus = ENiagaraScriptCompileStatus::NCS_UpToDate;
73 Объявляет — FString AggregateErrors;
75 Объявляет — TArray<UNiagaraScript*> SystemScripts;
76 Объявляет — TArray<bool> ScriptsEnabled;
77 Вызывает SystemScripts.Add(InSystem->GetSystemSpawnScript())
78 Вызывает SystemScripts.Add(InSystem->GetSystemUpdateScript())
79 Вызывает ScriptsEnabled.Add(true)
80 Вызывает ScriptsEnabled.Add(true)
82 Перебор — for (const FNiagaraEmitterHandle& Handle : InSystem->GetEmitterHandles())
85   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
86   Если (EmitterData == nullptr)
88     Переходит к следующей итерации — continue;
90   Объявляет — int32 NumScripts = SystemScripts.Num();
91   Вызывает EmitterData->GetScripts(SystemScripts, true)
92   Цикл — for (; NumScripts < SystemScripts.Num(); NumScripts++)
94     Если (Handle.GetIsEnabled())
96       Вызывает ScriptsEnabled.Add(true)
98     Иначе
100       Вызывает ScriptsEnabled.Add(false)
105 Вызывает check(ScriptsEnabled.Num() == SystemScripts.Num())
107 Объявляет — int32 EventsFound = 0;
108 Цикл — for (int32 i = 0; i < SystemScripts.Num(); i++)
110   Объявляет — UNiagaraScript* Script = SystemScripts[i];
111   Если (Script != nullptr && Script->GetVMExecutableData().IsValid() && ScriptsEnabled[i])
113     Вызывает InCompileStatuses.Add(Script->GetVMExecutableData().LastCompileStatus)
114     Вызывает InCompileErrors.Add(Script->GetVMExecutableData().ErrorMsg)
115     Вызывает InCompilePaths.Add(Script->GetPathName())
117     Если (Script->GetUsage() == ENiagaraScriptUsage::ParticleEventScript)
119       Вызывает InUsages.Add(TPair<ENiagaraScriptUsage, int32>(Script->GetUsage(), EventsFound))
120       Операция — EventsFound++
122     Иначе
124       Вызывает InUsages.Add(TPair<ENiagaraScriptUsage, int32>(Script->GetUsage(), 0))
127   Иначе
127     Если (Script != nullptr && ScriptsEnabled[i] == false)
129       Вызывает InCompileStatuses.Add(ENiagaraScriptCompileStatus::NCS_UpToDate)
130       Вызывает InCompileErrors.Add(FString())
131       Вызывает InCompilePaths.Add(Script->GetPathName())
133       Если (Script->GetUsage() == ENiagaraScriptUsage::ParticleEventScript)
135         Вызывает InUsages.Add(TPair<ENiagaraScriptUsage, int32>(Script->GetUsage(), EventsFound))
136         Операция — EventsFound++
138       Иначе
140         Вызывает InUsages.Add(TPair<ENiagaraScriptUsage, int32>(Script->GetUsage(), 0))
143     Иначе
145       Вызывает InCompileStatuses.Add(ENiagaraScriptCompileStatus::NCS_Unknown)
146       Вызывает InCompileErrors.Add(TEXT("Invalid script pointer!"))
147       Вызывает InCompilePaths.Add(TEXT("Unknown..."))
148       Вызывает InUsages.Add(TPair<ENiagaraScriptUsage, int32>(ENiagaraScriptUsage::Function, 0))
152 Цикл — for (int32 i = 0; i < InCompileStatuses.Num(); i++)
154   Записывает в AggregateStatus значение FNiagaraEditorUtilities::UnionCompileStatus(AggregateStatus, InCompileStatuses[i])
155   Обновляет AggregateErrors операцией += с InCompilePaths[i] + TEXT(" ") + FNiagaraEditorUtilities::StatusToText(InCompileStatuses[i]).ToString() + TEXT("\n")
156   Обновляет AggregateErrors операцией += с InCompileErrors[i] + TEXT("\n")
159 Вызывает UpdateCompileStatus(AggregateStatus, AggregateErrors, InCompileStatuses, InCompileErrors, InCompilePaths, SystemScripts)
161 Записывает в LastCompileStatus значение AggregateStatus
163 Если (OnSystemCompiledDelegate.IsBound())
165   Вызывает OnSystemCompiledDelegate.Broadcast()
```

<a id="sym-390755"></a>

## FNiagaraSystemScriptViewModel::OnSystemCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 169 · function

```
FNiagaraSystemScriptViewModel::FOnSystemCompiled & FNiagaraSystemScriptViewModel::OnSystemCompiled()
```

Границы Ctags · строки 169–172

```
171 Возвращает OnSystemCompiledDelegate
```

<a id="sym-390756"></a>

## FNiagaraSystemScriptViewModel::CompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 174 · function

```
void FNiagaraSystemScriptViewModel::CompileSystem(bool bForce)
```

AST · строки 174–181

```
176 Объявляет — UNiagaraSystem* System = GetSystem();
177 Если (ensure(System))
179   Вызывает System->RequestCompile(bForce)
```

<a id="sym-390757"></a>

## FNiagaraSystemScriptViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.cpp, строка 183 · function

```
ENiagaraScriptCompileStatus FNiagaraSystemScriptViewModel::GetLatestCompileStatus(FGuid VersionGuid)
```

AST · строки 183–222

```
185 Объявляет — UNiagaraSystem* System = GetSystem();
186 Если (ensure(System))
188   Объявляет — TArray<UNiagaraScript*> SystemScripts;
189   Вызывает SystemScripts.Add(System->GetSystemSpawnScript())
190   Вызывает SystemScripts.Add(System->GetSystemUpdateScript())
192   Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
194     Если (Handle.GetIsEnabled())
196       Вызывает Handle.GetEmitterData()->GetScripts(SystemScripts, true)
200   Объявляет — bool bDirty = false;
201   Цикл — for (int32 i = 0; i < SystemScripts.Num(); i++)
203     Если (!SystemScripts[i])
205       Переходит к следующей итерации — continue;
208     Если (SystemScripts[i]->IsCompilable() && !SystemScripts[i]->AreScriptAndSourceSynchronized(VersionGuid))
210       Записывает в bDirty значение true
211       Выходит из ближайшего цикла или switch — break;
215   Если (bDirty)
217     Возвращает ENiagaraScriptCompileStatus::NCS_Dirty
221 Возвращает LastCompileStatus
```

<a id="sym-390758"></a>

## FNiagaraSystemScriptViewModel::FNiagaraSystemScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 19 · prototype

```
FNiagaraSystemScriptViewModel::FNiagaraSystemScriptViewModel(bool bInIsForDataProcessingOnly)
```

[Разбор связанной реализации](symbols-0391.md#sym-390750)

<a id="sym-390759"></a>

## FNiagaraSystemScriptViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 21 · prototype

```
void FNiagaraSystemScriptViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390751)

<a id="sym-390760"></a>

## FNiagaraSystemScriptViewModel::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 25 · prototype

```
TSharedPtr<IAssetReferenceFilter> FNiagaraSystemScriptViewModel::MakeAssetReferenceFilter() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390753)

<a id="sym-390761"></a>

## FNiagaraSystemScriptViewModel::OnSystemCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 27 · prototype

```
FOnSystemCompiled & FNiagaraSystemScriptViewModel::OnSystemCompiled()
```

[Разбор связанной реализации](symbols-0391.md#sym-390755)

<a id="sym-390762"></a>

## FNiagaraSystemScriptViewModel::CompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 29 · prototype

```
void FNiagaraSystemScriptViewModel::CompileSystem(bool bForce)
```

[Разбор связанной реализации](symbols-0391.md#sym-390756)

<a id="sym-390763"></a>

## FNiagaraSystemScriptViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 31 · prototype

```
ENiagaraScriptCompileStatus FNiagaraSystemScriptViewModel::GetLatestCompileStatus(FGuid VersionGuid=FGuid ())
```

[Разбор связанной реализации](symbols-0391.md#sym-390757)

<a id="sym-390764"></a>

## FNiagaraSystemScriptViewModel::OnSystemVMCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 35 · prototype

```
void FNiagaraSystemScriptViewModel::OnSystemVMCompiled(UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0391.md#sym-390754)

<a id="sym-390765"></a>

## FNiagaraSystemScriptViewModel::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemScriptViewModel.h, строка 37 · function

```
UNiagaraSystem * FNiagaraSystemScriptViewModel::GetSystem() const
```

AST · строки 37–45

```
39 Если (const TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin())
41   Возвращает &SystemViewModel->GetSystem()
44 Возвращает nullptr
```

<a id="sym-390766"></a>

## StackEntryToEmitterGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 18 · function

```
FGuid StackEntryToEmitterGuid(UNiagaraStackEntry * StackEntry)
```

AST · строки 18–29

```
20 Если (StackEntry->GetEmitterViewModel().IsValid())
22   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = StackEntry->GetSystemViewModel()->GetEmitterHandleViewModelForEmitter(StackEntry->GetEmitterViewModel()->GetEmitter());
23   Если (EmitterHandleViewModel.IsValid())
25     Возвращает EmitterHandleViewModel->GetId()
28 Возвращает FGuid()
```

<a id="sym-390767"></a>

## UNiagaraSystemSelectionViewModel::FSelectionEntry::FSelectionEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 31 · function

```
UNiagaraSystemSelectionViewModel::FSelectionEntry::FSelectionEntry(UNiagaraStackEntry * SelectedEntry)
```

Границы Ctags · строки 31–36

```
35 Пустое тело функции.
```

<a id="sym-390768"></a>

## UNiagaraSystemSelectionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 38 · function

```
void UNiagaraSystemSelectionViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 38–55

```
40 Записывает в SystemViewModelWeak значение InSystemViewModel
42 Записывает в StackSelection значение NewObject<UNiagaraStackSelection>(this)
43 Вызывает StackSelection->Initialize(UNiagaraStackEntry::FRequiredEntryData( InSystemViewModel, TSharedPtr<FNiagaraEmitterViewModel>(), UNiagaraStackEntry::FExecutionCategoryNames::System, UNiagaraStackEntry::FExecutionSubcategoryNames::Settings, InSystemViewModel->GetEditorData().GetStackEditorData()))
50 Записывает в SelectionStackViewModel значение NewObject<UNiagaraStackViewModel>(this)
51 Вызывает SelectionStackViewModel->InitializeWithRootEntry(StackSelection)
53 Записывает в bSystemIsSelected значение false
54 Записывает в bRefreshIsPending значение false
```

<a id="sym-390769"></a>

## UNiagaraSystemSelectionViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 57 · function

```
void UNiagaraSystemSelectionViewModel::Finalize()
```

AST · строки 57–72

```
59 Вызывает SystemViewModelWeak.Reset()
61 Если (StackSelection != nullptr)
63   Вызывает StackSelection->Finalize()
64   Записывает в StackSelection значение nullptr
67 Если (SelectionStackViewModel != nullptr)
69   Вызывает SelectionStackViewModel->Finalize()
70   Записывает в SelectionStackViewModel значение nullptr
```

<a id="sym-390770"></a>

## UNiagaraSystemSelectionViewModel::ContainsEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 74 · function

```
bool UNiagaraSystemSelectionViewModel::ContainsEntry(UNiagaraStackEntry * StackEntry) const
```

AST · строки 74–84

```
76 Перебор — for (const FSelectionEntry& SelectionEntry : SelectionEntries)
78   Если (SelectionEntry.Entry == StackEntry)
80     Возвращает true
83 Возвращает false
```

<a id="sym-390771"></a>

## UNiagaraSystemSelectionViewModel::GetSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 86 · function

```
void UNiagaraSystemSelectionViewModel::GetSelectedEntries(TArray<UNiagaraStackEntry * > & OutSelectedEntries) const
```

AST · строки 86–92

```
88 Перебор — for (const FSelectionEntry& SelectionEntry : SelectionEntries)
90   Вызывает OutSelectedEntries.Add(SelectionEntry.Entry.Get())
```

<a id="sym-390772"></a>

## UNiagaraSystemSelectionViewModel::GetSystemIsSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 94 · function

```
bool UNiagaraSystemSelectionViewModel::GetSystemIsSelected() const
```

AST · строки 94–97

```
96 Возвращает bSystemIsSelected
```

<a id="sym-390773"></a>

## UNiagaraSystemSelectionViewModel::GetSelectedEmitterHandleIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 99 · function

```
const TArray<FGuid> & UNiagaraSystemSelectionViewModel::GetSelectedEmitterHandleIds() const
```

Границы Ctags · строки 99–102

```
101 Возвращает SelectedEmitterHandleIds
```

<a id="sym-390774"></a>

## UNiagaraSystemSelectionViewModel::UpdateSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 104 · function

```
void UNiagaraSystemSelectionViewModel::UpdateSelectedEntries(const TArray<UNiagaraStackEntry * > InSelectedEntries,const TArray<UNiagaraStackEntry * > InDeselectedEntries,bool bClearCurrentSelection)
```

AST · строки 104–137

```
106 Объявляет — bool bSelectionChanged = false;
107 Если (bClearCurrentSelection)
109   Вызывает SelectionEntries.Empty()
110   Записывает в bSelectionChanged значение true
112 Иначе
114   Перебор — for (UNiagaraStackEntry* DeselectedEntry : InDeselectedEntries)
116     Если (ContainsEntry(DeselectedEntry))
118       Вызывает RemoveEntryFromSelectionInternal(DeselectedEntry)
119       Записывает в bSelectionChanged значение true
124 Перебор — for (UNiagaraStackEntry* SelectedEntry : InSelectedEntries)
126   Если (ContainsEntry(SelectedEntry) == false)
128     Вызывает SelectionEntries.Add(FSelectionEntry(SelectedEntry))
129     Записывает в bSelectionChanged значение true
133 Если (bSelectionChanged)
135   Вызывает UpdateExternalSelectionState()
```

<a id="sym-390775"></a>

## UNiagaraSystemSelectionViewModel::GetSelectionStackViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 139 · function

```
UNiagaraStackViewModel * UNiagaraSystemSelectionViewModel::GetSelectionStackViewModel()
```

AST · строки 139–142

```
141 Возвращает SelectionStackViewModel
```

<a id="sym-390776"></a>

## UNiagaraSystemSelectionViewModel::EmptySelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 144 · function

```
void UNiagaraSystemSelectionViewModel::EmptySelection()
```

AST · строки 144–151

```
146 Если (SelectionEntries.Num() > 0)
148   Вызывает SelectionEntries.Empty()
149   Вызывает UpdateExternalSelectionState()
```

<a id="sym-390777"></a>

## UNiagaraSystemSelectionViewModel::RemoveEntriesFromSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 153 · function

```
void UNiagaraSystemSelectionViewModel::RemoveEntriesFromSelection(const TArray<UNiagaraStackEntry * > & InEntriesToRemove)
```

AST · строки 153–174

```
155 Объявляет — TArray<UNiagaraStackEntry*> EntriesToDeselect;
156 Перебор — for (FSelectionEntry& SelectionEntry : SelectionEntries)
158   Если (InEntriesToRemove.Contains(SelectionEntry.Entry.Get()))
160     Вызывает EntriesToDeselect.Add(SelectionEntry.Entry.Get())
164 Объявляет — bool bSelectionChanged = EntriesToDeselect.Num() > 0;
165 Перебор — for (UNiagaraStackEntry* EntryToDeselect : EntriesToDeselect)
167   Вызывает RemoveEntryFromSelectionInternal(EntryToDeselect)
170 Если (bSelectionChanged)
172   Вызывает UpdateExternalSelectionState()
```

<a id="sym-390778"></a>

## UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionByDisplayedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 176 · function

```
void UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionByDisplayedObject(const UObject * InObject)
```

AST · строки 176–197

```
178 Объявляет — TArray<UNiagaraStackEntry*> EntriesToDeselect;
179 Перебор — for (FSelectionEntry& SelectionEntry : SelectionEntries)
181   Если (SelectionEntry.Entry->GetDisplayedObject() == InObject)
183     Вызывает EntriesToDeselect.Add(SelectionEntry.Entry.Get())
187 Объявляет — bool bSelectionChanged = EntriesToDeselect.Num() > 0;
188 Перебор — for (UNiagaraStackEntry* EntryToDeselect : EntriesToDeselect)
190   Вызывает RemoveEntryFromSelectionInternal(EntryToDeselect)
193 Если (bSelectionChanged)
195   Вызывает UpdateExternalSelectionState()
```

<a id="sym-390779"></a>

## UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectsDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 199 · function

```
void UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectsDeferred(const TArray<const UObject * > & InObjects)
```

AST · строки 199–205

```
201 Перебор — for (const UObject* InObject : InObjects)
203   Вызывает DeferredDisplayedObjectKeysToAddToSelection.Add(FObjectKey(InObject))
```

<a id="sym-390780"></a>

## UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 207 · function

```
void UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectDeferred(const UObject * InObject)
```

AST · строки 207–212

```
209 Объявляет — TArray<const UObject*> InObjects;
210 Вызывает InObjects.Add(InObject)
211 Вызывает AddEntriesToSelectionByDisplayedObjectsDeferred(InObjects)
```

<a id="sym-390781"></a>

## UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectKeysDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 214 · function

```
void UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectKeysDeferred(const TArray<FObjectKey> & InObjectKeys)
```

Передаёт управление DeferredDisplayedObjectKeysToAddToSelection.Append с аргументами InObjectKeys. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает DeferredDisplayedObjectKeysToAddToSelection.Append(InObjectKeys)
```

<a id="sym-390782"></a>

## UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectKeyDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 219 · function

```
void UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectKeyDeferred(const FObjectKey & InObjectKey)
```

Передаёт управление DeferredDisplayedObjectKeysToAddToSelection.Add с аргументами InObjectKey. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает DeferredDisplayedObjectKeysToAddToSelection.Add(InObjectKey)
```

<a id="sym-390783"></a>

## UNiagaraSystemSelectionViewModel::AddEntryToSelectionBySelectionIdDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 224 · function

```
void UNiagaraSystemSelectionViewModel::AddEntryToSelectionBySelectionIdDeferred(const FGuid & InSelectionId)
```

Передаёт управление DeferredSelectionIdsToAddToSelection.Add с аргументами InSelectionId. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает DeferredSelectionIdsToAddToSelection.Add(InSelectionId)
```

<a id="sym-390784"></a>

## CollectGroupAndItemEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 229 · function

```
void CollectGroupAndItemEntries(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,TMap<FGuid,TMap<FString,UNiagaraStackEntry * >> & OutEmitterGuidToEntryKeyToEntryMap)
```

AST · строки 229–256

```
231 Объявляет — auto CollectFromStackViewModel = [](FGuid EmitterGuid, UNiagaraStackViewModel* StackViewModel, TMap<FGuid, TMap<FString, UNiagaraStackEntry*>>& OutEmitterGuidToEntryKeyToEntryMap) { TArray<UNiagaraStackEntry*> EntriesToCheck; EntriesToCheck.Add(StackViewModel->GetRootEntry()); TMap<FString, UNiagaraStackEntry*>& EntryKeyToEntryMap = OutEmitterGuidToEntryKeyToEntryMap.FindOrAdd(EmitterGuid); while (EntriesToCheck.Num() > 0) { UNiagaraStackEntry* Entry = EntriesToCheck[EntriesToCheck.Num() - 1]; EntriesToCheck.RemoveAt(EntriesToCheck.Num() - 1); if (Entry->IsA<UNiagaraStackItemGroup>() || Entry->IsA<UNiagaraStackItem>() || Entry->IsA<UNiagaraStackRoot>()) { EntryKeyToEntryMap.Add(Entry->GetStackEditorDataKey(), Entry); } Entry->GetUnfilteredChildren(EntriesToCheck); } };
251 Вызывает CollectFromStackViewModel(FGuid(), SystemViewModel->GetSystemStackViewModel(), OutEmitterGuidToEntryKeyToEntryMap)
252 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
254   Вызывает CollectFromStackViewModel(EmitterHandleViewModel->GetId(), EmitterHandleViewModel->GetEmitterStackViewModel(), OutEmitterGuidToEntryKeyToEntryMap)
```

<a id="sym-390785"></a>

## CollectGroupAndItemEntries::__anon91dc8c410102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 232 · function

```
CollectGroupAndItemEntries::__anon91dc8c410102(FGuid EmitterGuid, UNiagaraStackViewModel* StackViewModel, TMap<FGuid, TMap<FString, UNiagaraStackEntry*>>& OutEmitterGuidToEntryKeyToEntryMap)
```

Лямбда AST · строки 232–249

```
231 Захват лямбды — []
233 Объявляет — TArray<UNiagaraStackEntry*> EntriesToCheck;
234 Вызывает EntriesToCheck.Add(StackViewModel->GetRootEntry())
236 Объявляет — TMap<FString, UNiagaraStackEntry*>& EntryKeyToEntryMap = OutEmitterGuidToEntryKeyToEntryMap.FindOrAdd(EmitterGuid);
237 Цикл с условием — while (EntriesToCheck.Num() > 0)
239   Объявляет — UNiagaraStackEntry* Entry = EntriesToCheck[EntriesToCheck.Num() - 1];
240   Вызывает EntriesToCheck.RemoveAt(EntriesToCheck.Num() - 1)
242   Если (Entry->IsA<UNiagaraStackItemGroup>() || Entry->IsA<UNiagaraStackItem>() || Entry->IsA<UNiagaraStackRoot>())
244     Вызывает EntryKeyToEntryMap.Add(Entry->GetStackEditorDataKey(), Entry)
247   Вызывает Entry->GetUnfilteredChildren(EntriesToCheck)
```

<a id="sym-390786"></a>

## UNiagaraSystemSelectionViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 258 · function

```
bool UNiagaraSystemSelectionViewModel::Refresh()
```

AST · строки 258–301

```
260 Объявляет — bool bSelectionChanged = false;
262 Объявляет — TMap<FGuid, TMap<FString, UNiagaraStackEntry*>> EmitterGuidToEntryKeyToEntryMap;
263 Объявляет — TArray<FSelectionEntry> NewSelectionEntries;
264 Перебор — for (FSelectionEntry& SelectionEntry : SelectionEntries)
266   Если (SelectionEntry.Entry.IsValid() == false || SelectionEntry.Entry->IsFinalized())
269     Если (EmitterGuidToEntryKeyToEntryMap.Num() == 0)
272       Вызывает CollectGroupAndItemEntries(GetSystemViewModel(), EmitterGuidToEntryKeyToEntryMap)
274     Объявляет — TMap<FString, UNiagaraStackEntry*>* EntryKeyToEntryMap = EmitterGuidToEntryKeyToEntryMap.Find(SelectionEntry.EmitterGuid);
275     Если (EntryKeyToEntryMap != nullptr)
277       Объявляет — UNiagaraStackEntry** Entry = EntryKeyToEntryMap->Find(SelectionEntry.EditorDataKey);
278       Если (Entry != nullptr)
280         Вызывает NewSelectionEntries.Add(FSelectionEntry(*Entry))
283     Записывает в bSelectionChanged значение true
285   Иначе
287     Вызывает NewSelectionEntries.Add(SelectionEntry)
291 Если (bSelectionChanged)
293   Записывает в SelectionEntries значение NewSelectionEntries
294   Вызывает UpdateExternalSelectionState()
296 Иначе
298   Вызывает StackSelection->RefreshChildren()
300 Возвращает bSelectionChanged
```

<a id="sym-390787"></a>

## UNiagaraSystemSelectionViewModel::RefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 303 · function

```
void UNiagaraSystemSelectionViewModel::RefreshDeferred()
```

Выполняет присваивание bRefreshIsPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в bRefreshIsPending значение true
```

<a id="sym-390788"></a>

## UNiagaraSystemSelectionViewModel::OnEntrySelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 308 · function

```
UNiagaraSystemSelectionViewModel::FOnSelectionChanged & UNiagaraSystemSelectionViewModel::OnEntrySelectionChanged()
```

Границы Ctags · строки 308–311

```
310 Возвращает OnEntrySelectionChangedDelegate
```

<a id="sym-390789"></a>

## UNiagaraSystemSelectionViewModel::OnEmitterHandleIdSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 313 · function

```
UNiagaraSystemSelectionViewModel::FOnSelectionChanged & UNiagaraSystemSelectionViewModel::OnEmitterHandleIdSelectionChanged()
```

Границы Ctags · строки 313–316

```
315 Возвращает OnEmitterHandleIdSelectionChangedDelegate
```

<a id="sym-390790"></a>

## UNiagaraSystemSelectionViewModel::OnSystemIsSelectedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 318 · function

```
UNiagaraSystemSelectionViewModel::FOnSelectionChanged & UNiagaraSystemSelectionViewModel::OnSystemIsSelectedChanged()
```

Границы Ctags · строки 318–321

```
320 Возвращает OnSystemIsSelectedChangedDelegate
```

<a id="sym-390791"></a>

## GatherAllKeysForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 324 · function

```
void GatherAllKeysForEntry(UNiagaraStackEntry * StackEntry,TTryGetKeyFromEntry TryGetKeyFromEntry,TArray<TEntryKey> & OutEntryKeys)
```

AST · строки 324–338

```
326 Объявляет — TEntryKey EntryKey;
327 Если (TryGetKeyFromEntry(StackEntry, EntryKey))
329   Вызывает OutEntryKeys.Add(EntryKey)
332 Объявляет — TArray<UNiagaraStackEntry*> Children;
333 Вызывает StackEntry->GetUnfilteredChildren(Children)
334 Перебор — for (UNiagaraStackEntry* ChildEntry : Children)
336   Вызывает GatherAllKeysForEntry(ChildEntry, TryGetKeyFromEntry, OutEntryKeys)
```

<a id="sym-390792"></a>

## FindStackGroupsAndItemsForEntryKeysRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 341 · function

```
void FindStackGroupsAndItemsForEntryKeysRecursive(UNiagaraStackEntry * StackEntry,const TArray<TEntryKey> & EntryKeysToFind,TTryGetKeyFromEntry TryGetKeyFromEntry,TArray<UNiagaraStackEntry * > & OutFoundStackEntries)
```

AST · строки 341–370

```
343 Если (StackEntry->IsA<UNiagaraStackItemGroup>())
345   Объявляет — TEntryKey EntryKey;
346   Если (TryGetKeyFromEntry(StackEntry, EntryKey) && EntryKeysToFind.Contains(EntryKey))
348     Вызывает OutFoundStackEntries.Add(StackEntry)
351 Иначе
351   Если (StackEntry->IsA<UNiagaraStackItem>())
353     Объявляет — TArray<TEntryKey> ItemEntryKeys;
354     Вызывает GatherAllKeysForEntry(StackEntry, TryGetKeyFromEntry, ItemEntryKeys)
355     Если (EntryKeysToFind.ContainsByPredicate([&ItemEntryKeys](const TEntryKey& EntryKey) { return ItemEntryKeys.Contains(EntryKey); }))
357       Вызывает OutFoundStackEntries.Add(StackEntry)
361 Если (StackEntry->IsA<UNiagaraStackItem>() == false)
363   Объявляет — TArray<UNiagaraStackEntry*> Children;
364   Вызывает StackEntry->GetUnfilteredChildren(Children)
365   Перебор — for (UNiagaraStackEntry* ChildEntry : Children)
367     Вызывает FindStackGroupsAndItemsForEntryKeysRecursive(ChildEntry, EntryKeysToFind, TryGetKeyFromEntry, OutFoundStackEntries)
```

<a id="sym-390793"></a>

## FindStackGroupsAndItemsForEntryKeysRecursive::__anon91dc8c410202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 355 · function

```
FindStackGroupsAndItemsForEntryKeysRecursive::__anon91dc8c410202(const TEntryKey& EntryKey)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [&ItemEntryKeys]
355 Возвращает ItemEntryKeys.Contains(EntryKey)
```

<a id="sym-390794"></a>

## UNiagaraSystemSelectionViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 372 · function

```
void UNiagaraSystemSelectionViewModel::Tick()
```

AST · строки 372–444

```
374 Объявляет — bool bSelectionChanged = false;
376 Объявляет — TArray<UNiagaraStackEntry*> FoundStackEntries;
377 Объявляет — TSharedRef<FNiagaraSystemViewModel> SystemViewModel = GetSystemViewModel();
379 Если (DeferredDisplayedObjectKeysToAddToSelection.Num() > 0)
381   Объявляет — auto TryGetObjectKeyFromStackEntry = [](const UNiagaraStackEntry* StackEntry, FObjectKey& OutObjectKey) { if (StackEntry->GetDisplayedObject() != nullptr) { OutObjectKey = FObjectKey(StackEntry->GetDisplayedObject()); return true; } OutObjectKey = FObjectKey(); return false; };
392   Вызывает FindStackGroupsAndItemsForEntryKeysRecursive(SystemViewModel->GetSystemStackViewModel()->GetRootEntry(), DeferredDisplayedObjectKeysToAddToSelection, TryGetObjectKeyFromStackEntry, FoundStackEntries)
395   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel : SystemViewModel->GetEmitterHandleViewModels())
397     Вызывает FindStackGroupsAndItemsForEntryKeysRecursive(EmitterViewModel->GetEmitterStackViewModel()->GetRootEntry(), DeferredDisplayedObjectKeysToAddToSelection, TryGetObjectKeyFromStackEntry, FoundStackEntries)
401   Вызывает DeferredDisplayedObjectKeysToAddToSelection.Empty()
404 Если (DeferredSelectionIdsToAddToSelection.Num() > 0)
406   Объявляет — auto TryGetSelectionIdFromStackEntry = [](const UNiagaraStackEntry* StackEntry, FGuid& OutSelectionId) { OutSelectionId = StackEntry->GetSelectionId(); return OutSelectionId.IsValid(); };
412   Вызывает FindStackGroupsAndItemsForEntryKeysRecursive(SystemViewModel->GetSystemStackViewModel()->GetRootEntry(), DeferredSelectionIdsToAddToSelection, TryGetSelectionIdFromStackEntry, FoundStackEntries)
415   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel : SystemViewModel->GetEmitterHandleViewModels())
417     Вызывает FindStackGroupsAndItemsForEntryKeysRecursive(EmitterViewModel->GetEmitterStackViewModel()->GetRootEntry(), DeferredSelectionIdsToAddToSelection, TryGetSelectionIdFromStackEntry, FoundStackEntries)
421   Вызывает DeferredSelectionIdsToAddToSelection.Empty()
424 Перебор — for (UNiagaraStackEntry* FoundStackEntry : FoundStackEntries)
426   Если (ContainsEntry(FoundStackEntry) == false)
428     Вызывает SelectionEntries.Add(FSelectionEntry(FoundStackEntry))
429     Записывает в bSelectionChanged значение true
433 Объявляет — bool bHasBeenRefreshed = false;
434 Если (bRefreshIsPending)
436   Записывает в bHasBeenRefreshed значение Refresh()
437   Записывает в bRefreshIsPending значение false
440 Если (bSelectionChanged && bHasBeenRefreshed == false)
442   Вызывает UpdateExternalSelectionState()
```

<a id="sym-390795"></a>

## UNiagaraSystemSelectionViewModel::Tick::__anon91dc8c410302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 382 · function

```
UNiagaraSystemSelectionViewModel::Tick::__anon91dc8c410302(const UNiagaraStackEntry* StackEntry, FObjectKey& OutObjectKey)
```

Лямбда AST · строки 382–390

```
381 Захват лямбды — []
383 Если (StackEntry->GetDisplayedObject() != nullptr)
385   Записывает в OutObjectKey значение FObjectKey(StackEntry->GetDisplayedObject())
386   Возвращает true
388 Записывает в OutObjectKey значение FObjectKey()
389 Возвращает false
```

<a id="sym-390796"></a>

## UNiagaraSystemSelectionViewModel::Tick::__anon91dc8c410402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 407 · function

```
UNiagaraSystemSelectionViewModel::Tick::__anon91dc8c410402(const UNiagaraStackEntry* StackEntry, FGuid& OutSelectionId)
```

Лямбда AST · строки 407–410

```
406 Захват лямбды — []
408 Записывает в OutSelectionId значение StackEntry->GetSelectionId()
409 Возвращает OutSelectionId.IsValid()
```

<a id="sym-390797"></a>

## UNiagaraSystemSelectionViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 446 · function

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraSystemSelectionViewModel::GetSystemViewModel()
```

AST · строки 446–451

```
448 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
449 Вызывает checkf(SystemViewModel.IsValid(), TEXT("Owning system view model destroyed before system overview view model."))
450 Возвращает SystemViewModel.ToSharedRef()
```

<a id="sym-390798"></a>

## UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 453 · function

```
void UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionInternal(UNiagaraStackEntry * DeselectedEntry)
```

AST · строки 453–456

```
455 Вызывает SelectionEntries.RemoveAll([DeselectedEntry](const FSelectionEntry& SelectionEntry) { return SelectionEntry.Entry == DeselectedEntry; })
```

<a id="sym-390799"></a>

## UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionInternal::__anon91dc8c410502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 455 · function

```
UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionInternal::__anon91dc8c410502(const FSelectionEntry& SelectionEntry)
```

Лямбда AST · строки 455–455

```
455 Захват лямбды — [DeselectedEntry]
455 Возвращает SelectionEntry.Entry == DeselectedEntry
```

<a id="sym-390800"></a>

## UNiagaraSystemSelectionViewModel::UpdateExternalSelectionState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemSelectionViewModel.cpp, строка 458 · function

```
void UNiagaraSystemSelectionViewModel::UpdateExternalSelectionState()
```

AST · строки 458–530

```
460 Объявляет — bool bWasSystemSelected = bSystemIsSelected;
461 Записывает в bSystemIsSelected значение false
462 Объявляет — TArray<FGuid> OldSelectedEmitterHandleIds = SelectedEmitterHandleIds;
463 Вызывает SelectedEmitterHandleIds.Empty()
464 Объявляет — TArray<FVersionedNiagaraEmitter> SelectedEmitters;
465 Перебор — for (const FSelectionEntry& SelectionEntry : SelectionEntries)
467   Если (SelectionEntry.Entry->GetEmitterViewModel().IsValid())
469     Вызывает SelectedEmitters.AddUnique(SelectionEntry.Entry->GetEmitterViewModel()->GetEmitter())
471   Иначе
473     Записывает в bSystemIsSelected значение true
477 Объявляет — int32 NumRemoved = 0;
478 Перебор — for (const FVersionedNiagaraEmitter& SelectedEmitter : SelectedEmitters)
481   Если (SelectedEmitter.GetEmitterData() == nullptr)
483     Переходит к следующей итерации — continue;
485   Объявляет — FGuid EmitterId = GetSystemViewModel()->GetEmitterHandleViewModelForEmitter(SelectedEmitter)->GetId();
486   Обновляет NumRemoved операцией += с OldSelectedEmitterHandleIds.Remove(EmitterId)
487   Вызывает SelectedEmitterHandleIds.Add(EmitterId)
491 Объявляет — bool bEmitterHandleIdSelectionChanged = OldSelectedEmitterHandleIds.Num() != 0 || SelectedEmitterHandleIds.Num() != NumRemoved;
492 Объявляет — bool bSystemSelectionChanged = bWasSystemSelected != bSystemIsSelected;
496 Объявляет — TArray<UNiagaraStackEntry*> StackSelectionEntries;
497 Перебор — for (const FSelectionEntry& SelectionEntry : SelectionEntries)
499   Объявляет — bool bIsChildEntry = false;
500   Объявляет — UNiagaraStackEntry* EntryInOuterChain = SelectionEntry.Entry->GetTypedOuter<UNiagaraStackEntry>();
501   Цикл с условием — while (EntryInOuterChain != nullptr)
503     Если (ContainsEntry(EntryInOuterChain))
505       Записывает в bIsChildEntry значение true
506       Записывает в EntryInOuterChain значение nullptr
508     Иначе
510       Записывает в EntryInOuterChain значение EntryInOuterChain->GetTypedOuter<UNiagaraStackEntry>()
514   Если (bIsChildEntry == false)
516     Вызывает StackSelectionEntries.Add(SelectionEntry.Entry.Get())
520 Вызывает StackSelection->SetSelectedEntries(StackSelectionEntries)
521 Вызывает OnEntrySelectionChangedDelegate.Broadcast()
522 Если (bEmitterHandleIdSelectionChanged)
524   Вызывает OnEmitterHandleIdSelectionChangedDelegate.Broadcast()
526 Если (bSystemSelectionChanged)
528   Вызывает OnSystemIsSelectedChangedDelegate.Broadcast()
```

<a id="sym-390801"></a>

## FNiagaraSystemViewModel::FNiagaraSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 85 · function

```
FNiagaraSystemViewModel::FNiagaraSystemViewModel()
```

AST · строки 85–107

```
86 Инициализирует — : System(nullptr) , PreviewComponent(nullptr) , SystemInstance(nullptr) , NiagaraSequence(nullptr) , bSettingSequencerTimeDirectly(false) , bForceAutoCompileOnce(false) , bSupportCompileForEdit(false) , bUpdatingEmittersFromSequencerDataChange(false) , bUpdatingSequencerFromEmitterDataChange(false) , bUpdatingSystemSelectionFromSequencer(false) , bUpdatingSequencerSelectionFromSystem(false) , bResetingSequencerTracks(false) , EditorSettings(GetMutableDefault<UNiagaraEditorSettings>()) , bResetRequestPending(false) , bCompilePendingCompletion(false) , SystemStackViewModel(nullptr) , EditorDocumentsViewModel(nullptr) , SelectionViewModel(nullptr) , ScriptScratchPadViewModel(nullptr) , bPendingAssetMessagesChanged(true)
106 Пустое тело функции.
```

<a id="sym-390802"></a>

## FNiagaraSystemViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 109 · function

```
void FNiagaraSystemViewModel::Initialize(UNiagaraSystem & InSystem,FNiagaraSystemViewModelOptions InOptions)
```

AST · строки 109–204

```
111 Записывает в System значение &InSystem
113 Записывает в RegisteredHandle значение RegisterViewModelWithMap(System, this)
115 Записывает в bCanModifyEmittersFromTimeline значение InOptions.bCanModifyEmittersFromTimeline
116 Записывает в bCanAutoCompile значение InOptions.bCanAutoCompile
117 Записывает в bCanSimulate значение InOptions.bCanSimulate
118 Записывает в EditMode значение InOptions.EditMode
119 Записывает в OnGetSequencerAddMenuContent значение InOptions.OnGetSequencerAddMenuContent
120 Записывает в SystemMessageLogGuidKey значение InOptions.MessageLogGuid
121 Записывает в bIsForDataProcessingOnly значение InOptions.bIsForDataProcessingOnly
123 Если (bIsForDataProcessingOnly == false)
125   Вызывает GEditor->RegisterForUndo(this)
128 Записывает в SystemChangedDelegateHandle значение System->OnSystemPostEditChange().AddSP(this, &FNiagaraSystemViewModel::SystemChanged)
130 Записывает в SelectionViewModel значение NewObject<UNiagaraSystemSelectionViewModel>(GetTransientPackage())
131 Вызывает SelectionViewModel->Initialize(this->AsShared())
132 Вызывает SelectionViewModel->OnEmitterHandleIdSelectionChanged().AddSP(this, &FNiagaraSystemViewModel::SystemSelectionChanged)
134 Записывает в SystemScriptViewModel значение MakeShared<FNiagaraSystemScriptViewModel>(bIsForDataProcessingOnly)
135 Вызывает SystemScriptViewModel->Initialize(this->AsShared())
137 Записывает в OverviewGraphViewModel значение MakeShared<FNiagaraOverviewGraphViewModel>()
138 Вызывает OverviewGraphViewModel->Initialize(this->AsShared())
140 Записывает в SystemStackViewModel значение NewObject<UNiagaraStackViewModel>(GetTransientPackage())
141 Вызывает SystemStackViewModel->OnStructureChanged().AddSP(this, &FNiagaraSystemViewModel::StackViewModelStructureChanged)
143 Записывает в EditorDocumentsViewModel значение NewObject< UNiagaraSystemEditorDocumentsViewModel >(GetTransientPackage())
144 Вызывает EditorDocumentsViewModel->Initialize(this->AsShared())
146 Записывает в ScriptScratchPadViewModel значение NewObject<UNiagaraScratchPadViewModel>(GetTransientPackage())
147 Вызывает ScriptScratchPadViewModel->Initialize(this->AsShared())
148 Вызывает ScriptScratchPadViewModel->OnScriptRenamed().AddSP(this, &FNiagaraSystemViewModel::ScratchPadScriptsChanged)
149 Вызывает ScriptScratchPadViewModel->OnScriptDeleted().AddSP(this, &FNiagaraSystemViewModel::ScratchPadScriptsChanged)
151 Записывает в CurveSelectionViewModel значение NewObject<UNiagaraCurveSelectionViewModel>(GetTransientPackage())
152 Вызывает CurveSelectionViewModel->Initialize(this->AsShared())
154 Записывает в ScalabilityViewModel значение NewObject<UNiagaraSystemScalabilityViewModel>(GetTransientPackage())
155 Вызывает ScalabilityViewModel->Initialize(this->AsShared())
157 Записывает в UserParameterPanelViewModel значение MakeShared<FNiagaraUserParameterPanelViewModel>()
159 Записывает в UserParametersHierarchyViewModel значение NewObject<UNiagaraUserParametersHierarchyViewModel>(GetTransientPackage())
160 Вызывает UserParametersHierarchyViewModel->Initialize(this->AsShared())
162 Записывает в PlaceholderDataInterfaceManager значение MakeShared<FNiagaraPlaceholderDataInterfaceManager>(this->AsShared())
164 Записывает в SystemGraphSelectionViewModel значение MakeShared<FNiagaraSystemGraphSelectionViewModel>()
165 Вызывает SystemGraphSelectionViewModel->Initialize(this->AsShared())
167 Записывает в PreviewMovieViewModel значение MakeShared<FNiagaraPreviewMovieViewModel>()
168 Вызывает PreviewMovieViewModel->Initialize()
170 Записывает в bSupportCompileForEdit значение !bIsForDataProcessingOnly && (EditMode == ENiagaraSystemViewModelEditMode::SystemAsset || EditMode == ENiagaraSystemViewModelEditMode::EmitterAsset)
171 Записывает в bIsCompileForEdit значение false
172 Если (bSupportCompileForEdit)
174   Записывает в bIsCompileForEdit значение InOptions.bCompileForEdit
175   Вызывает System->SetCompileForEdit(bIsCompileForEdit)
178 Если (bIsForDataProcessingOnly == false)
180   Вызывает SetupPreviewComponentAndInstance()
181   Вызывает SetupSequencer()
184 Записывает в OnScriptAppliedDelegateHandle значение FNiagaraEditorModule::Get().OnScriptApplied().AddLambda([this](UNiagaraScript* Script, FGuid VersionGuid) { for(UNiagaraGraph* Graph : GetAllGraphs()) { TArray<UNiagaraNodeFunctionCall*> FunctionCallNodes; Graph->GetNodesOfClass(FunctionCallNodes); for(UNiagaraNodeFunctionCall* FunctionCall : FunctionCallNodes) { if(FunctionCall->FunctionScript == Script) { ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem); return; } } } })
202 Вызывает RefreshAll()
203 Вызывает AddSystemEventHandlers()
```

<a id="sym-390803"></a>

## FNiagaraSystemViewModel::Initialize::__anon16a9887b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 185 · function

```
FNiagaraSystemViewModel::Initialize::__anon16a9887b0102(UNiagaraScript* Script, FGuid VersionGuid)
```

Лямбда AST · строки 185–200

```
184 Захват лямбды — [this]
186 Перебор — for(UNiagaraGraph* Graph : GetAllGraphs())
188   Объявляет — TArray<UNiagaraNodeFunctionCall*> FunctionCallNodes;
189   Вызывает Graph->GetNodesOfClass(FunctionCallNodes)
191   Перебор — for(UNiagaraNodeFunctionCall* FunctionCall : FunctionCallNodes)
193     Если (FunctionCall->FunctionScript == Script)
195       Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem)
196       Завершает вызов без значения
```

<a id="sym-390804"></a>

## FNiagaraSystemViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 206 · function

```
bool FNiagaraSystemViewModel::IsValid() const
```

Результат определяет оператор != для левого операнда System и правого операнда nullptr.

AST · строки 206–209

```
208 Возвращает System != nullptr
```

<a id="sym-390805"></a>

## FNiagaraSystemViewModel::DumpToText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 211 · function

```
void FNiagaraSystemViewModel::DumpToText(FString & ExportText)
```

AST · строки 211–216

```
213 Объявляет — TSet<UObject*> ExportObjs;
214 Вызывает ExportObjs.Add(System)
215 Вызывает FEdGraphUtilities::ExportNodesToText(ExportObjs, ExportText)
```

<a id="sym-390806"></a>

## FNiagaraSystemViewModel::SetParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 218 · function

```
void FNiagaraSystemViewModel::SetParameterPanelViewModel(TSharedPtr<INiagaraParameterPanelViewModel> InVM)
```

AST · строки 218–231

```
220 Если (ParameterPanelViewModel.IsValid())
222   Вызывает ParameterPanelViewModel.Pin()->GetOnInvalidateCachedDependencies().RemoveAll(this)
225 Записывает в ParameterPanelViewModel значение InVM
227 Если (InVM.IsValid())
229   Вызывает InVM->GetOnInvalidateCachedDependencies().AddRaw(this, &FNiagaraSystemViewModel::InvalidateCachedParams)
```

<a id="sym-390807"></a>

## FNiagaraSystemViewModel::InvalidateCachedParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 233 · function

```
void FNiagaraSystemViewModel::InvalidateCachedParams()
```

AST · строки 233–244

```
235 Вызывает GetSystemStackViewModel()->InvalidateCachedParameterUsage()
236 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleVM : GetEmitterHandleViewModels())
238   Объявляет — UNiagaraStackViewModel* EmitterStackViewModel = EmitterHandleVM->GetEmitterStackViewModel();
239   Если (EmitterStackViewModel)
241     Вызывает EmitterStackViewModel->InvalidateCachedParameterUsage()
```

<a id="sym-390808"></a>

## FNiagaraSystemViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 246 · function

```
void FNiagaraSystemViewModel::Cleanup()
```

AST · строки 246–376

```
248 Если (SystemInstance)
250   Вызывает SystemInstance->OnInitialized().RemoveAll(this)
251   Вызывает SystemInstance->OnReset().RemoveAll(this)
252   Записывает в SystemInstance значение nullptr
255 Если (PreviewComponent)
257   Вызывает PreviewComponent->OnSystemInstanceChanged().RemoveAll(this)
258   Вызывает PreviewComponent->DeactivateImmediate()
259   Записывает в PreviewComponent значение nullptr
262 Если (bIsForDataProcessingOnly == false)
264   Вызывает GEditor->UnregisterForUndo(this)
267 Если (System)
269   Если (bSupportCompileForEdit && bIsCompileForEdit)
271     Вызывает System->SetCompileForEdit(false)
272     Вызывает System->InvalidateActiveCompiles()
273     Вызывает System->RequestCompile(false)
275   Вызывает System->OnSystemPostEditChange().Remove(SystemChangedDelegateHandle)
278 Вызывает UNiagaraEditorSettings::OnSettingsChanged().RemoveAll(this)
281 Вызывает UnregisterViewModelWithMap(RegisteredHandle)
283 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel>& HandleRef : EmitterHandleViewModels)
285   Вызывает HandleRef->OnPropertyChanged().RemoveAll(this)
286   Вызывает HandleRef->OnNameChanged().RemoveAll(this)
287   Вызывает HandleRef->GetEmitterViewModel()->OnPropertyChanged().RemoveAll(this)
288   Вызывает HandleRef->GetEmitterViewModel()->OnScriptCompiled().RemoveAll(this)
289   Вызывает HandleRef->GetEmitterViewModel()->OnScriptGraphChanged().RemoveAll(this)
290   Вызывает HandleRef->GetEmitterViewModel()->OnScriptParameterStoreChanged().RemoveAll(this)
291   Вызывает HandleRef->GetEmitterStackViewModel()->OnStructureChanged().RemoveAll(this)
292   Вызывает HandleRef->Cleanup()
294 Вызывает EmitterHandleViewModels.Empty()
296 Если (Sequencer.IsValid())
298   Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
299   Вызывает Sequencer->OnGlobalTimeChanged().RemoveAll(this)
300   Вызывает Sequencer->GetSelectionChangedTracks().RemoveAll(this)
301   Вызывает Sequencer->GetSelectionChangedSections().RemoveAll(this)
302   Вызывает Sequencer.Reset()
305 Вызывает RemoveSystemEventHandlers()
306 Вызывает SystemScriptViewModel.Reset()
308 Если (SystemStackViewModel != nullptr)
310   Вызывает SystemStackViewModel->OnStructureChanged().RemoveAll(this)
311   Вызывает SystemStackViewModel->Finalize()
312   Записывает в SystemStackViewModel значение nullptr
315 Если (EditorDocumentsViewModel != nullptr)
317   Вызывает EditorDocumentsViewModel->Finalize()
318   Записывает в EditorDocumentsViewModel значение nullptr
321 Если (SelectionViewModel != nullptr)
323   Вызывает SelectionViewModel->OnEmitterHandleIdSelectionChanged().RemoveAll(this)
324   Вызывает SelectionViewModel->Finalize()
325   Записывает в SelectionViewModel значение nullptr
328 Если (ScriptScratchPadViewModel != nullptr)
330   Вызывает ScriptScratchPadViewModel->OnScriptRenamed().RemoveAll(this)
331   Вызывает ScriptScratchPadViewModel->OnScriptDeleted().RemoveAll(this)
332   Вызывает ScriptScratchPadViewModel->Finalize()
333   Записывает в ScriptScratchPadViewModel значение nullptr
336 Если (CurveSelectionViewModel != nullptr)
338   Вызывает CurveSelectionViewModel->Finalize()
339   Записывает в CurveSelectionViewModel значение nullptr
342 Если (ScalabilityViewModel != nullptr)
344   Записывает в ScalabilityViewModel значение nullptr
347 Если (UserParametersHierarchyViewModel != nullptr)
349   Вызывает UserParametersHierarchyViewModel->Finalize()
350   Записывает в UserParametersHierarchyViewModel значение nullptr
353 Если (UserParameterPanelViewModel.IsValid())
355   Вызывает UserParameterPanelViewModel.Reset()
358 Если (PlaceholderDataInterfaceManager.IsValid())
360   Вызывает PlaceholderDataInterfaceManager.Reset()
363 Если (SystemGraphSelectionViewModel != nullptr)
365   Записывает в SystemGraphSelectionViewModel значение nullptr
368 Если (ParameterPanelViewModel.IsValid())
370   Вызывает ParameterPanelViewModel.Pin()->GetOnInvalidateCachedDependencies().RemoveAll(this)
373 Вызывает FNiagaraEditorModule::Get().OnScriptApplied().Remove(OnScriptAppliedDelegateHandle)
375 Записывает в System значение nullptr
```

<a id="sym-390809"></a>

## FNiagaraSystemViewModel::~FNiagaraSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 378 · function

```
FNiagaraSystemViewModel::~FNiagaraSystemViewModel()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает Cleanup()
```

<a id="sym-390810"></a>

## FNiagaraSystemViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 383 · function

```
INiagaraParameterDefinitionsSubscriber * FNiagaraSystemViewModel::GetParameterDefinitionsSubscriber()
```

AST · строки 383–393

```
385 Если (EditMode == ENiagaraSystemViewModelEditMode::SystemAsset)
387   Возвращает System
389 Иначе
391   Возвращает GetEmitterHandleViewModels()[0]->GetEmitterHandle()->GetInstance().Emitter
```

<a id="sym-390811"></a>

## FNiagaraSystemViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 395 · function

```
FText FNiagaraSystemViewModel::GetDisplayName() const
```

AST · строки 395–398

```
397 Возвращает FText::FromString(System->GetName())
```

<a id="sym-390812"></a>

## FNiagaraSystemViewModel::GetEmitterHandleViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 400 · function

```
const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> & FNiagaraSystemViewModel::GetEmitterHandleViewModels() const
```

Границы Ctags · строки 400–403

```
402 Возвращает EmitterHandleViewModels
```

<a id="sym-390813"></a>

## FNiagaraSystemViewModel::GetEmitterHandleViewModelById

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 405 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::GetEmitterHandleViewModelById(FGuid InEmitterHandleId)
```

AST · строки 405–415

```
407 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
409   Если (EmitterHandleViewModel->GetId() == InEmitterHandleId)
411     Возвращает EmitterHandleViewModel
414 Возвращает TSharedPtr<FNiagaraEmitterHandleViewModel>()
```

<a id="sym-390814"></a>

## FNiagaraSystemViewModel::GetEmitterHandleViewModelForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 417 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::GetEmitterHandleViewModelForEmitter(const FVersionedNiagaraEmitter & InEmitter) const
```

AST · строки 417–432

```
419 Если (FVersionedNiagaraEmitterData* InEmitterData = InEmitter.GetEmitterData())
421   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
425     Если (InEmitterData == EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData())
427       Возвращает EmitterHandleViewModel
431 Возвращает TSharedPtr<FNiagaraEmitterHandleViewModel>()
```

<a id="sym-390815"></a>

## FNiagaraSystemViewModel::GetSystemScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 434 · function

```
TSharedPtr<FNiagaraSystemScriptViewModel> FNiagaraSystemViewModel::GetSystemScriptViewModel()
```

AST · строки 434–437

```
436 Возвращает SystemScriptViewModel
```

<a id="sym-390816"></a>

## FNiagaraSystemViewModel::SetCompileForEdit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 439 · function

```
void FNiagaraSystemViewModel::SetCompileForEdit(bool bNewState)
```

AST · строки 439–450

```
441 Если (bSupportCompileForEdit && bIsCompileForEdit != bNewState)
443   Вызывает check(System->GetCompileForEdit() == bIsCompileForEdit)
444   Записывает в bIsCompileForEdit значение bNewState
446   Вызывает System->SetCompileForEdit(bNewState)
447   Вызывает System->InvalidateActiveCompiles()
448   Вызывает System->RequestCompile(false)
```

<a id="sym-390817"></a>

## FNiagaraSystemViewModel::CompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 452 · function

```
void FNiagaraSystemViewModel::CompileSystem(bool bForce)
```

AST · строки 452–472

```
454 Если (EditMode == ENiagaraSystemViewModelEditMode::EmitterDuringMerge && bForce == false)
456   Завершает вызов без значения
458 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_SystemViewModel_CompileSystem)
459 Вызывает check(SystemScriptViewModel.IsValid())
460 Вызывает SystemScriptViewModel->CompileSystem(bForce)
461 Записывает в bCompilePendingCompletion значение true
462 Вызывает InvalidateCachedCompileStatus()
464 Если (SystemStackViewModel)
466   Вызывает SystemStackViewModel->RequestValidationUpdate()
467   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel :GetEmitterHandleViewModels())
469     Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->RequestValidationUpdate()
```

<a id="sym-390818"></a>

## FNiagaraSystemViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 474 · function

```
ENiagaraScriptCompileStatus FNiagaraSystemViewModel::GetLatestCompileStatus() const
```

AST · строки 474–479

```
476 Возвращает LatestCompileStatusCache.IsSet() ? LatestCompileStatusCache.GetValue() : ENiagaraScriptCompileStatus::NCS_Unknown
```

<a id="sym-390819"></a>

## FNiagaraSystemViewModel::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 481 · function

```
UNiagaraSystemEditorData & FNiagaraSystemViewModel::GetEditorData() const
```

Границы Ctags · строки 481–484

```
483 Возвращает *CastChecked<UNiagaraSystemEditorData>(GetSystem().GetEditorData(), ECastCheckedType::NullChecked)
```

<a id="sym-390820"></a>

## FNiagaraSystemViewModel::GetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 486 · function

```
UNiagaraComponent * FNiagaraSystemViewModel::GetPreviewComponent()
```

AST · строки 486–489

```
488 Возвращает PreviewComponent
```

<a id="sym-390821"></a>

## FNiagaraSystemViewModel::GetSequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 491 · function

```
TSharedPtr<ISequencer> FNiagaraSystemViewModel::GetSequencer()
```

AST · строки 491–494

```
493 Возвращает Sequencer
```

<a id="sym-390822"></a>

## FNiagaraSystemViewModel::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 496 · function

```
UNiagaraSystem & FNiagaraSystemViewModel::GetSystem() const
```

Границы Ctags · строки 496–500

```
498 Вызывает checkf(System != nullptr, TEXT("System view model not initialized before use."))
499 Возвращает *System
```

<a id="sym-390823"></a>

## FNiagaraSystemViewModel::GetCanModifyEmittersFromTimeline

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 502 · function

```
bool FNiagaraSystemViewModel::GetCanModifyEmittersFromTimeline() const
```

AST · строки 502–505

```
504 Возвращает bCanModifyEmittersFromTimeline
```

<a id="sym-390824"></a>

## FNiagaraSystemViewModel::GetEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 508 · function

```
ENiagaraSystemViewModelEditMode FNiagaraSystemViewModel::GetEditMode() const
```

AST · строки 508–511

```
510 Возвращает EditMode
```

<a id="sym-390825"></a>

## FNiagaraSystemViewModel::GetWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 513 · function

```
FName FNiagaraSystemViewModel::GetWorkflowMode() const
```

AST · строки 513–520

```
515 Если (OnGetWorkflowModeDelegate.IsBound())
517   Возвращает OnGetWorkflowModeDelegate.Execute()
519 Возвращает NAME_None
```

<a id="sym-390826"></a>

## FNiagaraSystemViewModel::OnGetWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 522 · function

```
FOnGetWorkflowMode & FNiagaraSystemViewModel::OnGetWorkflowMode()
```

Границы Ctags · строки 522–525

```
524 Возвращает OnGetWorkflowModeDelegate
```

<a id="sym-390827"></a>

## FNiagaraSystemViewModel::SetWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 527 · function

```
void FNiagaraSystemViewModel::SetWorkflowMode(FName WorkflowMode)
```

AST · строки 527–533

```
529 Если (OnChangeWorkflowModeDelegate.IsBound())
531   Вызывает OnChangeWorkflowModeDelegate.Execute(WorkflowMode)
```

<a id="sym-390828"></a>

## FNiagaraSystemViewModel::OnChangeWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 535 · function

```
FNiagaraSystemViewModel::FOnChangeWorkflowMode & FNiagaraSystemViewModel::OnChangeWorkflowMode()
```

Границы Ctags · строки 535–538

```
537 Возвращает OnChangeWorkflowModeDelegate
```

<a id="sym-390829"></a>

## FNiagaraSystemViewModel::OnEmitterThumbnailRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 540 · function

```
FNiagaraSystemViewModel::FOnEmitterThumbnailRequested & FNiagaraSystemViewModel::OnEmitterThumbnailRequested()
```

Границы Ctags · строки 540–543

```
542 Возвращает OnEmitterThumbnailRequestedDelegate
```

<a id="sym-390830"></a>

## FNiagaraSystemViewModel::AddEmitterFromAssetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 545 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmitterFromAssetData(const FAssetData & AssetData)
```

AST · строки 545–555

```
547 Объявляет — UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(AssetData.GetAsset());
548 Если (Emitter != nullptr)
550   Вызывает FNiagaraEditorModule::Get().GetRecentsManager()->EmitterUsed(*Emitter)
551   Возвращает AddEmitter(*Emitter, Emitter->GetExposedVersion().VersionGuid)
554 Возвращает nullptr
```

<a id="sym-390831"></a>

## FNiagaraSystemViewModel::AddEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 557 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmitter(UNiagaraEmitter & Emitter,FGuid EmitterVersion)
```

AST · строки 557–616

```
560 Вызывает ResetEmitterHandleViewModelsAndTracks()
563 Объявляет — bool bSystemIsPlaceholder = EditMode == ENiagaraSystemViewModelEditMode::EmitterAsset;
564 Если (false == bSystemIsPlaceholder && false == bIsForDataProcessingOnly)
566   Вызывает GEditor->BeginTransaction(LOCTEXT("AddEmitter", "Add emitter"))
569 Объявляет — const FGuid NewEmitterHandleId = FNiagaraEditorUtilities::AddEmitterToSystem(GetSystem(), Emitter, EmitterVersion, EditMode != ENiagaraSystemViewModelEditMode::EmitterDuringMerge);
571 Если (false == bSystemIsPlaceholder && false == bIsForDataProcessingOnly)
573   Вызывает GEditor->EndTransaction()
576 Если (GetSystem().GetNumEmitters() == 1 && EditorSettings->GetAutoPlay() && Sequencer.IsValid())
579   Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
582 Вызывает RefreshAll()
584 Если (bSystemIsPlaceholder == false)
586   Вызывает GetEmitterHandleViewModelById(NewEmitterHandleId)->GetEmitterViewModel()->GetEditorData().SetShowSummaryView(Emitter.GetEmitterData(EmitterVersion)->AddEmitterDefaultViewState == ENiagaraEmitterDefaultSummaryState::Summary ? true : false)
590 Объявляет — TRange<float> SystemPlaybackRange = GetEditorData().GetPlaybackRange();
591 Объявляет — TRange<float> EmitterPlaybackRange = GetEmitterHandleViewModelById(NewEmitterHandleId)->GetEmitterViewModel()->GetEditorData().GetPlaybackRange();
592 Объявляет — TRange<float> NewSystemPlaybackRange = TRange<float>( FMath::Min(SystemPlaybackRange.GetLowerBoundValue(), EmitterPlaybackRange.GetLowerBoundValue()), FMath::Max(SystemPlaybackRange.GetUpperBoundValue(), EmitterPlaybackRange.GetUpperBoundValue()));
596 Вызывает GetEditorData().SetPlaybackRange(NewSystemPlaybackRange)
598 Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSequencerFromEmitterDataChange, true);
600 Если (NiagaraSequence)
602   Объявляет — FFrameTime NewStartFrame = NewSystemPlaybackRange.GetLowerBoundValue() * NiagaraSequence->GetMovieScene()->GetTickResolution();
603   Объявляет — int32 NewDuration = (NewSystemPlaybackRange.Size<float>() * NiagaraSequence->GetMovieScene()->GetTickResolution()).FrameNumber.Value;
605   Вызывает NiagaraSequence->GetMovieScene()->SetPlaybackRange(NewStartFrame.RoundToFrame(), NewDuration)
608 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> NewEmitterHandleViewModel = GetEmitterHandleViewModelById(NewEmitterHandleId);
609 Объявляет — TArray<UNiagaraStackEntry*> SelectedStackEntries;
610 Вызывает SelectedStackEntries.Add(NewEmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry())
611 Вызывает SelectionViewModel->UpdateSelectedEntries(SelectedStackEntries, TArray<UNiagaraStackEntry*>(), true)
613 Записывает в bForceAutoCompileOnce значение true
615 Возвращает NewEmitterHandleViewModel
```

<a id="sym-390832"></a>

## FNiagaraSystemViewModel::AddEmptyEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 618 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmptyEmitter()
```

AST · строки 618–629

```
621 Объявляет — UNiagaraEmitter* EmptyEmitter = NewObject<UNiagaraEmitter>(GetTransientPackage());
622 Объявляет — bool bAddDefaultModulesAndRenderers = false;
623 Вызывает UNiagaraEmitterFactoryNew::InitializeEmitter(EmptyEmitter, bAddDefaultModulesAndRenderers)
624 Объявляет — FName EmptyEmitterName = FNiagaraEditorUtilities::GetUniqueObjectName<UNiagaraEmitter>(GetTransientPackage(), TEXT("Empty"));
625 Вызывает EmptyEmitter->SetUniqueEmitterName(EmptyEmitterName.ToString())
626 Вызывает EmptyEmitter->SetFlags(RF_Transactional)
627 Записывает в EmptyEmitter->bIsInheritable значение false
628 Возвращает AddEmitter(FVersionedNiagaraEmitter(EmptyEmitter, FGuid()))
```

<a id="sym-390833"></a>

## FNiagaraSystemViewModel::AddStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 631 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddStatelessEmitter()
```

AST · строки 631–707

```
633 Объявляет — UNiagaraSystem& NiagaraSystem = GetSystem();
635 Объявляет — auto SetupStatelessEmitter = [](UNiagaraStatelessEmitter* StatelessEmitter, FName EmitterName) { StatelessEmitter->SetUniqueEmitterName(*EmitterName.ToString()); StatelessEmitter->AddSpawnInfo(); if (UClass* TemplateClass = FindObject<UClass>(nullptr, TEXT("/Script/Niagara.NiagaraStatelessEmitterDefault"))) { StatelessEmitter->SetEmitterTemplate(Cast<UNiagaraStatelessEmitterTemplate>(TemplateClass->GetDefaultObject())); } { FSoftObjectPath DefaultMaterial(TEXT("Material'/Niagara/DefaultAssets/DefaultSpriteMaterial.DefaultSpriteMaterial'")); UNiagaraSpriteRendererProperties* NewRenderer = NewObject<UNiagaraSpriteRendererProperties>(StatelessEmitter, "Renderer", RF_Transactional); NewRenderer->Material = Cast<UMaterialInterface>(DefaultMaterial.TryLoad()); StatelessEmitter->AddRenderer(NewRenderer, FGuid());// EmitterData->Version.VersionGuid); } };
655 Объявляет — static bool bPureStatelessAdd = false;
656 Если (bPureStatelessAdd == false)
658   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> NewViewModel = AddEmptyEmitter();
659   Если (FNiagaraEmitterHandle* EmitterHandle = NewViewModel->GetEmitterHandle())
661     Объявляет — UNiagaraStatelessEmitter* NewEmitter = NewObject<UNiagaraStatelessEmitter>(&NiagaraSystem, "StatelessEmitter", RF_Transactional);
662     Вызывает SetupStatelessEmitter(NewEmitter, EmitterHandle->GetName())
664     Вызывает EmitterHandle->SetStatelessEmitter(NewEmitter)
665     Вызывает EmitterHandle->SetEmitterMode(NiagaraSystem, ENiagaraEmitterMode::Stateless)
667   Возвращает NewViewModel
671 Объявляет — UNiagaraStatelessEmitter* NewEmitter = nullptr;
673 Объявляет — TSet<FName> EmitterHandleNames;
674 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem.GetEmitterHandles())
676   Вызывает EmitterHandleNames.Add(EmitterHandle.GetName())
678 Объявляет — FName NewEmitterName = FName("Lightweight");
679 Записывает в NewEmitterName значение FNiagaraUtilities::GetUniqueName(NewEmitterName, EmitterHandleNames)
680 Записывает в NewEmitter значение NewObject<UNiagaraStatelessEmitter>(&NiagaraSystem, *NewEmitterName.ToString(), RF_Transactional)
681 Вызывает SetupStatelessEmitter(NewEmitter, NewEmitterName)
684 Вызывает ResetEmitterHandleViewModelsAndTracks()
686 Вызывает GEditor->BeginTransaction(LOCTEXT("AddEmitter", "Add emitter"))
687 Объявляет — FNiagaraEmitterHandle EmitterHandle = FNiagaraEmitterHandle(*NewEmitter);
689 Вызывает FNiagaraEditorUtilities::KillSystemInstances(NiagaraSystem)
690 Вызывает NiagaraSystem.Modify()
691 Вызывает NiagaraSystem.AddEmitterHandleDirect(EmitterHandle)
692 Вызывает GetEditorData().SynchronizeOverviewGraphWithSystem(NiagaraSystem)
694 Вызывает GEditor->EndTransaction()
695 Объявляет — const FGuid NewEmitterHandleId = EmitterHandle.GetId();
697 Если (GetSystem().GetNumEmitters() == 1 && EditorSettings->GetAutoPlay() && Sequencer.IsValid())
700   Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
703 Вызывает RefreshAll()
705 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> NewEmitterHandleViewModel = GetEmitterHandleViewModelById(NewEmitterHandleId);
706 Возвращает NewEmitterHandleViewModel
```

<a id="sym-390834"></a>

## FNiagaraSystemViewModel::AddStatelessEmitter::__anon16a9887b0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 637 · function

```
FNiagaraSystemViewModel::AddStatelessEmitter::__anon16a9887b0202(UNiagaraStatelessEmitter* StatelessEmitter, FName EmitterName)
```

Лямбда AST · строки 637–652

```
636 Захват лямбды — []
638 Вызывает StatelessEmitter->SetUniqueEmitterName(*EmitterName.ToString())
640 Вызывает StatelessEmitter->AddSpawnInfo()
641 Если (UClass* TemplateClass = FindObject<UClass>(nullptr, TEXT("/Script/Niagara.NiagaraStatelessEmitterDefault")))
643   Вызывает StatelessEmitter->SetEmitterTemplate(Cast<UNiagaraStatelessEmitterTemplate>(TemplateClass->GetDefaultObject()))
646 Объявляет — FSoftObjectPath DefaultMaterial(TEXT("Material'/Niagara/DefaultAssets/DefaultSpriteMaterial.DefaultSpriteMaterial'"));
648 Объявляет — UNiagaraSpriteRendererProperties* NewRenderer = NewObject<UNiagaraSpriteRendererProperties>(StatelessEmitter, "Renderer", RF_Transactional);
649 Записывает в NewRenderer->Material значение Cast<UMaterialInterface>(DefaultMaterial.TryLoad())
650 Вызывает StatelessEmitter->AddRenderer(NewRenderer, FGuid())
```

<a id="sym-390835"></a>

## FNiagaraSystemViewModel::AddEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 708 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmitter(const FVersionedNiagaraEmitter & VersionedEmitter)
```

Возвращает результат AddEmitter с аргументами *VersionedEmitter.Emitter, VersionedEmitter.Version. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает AddEmitter(*VersionedEmitter.Emitter, VersionedEmitter.Version)
```

<a id="sym-390836"></a>

## FNiagaraSystemViewModel::AddMinimalEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 713 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddMinimalEmitter()
```

AST · строки 713–725

```
715 Объявляет — FSoftObjectPath MinimalEmitter = GetDefault<UNiagaraEditorSettings>()->DefaultEmptyEmitter;
716 Если (MinimalEmitter.IsValid() && MinimalEmitter.IsAsset())
718   Если (UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(MinimalEmitter.TryLoad()))
720     Возвращает AddEmitterFromAssetData(FAssetData(Emitter))
724 Возвращает AddEmptyEmitter()
```

<a id="sym-390837"></a>

## FNiagaraSystemViewModel::DuplicateEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 727 · function

```
void FNiagaraSystemViewModel::DuplicateEmitters(TArray<FEmitterHandleToDuplicate> EmitterHandlesToDuplicate)
```

AST · строки 727–910

```
729 Если (EmitterHandlesToDuplicate.Num() <= 0)
731   Завершает вызов без значения
735 Вызывает ResetEmitterHandleViewModelsAndTracks()
736 Вызывает FNiagaraEditorUtilities::KillSystemInstances(GetSystem())
737 Объявляет — const FScopedTransaction DeleteTransaction(EmitterHandlesToDuplicate.Num() == 1 ? LOCTEXT("DuplicateEmitter", "Duplicate emitter") : LOCTEXT("DuplicateEmitters", "Duplicate emitters"));
741 Объявляет — TSet<FName> EmitterHandleNames;
742 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : GetSystem().GetEmitterHandles())
744   Вызывает EmitterHandleNames.Add(EmitterHandle.GetName())
747 Вызывает GetSystem().Modify()
749 Объявляет — TMap<FGuid, UNiagaraSystem*> NewHandleToOriginalSystemMap;
750 Перебор — for (FEmitterHandleToDuplicate& EmitterHandleToDuplicate : EmitterHandlesToDuplicate)
752   Объявляет — UNiagaraSystem* SourceSystem = nullptr;
753   Объявляет — FNiagaraEmitterHandle HandleToDuplicate;
754   Цикл — for (TObjectIterator<UNiagaraSystem> OtherSystemIt; OtherSystemIt; ++OtherSystemIt)
756     Объявляет — UNiagaraSystem* OtherSystem = *OtherSystemIt;
757     Если (OtherSystem->GetPathName() == EmitterHandleToDuplicate.SystemPath)
759       Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OtherSystem->GetEmitterHandles())
761         Если (EmitterHandle.GetId() == EmitterHandleToDuplicate.EmitterHandleId)
763           Записывает в SourceSystem значение OtherSystem
764           Записывает в HandleToDuplicate значение EmitterHandle
765           Выходит из ближайшего цикла или switch — break;
770     Если (SourceSystem != nullptr && HandleToDuplicate.IsValid())
772       Выходит из ближайшего цикла или switch — break;
776   Если (SourceSystem != nullptr && HandleToDuplicate.IsValid())
778     Объявляет — const FNiagaraEmitterHandle& EmitterHandle = GetSystem().DuplicateEmitterHandle(HandleToDuplicate, FNiagaraUtilities::GetUniqueName(HandleToDuplicate.GetName(), EmitterHandleNames));
779     Вызывает FNiagaraScratchPadUtilities::FixExternalScratchPadScriptsForEmitter(*SourceSystem, EmitterHandle.GetInstance())
780     Вызывает EmitterHandleNames.Add(EmitterHandle.GetName())
781     Вызывает NewHandleToOriginalSystemMap.Add(EmitterHandle.GetId(), SourceSystem)
782     Если (EmitterHandleToDuplicate.OverviewNode)
784       Вызывает EmitterHandleToDuplicate.OverviewNode->Initialize(&GetSystem(), EmitterHandle.GetId())
789 Вызывает FNiagaraStackGraphUtilities::RebuildEmitterNodes(GetSystem())
790 Вызывает GetEditorData().SynchronizeOverviewGraphWithSystem(GetSystem())
791 Вызывает RefreshAll()
792 Записывает в bForceAutoCompileOnce значение true
795 Объявляет — FNiagaraUserRedirectionParameterStore& TargetParameterStore = GetSystem().GetExposedParameters();
800 Объявляет — TMap<FNiagaraVariable, FNiagaraVariable> RenamedUserParameters;
802 Перебор — for(auto& Element : NewHandleToOriginalSystemMap)
805   Если (Element.Value == &GetSystem())
807     Переходит к следующей итерации — continue;
810   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = GetEmitterHandleViewModelById(Element.Key);
811   Объявляет — TArray<FNiagaraVariable> ReferencedUserParameters = FNiagaraEditorUtilities::UserParameters::GetReferencedUserParametersFromEmitter(EmitterHandleViewModel->GetEmitterViewModel());
813   Объявляет — UNiagaraSystem* OriginalSystem = Element.Value;
815   Перебор — for(const FNiagaraVariable& UserParameter : ReferencedUserParameters)
819     Если (TargetParameterStore.FindParameterVariable(UserParameter, false) != nullptr)
821       Переходит к следующей итерации — continue;
825     Иначе
825       Если (TargetParameterStore.FindParameterVariable(UserParameter, true) != nullptr)
827         Объявляет — TArray<FNiagaraVariable> ExistingUserParameters;
828         Вызывает TargetParameterStore.GetUserParameters(ExistingUserParameters)
830         Объявляет — TSet<FName> ExistingUserParameterNames;
831         Перебор — for(const FNiagaraVariable& ExistingUserParameter : ExistingUserParameters)
833           Объявляет — FNiagaraVariable RedirectedUserParameter = ExistingUserParameter;
834           Вызывает TargetParameterStore.RedirectUserVariable(RedirectedUserParameter)
835           Вызывает ExistingUserParameterNames.Add(RedirectedUserParameter.GetName())
838         Объявляет — bool bParameterWasRenamed = RenamedUserParameters.Contains(UserParameter);
840         Если (!bParameterWasRenamed)
842           Объявляет — FNiagaraVariable NewUserParameter = FNiagaraVariable(UserParameter.GetType(), FNiagaraUtilities::GetUniqueName(UserParameter.GetName(), ExistingUserParameterNames));
843           Вызывает TargetParameterStore.AddParameter(NewUserParameter)
844           Вызывает OriginalSystem->GetExposedParameters().CopyParameterData(TargetParameterStore, UserParameter, NewUserParameter)
845           Объявляет — FNiagaraEditorUtilities::FNiagaraActionScopeConfig Config(Element.Key);
846           Вызывает FNiagaraEditorUtilities::UserParameters::ReplaceUserParameterReferences(AsShared(), UserParameter, NewUserParameter, Config)
847           Вызывает RenamedUserParameters.Add(UserParameter, NewUserParameter)
849         Иначе
851           Объявляет — FNiagaraVariable RenamedUserParameter = RenamedUserParameters[UserParameter];
852           Объявляет — FNiagaraEditorUtilities::FNiagaraActionScopeConfig Config(Element.Key);
853           Вызывает FNiagaraEditorUtilities::UserParameters::ReplaceUserParameterReferences(AsShared(), UserParameter, RenamedUserParameter, Config)
857       Иначе
859         Объявляет — const FNiagaraVariableWithOffset* ExistingUserParameter = OriginalSystem->GetExposedParameters().FindParameterVariable(UserParameter);
860         Если (ensure(ExistingUserParameter != nullptr))
862           Вызывает TargetParameterStore.AddParameter(UserParameter)
863           Вызывает OriginalSystem->GetExposedParameters().CopyParameterData(GetSystem().GetExposedParameters(), UserParameter)
869 Если (RenamedUserParameters.Num() > 0)
871   Объявляет — TSharedRef<SVerticalBox> WidgetContent = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock).Text(LOCTEXT("RenamedParametersDuringPasteNotificationStart", "Renamed the following User Parameters on the new emitters.\n")) ];
878   Перебор — for(auto& RenamedVariable : RenamedUserParameters)
880     Операция — WidgetContent->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ FNiagaraParameterUtilities::GetParameterWidget(RenamedVariable.Key, false, false) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f) [ SNew(STextBlock).Text(LOCTEXT("RenamedParametersDuringPasteParameterConnector", "to")) ] +SHorizontalBox::Slot() .AutoWidth() [ FNiagaraParameterUtilities::GetParameterWidget(RenamedVariable.Value, false, false) ] ]
904   Объявляет — TSharedRef<FNiagaraParameterNotificationWidgetProvider> WidgetProvider = MakeShared<FNiagaraParameterNotificationWidgetProvider>(WidgetContent);
905   Объявляет — FNotificationInfo Info(WidgetProvider);
906   Записывает в Info.WidthOverride значение FOptionalSize()
907   Записывает в Info.ExpireDuration значение 5.f
908   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-390838"></a>

## FNiagaraSystemViewModel::GetMessageLogGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 912 · function

```
FGuid FNiagaraSystemViewModel::GetMessageLogGuid() const
```

AST · строки 912–915

```
914 Возвращает SystemMessageLogGuidKey.IsSet() ? SystemMessageLogGuidKey.GetValue() : FGuid()
```

<a id="sym-390839"></a>

## FNiagaraSystemViewModel::AddMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 917 · function

```
FGuid FNiagaraSystemViewModel::AddMessage(UNiagaraMessageData * NewMessage) const
```

AST · строки 917–940

```
919 Объявляет — FGuid NewGuid = FGuid::NewGuid();
920 Объявляет — UNiagaraSystem& ViewedSystem = GetSystem();
921 Если (EditMode == ENiagaraSystemViewModelEditMode::SystemAsset)
923   Вызывает ViewedSystem.GetMessageStore().AddMessage(NewGuid, static_cast<UNiagaraMessageDataBase*>(NewMessage))
925 Иначе
925   Если (EditMode == ENiagaraSystemViewModelEditMode::EmitterAsset)
927     Если (ensureMsgf(EmitterHandleViewModels.Num() == 1, TEXT("There was not exactly 1 EmitterHandleViewModel for the SystemViewModel in Emitter edit mode!")))
929       Вызывает EmitterHandleViewModels[0]->AddMessage(NewMessage, NewGuid)
932   Иначе
934     Вызывает checkf(false, TEXT("New system viewmodel edit mode defined! Must implemented AddMessage() for this edit mode!"))
935     Возвращает FGuid()
938 Записывает в bPendingAssetMessagesChanged значение true
939 Возвращает NewGuid
```

<a id="sym-390840"></a>

## FNiagaraSystemViewModel::RemoveMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 942 · function

```
void FNiagaraSystemViewModel::RemoveMessage(const FGuid & MessageKey) const
```

AST · строки 942–962

```
944 Объявляет — UNiagaraSystem& ViewedSystem = GetSystem();
945 Если (EditMode == ENiagaraSystemViewModelEditMode::SystemAsset)
947   Вызывает ViewedSystem.GetMessageStore().RemoveMessage(MessageKey)
949 Иначе
949   Если (EditMode == ENiagaraSystemViewModelEditMode::EmitterAsset)
951     Если (ensureMsgf(EmitterHandleViewModels.Num() == 1, TEXT("There was not exactly 1 EmitterHandleViewModel for the SystemViewModel in Emitter edit mode!")))
953       Вызывает EmitterHandleViewModels[0]->RemoveMessage(MessageKey)
956   Иначе
958     Вызывает checkf(false, TEXT("New system viewmodel edit mode defined! Must implemented RemoveMessage() for this edit mode!"))
961 Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390841"></a>

## FNiagaraSystemViewModel::AddStackMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 964 · function

```
FGuid FNiagaraSystemViewModel::AddStackMessage(UNiagaraMessageData * NewMessage,UNiagaraNodeFunctionCall * TargetFunctionCallNode) const
```

AST · строки 964–970

```
966 Объявляет — FGuid NewGuid = FGuid::NewGuid();
967 Вызывает TargetFunctionCallNode->GetMessageStore().AddMessage(NewGuid, NewMessage)
968 Записывает в bPendingAssetMessagesChanged значение true
969 Возвращает NewGuid
```

<a id="sym-390842"></a>

## FNiagaraSystemViewModel::RemoveStackMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 972 · function

```
void FNiagaraSystemViewModel::RemoveStackMessage(const FGuid & MessageKey,UNiagaraNodeFunctionCall * TargetFunctionCallNode) const
```

AST · строки 972–976

```
974 Вызывает TargetFunctionCallNode->GetMessageStore().RemoveMessage(MessageKey)
975 Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390843"></a>

## FNiagaraSystemViewModel::DismissMessageAndRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 978 · function

```
void FNiagaraSystemViewModel::DismissMessageAndRefresh(FNiagaraMessageSourceAndStore MessageSourceAndStore,FGuid MessageKey)
```

AST · строки 978–987

```
980 Объявляет — UObject* MessageSource = MessageSourceAndStore.GetSource();
981 Если (MessageSource != nullptr)
983   Вызывает MessageSource->Modify()
984   Вызывает MessageSourceAndStore.GetStore()->DismissMessage(MessageKey)
985   Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390844"></a>

## FNiagaraSystemViewModel::DeleteEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 989 · function

```
void FNiagaraSystemViewModel::DeleteEmitters(TSet<FGuid> EmitterHandleIdsToDelete)
```

AST · строки 989–999

```
991 Если (EmitterHandleIdsToDelete.Num() > 0)
994   Вызывает ResetEmitterHandleViewModelsAndTracks()
995   Вызывает FNiagaraEditorUtilities::RemoveEmittersFromSystemByEmitterHandleId(GetSystem(), EmitterHandleIdsToDelete)
996   Вызывает RefreshAll()
997   Записывает в bForceAutoCompileOnce значение true
```

<a id="sym-390845"></a>

## FNiagaraSystemViewModel::GetPinnedEmitterHandles

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1001 · function

```
TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> FNiagaraSystemViewModel::GetPinnedEmitterHandles()
```

AST · строки 1001–1004

```
1003 Возвращает PinnedEmitterHandles
```

<a id="sym-390846"></a>

## FNiagaraSystemViewModel::SetEmitterPinnedState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1006 · function

```
void FNiagaraSystemViewModel::SetEmitterPinnedState(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel,bool bPinnedState)
```

AST · строки 1006–1017

```
1008 Если (bPinnedState)
1010   Вызывает PinnedEmitterHandles.AddUnique(EmitterHandleModel)
1012 Иначе
1014   Вызывает PinnedEmitterHandles.Remove(EmitterHandleModel)
1016 Вызывает OnPinnedChangedDelegate.Broadcast()
```

<a id="sym-390847"></a>

## FNiagaraSystemViewModel::GetOnPinnedEmittersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1019 · function

```
FNiagaraSystemViewModel::FOnPinnedEmittersChanged & FNiagaraSystemViewModel::GetOnPinnedEmittersChanged()
```

Границы Ctags · строки 1019–1022

```
1021 Возвращает OnPinnedChangedDelegate
```

<a id="sym-390848"></a>

## FNiagaraSystemViewModel::GetIsEmitterPinned

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1024 · function

```
bool FNiagaraSystemViewModel::GetIsEmitterPinned(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel)
```

AST · строки 1024–1027

```
1026 Возвращает PinnedEmitterHandles.ContainsByPredicate([=](TSharedRef<FNiagaraEmitterHandleViewModel> Model) {return Model==EmitterHandleModel;})
```

<a id="sym-390849"></a>

## FNiagaraSystemViewModel::GetIsEmitterPinned::__anon16a9887b0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1026 · function

```
FNiagaraSystemViewModel::GetIsEmitterPinned::__anon16a9887b0302(TSharedRef<FNiagaraEmitterHandleViewModel> Model)
```

Лямбда AST · строки 1026–1026

```
1026 Захват лямбды — [=]
1026 Возвращает Model==EmitterHandleModel
```

<a id="sym-390850"></a>

## FNiagaraSystemViewModel::OnEmitterHandleViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1030 · function

```
FNiagaraSystemViewModel::FOnEmitterHandleViewModelsChanged & FNiagaraSystemViewModel::OnEmitterHandleViewModelsChanged()
```

Границы Ctags · строки 1030–1033

```
1032 Возвращает OnEmitterHandleViewModelsChangedDelegate
```

<a id="sym-390851"></a>

## FNiagaraSystemViewModel::OnPostSequencerTimeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1035 · function

```
FNiagaraSystemViewModel::FOnPostSequencerTimeChange & FNiagaraSystemViewModel::OnPostSequencerTimeChanged()
```

Границы Ctags · строки 1035–1038

```
1037 Возвращает OnPostSequencerTimeChangeDelegate
```

<a id="sym-390852"></a>

## FNiagaraSystemViewModel::OnSystemCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1040 · function

```
FNiagaraSystemViewModel::FOnSystemCompiled & FNiagaraSystemViewModel::OnSystemCompiled()
```

Границы Ctags · строки 1040–1043

```
1042 Возвращает OnSystemCompiledDelegate
```

<a id="sym-390853"></a>

## FNiagaraSystemViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1045 · function

```
void FNiagaraSystemViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1045–1083

```
1047 Если (PreviewComponent != nullptr)
1049   Вызывает Collector.AddReferencedObject(PreviewComponent)
1051 Если (NiagaraSequence != nullptr)
1053   Вызывает Collector.AddReferencedObject(NiagaraSequence)
1055 Если (SystemStackViewModel != nullptr)
1057   Вызывает Collector.AddReferencedObject(SystemStackViewModel)
1059 Если (EditorDocumentsViewModel != nullptr)
1061   Вызывает Collector.AddReferencedObject(EditorDocumentsViewModel)
1063 Если (SelectionViewModel != nullptr)
1065   Вызывает Collector.AddReferencedObject(SelectionViewModel)
1067 Если (ScriptScratchPadViewModel != nullptr)
1069   Вызывает Collector.AddReferencedObject(ScriptScratchPadViewModel)
1071 Если (CurveSelectionViewModel != nullptr)
1073   Вызывает Collector.AddReferencedObject(CurveSelectionViewModel)
1075 Если (ScalabilityViewModel != nullptr)
1077   Вызывает Collector.AddReferencedObject(ScalabilityViewModel)
1079 Если (UserParametersHierarchyViewModel != nullptr)
1081   Вызывает Collector.AddReferencedObject(UserParametersHierarchyViewModel)
```

<a id="sym-390854"></a>

## FNiagaraSystemViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1085 · function

```
void FNiagaraSystemViewModel::PostUndo(bool bSuccess)
```

AST · строки 1085–1091

```
1088 Вызывает System->KillAllActiveCompilations()
1089 Вызывает ResetStack()
1090 Вызывает System->RequestCompile(false)
```

<a id="sym-390855"></a>

## FNiagaraSystemViewModel::WaitingOnCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1093 · function

```
bool FNiagaraSystemViewModel::WaitingOnCompilation() const
```

AST · строки 1093–1096

```
1095 Возвращает GetSystem().HasOutstandingCompilationRequests(true)
```

<a id="sym-390856"></a>

## FNiagaraSystemViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1098 · function

```
void FNiagaraSystemViewModel::Tick(float DeltaTime)
```

AST · строки 1098–1163

```
1100 Если (System == nullptr)
1104   Завершает вызов без значения
1107 Если (bCompilePendingCompletion && GetSystem().HasOutstandingCompilationRequests() == false)
1109   Записывает в bCompilePendingCompletion значение false
1110   Вызывает OnSystemCompiled().Broadcast()
1113 Если (!SystemScriptViewModel.IsValid())
1115   Завершает вызов без значения
1118 Вызывает TickCompileStatus()
1120 Объявляет — bool bAutoCompileThisFrame = GetDefault<UNiagaraEditorSettings>()->GetAutoCompile() && bCanAutoCompile && GetLatestCompileStatus() == ENiagaraScriptCompileStatus::NCS_Dirty;
1121 Если ((bForceAutoCompileOnce || bAutoCompileThisFrame) && !WaitingOnCompilation())
1123   Вызывает CompileSystem(false)
1124   Записывает в bForceAutoCompileOnce значение false
1127 Если (bResetRequestPending)
1129   Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem)
1132 Если (EmitterIdsRequiringSequencerTrackUpdate.Num() > 0)
1134   Вызывает UpdateSequencerTracksForEmitters(EmitterIdsRequiringSequencerTrackUpdate)
1135   Вызывает EmitterIdsRequiringSequencerTrackUpdate.Empty()
1138 Если (SystemStackViewModel != nullptr)
1140   Вызывает SystemStackViewModel->Tick()
1143 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
1145   Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->Tick()
1148 Если (SelectionViewModel != nullptr)
1150   Вызывает SelectionViewModel->Tick()
1153 Если (CurveSelectionViewModel != nullptr)
1155   Вызывает CurveSelectionViewModel->Tick()
1158 Если (bPendingAssetMessagesChanged)
1160   Записывает в bPendingAssetMessagesChanged значение false
1161   Вызывает RefreshAssetMessages()
```

<a id="sym-390857"></a>

## FNiagaraSystemViewModel::NotifyPreSave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1165 · function

```
void FNiagaraSystemViewModel::NotifyPreSave()
```

AST · строки 1165–1183

```
1167 Если (System->HasOutstandingCompilationRequests(true))
1169   Вызывает UE_LOGF(LogNiagaraEditor, Log, "System %ls has pending compile jobs. Waiting for that code to complete before Saving..", *System->GetName())
1170   Вызывает System->WaitForCompilationComplete(true)
1174 Если (bSupportCompileForEdit && bIsCompileForEdit)
1176   Вызывает check(System->GetCompileForEdit())
1177   Вызывает System->SetCompileForEdit(false)
1178   Вызывает System->RequestCompile(false)
1179   Вызывает System->WaitForCompilationComplete(true)
1182 Вызывает OnPreSaveDelegate.Broadcast()
```

<a id="sym-390858"></a>

## FNiagaraSystemViewModel::NotifyPostSave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1185 · function

```
void FNiagaraSystemViewModel::NotifyPostSave()
```

AST · строки 1185–1195

```
1188 Если (bSupportCompileForEdit && bIsCompileForEdit)
1190   Вызывает check(!System->GetCompileForEdit())
1191   Вызывает System->SetCompileForEdit(true)
1192   Вызывает System->RequestCompile(false)
1193   Вызывает System->WaitForCompilationComplete(true)
```

<a id="sym-390859"></a>

## FNiagaraSystemViewModel::NotifyPreClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1197 · function

```
void FNiagaraSystemViewModel::NotifyPreClose()
```

AST · строки 1197–1205

```
1199 Если (GetSystem().HasOutstandingCompilationRequests(true))
1201   Вызывает UE_LOGF(LogNiagaraEditor, Log, "System %ls has pending compile jobs. Waiting for that code to complete before Closing..", *GetSystem().GetName())
1202   Вызывает GetSystem().WaitForCompilationComplete(true)
1204 Вызывает OnPreCloseDelegate.Broadcast()
```

<a id="sym-390860"></a>

## FNiagaraSystemViewModel::OnPreSave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1207 · function

```
FSimpleMulticastDelegate & FNiagaraSystemViewModel::OnPreSave()
```

Границы Ctags · строки 1207–1210

```
1209 Возвращает OnPreSaveDelegate
```

<a id="sym-390861"></a>

## FNiagaraSystemViewModel::OnPreClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1212 · function

```
FNiagaraSystemViewModel::FOnPreClose & FNiagaraSystemViewModel::OnPreClose()
```

Границы Ctags · строки 1212–1215

```
1214 Возвращает OnPreCloseDelegate
```

<a id="sym-390862"></a>

## FNiagaraSystemViewModel::OnRequestFocusTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1217 · function

```
FNiagaraSystemViewModel::FOnRequestFocusTab & FNiagaraSystemViewModel::OnRequestFocusTab()
```

Границы Ctags · строки 1217–1220

```
1219 Возвращает OnRequestFocusTabDelegate
```

<a id="sym-390863"></a>

## FNiagaraSystemViewModel::FocusTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1222 · function

```
void FNiagaraSystemViewModel::FocusTab(FName TabName,bool bDrawAttention)
```

Передаёт управление OnRequestFocusTabDelegate.Broadcast с аргументами TabName, bDrawAttention. Сам вызов записан как отдельная инструкция.

AST · строки 1222–1225

```
1224 Вызывает OnRequestFocusTabDelegate.Broadcast(TabName, bDrawAttention)
```

<a id="sym-390864"></a>

## FNiagaraSystemViewModel::GetToolkitCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1227 · function

```
TSharedPtr<FUICommandList> FNiagaraSystemViewModel::GetToolkitCommands()
```

Возвращает результат ToolkitCommands.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1227–1230

```
1229 Возвращает ToolkitCommands.Pin()
```

<a id="sym-390865"></a>

## FNiagaraSystemViewModel::SetToolkitCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1232 · function

```
void FNiagaraSystemViewModel::SetToolkitCommands(const TSharedRef<FUICommandList> & InToolkitCommands)
```

Выполняет присваивание ToolkitCommands из InToolkitCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1232–1235

```
1234 Записывает в ToolkitCommands значение InToolkitCommands
```

<a id="sym-390866"></a>

## FNiagaraSystemViewModel::GetStackModuleDataByModuleEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1237 · function

```
const TArray<FNiagaraStackModuleData> & FNiagaraSystemViewModel::GetStackModuleDataByModuleEntry(const UNiagaraStackEntry * ModuleEntry)
```

Границы Ctags · строки 1237–1253

```
1239 Объявляет — FGuid EmitterHandleId = FGuid();
1240 Объявляет — FVersionedNiagaraEmitter Emitter;
1241 Если (ModuleEntry->GetEmitterViewModel().IsValid())
1243   Записывает в Emitter значение ModuleEntry->GetEmitterViewModel()->GetEmitter()
1244   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = GetEmitterHandleViewModelForEmitter(Emitter);
1245   Если (ensureMsgf(EmitterHandleViewModel.IsValid(), TEXT("Failed to get the emitter handle view model for emitter %s while getting stack module data."), *Emitter.Emitter->GetPathName()))
1247     Записывает в EmitterHandleId значение EmitterHandleViewModel->GetId()
1251 Объявляет — TArray<FNiagaraStackModuleData>* StackModuleData = GuidToCachedStackModuleData.Find(EmitterHandleId);
1252 Возвращает StackModuleData != nullptr ? *StackModuleData : BuildAndCacheStackModuleData(EmitterHandleId, Emitter)
```

<a id="sym-390867"></a>

## FNiagaraSystemViewModel::GetStackModuleDataByEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1255 · function

```
const TArray<FNiagaraStackModuleData> & FNiagaraSystemViewModel::GetStackModuleDataByEmitterHandleId(FGuid EmitterHandleId)
```

Границы Ctags · строки 1255–1274

```
1257 Объявляет — TArray<FNiagaraStackModuleData>* StackModuleData = GuidToCachedStackModuleData.Find(EmitterHandleId);
1258 Если (StackModuleData != nullptr)
1260   Возвращает *StackModuleData
1263 Объявляет — FVersionedNiagaraEmitter Emitter;
1264 Если (EmitterHandleId.IsValid())
1266   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = GetEmitterHandleViewModelById(EmitterHandleId);
1267   Если (ensureMsgf(EmitterHandleViewModel.IsValid(), TEXT("Failed to get the emitter handle view model for emitter handle id %s while getting stack module data."), *EmitterHandleId.ToString(EGuidFormats::DigitsWithHyphens)))
1269     Записывает в Emitter значение EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter()
1273 Возвращает BuildAndCacheStackModuleData(EmitterHandleId, Emitter)
```

<a id="sym-390868"></a>

## FNiagaraSystemViewModel::BuildAndCacheStackModuleData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1276 · function

```
const TArray<FNiagaraStackModuleData> & FNiagaraSystemViewModel::BuildAndCacheStackModuleData(FGuid EmitterHandleId,const FVersionedNiagaraEmitter & Emitter)
```

Границы Ctags · строки 1276–1286

```
1278 Объявляет — TArray<FNiagaraStackModuleData>& StackModuleData = GuidToCachedStackModuleData.Add(EmitterHandleId);
1279 Объявляет — TArray<UNiagaraScript*> OrderedScripts;
1280 Вызывает GetOrderedScriptsForEmitter(Emitter, OrderedScripts)
1281 Перебор — for(UNiagaraScript* OrderedScript : OrderedScripts)
1283   Вызывает BuildStackModuleData(OrderedScript, EmitterHandleId, StackModuleData)
1285 Возвращает StackModuleData
```

<a id="sym-390869"></a>

## FNiagaraSystemViewModel::GetSelectedEmitterHandleViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1288 · function

```
TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> FNiagaraSystemViewModel::GetSelectedEmitterHandleViewModels()
```

AST · строки 1288–1301

```
1290 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> SelectedEmitterHandleViewModels;
1291 Объявляет — const TArray<FGuid>& SelectedEmitterHandleIds = GetSelectionViewModel()->GetSelectedEmitterHandleIds();
1293 Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
1295   Если (SelectedEmitterHandleIds.Contains(EmitterHandleViewModel->GetId()))
1297     Вызывает SelectedEmitterHandleViewModels.Add(EmitterHandleViewModel)
1300 Возвращает SelectedEmitterHandleViewModels
```

<a id="sym-390870"></a>

## FNiagaraSystemViewModel::GetEditorOnlyParametersAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1303 · function

```
UNiagaraEditorParametersAdapter * FNiagaraSystemViewModel::GetEditorOnlyParametersAdapter() const
```

AST · строки 1303–1312

```
1305 Если (EditMode == ENiagaraSystemViewModelEditMode::SystemAsset)
1307   Возвращает CastChecked<UNiagaraEditorParametersAdapter>(System->GetEditorParameters())
1310 Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetEmitterHandleViewModels()[0]->GetEmitterHandle()->GetEmitterData();
1311 Возвращает EmitterData ? CastChecked<UNiagaraEditorParametersAdapter>(EmitterData->GetEditorParameters()) : nullptr
```

<a id="sym-390871"></a>

## FNiagaraSystemViewModel::GetOrderedScriptsForEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1314 · function

```
void FNiagaraSystemViewModel::GetOrderedScriptsForEmitterHandleId(FGuid EmitterHandleId,TArray<UNiagaraScript * > & OutScripts)
```

AST · строки 1314–1323

```
1316 Объявляет — FVersionedNiagaraEmitter Emitter;
1317 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = GetEmitterHandleViewModelById(EmitterHandleId);
1318 Если (EmitterHandleViewModel.IsValid())
1320   Записывает в Emitter значение EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter()
1322 Вызывает GetOrderedScriptsForEmitter(Emitter, OutScripts)
```

<a id="sym-390872"></a>

## FNiagaraSystemViewModel::GetOrderedScriptsForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1325 · function

```
void FNiagaraSystemViewModel::GetOrderedScriptsForEmitter(const FVersionedNiagaraEmitter & Emitter,TArray<UNiagaraScript * > & OutScripts)
```

AST · строки 1325–1344

```
1327 Вызывает OutScripts.Add(System->GetSystemSpawnScript())
1328 Вызывает OutScripts.Add(System->GetSystemUpdateScript())
1329 Объявляет — FVersionedNiagaraEmitterData* EmitterData = Emitter.GetEmitterData();
1330 Если (EmitterData != nullptr)
1332   Вызывает OutScripts.Add(EmitterData->EmitterSpawnScriptProps.Script)
1333   Вызывает OutScripts.Add(EmitterData->EmitterUpdateScriptProps.Script)
1334   Вызывает OutScripts.Add(EmitterData->SpawnScriptProps.Script)
1335   Вызывает OutScripts.Add(EmitterData->UpdateScriptProps.Script)
1336   Перебор — for (UNiagaraSimulationStageBase* SimulationStage : EmitterData->GetSimulationStages())
1338     Если (SimulationStage->bEnabled)
1340       Вызывает OutScripts.Add(SimulationStage->Script)
```

<a id="sym-390873"></a>

## FNiagaraSystemViewModel::GetSystemStackViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1346 · function

```
UNiagaraStackViewModel * FNiagaraSystemViewModel::GetSystemStackViewModel()
```

AST · строки 1346–1349

```
1348 Возвращает SystemStackViewModel
```

<a id="sym-390874"></a>

## FNiagaraSystemViewModel::GetSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1351 · function

```
UNiagaraSystemSelectionViewModel * FNiagaraSystemViewModel::GetSelectionViewModel()
```

AST · строки 1351–1354

```
1353 Возвращает SelectionViewModel
```

<a id="sym-390875"></a>

## FNiagaraSystemViewModel::GetScriptScratchPadViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1356 · function

```
UNiagaraScratchPadViewModel * FNiagaraSystemViewModel::GetScriptScratchPadViewModel()
```

AST · строки 1356–1359

```
1358 Возвращает ScriptScratchPadViewModel
```

<a id="sym-390876"></a>

## FNiagaraSystemViewModel::GetCurveSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1361 · function

```
UNiagaraCurveSelectionViewModel * FNiagaraSystemViewModel::GetCurveSelectionViewModel()
```

AST · строки 1361–1364

```
1363 Возвращает CurveSelectionViewModel
```

<a id="sym-390877"></a>

## FNiagaraSystemViewModel::GetScalabilityViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1366 · function

```
UNiagaraSystemScalabilityViewModel * FNiagaraSystemViewModel::GetScalabilityViewModel()
```

AST · строки 1366–1369

```
1368 Возвращает ScalabilityViewModel
```

<a id="sym-390878"></a>

## FNiagaraSystemViewModel::GetUserParametersHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1371 · function

```
UNiagaraUserParametersHierarchyViewModel * FNiagaraSystemViewModel::GetUserParametersHierarchyViewModel()
```

AST · строки 1371–1374

```
1373 Возвращает UserParametersHierarchyViewModel
```

<a id="sym-390879"></a>

## FNiagaraSystemViewModel::OnGetPlaybackSpeeds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1376 · function

```
TArray<float> FNiagaraSystemViewModel::OnGetPlaybackSpeeds() const
```

AST · строки 1376–1379

```
1378 Возвращает GetDefault<UNiagaraEditorSettings>()->GetPlaybackSpeeds()
```

<a id="sym-390880"></a>

## FNiagaraSystemViewModel::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1381 · function

```
TStatId FNiagaraSystemViewModel::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraSystemViewModel, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1381–1384

```
1383 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraSystemViewModel, STATGROUP_Tickables)
```

<a id="sym-390881"></a>

## FNiagaraSystemViewModel::OnModifiedIndirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1386 · function

```
void FNiagaraSystemViewModel::OnModifiedIndirectly(UMovieSceneSignedObject * MovieSceneSignedObject)
```

AST · строки 1386–1389

```
1388 Вызывает SequencerMovieSceneModified(Cast<UMovieScene>(MovieSceneSignedObject))
```

<a id="sym-390882"></a>

## FNiagaraSystemViewModel::OnModifiedDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1391 · function

```
void FNiagaraSystemViewModel::OnModifiedDirectly(UMovieSceneSignedObject * MovieSceneSignedObject)
```

AST · строки 1391–1394

```
1393 Вызывает SequencerMovieSceneModified(Cast<UMovieScene>(MovieSceneSignedObject))
```

<a id="sym-390883"></a>

## FNiagaraSystemViewModel::GetPlaceholderDataInterfaceManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1396 · function

```
TSharedRef<FNiagaraPlaceholderDataInterfaceManager> FNiagaraSystemViewModel::GetPlaceholderDataInterfaceManager()
```

Возвращает результат PlaceholderDataInterfaceManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает PlaceholderDataInterfaceManager.ToSharedRef()
```

<a id="sym-390884"></a>

## FNiagaraSystemViewModel::GetIsForDataProcessingOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1401 · function

```
bool FNiagaraSystemViewModel::GetIsForDataProcessingOnly() const
```

AST · строки 1401–1404

```
1403 Возвращает bIsForDataProcessingOnly
```

<a id="sym-390885"></a>

## FNiagaraSystemViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1406 · function

```
void FNiagaraSystemViewModel::AddParameter(const FNiagaraVariableBase & InUserParameter)
```

AST · строки 1406–1411

```
1408 Объявляет — FScopedTransaction RenameParameterTransaction(LOCTEXT("AddParameterTransaction", "Add parameter"));
1409 Вызывает System->Modify()
1410 Вызывает System->GetExposedParameters().AddParameter(InUserParameter)
```

<a id="sym-390886"></a>

## FNiagaraSystemViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1413 · function

```
bool FNiagaraSystemViewModel::RenameParameter(const FNiagaraVariable TargetParameter,const FName NewName,ENiagaraGetGraphParameterReferencesMode RenameScopeMode)
```

AST · строки 1413–1520

```
1415 Объявляет — FScopedTransaction RenameParameterTransaction(LOCTEXT("RenameParameter", "Rename parameter"));
1417 Вызывает System->Modify()
1419 Объявляет — bool bExposedParametersRename = false;
1420 Объявляет — bool bEditorOnlyParametersRename = false;
1421 Объявляет — bool bAssignmentNodeRename = false;
1424 Если (System->GetExposedParameters().IndexOf(TargetParameter) != INDEX_NONE)
1426   Объявляет — FNiagaraParameterStore* ExposedParametersStore = &System->GetExposedParameters();
1427   Объявляет — TArray<FNiagaraVariable> OwningParameters;
1428   Вызывает ExposedParametersStore->GetParameters(OwningParameters)
1429   Если (OwningParameters.ContainsByPredicate([NewName](const FNiagaraVariable& Variable) { return Variable.GetName() == NewName; }))
1432     Вызывает ExposedParametersStore->RemoveParameter(TargetParameter)
1434   Иначе
1437     Вызывает GetEditorData().RenameUserScriptVariable(TargetParameter, NewName)
1438     Вызывает ExposedParametersStore->RenameParameter(TargetParameter, NewName)
1441   Объявляет — FNiagaraVariable NewVariable = TargetParameter;
1442   Вызывает NewVariable.SetName(NewName)
1444   Объявляет — FNiagaraEditorUtilities::FNiagaraActionScopeConfig Config;
1445   Записывает в Config.bIncludeSystem значение true
1446   Записывает в Config.bIncludeEmitters значение true
1447   Вызывает FNiagaraEditorUtilities::UserParameters::ReplaceUserParameterReferences(AsShared(), TargetParameter, NewVariable, Config)
1449   Записывает в bExposedParametersRename значение true
1453 Перебор — for (const FNiagaraGraphParameterReference& ParameterReference : GetGraphParameterReferences(TargetParameter, RenameScopeMode))
1455   Объявляет — UNiagaraNode* ReferenceNode = Cast<UNiagaraNode>(ParameterReference.Value);
1456   Если (ReferenceNode != nullptr)
1458     Объявляет — UNiagaraNodeAssignment* OwningAssignmentNode = ReferenceNode->GetTypedOuter<UNiagaraNodeAssignment>();
1459     Если (OwningAssignmentNode != nullptr)
1462       Обновляет bAssignmentNodeRename операцией |= с FNiagaraStackGraphUtilities::TryRenameAssignmentTarget(*OwningAssignmentNode, TargetParameter, NewName)
1464     Иначе
1467       Объявляет — UNiagaraNodeParameterMapGet* ReferenceGetNode = Cast<UNiagaraNodeParameterMapGet>(ReferenceNode);
1468       Если (ReferenceGetNode != nullptr)
1470         Если (ReferenceGetNode->Pins.ContainsByPredicate([&ParameterReference](UEdGraphPin* Pin) { return Pin->PersistentGuid == ParameterReference.Key; }))
1472           Вызывает ReferenceGetNode->GetNiagaraGraph()->RenameParameter(TargetParameter, NewName, true)
1480 Объявляет — UNiagaraEditorParametersAdapter* EditorParametersAdapter = GetEditorOnlyParametersAdapter();
1481 Если (auto* ScriptVariablePtr = EditorParametersAdapter->GetParameters().FindByPredicate([&TargetParameter](const UNiagaraScriptVariable* ScriptVariable) { return ScriptVariable->Variable.GetName() == TargetParameter.GetName(); }))
1483   Вызывает EditorParametersAdapter->Modify()
1484   Объявляет — UNiagaraScriptVariable* ScriptVariable = *ScriptVariablePtr;
1485   Вызывает ScriptVariable->Modify()
1486   Вызывает ScriptVariable->Variable.SetName(NewName)
1487   Вызывает ScriptVariable->UpdateChangeId()
1488   Записывает в bEditorOnlyParametersRename значение true
1491   Вызывает FNiagaraParameterDefinitionsUtilities::TrySubscribeScriptVarToDefinitionByName(ScriptVariable, this)
1495 Если (bExposedParametersRename | bEditorOnlyParametersRename | bAssignmentNodeRename)
1497   Если (TargetParameter.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString) || TargetParameter.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
1499     Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : GetSelectedEmitterHandleViewModels())
1501       Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
1502       Вызывает EmitterHandle->GetInstance().Emitter->HandleVariableRenamed(TargetParameter, FNiagaraVariableBase(TargetParameter.GetType(), NewName), true, EmitterHandle->GetInstance().Version)
1503       Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->RequestRefreshDeferred()
1506   Иначе
1508     Вызывает System->HandleVariableRenamed(TargetParameter, FNiagaraVariableBase(TargetParameter.GetType(), NewName), true)
1513   Вызывает CompileSystem(false)
1515   Вызывает GetSystemStackViewModel()->RequestRefreshDeferred()
1516   Возвращает true
1519 Возвращает false
```

<a id="sym-390887"></a>

## FNiagaraSystemViewModel::RenameParameter::__anon16a9887b0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1429 · function

```
FNiagaraSystemViewModel::RenameParameter::__anon16a9887b0402(const FNiagaraVariable& Variable)
```

Лямбда AST · строки 1429–1429

```
1429 Захват лямбды — [NewName]
1429 Возвращает Variable.GetName() == NewName
```

<a id="sym-390888"></a>

## FNiagaraSystemViewModel::RenameParameter::__anon16a9887b0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1470 · function

```
FNiagaraSystemViewModel::RenameParameter::__anon16a9887b0502(UEdGraphPin* Pin)
```

Лямбда AST · строки 1470–1470

```
1470 Захват лямбды — [&ParameterReference]
1470 Возвращает Pin->PersistentGuid == ParameterReference.Key
```

<a id="sym-390889"></a>

## FNiagaraSystemViewModel::RenameParameter::__anon16a9887b0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1481 · function

```
FNiagaraSystemViewModel::RenameParameter::__anon16a9887b0602(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 1481–1481

```
1481 Захват лямбды — [&TargetParameter]
1481 Возвращает ScriptVariable->Variable.GetName() == TargetParameter.GetName()
```

<a id="sym-390890"></a>

## FNiagaraSystemViewModel::DeleteParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1522 · function

```
bool FNiagaraSystemViewModel::DeleteParameter(const FNiagaraVariableBase Parameter)
```

AST · строки 1522–1555

```
1524 Объявляет — FScopedTransaction RenameParameterTransaction(LOCTEXT("DeleteParameter", "Delete parameter"));
1526 Вызывает System->Modify()
1529 Если (System->GetExposedParameters().IndexOf(Parameter) != INDEX_NONE)
1531   Объявляет — FNiagaraEditorUtilities::FNiagaraActionScopeConfig Config;
1532   Записывает в Config.bIncludeSystem значение true
1533   Записывает в Config.bIncludeEmitters значение true
1534   Вызывает FNiagaraEditorUtilities::UserParameters::DeleteUserParameterReferences(AsShared(), Parameter, Config)
1536   Вызывает System->GetExposedParameters().RemoveParameter(Parameter)
1538 Иначе
1540   Если (UNiagaraEditorParametersAdapter* EditorParametersAdapter = GetEditorOnlyParametersAdapter())
1542     Объявляет — auto MatchingParameter = [&Parameter](const UNiagaraScriptVariable* ScriptVariable) -> bool { return ScriptVariable && ScriptVariable->Variable.IsEquivalent(Parameter); };
1547     Вызывает EditorParametersAdapter->Modify()
1548     Вызывает EditorParametersAdapter->GetParameters().RemoveAll(MatchingParameter)
1552 Вызывает System->HandleVariableRemoved(Parameter, true)
1554 Возвращает true
```

<a id="sym-390891"></a>

## FNiagaraSystemViewModel::DeleteParameter::__anon16a9887b0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1543 · function

```
bool FNiagaraSystemViewModel::DeleteParameter::__anon16a9887b0702(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 1543–1545

```
1542 Захват лямбды — [&Parameter]
1544 Возвращает ScriptVariable && ScriptVariable->Variable.IsEquivalent(Parameter)
```

<a id="sym-390892"></a>

## FNiagaraSystemViewModel::SetParameterDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1557 · function

```
bool FNiagaraSystemViewModel::SetParameterDefaultValue(const FNiagaraVariableBase & InUserParameter,const FNiagaraVariant & InDefaultValue)
```

AST · строки 1557–1600

```
1559 Объявляет — int32 ParameterOffset = System->GetExposedParameters().IndexOf(InUserParameter);
1560 Если (ParameterOffset == INDEX_NONE)
1562   Возвращает false
1565 Объявляет — const FNiagaraTypeDefinition& ParameterType = InUserParameter.GetType();
1566 Если (ParameterType.IsDataInterface() && (InDefaultValue.GetDataInterface() == nullptr || InDefaultValue.GetDataInterface()->GetClass() != ParameterType.GetClass()))
1568   Возвращает false
1570 Если (ParameterType.GetStruct() != nullptr && InDefaultValue.GetNumBytes() != ParameterType.GetSize())
1572   Возвращает false
1575 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetUserParameterDefaultValueTransaction", "Set User Parameter Default"));
1576 Вызывает System->Modify()
1577 Если (ParameterType.IsDataInterface())
1579   Объявляет — UNiagaraDataInterface* DataInterface = System->GetExposedParameters().GetDataInterface(ParameterOffset);
1580   Вызывает DataInterface->Modify()
1581   Вызывает InDefaultValue.GetDataInterface()->CopyTo(DataInterface)
1583 Иначе
1583   Если (ParameterType.IsUObject())
1585     Вызывает System->GetExposedParameters().SetUObject(InDefaultValue.GetUObject(), ParameterOffset)
1587   Иначе
1589     Если (InUserParameter.GetType() == FNiagaraTypeDefinition::GetPositionDef() && InDefaultValue.GetNumBytes() == sizeof(FVector))
1591       Объявляет — FVector* PositionVector = (FVector*)InDefaultValue.GetBytes();
1592       Вызывает System->GetExposedParameters().SetPositionParameterValue(*PositionVector, InUserParameter.GetName())
1594     Иначе
1596       Вызывает System->GetExposedParameters().SetParameterData(InDefaultValue.GetBytes(), ParameterOffset, InDefaultValue.GetNumBytes())
1599 Возвращает true
```

<a id="sym-390893"></a>

## FNiagaraSystemViewModel::GetAllGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1602 · function

```
TArray<UNiagaraGraph * > FNiagaraSystemViewModel::GetAllGraphs()
```

AST · строки 1602–1654

```
1604 Объявляет — TArray<UNiagaraGraph*> OutGraphs;
1607 Объявляет — auto AddToOutGraphsChecked = [&OutGraphs](const TWeakObjectPtr<UNiagaraGraph>& WeakGraph) { UNiagaraGraph* Graph = WeakGraph.Get(); if (Graph == nullptr) { ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!")); return; } OutGraphs.Add(Graph); };
1617 Если (GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
1619   Объявляет — TArray<UNiagaraGraph*> Graphs;
1620   Вызывает AddToOutGraphsChecked(GetSystemScriptViewModel()->GetGraphViewModel()->GetGraph())
1622   Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
1624     Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
1625     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle ? EmitterHandle->GetEmitterData() : nullptr;
1626     Если (EmitterData && EmitterData->GraphSource)
1628       Если (UNiagaraGraph* Graph = Cast<UNiagaraScriptSource>(EmitterData->GraphSource)->NodeGraph)
1630         Вызывает OutGraphs.Add(Graph)
1635 Иначе
1637   Объявляет — FNiagaraEmitterHandle* EmitterHandle = GetEmitterHandleViewModels()[0]->GetEmitterHandle();
1638   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle ? EmitterHandle->GetEmitterData() : nullptr;
1639   Если (EmitterData && EmitterData->GraphSource)
1641     Если (UNiagaraGraph* Graph = Cast<UNiagaraScriptSource>(EmitterData->GraphSource)->NodeGraph)
1643       Вызывает OutGraphs.Add(Graph)
1648 Объявляет — TArray<UNiagaraGraph*> EdGraphs = GetDocumentViewModel()->GetEditableGraphsForActiveScriptDocument();
1649 Перебор — for (UNiagaraGraph* Graph : EdGraphs)
1651   Вызывает OutGraphs.AddUnique(Graph)
1653 Возвращает OutGraphs
```

<a id="sym-390894"></a>

## FNiagaraSystemViewModel::GetAllGraphs::__anon16a9887b0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1607 · function

```
FNiagaraSystemViewModel::GetAllGraphs::__anon16a9887b0802(const TWeakObjectPtr<UNiagaraGraph>& WeakGraph)
```

Лямбда AST · строки 1607–1615

```
1607 Захват лямбды — [&OutGraphs]
1608 Объявляет — UNiagaraGraph* Graph = WeakGraph.Get();
1609 Если (Graph == nullptr)
1611   Вызывает ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!"))
1612   Завершает вызов без значения
1614 Вызывает OutGraphs.Add(Graph)
```

<a id="sym-390895"></a>

## FNiagaraSystemViewModel::GetSelectedGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1656 · function

```
TArray<UNiagaraGraph * > FNiagaraSystemViewModel::GetSelectedGraphs()
```

AST · строки 1656–1693

```
1658 Объявляет — TArray<UNiagaraGraph*> SelectedGraphs;
1661 Объявляет — auto AddToSelectedGraphsChecked = [&SelectedGraphs](const TWeakObjectPtr<UNiagaraGraph>& WeakGraph) { UNiagaraGraph* Graph = WeakGraph.Get(); if (Graph == nullptr) { ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!")); return; } SelectedGraphs.Add(Graph); };
1671 Если (GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
1673   Перебор — for (const TWeakObjectPtr<UNiagaraGraph>& WeakGraph : SystemGraphSelectionViewModel->GetSelectedEmitterScriptGraphs())
1675     Вызывает AddToSelectedGraphsChecked(WeakGraph)
1677   Вызывает AddToSelectedGraphsChecked(GetSystemScriptViewModel()->GetGraphViewModel()->GetGraph())
1679 Иначе
1681   Если (FVersionedNiagaraEmitterData* EmitterData = GetEmitterHandleViewModels()[0]->GetEmitterHandle()->GetEmitterData())
1683     Вызывает SelectedGraphs.Add(CastChecked<UNiagaraScriptSource>(EmitterData->GraphSource)->NodeGraph)
1687 Объявляет — TArray<UNiagaraGraph*> EdGraphs = GetDocumentViewModel()->GetEditableGraphsForActiveScriptDocument();
1688 Перебор — for (UNiagaraGraph* Graph : EdGraphs)
1690   Вызывает SelectedGraphs.AddUnique(Graph)
1692 Возвращает SelectedGraphs
```

<a id="sym-390896"></a>

## FNiagaraSystemViewModel::GetSelectedGraphs::__anon16a9887b0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1661 · function

```
FNiagaraSystemViewModel::GetSelectedGraphs::__anon16a9887b0902(const TWeakObjectPtr<UNiagaraGraph>& WeakGraph)
```

Лямбда AST · строки 1661–1669

```
1661 Захват лямбды — [&SelectedGraphs]
1662 Объявляет — UNiagaraGraph* Graph = WeakGraph.Get();
1663 Если (Graph == nullptr)
1665   Вызывает ensureMsgf(false, TEXT("Encountered null graph when gathering editable graphs for system parameter panel viewmodel!"))
1666   Завершает вызов без значения
1668 Вызывает SelectedGraphs.Add(Graph)
```

<a id="sym-390897"></a>

## FNiagaraSystemViewModel::GetGraphParameterReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1695 · function

```
TArray<FNiagaraGraphParameterReference> FNiagaraSystemViewModel::GetGraphParameterReferences(const FNiagaraVariable & Parameter,ENiagaraGetGraphParameterReferencesMode Mode)
```

AST · строки 1695–1796

```
1697 Объявляет — TArray<UNiagaraGraph*> TargetGraphs;
1698 Если (Mode == ENiagaraGetGraphParameterReferencesMode::AllGraphs)
1700   Записывает в TargetGraphs значение GetAllGraphs()
1702 Иначе
1702   Если (Mode == ENiagaraGetGraphParameterReferencesMode::SelectedGraphs)
1704     Записывает в TargetGraphs значение GetSelectedGraphs()
1706   Иначе
1708     Вызывает ensureMsgf(false, TEXT("Encountered unexpected ENiagaraGetGraphParameterReferencesMode value!"))
1709     Возвращает TArray<FNiagaraGraphParameterReference>()
1713 Объявляет — TArray<FNiagaraGraphParameterReference> GraphParameterReferences;
1714 Перебор — for (const UNiagaraGraph* Graph : TargetGraphs)
1716   Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
1717   Вызывает Graph->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
1718   Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
1720     Объявляет — UNiagaraNode* NodeToTraverse = OutputNode;
1721     Если (OutputNode->GetUsage() == ENiagaraScriptUsage::SystemSpawnScript || OutputNode->GetUsage() == ENiagaraScriptUsage::SystemUpdateScript)
1724       Объявляет — UEdGraphPin* InputPin = FNiagaraStackGraphUtilities::GetParameterMapInputPin(*NodeToTraverse);
1725       Цикл с условием — while (NodeToTraverse != nullptr && InputPin != nullptr && InputPin->LinkedTo.Num() == 1 && (NodeToTraverse->IsA<UNiagaraNodeOutput>() || NodeToTraverse->IsA<UNiagaraNodeEmitter>()))
1728         Записывает в NodeToTraverse значение Cast<UNiagaraNode>(InputPin->LinkedTo[0]->GetOwningNode())
1729         Записывает в InputPin значение NodeToTraverse != nullptr ? FNiagaraStackGraphUtilities::GetParameterMapInputPin(*NodeToTraverse) : nullptr
1733     Если (NodeToTraverse == nullptr)
1735       Переходит к следующей итерации — continue;
1738     Объявляет — bool bIgnoreDisabled = true;
1739     Объявляет — FNiagaraParameterMapHistoryBuilder Builder;
1740     Объявляет — FVersionedNiagaraEmitter GraphOwningEmitter = Graph->GetOwningEmitter();
1741     Объявляет — FCompileConstantResolver ConstantResolver = GraphOwningEmitter.Emitter != nullptr ? FCompileConstantResolver(GraphOwningEmitter, OutputNode->GetUsage()) : FCompileConstantResolver();
1745     Вызывает Builder.SetIgnoreDisabled(bIgnoreDisabled)
1746     Записывает в *Builder.ConstantResolver значение ConstantResolver
1747     Объявляет — FName StageName;
1748     Объявляет — ENiagaraScriptUsage StageUsage = OutputNode->GetUsage();
1749     Если (StageUsage == ENiagaraScriptUsage::ParticleSimulationStageScript && GraphOwningEmitter.Emitter)
1751       Объявляет — UNiagaraSimulationStageBase* Base = GraphOwningEmitter.GetEmitterData()->GetSimulationStageById(OutputNode->GetUsageId());
1752       Если (Base)
1754         Записывает в StageName значение Base->GetStackContextReplacementName()
1757     Вызывает Builder.BeginUsage(StageUsage, StageName)
1758     Вызывает NodeToTraverse->BuildParameterMapHistory(Builder, true, false)
1759     Вызывает Builder.EndUsage()
1761     Если (Builder.Histories.Num() != 1)
1764       Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Encountered more than one parameter map history when collecting graph parameter reference collections for system parameter panel view model!")
1766     Если (Builder.Histories.Num() == 0)
1768       Переходит к следующей итерации — continue;
1771     Объявляет — const TArray<FName>& CustomIterationSourceNamespaces = Builder.Histories[0].IterationNamespaceOverridesEncountered;
1772     Цикл — for (int32 VariableIndex = 0; VariableIndex < Builder.Histories[0].Variables.Num(); VariableIndex++)
1774       Если (Parameter == Builder.Histories[0].Variables[VariableIndex])
1776         Перебор — for (const FNiagaraParameterMapHistory::FReadHistory& ReadHistory : Builder.Histories[0].PerVariableReadHistory[VariableIndex])
1778           Если (ReadHistory.ReadPin.Pin->GetOwningNode() != nullptr)
1780             Вызывает GraphParameterReferences.Add(FNiagaraGraphParameterReference(ReadHistory.ReadPin.Pin->PersistentGuid, ReadHistory.ReadPin.Pin->GetOwningNode()))
1784         Перебор — for (const FNiagaraParameterMapHistory::FModuleScopedPin& Write : Builder.Histories[0].PerVariableWriteHistory[VariableIndex])
1786           Если (Write.Pin->GetOwningNode() != nullptr)
1788             Вызывает GraphParameterReferences.Add(FNiagaraGraphParameterReference(Write.Pin->PersistentGuid, Write.Pin->GetOwningNode()))
1795 Возвращает GraphParameterReferences
```

<a id="sym-390898"></a>

## FNiagaraSystemViewModel::GetSystemMessageStores

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1798 · function

```
void FNiagaraSystemViewModel::GetSystemMessageStores(TArray<FNiagaraMessageSourceAndStore> & OutMessageStores)
```

AST · строки 1798–1803

```
1800 Вызывает OutMessageStores.Add(FNiagaraMessageSourceAndStore(*System, System->GetMessageStore()))
1801 Вызывает FNiagaraEditorUtilities::GetScriptMessageStores(System->GetSystemSpawnScript(), OutMessageStores)
1802 Вызывает FNiagaraEditorUtilities::GetScriptMessageStores(System->GetSystemUpdateScript(), OutMessageStores)
```

<a id="sym-390899"></a>

## FNiagaraSystemViewModel::RefreshAssetMessagesDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1805 · function

```
void FNiagaraSystemViewModel::RefreshAssetMessagesDeferred()
```

Выполняет присваивание bPendingAssetMessagesChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1805–1808

```
1807 Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390900"></a>

## FNiagaraSystemViewModel::SendLastCompileMessageJobs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1810 · function

```
void FNiagaraSystemViewModel::SendLastCompileMessageJobs() const
```

AST · строки 1810–1903

```
1812 Если (SystemMessageLogGuidKey.IsSet() == false)
1814   Завершает вызов без значения
1817 Операция — struct FNiagaraScriptAndOwningScriptNameString { FNiagaraScriptAndOwningScriptNameString(const UNiagaraScript* InScript, const FString& InOwningScriptNameString) : Script(InScript) , OwningScriptNameString(InOwningScriptNameString) { } const UNiagaraScript* Script; const FString OwningScriptNameString; }
1829 Объявляет — FNiagaraMessageManager* MessageManager = FNiagaraMessageManager::Get();
1830 Объявляет — int32 ErrorCount = 0;
1831 Объявляет — int32 WarningCount = 0;
1833 Объявляет — TArray<FNiagaraScriptAndOwningScriptNameString> ScriptsToGetCompileEventsFrom;
1834 Вызывает ScriptsToGetCompileEventsFrom.Add(FNiagaraScriptAndOwningScriptNameString(GetSystem().GetSystemSpawnScript(), GetSystem().GetName()))
1835 Вызывает ScriptsToGetCompileEventsFrom.Add(FNiagaraScriptAndOwningScriptNameString(GetSystem().GetSystemUpdateScript(), GetSystem().GetName()))
1836 Объявляет — const TArray<FNiagaraEmitterHandle> EmitterHandles = GetSystem().GetEmitterHandles();
1837 Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
1839   Объявляет — FVersionedNiagaraEmitter EmitterInSystem = Handle.GetInstance();
1841   Если (FVersionedNiagaraEmitterData* EmitterData = EmitterInSystem.GetEmitterData())
1843     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
1844     Вызывает EmitterData->GetScripts(EmitterScripts, false)
1845     Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
1847       Вызывает ScriptsToGetCompileEventsFrom.Add(FNiagaraScriptAndOwningScriptNameString(EmitterScript, EmitterInSystem.Emitter->GetUniqueEmitterName()))
1853 Вызывает MessageManager->ClearAssetMessagesForTopic(SystemMessageLogGuidKey.GetValue(), FNiagaraMessageTopics::CompilerTopicName)
1857 Цикл — for (int i = ScriptsToGetCompileEventsFrom.Num()-1; i >=0; --i)
1859   Объявляет — const FNiagaraScriptAndOwningScriptNameString& ScriptInfo = ScriptsToGetCompileEventsFrom[i];
1860   Объявляет — const TArray<FNiagaraCompileEvent>& CurrentCompileEvents = ScriptInfo.Script->GetVMExecutableData().LastCompileEvents;
1861   Цикл — for (int j = CurrentCompileEvents.Num() - 1; j >= 0; --j)
1863     Объявляет — const FNiagaraCompileEvent& CompileEvent = CurrentCompileEvents[j];
1864     Если (CompileEvent.Severity == FNiagaraCompileEventSeverity::Error)
1866       Операция — ErrorCount++
1868     Иначе
1868       Если (CompileEvent.Severity == FNiagaraCompileEventSeverity::Warning)
1870         Операция — WarningCount++
1873     Вызывает MessageManager->AddMessageJob(MakeUnique<FNiagaraMessageJobCompileEvent>(CompileEvent, MakeWeakObjectPtr(const_cast<UNiagaraScript*>(ScriptInfo.Script)), FGuid(), ScriptInfo.OwningScriptNameString), SystemMessageLogGuidKey.GetValue())
1877   Объявляет — const FNiagaraShaderScript* ShaderScript = ScriptInfo.Script->GetRenderThreadScript();
1878   Если (ShaderScript != nullptr && ShaderScript->IsCompilationFinished() && ScriptInfo.Script->Usage == ENiagaraScriptUsage::ParticleGPUComputeScript)
1881     Объявляет — const TArray<FString>& GPUCompileErrors = ShaderScript->GetCompileErrors();
1882     Перебор — for (const FString& String : GPUCompileErrors)
1884       Объявляет — FNiagaraCompileEventSeverity Severity = FNiagaraCompileEventSeverity::Warning;
1885       Если (String.Contains(TEXT("err0r")))
1887         Записывает в Severity значение FNiagaraCompileEventSeverity::Error
1888         Операция — ErrorCount++
1890       Иначе
1892         Операция — WarningCount++
1894       Объявляет — FNiagaraCompileEvent CompileEvent = FNiagaraCompileEvent(Severity, String);
1895       Вызывает MessageManager->AddMessageJob(MakeUnique<FNiagaraMessageJobCompileEvent>(CompileEvent, MakeWeakObjectPtr(const_cast<UNiagaraScript*>(ScriptInfo.Script)), FGuid(), ScriptInfo.OwningScriptNameString), SystemMessageLogGuidKey.GetValue())
1901 Объявляет — const FText PostCompileSummaryText = FNiagaraMessageUtilities::MakePostCompileSummaryText(FText::FromString("System"), GetLatestCompileStatus(), WarningCount, ErrorCount);
1902 Вызывает MessageManager->AddMessage(MakeShared<FNiagaraMessageText>(PostCompileSummaryText, EMessageSeverity::Info, FNiagaraMessageTopics::CompilerTopicName), SystemMessageLogGuidKey.GetValue())
```

<a id="sym-390901"></a>

## FNiagaraSystemViewModel::SendLastCompileMessageJobs::FNiagaraScriptAndOwningScriptNameString::FNiagaraScriptAndOwningScriptNameString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1819 · function

```
FNiagaraSystemViewModel::SendLastCompileMessageJobs::FNiagaraScriptAndOwningScriptNameString::FNiagaraScriptAndOwningScriptNameString(const UNiagaraScript * InScript,const FString & InOwningScriptNameString)
```

AST · строки 1819–1823

```
1820 Инициализирует — : Script(InScript) , OwningScriptNameString(InOwningScriptNameString)
1822 Пустое тело функции.
```

<a id="sym-390902"></a>

## FNiagaraSystemViewModel::InvalidateCachedCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1905 · function

```
void FNiagaraSystemViewModel::InvalidateCachedCompileStatus()
```

AST · строки 1905–1910

```
1907 Вызывает LatestCompileStatusCache.Reset()
1908 Вызывает ScriptsToCheckForStatus.Empty()
1909 Вызывает ScriptCompileStatuses.Empty()
```

<a id="sym-390903"></a>

## FNiagaraSystemViewModel::TickCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 1912 · function

```
void FNiagaraSystemViewModel::TickCompileStatus()
```

AST · строки 1912–2013

```
1916 Если (WaitingOnCompilation())
1919   Вызывает InvalidateCachedCompileStatus()
1921 Иначе
1923   Если (LatestCompileStatusCache.IsSet() == false)
1925     Объявляет — bool bCompileStatusRefreshed = false;
1926     Если (ScriptsToCheckForStatus.Num() > 0)
1929       Объявляет — UNiagaraScript* ScriptToCheck = ScriptsToCheckForStatus.Last();
1930       Вызывает ScriptsToCheckForStatus.RemoveAt(ScriptsToCheckForStatus.Num() - 1)
1932       Если (ScriptToCheck->AreScriptAndSourceSynchronized() == false)
1936         Записывает в LatestCompileStatusCache значение ENiagaraScriptCompileStatus::NCS_Dirty
1937         Записывает в bCompileStatusRefreshed значение true
1938         Вызывает ScriptsToCheckForStatus.Empty()
1939         Вызывает ScriptCompileStatuses.Empty()
1941       Иначе
1943         Объявляет — ENiagaraScriptCompileStatus LastScriptCompileStatus = ScriptToCheck->GetLastCompileStatus();
1944         Если (LastScriptCompileStatus == ENiagaraScriptCompileStatus::NCS_Unknown || LastScriptCompileStatus == ENiagaraScriptCompileStatus::NCS_Dirty || LastScriptCompileStatus == ENiagaraScriptCompileStatus::NCS_BeingCreated)
1950           Записывает в LatestCompileStatusCache значение ENiagaraScriptCompileStatus::NCS_Dirty
1951           Записывает в bCompileStatusRefreshed значение true
1952           Вызывает ScriptsToCheckForStatus.Empty()
1953           Вызывает ScriptCompileStatuses.Empty()
1955         Иначе
1958           Вызывает ScriptCompileStatuses.Add(LastScriptCompileStatus)
1962     Иначе
1965       Если (ScriptCompileStatuses.Num() > 0)
1968         Если (ScriptCompileStatuses.Contains(ENiagaraScriptCompileStatus::NCS_Error))
1971           Записывает в LatestCompileStatusCache значение ENiagaraScriptCompileStatus::NCS_Error
1972           Записывает в bCompileStatusRefreshed значение true
1974         Иначе
1974           Если (ScriptCompileStatuses.Contains(ENiagaraScriptCompileStatus::NCS_UpToDateWithWarnings) || ScriptCompileStatuses.Contains(ENiagaraScriptCompileStatus::NCS_ComputeUpToDateWithWarnings))
1978             Записывает в LatestCompileStatusCache значение ENiagaraScriptCompileStatus::NCS_UpToDateWithWarnings
1979             Записывает в bCompileStatusRefreshed значение true
1981           Иначе
1983             Записывает в LatestCompileStatusCache значение ENiagaraScriptCompileStatus::NCS_UpToDate
1984             Записывает в bCompileStatusRefreshed значение true
1986         Вызывает ScriptCompileStatuses.Empty()
1988       Иначе
1992         Вызывает ScriptsToCheckForStatus.Add(System->GetSystemSpawnScript())
1993         Вызывает ScriptsToCheckForStatus.Add(System->GetSystemUpdateScript())
1994         Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : System->GetEmitterHandles())
1997           Если (EmitterHandle.GetIsEnabled() && EmitterHandle.GetEmitterData())
1999             Вызывает EmitterHandle.GetEmitterData()->GetScripts(ScriptsToCheckForStatus, true)
2005     Если (bCompileStatusRefreshed)
2007       Вызывает SendLastCompileMessageJobs()
2008       Вызывает RefreshStackViewModels()
2009       Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390904"></a>

## FNiagaraSystemViewModel::SetupPreviewComponentAndInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2015 · function

```
void FNiagaraSystemViewModel::SetupPreviewComponentAndInstance()
```

AST · строки 2015–2037

```
2017 Если (bCanSimulate)
2019   Записывает в PreviewComponent значение NewObject<UNiagaraComponent>(GetTransientPackage(), NAME_None, RF_Transient)
2020   Записывает в PreviewComponent->CastShadow значение 1
2021   Записывает в PreviewComponent->bCastDynamicShadow значение 1
2022   Вызывает PreviewComponent->SetAllowScalability(false)
2023   Вызывает PreviewComponent->SetAsset(System)
2024   Вызывает PreviewComponent->SetForceSolo(true)
2025   Вызывает PreviewComponent->SetAgeUpdateMode(ENiagaraAgeUpdateMode::DesiredAge)
2026   Вызывает PreviewComponent->SetSeekDelta((float)GetEditorData().GetPlaybackFrameRate().AsInterval())
2027   Вызывает PreviewComponent->SetLockDesiredAgeDeltaTimeToSeekDelta(GetEditorData().GetLockPlaybackFrameRate())
2028   Вызывает PreviewComponent->SetCanRenderWhileSeeking(false)
2029   Вызывает PreviewComponent->Activate(true)
2031   Объявляет — FTransform OwnerTransform = GetEditorData().GetOwnerTransform();
2032   Вызывает PreviewComponent->SetRelativeTransform(OwnerTransform)
2034   Вызывает PreviewComponent->OnSystemInstanceChanged().AddRaw(this, &FNiagaraSystemViewModel::PreviewComponentSystemInstanceChanged)
2035   Вызывает PreviewComponentSystemInstanceChanged()
```

<a id="sym-390905"></a>

## FNiagaraSystemViewModel::RefreshAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2039 · function

```
void FNiagaraSystemViewModel::RefreshAll()
```

AST · строки 2039–2060

```
2041 Если (GetSystem().HasOutstandingCompilationRequests() == false)
2045   Вызывает CompileSystem(false)
2047 Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem)
2048 Вызывает RefreshEmitterHandleViewModels()
2049 Вызывает RefreshSequencerTracks()
2050 Вызывает ClearSystemStats()
2051 Вызывает ClearEmitterStats()
2052 Вызывает InvalidateCachedCompileStatus()
2053 Вызывает ScriptScratchPadViewModel->RefreshScriptViewModels()
2054 Вызывает CurveSelectionViewModel->Refresh()
2055 Вызывает SystemStackViewModel->InitializeWithViewModels(this->AsShared(), TSharedPtr<FNiagaraEmitterHandleViewModel>(), FNiagaraStackViewModelOptions(true, false))
2056 Вызывает SelectionViewModel->Refresh()
2058 Вызывает EditorDocumentsViewModel->CleanInvalidTabs()
2059 Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390906"></a>

## FNiagaraSystemViewModel::ResetStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2062 · function

```
void FNiagaraSystemViewModel::ResetStack()
```

AST · строки 2062–2068

```
2064 Вызывает SystemStackViewModel->Reset()
2065 Вызывает ResetEmitterHandleViewModelsAndTracks()
2066 Вызывает RefreshAll()
2067 Вызывает GetDefault<UEdGraphSchema_NiagaraSystemOverview>()->ForceVisualizationCacheClear()
```

<a id="sym-390907"></a>

## FNiagaraSystemViewModel::NotifyDataObjectChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2070 · function

```
void FNiagaraSystemViewModel::NotifyDataObjectChanged(TArray<UObject * > ChangedObjects,ENiagaraDataObjectChange ChangeType)
```

AST · строки 2070–2129

```
2072 Если (ChangedObjects.Num() == 1 && ChangedObjects[0]->IsA<UNiagaraSystem>())
2075   Завершает вызов без значения
2078 Объявляет — bool bRefreshCurveSelectionViewModel = false;
2079 Объявляет — bool bRefreshSystemDICompiledData = false;
2080 Если (ChangedObjects.Num() != 0)
2082   Перебор — for(UObject* ChangedObject : ChangedObjects)
2084     Объявляет — UNiagaraDataInterface* ChangedDataInterface = Cast<UNiagaraDataInterface>(ChangedObject);
2085     Если (ChangedDataInterface)
2087       Вызывает UpdateCompiledDataInterfaces(ChangedDataInterface)
2088       Записывает в bRefreshSystemDICompiledData значение true
2092     Если (ChangedObject->IsA<UNiagaraDataInterfaceCurveBase>() && ChangeType != ENiagaraDataObjectChange::Changed)
2094       Записывает в bRefreshCurveSelectionViewModel значение true
2097     Если (UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(ChangedObject))
2099       Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
2101         Если (EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter().Emitter == Emitter)
2103           Объявляет — UNiagaraStackViewModel* StackViewModel = EmitterHandleViewModel->GetEmitterStackViewModel();
2104           Если (ensure(StackViewModel))
2106             Вызывает StackViewModel->RequestRefreshDeferred()
2113 Иначе
2115   Записывает в bRefreshCurveSelectionViewModel значение true
2118 Если (bRefreshSystemDICompiledData)
2120   Вызывает System->OnCompiledDataInterfaceChanged()
2123 Если (bRefreshCurveSelectionViewModel)
2125   Вызывает CurveSelectionViewModel->Refresh()
2128 Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem)
```

<a id="sym-390908"></a>

## FNiagaraSystemViewModel::NotifyObjectAssetChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2131 · function

```
void FNiagaraSystemViewModel::NotifyObjectAssetChanged(UNiagaraNode & OwningNode,FName VariableReadName,UObject * NewValue)
```

AST · строки 2131–2200

```
2133 Объявляет — UNiagaraSystem& NiagaraSystem = GetSystem();
2134 Объявляет — const FNiagaraEmitterHandle* EmitterHandle;
2135 Объявляет — TArray<const UNiagaraScript*> CompiledScripts;
2136 Вызывает FNiagaraStackGraphUtilities::GetEmitterHandleAndCompiledScriptsForStackNode(NiagaraSystem, OwningNode, EmitterHandle, CompiledScripts)
2137 Если (ensureMsgf(CompiledScripts.Num() > 0, TEXT("Could not find compiled scripts for UObject input node.")))
2139   Объявляет — FGuid EmitterHandleId;
2140   Объявляет — FNameBuilder EmitterNamespace;
2141   Если ( EmitterHandle != nullptr )
2143     Вызывает EmitterHandle->GetName().ToString(EmitterNamespace)
2144     Вызывает EmitterNamespace.AppendChar('.')
2145     Записывает в EmitterHandleId значение EmitterHandle->GetId()
2148   Перебор — for (const UNiagaraScript* CompiledScript : CompiledScripts)
2150     Перебор — for (const FNiagaraScriptUObjectCompileInfo& CompileInfo : CompiledScript->GetCachedDefaultUObjects())
2152       Если (CompileInfo.Variable.GetName() != VariableReadName)
2154         Переходит к следующей итерации — continue;
2160       Если (EmitterHandle != nullptr)
2162         Объявляет — bool bIsThisEmitter = false;
2163         Перебор — for (FName WriteName : CompileInfo.RegisteredParameterMapWrites)
2165           Объявляет — FNameBuilder TempName;
2166           Вызывает WriteName.ToString(TempName)
2167           Если (TempName.ToView().StartsWith(EmitterNamespace.ToView()))
2169             Записывает в bIsThisEmitter значение true
2172         Если (!bIsThisEmitter)
2174           Переходит к следующей итерации — continue;
2178       Записывает в const_cast<FNiagaraScriptUObjectCompileInfo&>(CompileInfo).Object значение NewValue
2180       Объявляет — const FNiagaraScriptRuntimeData* ScriptRuntimeData = NiagaraSystem.GetScriptRuntimeData(EmitterHandle, *CompiledScript).Get();
2181       Если (ScriptRuntimeData == nullptr)
2183         Переходит к следующей итерации — continue;
2186       Перебор — for (const FNiagaraResolvedUObjectInfo& ResolvedInfo : ScriptRuntimeData->GetResolvedUObjects())
2188         Если (CompileInfo.RegisteredParameterMapWrites.Contains(ResolvedInfo.ResolvedVariable.GetName()))
2190           Записывает в const_cast<FNiagaraResolvedUObjectInfo&>(ResolvedInfo).Object значение NewValue
2197 Вызывает System->OnCompiledUObjectChanged()
2199 Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem)
```

<a id="sym-390909"></a>

## FNiagaraSystemViewModel::IsolateEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2202 · function

```
void FNiagaraSystemViewModel::IsolateEmitters(TArray<FGuid> EmitterHandlesIdsToIsolate)
```

AST · строки 2202–2220

```
2204 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2206   Вызывает EmitterHandle->GetEmitterHandle()->SetIsolated(false)
2209 Объявляет — bool bAnyEmitterIsolated = false;
2210 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2212   Если (EmitterHandlesIdsToIsolate.Contains(EmitterHandle->GetId()))
2214     Записывает в bAnyEmitterIsolated значение true
2215     Вызывает EmitterHandle->GetEmitterHandle()->SetIsolated(true)
2219 Вызывает SetSystenIsolationEnabled(bAnyEmitterIsolated)
```

<a id="sym-390910"></a>

## FNiagaraSystemViewModel::CacheIsolatedEmitterState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2222 · function

```
void FNiagaraSystemViewModel::CacheIsolatedEmitterState()
```

AST · строки 2222–2232

```
2224 Вызывает CachedEmitterIsolationState.Empty()
2225 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2227   Если (EmitterHandle->GetEmitterHandle()->IsIsolated())
2229     Вызывает CachedEmitterIsolationState.Add(EmitterHandle->GetEmitterHandle()->GetId())
```

<a id="sym-390911"></a>

## FNiagaraSystemViewModel::RestoreIsolatedEmitterState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2234 · function

```
void FNiagaraSystemViewModel::RestoreIsolatedEmitterState()
```

AST · строки 2234–2238

```
2236 Вызывает IsolateEmitters(CachedEmitterIsolationState)
2237 Вызывает CachedEmitterIsolationState.Empty()
```

<a id="sym-390912"></a>

## FNiagaraSystemViewModel::SetSystenIsolationEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2240 · function

```
void FNiagaraSystemViewModel::SetSystenIsolationEnabled(bool bIsolationEnabled)
```

AST · строки 2240–2253

```
2242 Объявляет — UNiagaraSystem* NiagaraSystem = &GetSystem();
2243 Вызывает NiagaraSystem->SetIsolateEnabled(bIsolationEnabled)
2245 Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
2247   Объявляет — UNiagaraComponent* Comp = *It;
2248   Если (::IsValid(Comp) && Comp->IsRegistered() && Comp->GetAsset() == NiagaraSystem)
2250     Вызывает Comp->MarkRenderStateDirty()
```

<a id="sym-390913"></a>

## FNiagaraSystemViewModel::EnableEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2255 · function

```
void FNiagaraSystemViewModel::EnableEmitters(TArray<FGuid> EmitterHandlesIdsToEnable)
```

AST · строки 2255–2283

```
2257 Объявляет — FScopedTransaction Transaction(LOCTEXT("EnableSelectedEmitters", "Enable selected emitters"));
2258 Вызывает GetSystem().Modify()
2260 Объявляет — bool bAnyEmittersEnabled = false;
2262 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2264   Если (EmitterHandlesIdsToEnable.Contains(EmitterHandle->GetId()))
2266     Объявляет — const bool bEnabled = EmitterHandle->GetEmitterHandle()->SetIsEnabled(true, GetSystem(), false);
2267     Если (bEnabled)
2269       Вызывает EmitterHandlePropertyChanged(EmitterHandle->GetId())
2271     Записывает в bAnyEmittersEnabled значение bAnyEmittersEnabled || bEnabled
2275 Если (bAnyEmittersEnabled)
2277   Вызывает GetSystem().RequestCompile(false)
2279 Иначе
2281   Вызывает Transaction.Cancel()
```

<a id="sym-390914"></a>

## FNiagaraSystemViewModel::DisableEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2285 · function

```
void FNiagaraSystemViewModel::DisableEmitters(TArray<FGuid> EmitterHandlesIdsToDisable)
```

AST · строки 2285–2313

```
2287 Объявляет — FScopedTransaction Transaction(LOCTEXT("DisableSelectedEmitters", "Disabled selected emitters"));
2288 Вызывает GetSystem().Modify()
2290 Объявляет — bool bAnyEmittersDisabled = false;
2292 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2294   Если (EmitterHandlesIdsToDisable.Contains(EmitterHandle->GetId()))
2296     Объявляет — const bool bDisabled = EmitterHandle->GetEmitterHandle()->SetIsEnabled(false, GetSystem(), false);
2297     Если (bDisabled)
2299       Вызывает EmitterHandlePropertyChanged(EmitterHandle->GetId())
2301     Записывает в bAnyEmittersDisabled значение bAnyEmittersDisabled || bDisabled
2305 Если (bAnyEmittersDisabled)
2307   Вызывает GetSystem().RequestCompile(false)
2309 Иначе
2311   Вызывает Transaction.Cancel()
```

<a id="sym-390915"></a>

## FNiagaraSystemViewModel::ToggleEmitterIsolation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2315 · function

```
void FNiagaraSystemViewModel::ToggleEmitterIsolation(TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandle)
```

AST · строки 2315–2330

```
2317 Вызывает InEmitterHandle->GetEmitterHandle()->SetIsolated(!InEmitterHandle->GetEmitterHandle()->IsIsolated())
2319 Объявляет — bool bAnyEmitterIsolated = false;
2320 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2322   Если (EmitterHandle->GetEmitterHandle()->IsIsolated())
2324     Записывает в bAnyEmitterIsolated значение true
2325     Выходит из ближайшего цикла или switch — break;
2329 Вызывает SetSystenIsolationEnabled(bAnyEmitterIsolated)
```

<a id="sym-390916"></a>

## FNiagaraSystemViewModel::ResetEmitterHandleViewModelsAndTracks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2332 · function

```
void FNiagaraSystemViewModel::ResetEmitterHandleViewModelsAndTracks()
```

AST · строки 2332–2351

```
2334 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
2336   Вызывает EmitterHandleViewModel->Reset()
2339 Если (NiagaraSequence)
2341   Объявляет — TGuardValue<bool> UpdateGuard(bResetingSequencerTracks, true);
2342   Объявляет — TArray<UMovieSceneTrack*> Tracks = NiagaraSequence->GetMovieScene()->GetTracks();
2343   Перебор — for (UMovieSceneTrack* Track : Tracks)
2345     Если (Track != nullptr)
2347       Вызывает NiagaraSequence->GetMovieScene()->RemoveTrack(*Track)
```

<a id="sym-390917"></a>

## FNiagaraSystemViewModel::RefreshEmitterHandleViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2353 · function

```
void FNiagaraSystemViewModel::RefreshEmitterHandleViewModels()
```

AST · строки 2353–2423

```
2355 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> OldViewModels = EmitterHandleViewModels;
2356 Вызывает EmitterHandleViewModels.Empty()
2357 Вызывает GuidToCachedStackModuleData.Empty()
2360 Объявляет — TArray<FGuid> ValidEmitterHandleIds;
2361 Объявляет — int32 i;
2362 Цикл — for (i = 0; i < GetSystem().GetNumEmitters(); ++i)
2364   Объявляет — FNiagaraEmitterHandle* EmitterHandle = &GetSystem().GetEmitterHandle(i);
2365   Объявляет — FNiagaraEmitterInstancePtr Simulation = SystemInstance ? SystemInstance->GetSimulationForHandle(*EmitterHandle) : nullptr;
2366   Вызывает ValidEmitterHandleIds.Add(EmitterHandle->GetId())
2368   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> ViewModel;
2369   Объявляет — bool bAdd = OldViewModels.Num() <= i;
2370   Если (bAdd)
2372     Записывает в ViewModel значение MakeShared<FNiagaraEmitterHandleViewModel>(bIsForDataProcessingOnly)
2373     Вызывает ViewModel->OnNameChanged().AddRaw(this, &FNiagaraSystemViewModel::EmitterHandleNameChanged)
2374     Вызывает ViewModel->GetEmitterViewModel()->OnPropertyChanged().AddRaw(this, &FNiagaraSystemViewModel::EmitterPropertyChanged)
2375     Вызывает ViewModel->GetEmitterViewModel()->OnScriptCompiled().AddRaw(this, &FNiagaraSystemViewModel::ScriptCompiled)
2376     Вызывает ViewModel->GetEmitterViewModel()->OnScriptParameterStoreChanged().AddRaw(this, &FNiagaraSystemViewModel::EmitterParameterStoreChanged)
2377     Вызывает ViewModel->GetEmitterStackViewModel()->OnStructureChanged().AddRaw(this, &FNiagaraSystemViewModel::StackViewModelStructureChanged)
2379   Иначе
2381     Записывает в ViewModel значение OldViewModels[i]
2384     Вызывает ViewModel->OnPropertyChanged().RemoveAll(this)
2385     Вызывает ViewModel->GetEmitterViewModel()->OnScriptGraphChanged().RemoveAll(this)
2389   Вызывает ViewModel->OnPropertyChanged().AddRaw(this, &FNiagaraSystemViewModel::EmitterHandlePropertyChanged, EmitterHandle->GetId())
2390   Вызывает ViewModel->GetEmitterViewModel()->OnScriptGraphChanged().AddRaw(this, &FNiagaraSystemViewModel::EmitterScriptGraphChanged, EmitterHandle->GetId())
2392   Вызывает EmitterHandleViewModels.Add(ViewModel.ToSharedRef())
2393   Вызывает ViewModel->Initialize(this->AsShared(), i, Simulation)
2396 Вызывает check(EmitterHandleViewModels.Num() == GetSystem().GetNumEmitters())
2399 Цикл — for (; i < OldViewModels.Num(); i++)
2401   Объявляет — TSharedRef<FNiagaraEmitterHandleViewModel> ViewModel = OldViewModels[i];
2402   Вызывает ViewModel->OnPropertyChanged().RemoveAll(this)
2403   Вызывает ViewModel->OnNameChanged().RemoveAll(this)
2404   Вызывает ViewModel->GetEmitterViewModel()->OnPropertyChanged().RemoveAll(this)
2405   Вызывает ViewModel->GetEmitterViewModel()->OnScriptCompiled().RemoveAll(this)
2406   Вызывает ViewModel->GetEmitterViewModel()->OnScriptGraphChanged().RemoveAll(this)
2407   Вызывает ViewModel->GetEmitterViewModel()->OnScriptParameterStoreChanged().RemoveAll(this)
2408   Вызывает ViewModel->GetEmitterStackViewModel()->OnStructureChanged().RemoveAll(this)
2409   Вызывает ViewModel->Reset()
2412 Объявляет — bool bAnyEmitterIsolated = false;
2413 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2415   Если (EmitterHandle->GetIsIsolated())
2417     Записывает в bAnyEmitterIsolated значение true
2420 Вызывает SetSystenIsolationEnabled(bAnyEmitterIsolated)
2422 Вызывает OnEmitterHandleViewModelsChangedDelegate.Broadcast()
```

<a id="sym-390918"></a>

## PopulateChildMovieSceneFoldersFromNiagaraFolders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2425 · function

```
void PopulateChildMovieSceneFoldersFromNiagaraFolders(const UNiagaraSystemEditorFolder * NiagaraFolder,UMovieSceneFolder * MovieSceneFolder,const TMap<FGuid,UMovieSceneNiagaraEmitterTrack * > & EmitterHandleIdToTrackMap)
```

AST · строки 2425–2456

```
2427 Перебор — for (const UNiagaraSystemEditorFolder* ChildNiagaraFolder : NiagaraFolder->GetChildFolders())
2429   Объявляет — UMovieSceneFolder* MatchingMovieSceneFolder = nullptr;
2430   Перебор — for (UMovieSceneFolder* ChildMovieSceneFolder : MovieSceneFolder->GetChildFolders())
2432     Если (ChildMovieSceneFolder->GetFolderName() == ChildNiagaraFolder->GetFolderName())
2434       Записывает в MatchingMovieSceneFolder значение ChildMovieSceneFolder
2438   Если (MatchingMovieSceneFolder == nullptr)
2440     Записывает в MatchingMovieSceneFolder значение NewObject<UMovieSceneFolder>(MovieSceneFolder, ChildNiagaraFolder->GetFolderName(), RF_Transactional)
2441     Вызывает MatchingMovieSceneFolder->SetFolderName(ChildNiagaraFolder->GetFolderName())
2442     Вызывает MovieSceneFolder->AddChildFolder(MatchingMovieSceneFolder)
2445   Вызывает PopulateChildMovieSceneFoldersFromNiagaraFolders(ChildNiagaraFolder, MatchingMovieSceneFolder, EmitterHandleIdToTrackMap)
2448 Перебор — for (const FGuid& ChildEmitterHandleId : NiagaraFolder->GetChildEmitterHandleIds())
2450   Объявляет — UMovieSceneNiagaraEmitterTrack* const* TrackPtr = EmitterHandleIdToTrackMap.Find(ChildEmitterHandleId);
2451   Если (TrackPtr != nullptr && MovieSceneFolder->GetChildTracks().Contains(*TrackPtr) == false)
2453     Вызывает MovieSceneFolder->AddChildTrack(*TrackPtr)
```

<a id="sym-390919"></a>

## FNiagaraSystemViewModel::RefreshSequencerTracks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2458 · function

```
void FNiagaraSystemViewModel::RefreshSequencerTracks()
```

AST · строки 2458–2499

```
2460 Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSequencerFromEmitterDataChange, true);
2462 Если (Sequencer.IsValid())
2464   Объявляет — TArray<UMovieSceneTrack*> Tracks = NiagaraSequence->GetMovieScene()->GetTracks();
2465   Перебор — for (UMovieSceneTrack* Track : Tracks)
2467     Если (Track != nullptr)
2469       Вызывает NiagaraSequence->GetMovieScene()->RemoveTrack(*Track)
2473   Объявляет — TMap<FGuid, UMovieSceneNiagaraEmitterTrack*> EmitterHandleIdToTrackMap;
2474   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
2476     Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = Cast<UMovieSceneNiagaraEmitterTrack>(NiagaraSequence->GetMovieScene()->AddTrack(UMovieSceneNiagaraEmitterTrack::StaticClass()));
2477     Вызывает EmitterTrack->SetFlags(RF_Transient)
2478     Вызывает EmitterTrack->Initialize(*this, EmitterHandleViewModel, NiagaraSequence->GetMovieScene()->GetTickResolution())
2479     Вызывает EmitterHandleIdToTrackMap.Add(EmitterHandleViewModel->GetId(), EmitterTrack)
2482   Объявляет — UMovieScene* MovieScene = NiagaraSequence->GetMovieScene();
2483   Вызывает MovieScene->EmptyRootFolders()
2485   Объявляет — const UNiagaraSystemEditorData& SystemEditorData = GetEditorData();
2486   Объявляет — UNiagaraSystemEditorFolder& RootFolder = SystemEditorData.GetRootFolder();
2487   Перебор — for (const UNiagaraSystemEditorFolder* RootChildFolder : RootFolder.GetChildFolders())
2489     Объявляет — UMovieSceneFolder* MovieSceneRootFolder = NewObject<UMovieSceneFolder>(MovieScene, RootChildFolder->GetFolderName(), RF_Transactional | RF_Transient);
2490     Вызывает MovieSceneRootFolder->SetFolderName(RootChildFolder->GetFolderName())
2491     Вызывает MovieScene->AddRootFolder(MovieSceneRootFolder)
2492     Вызывает PopulateChildMovieSceneFoldersFromNiagaraFolders(RootChildFolder, MovieSceneRootFolder, EmitterHandleIdToTrackMap)
2494   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
2498 Вызывает EmitterIdsRequiringSequencerTrackUpdate.Empty()
```

<a id="sym-390920"></a>

## FNiagaraSystemViewModel::UpdateSequencerTracksForEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2501 · function

```
void FNiagaraSystemViewModel::UpdateSequencerTracksForEmitters(const TArray<FGuid> & EmitterIdsRequiringUpdate)
```

AST · строки 2501–2519

```
2503 Если (Sequencer.IsValid())
2505   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSequencerFromEmitterDataChange, true);
2506   Перебор — for (UMovieSceneTrack* Track : NiagaraSequence->GetMovieScene()->GetTracks())
2508     Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = CastChecked<UMovieSceneNiagaraEmitterTrack>(Track);
2509     Если (EmitterIdsRequiringUpdate.Contains(EmitterTrack->GetEmitterHandleViewModel()->GetId()))
2511       Вызывает EmitterTrack->UpdateTrackFromEmitterGraphChange(NiagaraSequence->GetMovieScene()->GetTickResolution())
2517   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::Unknown)
```

<a id="sym-390921"></a>

## FNiagaraSystemViewModel::GetTrackForHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2521 · function

```
UMovieSceneNiagaraEmitterTrack * FNiagaraSystemViewModel::GetTrackForHandleViewModel(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 2521–2535

```
2523 Если (NiagaraSequence)
2525   Перебор — for (UMovieSceneTrack* Track : NiagaraSequence->GetMovieScene()->GetTracks())
2527     Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = CastChecked<UMovieSceneNiagaraEmitterTrack>(Track);
2528     Если (EmitterTrack->GetEmitterHandleViewModel() == EmitterHandleViewModel)
2530       Возвращает EmitterTrack
2534 Возвращает nullptr
```

<a id="sym-390922"></a>

## FNiagaraSystemViewModel::SetupSequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2537 · function

```
void FNiagaraSystemViewModel::SetupSequencer()
```

AST · строки 2537–2594

```
2539 Если (EditMode == ENiagaraSystemViewModelEditMode::EmitterDuringMerge || !FSlateApplicationBase::IsInitialized())
2542   Завершает вызов без значения
2545 Записывает в NiagaraSequence значение NewObject<UNiagaraSequence>(GetTransientPackage())
2546 Объявляет — UMovieScene* MovieScene = NewObject<UMovieScene>(NiagaraSequence, FName("Niagara System MovieScene"), RF_Transactional | RF_Transient);
2548 Вызывает MovieScene->SetDisplayRate(GetEditorData().GetPlaybackFrameRate())
2549 Вызывает MovieScene->SetEvaluationType(GetEditorData().GetLockPlaybackFrameRate() ? EMovieSceneEvaluationType::FrameLocked : EMovieSceneEvaluationType::WithSubFrames)
2551 Вызывает MovieSceneEventHandler.Unlink()
2552 Вызывает MovieScene->UMovieSceneSignedObject::EventHandlers.Link(MovieSceneEventHandler, this)
2554 Вызывает NiagaraSequence->Initialize(this, MovieScene)
2556 Объявляет — FFrameTime StartTime = GetEditorData().GetPlaybackRange().GetLowerBoundValue() * MovieScene->GetTickResolution();
2557 Объявляет — int32 Duration = (GetEditorData().GetPlaybackRange().Size<float>() * MovieScene->GetTickResolution()).FrameNumber.Value;
2559 Вызывает MovieScene->SetPlaybackRange(StartTime.RoundToFrame(), Duration)
2561 Объявляет — FMovieSceneEditorData& EditorData = NiagaraSequence->GetMovieScene()->GetEditorData();
2562 Объявляет — float ViewTimeOffset = .1f;
2563 Записывает в EditorData.WorkStart значение GetEditorData().GetPlaybackRange().GetLowerBoundValue() - ViewTimeOffset
2564 Записывает в EditorData.WorkEnd значение GetEditorData().GetPlaybackRange().GetUpperBoundValue() + ViewTimeOffset
2565 Записывает в EditorData.ViewStart значение EditorData.WorkStart
2566 Записывает в EditorData.ViewEnd значение EditorData.WorkEnd
2568 Объявляет — FSequencerViewParams ViewParams(TEXT("NiagaraSequencerSettings"));
2570 Записывает в ViewParams.UniqueName значение "NiagaraSequenceEditor"
2571 Записывает в ViewParams.OnGetAddMenuContent значение OnGetSequencerAddMenuContent
2572 Записывает в ViewParams.OnGetPlaybackSpeeds значение ISequencer::FOnGetPlaybackSpeeds::CreateRaw(this, &FNiagaraSystemViewModel::OnGetPlaybackSpeeds)
2575 Объявляет — FSequencerInitParams SequencerInitParams;
2577 Записывает в SequencerInitParams.ViewParams значение ViewParams
2578 Записывает в SequencerInitParams.RootSequence значение NiagaraSequence
2579 Записывает в SequencerInitParams.bEditWithinLevelEditor значение false
2580 Записывает в SequencerInitParams.ToolkitHost значение nullptr
2583 Вызывает UNiagaraEditorSettings::OnSettingsChanged().AddRaw(this, &FNiagaraSystemViewModel::SnapToNextSpeed)
2585 Объявляет — ISequencerModule &SequencerModule = FModuleManager::LoadModuleChecked< ISequencerModule >("Sequencer");
2586 Записывает в Sequencer значение SequencerModule.CreateSequencer(SequencerInitParams)
2587 Вызывает Sequencer->OnMovieSceneDataChanged().AddRaw(this, &FNiagaraSystemViewModel::SequencerDataChanged)
2588 Вызывает Sequencer->OnGlobalTimeChanged().AddRaw(this, &FNiagaraSystemViewModel::SequencerTimeChanged)
2589 Вызывает Sequencer->GetSelectionChangedTracks().AddRaw(this, &FNiagaraSystemViewModel::SequencerTrackSelectionChanged)
2590 Вызывает Sequencer->GetSelectionChangedSections().AddRaw(this, &FNiagaraSystemViewModel::SequencerSectionSelectionChanged)
2591 Вызывает Sequencer->SetPlaybackStatus(GetSystem().GetNumEmitters() > 0 && EditorSettings->GetAutoPlay() ? EMovieScenePlayerStatus::Playing : EMovieScenePlayerStatus::Stopped)
```

<a id="sym-390923"></a>

## FNiagaraSystemViewModel::SnapToNextSpeed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2596 · function

```
void FNiagaraSystemViewModel::SnapToNextSpeed(const FString & PropertyName,const UNiagaraEditorSettings * Settings)
```

AST · строки 2596–2603

```
2599 Если (Sequencer.IsValid())
2601   Вызывает Sequencer->SnapToClosestPlaybackSpeed()
```

<a id="sym-390924"></a>

## FNiagaraSystemViewModel::IsolateSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2605 · function

```
void FNiagaraSystemViewModel::IsolateSelectedEmitters()
```

AST · строки 2605–2609

```
2607 Объявляет — const TArray<FGuid> EmitterHandles = GetSelectionViewModel()->GetSelectedEmitterHandleIds();
2608 Вызывает IsolateEmitters(EmitterHandles)
```

<a id="sym-390925"></a>

## FNiagaraSystemViewModel::ToggleIsolateEmitterAndSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2611 · function

```
void FNiagaraSystemViewModel::ToggleIsolateEmitterAndSelectedEmitters(FGuid OriginEmitter)
```

AST · строки 2611–2665

```
2613 Объявляет — TArray<FGuid> SelectedEmitterHandles = GetSelectionViewModel()->GetSelectedEmitterHandleIds();
2615 Если (SelectedEmitterHandles.Contains(OriginEmitter) == false)
2617   Вызывает SelectedEmitterHandles.Empty()
2618   Вызывает SelectedEmitterHandles.Add(OriginEmitter)
2621 Объявляет — bool bAnyIsolationMismatch = false;
2623 Объявляет — bool bContainsIsolatedEmitter = false;
2624 Объявляет — bool bContainsNonIsolatedEmitter = false;
2625 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandle : EmitterHandleViewModels)
2627   Если (SelectedEmitterHandles.Contains(EmitterHandle->GetId()))
2629     Если (EmitterHandle->GetEmitterHandle()->IsIsolated())
2631       Обновляет bContainsIsolatedEmitter операцией |= с true
2633     Иначе
2635       Обновляет bContainsNonIsolatedEmitter операцией |= с true
2638     Если (bContainsNonIsolatedEmitter && bContainsIsolatedEmitter)
2640       Записывает в bAnyIsolationMismatch значение true
2641       Выходит из ближайшего цикла или switch — break;
2647 Если (bAnyIsolationMismatch)
2649   Вызывает IsolateEmitters(SelectedEmitterHandles)
2652 Иначе
2655   Если (bContainsIsolatedEmitter)
2657     Вызывает IsolateEmitters({})
2660   Иначе
2660     Если (bContainsNonIsolatedEmitter)
2662       Вызывает IsolateEmitters(SelectedEmitterHandles)
```

<a id="sym-390926"></a>

## FNiagaraSystemViewModel::EnableSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2667 · function

```
void FNiagaraSystemViewModel::EnableSelectedEmitters()
```

AST · строки 2667–2671

```
2669 Объявляет — const TArray<FGuid> EmitterHandles = GetSelectionViewModel()->GetSelectedEmitterHandleIds();
2670 Вызывает EnableEmitters(EmitterHandles)
```

<a id="sym-390927"></a>

## FNiagaraSystemViewModel::DisableSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2673 · function

```
void FNiagaraSystemViewModel::DisableSelectedEmitters()
```

AST · строки 2673–2677

```
2675 Объявляет — const TArray<FGuid> EmitterHandles = GetSelectionViewModel()->GetSelectedEmitterHandleIds();
2676 Вызывает DisableEmitters(EmitterHandles)
```

<a id="sym-390928"></a>

## FNiagaraSystemViewModel::ResetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2679 · function

```
void FNiagaraSystemViewModel::ResetSystem()
```

Передаёт управление ResetSystem с аргументами ETimeResetMode::AllowResetTime, EMultiResetMode::ResetThisInstance, EReinitMode::ResetSystem. Сам вызов записан как отдельная инструкция.

AST · строки 2679–2682

```
2681 Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::ResetThisInstance, EReinitMode::ResetSystem)
```

<a id="sym-390929"></a>

## FNiagaraSystemViewModel::ResetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2684 · function

```
void FNiagaraSystemViewModel::ResetSystem(ETimeResetMode TimeResetMode,EMultiResetMode MultiResetMode,EReinitMode ReinitMode)
```

AST · строки 2684–2744

```
2686 Объявляет — bool bResetAge = false;
2687 Если (Sequencer.IsValid())
2690   Записывает в bResetAge значение TimeResetMode == ETimeResetMode::AllowResetTime && (Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing || (Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped && EditorSettings->GetResimulateOnChangeWhilePaused() == false))
2691   Если (bResetAge)
2693     Объявляет — TGuardValue<bool> Guard(bSettingSequencerTimeDirectly, true);
2694     Если (Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
2696       Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Paused)
2697       Вызывает Sequencer->SetGlobalTime(0)
2698       Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
2700     Иначе
2702       Вызывает Sequencer->SetGlobalTime(0)
2703       Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
2708 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
2710 Вызывает UpdateContext.GetPostWork().BindLambda( [ReinitMode, bResetAge](UNiagaraComponent* Component) { if (ReinitMode == EReinitMode::ResetSystem && bResetAge && Component->GetAgeUpdateMode() == ENiagaraAgeUpdateMode::DesiredAge) { Component->SetDesiredAge(0); } } )
2720 Если (MultiResetMode == EMultiResetMode::ResetThisInstance)
2724   Если (PreviewComponent != nullptr)
2726     Вызывает UpdateContext.AddSoloComponent(PreviewComponent, ReinitMode == EReinitMode::ReinitializeSystem)
2729 Иначе
2731   Объявляет — UNiagaraSystem* NiagaraSystem = &GetSystem();
2732   Вызывает UpdateContext.Add(NiagaraSystem, ReinitMode == EReinitMode::ReinitializeSystem)
2735 Вызывает UpdateContext.CommitUpdate()
2737 Если (EditMode == ENiagaraSystemViewModelEditMode::EmitterAsset && MultiResetMode == EMultiResetMode::AllowResetAllInstances && EditorSettings->GetResetDependentSystemsWhenEditingEmitters())
2739   Вызывает FNiagaraEditorUtilities::ResetSystemsThatReferenceSystemViewModel(*this)
2742 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
2743 Записывает в bResetRequestPending значение false
```

<a id="sym-390930"></a>

## FNiagaraSystemViewModel::ResetSystem::__anon16a9887b0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2712 · function

```
FNiagaraSystemViewModel::ResetSystem::__anon16a9887b0a02(UNiagaraComponent* Component)
```

Лямбда AST · строки 2712–2717

```
2711 Захват лямбды — [ReinitMode, bResetAge]
2713 Если (ReinitMode == EReinitMode::ResetSystem && bResetAge && Component->GetAgeUpdateMode() == ENiagaraAgeUpdateMode::DesiredAge)
2715   Вызывает Component->SetDesiredAge(0)
```

<a id="sym-390931"></a>

## FNiagaraSystemViewModel::RequestResetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2746 · function

```
void FNiagaraSystemViewModel::RequestResetSystem()
```

Выполняет присваивание bResetRequestPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2746–2749

```
2748 Записывает в bResetRequestPending значение true
```

<a id="sym-390932"></a>

## GetCompiledScriptsAndEmitterNameFromInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2751 · function

```
void GetCompiledScriptsAndEmitterNameFromInputNode(UNiagaraNode & StackNode,UNiagaraSystem & OwningSystem,TArray<UNiagaraScript * > & OutCompiledScripts,FString & OutEmitterName)
```

AST · строки 2751–2798

```
2753 Записывает в OutEmitterName значение FString()
2754 Объявляет — UNiagaraNodeOutput* OutputNode = FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(StackNode);
2755 Если (OutputNode != nullptr)
2757   Если (OutputNode->GetUsage() == ENiagaraScriptUsage::SystemSpawnScript)
2759     Вызывает OutCompiledScripts.Add(OwningSystem.GetSystemSpawnScript())
2761   Иначе
2761     Если (OutputNode->GetUsage() == ENiagaraScriptUsage::SystemUpdateScript)
2763       Вызывает OutCompiledScripts.Add(OwningSystem.GetSystemUpdateScript())
2765     Иначе
2767       Объявляет — const FNiagaraEmitterHandle* OwningEmitterHandle = OwningSystem.GetEmitterHandles().FindByPredicate([&StackNode](const FNiagaraEmitterHandle& EmitterHandle) { return CastChecked<UNiagaraScriptSource>(EmitterHandle.GetEmitterData()->GraphSource)->NodeGraph == StackNode.GetNiagaraGraph(); });
2772       Если (OwningEmitterHandle != nullptr)
2774         Записывает в OutEmitterName значение OwningEmitterHandle->GetInstance().Emitter->GetUniqueEmitterName()
2775         Выбор ветви — switch (OutputNode->GetUsage())
2777           Ветка ENiagaraScriptUsage::EmitterSpawnScript
2778             Вызывает OutCompiledScripts.Add(OwningSystem.GetSystemSpawnScript())
2779             Выходит из ближайшего цикла или switch — break;
2780           Ветка ENiagaraScriptUsage::EmitterUpdateScript
2781             Вызывает OutCompiledScripts.Add(OwningSystem.GetSystemUpdateScript())
2782             Выходит из ближайшего цикла или switch — break;
2783           Ветка ENiagaraScriptUsage::ParticleSpawnScript
2784           Ветка ENiagaraScriptUsage::ParticleUpdateScript
2785           Ветка ENiagaraScriptUsage::ParticleEventScript
2786           Ветка ENiagaraScriptUsage::ParticleSimulationStageScript
2788             Вызывает OutCompiledScripts.Add(OwningEmitterHandle->GetEmitterData()->GetScript(OutputNode->GetUsage(), OutputNode->GetUsageId()))
2789             Если (OwningEmitterHandle->GetEmitterData()->SimTarget == ENiagaraSimTarget::GPUComputeSim)
2791               Вызывает OutCompiledScripts.Add(OwningEmitterHandle->GetEmitterData()->GetScript(ENiagaraScriptUsage::ParticleGPUComputeScript, FGuid()))
2793             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-390933"></a>

## GetCompiledScriptsAndEmitterNameFromInputNode::__anon16a9887b0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2768 · function

```
GetCompiledScriptsAndEmitterNameFromInputNode::__anon16a9887b0b02(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 2768–2770

```
2767 Захват лямбды — [&StackNode]
2769 Возвращает CastChecked<UNiagaraScriptSource>(EmitterHandle.GetEmitterData()->GraphSource)->NodeGraph == StackNode.GetNiagaraGraph()
```

<a id="sym-390934"></a>

## FNiagaraSystemViewModel::UpdateCompiledDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2800 · function

```
void FNiagaraSystemViewModel::UpdateCompiledDataInterfaces(UNiagaraDataInterface * ChangedDataInterface)
```

AST · строки 2800–2817

```
2802 Объявляет — UNiagaraDataInterface* ResolvedCompileDataInterface = FNiagaraEditorUtilities::GetResolvedRuntimeInstanceForEditorDataInterfaceInstance(GetSystem(), *ChangedDataInterface);
2803 Если (ResolvedCompileDataInterface != nullptr)
2805   Вызывает ResolvedCompileDataInterface->Modify(false)
2806   Вызывает ChangedDataInterface->CopyTo(ResolvedCompileDataInterface)
2808 Иначе
2811   Объявляет — const FNiagaraVariableBase* FoundExposedDataInterface = GetSystem().GetExposedParameters().FindVariableFromDataInterface(ChangedDataInterface);
2812   Если (FoundExposedDataInterface != nullptr)
2814     Вызывает GetSystem().GetExposedParameters().OnInterfaceChange()
```

<a id="sym-390935"></a>

## FNiagaraSystemViewModel::EmitterHandlePropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2819 · function

```
void FNiagaraSystemViewModel::EmitterHandlePropertyChanged(FGuid OwningEmitterHandleId)
```

AST · строки 2819–2846

```
2823 Если (bUpdatingEmittersFromSequencerDataChange == false && NiagaraSequence)
2825   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSequencerFromEmitterDataChange, true);
2826   Перебор — for (UMovieSceneTrack* Track : NiagaraSequence->GetMovieScene()->GetTracks())
2828     Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = CastChecked<UMovieSceneNiagaraEmitterTrack>(Track);
2829     Если (EmitterTrack->GetEmitterHandleViewModel()->GetId() == OwningEmitterHandleId)
2831       Вызывает EmitterTrack->UpdateTrackFromEmitterGraphChange(NiagaraSequence->GetMovieScene()->GetTickResolution())
2834   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
2838 Вызывает GetEditorData().SynchronizeOverviewGraphWithSystem(GetSystem())
2839 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = GetEmitterHandleViewModelById(OwningEmitterHandleId);
2840 Если (EmitterHandleViewModel.IsValid())
2842   Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry()->RefreshChildren()
2845 Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::ResetThisInstance, EReinitMode::ReinitializeSystem)
```

<a id="sym-390936"></a>

## FNiagaraSystemViewModel::EmitterHandleNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2848 · function

```
void FNiagaraSystemViewModel::EmitterHandleNameChanged()
```

AST · строки 2848–2853

```
2850 Вызывает GetDefault<UEdGraphSchema_NiagaraSystemOverview>()->ForceVisualizationCacheClear()
2851 Вызывает CompileSystem(false)
2852 Вызывает CurveSelectionViewModel->Refresh()
```

<a id="sym-390937"></a>

## FNiagaraSystemViewModel::EmitterPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2855 · function

```
void FNiagaraSystemViewModel::EmitterPropertyChanged()
```

Передаёт управление ResetSystem с аргументами ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem. Сам вызов записан как отдельная инструкция.

AST · строки 2855–2858

```
2857 Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::AllowResetAllInstances, EReinitMode::ReinitializeSystem)
```

<a id="sym-390938"></a>

## FNiagaraSystemViewModel::ScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2860 · function

```
void FNiagaraSystemViewModel::ScriptCompiled(UNiagaraScript *,const FGuid &)
```

Выполняет присваивание bCompilePendingCompletion из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2860–2864

```
2862 Записывает в bCompilePendingCompletion значение true
```

<a id="sym-390939"></a>

## FNiagaraSystemViewModel::SystemParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2866 · function

```
void FNiagaraSystemViewModel::SystemParameterStoreChanged(const FNiagaraParameterStore * ChangedParameterStore,const UNiagaraScript * OwningScript)
```

Передаёт управление UpdateSimulationFromParameterChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2866–2869

```
2868 Вызывает UpdateSimulationFromParameterChange()
```

<a id="sym-390940"></a>

## FNiagaraSystemViewModel::EmitterScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2871 · function

```
void FNiagaraSystemViewModel::EmitterScriptGraphChanged(const FEdGraphEditAction & InAction,const UNiagaraScript & OwningScript,FGuid OwningEmitterHandleId)
```

AST · строки 2871–2885

```
2873 Если (bUpdatingEmittersFromSequencerDataChange == false)
2875   Вызывает EmitterIdsRequiringSequencerTrackUpdate.AddUnique(OwningEmitterHandleId)
2878 Вызывает GuidToCachedStackModuleData.Remove(OwningEmitterHandleId)
2879 Вызывает InvalidateCachedCompileStatus()
2882 Вызывает CurveSelectionViewModel->RefreshDeferred()
2884 Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390941"></a>

## FNiagaraSystemViewModel::SystemScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2887 · function

```
void FNiagaraSystemViewModel::SystemScriptGraphChanged(const FEdGraphEditAction & InAction)
```

AST · строки 2887–2894

```
2889 Вызывает GuidToCachedStackModuleData.Empty()
2890 Вызывает InvalidateCachedCompileStatus()
2892 Вызывает CurveSelectionViewModel->RefreshDeferred()
2893 Записывает в bPendingAssetMessagesChanged значение true
```

<a id="sym-390942"></a>

## FNiagaraSystemViewModel::EmitterParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2896 · function

```
void FNiagaraSystemViewModel::EmitterParameterStoreChanged(const FNiagaraParameterStore & ChangedParameterStore,const UNiagaraScript & OwningScript)
```

AST · строки 2896–2917

```
2898 Если (bUpdatingEmittersFromSequencerDataChange == false)
2900   Если (EmitterIdsRequiringSequencerTrackUpdate.Num() > 0)
2902     Вызывает UpdateSequencerTracksForEmitters(EmitterIdsRequiringSequencerTrackUpdate)
2904   Иначе
2904     Если (Sequencer.IsValid())
2906       Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSequencerFromEmitterDataChange, true);
2907       Перебор — for (UMovieSceneTrack* Track : NiagaraSequence->GetMovieScene()->GetTracks())
2909         Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = CastChecked<UMovieSceneNiagaraEmitterTrack>(Track);
2910         Вызывает EmitterTrack->UpdateTrackFromEmitterParameterChange(NiagaraSequence->GetMovieScene()->GetTickResolution())
2913       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
2916 Вызывает UpdateSimulationFromParameterChange()
```

<a id="sym-390943"></a>

## FNiagaraSystemViewModel::UpdateSimulationFromParameterChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2919 · function

```
void FNiagaraSystemViewModel::UpdateSimulationFromParameterChange()
```

AST · строки 2919–2934

```
2921 Если (EditorSettings->GetResetSimulationOnChange())
2925   Вызывает RequestResetSystem()
2927 Иначе
2929   Если (Sequencer && Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped)
```

<a id="sym-390944"></a>

## PopulateNiagaraFoldersFromMovieSceneFolders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2936 · function

```
void PopulateNiagaraFoldersFromMovieSceneFolders(TArrayView<UMovieSceneFolder * const> MovieSceneFolders,const TArray<UMovieSceneTrack * > & MovieSceneTracks,UNiagaraSystemEditorFolder * ParentFolder)
```

AST · строки 2936–2995

```
2938 Объявляет — TArray<FName> ValidFolderNames;
2939 Перебор — for (UMovieSceneFolder* MovieSceneFolder : MovieSceneFolders)
2941   Вызывает ValidFolderNames.Add(MovieSceneFolder->GetFolderName())
2942   Объявляет — UNiagaraSystemEditorFolder* MatchingNiagaraFolder = nullptr;
2943   Перебор — for (UNiagaraSystemEditorFolder* ChildNiagaraFolder : ParentFolder->GetChildFolders())
2945     Вызывает CA_ASSUME(ChildNiagaraFolder != nullptr)
2946     Если (ChildNiagaraFolder->GetFolderName() == MovieSceneFolder->GetFolderName())
2948       Записывает в MatchingNiagaraFolder значение ChildNiagaraFolder
2949       Выходит из ближайшего цикла или switch — break;
2953   Если (MatchingNiagaraFolder == nullptr)
2955     Записывает в MatchingNiagaraFolder значение NewObject<UNiagaraSystemEditorFolder>(ParentFolder, MovieSceneFolder->GetFolderName(), RF_Transactional)
2956     Вызывает MatchingNiagaraFolder->SetFolderName(MovieSceneFolder->GetFolderName())
2957     Вызывает ParentFolder->AddChildFolder(MatchingNiagaraFolder)
2960   Вызывает PopulateNiagaraFoldersFromMovieSceneFolders(MovieSceneFolder->GetChildFolders(), MovieSceneFolder->GetChildTracks(), MatchingNiagaraFolder)
2963 Объявляет — TArray<UNiagaraSystemEditorFolder*> ChildNiagaraFolders = ParentFolder->GetChildFolders();
2964 Перебор — for (UNiagaraSystemEditorFolder* ChildNiagaraFolder : ChildNiagaraFolders)
2966   Если (ValidFolderNames.Contains(ChildNiagaraFolder->GetFolderName()) == false)
2968     Вызывает ParentFolder->RemoveChildFolder(ChildNiagaraFolder)
2972 Объявляет — TArray<FGuid> ValidEmitterHandleIds;
2973 Перебор — for (UMovieSceneTrack* MovieSceneTrack : MovieSceneTracks)
2975   Объявляет — UMovieSceneNiagaraEmitterTrack* NiagaraEmitterTrack = Cast<UMovieSceneNiagaraEmitterTrack>(MovieSceneTrack);
2976   Если (NiagaraEmitterTrack != nullptr)
2978     Объявляет — FGuid EmitterHandleId = NiagaraEmitterTrack->GetEmitterHandleViewModel()->GetId();
2979     Вызывает ValidEmitterHandleIds.Add(EmitterHandleId)
2980     Если (ParentFolder->GetChildEmitterHandleIds().Contains(EmitterHandleId) == false)
2982       Вызывает ParentFolder->AddChildEmitterHandleId(EmitterHandleId)
2987 Объявляет — TArray<FGuid> ChildEmitterHandleIds = ParentFolder->GetChildEmitterHandleIds();
2988 Перебор — for (FGuid& ChildEmitterHandleId : ChildEmitterHandleIds)
2990   Если (ValidEmitterHandleIds.Contains(ChildEmitterHandleId) == false)
2992     Вызывает ParentFolder->RemoveChildEmitterHandleId(ChildEmitterHandleId)
```

<a id="sym-390945"></a>

## FNiagaraSystemViewModel::SequencerMovieSceneModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 2997 · function

```
void FNiagaraSystemViewModel::SequencerMovieSceneModified(const UMovieScene * MovieScene)
```

AST · строки 2997–3023

```
2999 Если (MovieScene == nullptr)
3001   Завершает вызов без значения
3004 Объявляет — UNiagaraSystemEditorData& SystemEditorData = GetEditorData();
3005 Если (SystemEditorData.GetPlaybackFrameRate() != MovieScene->GetDisplayRate())
3007   Вызывает SystemEditorData.SetPlaybackFrameRate(MovieScene->GetDisplayRate())
3008   Если (PreviewComponent != nullptr)
3010     Вызывает PreviewComponent->SetSeekDelta((float)SystemEditorData.GetPlaybackFrameRate().AsInterval())
3014 Объявляет — bool bMovieSceneIsFrameLocked = MovieScene->GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked;
3015 Если (SystemEditorData.GetLockPlaybackFrameRate() != bMovieSceneIsFrameLocked)
3017   Вызывает SystemEditorData.SetLockPlaybackFrameRate(bMovieSceneIsFrameLocked)
3018   Если (PreviewComponent != nullptr)
3020     Вызывает PreviewComponent->SetLockDesiredAgeDeltaTimeToSeekDelta(bMovieSceneIsFrameLocked)
```

<a id="sym-390946"></a>

## FNiagaraSystemViewModel::SequencerDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3025 · function

```
void FNiagaraSystemViewModel::SequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST · строки 3025–3133

```
3027 Если (bUpdatingSequencerFromEmitterDataChange == false && GIsTransacting == false && NiagaraSequence)
3029   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingEmittersFromSequencerDataChange, true);
3031   Вызывает GetEditorData().Modify()
3032   Объявляет — TRange<FFrameNumber> FramePlaybackRange = NiagaraSequence->GetMovieScene()->GetPlaybackRange();
3033   Объявляет — float StartTimeSeconds = NiagaraSequence->GetMovieScene()->GetTickResolution().AsSeconds(FramePlaybackRange.GetLowerBoundValue());
3034   Объявляет — float EndTimeSeconds = NiagaraSequence->GetMovieScene()->GetTickResolution().AsSeconds(FramePlaybackRange.GetUpperBoundValue());
3035   Вызывает GetEditorData().SetPlaybackRange(TRange<float>(StartTimeSeconds, EndTimeSeconds))
3037   Объявляет — TSet<FGuid> VaildTrackEmitterHandleIds;
3038   Объявляет — TArray<FEmitterHandleToDuplicate> EmittersToDuplicate;
3039   Объявляет — TArray<TTuple<TSharedPtr<FNiagaraEmitterHandleViewModel>, FName>> EmitterHandlesToRename;
3041   Объявляет — bool bRefreshAllTracks = false;
3042   Перебор — for (UMovieSceneTrack* Track : NiagaraSequence->GetMovieScene()->GetTracks())
3044     Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = CastChecked<UMovieSceneNiagaraEmitterTrack>(Track);
3045     Если (EmitterTrack->GetEmitterHandleViewModel().IsValid())
3047       Если (EmitterTrack->GetAllSections().Num() == 0 && EmitterTrack->GetSectionsWereModified())
3051         Переходит к следующей итерации — continue;
3054       Вызывает VaildTrackEmitterHandleIds.Add(EmitterTrack->GetEmitterHandleViewModel()->GetId())
3055       Вызывает EmitterTrack->UpdateEmitterHandleFromTrackChange(NiagaraSequence->GetMovieScene()->GetTickResolution())
3056       Вызывает EmitterTrack->GetEmitterHandleViewModel()->GetEmitterViewModel()->GetEditorData().Modify()
3057       Вызывает EmitterTrack->GetEmitterHandleViewModel()->GetEmitterViewModel()->GetEditorData().SetPlaybackRange(GetEditorData().GetPlaybackRange())
3058       Если (EmitterTrack->GetDisplayName().ToString() != EmitterTrack->GetEmitterHandleViewModel()->GetNameText().ToString())
3060         Вызывает EmitterHandlesToRename.Add(TTuple<TSharedPtr<FNiagaraEmitterHandleViewModel>, FName>(EmitterTrack->GetEmitterHandleViewModel(), *EmitterTrack->GetDisplayName().ToString()))
3063       Если (EmitterTrack->GetAllSections().Num() > 1)
3067         Записывает в bRefreshAllTracks значение true
3070     Иначе
3072       Если (EmitterTrack->GetEmitterHandleId().IsValid())
3075         Объявляет — FEmitterHandleToDuplicate EmitterHandleToDuplicate;
3076         Записывает в EmitterHandleToDuplicate.SystemPath значение EmitterTrack->GetSystemPath()
3077         Записывает в EmitterHandleToDuplicate.EmitterHandleId значение EmitterTrack->GetEmitterHandleId()
3078         Вызывает EmittersToDuplicate.AddUnique(EmitterHandleToDuplicate)
3083   Обновляет bRefreshAllTracks операцией |= с EmitterHandlesToRename.Num() > 0
3085   Перебор — for (TTuple<TSharedPtr<FNiagaraEmitterHandleViewModel>, FName>& EmitterHandletoRename : EmitterHandlesToRename)
3087     Вызывает EmitterHandletoRename.Get<0>()->SetName(EmitterHandletoRename.Get<1>())
3090   Объявляет — TSet<FGuid> AllEmitterHandleIds;
3091   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
3093     Вызывает AllEmitterHandleIds.Add(EmitterHandleViewModel->GetId())
3096   Объявляет — TSet<FGuid> RemovedEmitterHandleIds = AllEmitterHandleIds.Difference(VaildTrackEmitterHandleIds);
3097   Если (RemovedEmitterHandleIds.Num() > 0)
3099     Если (bCanModifyEmittersFromTimeline)
3101       Вызывает DeleteEmitters(RemovedEmitterHandleIds)
3103     Иначе
3105       Записывает в bRefreshAllTracks значение true
3109   Если (EmittersToDuplicate.Num() > 0)
3111     Если (bCanModifyEmittersFromTimeline)
3113       Вызывает DuplicateEmitters(EmittersToDuplicate)
3115     Иначе
3117       Записывает в bRefreshAllTracks значение true
3121   Объявляет — TArray<UMovieSceneTrack*> RootTracks;
3122   Объявляет — TArrayView<UMovieSceneFolder* const> RootFolders = NiagaraSequence->GetMovieScene()->GetRootFolders();
3123   Если (RootFolders.Num() != 0 || GetEditorData().GetRootFolder().GetChildFolders().Num() != 0)
3125     Вызывает PopulateNiagaraFoldersFromMovieSceneFolders(RootFolders, RootTracks, &GetEditorData().GetRootFolder())
3128   Если (bRefreshAllTracks)
3130     Вызывает RefreshSequencerTracks()
```

<a id="sym-390947"></a>

## FNiagaraSystemViewModel::SequencerTimeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3135 · function

```
void FNiagaraSystemViewModel::SequencerTimeChanged()
```

AST · строки 3135–3194

```
3137 Если (!PreviewComponent || !SystemInstance || !SystemInstance->GetAreDataInterfacesInitialized() || !Sequencer.IsValid())
3139   Завершает вызов без значения
3141 Объявляет — EMovieScenePlayerStatus::Type CurrentStatus = Sequencer->GetPlaybackStatus();
3142 Объявляет — float CurrentSequencerTime = Sequencer->GetGlobalTime().AsSeconds();
3143 Если (SystemInstance != nullptr)
3146   Если (bSettingSequencerTimeDirectly == false && CurrentSequencerTime != PreviousSequencerTime)
3150     Объявляет — bool bStartedPlaying = CurrentStatus == EMovieScenePlayerStatus::Playing && PreviousSequencerStatus != EMovieScenePlayerStatus::Playing;
3151     Объявляет — bool bEndedPlaying = CurrentStatus != EMovieScenePlayerStatus::Playing && PreviousSequencerStatus == EMovieScenePlayerStatus::Playing;
3153     Объявляет — bool bUpdateDesiredAge = bStartedPlaying == false;
3154     Объявляет — bool bResetSystemInstance = SystemInstance->IsComplete();
3156     Если (bUpdateDesiredAge)
3162       Объявляет — const float FrameOffset = PreviewComponent->GetLockDesiredAgeDeltaTimeToSeekDelta() ? (PreviewComponent->GetSeekDelta() / 4.0f) : 0.0f;
3163       Объявляет — float DesiredAge = CurrentSequencerTime + FrameOffset;
3165       Если (CurrentStatus == EMovieScenePlayerStatus::Playing)
3167         Вызывает PreviewComponent->SetDesiredAge(FMath::Max(DesiredAge, 0.0f))
3169       Иначе
3171         Вызывает PreviewComponent->SeekToDesiredAge(FMath::Max(DesiredAge, 0.0f))
3175     Если (bResetSystemInstance)
3178       Если (CurrentStatus == EMovieScenePlayerStatus::Playing)
3180         Вызывает ResetSystem(ETimeResetMode::AllowResetTime, EMultiResetMode::ResetThisInstance, EReinitMode::ReinitializeSystem)
3182       Иначе
3184         Вызывает ResetSystem(ETimeResetMode::KeepCurrentTime, EMultiResetMode::ResetThisInstance, EReinitMode::ResetSystem)
3190 Записывает в PreviousSequencerStatus значение CurrentStatus
3191 Записывает в PreviousSequencerTime значение CurrentSequencerTime
3193 Вызывает OnPostSequencerTimeChangeDelegate.Broadcast()
```

<a id="sym-390948"></a>

## FNiagaraSystemViewModel::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3196 · function

```
void FNiagaraSystemViewModel::SystemSelectionChanged()
```

AST · строки 3196–3202

```
3198 Если (bUpdatingSystemSelectionFromSequencer == false)
3200   Вызывает UpdateSequencerFromEmitterHandleSelection()
```

<a id="sym-390949"></a>

## FNiagaraSystemViewModel::SequencerTrackSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3204 · function

```
void FNiagaraSystemViewModel::SequencerTrackSelectionChanged(TArray<UMovieSceneTrack * > SelectedTracks)
```

AST · строки 3204–3210

```
3206 Если (bUpdatingSequencerSelectionFromSystem == false && bResetingSequencerTracks == false)
3208   Вызывает UpdateEmitterHandleSelectionFromSequencer()
```

<a id="sym-390950"></a>

## FNiagaraSystemViewModel::SequencerSectionSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3212 · function

```
void FNiagaraSystemViewModel::SequencerSectionSelectionChanged(TArray<UMovieSceneSection * > SelectedSections)
```

AST · строки 3212–3218

```
3214 Если (bUpdatingSequencerSelectionFromSystem == false && bResetingSequencerTracks == false)
3216   Вызывает UpdateEmitterHandleSelectionFromSequencer()
```

<a id="sym-390951"></a>

## FNiagaraSystemViewModel::UpdateEmitterHandleSelectionFromSequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3220 · function

```
void FNiagaraSystemViewModel::UpdateEmitterHandleSelectionFromSequencer()
```

AST · строки 3220–3294

```
3222 Если (!Sequencer.IsValid())
3224   Завершает вызов без значения
3227 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
3229   Если (!EmitterHandleViewModel->GetEmitterHandle() || ::IsValid(EmitterHandleViewModel->GetEmitterHandle()->GetInstance().Emitter) == false)
3232     Завершает вызов без значения
3236 Объявляет — TArray<UMovieSceneTrack*> SelectedTracks;
3237 Объявляет — TArray<UMovieSceneSection*> SelectedSections;
3238 Вызывает Sequencer->GetSelectedTracks(SelectedTracks)
3239 Вызывает Sequencer->GetSelectedSections(SelectedSections)
3240 Если (SelectedTracks.Num() == 0 && SelectedSections.Num() == 0)
3242   Завершает вызов без значения
3245 Объявляет — TArray<FGuid> NewSelectedEmitterHandleIds;
3247 Перебор — for (UMovieSceneTrack* SelectedTrack : SelectedTracks)
3249   Объявляет — UMovieSceneNiagaraEmitterTrack* SelectedEmitterTrack = Cast<UMovieSceneNiagaraEmitterTrack>(SelectedTrack);
3250   Если (SelectedEmitterTrack != nullptr && SelectedEmitterTrack->GetEmitterHandleViewModel().IsValid())
3252     Вызывает NewSelectedEmitterHandleIds.AddUnique(SelectedEmitterTrack->GetEmitterHandleViewModel()->GetId())
3256 Перебор — for (UMovieSceneSection* SelectedSection : SelectedSections)
3258   Объявляет — UMovieSceneNiagaraEmitterSectionBase* SelectedEmitterSection = Cast<UMovieSceneNiagaraEmitterSectionBase>(SelectedSection);
3259   Если (SelectedEmitterSection != nullptr && SelectedEmitterSection->GetEmitterHandleViewModel().IsValid())
3261     Вызывает NewSelectedEmitterHandleIds.AddUnique(SelectedEmitterSection->GetEmitterHandleViewModel()->GetId())
3265 Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSystemSelectionFromSequencer, true);
3266 Если (SelectionViewModel != nullptr)
3268   Объявляет — TArray<UNiagaraStackEntry*> EntriesToSelect;
3269   Объявляет — TArray<UNiagaraStackEntry*> EntriesToDeselect;
3270   Объявляет — UNiagaraStackEntry* SystemRootEntry = SystemStackViewModel->GetRootEntry();
3271   Если (NewSelectedEmitterHandleIds.Num() > 0 && GetEditorData().GetOwningSystemIsPlaceholder() == false)
3273     Вызывает EntriesToSelect.Add(SystemRootEntry)
3275   Иначе
3277     Вызывает EntriesToDeselect.Add(SystemRootEntry)
3279   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
3281     Объявляет — UNiagaraStackEntry* EmitterRootEntry = EmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry();
3282     Если (NewSelectedEmitterHandleIds.Contains(EmitterHandleViewModel->GetId()))
3284       Вызывает EntriesToSelect.Add(EmitterRootEntry)
3286     Иначе
3288       Вызывает EntriesToDeselect.Add(EmitterRootEntry)
3291   Объявляет — bool bClearCurrentSelection = FSlateApplication::Get().GetModifierKeys().IsControlDown() == false;
3292   Вызывает SelectionViewModel->UpdateSelectedEntries(EntriesToSelect, EntriesToDeselect, bClearCurrentSelection)
```

<a id="sym-390952"></a>

## FNiagaraSystemViewModel::UpdateSequencerFromEmitterHandleSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3296 · function

```
void FNiagaraSystemViewModel::UpdateSequencerFromEmitterHandleSelection()
```

AST · строки 3296–3315

```
3298 Если (!Sequencer.IsValid())
3300   Завершает вызов без значения
3302 Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSequencerSelectionFromSystem, true);
3303 Вызывает Sequencer->EmptySelection()
3304 Перебор — for (FGuid SelectedEmitterHandleId : SelectionViewModel->GetSelectedEmitterHandleIds())
3306   Перебор — for (UMovieSceneTrack* Track : NiagaraSequence->GetMovieScene()->GetTracks())
3308     Объявляет — UMovieSceneNiagaraEmitterTrack* EmitterTrack = Cast<UMovieSceneNiagaraEmitterTrack>(Track);
3309     Если (EmitterTrack != nullptr && EmitterTrack->GetEmitterHandleViewModel()->GetId() == SelectedEmitterHandleId)
3311       Вызывает Sequencer->SelectTrack(EmitterTrack)
```

<a id="sym-390953"></a>

## FNiagaraSystemViewModel::SystemInstanceReset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3317 · function

```
void FNiagaraSystemViewModel::SystemInstanceReset()
```

Передаёт управление SystemInstanceInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3317–3320

```
3319 Вызывает SystemInstanceInitialized()
```

<a id="sym-390954"></a>

## FNiagaraSystemViewModel::PreviewComponentSystemInstanceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3322 · function

```
void FNiagaraSystemViewModel::PreviewComponentSystemInstanceChanged()
```

AST · строки 3322–3345

```
3324 Объявляет — FNiagaraSystemInstance* OldSystemInstance = SystemInstance;
3325 Объявляет — FNiagaraSystemInstanceControllerPtr SystemInstanceController = PreviewComponent->GetSystemInstanceController();
3326 Записывает в SystemInstance значение SystemInstanceController.IsValid() ? SystemInstanceController->GetSoloSystemInstance() : nullptr
3327 Если (SystemInstance != OldSystemInstance)
3329   Если (SystemInstance != nullptr)
3331     Вызывает SystemInstance->OnInitialized().AddRaw(this, &FNiagaraSystemViewModel::SystemInstanceInitialized)
3332     Вызывает SystemInstance->OnReset().AddRaw(this, &FNiagaraSystemViewModel::SystemInstanceReset)
3334   Иначе
3336     Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
3338       Если (EmitterHandleViewModel->GetEmitterHandle())
3340         Вызывает EmitterHandleViewModel->SetSimulation(nullptr)
```

<a id="sym-390955"></a>

## FNiagaraSystemViewModel::SystemInstanceInitialized

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3347 · function

```
void FNiagaraSystemViewModel::SystemInstanceInitialized()
```

AST · строки 3347–3356

```
3349 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
3351   Если (EmitterHandleViewModel->IsValid())
3353     Вызывает EmitterHandleViewModel->SetSimulation(SystemInstance->GetSimulationForHandle(*EmitterHandleViewModel->GetEmitterHandle()))
```

<a id="sym-390956"></a>

## FNiagaraSystemViewModel::UpdateEmitterFixedBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3358 · function

```
void FNiagaraSystemViewModel::UpdateEmitterFixedBounds()
```

AST · строки 3358–3383

```
3360 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : EmitterHandleViewModels)
3364   Если (EditMode != ENiagaraSystemViewModelEditMode::EmitterAsset && SelectionViewModel->GetSelectedEmitterHandleIds().Contains(EmitterHandleViewModel->GetId()) == false)
3366     Переходит к следующей итерации — continue;
3368   Объявляет — FNiagaraEmitterHandle* SelectedEmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
3369   Вызывает check(SelectedEmitterHandle)
3370   Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInst : SystemInstance->GetEmitters())
3372     Если (&EmitterInst->GetEmitterHandle() == SelectedEmitterHandle && !EmitterInst->IsComplete())
3374       Если (FNiagaraEmitterInstanceImpl* EmitterInstImpl = EmitterInst->AsStateful())
3376         Вызывает EmitterInstImpl->CalculateFixedBounds(PreviewComponent->GetComponentToWorld().Inverse())
3381 Вызывает PreviewComponent->MarkRenderTransformDirty()
3382 Вызывает ResetSystem(ETimeResetMode::KeepCurrentTime, EMultiResetMode::ResetThisInstance, EReinitMode::ResetSystem)
```

<a id="sym-390957"></a>

## FNiagaraSystemViewModel::UpdateSystemFixedBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3385 · function

```
void FNiagaraSystemViewModel::UpdateSystemFixedBounds()
```

AST · строки 3385–3403

```
3388 Если (GetEditMode() != ENiagaraSystemViewModelEditMode::SystemAsset)
3390   Завершает вызов без значения
3393 Если (SystemInstance != nullptr)
3395   Вызывает GetSystem().Modify()
3397   Записывает в GetSystem().bFixedBounds значение true
3398   Вызывает GetSystem().SetFixedBounds(SystemInstance->GetLocalBounds())
3400   Вызывает PreviewComponent->MarkRenderTransformDirty()
3401   Вызывает ResetSystem(ETimeResetMode::KeepCurrentTime, EMultiResetMode::ResetThisInstance, EReinitMode::ResetSystem)
```

<a id="sym-390958"></a>

## FNiagaraSystemViewModel::GetPerformanceStateScopeMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3405 · function

```
ENiagaraPerformanceStateScopeMode FNiagaraSystemViewModel::GetPerformanceStateScopeMode() const
```

Возвращает результат System->GetPerformanceStateScopeMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3405–3408

```
3407 Возвращает System->GetPerformanceStateScopeMode()
```

<a id="sym-390959"></a>

## FNiagaraSystemViewModel::ClearSystemStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3410 · function

```
void FNiagaraSystemViewModel::ClearSystemStats()
```

AST · строки 3410–3415

```
3412 Ветка препроцессора — #if STATS
3413   Вызывает System->GetStatData().ClearStatCaptures()
```

<a id="sym-390960"></a>

## FNiagaraSystemViewModel::ClearEmitterStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3417 · function

```
void FNiagaraSystemViewModel::ClearEmitterStats()
```

AST · строки 3417–3428

```
3419 Ветка препроцессора — #if STATS
3420   Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
3422     Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
3424       Вызывает EmitterData->GetStatData().ClearStatCaptures()
```

<a id="sym-390961"></a>

## FNiagaraSystemViewModel::ChangeEmitterVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3431 · function

```
bool FNiagaraSystemViewModel::ChangeEmitterVersion(const FVersionedNiagaraEmitter & Emitter,const FGuid & NewVersion)
```

AST · строки 3431–3440

```
3433 Если (System->ChangeEmitterVersion(Emitter, NewVersion))
3435   Вызывает ResetStack()
3436   Вызывает System->RequestCompile(false)
3437   Возвращает true
3439 Возвращает false
```

<a id="sym-390962"></a>

## FNiagaraSystemViewModel::AddSystemEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3442 · function

```
void FNiagaraSystemViewModel::AddSystemEventHandlers()
```

AST · строки 3442–3470

```
3444 Если (System != nullptr)
3446   Объявляет — TArray<UNiagaraScript*> Scripts;
3447   Вызывает Scripts.Add(System->GetSystemSpawnScript())
3448   Вызывает Scripts.Add(System->GetSystemUpdateScript())
3450   Перебор — for (UNiagaraScript* Script : Scripts)
3452     Если (Script != nullptr)
3454       Объявляет — FDelegateHandle OnParameterStoreChangedHandle = Script->RapidIterationParameters.AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateThreadSafeSP( this->AsShared(), &FNiagaraSystemViewModel::SystemParameterStoreChanged, (const FNiagaraParameterStore*)&Script->RapidIterationParameters, (const UNiagaraScript*)Script));
3457       Вызывает ScriptToOnParameterStoreChangedHandleMap.Add(FObjectKey(Script), OnParameterStoreChangedHandle)
3461   Записывает в UserParameterStoreChangedHandle значение System->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateThreadSafeSP( this->AsShared(), &FNiagaraSystemViewModel::SystemParameterStoreChanged, (const FNiagaraParameterStore*)&System->GetExposedParameters(), (const UNiagaraScript*)nullptr))
3465   Записывает в SystemScriptGraphChangedHandle значение SystemScriptViewModel->GetGraphViewModel()->GetGraph()->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this->AsShared(), &FNiagaraSystemViewModel::SystemScriptGraphChanged))
3467   Записывает в SystemScriptGraphNeedsRecompileHandle значение SystemScriptViewModel->GetGraphViewModel()->GetGraph()->AddOnGraphNeedsRecompileHandler( FOnGraphChanged::FDelegate::CreateSP(this->AsShared(), &FNiagaraSystemViewModel::SystemScriptGraphChanged))
```

<a id="sym-390963"></a>

## FNiagaraSystemViewModel::RemoveSystemEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3472 · function

```
void FNiagaraSystemViewModel::RemoveSystemEventHandlers()
```

AST · строки 3472–3504

```
3474 Если (System != nullptr)
3476   Объявляет — TArray<UNiagaraScript*> Scripts;
3477   Вызывает Scripts.Add(System->GetSystemSpawnScript())
3478   Вызывает Scripts.Add(System->GetSystemUpdateScript())
3480   Перебор — for (UNiagaraScript* Script : Scripts)
3482     Если (Script != nullptr)
3484       Объявляет — FDelegateHandle* OnParameterStoreChangedHandle = ScriptToOnParameterStoreChangedHandleMap.Find(FObjectKey(Script));
3485       Если (OnParameterStoreChangedHandle != nullptr)
3487         Вызывает Script->RapidIterationParameters.RemoveOnChangedHandler(*OnParameterStoreChangedHandle)
3492   Вызывает System->GetExposedParameters().RemoveOnChangedHandler(UserParameterStoreChangedHandle)
3493   Если (SystemScriptViewModel.IsValid())
3495     Вызывает SystemScriptViewModel->GetGraphViewModel()->GetGraph()->RemoveOnGraphChangedHandler(SystemScriptGraphChangedHandle)
3496     Вызывает SystemScriptViewModel->GetGraphViewModel()->GetGraph()->RemoveOnGraphNeedsRecompileHandler(SystemScriptGraphNeedsRecompileHandle)
3500 Вызывает ScriptToOnParameterStoreChangedHandleMap.Empty()
3501 Вызывает UserParameterStoreChangedHandle.Reset()
3502 Вызывает SystemScriptGraphChangedHandle.Reset()
3503 Вызывает SystemScriptGraphNeedsRecompileHandle.Reset()
```

<a id="sym-390964"></a>

## FNiagaraSystemViewModel::BuildStackModuleData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3506 · function

```
void FNiagaraSystemViewModel::BuildStackModuleData(UNiagaraScript * Script,FGuid InEmitterHandleId,TArray<FNiagaraStackModuleData> & OutStackModuleData)
```

AST · строки 3506–3533

```
3508 Объявляет — UNiagaraNodeOutput* OutputNode = FNiagaraEditorUtilities::GetScriptOutputNode(*Script);
3509 Объявляет — TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> StackGroups;
3510 Вызывает FNiagaraStackGraphUtilities::GetStackNodeGroups((UNiagaraNode&)*OutputNode, StackGroups)
3512 Объявляет — int StackIndex = 0;
3513 Если (StackGroups.Num() > 2)
3515   Цикл — for (int i = 1; i < StackGroups.Num() - 1; i++)
3517     Объявляет — FNiagaraStackGraphUtilities::FStackNodeGroup& StackGroup = StackGroups[i];
3518     Записывает в StackIndex значение i - 1
3519     Объявляет — TArray<UNiagaraNode*> GroupNodes;
3520     Вызывает StackGroup.GetAllNodesInGroup(GroupNodes)
3521     Объявляет — UNiagaraNodeFunctionCall * ModuleNode = Cast<UNiagaraNodeFunctionCall>(StackGroup.EndNode);
3522     Если (ModuleNode != nullptr)
3524       Объявляет — ENiagaraScriptUsage Usage = Script->GetUsage();
3525       Объявляет — FGuid UsageId = Script->GetUsageId();
3526       Объявляет — int32 Index = StackIndex;
3527       Объявляет — FNiagaraStackModuleData ModuleData = { ModuleNode, Usage, UsageId, Index, InEmitterHandleId };
3528       Вызывает OutStackModuleData.Add(ModuleData)
```

<a id="sym-390965"></a>

## FNiagaraSystemViewModel::SystemChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3535 · function

```
void FNiagaraSystemViewModel::SystemChanged(UNiagaraSystem * ChangedSystem)
```

AST · строки 3535–3542

```
3537 Если (GIsTransacting == false)
3539   Вызывает check(System == ChangedSystem)
3540   Вызывает RefreshAll()
```

<a id="sym-390966"></a>

## FNiagaraSystemViewModel::StackViewModelStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3544 · function

```
void FNiagaraSystemViewModel::StackViewModelStructureChanged(ENiagaraStructureChangedFlags Flags)
```

AST · строки 3544–3550

```
3546 Если ((Flags & StructureChanged) != 0 && SelectionViewModel != nullptr)
3548   Вызывает SelectionViewModel->RefreshDeferred()
```

<a id="sym-390967"></a>

## FNiagaraSystemViewModel::ScratchPadScriptsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3552 · function

```
void FNiagaraSystemViewModel::ScratchPadScriptsChanged()
```

AST · строки 3552–3559

```
3554 Вызывает SystemStackViewModel->GetRootEntry()->RefreshChildren()
3555 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
3557   Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry()->RefreshChildren()
```

<a id="sym-390968"></a>

## FNiagaraSystemViewModel::RefreshStackViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3561 · function

```
void FNiagaraSystemViewModel::RefreshStackViewModels()
```

AST · строки 3561–3571

```
3563 Если (SystemStackViewModel)
3565   Вызывает SystemStackViewModel->RequestRefreshDeferred()
3567 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
3569   Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->RequestRefreshDeferred()
```

<a id="sym-390969"></a>

## FNiagaraSystemViewModel::RefreshAssetMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3573 · function

```
void FNiagaraSystemViewModel::RefreshAssetMessages()
```

AST · строки 3573–3675

```
3575 Объявляет — FNiagaraMessageManager* MessageManager = FNiagaraMessageManager::Get();
3576 Перебор — for (const FObjectKey& MessageSourceObjectKey : MessageSourceObjectKeys)
3578   Вызывает MessageManager->ClearAssetMessagesForObject(SystemMessageLogGuidKey.GetValue(), MessageSourceObjectKey)
3580 Вызывает MessageSourceObjectKeys.Reset()
3582 Объявляет — auto PublishMessages = [this, &MessageManager](const FNiagaraMessageSourceAndStore& MessageSourceAndStore) { for (auto It = MessageSourceAndStore.GetStore()->GetMessages().CreateConstIterator(); It; ++It) { const FGuid& MessageKey = It.Key(); if (MessageSourceAndStore.GetStore()->IsMessageDismissed(MessageKey)) { continue; } const UNiagaraMessageData* MessageData = static_cast<UNiagaraMessageData*>(It.Value()); FGenerateNiagaraMessageInfo GenerateNiagaraMessageInfo = FGenerateNiagaraMessageInfo(); TArray<FObjectKey> AssociatedObjectKeys = { FObjectKey(MessageSourceAndStore.GetSource()) }; GenerateNiagaraMessageInfo.SetAssociatedObjectKeys(AssociatedObjectKeys); if (MessageData->GetAllowDismissal()) { GenerateNiagaraMessageInfo.SetDismissHandler(FSimpleDelegate::CreateSP(this, &FNiagaraSystemViewModel::DismissMessageAndRefresh, MessageSourceAndStore, It.Key())); } TSharedRef<const INiagaraMessage> Message = MessageData->GenerateNiagaraMessage(GenerateNiagaraMessageInfo); MessageManager->AddMessage(Message, SystemMessageLogGuidKey.GetValue()); } };
3607 Объявляет — auto PublishScriptMessages = [&](const TArray<UNiagaraScript*>& Scripts)->TArray<FObjectKey> /* FunctionCallNodeObjectKeys */ { TArray<FObjectKey> NewObjectKeys; for(UNiagaraScript* Script : Scripts) { UNiagaraNodeOutput* OutputNode = FNiagaraEditorUtilities::GetScriptOutputNode(*Script); if (OutputNode == nullptr) { // The output node may be null if the target script is a GPU compute script that is not in use. continue; } TArray<UNiagaraNodeFunctionCall*> FunctionCallNodes; FNiagaraStackGraphUtilities::GetOrderedModuleNodes(*OutputNode, FunctionCallNodes); for(UNiagaraNodeFunctionCall* FunctionCallNode : FunctionCallNodes) { PublishMessages(FNiagaraMessageSourceAndStore(*FunctionCallNode, FunctionCallNode->GetMessageStore())); NewObjectKeys.Add(FObjectKey(FunctionCallNode)); } } return NewObjectKeys; };
3628 Объявляет — UNiagaraSystem& ViewedSystem = GetSystem();
3629 Если (EditMode == ENiagaraSystemViewModelEditMode::SystemAsset)
3631   Вызывает PublishMessages(FNiagaraMessageSourceAndStore(ViewedSystem, ViewedSystem.GetMessageStore()))
3632   Вызывает MessageSourceObjectKeys.Add(FObjectKey(&ViewedSystem))
3634   Объявляет — TArray<UNiagaraScript*> Scripts;
3635   Вызывает Scripts.Add(ViewedSystem.GetSystemSpawnScript())
3636   Вызывает Scripts.Add(ViewedSystem.GetSystemUpdateScript())
3637   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : ViewedSystem.GetEmitterHandles())
3639     Объявляет — FVersionedNiagaraEmitter VersionedEmitter = EmitterHandle.GetInstance();
3640     Объявляет — UNiagaraEmitter* Emitter = VersionedEmitter.Emitter.Get();
3642     Если (Emitter == nullptr)
3644       Переходит к следующей итерации — continue;
3646     Вызывает PublishMessages(FNiagaraMessageSourceAndStore(*Emitter, Emitter->GetMessageStore()))
3647     Вызывает MessageSourceObjectKeys.Add(FObjectKey(Emitter))
3648     Вызывает VersionedEmitter.GetEmitterData()->GetScripts(Scripts, false)
3650   Вызывает MessageSourceObjectKeys.Append(PublishScriptMessages(Scripts))
3653 Иначе
3653   Если (EditMode == ENiagaraSystemViewModelEditMode::EmitterAsset)
3655     Объявляет — const TArray<FNiagaraEmitterHandle>& EmitterHandles = ViewedSystem.GetEmitterHandles();
3656     Если (ensureMsgf(EmitterHandles.Num() == 1, TEXT("There was not exactly 1 Emitter Handle for the SystemViewModel in Emitter edit mode!")))
3658       Объявляет — FVersionedNiagaraEmitter VersionedEmitter = EmitterHandles[0].GetInstance();
3660       Если (UNiagaraEmitter* Emitter = VersionedEmitter.Emitter.Get())
3662         Вызывает PublishMessages(FNiagaraMessageSourceAndStore(*Emitter, Emitter->GetMessageStore()))
3663         Вызывает MessageSourceObjectKeys.Add(FObjectKey(Emitter))
3665         Объявляет — TArray<UNiagaraScript*> Scripts;
3666         Вызывает VersionedEmitter.GetEmitterData()->GetScripts(Scripts, false)
3667         Вызывает MessageSourceObjectKeys.Append(PublishScriptMessages(Scripts))
3671   Иначе
3673     Вызывает checkf(false, TEXT("New system viewmodel edit mode defined! Must implemented RefreshAssetMessages() for this edit mode!"))
```

<a id="sym-390970"></a>

## FNiagaraSystemViewModel::RefreshAssetMessages::__anon16a9887b0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3582 · function

```
FNiagaraSystemViewModel::RefreshAssetMessages::__anon16a9887b0c02(const FNiagaraMessageSourceAndStore& MessageSourceAndStore)
```

Лямбда AST · строки 3582–3605

```
3582 Захват лямбды — [this, &MessageManager]
3583 Цикл — for (auto It = MessageSourceAndStore.GetStore()->GetMessages().CreateConstIterator(); It; ++It)
3585   Объявляет — const FGuid& MessageKey = It.Key();
3586   Если (MessageSourceAndStore.GetStore()->IsMessageDismissed(MessageKey))
3588     Переходит к следующей итерации — continue;
3591   Объявляет — const UNiagaraMessageData* MessageData = static_cast<UNiagaraMessageData*>(It.Value());
3592   Объявляет — FGenerateNiagaraMessageInfo GenerateNiagaraMessageInfo = FGenerateNiagaraMessageInfo();
3594   Объявляет — TArray<FObjectKey> AssociatedObjectKeys = { FObjectKey(MessageSourceAndStore.GetSource()) };
3595   Вызывает GenerateNiagaraMessageInfo.SetAssociatedObjectKeys(AssociatedObjectKeys)
3597   Если (MessageData->GetAllowDismissal())
3599     Вызывает GenerateNiagaraMessageInfo.SetDismissHandler(FSimpleDelegate::CreateSP(this, &FNiagaraSystemViewModel::DismissMessageAndRefresh, MessageSourceAndStore, It.Key()))
3602   Объявляет — TSharedRef<const INiagaraMessage> Message = MessageData->GenerateNiagaraMessage(GenerateNiagaraMessageInfo);
3603   Вызывает MessageManager->AddMessage(Message, SystemMessageLogGuidKey.GetValue())
```

<a id="sym-390971"></a>

## FNiagaraSystemViewModel::RefreshAssetMessages::__anon16a9887b0d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3607 · function

```
TArray<FObjectKey> FNiagaraSystemViewModel::RefreshAssetMessages::__anon16a9887b0d02(const TArray<UNiagaraScript*>& Scripts)
```

Лямбда AST · строки 3607–3626

```
3607 Захват лямбды — [&]
3608 Объявляет — TArray<FObjectKey> NewObjectKeys;
3609 Перебор — for(UNiagaraScript* Script : Scripts)
3611   Объявляет — UNiagaraNodeOutput* OutputNode = FNiagaraEditorUtilities::GetScriptOutputNode(*Script);
3612   Если (OutputNode == nullptr)
3615     Переходит к следующей итерации — continue;
3617   Объявляет — TArray<UNiagaraNodeFunctionCall*> FunctionCallNodes;
3618   Вызывает FNiagaraStackGraphUtilities::GetOrderedModuleNodes(*OutputNode, FunctionCallNodes)
3619   Перебор — for(UNiagaraNodeFunctionCall* FunctionCallNode : FunctionCallNodes)
3621     Вызывает PublishMessages(FNiagaraMessageSourceAndStore(*FunctionCallNode, FunctionCallNode->GetMessageStore()))
3622     Вызывает NewObjectKeys.Add(FObjectKey(FunctionCallNode))
3625 Возвращает NewObjectKeys
```

<a id="sym-390972"></a>

## FNiagaraSystemViewModel::GetOverviewGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraSystemViewModel.cpp, строка 3677 · function

```
TSharedPtr<FNiagaraOverviewGraphViewModel> FNiagaraSystemViewModel::GetOverviewGraphViewModel() const
```

AST · строки 3677–3680

```
3679 Возвращает OverviewGraphViewModel
```

<a id="sym-390973"></a>

## FNiagaraUserParameterPanelViewModel::~FNiagaraUserParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraUserParameterPanelViewModel.cpp, строка 9 · function

```
FNiagaraUserParameterPanelViewModel::~FNiagaraUserParameterPanelViewModel()
```

Передаёт управление UnregisterViewModelWithMap с аргументами RegisteredHandle. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает UnregisterViewModelWithMap(RegisteredHandle)
```

<a id="sym-390974"></a>

## FNiagaraUserParameterPanelViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraUserParameterPanelViewModel.cpp, строка 14 · function

```
void FNiagaraUserParameterPanelViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 14–18

```
16 Записывает в SystemViewModelWeak значение InSystemViewModel
17 Записывает в RegisteredHandle значение RegisterViewModelWithMap(&(SystemViewModelWeak.Pin()->GetSystem()), this)
```

<a id="sym-390975"></a>

## FNiagaraUserParameterPanelViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraUserParameterPanelViewModel.cpp, строка 20 · function

```
void FNiagaraUserParameterPanelViewModel::Refresh() const
```

Передаёт управление OnRefreshRequestedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает OnRefreshRequestedDelegate.ExecuteIfBound()
```

<a id="sym-390976"></a>

## FNiagaraParameterHandle::FNiagaraParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 10 · function

```
FNiagaraParameterHandle::FNiagaraParameterHandle()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-390977"></a>

## FNiagaraParameterHandle::FNiagaraParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 14 · function

```
FNiagaraParameterHandle::FNiagaraParameterHandle(FName InParameterHandleName)
```

AST · строки 14–30

```
15 Инициализирует — : ParameterHandleName(InParameterHandleName)
17 Объявляет — int32 DotIndex;
18 Объявляет — FNameBuilder ParameterHandleBuilder(ParameterHandleName);
19 Объявляет — FStringView ParameterHandleString(ParameterHandleBuilder);
21 Если (ParameterHandleString.FindChar(TEXT('.'), DotIndex))
23   Записывает в Name значение FName(ParameterHandleString.RightChop(DotIndex + 1))
24   Записывает в Namespace значение FName(ParameterHandleString.Left(DotIndex))
26 Иначе
28   Записывает в Name значение ParameterHandleName
```

<a id="sym-390978"></a>

## FNiagaraParameterHandle::FNiagaraParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 32 · function

```
FNiagaraParameterHandle::FNiagaraParameterHandle(FName InNamespace,FName InName)
```

AST · строки 32–41

```
33 Инициализирует — : Name(InName) , Namespace(InNamespace)
36 Объявляет — FNameBuilder ParameterHandleBuilder(Namespace);
37 Вызывает ParameterHandleBuilder.AppendChar(TCHAR('.'))
38 Вызывает InName.AppendString(ParameterHandleBuilder)
40 Записывает в ParameterHandleName значение FName(ParameterHandleBuilder)
```

<a id="sym-390979"></a>

## FNiagaraParameterHandle::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 43 · function

```
bool FNiagaraParameterHandle::operator ==(const FNiagaraParameterHandle & Other) const
```

Результат определяет оператор == для левого операнда ParameterHandleName и правого операнда Other.ParameterHandleName.

AST · строки 43–46

```
45 Возвращает ParameterHandleName == Other.ParameterHandleName
```

<a id="sym-390980"></a>

## FNiagaraParameterHandle::CreateAliasedModuleParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 48 · function

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(const FNiagaraParameterHandle & ModuleParameterHandle,const UNiagaraNodeFunctionCall * ModuleNode)
```

AST · строки 48–53

```
50 Возвращает ModuleParameterHandle.IsModuleHandle() ? FNiagaraParameterHandle(*ModuleNode->GetFunctionName(), ModuleParameterHandle.GetName()) : ModuleParameterHandle
```

<a id="sym-390981"></a>

## FNiagaraParameterHandle::CreateAliasedModuleParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 55 · function

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(const FName FullInputName,const FName FunctionName)
```

AST · строки 55–70

```
57 Объявляет — FNameBuilder ParameterHandleBuilder(FullInputName);
58 Объявляет — FStringView ParamHandleString(ParameterHandleBuilder);
60 Объявляет — const int32 ModuleNamespaceLen = FNiagaraConstants::ModuleNamespaceString.Len();
62 Если (ParamHandleString.Len() > ModuleNamespaceLen && ParamHandleString[ModuleNamespaceLen] == TCHAR('.') && ParamHandleString.StartsWith(FNiagaraConstants::ModuleNamespaceString))
66   Возвращает FNiagaraParameterHandle(FunctionName, FName(ParamHandleString.RightChop(ModuleNamespaceLen + 1)))
69 Возвращает FNiagaraParameterHandle(FullInputName)
```

<a id="sym-390982"></a>

## FNiagaraParameterHandle::CreateEngineParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 72 · function

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateEngineParameterHandle(const FNiagaraVariable & SystemVariable)
```

AST · строки 72–75

```
74 Возвращает FNiagaraParameterHandle(SystemVariable.GetName())
```

<a id="sym-390983"></a>

## FNiagaraParameterHandle::CreateEmitterParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 77 · function

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateEmitterParameterHandle(const FNiagaraVariable & EmitterVariable)
```

AST · строки 77–80

```
79 Возвращает FNiagaraParameterHandle(FNiagaraConstants::EmitterNamespace, EmitterVariable.GetName())
```

<a id="sym-390984"></a>

## FNiagaraParameterHandle::CreateParticleAttributeParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 82 · function

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateParticleAttributeParameterHandle(const FName InName)
```

Возвращает результат FNiagaraParameterHandle с аргументами FNiagaraConstants::ParticleAttributeNamespace, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FNiagaraParameterHandle(FNiagaraConstants::ParticleAttributeNamespace, InName)
```

<a id="sym-390985"></a>

## FNiagaraParameterHandle::CreateModuleParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 87 · function

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateModuleParameterHandle(const FName InName)
```

Возвращает результат FNiagaraParameterHandle с аргументами FNiagaraConstants::ModuleNamespace, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FNiagaraParameterHandle(FNiagaraConstants::ModuleNamespace, InName)
```

<a id="sym-390986"></a>

## FNiagaraParameterHandle::CreateInitialParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 92 · function

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateInitialParameterHandle(const FNiagaraParameterHandle & Handle)
```

AST · строки 92–100

```
94 Объявляет — FNameBuilder NameBuilder;
95 Вызывает NameBuilder.Append(FNiagaraConstants::InitialPrefix)
96 Вызывает NameBuilder.AppendChar(TCHAR('.'))
97 Вызывает Handle.GetName().AppendString(NameBuilder)
99 Возвращает FNiagaraParameterHandle(Handle.GetNamespace(), FName(FStringView(NameBuilder)))
```

<a id="sym-390987"></a>

## FNiagaraParameterHandle::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 102 · function

```
bool FNiagaraParameterHandle::IsValid() const
```

AST · строки 102–105

```
104 Возвращает ParameterHandleName.IsNone() == false
```

<a id="sym-390988"></a>

## FNiagaraParameterHandle::GetParameterHandleString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 107 · function

```
const FName FNiagaraParameterHandle::GetParameterHandleString() const
```

AST · строки 107–110

```
109 Возвращает ParameterHandleName
```

<a id="sym-390989"></a>

## FNiagaraParameterHandle::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 112 · function

```
const FName FNiagaraParameterHandle::GetName() const
```

AST · строки 112–115

```
114 Возвращает Name
```

<a id="sym-390990"></a>

## FNiagaraParameterHandle::GetNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 117 · function

```
const FName FNiagaraParameterHandle::GetNamespace() const
```

AST · строки 117–120

```
119 Возвращает Namespace
```

<a id="sym-390991"></a>

## FNiagaraParameterHandle::GetHandleParts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 122 · function

```
const TArray<FName> FNiagaraParameterHandle::GetHandleParts() const
```

AST · строки 122–135

```
124 Если (HandlePartsCache.Num() == 0)
126   Объявляет — FString HandleString = ParameterHandleName.ToString();
127   Объявляет — TArray<FString> HandlePartStrings;
128   Вызывает HandleString.ParseIntoArray(HandlePartStrings, TEXT("."))
129   Перебор — for (const FString& HandlePartString : HandlePartStrings)
131     Вызывает HandlePartsCache.Add(*HandlePartString)
134 Возвращает HandlePartsCache
```

<a id="sym-390992"></a>

## FNiagaraParameterHandle::IsUserHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 137 · function

```
bool FNiagaraParameterHandle::IsUserHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::UserNamespace.

AST · строки 137–140

```
139 Возвращает Namespace == FNiagaraConstants::UserNamespace
```

<a id="sym-390993"></a>

## FNiagaraParameterHandle::IsEngineHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 142 · function

```
bool FNiagaraParameterHandle::IsEngineHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::EngineNamespace.

AST · строки 142–145

```
144 Возвращает Namespace == FNiagaraConstants::EngineNamespace
```

<a id="sym-390994"></a>

## FNiagaraParameterHandle::IsSystemHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 147 · function

```
bool FNiagaraParameterHandle::IsSystemHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::SystemNamespace.

AST · строки 147–150

```
149 Возвращает Namespace == FNiagaraConstants::SystemNamespace
```

<a id="sym-390995"></a>

## FNiagaraParameterHandle::IsEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 152 · function

```
bool FNiagaraParameterHandle::IsEmitterHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::EmitterNamespace.

AST · строки 152–155

```
154 Возвращает Namespace == FNiagaraConstants::EmitterNamespace
```

<a id="sym-390996"></a>

## FNiagaraParameterHandle::IsParticleAttributeHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 157 · function

```
bool FNiagaraParameterHandle::IsParticleAttributeHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::ParticleAttributeNamespace.

AST · строки 157–160

```
159 Возвращает Namespace == FNiagaraConstants::ParticleAttributeNamespace
```

<a id="sym-390997"></a>

## FNiagaraParameterHandle::IsModuleHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 162 · function

```
bool FNiagaraParameterHandle::IsModuleHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::ModuleNamespace.

AST · строки 162–165

```
164 Возвращает Namespace == FNiagaraConstants::ModuleNamespace
```

<a id="sym-390998"></a>

## FNiagaraParameterHandle::IsOutputHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 167 · function

```
bool FNiagaraParameterHandle::IsOutputHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::OutputNamespace.

AST · строки 167–170

```
169 Возвращает Namespace == FNiagaraConstants::OutputNamespace
```

<a id="sym-390999"></a>

## FNiagaraParameterHandle::IsLocalHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 172 · function

```
bool FNiagaraParameterHandle::IsLocalHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::LocalNamespace.

AST · строки 172–175

```
174 Возвращает Namespace == FNiagaraConstants::LocalNamespace
```

<a id="sym-391000"></a>

## FNiagaraParameterHandle::IsParameterCollectionHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraParameterHandle.cpp, строка 177 · function

```
bool FNiagaraParameterHandle::IsParameterCollectionHandle() const
```

Результат определяет оператор == для левого операнда Namespace и правого операнда FNiagaraConstants::ParameterCollectionNamespace.

AST · строки 177–180

```
179 Возвращает Namespace == FNiagaraConstants::ParameterCollectionNamespace
```

