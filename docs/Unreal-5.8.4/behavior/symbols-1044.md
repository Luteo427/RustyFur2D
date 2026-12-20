# Записи 1043001–1044000

[По модулям](README.md) · [Предыдущий том](symbols-1043.md) · [Следующий том](symbols-1045.md)

<a id="sym-1043001"></a>

## FBlueprintEditor::RedoGraphAction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4015 · function

```
void FBlueprintEditor::RedoGraphAction()
```

Передаёт управление GEditor->RedoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4015–4018

```
4017 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1043002"></a>

## FBlueprintEditor::CanRedoGraphAction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4020 · function

```
bool FBlueprintEditor::CanRedoGraphAction() const
```

AST · строки 4020–4024

```
4023 Возвращает !IsPlayInEditorActive()
```

<a id="sym-1043003"></a>

## FBlueprintEditor::OnActiveTabChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4026 · function

```
void FBlueprintEditor::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 4026–4028

```
4027 Пустое тело функции.
```

<a id="sym-1043004"></a>

## FBlueprintEditor::OnGraphEditorFocused

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4030 · function

```
void FBlueprintEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

AST · строки 4030–4067

```
4033 Записывает в FocusedGraphEdPtr значение InGraphEditor
4034 Вызывает InGraphEditor->SetPinVisibility(PinVisibility)
4037 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4038 Вызывает FocusInspectorOnGraphSelection(SelectedNodes, /*bForceRefresh=*/ true)
4041 Если ( FocusedGraphEdPtr.IsValid() && MyBlueprintWidget.IsValid() )
4044   Объявляет — TWeakObjectPtr< UEdGraph > FocusedGraphPtr = FocusedGraphEdPtr.Pin()->GetCurrentGraph();
4045   Объявляет — UEdGraph* FocusedGraph = FocusedGraphPtr.Get();
4047   Если ( FocusedGraph != nullptr )
4049     Если ( FBlueprintEditorUtils::FindBlueprintForGraph(FocusedGraph) )
4051       Вызывает MyBlueprintWidget->Refresh()
4056 Если (bHideUnrelatedNodes && SelectedNodes.Num() <= 0)
4058   Вызывает ResetAllNodesUnrelatedStates()
4062 Если (BookmarksWidget.IsValid() && GetDefault<UBlueprintEditorSettings>()->bShowBookmarksForCurrentDocumentOnlyInTab)
4065   Вызывает BookmarksWidget->RefreshBookmarksTree()
```

<a id="sym-1043005"></a>

## FBlueprintEditor::OnGraphEditorBackgrounded

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4069 · function

```
void FBlueprintEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

AST · строки 4069–4079

```
4073 Записывает в FocusedGraphEdPtr значение nullptr
4075 Если ( MyBlueprintWidget.IsValid() == true )
4077   Вызывает MyBlueprintWidget->Refresh()
```

<a id="sym-1043006"></a>

## FBlueprintEditor::OnGraphEditorDropActor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4081 · function

```
void FBlueprintEditor::OnGraphEditorDropActor(const TArray<TWeakObjectPtr<AActor>> & Actors,UEdGraph * Graph,const FVector2f & DropLocation)
```

AST · строки 4081–4107

```
4084 Объявляет — ULevel* BlueprintLevel = FBlueprintEditorUtils::GetLevelFromBlueprint(GetBlueprintObj());
4086 Если (BlueprintLevel && FBlueprintEditorUtils::IsLevelScriptBlueprint(GetBlueprintObj()))
4088   Объявляет — FDeprecateSlateVector2D NodeLocation = DropLocation;
4089   Цикл — for (int32 i = 0; i < Actors.Num(); i++)
4091     Объявляет — AActor* DroppedActor = Actors[i].Get();
4092     Если (DroppedActor&& (DroppedActor->GetLevel() == BlueprintLevel) && !DroppedActor->IsChildActor())
4094       Объявляет — UK2Node_Literal* ActorRefNode = FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_Literal>( Graph, NodeLocation, EK2NewNodeFlags::SelectNewNode, [DroppedActor](UK2Node_Literal* NewInstance) { NewInstance->SetObjectRef(DroppedActor); } );
4103       Обновляет NodeLocation.Y операцией += с UEdGraphSchema_K2::EstimateNodeHeight(ActorRefNode)
```

<a id="sym-1043007"></a>

## FBlueprintEditor::OnGraphEditorDropActor::__anone448290e0a02

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4099 · function

```
FBlueprintEditor::OnGraphEditorDropActor::__anone448290e0a02(UK2Node_Literal* NewInstance)
```

Лямбда AST · строки 4099–4101

```
4098 Захват лямбды — [DroppedActor]
4100 Вызывает NewInstance->SetObjectRef(DroppedActor)
```

<a id="sym-1043008"></a>

## FBlueprintEditor::OnGraphEditorDropStreamingLevel

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4109 · function

```
void FBlueprintEditor::OnGraphEditorDropStreamingLevel(const TArray<TWeakObjectPtr<ULevelStreaming>> & Levels,UEdGraph * Graph,const FVector2f & DropLocation)
```

AST · строки 4109–4134

```
4111 Объявляет — UFunction* TargetFunc = UGameplayStatics::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UGameplayStatics, GetStreamingLevel));
4112 Вызывает check(TargetFunc)
4114 Цикл — for (int32 i = 0; i < Levels.Num(); i++)
4116   Объявляет — ULevelStreaming* DroppedLevel = Levels[i].Get();
4117   Если (DroppedLevel && DroppedLevel->IsA<ULevelStreamingDynamic>())
4119     Объявляет — UK2Node_CallFunction* Node = FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_CallFunction>( Graph, FDeprecateSlateVector2D(DropLocation + (i * FVector2f(0.0f, 80.0f))), EK2NewNodeFlags::SelectNewNode, [TargetFunc](UK2Node_CallFunction* NewInstance) { NewInstance->SetFromFunction(TargetFunc); } );
4130     Объявляет — UEdGraphPin* PackageNameInputPin = Node->FindPinChecked(TEXT("PackageName"));
4131     Записывает в PackageNameInputPin->DefaultValue значение DroppedLevel->GetWorldAssetPackageName()
```

<a id="sym-1043009"></a>

## FBlueprintEditor::OnGraphEditorDropStreamingLevel::__anone448290e0b02

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4124 · function

```
FBlueprintEditor::OnGraphEditorDropStreamingLevel::__anone448290e0b02(UK2Node_CallFunction* NewInstance)
```

Лямбда AST · строки 4124–4126

```
4123 Захват лямбды — [TargetFunc]
4125 Вызывает NewInstance->SetFromFunction(TargetFunc)
```

<a id="sym-1043010"></a>

## FBlueprintEditor::OnCreateGraphActionMenu

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4136 · function

```
FActionMenuContent FBlueprintEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2D & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 4136–4139

```
4138 Возвращает OnCreateGraphActionMenu(InGraph, UE::Slate::CastToVector2f(InNodePosition), InDraggedPins, bAutoExpand, InOnMenuClosed)
```

<a id="sym-1043011"></a>

## FBlueprintEditor::OnCreateGraphActionMenu

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4141 · function

```
FActionMenuContent FBlueprintEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 4141–4159

```
4143 Записывает в HasOpenActionMenu значение InGraph
4144 Если (!BlueprintEditorImpl::GraphHasUserPlacedNodes(InGraph))
4146   Записывает в InstructionsFadeCountdown значение BlueprintEditorImpl::InstructionFadeDuration
4149 Объявляет — TSharedRef<SBlueprintActionMenu> ActionMenu = SNew(SBlueprintActionMenu, SharedThis(this)) .GraphObj(InGraph) .NewNodePosition(FDeprecateSlateVector2D(InNodePosition)) .DraggedFromPins(InDraggedPins) .AutoExpandActionMenu(bAutoExpand) .OnClosedCallback(InOnMenuClosed) .OnCloseReason(this, &FBlueprintEditor::OnGraphActionMenuClosed);
4158 Возвращает FActionMenuContent( ActionMenu, ActionMenu->GetFilterTextBox() )
```

<a id="sym-1043012"></a>

## FBlueprintEditor::OnGraphActionMenuClosed

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4161 · function

```
void FBlueprintEditor::OnGraphActionMenuClosed(bool bActionExecuted,bool bContextSensitiveChecked,bool bGraphPinContext)
```

AST · строки 4161–4182

```
4163 Если (bActionExecuted)
4165   Операция — bContextSensitiveChecked ? AnalyticsStats.GraphActionMenusCtxtSensitiveExecCount++ : AnalyticsStats.GraphActionMenusNonCtxtSensitiveExecCount++
4166   Вызывает UpdateNodeCreationStats( bGraphPinContext ? ENodeCreateAction::PinContext : ENodeCreateAction::GraphContext )
4168 Иначе
4170   Операция — AnalyticsStats.GraphActionMenusCancelledCount++
4173 Если (UEdGraph* EditingGraph = GetFocusedGraph())
4176   Если (!BlueprintEditorImpl::GraphHasUserPlacedNodes(EditingGraph))
4178     Записывает в InstructionsFadeCountdown значение 0.0f
4181 Записывает в HasOpenActionMenu значение nullptr
```

<a id="sym-1043013"></a>

## FBlueprintEditor::OnSelectedNodesChangedImpl

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4184 · function

```
void FBlueprintEditor::OnSelectedNodesChangedImpl(const FGraphPanelSelectionSet & NewSelection)
```

AST · строки 4184–4215

```
4186 Если ( NewSelection.Num() > 0 )
4188   Вызывает SetUISelectionState(FBlueprintEditor::SelectionState_Graph)
4191 Объявляет — SKismetInspector::FShowDetailsOptions DetailsOptions;
4192 Записывает в DetailsOptions.bForceRefresh значение true
4193 Вызывает Inspector->ShowDetailsForObjects(NewSelection.Array(), DetailsOptions)
4195 Записывает в bSelectRegularNode значение false
4196 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(NewSelection); It; ++It)
4198   Объявляет — UEdGraphNode_Comment* SeqNode = Cast<UEdGraphNode_Comment>(*It);
4199   Если (!SeqNode)
4201     Записывает в bSelectRegularNode значение true
4202     Выходит из ближайшего цикла или switch — break;
4206 Если (bHideUnrelatedNodes && !bLockNodeFadeState)
4208   Вызывает ResetAllNodesUnrelatedStates()
4210   Если ( bSelectRegularNode )
4212     Вызывает HideUnrelatedNodes()
```

<a id="sym-1043014"></a>

## FBlueprintEditor::OnBlueprintChangedImpl

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4217 · function

```
void FBlueprintEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled)
```

AST · строки 4217–4237

```
4219 Если (InBlueprint)
4222   Вызывает InBlueprint->PostEditChange()
4225   Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(InBlueprint)
4228   Объявляет — ERefreshBlueprintEditorReason::Type Reason = bIsJustBeingCompiled ? ERefreshBlueprintEditorReason::BlueprintCompiled : ERefreshBlueprintEditorReason::UnknownReason;
4229   Вызывает RefreshEditors(Reason)
4232   Если (GetCurrentMode() == FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
4234     Вызывает SaveEditedObjectState()
```

<a id="sym-1043015"></a>

## FBlueprintEditor::OnBlueprintCompiled

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4239 · function

```
void FBlueprintEditor::OnBlueprintCompiled(UBlueprint * InBlueprint)
```

AST · строки 4239–4277

```
4241 Если ( InBlueprint )
4243   Объявляет — UUnrealEdEngine* EditorEngine = GUnrealEd;
4249   Если (ensure(EditorEngine != nullptr))
4252     Вызывает EditorEngine->ComponentVisManager.ClearActiveComponentVis()
4258   Объявляет — TArray<UEdGraph*> Graphs;
4259   Вызывает InBlueprint->GetAllGraphs(Graphs)
4260   Перебор — for (const UEdGraph* Graph : Graphs)
4262     Перебор — for (const UEdGraphNode* Node : Graph->Nodes)
4264       Если (Node)
4266         Объявляет — TSharedPtr<SGraphNode> Widget = Node->DEPRECATED_NodeWidget.Pin();
4267         Если (Widget.IsValid())
4269           Вызывает Widget->RefreshErrorInfo()
4276 Вызывает OnBlueprintChangedImpl( InBlueprint, true )
```

<a id="sym-1043016"></a>

## FBlueprintEditor::OnBlueprintUnloaded

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4279 · function

```
void FBlueprintEditor::OnBlueprintUnloaded(UBlueprint * InBlueprint)
```

AST · строки 4279–4290

```
4281 Перебор — for (UObject* EditingObj : GetEditingObjects())
4283   Если (Cast<UBlueprint>(EditingObj) == InBlueprint)
4286     Записывает в bPendingDeferredClose значение true
4287     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1043017"></a>

## FBlueprintEditor::Compile

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4292 · function

```
void FBlueprintEditor::Compile()
```

AST с фрагментами · строки 4292–4356

```
4294 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
4296 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
4297 Если (BlueprintObj)
4299   Объявляет — FMessageLog BlueprintLog("BlueprintLog");
4301   Объявляет — FFormatNamedArguments Arguments;
4302   Вызывает Arguments.Add(TEXT("BlueprintName"), FText::FromString(BlueprintObj->GetName()))
4303   Вызывает BlueprintLog.NewPage(FText::Format(LOCTEXT("CompilationPageLabel", "Compile {BlueprintName}"), Arguments))
4305   Объявляет — FCompilerResultsLog LogResults;
4306   Вызывает LogResults.SetSourcePath(BlueprintObj->GetPathName())
4307   Вызывает LogResults.BeginEvent(TEXT("Compile"))
4308   Объявляет — EBlueprintCompileOptions CompileOptions = EBlueprintCompileOptions::None;
4309   Если ( bSaveIntermediateBuildProducts )
4311     Обновляет CompileOptions операцией |= с EBlueprintCompileOptions::SaveIntermediateProducts
4314   Если (bIsReparentingBlueprint)
4316     Обновляет CompileOptions операцией |= с (EBlueprintCompileOptions::UseDeltaSerializationDuringReinstancing | EBlueprintCompileOptions::SkipNewVariableDefaultsDetection)
4321   Если (IsPlayInEditorActive())
4323     Обновляет CompileOptions операцией |= с EBlueprintCompileOptions::IncludeCDOInReferenceReplacement
4326   Вызывает FKismetEditorUtilities::CompileBlueprint(BlueprintObj, CompileOptions, &LogResults)
4328   Вызывает LogResults.EndEvent()
4330   Записывает в CachedNumWarnings значение LogResults.NumWarnings
4331   Записывает в CachedNumErrors значение LogResults.NumErrors
4333   Объявляет — const bool bForceMessageDisplay = (LogResults.NumWarnings > 0 || LogResults.NumErrors > 0) && !BlueprintObj->bIsRegeneratingOnLoad;
4334   Вызывает DumpMessagesToCompilerLog(LogResults.Messages, bForceMessageDisplay)
4336   Объявляет — UBlueprintEditorSettings const* BpEditorSettings = GetDefault<UBlueprintEditorSettings>();
4337   Если ((LogResults.NumErrors > 0) && BpEditorSettings->bJumpToNodeErrors)
4339     Если (UEdGraphNode* NodeWithError = BlueprintEditorImpl::FindNodeWithError(LogResults))
4341       Вызывает JumpToNode(NodeWithError, /*bRequestRename =*/false)
4345   Если (BlueprintObj->UpgradeNotesLog.IsValid())
4347     Вызывает CompilerResultsListing->AddMessages(BlueprintObj->UpgradeNotesLog->Messages)
4352   Вызывает AnalyticsTrackCompileEvent(BlueprintObj, LogResults.NumErrors, LogResults.NumWarnings)
4354   Вызывает RefreshInspector()
```

<a id="sym-1043018"></a>

## FBlueprintEditor::IsSaveOnCompileEnabled

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4358 · function

```
bool FBlueprintEditor::IsSaveOnCompileEnabled() const
```

AST · строки 4358–4364

```
4360 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
4361 Объявляет — bool const bIsLevelScript = (Cast<ULevelScriptBlueprint>(Blueprint) != nullptr);
4363 Возвращает !bIsLevelScript
```

<a id="sym-1043019"></a>

## FBlueprintEditor::Compile_OnClickWithReply

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4366 · function

```
FReply FBlueprintEditor::Compile_OnClickWithReply()
```

AST · строки 4366–4370

```
4368 Вызывает Compile()
4369 Возвращает FReply::Handled()
```

<a id="sym-1043020"></a>

## FBlueprintEditor::RefreshAllNodes_OnClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4372 · function

```
void FBlueprintEditor::RefreshAllNodes_OnClicked()
```

AST · строки 4372–4377

```
4374 Вызывает FBlueprintEditorUtils::RefreshAllNodes(GetBlueprintObj())
4375 Вызывает RefreshEditors()
4376 Вызывает Compile()
```

<a id="sym-1043021"></a>

## FBlueprintEditor::DeleteUnusedVariables_OnClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4379 · function

```
void FBlueprintEditor::DeleteUnusedVariables_OnClicked()
```

AST · строки 4379–4464

```
4381 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
4384 Объявляет — TArray<FProperty*> VariableProperties;
4385 Объявляет — bool bHasAtLeastOneVariableToCheck = UBlueprintEditorLibrary::GatherUnusedVariables(BlueprintObj, VariableProperties);
4387 Если (VariableProperties.Num() > 0)
4389   Объявляет — TSharedRef<SCheckBoxList> CheckBoxList = SNew(SCheckBoxList) .ItemHeaderLabel(LOCTEXT("DeleteUnusedVariablesDialog_VariableLabel", "Variable"));
4391   Перебор — for (FProperty* Variable : VariableProperties)
4393     Вызывает CheckBoxList->AddItem(FText::FromString(UEditorEngine::GetFriendlyName(Variable)), true)
4396   Объявляет — TSharedRef<SWidget> DialogContain = SNew(SVerticalBox) + SVerticalBox::Slot().Padding(10) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("VariableDialog_Message", "These variables are not used in the graph or in other blueprints' graphs.\nThey may be used in other places.\nYou may use 'Find in Blueprint' or the 'Asset Search' to find out if they are referenced elsewhere.")) .AutoWrapText(true) ] + SVerticalBox::Slot().FillHeight(0.8) [ CheckBoxList ];
4409   Объявляет — TSharedRef<SCustomDialog> CustomDialog = SNew(SCustomDialog) .Title(LOCTEXT("DeleteUnusedVariablesDialog_Title", "Delete Unused Variables")) .Icon(FAppStyle::Get().GetBrush("NotificationList.DefaultMessage")) .Content() [ DialogContain ] .Buttons( { SCustomDialog::FButton(LOCTEXT("DeleteUnusedVariablesDialog_ButtonDelete", "Delete")), SCustomDialog::FButton(LOCTEXT("DeleteUnusedVariablesDialog_ButtonCancel", "Cancel")) });
4422   Объявляет — int32 Result = CustomDialog->ShowModal();
4423   Если (Result == 0)
4425     Объявляет — TArray<FName> VariableNames;
4426     Объявляет — FString PropertyList;
4427     Вызывает VariableNames.Reserve(VariableProperties.Num())
4428     Цикл — for (int32 Index = 0; Index < VariableProperties.Num(); ++Index)
4430       Если (CheckBoxList->IsItemChecked(Index))
4432         Вызывает VariableNames.Add(VariableProperties[Index]->GetFName())
4433         Если (PropertyList.IsEmpty())
4435           Записывает в PropertyList значение UEditorEngine::GetFriendlyName(VariableProperties[Index])
4437         Иначе
4439           Обновляет PropertyList операцией += с FString::Printf(TEXT(", %s"), *UEditorEngine::GetFriendlyName(VariableProperties[Index]))
4444     Если (VariableNames.Num() > 0)
4446       Вызывает VariableProperties.Empty()
4447       Вызывает FBlueprintEditorUtils::BulkRemoveMemberVariables(BlueprintObj, VariableNames)
4448       Вызывает LogSimpleMessage(FText::Format(LOCTEXT("UnusedVariablesDeletedMessage", "The following variable(s) were deleted successfully: {0}."), FText::FromString(PropertyList)))
4450     Иначе
4452       Вызывает LogSimpleMessage(LOCTEXT("NoVariablesSelectedMessage", "No variables were selected for deletion."))
4456 Иначе
4456   Если (bHasAtLeastOneVariableToCheck)
4458     Вызывает LogSimpleMessage(LOCTEXT("AllVariablesInUseMessage", "All variables are currently in use."))
4460   Иначе
4462     Вызывает LogSimpleMessage(LOCTEXT("NoVariablesToSeeMessage", "No variables to check for."))
```

<a id="sym-1043022"></a>

## FBlueprintEditor::FindInBlueprints_OnClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4466 · function

```
void FBlueprintEditor::FindInBlueprints_OnClicked()
```

AST · строки 4466–4471

```
4468 Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
4470 Вызывает SummonSearchUI(false)
```

<a id="sym-1043023"></a>

## FBlueprintEditor::ClearAllBreakpoints

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4473 · function

```
void FBlueprintEditor::ClearAllBreakpoints()
```

AST · строки 4473–4476

```
4475 Вызывает FKismetDebugUtilities::ClearBreakpoints(GetBlueprintObj())
```

<a id="sym-1043024"></a>

## FBlueprintEditor::DisableAllBreakpoints

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4478 · function

```
void FBlueprintEditor::DisableAllBreakpoints()
```

AST · строки 4478–4486

```
4480 Вызывает FKismetDebugUtilities::ForeachBreakpoint(GetBlueprintObj(), [](FBlueprintBreakpoint& Breakpoint) { FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, false); } )
```

<a id="sym-1043025"></a>

## FBlueprintEditor::DisableAllBreakpoints::__anone448290e0c02

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4482 · function

```
FBlueprintEditor::DisableAllBreakpoints::__anone448290e0c02(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 4482–4484

```
4481 Захват лямбды — []
4483 Вызывает FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, false)
```

<a id="sym-1043026"></a>

## FBlueprintEditor::EnableAllBreakpoints

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4488 · function

```
void FBlueprintEditor::EnableAllBreakpoints()
```

AST · строки 4488–4496

```
4490 Вызывает FKismetDebugUtilities::ForeachBreakpoint(GetBlueprintObj(), [](FBlueprintBreakpoint& Breakpoint) { FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, true); } )
```

<a id="sym-1043027"></a>

## FBlueprintEditor::EnableAllBreakpoints::__anone448290e0d02

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4492 · function

```
FBlueprintEditor::EnableAllBreakpoints::__anone448290e0d02(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 4492–4494

```
4491 Захват лямбды — []
4493 Вызывает FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, true)
```

<a id="sym-1043028"></a>

## FBlueprintEditor::ClearAllWatches

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4498 · function

```
void FBlueprintEditor::ClearAllWatches()
```

AST · строки 4498–4501

```
4500 Вызывает FKismetDebugUtilities::ClearPinWatches(GetBlueprintObj())
```

<a id="sym-1043029"></a>

## FBlueprintEditor::OpenBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4503 · function

```
void FBlueprintEditor::OpenBlueprintDebugger()
```

AST · строки 4503–4508

```
4505 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FBlueprintEditorTabs::BlueprintDebuggerID)
4506 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::Get().LoadModuleChecked<FBlueprintEditorModule>(TEXT("Kismet"));
4507 Вызывает BlueprintEditorModule.GetBlueprintDebugger()->SetDebuggedBlueprint(GetBlueprintObj())
```

<a id="sym-1043030"></a>

## FBlueprintEditor::CanOpenBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4510 · function

```
bool FBlueprintEditor::CanOpenBlueprintDebugger() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4510–4514

```
4513 Возвращает true
```

<a id="sym-1043031"></a>

## FBlueprintEditor::HasAnyBreakpoints

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4516 · function

```
bool FBlueprintEditor::HasAnyBreakpoints() const
```

AST · строки 4516–4524

```
4518 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
4519 Если (!Blueprint)
4521   Возвращает false
4523 Возвращает FKismetDebugUtilities::BlueprintHasBreakpoints(Blueprint)
```

<a id="sym-1043032"></a>

## FBlueprintEditor::HasAnyEnabledBreakpoints

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4526 · function

```
bool FBlueprintEditor::HasAnyEnabledBreakpoints() const
```

AST · строки 4526–4537

```
4528 Если (!IsEditingSingleBlueprint())
4528   Возвращает false
4530 Возвращает FKismetDebugUtilities::FindBreakpointByPredicate( GetBlueprintObj(), [](const FBlueprintBreakpoint& Breakpoint) { return Breakpoint.IsEnabledByUser(); } ) != nullptr
```

<a id="sym-1043033"></a>

## FBlueprintEditor::HasAnyEnabledBreakpoints::__anone448290e0e02

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4533 · function

```
FBlueprintEditor::HasAnyEnabledBreakpoints::__anone448290e0e02(const FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 4533–4535

```
4532 Захват лямбды — []
4534 Возвращает Breakpoint.IsEnabledByUser()
```

<a id="sym-1043034"></a>

## FBlueprintEditor::HasAnyDisabledBreakpoints

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4539 · function

```
bool FBlueprintEditor::HasAnyDisabledBreakpoints() const
```

AST · строки 4539–4550

```
4541 Если (!IsEditingSingleBlueprint())
4541   Возвращает false
4543 Возвращает FKismetDebugUtilities::FindBreakpointByPredicate( GetBlueprintObj(), [](const FBlueprintBreakpoint& Breakpoint) { return !Breakpoint.IsEnabledByUser(); } ) != nullptr
```

<a id="sym-1043035"></a>

## FBlueprintEditor::HasAnyDisabledBreakpoints::__anone448290e0f02

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4546 · function

```
FBlueprintEditor::HasAnyDisabledBreakpoints::__anone448290e0f02(const FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 4546–4548

```
4545 Захват лямбды — []
4547 Возвращает !Breakpoint.IsEnabledByUser()
```

<a id="sym-1043036"></a>

## FBlueprintEditor::HasAnyWatches

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4552 · function

```
bool FBlueprintEditor::HasAnyWatches() const
```

AST · строки 4552–4556

```
4554 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
4554 Операция — ;
4555 Возвращает Blueprint && FKismetDebugUtilities::BlueprintHasPinWatches(Blueprint)
```

<a id="sym-1043037"></a>

## FBlueprintEditor::JumpToHyperlink

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4559 · function

```
void FBlueprintEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename)
```

AST · строки 4559–4684

```
4561 Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
4563 Если (const UEdGraphNode* Node = Cast<const UEdGraphNode>(ObjectReference))
4565   Если (bRequestRename)
4567     Вызывает IsNodeTitleVisible(Node, bRequestRename)
4569   Иначе
4571     Вызывает JumpToNode(Node, false)
4574 Иначе
4574   Если (const UEdGraph* Graph = Cast<const UEdGraph>(ObjectReference))
4577     Объявляет — FDocumentTracker::EOpenDocumentCause OpenMode = FDocumentTracker::OpenNewDocument;
4578     Если ((Graph->GetSchema()->GetGraphType(Graph) == GT_Ubergraph) || Cast<UK2Node>(Graph->GetOuter()) || Cast<UEdGraph>(Graph->GetOuter()))
4581       Записывает в OpenMode значение FDocumentTracker::NavigatingCurrentDocument
4583     Иначе
4587       Цикл — for (UObject* WalkPtr = const_cast<UEdGraph*>(Graph); WalkPtr != nullptr; WalkPtr = WalkPtr->GetOuter())
4589         Объявляет — TArray< TSharedPtr<SDockTab> > TabResults;
4590         Если (FindOpenTabsContainingDocument(WalkPtr, /*out*/ TabResults))
4593           Объявляет — bool bIsActive = false;
4594           Перебор — for (TSharedPtr<SDockTab> Tab : TabResults)
4596             Если (Tab->IsActive())
4598               Записывает в bIsActive значение true
4599               Выходит из ближайшего цикла или switch — break;
4603           Если (bIsActive)
4605             Записывает в OpenMode значение FDocumentTracker::NavigatingCurrentDocument
4606             Выходит из ближайшего цикла или switch — break;
4613     Объявляет — const bool bIsShiftPressed = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
4614     Если (bIsShiftPressed)
4616       Записывает в OpenMode значение FDocumentTracker::ForceOpenNewDocument
4620     Вызывает OpenDocument(Graph, OpenMode)
4622   Иначе
4622     Если (const AActor* ReferencedActor = Cast<const AActor>(ObjectReference))
4626       Объявляет — bool bInOpenWorld = false;
4627       Объявляет — const TIndirectArray<FWorldContext>& WorldContextList = GEditor->GetWorldContexts();
4628       Объявляет — const UWorld* ReferencedActorOwningWorld = ReferencedActor->GetWorld();
4629       Перебор — for (const FWorldContext& WorldContext : WorldContextList)
4631         Если (WorldContext.World() == ReferencedActorOwningWorld)
4633           Записывает в bInOpenWorld значение true
4634           Выходит из ближайшего цикла или switch — break;
4639       Вызывает GEditor->SelectNone(false, false)
4641       Если (bInOpenWorld)
4644         Вызывает GEditor->SelectActor(const_cast<AActor*>(ReferencedActor), true, true, true)
4647         Вызывает GUnrealEd->Exec(ReferencedActor->GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))
4650     Иначе
4650       Если (const UFunction* Function = Cast<const UFunction>(ObjectReference))
4652         Объявляет — UBlueprint* BP = GetBlueprintObj();
4653         Если (BP)
4655           Если (UEdGraph* FunctionGraph = FBlueprintEditorUtils::FindScopeGraph(BP, Function))
4657             Вызывает OpenDocument(FunctionGraph, FDocumentTracker::OpenNewDocument)
4661       Иначе
4661         Если (const UBlueprintGeneratedClass* Class = Cast<const UBlueprintGeneratedClass>(ObjectReference))
4663           Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Class->ClassGeneratedBy)
4665         Иначе
4665           Если (const UTimelineTemplate* Timeline = Cast<const UTimelineTemplate>(ObjectReference))
4667             Вызывает OpenDocument(Timeline, FDocumentTracker::OpenNewDocument)
4669           Иначе
4669             Если ((ObjectReference != nullptr) && ObjectReference->IsAsset())
4671               Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(const_cast<UObject*>(ObjectReference))
4673             Иначе
4675               Вызывает UE_LOGF(LogBlueprint, Warning, "Unknown type of hyperlinked object (%ls), cannot focus it", *GetNameSafe(ObjectReference))
4679 Объявляет — const FText ExceptionMessage = FKismetDebugUtilities::GetAndClearLastExceptionMessage();
4680 Если (!ExceptionMessage.IsEmpty())
4682   Вызывает LogSimpleMessage( ExceptionMessage )
```

<a id="sym-1043038"></a>

## FBlueprintEditor::JumpToPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4686 · function

```
void FBlueprintEditor::JumpToPin(const UEdGraphPin * Pin)
```

AST · строки 4686–4697

```
4688 Если (!Pin->IsPendingKill())
4691   Объявляет — TSharedPtr<SGraphEditor> GraphEditor = OpenGraphAndBringToFront(Pin->GetOwningNode()->GetGraph());
4692   Если (GraphEditor.IsValid())
4694     Вызывает GraphEditor->JumpToPin(Pin)
```

<a id="sym-1043039"></a>

## FBlueprintEditor::AddReferencedObjects

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4699 · function

```
void FBlueprintEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 4699–4719

```
4701 Если (GetObjectsCurrentlyBeingEdited()->Num() > 0)
4703   Вызывает Collector.AddReferencedObjects(GetEditingObjectPtrs())
4706 Вызывает Collector.AddReferencedObjects(StandardLibraries)
4708 Вызывает UserDefinedEnumerators.Remove(TWeakObjectPtr<UUserDefinedEnum>())
4709 Перебор — for (TWeakObjectPtr<UUserDefinedEnum>& ObjectPtr : UserDefinedEnumerators)
4711   Вызывает Collector.AddReferencedObject(ObjectPtr)
4714 Вызывает UserDefinedStructures.Remove(TWeakObjectPtr<UUserDefinedStruct>())
4715 Перебор — for (TWeakObjectPtr<UUserDefinedStruct>& ObjectPtr : UserDefinedStructures)
4717   Вызывает Collector.AddReferencedObject(ObjectPtr)
```

<a id="sym-1043040"></a>

## FBlueprintEditor::GetReferencerName

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4721 · function

```
FString FBlueprintEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBlueprintEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4721–4724

```
4723 Возвращает TEXT("FBlueprintEditor")
```

<a id="sym-1043041"></a>

## FBlueprintEditor::IsNodeTitleVisible

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4726 · function

```
bool FBlueprintEditor::IsNodeTitleVisible(const UEdGraphNode * Node,bool bRequestRename)
```

AST · строки 4726–4748

```
4728 Объявляет — TSharedPtr<SGraphEditor> GraphEditor;
4729 Если (bRequestRename)
4732   Объявляет — TSharedPtr<SDockTab> ActiveTab = DocumentManager->GetActiveTab();
4733   Вызывает check(ActiveTab.IsValid())
4734   Записывает в GraphEditor значение StaticCastSharedRef<SGraphEditor>(ActiveTab->GetContent())
4736 Иначе
4739   Записывает в GraphEditor значение OpenGraphAndBringToFront(Node->GetGraph())
4742 Объявляет — bool bVisible = false;
4743 Если (GraphEditor.IsValid())
4745   Записывает в bVisible значение GraphEditor->IsNodeTitleVisible(Node, bRequestRename)
4747 Возвращает bVisible
```

<a id="sym-1043042"></a>

## FBlueprintEditor::JumpToNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4750 · function

```
void FBlueprintEditor::JumpToNode(const UEdGraphNode * Node,bool bRequestRename)
```

AST · строки 4750–4774

```
4752 Объявляет — TSharedPtr<SGraphEditor> GraphEditor;
4753 Если (bRequestRename)
4756   Объявляет — TSharedPtr<SDockTab> ActiveTab = DocumentManager->GetActiveTab();
4757   Вызывает check(ActiveTab.IsValid())
4758   Записывает в GraphEditor значение StaticCastSharedRef<SGraphEditor>(ActiveTab->GetContent())
4760 Иначе
4763   Если (FBlueprintEditorUtils::FindBlueprintForNode(Node) != nullptr)
4766     Записывает в GraphEditor значение OpenGraphAndBringToFront(Node->GetGraph())
4770 Если (GraphEditor.IsValid())
4772   Вызывает GraphEditor->JumpToNode(Node, bRequestRename)
```

<a id="sym-1043043"></a>

## FBlueprintEditor::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4776 · function

```
UBlueprint * FBlueprintEditor::GetBlueprintObj() const
```

AST · строки 4776–4779

```
4778 Возвращает GetEditingObjects().Num() == 1 ? Cast<UBlueprint>(GetEditingObjects()[0]) : nullptr
```

<a id="sym-1043044"></a>

## FBlueprintEditor::IsEditingSingleBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4781 · function

```
bool FBlueprintEditor::IsEditingSingleBlueprint() const
```

AST · строки 4781–4784

```
4783 Возвращает GetBlueprintObj() != nullptr
```

<a id="sym-1043045"></a>

## FBlueprintEditor::GetDocumentationLink

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4786 · function

```
FString FBlueprintEditor::GetDocumentationLink() const
```

AST · строки 4786–4803

```
4788 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
4789 Если (Blueprint)
4792   Если (Blueprint->BlueprintType == BPTYPE_MacroLibrary)
4794     Возвращает TEXT("Engine/Blueprints/UserGuide/Types/MacroLibrary")
4796   Иначе
4796     Если (Blueprint->BlueprintType == BPTYPE_Interface)
4798       Возвращает TEXT("Engine/Blueprints/UserGuide/Types/Interface")
4802 Возвращает FString(TEXT("Engine/Blueprints"))
```

<a id="sym-1043046"></a>

## FBlueprintEditor::CanAccessComponentsMode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4806 · function

```
bool FBlueprintEditor::CanAccessComponentsMode() const
```

AST · строки 4806–4818

```
4808 Объявляет — bool bCanAccess = false;
4811 Если (IsEditingSingleBlueprint())
4813   Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
4814   Записывает в bCanAccess значение FBlueprintEditorUtils::DoesSupportComponents(Blueprint)
4817 Возвращает bCanAccess
```

<a id="sym-1043047"></a>

## FBlueprintEditor::IsEditorClosing

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4820 · function

```
bool FBlueprintEditor::IsEditorClosing() const
```

AST · строки 4820–4823

```
4822 Возвращает bEditorMarkedAsClosed
```

<a id="sym-1043048"></a>

## FBlueprintEditor::RegisterToolbarTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4825 · function

```
void FBlueprintEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 4825–4828

```
4827 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-1043049"></a>

## FBlueprintEditor::LogSimpleMessage

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4830 · function

```
void FBlueprintEditor::LogSimpleMessage(const FText & MessageText)
```

AST · строки 4830–4840

```
4832 Объявляет — FNotificationInfo Info( MessageText );
4833 Записывает в Info.ExpireDuration значение 3.0f
4834 Записывает в Info.bUseLargeFont значение false
4835 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
4836 Если ( Notification.IsValid() )
4838   Вызывает Notification->SetCompletionState( SNotificationItem::CS_Fail )
```

<a id="sym-1043050"></a>

## FBlueprintEditor::DumpMessagesToCompilerLog

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4842 · function

```
void FBlueprintEditor::DumpMessagesToCompilerLog(const TArray<TSharedRef<FTokenizedMessage>> & Messages,bool bForceMessageDisplay)
```

AST · строки 4842–4853

```
4844 Вызывает CompilerResultsListing->ClearMessages()
4847 Вызывает CompilerResultsListing->AddMessages(Messages, false)
4849 Если (!bEditorMarkedAsClosed && bForceMessageDisplay && GetCurrentMode() == FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
4851   Вызывает TabManager->TryInvokeTab(FBlueprintEditorTabs::CompilerResultsID)
```

<a id="sym-1043051"></a>

## FBlueprintEditor::DoPromoteToVariable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4855 · function

```
void FBlueprintEditor::DoPromoteToVariable(UBlueprint * InBlueprint,UEdGraphPin * InTargetPin,bool bInToMemberVariable,const FVector2D * InOptionalLocation)
```

AST · строки 4855–4863

```
4857 Объявляет — TOptional<FVector2f> Location;
4858 Если (InOptionalLocation)
4860   Записывает в Location значение UE::Slate::CastToVector2f(*InOptionalLocation)
4862 Вызывает DoPromoteToVariable2f(InBlueprint, InTargetPin, bInToMemberVariable, Location)
```

<a id="sym-1043052"></a>

## FBlueprintEditor::DoPromoteToVariable2f

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4865 · function

```
void FBlueprintEditor::DoPromoteToVariable2f(UBlueprint * InBlueprint,UEdGraphPin * InTargetPin,bool bInToMemberVariable,TOptional<FVector2f> InOptionalLocation)
```

AST · строки 4865–5026

```
4867 Объявляет — FName PinName = InTargetPin->PinName;
4868 Объявляет — UEdGraphNode* PinNode = InTargetPin->GetOwningNode();
4869 Вызывает check(PinNode)
4870 Объявляет — UEdGraph* GraphObj = PinNode->GetGraph();
4871 Вызывает check(GraphObj)
4874 Объявляет — UEdGraph* FunctionGraph = nullptr;
4876 Объявляет — const FScopedTransaction Transaction( bInToMemberVariable? LOCTEXT("PromoteToVariable", "Promote To Variable") : LOCTEXT("PromoteToLocalVariable", "Promote to Local Variable") );
4877 Вызывает InBlueprint->Modify()
4878 Вызывает GraphObj->Modify()
4880 Объявляет — FName VarName;
4881 Объявляет — bool bWasSuccessful = false;
4882 Объявляет — FEdGraphPinType NewPinType = InTargetPin->PinType;
4883 Записывает в NewPinType.bIsConst значение false
4884 Записывает в NewPinType.bIsReference значение false
4885 Записывает в NewPinType.bIsWeakPointer значение false
4886 Если (bInToMemberVariable)
4888   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4889     Объявляет — static const FName NAME_UIMin(TEXT("UIMin"));
4890     Объявляет — static const FName NAME_UIMax(TEXT("UIMax"));
4891     Объявляет — static const FName NAME_ClampMin(TEXT("ClampMin"));
4892     Объявляет — static const FName NAME_ClampMax(TEXT("ClampMax"));
4894     Объявляет — FString Meta_UIMin;
4895     Объявляет — FString Meta_UIMax;
4896     Объявляет — FString Meta_ClampMin;
4897     Объявляет — FString Meta_ClampMax;
4899     Если (const UEdGraphSchema* Schema = InTargetPin->GetSchema())
4902       Объявляет — FString IdealVarName = FText::TrimPrecedingAndTrailing(Schema->GetPinDisplayName(InTargetPin)).ToString();
4905       Если (IdealVarName == TEXT("Return Value"))
4907         Вызывает IdealVarName.Empty()
4911       Если (const UK2Node* K2Node = Cast<UK2Node>(InTargetPin->GetOwningNode()))
4913         Если (K2Node->ShouldDrawCompact())
4915           Вызывает IdealVarName.Empty()
4920       Если (!IdealVarName.IsEmpty())
4922         Объявляет — TSharedPtr<FKismetNameValidator> NameValidator = MakeShareable(new FKismetNameValidator(GetBlueprintObj(), NAME_None));
4923         Если (NameValidator->IsValid(IdealVarName) == EValidatorResult::Ok)
4925           Записывает в VarName значение FName(*IdealVarName)
4927         Иначе
4929           Записывает в VarName значение FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), IdealVarName)
4932         Если (UEdGraphNode* Node = InTargetPin->GetOwningNode())
4935           Записывает в Meta_UIMin значение Node->GetPinMetaData(InTargetPin->PinName, NAME_UIMin)
4936           Записывает в Meta_UIMax значение Node->GetPinMetaData(InTargetPin->PinName, NAME_UIMax)
4937           Записывает в Meta_ClampMin значение Node->GetPinMetaData(InTargetPin->PinName, NAME_ClampMin)
4938           Записывает в Meta_ClampMax значение Node->GetPinMetaData(InTargetPin->PinName, NAME_ClampMax)
4944   Если (VarName == NAME_None)
4946     Записывает в VarName значение FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("NewVar"))
4948   Записывает в bWasSuccessful значение FBlueprintEditorUtils::AddMemberVariable( GetBlueprintObj(), VarName, NewPinType, InTargetPin->GetDefaultAsString() )
4950   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4951     Если (bWasSuccessful)
4953       Если (!Meta_UIMin.IsEmpty())
4955         Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, nullptr, NAME_UIMin, Meta_UIMin)
4957       Если (!Meta_UIMax.IsEmpty())
4959         Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, nullptr, NAME_UIMax, Meta_UIMax)
4961       Если (!Meta_ClampMin.IsEmpty())
4963         Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, nullptr, NAME_ClampMin, Meta_ClampMin)
4965       Если (!Meta_ClampMax.IsEmpty())
4967         Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, nullptr, NAME_ClampMax, Meta_ClampMax)
4972 Иначе
4974   Вызывает ensure(FBlueprintEditorUtils::DoesSupportLocalVariables(GraphObj))
4975   Записывает в VarName значение FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("NewLocalVar"))
4976   Записывает в FunctionGraph значение FBlueprintEditorUtils::GetTopLevelGraph(GraphObj)
4977   Записывает в bWasSuccessful значение FBlueprintEditorUtils::AddLocalVariable( GetBlueprintObj(), FunctionGraph, VarName, NewPinType, InTargetPin->GetDefaultAsString() )
4980 Если (bWasSuccessful)
4983   Записывает в InTargetPin значение PinNode->FindPinChecked(PinName)
4986   Объявляет — FEdGraphSchemaAction_K2NewNode NodeInfo;
4989   Объявляет — UK2Node_Variable* TemplateNode = nullptr;
4990   Если (InTargetPin->Direction == EGPD_Input)
4992     Записывает в TemplateNode значение NewObject<UK2Node_VariableGet>()
4994   Иначе
4996     Записывает в TemplateNode значение NewObject<UK2Node_VariableSet>()
4999   Если (bInToMemberVariable)
5001     Вызывает TemplateNode->VariableReference.SetSelfMember(VarName)
5003   Иначе
5005     Вызывает TemplateNode->VariableReference.SetLocalMember(VarName, FunctionGraph->GetName(), FBlueprintEditorUtils::FindLocalVariableGuidByName(InBlueprint, FunctionGraph, VarName))
5007   Записывает в NodeInfo.NodeTemplate значение TemplateNode
5010   Объявляет — FVector2f NewNodePos;
5012   Если (InOptionalLocation.IsSet())
5014     Записывает в NewNodePos значение InOptionalLocation.GetValue()
5016   Иначе
5018     Записывает в NewNodePos.X значение (InTargetPin->Direction == EGPD_Input) ? PinNode->NodePosX - 200 : PinNode->NodePosX + 400
5019     Записывает в NewNodePos.Y значение PinNode->NodePosY
5022   Вызывает NodeInfo.PerformAction(GraphObj, InTargetPin, NewNodePos, false)
5024   Вызывает RenameNewlyAddedAction(VarName)
```

<a id="sym-1043053"></a>

## FBlueprintEditor::OnPromoteToVariable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5028 · function

```
void FBlueprintEditor::OnPromoteToVariable(bool bInToMemberVariable)
```

AST · строки 5028–5041

```
5030 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5031 Если (FocusedGraphEd.IsValid())
5033   Объявляет — UEdGraphPin* TargetPin = FocusedGraphEd->GetGraphPinForMenu();
5035   Вызывает check(IsEditingSingleBlueprint())
5036   Вызывает check(GetBlueprintObj()->SkeletonGeneratedClass)
5037   Вызывает check(TargetPin)
5039   Вызывает DoPromoteToVariable2f( GetBlueprintObj(), TargetPin, bInToMemberVariable )
```

<a id="sym-1043054"></a>

## FBlueprintEditor::CanPromoteToVariable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5043 · function

```
bool FBlueprintEditor::CanPromoteToVariable(bool bInToMemberVariable) const
```

AST · строки 5043–5061

```
5045 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5047 Объявляет — bool bCanPromote = false;
5048 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5049 Если (FocusedGraphEd.IsValid())
5051   Если (UEdGraphPin* Pin = FocusedGraphEd->GetGraphPinForMenu())
5053     Если (!Pin->bOrphanedPin && (bInToMemberVariable || FBlueprintEditorUtils::DoesSupportLocalVariables(FocusedGraphEd->GetCurrentGraph())))
5055       Записывает в bCanPromote значение K2Schema->CanPromotePinToVariable(*Pin, bInToMemberVariable)
5060 Возвращает bCanPromote
```

<a id="sym-1043055"></a>

## FBlueprintEditor::OnSplitStructPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5063 · function

```
void FBlueprintEditor::OnSplitStructPin()
```

AST · строки 5063–5079

```
5065 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5066 Если (FocusedGraphEd.IsValid())
5068   Объявляет — UEdGraphPin* TargetPin = FocusedGraphEd->GetGraphPinForMenu();
5070   Вызывает check(IsEditingSingleBlueprint())
5071   Вызывает check(GetBlueprintObj()->SkeletonGeneratedClass)
5072   Вызывает check(TargetPin)
5074   Объявляет — const FScopedTransaction Transaction( LOCTEXT("SplitStructPin", "Split Struct Pin") );
5076   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5077   Вызывает K2Schema->SplitPin(TargetPin)
```

<a id="sym-1043056"></a>

## FBlueprintEditor::CanSplitStructPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5081 · function

```
bool FBlueprintEditor::CanSplitStructPin() const
```

AST · строки 5081–5096

```
5083 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5085 Объявляет — bool bCanSplit = false;
5086 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5087 Если (FocusedGraphEd.IsValid())
5089   Если (UEdGraphPin* Pin = FocusedGraphEd->GetGraphPinForMenu())
5091     Записывает в bCanSplit значение K2Schema->CanSplitStructPin(*Pin)
5095 Возвращает bCanSplit
```

<a id="sym-1043057"></a>

## FBlueprintEditor::OnRecombineStructPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5098 · function

```
void FBlueprintEditor::OnRecombineStructPin()
```

AST · строки 5098–5114

```
5100 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5101 Если (FocusedGraphEd.IsValid())
5103   Объявляет — UEdGraphPin* TargetPin = FocusedGraphEd->GetGraphPinForMenu();
5105   Вызывает check(IsEditingSingleBlueprint())
5106   Вызывает check(GetBlueprintObj()->SkeletonGeneratedClass)
5107   Вызывает check(TargetPin)
5109   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RecombineStructPin", "Recombine Struct Pin") );
5111   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5112   Вызывает K2Schema->RecombinePin(TargetPin)
```

<a id="sym-1043058"></a>

## FBlueprintEditor::CanRecombineStructPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5116 · function

```
bool FBlueprintEditor::CanRecombineStructPin() const
```

AST · строки 5116–5131

```
5118 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5120 Объявляет — bool bCanRecombine = false;
5121 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5122 Если (FocusedGraphEd.IsValid())
5124   Если (UEdGraphPin* Pin = FocusedGraphEd->GetGraphPinForMenu())
5126     Записывает в bCanRecombine значение K2Schema->CanRecombineStructPin(*Pin)
5130 Возвращает bCanRecombine
```

<a id="sym-1043059"></a>

## FBlueprintEditor::OnAddExecutionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5133 · function

```
void FBlueprintEditor::OnAddExecutionPin()
```

AST · строки 5133–5169

```
5135 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5138 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
5140   Объявляет — UK2Node_ExecutionSequence* SeqNode = Cast<UK2Node_ExecutionSequence>(*It);
5141   Если (SeqNode != nullptr)
5143     Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddExecutionPin", "Add Execution Pin") );
5144     Вызывает SeqNode->Modify()
5146     Вызывает SeqNode->AddInputPin()
5148     Объявляет — const UEdGraphSchema* Schema = SeqNode->GetSchema();
5149     Вызывает Schema->ReconstructNode(*SeqNode)
5151   Иначе
5151     Если (UK2Node_Switch* SwitchNode = Cast<UK2Node_Switch>(*It))
5153       Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddExecutionPin", "Add Execution Pin") );
5154       Вызывает SwitchNode->Modify()
5156       Вызывает SwitchNode->AddPinToSwitchNode()
5158       Объявляет — const UEdGraphSchema* Schema = SwitchNode->GetSchema();
5159       Вызывает Schema->ReconstructNode(*SwitchNode)
5164 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5165 Если (FocusedGraphEd.IsValid())
5167   Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1043060"></a>

## FBlueprintEditor::CanAddExecutionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5171 · function

```
bool FBlueprintEditor::CanAddExecutionPin() const
```

AST · строки 5171–5188

```
5173 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5176 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
5178   Если (UK2Node_ExecutionSequence* AddPinNode = Cast<UK2Node_ExecutionSequence>(*It))
5180     Если (!AddPinNode->CanAddPin())
5182       Возвращает false
5187 Возвращает true
```

<a id="sym-1043061"></a>

## FBlueprintEditor::OnInsertExecutionPinBefore

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5190 · function

```
void FBlueprintEditor::OnInsertExecutionPinBefore()
```

Передаёт управление OnInsertExecutionPin с аргументами EPinInsertPosition::Before. Сам вызов записан как отдельная инструкция.

AST · строки 5190–5193

```
5192 Вызывает OnInsertExecutionPin(EPinInsertPosition::Before)
```

<a id="sym-1043062"></a>

## FBlueprintEditor::OnInsertExecutionPinAfter

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5195 · function

```
void FBlueprintEditor::OnInsertExecutionPinAfter()
```

Передаёт управление OnInsertExecutionPin с аргументами EPinInsertPosition::After. Сам вызов записан как отдельная инструкция.

AST · строки 5195–5198

```
5197 Вызывает OnInsertExecutionPin(EPinInsertPosition::After)
```

<a id="sym-1043063"></a>

## FBlueprintEditor::OnInsertExecutionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5200 · function

```
void FBlueprintEditor::OnInsertExecutionPin(EPinInsertPosition Position)
```

AST · строки 5200–5227

```
5202 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5203 Если (FocusedGraphEd.IsValid())
5205   Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertExecutionPinBefore", "Insert Execution Pin Before"));
5207   Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu();
5208   Если (SelectedPin)
5210     Объявляет — UEdGraphNode* OwningNode = SelectedPin->GetOwningNode();
5212     Если (OwningNode)
5214       Если (UK2Node_ExecutionSequence* SeqNode = Cast<UK2Node_ExecutionSequence>(OwningNode))
5216         Вызывает SeqNode->InsertPinIntoExecutionNode(SelectedPin, Position)
5217         Вызывает FocusedGraphEd->RefreshNode(*OwningNode)
5219         Если (UBlueprint* BP = SeqNode->GetBlueprint())
5221           Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
```

<a id="sym-1043064"></a>

## FBlueprintEditor::CanInsertExecutionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5229 · function

```
bool FBlueprintEditor::CanInsertExecutionPin() const
```

AST · строки 5229–5245

```
5231 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5232 Если (FocusedGraphEd.IsValid())
5234   Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu();
5235   Если (SelectedPin)
5237     Если (UK2Node_ExecutionSequence* ExecutionSequence = Cast<UK2Node_ExecutionSequence>(SelectedPin->GetOwningNode()))
5239       Возвращает ExecutionSequence->CanAddPin()
5244 Возвращает false
```

<a id="sym-1043065"></a>

## FBlueprintEditor::OnRemoveExecutionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5247 · function

```
void FBlueprintEditor::OnRemoveExecutionPin()
```

AST · строки 5247–5276

```
5249 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5250 Если (FocusedGraphEd.IsValid())
5252   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveExecutionPin", "Remove Execution Pin") );
5254   Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu();
5255   Объявляет — UEdGraphNode* OwningNode = SelectedPin->GetOwningNode();
5257   Вызывает OwningNode->Modify()
5258   Вызывает SelectedPin->Modify()
5260   Если (UK2Node_ExecutionSequence* SeqNode = Cast<UK2Node_ExecutionSequence>(OwningNode))
5262     Вызывает SeqNode->RemovePinFromExecutionNode(SelectedPin)
5264   Иначе
5264     Если (UK2Node_Switch* SwitchNode = Cast<UK2Node_Switch>(OwningNode))
5266       Вызывает SwitchNode->RemovePinFromSwitchNode(SelectedPin)
5270   Вызывает FocusedGraphEd->NotifyGraphChanged()
5272   Объявляет — UEdGraph* CurrentGraph = FocusedGraphEd->GetCurrentGraph();
5273   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(CurrentGraph);
5274   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1043066"></a>

## FBlueprintEditor::CanRemoveExecutionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5278 · function

```
bool FBlueprintEditor::CanRemoveExecutionPin() const
```

AST · строки 5278–5298

```
5280 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5281 Если (FocusedGraphEd.IsValid())
5283   Если (UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu())
5285     Объявляет — UEdGraphNode* OwningNode = SelectedPin->GetOwningNode();
5287     Если (UK2Node_ExecutionSequence* SeqNode = Cast<UK2Node_ExecutionSequence>(OwningNode))
5289       Возвращает SeqNode->CanRemoveExecutionPin()
5291     Иначе
5291       Если (UK2Node_Switch* SwitchNode = Cast<UK2Node_Switch>(OwningNode))
5293         Возвращает SwitchNode->CanRemoveExecutionPin(SelectedPin)
5297 Возвращает false
```

<a id="sym-1043067"></a>

## FBlueprintEditor::OnRemoveThisStructVarPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5300 · function

```
void FBlueprintEditor::OnRemoveThisStructVarPin()
```

AST · строки 5300–5319

```
5302 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5303 Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd.IsValid() ? FocusedGraphEd->GetGraphPinForMenu() : nullptr;
5304 Объявляет — UEdGraphNode* OwningNode = SelectedPin ? SelectedPin->GetOwningNodeUnchecked() : nullptr;
5305 Если (UK2Node_SetFieldsInStruct* SetFilestInStructNode = Cast<UK2Node_SetFieldsInStruct>(OwningNode))
5307   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveThisStructVarPin", "Remove Struct Var Pin"));
5308   Вызывает SetFilestInStructNode->Modify()
5309   Вызывает SelectedPin->Modify()
5310   Вызывает SetFilestInStructNode->RemoveFieldPins(SelectedPin, UK2Node_SetFieldsInStruct::EPinsToRemove::GivenPin)
5313   Вызывает FocusedGraphEd->NotifyGraphChanged()
5315   Объявляет — UEdGraph* CurrentGraph = FocusedGraphEd->GetCurrentGraph();
5316   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(CurrentGraph);
5317   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1043068"></a>

## FBlueprintEditor::CanRemoveThisStructVarPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5321 · function

```
bool FBlueprintEditor::CanRemoveThisStructVarPin() const
```

AST · строки 5321–5326

```
5323 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5324 Объявляет — const UEdGraphPin* SelectedPin = FocusedGraphEd.IsValid() ? FocusedGraphEd->GetGraphPinForMenu() : nullptr;
5325 Возвращает UK2Node_SetFieldsInStruct::ShowCustomPinActions(SelectedPin, false)
```

<a id="sym-1043069"></a>

## FBlueprintEditor::OnRemoveOtherStructVarPins

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5328 · function

```
void FBlueprintEditor::OnRemoveOtherStructVarPins()
```

AST · строки 5328–5347

```
5330 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5331 Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd.IsValid() ? FocusedGraphEd->GetGraphPinForMenu() : nullptr;
5332 Объявляет — UEdGraphNode* OwningNode = SelectedPin ? SelectedPin->GetOwningNodeUnchecked() : nullptr;
5333 Если (UK2Node_SetFieldsInStruct* SetFilestInStructNode = Cast<UK2Node_SetFieldsInStruct>(OwningNode))
5335   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveOtherStructVarPins", "Remove Other Struct Var Pins"));
5336   Вызывает SetFilestInStructNode->Modify()
5337   Вызывает SelectedPin->Modify()
5338   Вызывает SetFilestInStructNode->RemoveFieldPins(SelectedPin, UK2Node_SetFieldsInStruct::EPinsToRemove::AllOtherPins)
5341   Вызывает FocusedGraphEd->NotifyGraphChanged()
5343   Объявляет — UEdGraph* CurrentGraph = FocusedGraphEd->GetCurrentGraph();
5344   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(CurrentGraph);
5345   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1043070"></a>

## FBlueprintEditor::CanRemoveOtherStructVarPins

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5349 · function

```
bool FBlueprintEditor::CanRemoveOtherStructVarPins() const
```

AST · строки 5349–5354

```
5351 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5352 Объявляет — const UEdGraphPin* SelectedPin = FocusedGraphEd.IsValid() ? FocusedGraphEd->GetGraphPinForMenu() : nullptr;
5353 Возвращает UK2Node_SetFieldsInStruct::ShowCustomPinActions(SelectedPin, false)
```

<a id="sym-1043071"></a>

## FBlueprintEditor::OnRestoreAllStructVarPins

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5356 · function

```
void FBlueprintEditor::OnRestoreAllStructVarPins()
```

AST · строки 5356–5380

```
5358 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5359 Объявляет — FGraphPanelSelectionSet::TConstIterator It(SelectedNodes);
5360 Объявляет — UK2Node_SetFieldsInStruct* Node = (!!It) ? Cast<UK2Node_SetFieldsInStruct>(*It) : nullptr;
5361 Если (Node && !Node->AllPinsAreShown())
5363   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RestoreAllStructVarPins", "Restore all struct var pins"));
5364   Вызывает Node->Modify()
5365   Вызывает Node->RestoreAllPins()
5368   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5369   Если (FocusedGraphEd.IsValid())
5371     Объявляет — UEdGraph* CurrentGraph = FocusedGraphEd->GetCurrentGraph();
5372     Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(CurrentGraph);
5373     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
5375     Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1043072"></a>

## FBlueprintEditor::CanRestoreAllStructVarPins

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5382 · function

```
bool FBlueprintEditor::CanRestoreAllStructVarPins() const
```

AST · строки 5382–5388

```
5384 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5385 Объявляет — FGraphPanelSelectionSet::TConstIterator It(SelectedNodes);
5386 Объявляет — UK2Node_SetFieldsInStruct* Node = (!!It) ? Cast<UK2Node_SetFieldsInStruct>(*It) : nullptr;
5387 Возвращает Node && !Node->AllPinsAreShown()
```

<a id="sym-1043073"></a>

## FBlueprintEditor::OnResetPinToDefaultValue

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5390 · function

```
void FBlueprintEditor::OnResetPinToDefaultValue()
```

AST · строки 5390–5405

```
5392 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5393 Если (FocusedGraphEd.IsValid())
5395   Объявляет — UEdGraphPin* TargetPin = FocusedGraphEd->GetGraphPinForMenu();
5397   Вызывает check(TargetPin)
5399   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetPinToDefaultValue", "Reset Pin To Default Value"));
5401   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5402   Вызывает TargetPin->Modify()
5403   Вызывает K2Schema->ResetPinToAutogeneratedDefaultValue(TargetPin)
```

<a id="sym-1043074"></a>

## FBlueprintEditor::CanResetPinToDefaultValue

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5407 · function

```
bool FBlueprintEditor::CanResetPinToDefaultValue() const
```

AST · строки 5407–5422

```
5409 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5411 Объявляет — bool bCanRecombine = false;
5412 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5413 Если (FocusedGraphEd.IsValid())
5415   Если (UEdGraphPin* Pin = FocusedGraphEd->GetGraphPinForMenu())
5417     Возвращает !Pin->DoesDefaultValueMatchAutogenerated()
5421 Возвращает false
```

<a id="sym-1043075"></a>

## FBlueprintEditor::OnAddOptionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5424 · function

```
void FBlueprintEditor::OnAddOptionPin()
```

AST · строки 5424–5450

```
5426 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5429 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
5431   Объявляет — UK2Node_Select* SeqNode = Cast<UK2Node_Select>(*It);
5432   Если (SeqNode != nullptr)
5434     Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddOptionPin", "Add Option Pin") );
5435     Вызывает SeqNode->Modify()
5437     Вызывает SeqNode->AddInputPin()
5439     Объявляет — const UEdGraphSchema* Schema = SeqNode->GetSchema();
5440     Вызывает Schema->ReconstructNode(*SeqNode)
5445 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5446 Если (FocusedGraphEd.IsValid())
5448   Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1043076"></a>

## FBlueprintEditor::CanAddOptionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5452 · function

```
bool FBlueprintEditor::CanAddOptionPin() const
```

AST · строки 5452–5468

```
5454 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5457 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
5459   Объявляет — UK2Node_Select* SeqNode = Cast<UK2Node_Select>(*It);
5461   Если (SeqNode == nullptr || !SeqNode->CanAddPin())
5463     Возвращает false
5467 Возвращает true
```

<a id="sym-1043077"></a>

## FBlueprintEditor::OnRemoveOptionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5470 · function

```
void FBlueprintEditor::OnRemoveOptionPin()
```

AST · строки 5470–5496

```
5472 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5475 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
5477   Объявляет — UK2Node_Select* SeqNode = Cast<UK2Node_Select>(*It);
5478   Если (SeqNode != nullptr)
5480     Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveOptionPin", "Remove Option Pin") );
5481     Вызывает SeqNode->Modify()
5483     Вызывает SeqNode->RemoveOptionPinToNode()
5485     Объявляет — const UEdGraphSchema* Schema = SeqNode->GetSchema();
5486     Вызывает Schema->ReconstructNode(*SeqNode)
5491 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5492 Если (FocusedGraphEd.IsValid())
5494   Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1043078"></a>

## FBlueprintEditor::CanRemoveOptionPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5498 · function

```
bool FBlueprintEditor::CanRemoveOptionPin() const
```

AST · строки 5498–5524

```
5500 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
5503 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
5505   Объявляет — UK2Node_Select* SeqNode = Cast<UK2Node_Select>(*It);
5507   Если (SeqNode == nullptr || !SeqNode->CanRemoveOptionPinToNode())
5509     Возвращает false
5512   Иначе
5514     Объявляет — TArray<UEdGraphPin*> OptionPins;
5515     Вызывает SeqNode->GetOptionPins(OptionPins)
5516     Если (OptionPins.Num() <= 2)
5518       Возвращает false
5523 Возвращает true
```

<a id="sym-1043079"></a>

## FBlueprintEditor::OnChangePinType

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5526 · function

```
void FBlueprintEditor::OnChangePinType()
```

AST · строки 5526–5578

```
5528 Если (UEdGraphPin* SelectedPin = GetCurrentlySelectedPin())
5531   Объявляет — UEdGraphPin* RootPin = SelectedPin;
5532   Цикл с условием — while(RootPin->ParentPin)
5534     Записывает в RootPin значение RootPin->ParentPin
5537   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5540   Объявляет — UK2Node_Select* SelectNode = Cast<UK2Node_Select>(SelectedPin->GetOwningNode());
5541   Если (SelectNode && SelectNode->GetIndexPin() == SelectedPin)
5543     Объявляет — TSharedRef<SCompoundWidget> PinChange = SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &FBlueprintEditor::OnGetPinType, RootPin) .OnPinTypeChanged(this, &FBlueprintEditor::OnChangePinTypeFinished, SelectedPin) .Schema(Schema) .TypeTreeFilter(ETypeTreeFilter::IndexTypesOnly) .IsEnabled(true) .bAllowArrays(false);
5551     Записывает в PinTypeChangeMenu значение FSlateApplication::Get().PushMenu( GetToolkitHost()->GetParentWidget(), // Parent widget should be k2 not the menu thats open or it will be closed when the menu is dismissed FWidgetPath(), PinChange, FSlateApplication::Get().GetCursorPos(), // summon location FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
5559   Иначе
5561     Объявляет — TSharedRef<SCompoundWidget> PinChange = SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &FBlueprintEditor::OnGetPinType, RootPin) .OnPinTypeChanged(this, &FBlueprintEditor::OnChangePinTypeFinished, SelectedPin) .Schema(Schema) .TypeTreeFilter(ETypeTreeFilter::None) .IsEnabled(true) .bAllowArrays(false);
5569     Записывает в PinTypeChangeMenu значение FSlateApplication::Get().PushMenu( GetToolkitHost()->GetParentWidget(), // Parent widget should be k2 not the menu thats open or it will be closed when the menu is dismissed FWidgetPath(), PinChange, FSlateApplication::Get().GetCursorPos(), // summon location FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1043080"></a>

## FBlueprintEditor::OnGetPinType

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5580 · function

```
FEdGraphPinType FBlueprintEditor::OnGetPinType(UEdGraphPin * SelectedPin) const
```

AST · строки 5580–5583

```
5582 Возвращает SelectedPin->PinType
```

<a id="sym-1043081"></a>

## FBlueprintEditor::OnChangePinTypeFinished

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5585 · function

```
void FBlueprintEditor::OnChangePinTypeFinished(const FEdGraphPinType & PinType,UEdGraphPin * InSelectedPin)
```

AST · строки 5585–5602

```
5587 Если (FBlueprintEditorUtils::IsPinTypeValid(PinType))
5589   Объявляет — UEdGraphNode* OwningNode = InSelectedPin->GetOwningNode();
5590   Вызывает OwningNode->Modify()
5591   Записывает в InSelectedPin->PinType значение PinType
5592   Если (UK2Node_Select* SelectNode = Cast<UK2Node_Select>(InSelectedPin->GetOwningNode()))
5594     Вызывает SelectNode->ChangePinType(InSelectedPin)
5598 Если (PinTypeChangeMenu.IsValid())
5600   Вызывает PinTypeChangeMenu.Pin()->Dismiss()
```

<a id="sym-1043082"></a>

## FBlueprintEditor::CanChangePinType

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5604 · function

```
bool FBlueprintEditor::CanChangePinType() const
```

AST · строки 5604–5614

```
5606 Если (UEdGraphPin* Pin = GetCurrentlySelectedPin())
5608   Если (UK2Node_Select* SelectNode = Cast<UK2Node_Select>(Pin->GetOwningNode()))
5610     Возвращает SelectNode->CanChangePinType(Pin)
5613 Возвращает false
```

<a id="sym-1043083"></a>

## FBlueprintEditor::OnAddParentNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5616 · function

```
void FBlueprintEditor::OnAddParentNode()
```

AST · строки 5616–5649

```
5618 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5620 Если (UEdGraphNode* SelectedObj = GetSingleSelectedNode())
5623   Объявляет — FFunctionFromNodeHelper FunctionFromNode(SelectedObj);
5624   Если (FunctionFromNode.Function && FunctionFromNode.Node)
5626     Объявляет — UFunction* ValidParent = Schema->GetCallableParentFunction(FunctionFromNode.Function);
5627     Объявляет — UEdGraph* TargetGraph = FunctionFromNode.Node->GetGraph();
5628     Если (ValidParent && TargetGraph)
5630       Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddParentNode", "Add Parent Node"));
5631       Вызывает TargetGraph->Modify()
5633       Объявляет — FGraphNodeCreator<UK2Node_CallParentFunction> FunctionNodeCreator(*TargetGraph);
5634       Объявляет — UK2Node_CallParentFunction* ParentFunctionNode = FunctionNodeCreator.CreateNode();
5635       Вызывает ParentFunctionNode->SetFromFunction(ValidParent)
5636       Вызывает ParentFunctionNode->AllocateDefaultPins()
5638       Объявляет — int32 NodeSizeY = 15;
5639       Если ( UK2Node* Node = Cast<UK2Node>(SelectedObj))
5641         Обновляет NodeSizeY операцией += с Node->DEPRECATED_NodeWidget.IsValid() ? static_cast<int32>(Node->DEPRECATED_NodeWidget.Pin()->GetDesiredSize().Y) : 0
5643       Записывает в ParentFunctionNode->NodePosX значение FunctionFromNode.Node->NodePosX
5644       Записывает в ParentFunctionNode->NodePosY значение FunctionFromNode.Node->NodePosY + NodeSizeY
5645       Вызывает FunctionNodeCreator.Finalize()
```

<a id="sym-1043084"></a>

## FBlueprintEditor::CanAddParentNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5651 · function

```
bool FBlueprintEditor::CanAddParentNode() const
```

AST · строки 5651–5666

```
5653 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5655 Если (UEdGraphNode* SelectedObj = GetSingleSelectedNode())
5658   Объявляет — FFunctionFromNodeHelper FunctionFromNode(SelectedObj);
5659   Если (FunctionFromNode.Function)
5661     Возвращает (Schema->GetCallableParentFunction(FunctionFromNode.Function) != nullptr)
5665 Возвращает false
```

<a id="sym-1043085"></a>

## FBlueprintEditor::OnCreateMatchingFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5668 · function

```
void FBlueprintEditor::OnCreateMatchingFunction()
```

AST · строки 5668–5674

```
5670 Если (UK2Node_CallFunction* SelectedNode = Cast<UK2Node_CallFunction>(GetSingleSelectedNode()))
5672   Вызывает FBlueprintEditorUtils::CreateMatchingFunction(SelectedNode, GetDefaultSchemaClass())
```

<a id="sym-1043086"></a>

## FBlueprintEditor::CanCreateMatchingFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5676 · function

```
bool FBlueprintEditor::CanCreateMatchingFunction() const
```

AST · строки 5676–5690

```
5678 Если (NewDocument_IsVisibleForType(CGT_NewFunctionGraph))
5680   Если (const UBlueprint* Blueprint = GetBlueprintObj())
5682     Если (const UK2Node_CallFunction* SelectedNode = Cast<UK2Node_CallFunction>(GetSingleSelectedNode()))
5684       Возвращает FKismetNameValidator(Blueprint).IsValid(SelectedNode->GetFunctionName()) == EValidatorResult::Ok
5689 Возвращает false
```

<a id="sym-1043087"></a>

## FBlueprintEditor::OnToggleBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5692 · function

```
void FBlueprintEditor::OnToggleBreakpoint()
```

AST · строки 5692–5713

```
5694 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5695 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5697   Объявляет — UK2Node* SelectedNode = Cast<UK2Node>(*NodeIt);
5698   Если ((SelectedNode != nullptr) && SelectedNode->CanPlaceBreakpoints())
5700     Объявляет — FBlueprintBreakpoint* ExistingBreakpoint = FKismetDebugUtilities::FindBreakpointForNode(SelectedNode, GetBlueprintObj());
5701     Если (ExistingBreakpoint == nullptr)
5704       Вызывает FKismetDebugUtilities::CreateBreakpoint(GetBlueprintObj(), SelectedNode, /* bIsEnabled = */ true)
5706     Иначе
5709       Вызывает FKismetDebugUtilities::RemoveBreakpointFromNode(SelectedNode, GetBlueprintObj())
```

<a id="sym-1043088"></a>

## FBlueprintEditor::CanToggleBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5715 · function

```
bool FBlueprintEditor::CanToggleBreakpoint() const
```

AST · строки 5715–5728

```
5717 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5718 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5720   Объявляет — UK2Node* SelectedNode = Cast<UK2Node>(*NodeIt);
5721   Если ((SelectedNode != nullptr) && SelectedNode->CanPlaceBreakpoints())
5723     Возвращает true
5727 Возвращает false
```

<a id="sym-1043089"></a>

## FBlueprintEditor::OnAddBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5730 · function

```
void FBlueprintEditor::OnAddBreakpoint()
```

AST · строки 5730–5746

```
5732 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5733 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5735   Объявляет — UK2Node* SelectedNode = Cast<UK2Node>(*NodeIt);
5736   Если ((SelectedNode != nullptr) && SelectedNode->CanPlaceBreakpoints())
5739     Объявляет — const FBlueprintBreakpoint* ExistingBreakpoint = FKismetDebugUtilities::FindBreakpointForNode(SelectedNode, GetBlueprintObj());
5740     Если (ExistingBreakpoint == nullptr)
5742       Вызывает FKismetDebugUtilities::CreateBreakpoint(GetBlueprintObj(), SelectedNode, /* bIsEnabled = */ true)
```

<a id="sym-1043090"></a>

## FBlueprintEditor::CanAddBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5748 · function

```
bool FBlueprintEditor::CanAddBreakpoint() const
```

AST · строки 5748–5766

```
5751 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5752 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5754   Объявляет — UK2Node* SelectedNode = Cast<UK2Node>(*NodeIt);
5755   Если ((SelectedNode != nullptr) && SelectedNode->CanPlaceBreakpoints())
5757     Объявляет — FBlueprintBreakpoint* ExistingBreakpoint = FKismetDebugUtilities::FindBreakpointForNode(SelectedNode, GetBlueprintObj());
5758     Если (ExistingBreakpoint == nullptr)
5760       Возвращает true
5765 Возвращает false
```

<a id="sym-1043091"></a>

## FBlueprintEditor::OnRemoveBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5768 · function

```
void FBlueprintEditor::OnRemoveBreakpoint()
```

AST · строки 5768–5778

```
5770 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5771 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5773   Объявляет — UEdGraphNode* SelectedNode = CastChecked<UEdGraphNode>(*NodeIt);
5776   Вызывает FKismetDebugUtilities::RemoveBreakpointFromNode(SelectedNode, GetBlueprintObj())
```

<a id="sym-1043092"></a>

## FBlueprintEditor::CanRemoveBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5780 · function

```
bool FBlueprintEditor::CanRemoveBreakpoint() const
```

AST · строки 5780–5794

```
5783 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5784 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5786   Объявляет — UEdGraphNode* SelectedNode = CastChecked<UEdGraphNode>(*NodeIt);
5787   Если (FKismetDebugUtilities::FindBreakpointForNode(SelectedNode, GetBlueprintObj()))
5789     Возвращает true
5793 Возвращает false
```

<a id="sym-1043093"></a>

## FBlueprintEditor::OnDisableBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5796 · function

```
void FBlueprintEditor::OnDisableBreakpoint()
```

AST · строки 5796–5805

```
5798 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5799 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5801   Объявляет — UEdGraphNode* SelectedNode = CastChecked<UEdGraphNode>(*NodeIt);
5803   Вызывает FKismetDebugUtilities::SetBreakpointEnabled(SelectedNode, GetBlueprintObj(), false)
```

<a id="sym-1043094"></a>

## FBlueprintEditor::CanDisableBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5807 · function

```
bool FBlueprintEditor::CanDisableBreakpoint() const
```

AST · строки 5807–5824

```
5810 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5811 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5813   Объявляет — UEdGraphNode* SelectedNode = CastChecked<UEdGraphNode>(*NodeIt);
5814   Если (FBlueprintBreakpoint* ExistingBreakpoint = FKismetDebugUtilities::FindBreakpointForNode(SelectedNode, GetBlueprintObj()))
5816     Если (ExistingBreakpoint->IsEnabledByUser())
5818       Возвращает true
5823 Возвращает false
```

<a id="sym-1043095"></a>

## FBlueprintEditor::OnEnableBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5826 · function

```
void FBlueprintEditor::OnEnableBreakpoint()
```

AST · строки 5826–5835

```
5828 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5829 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5831   Объявляет — UEdGraphNode* SelectedNode = CastChecked<UEdGraphNode>(*NodeIt);
5833   Вызывает FKismetDebugUtilities::SetBreakpointEnabled(SelectedNode, GetBlueprintObj(), true)
```

<a id="sym-1043096"></a>

## FBlueprintEditor::CanEnableBreakpoint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5837 · function

```
bool FBlueprintEditor::CanEnableBreakpoint() const
```

AST · строки 5837–5854

```
5840 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5841 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5843   Объявляет — UEdGraphNode* SelectedNode = CastChecked<UEdGraphNode>(*NodeIt);
5844   Если (FBlueprintBreakpoint* ExistingBreakpoint = FKismetDebugUtilities::FindBreakpointForNode(SelectedNode, GetBlueprintObj()))
5846     Если (!ExistingBreakpoint->IsEnabledByUser())
5848       Возвращает true
5853 Возвращает false
```

<a id="sym-1043097"></a>

## CollapseGraphUtils::GatherMoveableNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5859 · function

```
void CollapseGraphUtils::GatherMoveableNodes(const UEdGraph * const SourceGraph,TSet<UEdGraphNode * > & OutNodes)
```

AST · строки 5859–5869

```
5861 Перебор — for (UEdGraphNode* Node : SourceGraph->Nodes)
5864   Если (!Node->IsA<UK2Node_Tunnel>())
5866     Вызывает OutNodes.Add(Node)
```

<a id="sym-1043098"></a>

## FBlueprintEditor::OnCollapseNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5872 · function

```
void FBlueprintEditor::OnCollapseNodes()
```

AST · строки 5872–5901

```
5874 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5877 Объявляет — TSet<UEdGraphNode*> CollapsableNodes;
5878 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5879 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5881   Если (UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt))
5883     Если (Schema->CanEncapuslateNode(*SelectedNode))
5885       Вызывает CollapsableNodes.Add(SelectedNode)
5891 Если (CollapsableNodes.Num())
5893   Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
5894   Объявляет — const FScopedTransaction Transaction( FGraphEditorCommands::Get().CollapseNodes->GetDescription() );
5895   Вызывает BlueprintObj->Modify()
5897   Вызывает CollapseNodes(CollapsableNodes)
5899   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified( BlueprintObj )
```

<a id="sym-1043099"></a>

## FBlueprintEditor::CanCollapseNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5903 · function

```
bool FBlueprintEditor::CanCollapseNodes() const
```

AST · строки 5903–5926

```
5906 Если (IsEditingAnimGraph())
5908   Возвращает false
5912 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5913 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5914 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5916   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
5918     Если (Schema->CanEncapuslateNode(*Node))
5920       Возвращает true
5925 Возвращает false
```

<a id="sym-1043100"></a>

## FBlueprintEditor::OnCollapseSelectionToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5928 · function

```
void FBlueprintEditor::OnCollapseSelectionToFunction()
```

AST · строки 5928–5960

```
5930 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5933 Объявляет — TSet<UEdGraphNode*> CollapsableNodes;
5934 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5935 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
5937   Если (UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt))
5939     Если (Schema->CanEncapuslateNode(*SelectedNode))
5941       Вызывает CollapsableNodes.Add(SelectedNode)
5947 Если (CollapsableNodes.Num() && CanCollapseSelectionToFunction(CollapsableNodes))
5949   Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
5950   Объявляет — const FScopedTransaction Transaction( FGraphEditorCommands::Get().CollapseNodes->GetDescription() );
5951   Вызывает BlueprintObj->Modify()
5953   Объявляет — UEdGraphNode* FunctionNode = nullptr;
5954   Объявляет — UEdGraph* FunctionGraph = CollapseSelectionToFunction(FocusedGraphEdPtr.Pin(), CollapsableNodes, FunctionNode);
5956   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified( BlueprintObj )
5958   Вызывает RenameNewlyAddedAction(FunctionGraph->GetFName())
```

<a id="sym-1043101"></a>

## FBlueprintEditor::CanCollapseSelectionToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 5962 · function

```
bool FBlueprintEditor::CanCollapseSelectionToFunction(TSet<class UEdGraphNode * > & InSelection) const
```

AST · строки 5962–6085

```
5964 Объявляет — bool bBadConnection = false;
5965 Объявляет — UEdGraphPin* OutputConnection = nullptr;
5966 Объявляет — UEdGraphPin* InputConnection = nullptr;
5969 Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::CreateNewGraph(GetBlueprintObj(), FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("TempGraph")), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
5970 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(GetBlueprintObj(), FunctionGraph, /*bIsUserCreated=*/ true, nullptr)
5972 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5974 Объявляет — FCompilerResultsLog LogResults;
5975 Записывает в LogResults.bAnnotateMentionedNodes значение false
5977 Объявляет — UEdGraphNode* InterfaceTemplateNode = nullptr;
5979 Объявляет — TArray<UEdGraphPin*> EntryGatewayPins;
5982 Цикл — for (TSet<UEdGraphNode*>::TConstIterator NodeIt(InSelection); NodeIt; ++NodeIt)
5984   Объявляет — UEdGraphNode* Node = *NodeIt;
5986   Если (!Node->CanPasteHere(FunctionGraph))
5988     Если (UK2Node_CustomEvent* const CustomEvent = Cast<UK2Node_CustomEvent>(Node))
5990       Объявляет — UEdGraphPin* EventExecPin = K2Schema->FindExecutionPin(*CustomEvent, EGPD_Output);
5991       Вызывает check(EventExecPin)
5993       Если (InterfaceTemplateNode)
5995         Вызывает LogResults.Error(*LOCTEXT("TooManyCustomEvents_Error", "Can use @@ as a template for creating the function, can only have a single custom event! Previously found @@").ToString(), CustomEvent, InterfaceTemplateNode)
5997       Иначе
6000         Записывает в InterfaceTemplateNode значение CustomEvent
6001         Если (InputConnection)
6003           Записывает в InputConnection значение (EventExecPin->LinkedTo.Num() > 0) ? EventExecPin->LinkedTo[0] : nullptr
6005         Переходит к следующей итерации — continue;
6009     Вызывает LogResults.Error(*LOCTEXT("CannotPasteNodeFunction_Error", "@@ cannot be placed in function graph").ToString(), Node)
6010     Записывает в bBadConnection значение true
6012   Иначе
6014     Перебор — for (UEdGraphPin* NodePin : Node->Pins)
6016       Если (NodePin->PinType.PinCategory == K2Schema->PC_Exec)
6018         Если (NodePin->LinkedTo.Num() == 0 && NodePin->Direction == EGPD_Input)
6020           Вызывает EntryGatewayPins.Add(NodePin)
6022         Иначе
6024           Перебор — for (UEdGraphPin* ConnectedPin : NodePin->LinkedTo)
6026             Если (!InSelection.Contains(ConnectedPin->GetOwningNode()))
6028               Если (NodePin->Direction == EGPD_Input)
6031                 Если ((InputConnection == nullptr) || (InputConnection == NodePin))
6033                   Вызывает EntryGatewayPins.Add(NodePin)
6034                   Записывает в InputConnection значение NodePin
6036                 Иначе
6039                   Вызывает LogResults.Error(*LOCTEXT("TooManyPathsMultipleInput_Error", "Found too many input connections in selection! @@ is connected to @@, previously found @@ connected to @@").ToString(), Node, ConnectedPin->GetOwningNode(), InputConnection->GetOwningNode(), (InputConnection->LinkedTo.Num() > 0) ? InputConnection->LinkedTo[0]->GetOwningNode() : nullptr)
6040                   Записывает в bBadConnection значение true
6043               Иначе
6046                 Если ((OutputConnection == nullptr) || (OutputConnection == ConnectedPin))
6048                   Записывает в OutputConnection значение ConnectedPin
6050                 Иначе
6052                   Вызывает LogResults.Error(*LOCTEXT("TooManyPathsMultipleOutput_Error", "Found too many output connections in selection! @@ is connected to @@, previously found @@ connected to @@").ToString(), Node, ConnectedPin->GetOwningNode(), OutputConnection->GetOwningNode(), (OutputConnection->LinkedTo.Num() > 0) ? OutputConnection->LinkedTo[0]->GetOwningNode() : nullptr)
6053                   Записывает в bBadConnection значение true
6064 Если (!bBadConnection && (InputConnection == nullptr) && (EntryGatewayPins.Num() > 1))
6067   Вызывает LogResults.Error(*LOCTEXT("AmbiguousEntryPaths_Error", "Multiple entry pin possibilities. Unable to convert to a function. Make sure that selection either has only 1 entry pin or exactly 1 entry pin has a connection.").ToString())
6068   Записывает в bBadConnection значение true
6072 Если (!bBadConnection && FBlueprintEditorUtils::CheckIfSelectionIsCycling(InSelection, LogResults))
6074   Записывает в bBadConnection значение true
6077 Объявляет — FMessageLog MessageLog("BlueprintLog");
6078 Вызывает MessageLog.NewPage(LOCTEXT("CollapseToFunctionPageLabel", "Collapse to Function"))
6079 Вызывает MessageLog.AddMessages(LogResults.Messages)
6080 Вызывает MessageLog.Notify(LOCTEXT("CollapseToFunctionError", "Collapsing to Function Failed!"))
6082 Вызывает FBlueprintEditorUtils::RemoveGraph(GetBlueprintObj(), FunctionGraph)
6083 Вызывает FunctionGraph->MarkAsGarbage()
6084 Возвращает !bBadConnection
```

<a id="sym-1043102"></a>

## FBlueprintEditor::CanCollapseSelectionToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6087 · function

```
bool FBlueprintEditor::CanCollapseSelectionToFunction() const
```

AST · строки 6087–6090

```
6089 Возвращает !IsEditingAnimGraph()
```

<a id="sym-1043103"></a>

## FBlueprintEditor::OnCollapseSelectionToMacro

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6092 · function

```
void FBlueprintEditor::OnCollapseSelectionToMacro()
```

AST · строки 6092–6125

```
6094 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
6097 Объявляет — TSet<UEdGraphNode*> CollapsableNodes;
6098 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6100 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6102   Если (UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt))
6104     Если (Schema->CanEncapuslateNode(*SelectedNode))
6106       Вызывает CollapsableNodes.Add(SelectedNode)
6112 Если (CollapsableNodes.Num() && CanCollapseSelectionToMacro(CollapsableNodes))
6114   Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
6115   Объявляет — const FScopedTransaction Transaction( FGraphEditorCommands::Get().CollapseNodes->GetDescription() );
6116   Вызывает BlueprintObj->Modify()
6118   Объявляет — UEdGraphNode* MacroNode = nullptr;
6119   Объявляет — UEdGraph* MacroGraph = CollapseSelectionToMacro(FocusedGraphEdPtr.Pin(), CollapsableNodes, MacroNode);
6121   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified( BlueprintObj )
6123   Вызывает RenameNewlyAddedAction(MacroGraph->GetFName())
```

<a id="sym-1043104"></a>

## FBlueprintEditor::CanCollapseSelectionToMacro

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6127 · function

```
bool FBlueprintEditor::CanCollapseSelectionToMacro(TSet<class UEdGraphNode * > & InSelection) const
```

AST · строки 6127–6160

```
6130 Объявляет — UEdGraph* MacroGraph = FBlueprintEditorUtils::CreateNewGraph(GetBlueprintObj(), FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("TempGraph")), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
6131 Вызывает FBlueprintEditorUtils::AddMacroGraph(GetBlueprintObj(), MacroGraph, /*bIsUserCreated=*/ true, nullptr)
6134 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
6135 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6137 Объявляет — bool bCollapseAllowed = true;
6138 Объявляет — FCompilerResultsLog LogResults;
6139 Записывает в LogResults.bAnnotateMentionedNodes значение false
6141 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6143   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt);
6145   Если (!Node->CanPasteHere(MacroGraph))
6147     Вызывает LogResults.Error(*LOCTEXT("CannotPasteNodeMacro_Error", "@@ cannot be placed in macro graph").ToString(), Node)
6148     Записывает в bCollapseAllowed значение false
6152 Объявляет — FMessageLog MessageLog("BlueprintLog");
6153 Вызывает MessageLog.NewPage(LOCTEXT("CollapseToMacroPageLabel", "Collapse to Macro"))
6154 Вызывает MessageLog.AddMessages(LogResults.Messages)
6155 Вызывает MessageLog.Notify(LOCTEXT("CollapseToMacroError", "Collapsing to Macro Failed!"))
6157 Вызывает FBlueprintEditorUtils::RemoveGraph(GetBlueprintObj(), MacroGraph)
6158 Вызывает MacroGraph->MarkAsGarbage()
6159 Возвращает bCollapseAllowed
```

<a id="sym-1043105"></a>

## FBlueprintEditor::CanCollapseSelectionToMacro

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6162 · function

```
bool FBlueprintEditor::CanCollapseSelectionToMacro() const
```

AST · строки 6162–6173

```
6164 Если (FocusedGraphEdPtr.IsValid())
6166   Если (IsEditingAnimGraph())
6168     Возвращает false
6172 Возвращает true
```

<a id="sym-1043106"></a>

## FBlueprintEditor::OnPromoteSelectionToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6175 · function

```
void FBlueprintEditor::OnPromoteSelectionToFunction()
```

AST · строки 6175–6247

```
6177 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertCollapsedGraphToFunction", "Convert Collapse Graph to Function") );
6178 Объявляет — UBlueprint* BP = GetBlueprintObj();
6179 Вызывает BP->Modify()
6181 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
6184 Объявляет — TSet<UEdGraphNode*> NodesToSelect;
6186 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6187 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
6189   Если (UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(*It))
6192     Объявляет — TSet<UEdGraphNode*> NodesInGraph;
6193     Вызывает NodesInGraph.Add(CompositeNode)
6195     Если (CanCollapseSelectionToFunction(NodesInGraph))
6197       Вызывает DocumentManager->CleanInvalidTabs()
6199       Объявляет — UEdGraph* SourceGraph = CompositeNode->BoundGraph;
6201       Объявляет — TSet<UEdGraphNode*> NodesToMove;
6202       Вызывает CollapseGraphUtils::GatherMoveableNodes(SourceGraph, /* Out */ NodesToMove)
6205       Вызывает FocusedGraphEd->SetNodeSelection(CompositeNode, false)
6207       Объявляет — UEdGraphNode* FunctionNode = nullptr;
6208       Вызывает CollapseSelectionToFunction(FocusedGraphEd, NodesToMove, FunctionNode)
6209       Вызывает NodesToSelect.Add(FunctionNode)
6212       Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
6213       Объявляет — UEdGraphPin* ResultExecFunc = K2Schema->FindExecutionPin(*FunctionNode, EGPD_Input);
6214       Объявляет — UEdGraphPin* OriginalExecPin = K2Schema->FindExecutionPin(*CompositeNode, EGPD_Input);
6216       Если (ResultExecFunc && OriginalExecPin)
6218         Перебор — for (UEdGraphPin* CurPin : OriginalExecPin->LinkedTo)
6221           Если (CurPin && CurPin->Direction == EGPD_Output && K2Schema->IsExecPin(*CurPin))
6223             Вызывает ResultExecFunc->MakeLinkTo(CurPin)
6229       Вызывает FBlueprintEditorUtils::RemoveNode(BP, CompositeNode)
6231     Иначе
6233       Вызывает NodesToSelect.Add(CompositeNode)
6236   Иначе
6236     Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*It))
6238       Вызывает NodesToSelect.Add(Node)
6243 Перебор — for (UEdGraphNode* NodeToSelect : NodesToSelect)
6245   Вызывает FocusedGraphEd->SetNodeSelection(NodeToSelect, true)
```

<a id="sym-1043107"></a>

## FBlueprintEditor::CanPromoteSelectionToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6249 · function

```
bool FBlueprintEditor::CanPromoteSelectionToFunction() const
```

AST · строки 6249–6264

```
6251 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6252 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6254   Если (UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(*NodeIt))
6257     Объявляет — TSet<class UEdGraphNode*> NodesInGraph;
6258     Вызывает NodesInGraph.Add(CompositeNode)
6260     Возвращает true
6263 Возвращает false
```

<a id="sym-1043108"></a>

## FBlueprintEditor::OnPromoteSelectionToMacro

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6266 · function

```
void FBlueprintEditor::OnPromoteSelectionToMacro()
```

AST · строки 6266–6338

```
6268 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertCollapsedGraphToMacro", "Convert Collapse Graph to Macro") );
6269 Объявляет — UBlueprint* BP = GetBlueprintObj();
6270 Вызывает BP->Modify()
6273 Объявляет — TSet<UEdGraphNode*> NodesToSelect;
6275 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
6277 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6278 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
6280   Если (UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(*It))
6282     Объявляет — TSet<UEdGraphNode*> NodesToMove;
6283     Объявляет — UEdGraph* SourceGraph = CompositeNode->BoundGraph;
6286     Вызывает CollapseGraphUtils::GatherMoveableNodes(SourceGraph, /* Out */ NodesToMove)
6288     Если (CanCollapseSelectionToMacro(NodesToMove))
6290       Вызывает DocumentManager->CleanInvalidTabs()
6293       Вызывает FocusedGraphEd->SetNodeSelection(CompositeNode, false)
6295       Объявляет — UEdGraphNode* MacroNode = nullptr;
6296       Вызывает CollapseSelectionToMacro(FocusedGraphEd, NodesToMove, MacroNode)
6297       Вызывает NodesToSelect.Add(MacroNode)
6300       Если (MacroNode)
6303         Объявляет — TMap<FString, TSet<UEdGraphPin*>> OldToNewPinMap;
6304         Вызывает FEdGraphUtilities::GetPinConnectionMap(CompositeNode, OldToNewPinMap)
6306         Перебор — for (UEdGraphPin* const NewPin : MacroNode->Pins)
6309           Объявляет — const FString& NewPinName = NewPin->GetName();
6310           Если (OldToNewPinMap.Contains(NewPinName))
6312             Перебор — for (UEdGraphPin* OldPin : OldToNewPinMap[NewPinName])
6314               Вызывает NewPin->MakeLinkTo(OldPin)
6320       Вызывает FBlueprintEditorUtils::RemoveNode(BP, CompositeNode)
6322     Иначе
6324       Вызывает NodesToSelect.Add(CompositeNode)
6327   Иначе
6327     Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*It))
6329       Вызывает NodesToSelect.Add(Node)
6334 Перебор — for (UEdGraphNode* NodeToSelect : NodesToSelect)
6336   Вызывает FocusedGraphEd->SetNodeSelection(NodeToSelect, true)
```

<a id="sym-1043109"></a>

## FBlueprintEditor::CanPromoteSelectionToMacro

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6340 · function

```
bool FBlueprintEditor::CanPromoteSelectionToMacro() const
```

AST · строки 6340–6371

```
6342 Если (FocusedGraphEdPtr.IsValid())
6344   Если (IsEditingAnimGraph())
6346     Возвращает false
6350 Перебор — for (UObject* SelectedNode : GetSelectedNodes())
6352   Объявляет — UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(SelectedNode);
6353   Если (CompositeNode && CompositeNode->BoundGraph)
6355     Объявляет — TSet<class UEdGraphNode*> NodesInGraph;
6358     Перебор — for (UEdGraphNode* Node : CompositeNode->BoundGraph->Nodes)
6361       Если (Node->GetClass() != UK2Node_Tunnel::StaticClass())
6363         Вызывает NodesInGraph.Add(Node)
6367     Возвращает true
6370 Возвращает false
```

<a id="sym-1043110"></a>

## FBlueprintEditor::OnExpandNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6373 · function

```
void FBlueprintEditor::OnExpandNodes()
```

AST · строки 6373–6442

```
6375 Объявляет — const FScopedTransaction Transaction( FGraphEditorCommands::Get().ExpandNodes->GetLabel() );
6376 Вызывает GetBlueprintObj()->Modify()
6378 Объявляет — TSet<UEdGraphNode*> ExpandedNodes;
6379 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
6382 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6384 Если (FocusedGraphEd)
6386   Вызывает FocusedGraphEd->ClearSelectionSet()
6389 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6391   Вызывает ExpandedNodes.Empty()
6392   Объявляет — bool bExpandedNodesNeedUniqueGuid = true;
6394   Вызывает DocumentManager->CleanInvalidTabs()
6396   Если (UK2Node_MacroInstance* SelectedMacroInstanceNode = Cast<UK2Node_MacroInstance>(*NodeIt))
6398     Объявляет — UEdGraph* MacroGraph = SelectedMacroInstanceNode->GetMacroGraph();
6399     Если (MacroGraph)
6402       Объявляет — UEdGraph* ClonedGraph = FEdGraphUtilities::CloneGraph(MacroGraph, nullptr);
6403       Вызывает ExpandNode(SelectedMacroInstanceNode, ClonedGraph, /*inout*/ ExpandedNodes)
6405       Вызывает ClonedGraph->MarkAsGarbage()
6408   Иначе
6408     Если (UK2Node_Composite* SelectedCompositeNode = Cast<UK2Node_Composite>(*NodeIt))
6411       Записывает в bExpandedNodesNeedUniqueGuid значение false
6414       Объявляет — UEdGraph* SourceGraph = SelectedCompositeNode->BoundGraph;
6415       Вызывает ExpandNode(SelectedCompositeNode, SourceGraph, /*inout*/ ExpandedNodes)
6417       Вызывает FBlueprintEditorUtils::RemoveGraph(GetBlueprintObj(), SourceGraph, EGraphRemoveFlags::Recompile)
6419     Иначе
6419       Если (UK2Node_CallFunction* SelectedCallFunctionNode = Cast<UK2Node_CallFunction>(*NodeIt))
6421         Объявляет — const UEdGraphNode* ResultEventNode = nullptr;
6422         Объявляет — UEdGraph* FunctionGraph = SelectedCallFunctionNode->GetFunctionGraph(ResultEventNode);
6425         Вызывает check(!ResultEventNode)
6427         Если (FunctionGraph)
6430           Объявляет — UEdGraph* ClonedGraph = FEdGraphUtilities::CloneGraph(FunctionGraph, nullptr);
6431           Вызывает ExpandNode(SelectedCallFunctionNode, ClonedGraph, ExpandedNodes)
6433           Вызывает ClonedGraph->MarkAsGarbage()
6436   Объявляет — UEdGraphNode* SourceNode = CastChecked<UEdGraphNode>(*NodeIt);
6437   Вызывает check(SourceNode)
6438   Вызывает MoveNodesToAveragePos(ExpandedNodes, FVector2D(SourceNode->NodePosX, SourceNode->NodePosY), bExpandedNodesNeedUniqueGuid)
6441 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
```

<a id="sym-1043111"></a>

## FBlueprintEditor::CanExpandNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6444 · function

```
bool FBlueprintEditor::CanExpandNodes() const
```

AST · строки 6444–6467

```
6447 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6448 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6450   Если (Cast<UK2Node_Composite>(*NodeIt))
6452     Возвращает true
6454   Иначе
6454     Если (UK2Node_MacroInstance* SelectedMacroInstanceNode = Cast<UK2Node_MacroInstance>(*NodeIt))
6456       Возвращает SelectedMacroInstanceNode->GetMacroGraph() != nullptr
6458     Иначе
6458       Если (UK2Node_CallFunction* SelectedCallFunctionNode = Cast<UK2Node_CallFunction>(*NodeIt))
6461         Объявляет — const UEdGraphNode* ResultEventNode = nullptr;
6462         Возвращает SelectedCallFunctionNode->GetFunctionGraph(ResultEventNode) != nullptr && ResultEventNode == nullptr
6466 Возвращает false
```

<a id="sym-1043112"></a>

## FBlueprintEditor::OnOpenSelectedNodesInNewTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6469 · function

```
void FBlueprintEditor::OnOpenSelectedNodesInNewTab()
```

AST · строки 6469–6499

```
6471 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6472 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6474   Если (const UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(*NodeIt))
6476     Если (CompositeNode->BoundGraph)
6478       Вызывает OpenDocument(CompositeNode->BoundGraph, FDocumentTracker::ForceOpenNewDocument)
6481   Иначе
6481     Если (const UK2Node_MacroInstance* SelectedMacroInstanceNode = Cast<UK2Node_MacroInstance>(*NodeIt))
6483       Если (SelectedMacroInstanceNode->GetMacroGraph())
6485         Вызывает OpenDocument(SelectedMacroInstanceNode->GetMacroGraph(), FDocumentTracker::ForceOpenNewDocument)
6488     Иначе
6488       Если (const UK2Node_CallFunction* SelectedCallFunctionNode = Cast<UK2Node_CallFunction>(*NodeIt))
6490         Объявляет — const UEdGraphNode* ResultEventNode = nullptr;
6491         Объявляет — const UEdGraph* FunctionGraph = SelectedCallFunctionNode->GetFunctionGraph(ResultEventNode);
6493         Если (FunctionGraph && !ResultEventNode)
6495           Вызывает OpenDocument(FunctionGraph, FDocumentTracker::ForceOpenNewDocument)
```

<a id="sym-1043113"></a>

## FBlueprintEditor::CanOpenSelectedNodesInNewTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6501 · function

```
bool FBlueprintEditor::CanOpenSelectedNodesInNewTab() const
```

AST · строки 6501–6532

```
6503 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6504 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6506   Если (const UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(*NodeIt))
6508     Если (CompositeNode->BoundGraph)
6510       Возвращает true
6513   Иначе
6513     Если (const UK2Node_MacroInstance* SelectedMacroInstanceNode = Cast<UK2Node_MacroInstance>(*NodeIt))
6515       Если (SelectedMacroInstanceNode->GetMacroGraph())
6517         Возвращает true
6520     Иначе
6520       Если (const UK2Node_CallFunction* SelectedCallFunctionNode = Cast<UK2Node_CallFunction>(*NodeIt))
6522         Объявляет — const UEdGraphNode* ResultEventNode = nullptr;
6523         Объявляет — const UEdGraph* FunctionGraph = SelectedCallFunctionNode->GetFunctionGraph(ResultEventNode);
6527         Возвращает FunctionGraph != nullptr && ResultEventNode == nullptr
6531 Возвращает false
```

<a id="sym-1043114"></a>

## FBlueprintEditor::MoveNodesToAveragePos

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6534 · function

```
void FBlueprintEditor::MoveNodesToAveragePos(TSet<UEdGraphNode * > & AverageNodes,FVector2D SourcePos,bool bExpandedNodesNeedUniqueGuid) const
```

AST · строки 6534–6569

```
6536 Если (AverageNodes.Num() > 0)
6538   Объявляет — FVector2D AvgNodePosition(0.0f, 0.0f);
6540   Цикл — for (TSet<UEdGraphNode*>::TIterator It(AverageNodes); It; ++It)
6542     Объявляет — UEdGraphNode* Node = *It;
6543     Обновляет AvgNodePosition.X операцией += с Node->NodePosX
6544     Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
6547   Объявляет — float InvNumNodes = 1.0f / float(AverageNodes.Num());
6548   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
6549   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
6551   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
6553   Перебор — for (UEdGraphNode* ExpandedNode : AverageNodes)
6555     Записывает в ExpandedNode->NodePosX значение static_cast<int32>((ExpandedNode->NodePosX - AvgNodePosition.X) + SourcePos.X)
6556     Записывает в ExpandedNode->NodePosY значение static_cast<int32>((ExpandedNode->NodePosY - AvgNodePosition.Y) + SourcePos.Y)
6558     Вызывает ExpandedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
6560     Если (bExpandedNodesNeedUniqueGuid)
6562       Вызывает ExpandedNode->CreateNewGuid()
6566     Вызывает FocusedGraphEd->SetNodeSelection(ExpandedNode, true)
```

<a id="sym-1043115"></a>

## FBlueprintEditor::CanConvertFunctionToEvent

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6571 · function

```
bool FBlueprintEditor::CanConvertFunctionToEvent() const
```

AST · строки 6571–6581

```
6573 Объявляет — UEdGraphNode* const SelectedNode = GetSingleSelectedNode();
6575 Если (UK2Node_FunctionEntry* const SelectedCallFunctionNode = Cast<UK2Node_FunctionEntry>(SelectedNode))
6577   Возвращает FBlueprintEditorUtils::IsFunctionConvertableToEvent(GetBlueprintObj(), SelectedCallFunctionNode->FindSignatureFunction())
6580 Возвращает false
```

<a id="sym-1043116"></a>

## FBlueprintEditor::OnConvertFunctionToEvent

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6583 · function

```
void FBlueprintEditor::OnConvertFunctionToEvent()
```

AST · строки 6583–6591

```
6585 Объявляет — UEdGraphNode* SelectedNode = GetSingleSelectedNode();
6587 Если (UK2Node_FunctionEntry* SelectedCallFunctionNode = Cast<UK2Node_FunctionEntry>(SelectedNode))
6589   Вызывает ConvertFunctionIfValid(SelectedCallFunctionNode)
```

<a id="sym-1043117"></a>

## FBlueprintEditor::ConvertFunctionIfValid

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6593 · function

```
bool FBlueprintEditor::ConvertFunctionIfValid(UK2Node_FunctionEntry * FuncEntryNode)
```

AST · строки 6593–6653

```
6595 Объявляет — FCompilerResultsLog LogResults;
6596 Объявляет — FMessageLog MessageLog("BlueprintLog");
6597 Объявляет — FText SpecificErrorMessage;
6599 Объявляет — UBlueprint* BlueprintObj = FuncEntryNode ? FuncEntryNode->GetBlueprint() : nullptr;
6601 Если (BlueprintObj && FuncEntryNode)
6603   Объявляет — UFunction* Func = FuncEntryNode->FindSignatureFunction();
6604   Вызывает check(Func)
6607   Если (UEdGraphSchema_K2::HasFunctionAnyOutputParameter(Func))
6609     Вызывает LogResults.Error(*LOCTEXT("FunctionHasOutput_Error", "A function can only be converted if it does not have any output parameters.").ToString())
6610     Записывает в SpecificErrorMessage значение LOCTEXT("FunctionHasOutput_Error_Title", "Function cannot have output parameters")
6613   Иначе
6613     Если (BlueprintObj->BlueprintType == BPTYPE_FunctionLibrary || BlueprintObj->BlueprintType == BPTYPE_MacroLibrary)
6615       Вызывает LogResults.Error(*LOCTEXT("BlueprintFunctionLibarary_Error", "Cannot convert functions from blueprint or macro libraries.").ToString())
6616       Записывает в SpecificErrorMessage значение LOCTEXT("BlueprintFunctionLibarary_Error_Title", "Cannot convert blueprint or macro library functions")
6619     Иначе
6619       Если (FuncEntryNode->FunctionReference.GetMemberName() == UEdGraphSchema_K2::FN_UserConstructionScript)
6621         Вызывает LogResults.Error(*LOCTEXT("ConvertConstructionScript_Error", "Cannot convert the construction script!").ToString())
6622         Записывает в SpecificErrorMessage значение LOCTEXT("ConvertConstructionScript_Error_Title", "Cannot convert construction script")
6625       Иначе
6625         Если (IsEditingAnimGraph())
6627           Вызывает LogResults.Error(*LOCTEXT("ConvertAnimGraph_Error", "Cannot convert functions on the anim graph!").ToString())
6628           Записывает в SpecificErrorMessage значение LOCTEXT("ConvertAnimGraph_Error_Title", "Cannot convert on the anim graph")
6630         Иначе
6632           Вызывает ConvertFunctionToEvent(FuncEntryNode)
6635 Иначе
6637   Вызывает LogResults.Error(*LOCTEXT("MultipleNodesSelectred_Error", "Only one node can be selected for conversion!").ToString())
6641 Если (LogResults.NumErrors)
6643   Вызывает MessageLog.NewPage(LOCTEXT("OnConvertEventToFunctionLabel", "Convert Event to Function"))
6644   Вызывает MessageLog.AddMessages(LogResults.Messages)
6646   Объявляет — FFormatNamedArguments Arguments;
6647   Вызывает Arguments.Add(TEXT("SpecificErrorMessage"), SpecificErrorMessage)
6648   Вызывает MessageLog.Notify(FText::Format(LOCTEXT("OnConvertEventToFunctionErrorMsg", "Convert Event to Function Failed!\n{SpecificErrorMessage}"), Arguments))
6652 Возвращает LogResults.NumErrors == 0
```

<a id="sym-1043118"></a>

## FBlueprintEditor::ConvertFunctionToEvent

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6655 · function

```
void FBlueprintEditor::ConvertFunctionToEvent(UK2Node_FunctionEntry * SelectedCallFunctionNode)
```

AST · строки 6655–6848

```
6657 Вызывает check(SelectedCallFunctionNode)
6658 Объявляет — UBlueprint* NodeBP = GetBlueprintObj();
6659 Объявляет — UEdGraph* FunctionGraph = SelectedCallFunctionNode->GetGraph();
6662 Объявляет — UFunction* Func = SelectedCallFunctionNode->FindSignatureFunction();
6663 Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(NodeBP);
6665 Если (Func && EventGraph && FunctionGraph)
6667   Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().ConvertFunctionToEvent->GetLabel());
6668   Вызывает NodeBP->Modify()
6669   Вызывает EventGraph->Modify()
6672   Объявляет — TArray<UK2Node_FunctionResult*> FunctionReturnNodes;
6673   Вызывает FunctionGraph->GetNodesOfClass(FunctionReturnNodes)
6674   Перебор — for (UK2Node_FunctionResult* Node : FunctionReturnNodes)
6676     Если (Node)
6678       Вызывает Node->BreakAllNodeLinks()
6683   Объявляет — TMap<FString, TSet<UEdGraphPin*>> EntryNodePinConnections;
6684   Вызывает FEdGraphUtilities::GetPinConnectionMap(SelectedCallFunctionNode, EntryNodePinConnections)
6686   Объявляет — FName EventName = Func->GetFName();
6687   Объявляет — UClass* const OverrideFuncClass = CastChecked<UClass>(Func->GetOuter())->GetAuthoritativeClass();
6689   Объявляет — UK2Node_Event* NewEventNode = nullptr;
6690   Объявляет — FVector2D SpawnPos = EventGraph->GetGoodPlaceForNewNode();
6693   Объявляет — UFunction* ParentFunction = FindUField<UFunction>(NodeBP->ParentClass, EventName);
6694   Объявляет — bool bIsOverrideFunc = Func->GetSuperFunction() || (ParentFunction != nullptr);
6695   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
6699   Если (bIsOverrideFunc || FBlueprintEditorUtils::IsInterfaceFunction(NodeBP, Func))
6701     Записывает в NewEventNode значение FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_Event>( EventGraph, SpawnPos, EK2NewNodeFlags::SelectNewNode, [EventName, OverrideFuncClass](UK2Node_Event* NewInstance) { NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass); NewInstance->bOverrideFunction = true; } )
6712   Иначе
6715     Объявляет — UEdGraphNode* NewNode = nullptr;
6716     Записывает в NewNode значение NewObject<UEdGraphNode>(EventGraph, UK2Node_CustomEvent::StaticClass())
6717     Вызывает NewNode->CreateNewGuid()
6719     Записывает в NewNode->NodePosX значение static_cast<int32>(SpawnPos.X)
6720     Записывает в NewNode->NodePosY значение static_cast<int32>(SpawnPos.Y)
6722     Вызывает NewNode->SetFlags(RF_Transactional)
6723     Вызывает NewNode->AllocateDefaultPins()
6724     Вызывает NewNode->PostPlacedNewNode()
6725     Вызывает EventGraph->Modify()
6727     Вызывает EventGraph->AddNode(NewNode, /*bFromUI =*/false, /*bSelectNewNode =*/false)
6729     Записывает в NewEventNode значение Cast<UK2Node_CustomEvent>(NewNode)
6730     Записывает в NewEventNode->CustomFunctionName значение EventName
6731     Записывает в NewEventNode->bOverrideFunction значение false
6734     Перебор — for (TSharedPtr<FUserPinInfo> Pin : SelectedCallFunctionNode->UserDefinedPins)
6736       Вызывает NewEventNode->CreateUserDefinedPin(Pin->PinName, Pin->PinType, Pin->DesiredPinDirection)
6739     Вызывает K2Schema->ReconstructNode(*NewEventNode)
6742   Вызывает check(NewEventNode)
6744   Объявляет — TArray<UK2Node_Variable*> AllVarNodes;
6745   Объявляет — TArray<UK2Node_Variable*> RemainingVarNodes;
6746   Вызывает FunctionGraph->GetNodesOfClass<UK2Node_Variable>(AllVarNodes)
6750   Перебор — for (UK2Node_Variable* VarNode : AllVarNodes)
6752     Вызывает check(VarNode)
6753     Объявляет — const FProperty* Property = VarNode->GetPropertyForVariable();
6754     Объявляет — const bool bIsInputParameter = Property && Property->HasAnyPropertyFlags(CPF_Parm) && !Property->HasAnyPropertyFlags(CPF_ReturnParm) ;
6760     Если (bIsInputParameter)
6762       Объявляет — TSet<UEdGraphPin*>* ConnectionsEntry = EntryNodePinConnections.Find(Property->GetName());
6763       Если (ensure(ConnectionsEntry))
6765         Объявляет — UEdGraphPin* ValuePin = VarNode->GetValuePin();
6766         Если (ensure(ValuePin))
6768           Перебор — for (UEdGraphPin* ConnectedPin : ValuePin->LinkedTo)
6770             Если (ensure(ConnectedPin))
6772               Вызывает ConnectionsEntry->Add(ConnectedPin)
6778       Вызывает VarNode->DestroyNode()
6780     Иначе
6782       Вызывает RemainingVarNodes.Add(VarNode)
6787   Если (SelectedCallFunctionNode->LocalVariables.Num() > 0)
6790     Перебор — for (const FBPVariableDescription& LocalVar : SelectedCallFunctionNode->LocalVariables)
6794       Объявляет — FName NewVarName = FBlueprintEditorUtils::FindNewVariableIndex(NodeBP, LocalVar.VarName) == INDEX_NONE ? LocalVar.VarName : FBlueprintEditorUtils::FindUniqueKismetName(NodeBP, LocalVar.VarName.ToString());
6797       Если (FBlueprintEditorUtils::AddMemberVariable(NodeBP, NewVarName, LocalVar.VarType, LocalVar.DefaultValue))
6800         Объявляет — const FGuid NewVarGuid = FBlueprintEditorUtils::FindMemberVariableGuidByName(NodeBP, NewVarName);
6802         Перебор — for (UK2Node_Variable* VarNode : RemainingVarNodes)
6804           Если (VarNode->GetVarName() == LocalVar.VarName)
6806             Вызывает VarNode->Modify()
6807             Вызывает VarNode->VariableReference.SetDirect(NewVarName, NewVarGuid, nullptr, true)
6815   Объявляет — TSet<UEdGraphNode*> ExpandedNodes;
6817   Объявляет — UEdGraphNode* Entry = nullptr;
6818   Объявляет — UEdGraphNode* Result = nullptr;
6819   Вызывает FunctionGraph->Modify()
6820   Вызывает MoveNodesToGraph(MutableView(FunctionGraph->Nodes), EventGraph, ExpandedNodes, &Entry, &Result, false)
6822   Вызывает MoveNodesToAveragePos(ExpandedNodes, FVector2D(SpawnPos.X + 500.0f, SpawnPos.Y))
6824   Если (Entry)
6826     Вызывает Entry->DestroyNode()
6829   Если (Result)
6831     Вызывает Result->DestroyNode()
6835   Вызывает FEdGraphUtilities::ReconnectPinMap(NewEventNode, EntryNodePinConnections)
6838   Вызывает FEdGraphUtilities::CopyPinDefaults(SelectedCallFunctionNode, NewEventNode)
6841   Вызывает FBlueprintEditorUtils::RemoveGraph(NodeBP, FunctionGraph, EGraphRemoveFlags::Recompile)
6842   Вызывает FunctionGraph->MarkAsGarbage()
6843   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(NodeBP)
6846   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewEventNode, false)
```

<a id="sym-1043119"></a>

## FBlueprintEditor::ConvertFunctionToEvent::__anone448290e1002

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6706 · function

```
FBlueprintEditor::ConvertFunctionToEvent::__anone448290e1002(UK2Node_Event* NewInstance)
```

Лямбда AST · строки 6706–6709

```
6705 Захват лямбды — [EventName, OverrideFuncClass]
6707 Вызывает NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass)
6708 Записывает в NewInstance->bOverrideFunction значение true
```

<a id="sym-1043120"></a>

## FBlueprintEditor::CanConvertEventToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6850 · function

```
bool FBlueprintEditor::CanConvertEventToFunction() const
```

AST · строки 6850–6860

```
6853 Объявляет — UEdGraphNode* SelectedNode = GetSingleSelectedNode();
6854 Если (SelectedNode && SelectedNode->IsA<UK2Node_Event>())
6856   Возвращает true
6859 Возвращает false
```

<a id="sym-1043121"></a>

## FBlueprintEditor::ConvertEventIfValid

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6862 · function

```
bool FBlueprintEditor::ConvertEventIfValid(UK2Node_Event * EventToConv)
```

AST · строки 6862–6909

```
6864 Объявляет — FCompilerResultsLog LogResults;
6865 Объявляет — FMessageLog MessageLog("BlueprintLog");
6866 Объявляет — FText SpecificErrorMessage;
6868 Если (EventToConv)
6870   Объявляет — UFunction* const Func = FFunctionFromNodeHelper::FunctionFromNode(EventToConv);
6873   Если (FBlueprintEditorUtils::IsInterfaceFunction(GetBlueprintObj(), Func) || EventToConv->IsInterfaceEventNode())
6875     Вызывает LogResults.Error(*LOCTEXT("EventIsOnInterface_Error", "Only non-interface events can be converted to functions!").ToString())
6876     Записывает в SpecificErrorMessage значение LOCTEXT("EventIsOnInterface_Error_Title", "Cannot convert interface events")
6879   Иначе
6879     Если (IsEditingAnimGraph())
6881       Вызывает LogResults.Error(*LOCTEXT("ConvertAnimGraphEvent_Error", "Cannot convert events on the anim graph!").ToString())
6882       Записывает в SpecificErrorMessage значение LOCTEXT("ConvertAnimGraphEvent_Error_Title", "Cannot convert on the anim graph")
6884     Иначе
6886       Вызывает ConvertEventToFunction(EventToConv)
6889 Иначе
6891   Записывает в SpecificErrorMessage значение LOCTEXT("MultipleNodesSelectred_Error_Title", "Only one node can be selected for conversion")
6892   Вызывает LogResults.Error(*LOCTEXT("MultipleNodesSelectred_Error", "Only one node can be selected for conversion!").ToString())
6896 Если (LogResults.NumErrors)
6898   Вызывает MessageLog.NewPage(LOCTEXT("OnConvertEventToFunctionLabel", "Convert Event to Function"))
6899   Вызывает MessageLog.AddMessages(LogResults.Messages)
6902   Объявляет — FFormatNamedArguments Arguments;
6903   Вызывает Arguments.Add(TEXT("SpecificErrorMessage"), SpecificErrorMessage)
6904   Вызывает MessageLog.Notify(FText::Format(LOCTEXT("OnConvertEventToFunctionErrorMsg", "Convert Event to Function Failed!\n{SpecificErrorMessage}"), Arguments))
6908 Возвращает LogResults.NumErrors == 0
```

<a id="sym-1043122"></a>

## FBlueprintEditor::OnConvertEventToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6911 · function

```
void FBlueprintEditor::OnConvertEventToFunction()
```

AST · строки 6911–6919

```
6913 Объявляет — UEdGraphNode* SelectedNode = GetSingleSelectedNode();
6915 Если (UK2Node_Event* SelectedEventNode = Cast<UK2Node_Event>(SelectedNode))
6917   Вызывает ConvertEventIfValid(SelectedEventNode)
```

<a id="sym-1043123"></a>

## FBlueprintEditor::ConvertEventToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 6921 · function

```
void FBlueprintEditor::ConvertEventToFunction(UK2Node_Event * SelectedEventNode)
```

AST · строки 6921–7099

```
6923 Если (SelectedEventNode)
6925   Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().ConvertEventToFunction->GetLabel());
6927   Объявляет — UBlueprint* const NodeBP = GetBlueprintObj();
6928   Вызывает NodeBP->Modify()
6930   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
6933   Вызывает Schema->ReconstructNode(*SelectedEventNode)
6936   Объявляет — TMap<FString, TSet<UEdGraphPin*>> PinConnections;
6937   Вызывает FEdGraphUtilities::GetPinConnectionMap(SelectedEventNode, PinConnections)
6939   Объявляет — TArray<UEdGraphNode*> CollapsableNodes = GetAllConnectedNodes(SelectedEventNode);
6941   Объявляет — UFunction* const FunctionSig = FFunctionFromNodeHelper::FunctionFromNode(SelectedEventNode);
6942   Объявляет — UEdGraph* const SourceGraph = SelectedEventNode->GetGraph();
6943   Объявляет — const FName OriginalEventName = SelectedEventNode->GetFunctionName();
6945   Если (FunctionSig && SourceGraph)
6947     Вызывает SourceGraph->Modify()
6950     Объявляет — UFunction* ParentFunction = FindUField<UFunction>(NodeBP->ParentClass, OriginalEventName);
6951     Объявляет — const bool bIsOverrideFunc = FunctionSig->GetSuperFunction() || (ParentFunction != nullptr);
6952     Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(NodeBP, OriginalEventName);
6956     Объявляет — UEdGraph* NewGraph = nullptr;
6957     Объявляет — static const FString TempFuncGraph = "TEMP_FUNC_GRAPH";
6958     Объявляет — const FName TempFuncGraphName = FBlueprintEditorUtils::GenerateUniqueGraphName(NodeBP, TempFuncGraph);
6959     Записывает в NewGraph значение FBlueprintEditorUtils::CreateNewGraph(NodeBP, TempFuncGraphName, SourceGraph->GetClass(), SourceGraph->GetSchema() ? SourceGraph->GetSchema()->GetClass() : Schema->GetClass())
6961     Если (bIsOverrideFunc)
6963       Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(NodeBP, NewGraph, /*bIsUserCreated=*/ false, OverrideFuncClass)
6965     Иначе
6967       Вызывает FBlueprintEditorUtils::AddFunctionGraph<UFunction>(NodeBP, NewGraph, /*bIsUserCreated=*/ true, FunctionSig)
6971     Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
6972     Вызывает NewGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes)
6973     Вызывает check(EntryNodes.Num() > 0)
6974     Объявляет — UK2Node_FunctionEntry* NewEntryNode = EntryNodes[0];
6977     Если (bIsOverrideFunc && NewEntryNode)
6979       Объявляет — FGuid GraphGuid;
6980       Вызывает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(FBlueprintEditorUtils::GetMostUpToDateClass(OverrideFuncClass), OriginalEventName, /* Out */GraphGuid)
6983       Вызывает NewEntryNode->FunctionReference.SetExternalMember(OriginalEventName, SelectedEventNode->EventReference.GetMemberParentClass(), GraphGuid)
6984       Вызывает Schema->ReconstructNode(*NewEntryNode)
6987     Вызывает NewGraph->Modify()
6989     Объявляет — UEdGraphNode* InvalidNode = nullptr;
6990     Объявляет — FCompilerResultsLog LogResults;
6993     Перебор — for (UEdGraphNode* const Node : CollapsableNodes)
6995       Если (Node && (!Schema->CanEncapuslateNode(*Node) || !Node->CanPasteHere(NewGraph)))
6998         Вызывает LogResults.Error(*LOCTEXT("InvalidNode_Error", "@@ cannot be placed in function graph").ToString(), Node)
6999         Записывает в InvalidNode значение Node
7004     Если (InvalidNode != nullptr)
7006       Объявляет — FMessageLog MessageLog("BlueprintLog");
7007       Вызывает MessageLog.NewPage(LOCTEXT("OnConvertEventToFunctionLabel", "Convert Event to Function"))
7008       Вызывает MessageLog.AddMessages(LogResults.Messages)
7009       Вызывает MessageLog.Notify(LOCTEXT("OnConvertEventToFunctionError", "Convert Event to Function Failed!"))
7011       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(InvalidNode, false)
7014       Вызывает FBlueprintEditorUtils::RemoveGraph(NodeBP, NewGraph)
7015       Вызывает NewGraph->MarkAsGarbage()
7016       Завершает вызов без значения
7020     Объявляет — TArray<UK2Node_FunctionResult*> FunctionReturnNodes;
7021     Вызывает NewGraph->GetNodesOfClass(FunctionReturnNodes)
7022     Перебор — for (UK2Node_FunctionResult* Node : FunctionReturnNodes)
7024       Если (Node)
7026         Вызывает Node->DestroyNode()
7032     Объявляет — UEdGraphPin* DelegatePin = SelectedEventNode->FindPin(UK2Node_Event::DelegateOutputName);
7033     Если (DelegatePin)
7035       Вызывает DelegatePin->BreakAllPinLinks()
7040     Объявляет — UEdGraphNode* Entry = nullptr;
7041     Объявляет — UEdGraphNode* Result = nullptr;
7042     Объявляет — TSet<UEdGraphNode*> ExpandedNodes;
7043     Вызывает MoveNodesToGraph(CollapsableNodes, NewGraph, ExpandedNodes, &Entry, &Result)
7046     Если (NewEntryNode)
7048       Вызывает FEdGraphUtilities::ReconnectPinMap(NewEntryNode, PinConnections)
7049       Вызывает FEdGraphUtilities::CopyPinDefaults(SelectedEventNode, NewEntryNode)
7051       Вызывает MoveNodesToAveragePos(ExpandedNodes, FVector2D(NewEntryNode->NodePosX + 500.0f, NewEntryNode->NodePosY))
7053     Иначе
7055       Вызывает MoveNodesToAveragePos(ExpandedNodes, NewGraph->GetGoodPlaceForNewNode())
7058     Вызывает FBlueprintEditorUtils::UpdateTransactionalFlags(NodeBP)
7060     Объявляет — FVector2D NewFuncCallSpawn( SelectedEventNode->NodePosX, SelectedEventNode->NodePosY );
7062     Вызывает FBlueprintEditorUtils::RemoveNode(NodeBP, SelectedEventNode, /* bDontRecompile= */ true)
7065     Объявляет — const FString OriginalEventNameString = OriginalEventName.ToString();
7068     Объявляет — UObject* ExistingObject = StaticFindObject(/*Class=*/ nullptr, NodeBP, *OriginalEventNameString, EFindObjectFlags::ExactClass);
7069     Если (ExistingObject)
7071       Вызывает check(ExistingObject->GetOuter() == NewGraph->GetOuter())
7073       Вызывает ExistingObject->Rename(nullptr, nullptr, REN_DontCreateRedirectors)
7077     Вызывает FBlueprintEditorUtils::RenameGraph(NewGraph, *OriginalEventNameString)
7080     Объявляет — UFunction* const NewFunction = FindUField<UFunction>(NodeBP->SkeletonGeneratedClass, OriginalEventName);
7081     Если (NewFunction && NewFunction->HasAllFunctionFlags(FUNC_BlueprintCallable))
7083       Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
7084       Объявляет — UEdGraphNode* OutFunctionNode = UBlueprintFunctionNodeSpawner::Create(NewFunction)->Invoke(SourceGraph, Bindings, NewFuncCallSpawn);
7085       Если (NewEntryNode)
7087         Вызывает FEdGraphUtilities::CopyPinDefaults(NewEntryNode, OutFunctionNode)
7089       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(OutFunctionNode, false)
7091     Иначе
7091       Если (NewEntryNode)
7093         Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewEntryNode, false)
7097   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(NodeBP)
```

<a id="sym-1043124"></a>

## FBlueprintEditor::GetAllConnectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7101 · function

```
TArray<UEdGraphNode * > FBlueprintEditor::GetAllConnectedNodes(UEdGraphNode * const SourceNode) const
```

AST · строки 7101–7152

```
7103 Объявляет — TArray<UEdGraphNode*> OutNodes;
7105 Если (SourceNode == nullptr)
7107   Возвращает OutNodes
7110 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
7112 Объявляет — TQueue<UEdGraphNode*> Queue;
7113 Вызывает Queue.Enqueue(SourceNode)
7115 Объявляет — TMap<int32, UEdGraphNode*> VisitedNodes;
7116 Вызывает VisitedNodes.Add(SourceNode->GetUniqueID(), SourceNode)
7118 Цикл с условием — while (!Queue.IsEmpty())
7120   Объявляет — UEdGraphNode* Current = nullptr;
7121   Вызывает Queue.Dequeue(Current)
7123   Если (Current != nullptr)
7126     Если (Current != SourceNode)
7128       Вызывает OutNodes.Add(Current)
7132     Перебор — for (UEdGraphPin* CurrentPin : Current->Pins)
7135       Перебор — for (UEdGraphPin* LinkedPin : CurrentPin->LinkedTo)
7137         Объявляет — UEdGraphNode* OwningNode = LinkedPin->GetOwningNode();
7140         Если (OwningNode && !VisitedNodes.Contains(OwningNode->GetUniqueID()))
7143           Вызывает VisitedNodes.Add(OwningNode->GetUniqueID(), OwningNode)
7144           Вызывает Queue.Enqueue(OwningNode)
7151 Возвращает OutNodes
```

<a id="sym-1043125"></a>

## FBlueprintEditor::OnAlignTop

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7154 · function

```
void FBlueprintEditor::OnAlignTop()
```

AST · строки 7154–7161

```
7156 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7157 Если (FocusedGraphEd.IsValid())
7159   Вызывает FocusedGraphEd->OnAlignTop()
```

<a id="sym-1043126"></a>

## FBlueprintEditor::OnAlignMiddle

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7163 · function

```
void FBlueprintEditor::OnAlignMiddle()
```

AST · строки 7163–7170

```
7165 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7166 Если (FocusedGraphEd.IsValid())
7168   Вызывает FocusedGraphEd->OnAlignMiddle()
```

<a id="sym-1043127"></a>

## FBlueprintEditor::OnAlignBottom

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7172 · function

```
void FBlueprintEditor::OnAlignBottom()
```

AST · строки 7172–7179

```
7174 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7175 Если (FocusedGraphEd.IsValid())
7177   Вызывает FocusedGraphEd->OnAlignBottom()
```

<a id="sym-1043128"></a>

## FBlueprintEditor::OnAlignLeft

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7181 · function

```
void FBlueprintEditor::OnAlignLeft()
```

AST · строки 7181–7188

```
7183 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7184 Если (FocusedGraphEd.IsValid())
7186   Вызывает FocusedGraphEd->OnAlignLeft()
```

<a id="sym-1043129"></a>

## FBlueprintEditor::OnAlignCenter

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7190 · function

```
void FBlueprintEditor::OnAlignCenter()
```

AST · строки 7190–7197

```
7192 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7193 Если (FocusedGraphEd.IsValid())
7195   Вызывает FocusedGraphEd->OnAlignCenter()
```

<a id="sym-1043130"></a>

## FBlueprintEditor::OnAlignRight

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7199 · function

```
void FBlueprintEditor::OnAlignRight()
```

AST · строки 7199–7206

```
7201 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7202 Если (FocusedGraphEd.IsValid())
7204   Вызывает FocusedGraphEd->OnAlignRight()
```

<a id="sym-1043131"></a>

## FBlueprintEditor::OnStraightenConnections

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7208 · function

```
void FBlueprintEditor::OnStraightenConnections()
```

AST · строки 7208–7215

```
7210 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7211 Если (FocusedGraphEd.IsValid())
7213   Вызывает FocusedGraphEd->OnStraightenConnections()
```

<a id="sym-1043132"></a>

## FBlueprintEditor::OnDistributeNodesH

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7217 · function

```
void FBlueprintEditor::OnDistributeNodesH()
```

AST · строки 7217–7224

```
7219 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7220 Если (FocusedGraphEd.IsValid())
7222   Вызывает FocusedGraphEd->OnDistributeNodesH()
```

<a id="sym-1043133"></a>

## FBlueprintEditor::OnDistributeNodesV

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7226 · function

```
void FBlueprintEditor::OnDistributeNodesV()
```

AST · строки 7226–7233

```
7228 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7229 Если (FocusedGraphEd.IsValid())
7231   Вызывает FocusedGraphEd->OnDistributeNodesV()
```

<a id="sym-1043134"></a>

## FBlueprintEditor::OnStackNodesH

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7235 · function

```
void FBlueprintEditor::OnStackNodesH()
```

AST · строки 7235–7242

```
7237 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7238 Если (FocusedGraphEd.IsValid())
7240   Вызывает FocusedGraphEd->OnStackNodesH()
```

<a id="sym-1043135"></a>

## FBlueprintEditor::OnStackNodesV

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7244 · function

```
void FBlueprintEditor::OnStackNodesV()
```

AST · строки 7244–7251

```
7246 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7247 Если (FocusedGraphEd.IsValid())
7249   Вызывает FocusedGraphEd->OnStackNodesV()
```

<a id="sym-1043136"></a>

## FBlueprintEditor::SelectAllNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7253 · function

```
void FBlueprintEditor::SelectAllNodes()
```

AST · строки 7253–7260

```
7255 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7256 Если (FocusedGraphEd.IsValid())
7258   Вызывает FocusedGraphEd->SelectAllNodes()
```

<a id="sym-1043137"></a>

## FBlueprintEditor::CanSelectAllNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7262 · function

```
bool FBlueprintEditor::CanSelectAllNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7262–7265

```
7264 Возвращает true
```

<a id="sym-1043138"></a>

## FBlueprintEditor::DeleteSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7267 · function

```
void FBlueprintEditor::DeleteSelectedNodes()
```

AST · строки 7267–7365

```
7269 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7270 Если (!FocusedGraphEd.IsValid())
7272   Завершает вызов без значения
7275 Объявляет — const FScopedTransaction Transaction( FGenericCommands::Get().Delete->GetDescription() );
7276 Вызывает FocusedGraphEd->GetCurrentGraph()->Modify()
7278 Объявляет — bool bNeedToModifyStructurally = false;
7280 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7282 Вызывает SetUISelectionState(NAME_None)
7284 Если (FocusedGraphEd)
7286   Вызывает FocusedGraphEd->ClearSelectionSet()
7292 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( SelectedNodes ); NodeIt; ++NodeIt)
7294   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
7296     Если (Node->CanUserDeleteNode())
7298       Объявляет — auto CloseAllDocumentsTab = [this](const UEdGraphNode* InNode) { TArray<UObject*> NodesToClose; GetObjectsWithOuter(InNode, NodesToClose); for (UObject* Node : NodesToClose) { UEdGraph* NodeGraph = Cast<UEdGraph>(Node); if (NodeGraph) { CloseDocumentTab(NodeGraph); } } };
7313       Если (Node->GetSubGraphs().Num() > 0)
7315         Вызывает CloseAllDocumentsTab(Node)
7322 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( SelectedNodes ); NodeIt; ++NodeIt)
7324   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
7326     Если (Node->CanUserDeleteNode())
7328       Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
7329       Если (K2Node != nullptr && K2Node->NodeCausesStructuralBlueprintChange())
7331         Записывает в bNeedToModifyStructurally значение true
7334       Если (Node->GetSubGraphs().Num() > 0)
7336         Вызывает DocumentManager->CleanInvalidTabs()
7338       Иначе
7338         Если (UK2Node_Timeline* TimelineNode = Cast<UK2Node_Timeline>(*NodeIt))
7340           Вызывает DocumentManager->CleanInvalidTabs()
7342       Вызывает AnalyticsTrackNodeEvent( GetBlueprintObj(), Node, true )
7345       Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
7347         Вызывает ReconnectExecPins(K2Node)
7350       Вызывает FBlueprintEditorUtils::RemoveNode(GetBlueprintObj(), Node, true)
7355 Если (bNeedToModifyStructurally)
7357   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
7359 Иначе
7361   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprintObj())
```

<a id="sym-1043139"></a>

## FBlueprintEditor::DeleteSelectedNodes::__anone448290e1102

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7299 · function

```
FBlueprintEditor::DeleteSelectedNodes::__anone448290e1102(const UEdGraphNode* InNode)
```

Лямбда AST · строки 7299–7310

```
7298 Захват лямбды — [this]
7300 Объявляет — TArray<UObject*> NodesToClose;
7301 Вызывает GetObjectsWithOuter(InNode, NodesToClose)
7302 Перебор — for (UObject* Node : NodesToClose)
7304   Объявляет — UEdGraph* NodeGraph = Cast<UEdGraph>(Node);
7305   Если (NodeGraph)
7307     Вызывает CloseDocumentTab(NodeGraph)
```

<a id="sym-1043140"></a>

## FBlueprintEditor::ReconnectExecPins

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7367 · function

```
void FBlueprintEditor::ReconnectExecPins(UK2Node * Node)
```

AST · строки 7367–7407

```
7369 Если (!Node)
7371   Завершает вызов без значения
7374 Объявляет — UEdGraphPin* ExecPin = nullptr;
7375 Объявляет — UEdGraphPin* ThenPin = nullptr;
7378 Если (UK2Node_Knot* KnotNode = Cast<UK2Node_Knot>(Node))
7380   Записывает в ExecPin значение KnotNode->GetInputPin()
7381   Записывает в ThenPin значение KnotNode->GetOutputPin()
7383 Иначе
7383   Если (!Node->IsNodePure())
7385     Записывает в ExecPin значение Node->GetExecPin()
7388     Записывает в ThenPin значение Node->FindPin(UEdGraphSchema_K2::PN_Then)
7393 Если (ExecPin && ThenPin)
7396   Перебор — for (UEdGraphPin* const IncomingConnectionPin : ExecPin->LinkedTo)
7398     Если (IncomingConnectionPin)
7400       Перебор — for (UEdGraphPin* const ConnectedCompletePin : ThenPin->LinkedTo)
7402         Вызывает IncomingConnectionPin->MakeLinkTo(ConnectedCompletePin)
```

<a id="sym-1043141"></a>

## FBlueprintEditor::CanDeleteNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7409 · function

```
bool FBlueprintEditor::CanDeleteNodes() const
```

AST · строки 7409–7430

```
7411 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7413 Объявляет — bool bCanUserDeleteNode = false;
7415 Если (IsEditable(GetFocusedGraph()) && SelectedNodes.Num() > 0)
7417   Перебор — for( UObject* NodeObject : SelectedNodes )
7420     Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(NodeObject);
7421     Если (Node->CanUserDeleteNode())
7423       Записывает в bCanUserDeleteNode значение true
7424       Выходит из ближайшего цикла или switch — break;
7429 Возвращает bCanUserDeleteNode
```

<a id="sym-1043142"></a>

## FBlueprintEditor::DeleteSelectedDuplicatableNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7432 · function

```
void FBlueprintEditor::DeleteSelectedDuplicatableNodes()
```

AST · строки 7432–7472

```
7435 Объявляет — const FGraphPanelSelectionSet OldSelectedNodes = GetSelectedNodes();
7438 Объявляет — FGraphPanelSelectionSet CurrentSelection;
7439 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7440 Если (FocusedGraphEd.IsValid())
7442   Вызывает FocusedGraphEd->ClearSelectionSet()
7444   Объявляет — FGraphPanelSelectionSet RemainingNodes;
7445   Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
7447     Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
7448     Если ((Node != nullptr) && Node->CanDuplicateNode())
7450       Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
7452     Иначе
7454       Вызывает RemainingNodes.Add(Node)
7459   Вызывает DeleteSelectedNodes()
7462   Вызывает FocusedGraphEd->ClearSelectionSet()
7464   Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(RemainingNodes); SelectedIter; ++SelectedIter)
7466     Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
7468       Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
```

<a id="sym-1043143"></a>

## FBlueprintEditor::CutSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7474 · function

```
void FBlueprintEditor::CutSelectedNodes()
```

AST · строки 7474–7479

```
7476 Вызывает CopySelectedNodes()
7478 Вызывает DeleteSelectedDuplicatableNodes()
```

<a id="sym-1043144"></a>

## FBlueprintEditor::CanCutNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7481 · function

```
bool FBlueprintEditor::CanCutNodes() const
```

AST · строки 7481–7484

```
7483 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-1043145"></a>

## FBlueprintEditor::CopySelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7486 · function

```
void FBlueprintEditor::CopySelectedNodes()
```

AST · строки 7486–7503

```
7489 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7491 Объявляет — FString ExportedText;
7493 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
7495   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
7497     Вызывает Node->PrepareForCopying()
7501 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, /*out*/ ExportedText)
7502 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-1043146"></a>

## FBlueprintEditor::CanCopyNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7505 · function

```
bool FBlueprintEditor::CanCopyNodes() const
```

AST · строки 7505–7518

```
7508 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7509 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
7511   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
7512   Если ((Node != nullptr) && Node->CanDuplicateNode())
7514     Возвращает true
7517 Возвращает false
```

<a id="sym-1043147"></a>

## FBlueprintEditor::PasteNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7520 · function

```
void FBlueprintEditor::PasteNodes()
```

AST · строки 7520–7537

```
7523 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7524 Если (!FocusedGraphEd.IsValid())
7526   Завершает вызов без значения
7529 Вызывает PasteNodesHere(FocusedGraphEd->GetCurrentGraph(), FocusedGraphEd->GetPasteLocation2f())
7532 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
7533 Если (BlueprintObj->PreCompileLog.IsValid())
7535   Вызывает DumpMessagesToCompilerLog(BlueprintObj->PreCompileLog->Messages, true)
```

<a id="sym-1043148"></a>

## FUpdatePastedNodes::FUpdatePastedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7556 · function

```
FUpdatePastedNodes::FUpdatePastedNodes(UClass * InCurrentClass,TSet<UEdGraphNode * > & InPastedNodes,UEdGraph * InDestinationGraph)
```

AST · строки 7556–7563

```
7557 Инициализирует — : CurrentClass(InCurrentClass) , Graph(InDestinationGraph) , PastedNodes(InPastedNodes) , K2Schema(GetDefault<UEdGraphSchema_K2>())
7562 Вызывает check(InCurrentClass && InDestinationGraph && K2Schema)
```

<a id="sym-1043149"></a>

## FUpdatePastedNodes::ReplaceAll

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7569 · function

```
void FUpdatePastedNodes::ReplaceAll()
```

AST · строки 7569–7607

```
7571 Перебор — for(UEdGraphNode* PastedNode : PastedNodes)
7573   Если (UK2Node_CallFunctionOnMember* CallOnMember = Cast<UK2Node_CallFunctionOnMember>(PastedNode))
7575     Если (UEdGraphPin* TargetInPin = CallOnMember->FindPin(UEdGraphSchema_K2::PN_Self))
7577       Объявляет — const UClass* TargetClass = Cast<const UClass>(TargetInPin->PinType.PinSubCategoryObject.Get());
7579       Объявляет — const bool bTargetIsNullOrSingleLinked = (TargetInPin->LinkedTo.Num() == 1) || (!TargetInPin->LinkedTo.Num() && !TargetInPin->DefaultObject);
7582       Объявляет — const bool bCanCurrentBlueprintReplace = TargetClass && CurrentClass->IsChildOf(TargetClass) // If current class if of the same type, it has the called member && (!CallOnMember->MemberVariableToCallOn.IsSelfContext() && (TargetClass != CurrentClass)) // Make sure the class isn't self, using a explicit check in case the class hasn't been compiled since the member was added && bTargetIsNullOrSingleLinked;
7587       Если (bCanCurrentBlueprintReplace)
7589         Объявляет — UEdGraphNode* TargetNode = TargetInPin->LinkedTo.Num() ? TargetInPin->LinkedTo[0]->GetOwningNode() : nullptr;
7590         Объявляет — UK2Node_Literal* TargetLiteralNode = Cast<UK2Node_Literal>(TargetNode);
7592         Объявляет — const bool bPastedNodeShouldBeReplacedWithTarget = TargetLiteralNode && !TargetLiteralNode->GetObjectRef() //The node delivering target actor is invalid && PastedNodes.Contains(TargetLiteralNode);
7595         Объявляет — const bool bPastedNodeShouldBeReplacedWithoutTarget = !TargetNode || !PastedNodes.Contains(TargetNode);
7597         Если (bPastedNodeShouldBeReplacedWithTarget || bPastedNodeShouldBeReplacedWithoutTarget)
7599           Вызывает Replace(TargetLiteralNode, CallOnMember)
7606 Вызывает UpdatePastedCollection()
```

<a id="sym-1043150"></a>

## FUpdatePastedNodes::UpdatePastedCollection

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7611 · function

```
void FUpdatePastedNodes::UpdatePastedCollection()
```

AST · строки 7611–7634

```
7613 Перебор — for (UK2Node_Literal* ReplacedTarget : ReplacedTargets)
7615   Если (ReplacedTarget && ReplacedTarget->GetValuePin() && !ReplacedTarget->GetValuePin()->LinkedTo.Num())
7617     Вызывает PastedNodes.Remove(ReplacedTarget)
7618     Вызывает Graph->RemoveNode(ReplacedTarget)
7621 Перебор — for (UK2Node_CallFunctionOnMember* ReplacedFunction : ReplacedFunctions)
7623   Вызывает PastedNodes.Remove(ReplacedFunction)
7624   Вызывает Graph->RemoveNode(ReplacedFunction)
7626 Перебор — for (UK2Node_VariableGet* AddedTarget : AddedTargets)
7628   Вызывает PastedNodes.Add(AddedTarget)
7630 Перебор — for (UK2Node_CallFunction* AddedFunction : AddedFunctions)
7632   Вызывает PastedNodes.Add(AddedFunction)
```

<a id="sym-1043151"></a>

## FUpdatePastedNodes::MoveAllLinksExeptSelf

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7636 · function

```
bool FUpdatePastedNodes::MoveAllLinksExeptSelf(UK2Node * NewNode,UK2Node * OldNode)
```

AST · строки 7636–7661

```
7638 Объявляет — bool bResult = true;
7639 Перебор — for(UEdGraphPin* OldPin : OldNode->Pins)
7641   Если (OldPin && (OldPin->PinName != UEdGraphSchema_K2::PN_Self))
7643     Объявляет — UEdGraphPin* NewPin = NewNode->FindPin(OldPin->PinName);
7644     Если (NewPin)
7646       Если (!K2Schema->MovePinLinks(*OldPin, *NewPin).CanSafeConnect())
7648         Вызывает UE_LOGF(LogBlueprint, Error, "FUpdatePastedNodes: Cannot connect pin '%ls' node '%ls'", *OldPin->PinName.ToString(), *OldNode->GetName())
7650         Записывает в bResult значение false
7653     Иначе
7655       Вызывает UE_LOGF(LogBlueprint, Error, "FUpdatePastedNodes: Cannot find pin '%ls'", *OldPin->PinName.ToString())
7656       Записывает в bResult значение false
7660 Возвращает bResult
```

<a id="sym-1043152"></a>

## FUpdatePastedNodes::InitializeNewNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7663 · function

```
void FUpdatePastedNodes::InitializeNewNode(UK2Node * NewNode,UK2Node * OldNode,int32 NodePosX=0,int32 NodePosY=0)
```

AST · строки 7663–7671

```
7665 Записывает в NewNode->NodePosX значение OldNode ? OldNode->NodePosX : NodePosX
7666 Записывает в NewNode->NodePosY значение OldNode ? OldNode->NodePosY : NodePosY
7667 Вызывает NewNode->SetFlags(RF_Transactional)
7668 Вызывает Graph->AddNode(NewNode, false, false)
7669 Вызывает NewNode->PostPlacedNewNode()
7670 Вызывает NewNode->AllocateDefaultPins()
```

<a id="sym-1043153"></a>

## FUpdatePastedNodes::Replace

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7673 · function

```
bool FUpdatePastedNodes::Replace(UK2Node_Literal * OldTarget,UK2Node_CallFunctionOnMember * OldCall)
```

AST · строки 7673–7730

```
7675 Объявляет — bool bResult = true;
7676 Вызывает check(OldCall)
7678 Объявляет — UK2Node_VariableGet* NewTarget = nullptr;
7680 Объявляет — const FProperty* Property = OldCall->MemberVariableToCallOn.ResolveMember<FProperty>();
7681 Перебор — for (UK2Node_VariableGet* AddedTarget : AddedTargets)
7683   Если (AddedTarget && (Property == AddedTarget->VariableReference.ResolveMember<FProperty>(CurrentClass)))
7685     Записывает в NewTarget значение AddedTarget
7686     Выходит из ближайшего цикла или switch — break;
7690 Если (!NewTarget)
7692   Записывает в NewTarget значение NewObject<UK2Node_VariableGet>(Graph)
7693   Вызывает check(NewTarget)
7694   Вызывает NewTarget->SetFromProperty(Property, true, Property->GetOwnerClass())
7695   Вызывает AddedTargets.Add(NewTarget)
7696   Объявляет — const int32 AutoNodeOffsetX = 160;
7697   Вызывает InitializeNewNode(NewTarget, OldTarget, OldCall->NodePosX - AutoNodeOffsetX, OldCall->NodePosY)
7700 Если (OldTarget)
7702   Вызывает ReplacedTargets.Add(OldTarget)
7705 Объявляет — UK2Node_CallFunction* NewCall = NewObject<UK2Node_CallFunction>(Graph);
7706 Вызывает check(NewCall)
7707 Вызывает NewCall->SetFromFunction(OldCall->GetTargetFunction())
7708 Вызывает InitializeNewNode(NewCall, OldCall)
7709 Вызывает AddedFunctions.Add(NewCall)
7711 Если (!MoveAllLinksExeptSelf(NewCall, OldCall))
7713   Записывает в bResult значение false
7716 Если (NewTarget)
7718   Объявляет — UEdGraphPin* SelfPin = NewCall->FindPinChecked(UEdGraphSchema_K2::PN_Self);
7719   Если (!K2Schema->TryCreateConnection(SelfPin, NewTarget->GetValuePin()))
7721     Вызывает UE_LOGF(LogBlueprint, Error, "FUpdatePastedNodes: Cannot connect new self.")
7722     Записывает в bResult значение false
7726 Вызывает OldCall->BreakAllNodeLinks()
7728 Вызывает ReplacedFunctions.Add(OldCall)
7729 Возвращает bResult
```

<a id="sym-1043154"></a>

## FBlueprintEditor::PasteNodesHere

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7733 · function

```
void FBlueprintEditor::PasteNodesHere(class UEdGraph * DestinationGraph,const FVector2f & GraphLocation)
```

AST · строки 7733–7885

```
7736 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7737 Если (!FocusedGraphEd.IsValid())
7739   Завершает вызов без значения
7742 Объявляет — bool bNeedToModifyStructurally = false;
7744 Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
7745 Вызывает DestinationGraph->Modify()
7748 Вызывает SetUISelectionState(NAME_None)
7751 Объявляет — FString TextToImport;
7752 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
7755 Объявляет — TSet<UEdGraphNode*> PastedNodes;
7756 Вызывает FEdGraphUtilities::ImportNodesFromText(DestinationGraph, TextToImport, /*out*/ PastedNodes)
7759 Если (NewDocument_IsVisibleForType(CGT_NewFunctionGraph))
7762   Объявляет — TArray<UK2Node_CallFunction*> FixupNodes;
7763   Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
7765     Если (UK2Node_CallFunction* Node = Cast<UK2Node_CallFunction>(PastedNode))
7767       Если (Node->FunctionReference.IsSelfContext() && !Node->GetTargetFunction())
7769         Вызывает FixupNodes.Add(Node)
7773   Если (FixupNodes.Num() > 0)
7775     Если (!SFixupSelfContextDialog::CreateModal(FixupNodes, Cast<UBlueprint>(DestinationGraph->GetOuter()), this, FixupNodes.Num() != PastedNodes.Num()))
7777       Перебор — for (UEdGraphNode* Node : PastedNodes)
7779         Вызывает DestinationGraph->RemoveNode(Node)
7782       Завершает вызов без значения
7788 Обновляет AnalyticsStats.NodePasteCreateCount операцией += с PastedNodes.Num()
7791 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(DestinationGraph);
7792 Объявляет — UClass* CurrentClass = Blueprint ? *Blueprint->GeneratedClass : nullptr;
7793 Если (CurrentClass)
7795   Объявляет — FUpdatePastedNodes ReplaceNodes(CurrentClass, PastedNodes, DestinationGraph);
7796   Вызывает ReplaceNodes.ReplaceAll()
7801 Объявляет — FVector2f AvgNodePosition(0.0f, 0.0f);
7803 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
7805   Объявляет — UEdGraphNode* Node = *It;
7806   Обновляет AvgNodePosition.X операцией += с Node->NodePosX
7807   Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
7810 Объявляет — float InvNumNodes = 1.0f / float(PastedNodes.Num());
7811 Обновляет AvgNodePosition.X операцией *= с InvNumNodes
7812 Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
7814 Объявляет — TSet<FString> NamespacesToImport;
7816 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
7818   Объявляет — UEdGraphNode* Node = *It;
7819   Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
7821   Записывает в Node->NodePosX значение static_cast<int32>((Node->NodePosX - AvgNodePosition.X) + GraphLocation.X)
7822   Записывает в Node->NodePosY значение static_cast<int32>((Node->NodePosY - AvgNodePosition.Y) + GraphLocation.Y)
7824   Вызывает Node->SnapToGrid(SNodePanel::GetSnapGridSize())
7827   Вызывает Node->CreateNewGuid()
7830   Объявляет — TArray<UStruct*> ExternalDependencies;
7831   Если (Node->HasExternalDependencies(&ExternalDependencies))
7833     Перебор — for (const UStruct* ExternalDependency : ExternalDependencies)
7835       Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(ExternalDependency, DeferredNamespaceImports)
7839   Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
7840   Если ((K2Node != nullptr) && K2Node->NodeCausesStructuralBlueprintChange())
7842     Записывает в bNeedToModifyStructurally значение true
7846   Если (UK2Node_Event* EventNode = Cast<UK2Node_Event>(Node))
7849     Объявляет — TArray<UK2Node_Event*> ExistingEventNodes;
7850     Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UK2Node_Event>(GetBlueprintObj(), ExistingEventNodes)
7852     Перебор — for (UK2Node_Event* ExistingEventNode : ExistingEventNodes)
7854       Вызывает check(ExistingEventNode)
7856       Объявляет — const bool bIdenticalNode = (EventNode != ExistingEventNode) && ExistingEventNode->bOverrideFunction && UK2Node_Event::AreEventNodesIdentical(EventNode, ExistingEventNode);
7859       Если (bIdenticalNode)
7862         Вызывает ensure(ExistingEventNode->IsAutomaticallyPlacedGhostNode())
7865         Вызывает ExistingEventNode->DestroyNode()
7870   Вызывает AnalyticsTrackNodeEvent(GetBlueprintObj(), Node, false)
7874 Если (bNeedToModifyStructurally)
7876   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
7878 Иначе
7880   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprintObj())
7884 Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1043155"></a>

## FBlueprintEditor::PasteGeneric

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7887 · function

```
void FBlueprintEditor::PasteGeneric()
```

AST · строки 7887–7900

```
7889 Если (CanPasteNodes())
7891   Вызывает PasteNodes()
7893 Иначе
7893   Если (MyBlueprintWidget.IsValid())
7895     Если (MyBlueprintWidget->CanPasteGeneric())
7897       Вызывает MyBlueprintWidget->OnPasteGeneric()
```

<a id="sym-1043156"></a>

## FBlueprintEditor::CanPasteGeneric

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7902 · function

```
bool FBlueprintEditor::CanPasteGeneric() const
```

AST · строки 7902–7912

```
7904 Если (CanPasteNodes())
7906   Возвращает true
7908 Иначе
7910   Возвращает MyBlueprintWidget.IsValid() && MyBlueprintWidget->CanPasteGeneric()
```

<a id="sym-1043157"></a>

## FBlueprintEditor::CanPasteNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7915 · function

```
bool FBlueprintEditor::CanPasteNodes() const
```

AST · строки 7915–7934

```
7918 Если (GetBlueprintObj()->BlueprintType == BPTYPE_Interface)
7920   Возвращает false
7924 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7925 Если (!FocusedGraphEd.IsValid())
7927   Возвращает false
7930 Объявляет — FString ClipboardContent;
7931 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
7933 Возвращает IsEditable(GetFocusedGraph()) && FEdGraphUtilities::CanImportNodesFromText(FocusedGraphEd->GetCurrentGraph(), ClipboardContent)
```

<a id="sym-1043158"></a>

## FBlueprintEditor::DuplicateNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7936 · function

```
void FBlueprintEditor::DuplicateNodes()
```

AST · строки 7936–7941

```
7939 Вызывает CopySelectedNodes()
7940 Вызывает PasteNodes()
```

<a id="sym-1043159"></a>

## FBlueprintEditor::CanDuplicateNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7943 · function

```
bool FBlueprintEditor::CanDuplicateNodes() const
```

AST · строки 7943–7946

```
7945 Возвращает CanCopyNodes() && IsEditable(GetFocusedGraph())
```

<a id="sym-1043160"></a>

## FBlueprintEditor::OnAssignReferencedActor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7948 · function

```
void FBlueprintEditor::OnAssignReferencedActor()
```

AST · строки 7948–7991

```
7950 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7951 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
7952 Если ( SelectedNodes.Num() > 0 && SelectedActors != nullptr && SelectedActors->Num() == 1 )
7954   Объявляет — AActor* SelectedActor = Cast<AActor>( SelectedActors->GetSelectedObject(0) );
7955   Если ( SelectedActor != nullptr )
7957     Объявляет — TArray<UK2Node_ActorBoundEvent*> NodesToAlter;
7959     Цикл — for ( FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt )
7961       Объявляет — UK2Node_ActorBoundEvent* SelectedNode = Cast<UK2Node_ActorBoundEvent>(*NodeIt);
7962       Если ( SelectedNode != nullptr )
7964         Вызывает NodesToAlter.Add( SelectedNode )
7969     Если ( NodesToAlter.Num() > 0 )
7971       Объявляет — const FScopedTransaction Transaction( LOCTEXT("AssignReferencedActor", "Assign referenced Actor") );
7973       Цикл — for ( int32 NodeIndex = 0; NodeIndex < NodesToAlter.Num(); NodeIndex++ )
7975         Объявляет — UK2Node_ActorBoundEvent* CurrentEvent = NodesToAlter[NodeIndex];
7978         Вызывает CurrentEvent->Modify()
7979         Записывает в CurrentEvent->EventOwner значение SelectedActor
7980         Если (!SelectedActor->IsA(CurrentEvent->DelegateOwnerClass))
7982           Записывает в CurrentEvent->DelegateOwnerClass значение SelectedActor->GetClass()
7984         Вызывает CurrentEvent->ReconstructNode()
7986       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprintObj())
```

<a id="sym-1043161"></a>

## FBlueprintEditor::CanAssignReferencedActor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 7993 · function

```
bool FBlueprintEditor::CanAssignReferencedActor() const
```

AST · строки 7993–8026

```
7995 Объявляет — bool bWouldAssignActors = false;
7997 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7998 Если ( SelectedNodes.Num() > 0 )
8000   Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
8004   Если ( SelectedActors != nullptr && SelectedActors->Num() == 1 )
8006     Объявляет — AActor* SelectedActor = Cast<AActor>( SelectedActors->GetSelectedObject(0) );
8007     Если ( SelectedActor != nullptr )
8009       Цикл — for ( FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt )
8011         Объявляет — UK2Node_ActorBoundEvent* SelectedNode = Cast<UK2Node_ActorBoundEvent>(*NodeIt);
8012         Если ( SelectedNode != nullptr )
8014           Если ( SelectedNode->EventOwner != SelectedActor )
8016             Записывает в bWouldAssignActors значение true
8017             Выходит из ближайшего цикла или switch — break;
8025 Возвращает bWouldAssignActors
```

<a id="sym-1043162"></a>

## FBlueprintEditor::OnSelectReferenceInLevel

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8028 · function

```
void FBlueprintEditor::OnSelectReferenceInLevel()
```

AST · строки 8028–8064

```
8030 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8032 Если (SelectedNodes.Num() > 0)
8034   Объявляет — TArray<AActor*> ActorsToSelect;
8037   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
8039     Объявляет — UK2Node* SelectedNode = Cast<UK2Node>(*NodeIt);
8040     Объявляет — AActor* ReferencedActor = (SelectedNode) ? SelectedNode->GetReferencedLevelActor() : nullptr;
8042     Если (ReferencedActor != nullptr)
8044       Вызывает ActorsToSelect.AddUnique(ReferencedActor)
8048   Если ( ActorsToSelect.Num() != 0 )
8051     Вызывает GEditor->GetSelectedActors()->Modify()
8052     Вызывает GEditor->SelectNone( false, true )
8055     Цикл — for (int32 iActor = 0; iActor < ActorsToSelect.Num(); iActor++)
8057       Вызывает GEditor->SelectActor(ActorsToSelect[ iActor ], true, true, false)
8061     Вызывает GUnrealEd->Exec_Camera( TEXT("ALIGN ACTIVEVIEWPORTONLY"),*GLog)
```

<a id="sym-1043163"></a>

## FBlueprintEditor::CanSelectReferenceInLevel

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8066 · function

```
bool FBlueprintEditor::CanSelectReferenceInLevel() const
```

AST · строки 8066–8089

```
8068 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8070 Объявляет — bool bCanSelectActors = false;
8071 Если (SelectedNodes.Num() > 0)
8074   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
8076     Объявляет — UK2Node* SelectedNode = Cast<UK2Node>(*NodeIt);
8077     Объявляет — const AActor* ReferencedActor = (SelectedNode) ? SelectedNode->GetReferencedLevelActor() : nullptr;
8079     Записывает в bCanSelectActors значение (ReferencedActor != nullptr)
8080     Если (ReferencedActor == nullptr)
8083       Возвращает false
8088 Возвращает bCanSelectActors
```

<a id="sym-1043164"></a>

## FBlueprintEditor::GetCurrentlySelectedPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8092 · function

```
UEdGraphPin * FBlueprintEditor::GetCurrentlySelectedPin() const
```

AST · строки 8092–8101

```
8094 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
8095 Если (FocusedGraphEd.IsValid())
8097   Возвращает FocusedGraphEd->GetGraphPinForMenu()
8100 Возвращает nullptr
```

<a id="sym-1043165"></a>

## FBlueprintEditor::SetDetailsCustomization

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8103 · function

```
void FBlueprintEditor::SetDetailsCustomization(TSharedPtr<FDetailsViewObjectFilter> DetailsObjectFilter,TSharedPtr<IDetailRootObjectCustomization> DetailsRootCustomization)
```

AST · строки 8103–8114

```
8105 Если (Inspector.IsValid())
8107   Если (TSharedPtr<IDetailsView> DetailsView = Inspector->GetPropertyView())
8109     Вызывает DetailsView->SetObjectFilter(DetailsObjectFilter)
8110     Вызывает DetailsView->SetRootObjectCustomizationInstance(DetailsRootCustomization)
8111     Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1043166"></a>

## FBlueprintEditor::SetSubobjectEditorUICustomization

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8116 · function

```
void FBlueprintEditor::SetSubobjectEditorUICustomization(TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

AST · строки 8116–8124

```
8118 Записывает в SCSEditorUICustomization значение InSCSEditorUICustomization
8120 Если (SubobjectEditor.IsValid())
8122   Вызывает SubobjectEditor->SetUICustomization(SCSEditorUICustomization)
```

<a id="sym-1043167"></a>

## FBlueprintEditor::RegisterSCSEditorCustomization

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8126 · function

```
void FBlueprintEditor::RegisterSCSEditorCustomization(const FName & InComponentName,TSharedPtr<ISCSEditorCustomization> InCustomization)
```

Передаёт управление SubobjectEditorCustomizations.Add с аргументами InComponentName, InCustomization. Сам вызов записан как отдельная инструкция.

AST · строки 8126–8129

```
8128 Вызывает SubobjectEditorCustomizations.Add(InComponentName, InCustomization)
```

<a id="sym-1043168"></a>

## FBlueprintEditor::UnregisterSCSEditorCustomization

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8131 · function

```
void FBlueprintEditor::UnregisterSCSEditorCustomization(const FName & InComponentName)
```

Передаёт управление SubobjectEditorCustomizations.Remove с аргументами InComponentName. Сам вызов записан как отдельная инструкция.

AST · строки 8131–8134

```
8133 Вызывает SubobjectEditorCustomizations.Remove(InComponentName)
```

<a id="sym-1043169"></a>

## FBlueprintEditor::CreateMergeToolTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8136 · function

```
void FBlueprintEditor::CreateMergeToolTab()
```

AST · строки 8136–8139

```
8138 Записывает в MergeTool значение IMerge::Get().GenerateMergeWidget(*GetBlueprintObj(), SharedThis(this))
```

<a id="sym-1043170"></a>

## FBlueprintEditor::CreateMergeToolTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8141 · function

```
void FBlueprintEditor::CreateMergeToolTab(const UBlueprint * BaseBlueprint,const UBlueprint * RemoteBlueprint,const FOnMergeResolved & ResolutionCallback)
```

AST · строки 8141–8145

```
8143 Записывает в OnMergeResolved значение ResolutionCallback
8144 Записывает в MergeTool значение IMerge::Get().GenerateMergeWidget(BaseBlueprint, RemoteBlueprint, GetBlueprintObj(), ResolutionCallback, SharedThis(this))
```

<a id="sym-1043171"></a>

## FBlueprintEditor::CloseMergeTool

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8147 · function

```
void FBlueprintEditor::CloseMergeTool()
```

AST · строки 8147–8160

```
8149 Объявляет — TSharedPtr<SDockTab> MergeToolPtr = MergeTool.Pin();
8150 Если ( MergeToolPtr.IsValid() )
8152   Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
8153   Объявляет — UPackage* BpPackage = (Blueprint == nullptr) ? nullptr : Blueprint->GetOutermost();
8156   Вызывает OnMergeResolved.Unbind()
8158   Вызывает MergeToolPtr->RequestCloseTab()
```

<a id="sym-1043172"></a>

## FBlueprintEditor::GetSelectedSubobjectEditorTreeNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8162 · function

```
TArray<FSubobjectEditorTreeNodePtrType> FBlueprintEditor::GetSelectedSubobjectEditorTreeNodes() const
```

AST · строки 8162–8170

```
8164 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> Nodes;
8165 Если (SubobjectEditor.IsValid())
8167   Записывает в Nodes значение SubobjectEditor->GetSelectedNodes()
8169 Возвращает Nodes
```

<a id="sym-1043173"></a>

## FBlueprintEditor::FindAndSelectSubobjectEditorTreeNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8172 · function

```
FSubobjectEditorTreeNodePtrType FBlueprintEditor::FindAndSelectSubobjectEditorTreeNode(const UActorComponent * InComponent,bool IsCntrlDown)
```

AST · строки 8172–8186

```
8174 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr;
8176 Если (SubobjectEditor.IsValid())
8178   Записывает в NodePtr значение SubobjectEditor->FindSlateNodeForObject(InComponent)
8179   Если (NodePtr.IsValid())
8181     Вызывает SubobjectEditor->SelectNode(NodePtr, IsCntrlDown)
8185 Возвращает NodePtr
```

<a id="sym-1043174"></a>

## FBlueprintEditor::OnDisallowedPinConnection

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8188 · function

```
void FBlueprintEditor::OnDisallowedPinConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB)
```

AST · строки 8188–8200

```
8190 Объявляет — FDisallowedPinConnection NewRecord;
8191 Записывает в NewRecord.PinTypeCategoryA значение PinA->PinType.PinCategory
8192 Записывает в NewRecord.bPinIsArrayA значение PinA->PinType.IsArray()
8193 Записывает в NewRecord.bPinIsReferenceA значение PinA->PinType.bIsReference
8194 Записывает в NewRecord.bPinIsWeakPointerA значение PinA->PinType.bIsWeakPointer
8195 Записывает в NewRecord.PinTypeCategoryB значение PinB->PinType.PinCategory
8196 Записывает в NewRecord.bPinIsArrayB значение PinB->PinType.IsArray()
8197 Записывает в NewRecord.bPinIsReferenceB значение PinB->PinType.bIsReference
8198 Записывает в NewRecord.bPinIsWeakPointerB значение PinB->PinType.bIsWeakPointer
8199 Вызывает AnalyticsStats.GraphDisallowedPinConnections.Add(NewRecord)
```

<a id="sym-1043175"></a>

## FBlueprintEditor::OnStartWatchingPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8202 · function

```
void FBlueprintEditor::OnStartWatchingPin()
```

AST · строки 8202–8215

```
8204 Если (UEdGraphPin* Pin = GetCurrentlySelectedPin())
8207   Если ((Pin->Direction == EGPD_Input) && (Pin->LinkedTo.Num() > 0))
8209     Записывает в Pin значение Pin->LinkedTo[0]
8213   Вызывает FKismetDebugUtilities::TogglePinWatch(GetBlueprintObj(), Pin)
```

<a id="sym-1043176"></a>

## FBlueprintEditor::CanStartWatchingPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8217 · function

```
bool FBlueprintEditor::CanStartWatchingPin() const
```

AST · строки 8217–8230

```
8219 Если (UEdGraphPin* Pin = GetCurrentlySelectedPin())
8222   Если ((Pin->Direction == EGPD_Input) && (Pin->LinkedTo.Num() > 0))
8224     Записывает в Pin значение Pin->LinkedTo[0]
8227   Возвращает FKismetDebugUtilities::CanWatchPin(GetBlueprintObj(), Pin)
8229 Возвращает false
```

<a id="sym-1043177"></a>

## FBlueprintEditor::OnStopWatchingPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8232 · function

```
void FBlueprintEditor::OnStopWatchingPin()
```

AST · строки 8232–8244

```
8234 Если (UEdGraphPin* Pin = GetCurrentlySelectedPin())
8237   Если ((Pin->Direction == EGPD_Input) && (Pin->LinkedTo.Num() > 0))
8239     Записывает в Pin значение Pin->LinkedTo[0]
8242   Вызывает FKismetDebugUtilities::TogglePinWatch(GetBlueprintObj(), Pin)
```

<a id="sym-1043178"></a>

## FBlueprintEditor::CanStopWatchingPin

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8246 · function

```
bool FBlueprintEditor::CanStopWatchingPin() const
```

AST · строки 8246–8260

```
8248 Если (UEdGraphPin* Pin = GetCurrentlySelectedPin())
8251   Если ((Pin->Direction == EGPD_Input) && (Pin->LinkedTo.Num() > 0))
8253     Записывает в Pin значение Pin->LinkedTo[0]
8256   Возвращает FKismetDebugUtilities::IsPinBeingWatched(GetBlueprintObj(), Pin)
8259 Возвращает false
```

<a id="sym-1043179"></a>

## FBlueprintEditor::CanGoToDefinition

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8262 · function

```
bool FBlueprintEditor::CanGoToDefinition() const
```

AST · строки 8262–8266

```
8264 Объявляет — const UEdGraphNode* Node = GetSingleSelectedNode();
8265 Возвращает (Node != nullptr) && Node->CanJumpToDefinition()
```

<a id="sym-1043180"></a>

## FBlueprintEditor::OnGoToDefinition

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8268 · function

```
void FBlueprintEditor::OnGoToDefinition()
```

AST · строки 8268–8274

```
8270 Если (UEdGraphNode* SelectedGraphNode = GetSingleSelectedNode())
8272   Вызывает OnNodeDoubleClicked(SelectedGraphNode)
```

<a id="sym-1043181"></a>

## FBlueprintEditor::GetDocLinkForSelectedNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8276 · function

```
FString FBlueprintEditor::GetDocLinkForSelectedNode()
```

AST · строки 8276–8292

```
8278 Объявляет — FString DocumentationLink;
8280 Если (const UEdGraphNode* SelectedGraphNode = GetSingleSelectedNode())
8282   Объявляет — const FString DocLink = SelectedGraphNode->GetDocumentationLink();
8283   Объявляет — const FString DocExcerpt = SelectedGraphNode->GetDocumentationExcerptName();
8285   Если (!DocLink.IsEmpty() && !DocExcerpt.IsEmpty())
8287     Записывает в DocumentationLink значение FEditorClassUtils::GetDocumentationLinkFromExcerpt(DocLink, DocExcerpt)
8291 Возвращает DocumentationLink
```

<a id="sym-1043182"></a>

## FBlueprintEditor::GetDocLinkBaseUrlForSelectedNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8294 · function

```
FString FBlueprintEditor::GetDocLinkBaseUrlForSelectedNode()
```

AST · строки 8294–8310

```
8296 Объявляет — FString DocumentationLinkBaseUrl;
8298 Если (const UEdGraphNode* SelectedGraphNode = GetSingleSelectedNode())
8300   Объявляет — const FString DocLink = SelectedGraphNode->GetDocumentationLink();
8301   Объявляет — const FString DocExcerpt = SelectedGraphNode->GetDocumentationExcerptName();
8303   Если (!DocLink.IsEmpty() && !DocExcerpt.IsEmpty())
8305     Записывает в DocumentationLinkBaseUrl значение FEditorClassUtils::GetDocumentationLinkBaseUrlFromExcerpt(DocLink, DocExcerpt)
8309 Возвращает DocumentationLinkBaseUrl
```

<a id="sym-1043183"></a>

## FBlueprintEditor::OnGoToDocumentation

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8312 · function

```
void FBlueprintEditor::OnGoToDocumentation()
```

AST · строки 8312–8320

```
8314 Объявляет — const FString DocumentationLink = GetDocLinkForSelectedNode();
8315 Объявляет — const FString DocumentationLinkBaseUrl = GetDocLinkBaseUrlForSelectedNode();
8316 Если (!DocumentationLink.IsEmpty())
8318   Вызывает IDocumentation::Get()->Open(DocumentationLink, FDocumentationSourceInfo(TEXT("rightclick_bpnode")), DocumentationLinkBaseUrl)
```

<a id="sym-1043184"></a>

## FBlueprintEditor::CanGoToDocumentation

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8322 · function

```
bool FBlueprintEditor::CanGoToDocumentation()
```

AST · строки 8322–8326

```
8324 Объявляет — FString DocumentationLink = GetDocLinkForSelectedNode();
8325 Возвращает !DocumentationLink.IsEmpty()
```

<a id="sym-1043185"></a>

## FBlueprintEditor::OnSetEnabledStateForSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8328 · function

```
void FBlueprintEditor::OnSetEnabledStateForSelectedNodes(ENodeEnabledState NewState)
```

AST · строки 8328–8343

```
8330 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNodeEnabledState", "Set Node Enabled State"));
8332 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8333 Перебор — for (UObject* SelectedNode : SelectedNodes)
8335   Если (UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode))
8337     Вызывает SelectedGraphNode->Modify()
8338     Вызывает SelectedGraphNode->SetEnabledState(NewState)
8342 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
```

<a id="sym-1043186"></a>

## FBlueprintEditor::GetEnabledCheckBoxStateForSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8345 · function

```
ECheckBoxState FBlueprintEditor::GetEnabledCheckBoxStateForSelectedNodes()
```

AST · строки 8345–8369

```
8347 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8348 Объявляет — ECheckBoxState Result = SelectedNodes.Num() > 0 ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked;
8349 Перебор — for (UObject* SelectedNode : SelectedNodes)
8351   Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
8352   Если (SelectedGraphNode)
8354     Объявляет — const bool bIsSelectedNodeEnabled = SelectedGraphNode->IsNodeEnabled();
8355     Если (Result == ECheckBoxState::Undetermined)
8357       Записывает в Result значение bIsSelectedNodeEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
8359     Иначе
8359       Если ((!bIsSelectedNodeEnabled && Result == ECheckBoxState::Checked) || (bIsSelectedNodeEnabled && Result == ECheckBoxState::Unchecked))
8362         Записывает в Result значение ECheckBoxState::Undetermined
8363         Выходит из ближайшего цикла или switch — break;
8368 Возвращает Result
```

<a id="sym-1043187"></a>

## FBlueprintEditor::CheckEnabledStateForSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8371 · function

```
ECheckBoxState FBlueprintEditor::CheckEnabledStateForSelectedNodes(ENodeEnabledState CheckState)
```

AST · строки 8371–8393

```
8373 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8374 Объявляет — ECheckBoxState Result = (SelectedNodes.Num() > 0) ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked;
8375 Перебор — for (UObject* SelectedNode : SelectedNodes)
8377   Если (UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode))
8379     Объявляет — const ENodeEnabledState NodeState = SelectedGraphNode->GetDesiredEnabledState();
8380     Если (Result == ECheckBoxState::Undetermined)
8382       Записывает в Result значение (NodeState == CheckState) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
8384     Иначе
8384       Если ((NodeState != CheckState && Result == ECheckBoxState::Checked) || (NodeState == CheckState && Result == ECheckBoxState::Unchecked))
8386         Записывает в Result значение ECheckBoxState::Undetermined
8387         Выходит из ближайшего цикла или switch — break;
8392 Возвращает Result
```

<a id="sym-1043188"></a>

## FBlueprintEditor::UpdateNodesUnrelatedStatesAfterGraphChange

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8395 · function

```
void FBlueprintEditor::UpdateNodesUnrelatedStatesAfterGraphChange()
```

AST · строки 8395–8403

```
8397 Если (bHideUnrelatedNodes && !bLockNodeFadeState && bSelectRegularNode)
8399   Вызывает ResetAllNodesUnrelatedStates()
8401   Вызывает HideUnrelatedNodes()
```

<a id="sym-1043189"></a>

## FBlueprintEditor::ResetAllNodesUnrelatedStates

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8405 · function

```
void FBlueprintEditor::ResetAllNodesUnrelatedStates()
```

AST · строки 8405–8413

```
8407 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
8409 Если (FocusedGraphEd.IsValid())
8411   Вызывает FocusedGraphEd->ResetAllNodesUnrelatedStates()
```

<a id="sym-1043190"></a>

## FBlueprintEditor::CollectExecDownstreamNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8415 · function

```
void FBlueprintEditor::CollectExecDownstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 8415–8436

```
8417 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
8419 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
8421 Перебор — for (auto& Pin : AllPins)
8423   Если (Pin->Direction == EGPD_Output && Pin->PinType.PinCategory == K2Schema->PC_Exec)
8425     Перебор — for (auto& Link : Pin->LinkedTo)
8427       Объявляет — UEdGraphNode* LinkedNode = Cast<UEdGraphNode>(Link->GetOwningNode());
8428       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
8430         Вызывает CollectedNodes.Add(LinkedNode)
8431         Вызывает CollectExecDownstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-1043191"></a>

## FBlueprintEditor::CollectExecUpstreamNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8438 · function

```
void FBlueprintEditor::CollectExecUpstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 8438–8459

```
8440 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
8442 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
8444 Перебор — for (auto& Pin : AllPins)
8446   Если (Pin->Direction == EGPD_Input && Pin->PinType.PinCategory == K2Schema->PC_Exec)
8448     Перебор — for (auto& Link : Pin->LinkedTo)
8450       Объявляет — UEdGraphNode* LinkedNode = Cast<UEdGraphNode>(Link->GetOwningNode());
8451       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
8453         Вызывает CollectedNodes.Add(LinkedNode)
8454         Вызывает CollectExecUpstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-1043192"></a>

## FBlueprintEditor::CollectPureDownstreamNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8461 · function

```
void FBlueprintEditor::CollectPureDownstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 8461–8485

```
8463 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
8465 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
8467 Перебор — for (auto& Pin : AllPins)
8469   Если (Pin->Direction == EGPD_Output && Pin->PinType.PinCategory != K2Schema->PC_Exec)
8471     Перебор — for (auto& Link : Pin->LinkedTo)
8473       Объявляет — UK2Node* LinkedNode = Cast<UK2Node>(Link->GetOwningNode());
8474       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
8476         Вызывает CollectedNodes.Add(LinkedNode)
8477         Если (LinkedNode->IsNodePure())
8479           Вызывает CollectPureDownstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-1043193"></a>

## FBlueprintEditor::CollectPureUpstreamNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8487 · function

```
void FBlueprintEditor::CollectPureUpstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 8487–8511

```
8489 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
8491 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
8493 Перебор — for (auto& Pin : AllPins)
8495   Если (Pin->Direction == EGPD_Input && Pin->PinType.PinCategory != K2Schema->PC_Exec)
8497     Перебор — for (auto& Link : Pin->LinkedTo)
8499       Объявляет — UK2Node* LinkedNode = Cast<UK2Node>(Link->GetOwningNode());
8500       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
8502         Вызывает CollectedNodes.Add(LinkedNode)
8503         Если (LinkedNode->IsNodePure())
8505           Вызывает CollectPureUpstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-1043194"></a>

## FBlueprintEditor::HideUnrelatedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8513 · function

```
void FBlueprintEditor::HideUnrelatedNodes()
```

AST · строки 8513–8598

```
8515 Объявляет — TArray<UEdGraphNode*> NodesToShow;
8517 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
8518 Если (FocusedGraphEd.IsValid())
8520   Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8522   Объявляет — TArray<UObject*> ImpureNodes = SelectedNodes.Array().FilterByPredicate([](UObject* Node){ UK2Node* K2Node = Cast<UK2Node>(Node); if (K2Node) { return !(K2Node->IsNodePure()); } return false; });
8531   Объявляет — TArray<UObject*> PureNodes = SelectedNodes.Array().FilterByPredicate([](UObject* Node){ UK2Node* K2Node = Cast<UK2Node>(Node); if (K2Node) { return K2Node->IsNodePure(); } // Treat a node which can't cast to an UK2Node as a pure node (like a document node or a commment node) // Make sure all selected nodes are handled return true; });
8542   Перебор — for (auto Node : ImpureNodes)
8544     Объявляет — UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(Node);
8546     Если (SelectedNode)
8548       Вызывает NodesToShow.Add(SelectedNode)
8549       Вызывает CollectExecDownstreamNodes( SelectedNode, NodesToShow )
8550       Вызывает CollectExecUpstreamNodes( SelectedNode, NodesToShow )
8551       Вызывает CollectPureDownstreamNodes( SelectedNode, NodesToShow )
8552       Вызывает CollectPureUpstreamNodes( SelectedNode, NodesToShow )
8556   Перебор — for (auto Node : PureNodes)
8558     Объявляет — UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(Node);
8560     Если (SelectedNode)
8562       Вызывает NodesToShow.Add(SelectedNode)
8563       Вызывает CollectPureDownstreamNodes( SelectedNode, NodesToShow )
8564       Вызывает CollectPureUpstreamNodes( SelectedNode, NodesToShow )
8568   Объявляет — TArray<class UEdGraphNode*> AllNodes = FocusedGraphEd->GetCurrentGraph()->Nodes;
8570   Объявляет — TArray<UEdGraphNode*> CommentNodes;
8571   Объявляет — TArray<UEdGraphNode*> RelatedNodes;
8573   Перебор — for (auto& Node : AllNodes)
8575     Если (NodesToShow.Contains(Cast<UEdGraphNode>(Node)))
8577       Вызывает Node->SetNodeUnrelated(false)
8578       Вызывает RelatedNodes.Add(Node)
8580     Иначе
8582       Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(Node))
8584         Вызывает CommentNodes.Add(Node)
8586       Иначе
8588         Вызывает Node->SetNodeUnrelated(true)
8593   Если (FocusedGraphEd.IsValid())
8595     Вызывает FocusedGraphEd->FocusCommentNodes(CommentNodes, RelatedNodes)
```

<a id="sym-1043195"></a>

## FBlueprintEditor::HideUnrelatedNodes::__anone448290e1202

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8522 · function

```
FBlueprintEditor::HideUnrelatedNodes::__anone448290e1202(UObject* Node)
```

Лямбда AST · строки 8522–8529

```
8522 Захват лямбды — []
8523 Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
8524 Если (K2Node)
8526   Возвращает !(K2Node->IsNodePure())
8528 Возвращает false
```

<a id="sym-1043196"></a>

## FBlueprintEditor::HideUnrelatedNodes::__anone448290e1302

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8531 · function

```
FBlueprintEditor::HideUnrelatedNodes::__anone448290e1302(UObject* Node)
```

Лямбда AST · строки 8531–8540

```
8531 Захват лямбды — []
8532 Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
8533 Если (K2Node)
8535   Возвращает K2Node->IsNodePure()
8539 Возвращает true
```

<a id="sym-1043197"></a>

## FBlueprintEditor::ToggleHideUnrelatedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8600 · function

```
void FBlueprintEditor::ToggleHideUnrelatedNodes()
```

AST · строки 8600–8614

```
8602 Записывает в bHideUnrelatedNodes значение !bHideUnrelatedNodes
8604 Вызывает ResetAllNodesUnrelatedStates()
8606 Если (bHideUnrelatedNodes && bSelectRegularNode)
8608   Вызывает HideUnrelatedNodes()
8610 Иначе
8612   Записывает в bLockNodeFadeState значение false
```

<a id="sym-1043198"></a>

## FBlueprintEditor::IsToggleHideUnrelatedNodesChecked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8616 · function

```
bool FBlueprintEditor::IsToggleHideUnrelatedNodesChecked() const
```

Результат определяет оператор == для левого операнда bHideUnrelatedNodes и правого операнда true.

AST · строки 8616–8619

```
8618 Возвращает bHideUnrelatedNodes == true
```

<a id="sym-1043199"></a>

## FBlueprintEditor::MakeHideUnrelatedNodesOptionsMenu

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8621 · function

```
TSharedRef<SWidget> FBlueprintEditor::MakeHideUnrelatedNodesOptionsMenu()
```

AST · строки 8621–8664

```
8623 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
8624 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, GetToolkitCommands() );
8626 Объявляет — TSharedRef<SWidget> OptionsHeading = SNew(SBox) .Padding(2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("HideUnrelatedNodesOptions", "Hide Unrelated Nodes Options")) .TextStyle(FAppStyle::Get(), "Menu.Heading") ] ];
8639 Объявляет — TSharedRef<SWidget> LockNodeStateCheckBox = SNew(SBox) [ SNew(SCheckBox) .IsChecked(bLockNodeFadeState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FBlueprintEditor::OnLockNodeStateCheckStateChanged) .Style(FAppStyle::Get(), "Menu.CheckBox") .ToolTipText(LOCTEXT("LockNodeStateCheckBoxToolTip", "Lock the current state of all nodes.")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("LockNodeState", "Lock Node State")) ] ] ];
8659 Вызывает MenuBuilder.AddWidget(OptionsHeading, FText::GetEmpty(), true)
8661 Вызывает MenuBuilder.AddMenuEntry(FUIAction(), LockNodeStateCheckBox)
8663 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1043200"></a>

## FBlueprintEditor::LoadEditorSettings

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8666 · function

```
void FBlueprintEditor::LoadEditorSettings()
```

AST · строки 8666–8674

```
8668 Объявляет — UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>();
8670 Если (LocalSettings->bHideUnrelatedNodes)
8672   Вызывает ToggleHideUnrelatedNodes()
```

<a id="sym-1043201"></a>

## FBlueprintEditor::SaveEditorSettings

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8676 · function

```
void FBlueprintEditor::SaveEditorSettings()
```

AST · строки 8676–8682

```
8678 Объявляет — UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>();
8680 Записывает в LocalSettings->bHideUnrelatedNodes значение bHideUnrelatedNodes
8681 Вызывает LocalSettings->SaveConfig()
```

<a id="sym-1043202"></a>

## FBlueprintEditor::OnLockNodeStateCheckStateChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8684 · function

```
void FBlueprintEditor::OnLockNodeStateCheckStateChanged(ECheckBoxState NewCheckedState)
```

AST · строки 8684–8687

```
8686 Записывает в bLockNodeFadeState значение (NewCheckedState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1043203"></a>

## FBlueprintEditor::ToggleSaveIntermediateBuildProducts

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8689 · function

```
void FBlueprintEditor::ToggleSaveIntermediateBuildProducts()
```

AST · строки 8689–8692

```
8691 Записывает в bSaveIntermediateBuildProducts значение !bSaveIntermediateBuildProducts
```

<a id="sym-1043204"></a>

## FBlueprintEditor::GetSaveIntermediateBuildProducts

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8694 · function

```
bool FBlueprintEditor::GetSaveIntermediateBuildProducts() const
```

AST · строки 8694–8697

```
8696 Возвращает bSaveIntermediateBuildProducts
```

<a id="sym-1043205"></a>

## FBlueprintEditor::OnNodeDoubleClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8699 · function

```
void FBlueprintEditor::OnNodeDoubleClicked(UEdGraphNode * Node)
```

AST · строки 8699–8705

```
8701 Если (Node->CanJumpToDefinition())
8703   Вызывает Node->JumpToDefinition()
```

<a id="sym-1043206"></a>

## FBlueprintEditor::ExtractEventTemplateForFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8707 · function

```
void FBlueprintEditor::ExtractEventTemplateForFunction(class UK2Node_CustomEvent * InCustomEvent,UEdGraphNode * InGatewayNode,class UK2Node_EditablePinBase * InEntryNode,class UK2Node_EditablePinBase * InResultNode,TSet<UEdGraphNode * > & InCollapsableNodes)
```

AST · строки 8707–8765

```
8709 Вызывает check(InCustomEvent)
8711 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
8713 Перебор — for(UEdGraphPin* Pin : InCustomEvent->Pins)
8715   Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec)
8717     Объявляет — TArray< UEdGraphPin* > PinLinkList = Pin->LinkedTo;
8718     Перебор — for( UEdGraphPin* PinLink : PinLinkList)
8720       Если (!InCollapsableNodes.Contains(PinLink->GetOwningNode()))
8722         Вызывает InGatewayNode->Modify()
8723         Вызывает Pin->Modify()
8724         Вызывает PinLink->Modify()
8726         Вызывает K2Schema->MovePinLinks(*Pin, *K2Schema->FindExecutionPin(*InGatewayNode, EGPD_Output))
8730   Иначе
8730     Если (Pin->PinType.PinCategory != UEdGraphSchema_K2::PC_Delegate)
8733       Объявляет — TArray< UEdGraphPin* > PinLinkList = Pin->LinkedTo;
8734       Перебор — for( UEdGraphPin* PinLink : PinLinkList)
8736         Если (!InCollapsableNodes.Contains(PinLink->GetOwningNode()))
8738           Вызывает InGatewayNode->Modify()
8739           Вызывает Pin->Modify()
8740           Вызывает PinLink->Modify()
8742           Объявляет — const FName PortName = *FString::Printf(TEXT("%s_Out"), *Pin->PinName.ToString());
8743           Объявляет — UEdGraphPin* RemotePortPin = InGatewayNode->FindPin(PortName);
8745           Если (RemotePortPin == nullptr)
8747             Объявляет — FName UniquePortName = InGatewayNode->CreateUniquePinName(PortName);
8749             Записывает в RemotePortPin значение InGatewayNode->CreatePin(Pin->Direction, Pin->PinType, UniquePortName)
8750             Вызывает InResultNode->CreateUserDefinedPin(UniquePortName, Pin->PinType, EGPD_Input)
8752           Вызывает PinLink->BreakAllPinLinks()
8753           Вызывает PinLink->MakeLinkTo(RemotePortPin)
8755         Иначе
8757           Вызывает InEntryNode->Modify()
8759           Объявляет — const FName UniquePortName = InGatewayNode->CreateUniquePinName(Pin->PinName);
8760           Вызывает InEntryNode->CreateUserDefinedPin(UniquePortName, Pin->PinType, EGPD_Output)
```

<a id="sym-1043207"></a>

## SortPinsByConnectionPosition

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8767 · function

```
void SortPinsByConnectionPosition(TArray<UEdGraphPin * > & Pins)
```

AST · строки 8767–8822

```
8770 Объявляет — TMap<UEdGraphPin*, int32> GetPinIndexCache;
8771 Объявляет — auto GetPinIndex = [&GetPinIndexCache](const UEdGraphPin* Pin) { if (!GetPinIndexCache.Contains(Pin)) { const UEdGraphNode* Parent = Pin->GetOwningNode(); for (int I = 0; I < Parent->Pins.Num(); ++I) { // since we're already iterating all the siblings, // go ahead and store them as well for faster lookup GetPinIndexCache.Add(Parent->Pins[I], I); } } return GetPinIndexCache[Pin]; };
8787 Объявляет — auto PinYComp = [&GetPinIndex](const UEdGraphPin* PinA, const UEdGraphPin* PinB){ const float NodeAPosY = PinA->GetOwningNode()->NodePosY; const float NodeBPosY = PinB->GetOwningNode()->NodePosY; const float NodeAPosX = PinA->GetOwningNode()->NodePosX; const float NodeBPosX = PinB->GetOwningNode()->NodePosX; // Exec pins should always appear first if (UEdGraphSchema_K2::IsExecPin(*PinA)) { return true; } if (UEdGraphSchema_K2::IsExecPin(*PinB)) { return false; } // sort by Y, then X, then Pin index if (NodeAPosY != NodeBPosY) { return NodeAPosY < NodeBPosY; } if (NodeAPosX != NodeBPosX) { return NodeAPosX < NodeBPosX; } return GetPinIndex(PinA) < GetPinIndex(PinB); };
8815 Вызывает Pins.Sort([&PinYComp](const UEdGraphPin& PinA, const UEdGraphPin& PinB) { // since we care more about making the calling convention pretty // and less about making the internal implementation pretty, we'll // sort by linked pins instead of the gateway pins directly. return PinYComp(*Algo::MinElement(PinA.LinkedTo, PinYComp), *Algo::MinElement(PinB.LinkedTo, PinYComp)); })
```

<a id="sym-1043208"></a>

## SortPinsByConnectionPosition::__anone448290e1402

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8772 · function

```
SortPinsByConnectionPosition::__anone448290e1402(const UEdGraphPin* Pin)
```

Лямбда AST · строки 8772–8784

```
8771 Захват лямбды — [&GetPinIndexCache]
8773 Если (!GetPinIndexCache.Contains(Pin))
8775   Объявляет — const UEdGraphNode* Parent = Pin->GetOwningNode();
8776   Цикл — for (int I = 0; I < Parent->Pins.Num(); ++I)
8780     Вызывает GetPinIndexCache.Add(Parent->Pins[I], I)
8783 Возвращает GetPinIndexCache[Pin]
```

<a id="sym-1043209"></a>

## SortPinsByConnectionPosition::__anone448290e1502

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8787 · function

```
SortPinsByConnectionPosition::__anone448290e1502(const UEdGraphPin* PinA, const UEdGraphPin* PinB)
```

Лямбда AST · строки 8787–8813

```
8787 Захват лямбды — [&GetPinIndex]
8788 Объявляет — const float NodeAPosY = PinA->GetOwningNode()->NodePosY;
8789 Объявляет — const float NodeBPosY = PinB->GetOwningNode()->NodePosY;
8790 Объявляет — const float NodeAPosX = PinA->GetOwningNode()->NodePosX;
8791 Объявляет — const float NodeBPosX = PinB->GetOwningNode()->NodePosX;
8794 Если (UEdGraphSchema_K2::IsExecPin(*PinA))
8796   Возвращает true
8798 Если (UEdGraphSchema_K2::IsExecPin(*PinB))
8800   Возвращает false
8804 Если (NodeAPosY != NodeBPosY)
8806   Возвращает NodeAPosY < NodeBPosY
8808 Если (NodeAPosX != NodeBPosX)
8810   Возвращает NodeAPosX < NodeBPosX
8812 Возвращает GetPinIndex(PinA) < GetPinIndex(PinB)
```

<a id="sym-1043210"></a>

## SortPinsByConnectionPosition::__anone448290e1602

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8816 · function

```
SortPinsByConnectionPosition::__anone448290e1602(const UEdGraphPin& PinA, const UEdGraphPin& PinB)
```

Лямбда AST · строки 8816–8821

```
8815 Захват лямбды — [&PinYComp]
8820 Возвращает PinYComp(*Algo::MinElement(PinA.LinkedTo, PinYComp), *Algo::MinElement(PinB.LinkedTo, PinYComp))
```

<a id="sym-1043211"></a>

## FBlueprintEditor::CollapseNodesIntoGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 8824 · function

```
void FBlueprintEditor::CollapseNodesIntoGraph(UEdGraphNode * InGatewayNode,UK2Node_EditablePinBase * InEntryNode,UK2Node_EditablePinBase * InResultNode,UEdGraph * InSourceGraph,UEdGraph * InDestinationGraph,TSet<UEdGraphNode * > & InCollapsableNodes,bool bCanDiscardEmptyReturnNode,bool bCanHaveWeakObjPtrParam)
```

AST · строки 8824–9114

```
8826 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
8829 Объявляет — int32 SumNodeX = 0;
8830 Объявляет — int32 SumNodeY = 0;
8831 Объявляет — int32 MinNodeX = std::numeric_limits<int32>::max();
8832 Объявляет — int32 MinNodeY = std::numeric_limits<int32>::max();
8833 Объявляет — int32 MaxNodeX = std::numeric_limits<int32>::min();
8834 Объявляет — int32 MaxNodeY = std::numeric_limits<int32>::min();
8836 Объявляет — UEdGraphNode* InterfaceTemplateNode = nullptr;
8840 Объявляет — bool bDiscardReturnNode = true;
8843 Если (InGatewayNode->GetClass() == UK2Node_CallFunction::StaticClass())
8845   Перебор — for (UEdGraphNode* Node : InCollapsableNodes)
8847     Если (UK2Node_CustomEvent* const CustomEvent = Cast<UK2Node_CustomEvent>(Node))
8849       Вызывает check(!InterfaceTemplateNode)
8851       Записывает в InterfaceTemplateNode значение CustomEvent
8852       Вызывает InterfaceTemplateNode->Modify()
8854       Вызывает ExtractEventTemplateForFunction(CustomEvent, InGatewayNode, InEntryNode, InResultNode, InCollapsableNodes)
8856       Объявляет — FString GraphName = FBlueprintEditorUtils::GenerateUniqueGraphName(GetBlueprintObj(), CustomEvent->GetNodeTitle(ENodeTitleType::ListView).ToString()).ToString();
8857       Вызывает FBlueprintEditorUtils::RenameGraph(InDestinationGraph, GraphName)
8860       Вызывает InCollapsableNodes.Remove(Node)
8863       Вызывает Node->BreakAllNodeLinks()
8864       Выходит из ближайшего цикла или switch — break;
8869 Объявляет — TArray<UEdGraphPin*> GatewayPins;
8872 Цикл — for (TSet<UEdGraphNode*>::TConstIterator NodeIt(InCollapsableNodes); NodeIt; ++NodeIt)
8874   Объявляет — UEdGraphNode* Node = *NodeIt;
8875   Вызывает Node->Modify()
8878   Обновляет SumNodeX операцией += с Node->NodePosX
8879   Обновляет SumNodeY операцией += с Node->NodePosY
8880   Записывает в MinNodeX значение FMath::Min<int32>(MinNodeX, Node->NodePosX)
8881   Записывает в MinNodeY значение FMath::Min<int32>(MinNodeY, Node->NodePosY)
8882   Записывает в MaxNodeX значение FMath::Max<int32>(MaxNodeX, Node->NodePosX)
8883   Записывает в MaxNodeY значение FMath::Max<int32>(MaxNodeY, Node->NodePosY)
8886   Вызывает InSourceGraph->Nodes.Remove(Node)
8887   Вызывает InDestinationGraph->Nodes.Add(Node)
8888   Вызывает Node->Rename(/*NewName=*/ nullptr, /*NewOuter=*/ InDestinationGraph)
8891   Если (UK2Node_Composite* Composite = Cast<UK2Node_Composite>(Node))
8893     Вызывает InSourceGraph->SubGraphs.Remove(Composite->BoundGraph)
8894     Вызывает InDestinationGraph->SubGraphs.Add(Composite->BoundGraph)
8897   Объявляет — TArray<UEdGraphPin*> OutputGatewayExecPins;
8900   Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
8902     Объявляет — UEdGraphPin* LocalPin = Node->Pins[PinIndex];
8904     Объявляет — bool bIsGatewayPin = false;
8905     Если (LocalPin->LinkedTo.Num())
8907       Цикл — for (int32 LinkIndex = 0; LinkIndex < LocalPin->LinkedTo.Num(); ++LinkIndex)
8909         Объявляет — UEdGraphPin* TrialPin = LocalPin->LinkedTo[LinkIndex];
8910         Если (!InCollapsableNodes.Contains(TrialPin->GetOwningNode()))
8912           Записывает в bIsGatewayPin значение true
8913           Выходит из ближайшего цикла или switch — break;
8918     Иначе
8918       Если (InGatewayNode->GetClass() == UK2Node_CallFunction::StaticClass() && K2Schema->IsExecPin(*LocalPin))
8920         Если (LocalPin->Direction == EGPD_Input)
8923           Вызывает LocalPin->Modify()
8924           Объявляет — UK2Node_EditablePinBase* LocalPort = InEntryNode;
8925           Объявляет — UEdGraphPin* LocalPortPin = LocalPort->Pins[0];
8926           Вызывает LocalPin->MakeLinkTo(LocalPortPin)
8928         Иначе
8930           Вызывает OutputGatewayExecPins.Add(LocalPin)
8934     Если (bIsGatewayPin)
8936       Вызывает GatewayPins.Add(LocalPin)
8940   Если (OutputGatewayExecPins.Num() > 0)
8942     Объявляет — UEdGraphPin* LocalResultPortPin = K2Schema->FindExecutionPin(*InResultNode, EGPD_Input);
8946     Если (LocalResultPortPin != nullptr && LocalResultPortPin->LinkedTo.Num() == 0)
8950       Перебор — for (UEdGraphPin* LocalPin : OutputGatewayExecPins)
8953         Вызывает LocalPin->Modify()
8954         Вызывает LocalPin->MakeLinkTo(LocalResultPortPin)
8961 Вызывает SortPinsByConnectionPosition(GatewayPins)
8964 Перебор — for (UEdGraphPin* LocalPin : GatewayPins)
8968   Объявляет — UK2Node_EditablePinBase* LocalPort = (LocalPin->Direction == EGPD_Input) ? InEntryNode : InResultNode;
8971   Объявляет — UEdGraphPin* LocalPortPin = nullptr;
8972   Объявляет — UEdGraphPin* RemotePortPin = nullptr;
8975   Если (InGatewayNode->GetClass() == UK2Node_CallFunction::StaticClass() && LocalPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec)
8977     Записывает в LocalPortPin значение LocalPort->Pins[0]
8978     Записывает в RemotePortPin значение K2Schema->FindExecutionPin(*InGatewayNode, (LocalPortPin->Direction == EGPD_Input)? EGPD_Output : EGPD_Input)
8980   Иначе
8983     Если (InterfaceTemplateNode && LocalPin->Direction == EGPD_Input)
8986       Объявляет — UEdGraphPin* EntryNodePin = InEntryNode->FindPin(LocalPin->LinkedTo[0]->PinName);
8987       Если (EntryNodePin)
8989         Вызывает LocalPin->BreakAllPinLinks()
8990         Вызывает LocalPin->MakeLinkTo(EntryNodePin)
8991         Переходит к следующей итерации — continue;
8995     Если (LocalPin->LinkedTo[0]->GetOwningNode() != InEntryNode)
8997       Объявляет — const FName UniquePortName = InGatewayNode->CreateUniquePinName(LocalPin->PinName);
8999       Если (!RemotePortPin && !LocalPortPin)
9001         Если (LocalPin->Direction == EGPD_Output)
9003           Записывает в bDiscardReturnNode значение false
9006         Объявляет — FEdGraphPinType PinType = LocalPin->PinType;
9007         Если (PinType.bIsWeakPointer && !PinType.IsContainer() && !bCanHaveWeakObjPtrParam)
9009           Записывает в PinType.bIsWeakPointer значение false
9011         Записывает в RemotePortPin значение InGatewayNode->CreatePin(LocalPin->Direction, PinType, UniquePortName)
9012         Записывает в LocalPortPin значение LocalPort->CreateUserDefinedPin(UniquePortName, PinType, (LocalPin->Direction == EGPD_Input) ? EGPD_Output : EGPD_Input)
9017   Вызывает check(LocalPortPin)
9018   Вызывает check(RemotePortPin)
9020   Вызывает LocalPin->Modify()
9023   Цикл — for (int32 LinkIndex = 0; LinkIndex < LocalPin->LinkedTo.Num(); ++LinkIndex)
9025     Объявляет — UEdGraphPin* RemotePin = LocalPin->LinkedTo[LinkIndex];
9026     Вызывает RemotePin->Modify()
9028     Если (!InCollapsableNodes.Contains(RemotePin->GetOwningNode()) && RemotePin->GetOwningNode() != InEntryNode && RemotePin->GetOwningNode() != InResultNode)
9031       Вызывает RemotePin->LinkedTo.Remove(LocalPin)
9034       Если (RemotePin->GetOwningNode()->GetOuter() == RemotePortPin->GetOwningNode()->GetOuter())
9036         Вызывает RemotePin->MakeLinkTo(RemotePortPin)
9041       Если (LocalPort == InEntryNode)
9043         Вызывает LocalPortPin->BreakAllPinLinks()
9047       Вызывает LocalPin->LinkedTo.Remove(RemotePin)
9048       Операция — --LinkIndex
9049       Вызывает LocalPin->MakeLinkTo(LocalPortPin)
9055 Объявляет — const int32 NumNodes = InCollapsableNodes.Num();
9058 Если (InterfaceTemplateNode)
9060   Если (NumNodes == 0)
9062     Записывает в SumNodeX значение InterfaceTemplateNode->NodePosX
9063     Записывает в SumNodeY значение InterfaceTemplateNode->NodePosY
9066   Вызывает FBlueprintEditorUtils::RemoveNode(GetBlueprintObj(), InterfaceTemplateNode)
9070 Если (UEdGraphPin* ResultExecFunc = K2Schema->FindExecutionPin(*InResultNode, EGPD_Input))
9072   Если (ResultExecFunc->LinkedTo.Num() == 0)
9074     Вызывает K2Schema->FindExecutionPin(*InEntryNode, EGPD_Output)->MakeLinkTo(K2Schema->FindExecutionPin(*InResultNode, EGPD_Input))
9078 Если (UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(InEntryNode))
9084   Записывает в EntryNode->MetaData.bThreadSafe значение K2Schema->IsGraphMarkedThreadSafe(InSourceGraph)
9087 Объявляет — const int32 CenterX = (NumNodes == 0) ? SumNodeX : SumNodeX / NumNodes;
9088 Объявляет — const int32 CenterY = (NumNodes == 0) ? SumNodeY : SumNodeY / NumNodes;
9089 Объявляет — const int32 MinusOffsetX = 160;
9090 Объявляет — const int32 PlusOffsetX = 300;
9093 Записывает в InGatewayNode->NodePosX значение CenterX
9094 Записывает в InGatewayNode->NodePosY значение CenterY
9095 Вызывает InGatewayNode->SnapToGrid(SNodePanel::GetSnapGridSize())
9099 Если (NumNodes != 0)
9101   Записывает в InEntryNode->NodePosX значение MinNodeX - MinusOffsetX
9102   Записывает в InEntryNode->NodePosY значение CenterY
9103   Вызывает InEntryNode->SnapToGrid(SNodePanel::GetSnapGridSize())
9105   Записывает в InResultNode->NodePosX значение MaxNodeX + PlusOffsetX
9106   Записывает в InResultNode->NodePosY значение CenterY
9107   Вызывает InResultNode->SnapToGrid(SNodePanel::GetSnapGridSize())
9110 Если (bCanDiscardEmptyReturnNode && bDiscardReturnNode)
9112   Вызывает InResultNode->DestroyNode()
```

<a id="sym-1043212"></a>

## FBlueprintEditor::CollapseNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9116 · function

```
void FBlueprintEditor::CollapseNodes(TSet<UEdGraphNode * > & InCollapsableNodes)
```

AST · строки 9116–9146

```
9118 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
9120 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
9121 Если (!FocusedGraphEd.IsValid())
9123   Завершает вызов без значения
9126 Объявляет — UEdGraph* SourceGraph = FocusedGraphEd->GetCurrentGraph();
9127 Вызывает SourceGraph->Modify()
9130 Объявляет — UK2Node_Composite* GatewayNode = nullptr;
9132 Записывает в GatewayNode значение FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_Composite>(SourceGraph, FVector2D(0,0), EK2NewNodeFlags::SelectNewNode)
9133 Записывает в GatewayNode->bCanRenameNode значение true
9134 Вызывает check(GatewayNode)
9137 Объявляет — FName GraphName;
9138 Записывает в GraphName значение FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("CollapseGraph"))
9141 Объявляет — UEdGraph* DestinationGraph = GatewayNode->BoundGraph;
9142 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = MakeShareable(new FKismetNameValidator(GetBlueprintObj(), GraphName));
9143 Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(DestinationGraph, NameValidator, GraphName.ToString())
9145 Вызывает CollapseNodesIntoGraph(GatewayNode, GatewayNode->GetInputSink(), GatewayNode->GetOutputSource(), SourceGraph, DestinationGraph, InCollapsableNodes, false, true)
```

<a id="sym-1043213"></a>

## FBlueprintEditor::CollapseSelectionToFunction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9148 · function

```
UEdGraph * FBlueprintEditor::CollapseSelectionToFunction(TSharedPtr<SGraphEditor> InRootGraph,TSet<UEdGraphNode * > & InCollapsableNodes,UEdGraphNode * & OutFunctionNode)
```

AST · строки 9148–9201

```
9150 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = InRootGraph;
9151 Если (!FocusedGraphEd.IsValid())
9153   Возвращает nullptr
9156 Объявляет — UEdGraph* SourceGraph = FocusedGraphEd->GetCurrentGraph();
9157 Вызывает SourceGraph->Modify()
9159 Объявляет — UEdGraph* NewGraph = nullptr;
9161 Объявляет — FName DocumentName = FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("NewFunction"));
9163 Записывает в NewGraph значение FBlueprintEditorUtils::CreateNewGraph(GetBlueprintObj(), DocumentName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass())
9164 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(GetBlueprintObj(), NewGraph, /*bIsUserCreated=*/ true, nullptr)
9166 Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
9167 Вызывает NewGraph->GetNodesOfClass(EntryNodes)
9168 Объявляет — UK2Node_FunctionEntry* EntryNode = EntryNodes[0];
9169 Объявляет — UK2Node_FunctionResult* ResultNode = nullptr;
9172 Объявляет — FGraphNodeCreator<UK2Node_FunctionResult> ResultNodeCreator(*NewGraph);
9173 Объявляет — UK2Node_FunctionResult* FunctionResult = ResultNodeCreator.CreateNode();
9175 Объявляет — const UEdGraphSchema_K2* Schema = Cast<UEdGraphSchema_K2>(FunctionResult->GetSchema());
9176 Записывает в FunctionResult->NodePosX значение EntryNode->NodePosX + EntryNode->NodeWidth + 256
9177 Записывает в FunctionResult->NodePosY значение EntryNode->NodePosY
9179 Вызывает ResultNodeCreator.Finalize()
9181 Записывает в ResultNode значение FunctionResult
9183 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
9186 Объявляет — FGraphActionListBuilderBase TempListBuilder;
9187 Записывает в TempListBuilder.OwnerOfTemporaries значение NewObject<UEdGraph>(GetBlueprintObj())
9188 Вызывает TempListBuilder.OwnerOfTemporaries->SetFlags(RF_Transient)
9190 Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
9191 Записывает в OutFunctionNode значение UBlueprintFunctionNodeSpawner::Create(FindUField<UFunction>(GetBlueprintObj()->SkeletonGeneratedClass, DocumentName))->Invoke(SourceGraph, Bindings, FVector2D::ZeroVector)
9193 Вызывает check(OutFunctionNode)
9195 Вызывает CollapseNodesIntoGraph(OutFunctionNode, EntryNode, ResultNode, SourceGraph, NewGraph, InCollapsableNodes, true, false)
9197 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
9198 Вызывает OutFunctionNode->ReconstructNode()
9200 Возвращает NewGraph
```

<a id="sym-1043214"></a>

## FBlueprintEditor::CollapseSelectionToMacro

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9203 · function

```
UEdGraph * FBlueprintEditor::CollapseSelectionToMacro(TSharedPtr<SGraphEditor> InRootGraph,TSet<UEdGraphNode * > & InCollapsableNodes,UEdGraphNode * & OutMacroNode)
```

AST · строки 9203–9261

```
9205 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = InRootGraph;
9206 Если (!FocusedGraphEd.IsValid())
9208   Возвращает nullptr
9211 Объявляет — UBlueprint* BP = GetBlueprintObj();
9213 Объявляет — UEdGraph* SourceGraph = FocusedGraphEd->GetCurrentGraph();
9214 Вызывает SourceGraph->Modify()
9216 Объявляет — UEdGraph* DestinationGraph = nullptr;
9218 Объявляет — FName DocumentName = FBlueprintEditorUtils::FindUniqueKismetName(BP, TEXT("NewMacro"));
9220 Записывает в DestinationGraph значение FBlueprintEditorUtils::CreateNewGraph(BP, DocumentName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass())
9221 Вызывает FBlueprintEditorUtils::AddMacroGraph(BP, DestinationGraph, /*bIsUserCreated=*/ true, nullptr)
9223 Объявляет — UK2Node_MacroInstance* GatewayNode = FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_MacroInstance>( SourceGraph, FVector2D(0.0f, 0.0f), EK2NewNodeFlags::None, [DestinationGraph](UK2Node_MacroInstance* NewInstance) { NewInstance->SetMacroGraph(DestinationGraph); } );
9233 Объявляет — TArray<UK2Node_Tunnel*> TunnelNodes;
9234 Вызывает GatewayNode->GetMacroGraph()->GetNodesOfClass(TunnelNodes)
9236 Объявляет — UK2Node_EditablePinBase* InputSink = nullptr;
9237 Объявляет — UK2Node_EditablePinBase* OutputSink = nullptr;
9240 Перебор — for (UK2Node_Tunnel* Node : TunnelNodes)
9242   Если (Node->IsEditable())
9244     Если (Node->bCanHaveOutputs)
9246       Записывает в InputSink значение Node
9248     Иначе
9248       Если (Node->bCanHaveInputs)
9250         Записывает в OutputSink значение Node
9255 Вызывает CollapseNodesIntoGraph(GatewayNode, InputSink, OutputSink, SourceGraph, DestinationGraph, InCollapsableNodes, /* bCanDiscardEmptyReturnNode */ false, /* bCanHaveWeakObjPtrParam */ false)
9257 Записывает в OutMacroNode значение GatewayNode
9258 Вызывает OutMacroNode->ReconstructNode()
9260 Возвращает DestinationGraph
```

<a id="sym-1043215"></a>

## FBlueprintEditor::CollapseSelectionToMacro::__anone448290e1702

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9228 · function

```
FBlueprintEditor::CollapseSelectionToMacro::__anone448290e1702(UK2Node_MacroInstance* NewInstance)
```

Лямбда AST · строки 9228–9230

```
9227 Захват лямбды — [DestinationGraph]
9229 Вызывает NewInstance->SetMacroGraph(DestinationGraph)
```

<a id="sym-1043216"></a>

## FBlueprintEditor::ExpandNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9263 · function

```
void FBlueprintEditor::ExpandNode(UEdGraphNode * InNodeToExpand,UEdGraph * InSourceGraph,TSet<UEdGraphNode * > & OutExpandedNodes)
```

AST · строки 9263–9330

```
9265 Объявляет — UEdGraph* DestinationGraph = InNodeToExpand->GetGraph();
9266 Объявляет — UEdGraph* SourceGraph = InSourceGraph;
9267 Вызывает check(SourceGraph)
9270 Вызывает DestinationGraph->Modify()
9271 Вызывает SourceGraph->Modify()
9272 Вызывает InNodeToExpand->Modify()
9274 Объявляет — UEdGraphNode* Entry = nullptr;
9275 Объявляет — UEdGraphNode* Result = nullptr;
9277 Объявляет — const bool bIsCollapsedGraph = InNodeToExpand->IsA<UK2Node_Composite>();
9279 Вызывает MoveNodesToGraph(MutableView(SourceGraph->Nodes), DestinationGraph, OutExpandedNodes, &Entry, &Result, bIsCollapsedGraph)
9281 Объявляет — UEdGraphPin* OutputExecPinReconnect = nullptr;
9282 Если (UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(InNodeToExpand))
9284   Объявляет — UEdGraphPin* ThenPin = CallFunction->GetThenPin();
9285   Если (ThenPin && ThenPin->LinkedTo.Num())
9287     Записывает в OutputExecPinReconnect значение ThenPin->LinkedTo[0]
9291 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
9292 Вызывает K2Schema->CollapseGatewayNode(Cast<UK2Node>(InNodeToExpand), Entry, Result, nullptr, &OutExpandedNodes)
9294 Если (Entry)
9296   Вызывает Entry->DestroyNode()
9299 Если (Result)
9301   Вызывает Result->DestroyNode()
9305 Если (SourceGraph->SubGraphs.Num() > 0)
9307   Вызывает DestinationGraph->SubGraphs.Append(SourceGraph->SubGraphs)
9308   Вызывает SourceGraph->SubGraphs.Empty()
9312 Вызывает InNodeToExpand->DestroyNode()
9315 Если (OutputExecPinReconnect)
9317   Цикл — for (TSet<UEdGraphNode*>::TConstIterator NodeIt(OutExpandedNodes); NodeIt; ++NodeIt)
9319     Объявляет — UEdGraphNode* Node = *NodeIt;
9320     Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
9323       Если (Node->Pins[PinIndex]->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec && Node->Pins[PinIndex]->Direction == EGPD_Output && Node->Pins[PinIndex]->LinkedTo.Num() == 0)
9325         Вызывает Node->Pins[PinIndex]->MakeLinkTo(OutputExecPinReconnect)
```

<a id="sym-1043217"></a>

## FBlueprintEditor::MoveNodesToGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9332 · function

```
void FBlueprintEditor::MoveNodesToGraph(TArray<UEdGraphNode * > & SourceNodes,UEdGraph * DestinationGraph,TSet<UEdGraphNode * > & OutExpandedNodes,UEdGraphNode ** OutEntry,UEdGraphNode ** OutResult,const bool bIsCollapsedGraph)
```

AST · строки 9332–9404

```
9335 Цикл с условием — while (SourceNodes.Num())
9337   Объявляет — UEdGraphNode* Node = SourceNodes.Pop();
9338   Объявляет — UEdGraph* OriginalGraph = Node->GetGraph();
9340   Вызывает Node->Modify()
9341   Вызывает OriginalGraph->Modify()
9342   Вызывает Node->Rename(/*NewName=*/ nullptr, /*NewOuter=*/ DestinationGraph, REN_DontCreateRedirectors)
9345   Вызывает OriginalGraph->RemoveNode(Node, false)
9349   Если (!bIsCollapsedGraph && !Node->CanPasteHere(DestinationGraph))
9351     Вызывает Node->BreakAllNodeLinks()
9352     Переходит к следующей итерации — continue;
9356   Если (Node->HasAllFlags(RF_Transient) && !DestinationGraph->HasAllFlags(RF_Transient))
9358     Вызывает Node->SetFlags(RF_Transactional)
9359     Вызывает Node->ClearFlags(RF_Transient)
9360     Объявляет — TArray<UObject*> Subobjects;
9361     Вызывает GetObjectsWithOuter(Node, Subobjects)
9362     Перебор — for (UObject* Subobject : Subobjects)
9364       Вызывает Subobject->ClearFlags(RF_Transient)
9365       Вызывает Subobject->SetFlags(RF_Transactional)
9369   Вызывает DestinationGraph->AddNode(Node, /* bFromUI */ false, /* bSelectNewNode */ false)
9371   Если (UK2Node_Composite* Composite = Cast<UK2Node_Composite>(Node))
9373     Вызывает OriginalGraph->SubGraphs.Remove(Composite->BoundGraph)
9374     Вызывает DestinationGraph->SubGraphs.Add(Composite->BoundGraph)
9379   Если (Node->GetClass() == UK2Node_Tunnel::StaticClass())
9381     Объявляет — UK2Node_Tunnel* TunnelNode = Cast<UK2Node_Tunnel>(Node);
9382     Если (TunnelNode->bCanHaveOutputs)
9384       Записывает в *OutEntry значение Node
9386     Иначе
9386       Если (TunnelNode->bCanHaveInputs)
9388         Записывает в *OutResult значение Node
9391   Иначе
9391     Если (Node->GetClass() == UK2Node_FunctionEntry::StaticClass())
9393       Записывает в *OutEntry значение Node
9395     Иначе
9395       Если (Node->GetClass() == UK2Node_FunctionResult::StaticClass())
9397         Записывает в *OutResult значение Node
9399       Иначе
9401         Вызывает OutExpandedNodes.Add(Node)
```

<a id="sym-1043218"></a>

## FBlueprintEditor::SaveEditedObjectState

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9406 · function

```
void FBlueprintEditor::SaveEditedObjectState()
```

AST · строки 9406–9415

```
9408 Вызывает check(IsEditingSingleBlueprint())
9411 Вызывает GetBlueprintObj()->LastEditedDocuments.Empty()
9414 Вызывает DocumentManager->SaveAllState()
```

<a id="sym-1043219"></a>

## FBlueprintEditor::RequestSaveEditedObjectState

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9417 · function

```
void FBlueprintEditor::RequestSaveEditedObjectState()
```

Выполняет присваивание bRequestedSavingOpenDocumentState из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9417–9420

```
9419 Записывает в bRequestedSavingOpenDocumentState значение true
```

<a id="sym-1043220"></a>

## FBlueprintEditor::GetBoundsForNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9422 · function

```
void FBlueprintEditor::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & OutRect,float InPadding) const
```

AST · строки 9422–9428

```
9424 Если (FocusedGraphEdPtr.IsValid())
9426   Вызывает FocusedGraphEdPtr.Pin()->GetBoundsForNode(InNode, OutRect, InPadding)
```

<a id="sym-1043221"></a>

## FBlueprintEditor::GetViewBookmark

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9430 · function

```
void FBlueprintEditor::GetViewBookmark(FGuid & BookmarkId)
```

AST · строки 9430–9438

```
9432 Вызывает BookmarkId.Invalidate()
9434 Если (FocusedGraphEdPtr.IsValid())
9436   Вызывает FocusedGraphEdPtr.Pin()->GetViewBookmark(BookmarkId)
```

<a id="sym-1043222"></a>

## FBlueprintEditor::GetViewLocation

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9440 · function

```
void FBlueprintEditor::GetViewLocation(FVector2D & Location,float & ZoomAmount)
```

AST · строки 9440–9451

```
9442 Записывает в Location значение FVector2D::ZeroVector
9443 Записывает в ZoomAmount значение 0.0f
9445 Если (FocusedGraphEdPtr.IsValid())
9447   Объявляет — FVector2f TempLocation;
9448   Вызывает FocusedGraphEdPtr.Pin()->GetViewLocation(TempLocation, ZoomAmount)
9449   Записывает в Location значение FVector2D(TempLocation)
```

<a id="sym-1043223"></a>

## FBlueprintEditor::SetViewLocation

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9453 · function

```
void FBlueprintEditor::SetViewLocation(const FVector2D & Location,float ZoomAmount,const FGuid & BookmarkId)
```

AST · строки 9453–9459

```
9455 Если (FocusedGraphEdPtr.IsValid())
9457   Вызывает FocusedGraphEdPtr.Pin()->SetViewLocation(UE::Slate::CastToVector2f(Location), ZoomAmount, BookmarkId)
```

<a id="sym-1043224"></a>

## FBlueprintEditor::Tick

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9461 · function

```
void FBlueprintEditor::Tick(float DeltaTime)
```

AST · строки 9461–9502

```
9463 Вызывает PreviewScene.UpdateCaptureContents()
9466 Если ( GetPreviewActor() == nullptr )
9468   Вызывает UpdatePreviewActor(GetBlueprintObj(), true)
9471 Если (bRequestedSavingOpenDocumentState)
9473   Записывает в bRequestedSavingOpenDocumentState значение false
9475   Вызывает SaveEditedObjectState()
9478 Если (InstructionsFadeCountdown > 0.f)
9480   Обновляет InstructionsFadeCountdown операцией -= с DeltaTime
9483 Если (bPendingDeferredClose)
9485   Объявляет — IAssetEditorInstance* EditorInst = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(GetBlueprintObj(), /*bFocusIfOpen =*/false);
9486   Вызывает check(EditorInst != nullptr)
9487   Вызывает EditorInst->CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
9489 Иначе
9492   Если (!DeferredNamespaceImports.IsEmpty())
9494     Объявляет — FImportNamespaceExParameters Params;
9495     Записывает в Params.NamespacesToImport значение MoveTemp(DeferredNamespaceImports)
9496     Вызывает ImportNamespaceEx(Params)
9499     Вызывает check(DeferredNamespaceImports.IsEmpty())
```

<a id="sym-1043225"></a>

## FBlueprintEditor::GetStatId

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9503 · function

```
TStatId FBlueprintEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBlueprintEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 9503–9506

```
9505 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBlueprintEditor, STATGROUP_Tickables)
```

<a id="sym-1043226"></a>

## FBlueprintEditor::OnStartEditingDefaultsClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9509 · function

```
void FBlueprintEditor::OnStartEditingDefaultsClicked()
```

Передаёт управление StartEditingDefaults с аргументами /*bAutoFocus=*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 9509–9512

```
9511 Вызывает StartEditingDefaults(/*bAutoFocus=*/ true)
```

<a id="sym-1043227"></a>

## FBlueprintEditor::OnListObjectsReferencedByClass

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9514 · function

```
void FBlueprintEditor::OnListObjectsReferencedByClass()
```

AST · строки 9514–9517

```
9516 Вызывает ObjectTools::ShowReferencedObjs(GetBlueprintObj()->GeneratedClass)
```

<a id="sym-1043228"></a>

## FBlueprintEditor::OnListObjectsReferencedByBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9519 · function

```
void FBlueprintEditor::OnListObjectsReferencedByBlueprint()
```

AST · строки 9519–9522

```
9521 Вызывает ObjectTools::ShowReferencedObjs(GetBlueprintObj())
```

<a id="sym-1043229"></a>

## FBlueprintEditor::OnRepairCorruptedBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9524 · function

```
void FBlueprintEditor::OnRepairCorruptedBlueprint()
```

AST · строки 9524–9528

```
9526 Объявляет — IKismetCompilerInterface& Compiler = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>(KISMET_COMPILER_MODULENAME);
9527 Вызывает Compiler.RecoverCorruptedBlueprint(GetBlueprintObj())
```

<a id="sym-1043230"></a>

## FBlueprintEditor::StartEditingDefaults

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9530 · function

```
void FBlueprintEditor::StartEditingDefaults(bool bAutoFocus,bool bForceRefresh)
```

AST · строки 9530–9563

```
9532 Вызывает SetUISelectionState(FBlueprintEditor::SelectionState_ClassDefaults)
9534 Если (IsEditingSingleBlueprint())
9536   Если (GetBlueprintObj()->GeneratedClass != nullptr)
9538     Если (SubobjectEditor.IsValid() && GetBlueprintObj()->GeneratedClass->IsChildOf<AActor>())
9540       Вызывает SubobjectEditor->SelectRoot()
9542     Иначе
9544       Объявляет — UObject* DefaultObject = GetBlueprintObj()->GeneratedClass->GetDefaultObject();
9547       Объявляет — FString Title;
9548       Вызывает DefaultObject->GetName(Title)
9549       Объявляет — SKismetInspector::FShowDetailsOptions Options(FText::FromString(Title), bForceRefresh);
9550       Записывает в Options.bShowComponents значение false
9552       Вызывает Inspector->ShowDetailsForSingleObject(DefaultObject, Options)
9554       Если ( bAutoFocus )
9556         Вызывает TryInvokingDetailsTab()
9562 Вызывает RefreshStandAloneDefaultsEditor()
```

<a id="sym-1043231"></a>

## FBlueprintEditor::RefreshStandAloneDefaultsEditor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9565 · function

```
void FBlueprintEditor::RefreshStandAloneDefaultsEditor()
```

AST · строки 9565–9590

```
9568 Объявляет — SKismetInspector::FShowDetailsOptions Options(FText::GetEmpty(), true);
9570 Объявляет — TArray<UObject*> DefaultObjects;
9571 Цикл — for ( int32 i = 0; i < GetEditingObjects().Num(); ++i )
9573   Если (UBlueprint* Blueprint = Cast<UBlueprint>(GetEditingObjects()[i]))
9575     Если (CurrentUISelection == FBlueprintEditor::SelectionState_ClassSettings)
9577       Вызывает DefaultObjects.Add(Blueprint)
9579     Иначе
9579       Если (Blueprint->GeneratedClass)
9581         Вызывает DefaultObjects.Add(Blueprint->GeneratedClass->GetDefaultObject())
9586 Если ( DefaultObjects.Num() && DefaultEditor.IsValid() )
9588   Вызывает DefaultEditor->ShowDetailsForObjects(DefaultObjects)
```

<a id="sym-1043232"></a>

## FBlueprintEditor::RenameNewlyAddedAction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9592 · function

```
void FBlueprintEditor::RenameNewlyAddedAction(FName InActionName)
```

AST · строки 9592–9604

```
9594 Вызывает TabManager->TryInvokeTab(FBlueprintEditorTabs::MyBlueprintID)
9595 Вызывает TryInvokingDetailsTab(/*Flash*/false)
9597 Если (MyBlueprintWidget.IsValid())
9600   Вызывает MyBlueprintWidget->Refresh()
9601   Вызывает MyBlueprintWidget->SelectItemByName(InActionName,ESelectInfo::OnMouseClick)
9602   Вызывает MyBlueprintWidget->OnRequestRenameOnActionNode()
```

<a id="sym-1043233"></a>

## FBlueprintEditor::OnAddNewVariable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9606 · function

```
void FBlueprintEditor::OnAddNewVariable()
```

AST · строки 9606–9622

```
9608 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddVariable", "Add Variable") );
9610 Объявляет — FName VarName = FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("NewVar"));
9612 Объявляет — bool bSuccess = MyBlueprintWidget.IsValid() && FBlueprintEditorUtils::AddMemberVariable(GetBlueprintObj(), VarName, MyBlueprintWidget->GetLastPinTypeUsed());
9614 Если (!bSuccess)
9616   Вызывает LogSimpleMessage( LOCTEXT("AddVariable_Error", "Adding new variable failed.") )
9618 Иначе
9620   Вызывает RenameNewlyAddedAction(VarName)
```

<a id="sym-1043234"></a>

## FBlueprintEditor::CanAddNewLocalVariable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9624 · function

```
bool FBlueprintEditor::CanAddNewLocalVariable() const
```

AST · строки 9624–9638

```
9626 Если (InEditingMode())
9628   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
9629   Если (!FocusedGraphEd.IsValid())
9631     Возвращает false
9634   Объявляет — UEdGraph* TargetGraph = FBlueprintEditorUtils::GetTopLevelGraph(FocusedGraphEd->GetCurrentGraph());
9635   Возвращает TargetGraph->GetSchema()->GetGraphType(TargetGraph) == GT_Function
9637 Возвращает false
```

<a id="sym-1043235"></a>

## FBlueprintEditor::OnAddNewLocalVariable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9640 · function

```
void FBlueprintEditor::OnAddNewLocalVariable()
```

AST · строки 9640–9663

```
9642 Если (!CanAddNewLocalVariable())
9644   Завершает вызов без значения
9648 Объявляет — UEdGraph* TargetGraph = FBlueprintEditorUtils::GetTopLevelGraph(FocusedGraphEdPtr.Pin()->GetCurrentGraph());
9649 Вызывает check(TargetGraph->GetSchema()->GetGraphType(TargetGraph) == GT_Function)
9651 Объявляет — FName VarName = FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("NewLocalVar"), FindUField<UFunction>(GetBlueprintObj()->SkeletonGeneratedClass, TargetGraph->GetFName()));
9653 Объявляет — bool bSuccess = MyBlueprintWidget.IsValid() && FBlueprintEditorUtils::AddLocalVariable(GetBlueprintObj(), TargetGraph, VarName, MyBlueprintWidget->GetLastPinTypeUsed());
9655 Если (!bSuccess)
9657   Вызывает LogSimpleMessage( LOCTEXT("AddLocalVariable_Error", "Adding new local variable failed.") )
9659 Иначе
9661   Вызывает RenameNewlyAddedAction(VarName)
```

<a id="sym-1043236"></a>

## FBlueprintEditor::OnPasteNewLocalVariable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9665 · function

```
void FBlueprintEditor::OnPasteNewLocalVariable(const FBPVariableDescription & VariableDescription)
```

AST · строки 9665–9682

```
9667 Если (!CanAddNewLocalVariable())
9669   Завершает вызов без значения
9673 Объявляет — UEdGraph* TargetGraph = FBlueprintEditorUtils::GetTopLevelGraph(FocusedGraphEdPtr.Pin()->GetCurrentGraph());
9674 Вызывает check(TargetGraph->GetSchema()->GetGraphType(TargetGraph) == GT_Function)
9676 Объявляет — bool bSuccess = MyBlueprintWidget.IsValid() && FBlueprintEditorUtils::AddLocalVariable(GetBlueprintObj(), TargetGraph, VariableDescription.VarName, VariableDescription.VarType, VariableDescription.DefaultValue);
9678 Если (!bSuccess)
9680   Вызывает LogSimpleMessage( LOCTEXT("PasteLocalVariable_Error", "Pasting new local variable failed.") )
```

<a id="sym-1043237"></a>

## FBlueprintEditor::OnAddNewDelegate

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9684 · function

```
void FBlueprintEditor::OnAddNewDelegate()
```

AST · строки 9684–9730

```
9686 Если (!AddNewDelegateIsVisible())
9688   Завершает вызов без значения
9691 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
9692 Вызывает check(nullptr != K2Schema)
9693 Объявляет — UBlueprint* const Blueprint = GetBlueprintObj();
9694 Вызывает check(nullptr != Blueprint)
9696 Объявляет — FName Name = FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), TEXT("NewEventDispatcher"));
9699 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddNewDelegate", "Add New Event Dispatcher") );
9700 Вызывает Blueprint->Modify()
9702 Объявляет — FEdGraphPinType DelegateType;
9703 Записывает в DelegateType.PinCategory значение UEdGraphSchema_K2::PC_MCDelegate
9704 Объявляет — const bool bVarCreatedSuccess = FBlueprintEditorUtils::AddMemberVariable(Blueprint, Name, DelegateType);
9705 Если (!bVarCreatedSuccess)
9707   Вызывает LogSimpleMessage( LOCTEXT("AddDelegateVariable_Error", "Adding new delegate variable failed.") )
9708   Завершает вызов без значения
9711 Объявляет — UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, Name, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
9712 Если (!NewGraph)
9714   Вызывает FBlueprintEditorUtils::RemoveMemberVariable(Blueprint, Name)
9715   Вызывает LogSimpleMessage( LOCTEXT("AddDelegateVariable_Error", "Adding new delegate variable failed.") )
9716   Завершает вызов без значения
9719 Записывает в NewGraph->bEditable значение false
9721 Вызывает K2Schema->CreateDefaultNodesForGraph(*NewGraph)
9722 Вызывает K2Schema->CreateFunctionGraphTerminators(*NewGraph, (UClass*)nullptr)
9723 Вызывает K2Schema->AddExtraFunctionFlags(NewGraph, (FUNC_BlueprintCallable|FUNC_BlueprintEvent|FUNC_Public))
9724 Вызывает K2Schema->MarkFunctionEntryAsEditable(NewGraph, true)
9726 Вызывает Blueprint->DelegateSignatureGraphs.Add(NewGraph)
9727 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
9729 Вызывает RenameNewlyAddedAction(Name)
```

<a id="sym-1043238"></a>

## FBlueprintEditor::NewDocument_OnClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9732 · function

```
void FBlueprintEditor::NewDocument_OnClicked(ECreatedDocumentType GraphType)
```

AST · строки 9732–9814

```
9734 Если (!NewDocument_IsVisibleForType(GraphType))
9736   Завершает вызов без значения
9739 Объявляет — FText DocumentNameText;
9740 Объявляет — bool bResetMyBlueprintFilter = false;
9742 Выбор ветви — switch (GraphType)
9744   Ветка CGT_NewFunctionGraph
9745     Записывает в DocumentNameText значение LOCTEXT("NewDocFuncName", "NewFunction")
9746     Записывает в bResetMyBlueprintFilter значение true
9747     Выходит из ближайшего цикла или switch — break;
9748   Ветка CGT_NewEventGraph
9749     Записывает в DocumentNameText значение LOCTEXT("NewDocEventGraphName", "NewEventGraph")
9750     Записывает в bResetMyBlueprintFilter значение true
9751     Выходит из ближайшего цикла или switch — break;
9752   Ветка CGT_NewMacroGraph
9753     Записывает в DocumentNameText значение LOCTEXT("NewDocMacroName", "NewMacro")
9754     Записывает в bResetMyBlueprintFilter значение true
9755     Выходит из ближайшего цикла или switch — break;
9756   Ветка CGT_NewAnimationLayer
9757     Записывает в DocumentNameText значение LOCTEXT("NewDocAnimationLayerName", "NewAnimationLayer")
9758     Записывает в bResetMyBlueprintFilter значение true
9759     Выходит из ближайшего цикла или switch — break;
9760   Ветка default
9761     Записывает в DocumentNameText значение LOCTEXT("NewDocNewName", "NewDocument")
9762     Выходит из ближайшего цикла или switch — break;
9765 Объявляет — FName DocumentName = FName(*DocumentNameText.ToString());
9768 Записывает в DocumentName значение FBlueprintEditorUtils::FindUniqueKismetName(GetBlueprintObj(), DocumentNameText.ToString())
9770 Вызывает check(IsEditingSingleBlueprint())
9772 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddNewFunction", "Add New Function") );
9773 Вызывает GetBlueprintObj()->Modify()
9775 Объявляет — UEdGraph* NewGraph = nullptr;
9777 Если (GraphType == CGT_NewFunctionGraph)
9779   Записывает в NewGraph значение FBlueprintEditorUtils::CreateNewGraph(GetBlueprintObj(), DocumentName, UEdGraph::StaticClass(), GetDefaultSchemaClass())
9780   Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(GetBlueprintObj(), NewGraph, /*bIsUserCreated=*/ true, nullptr)
9782 Иначе
9782   Если (GraphType == CGT_NewMacroGraph)
9784     Записывает в NewGraph значение FBlueprintEditorUtils::CreateNewGraph(GetBlueprintObj(), DocumentName, UEdGraph::StaticClass(), GetDefaultSchemaClass())
9785     Вызывает FBlueprintEditorUtils::AddMacroGraph(GetBlueprintObj(), NewGraph, /*bIsUserCreated=*/ true, nullptr)
9787   Иначе
9787     Если (GraphType == CGT_NewEventGraph)
9789       Записывает в NewGraph значение FBlueprintEditorUtils::CreateNewGraph(GetBlueprintObj(), DocumentName, UEdGraph::StaticClass(), GetDefaultSchemaClass())
9790       Вызывает FBlueprintEditorUtils::AddUbergraphPage(GetBlueprintObj(), NewGraph)
9792     Иначе
9792       Если (GraphType == CGT_NewAnimationLayer)
9795         Записывает в NewGraph значение FBlueprintEditorUtils::CreateNewGraph(GetBlueprintObj(), DocumentName, UAnimationGraph::StaticClass(), UAnimationGraphSchema::StaticClass())
9796         Вызывает FBlueprintEditorUtils::AddDomainSpecificGraph(GetBlueprintObj(), NewGraph)
9798       Иначе
9800         Вызывает ensureMsgf(false, TEXT("GraphType is invalid") )
9804 Если (NewGraph)
9806   Вызывает OpenDocument(NewGraph, FDocumentTracker::OpenNewDocument)
9808   Вызывает RenameNewlyAddedAction(DocumentName)
9810 Иначе
9812   Вызывает LogSimpleMessage( LOCTEXT("AddDocument_Error", "Adding new document failed.") )
```

<a id="sym-1043239"></a>

## FBlueprintEditor::NewDocument_IsVisibleForType

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9816 · function

```
bool FBlueprintEditor::NewDocument_IsVisibleForType(ECreatedDocumentType GraphType) const
```

AST · строки 9816–9857

```
9818 Выбор ветви — switch (GraphType)
9820   Ветка CGT_NewVariable
9821     Возвращает (GetBlueprintObj()->BlueprintType != BPTYPE_FunctionLibrary) && (GetBlueprintObj()->BlueprintType != BPTYPE_Interface) && (GetBlueprintObj()->BlueprintType != BPTYPE_MacroLibrary)
9824   Ветка CGT_NewFunctionGraph
9826     Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(GetBlueprintObj()))
9828       Возвращает (GetBlueprintObj()->BlueprintType != BPTYPE_Interface)
9830     Иначе
9832       Возвращает (GetBlueprintObj()->BlueprintType != BPTYPE_MacroLibrary)
9835   Ветка CGT_NewMacroGraph
9836     Возвращает (GetBlueprintObj()->BlueprintType == BPTYPE_MacroLibrary) || (GetBlueprintObj()->BlueprintType == BPTYPE_Normal) || (GetBlueprintObj()->BlueprintType == BPTYPE_LevelScript)
9837   Ветка CGT_NewAnimationLayer
9839     Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(GetBlueprintObj()))
9841       Объявляет — UAnimBlueprint* RootBlueprint = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint);
9842       Если (RootBlueprint == nullptr)
9844         Возвращает true
9848     Выходит из ближайшего цикла или switch — break;
9849   Ветка CGT_NewEventGraph
9850     Возвращает FBlueprintEditorUtils::DoesSupportEventGraphs(GetBlueprintObj())
9851   Ветка CGT_NewLocalVariable
9852     Возвращает FBlueprintEditorUtils::DoesSupportLocalVariables(GetFocusedGraph()) && IsFocusedGraphEditable()
9856 Возвращает false
```

<a id="sym-1043240"></a>

## FBlueprintEditor::GetDefaultSchemaClass

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9859 · function

```
TSubclassOf<UEdGraphSchema> FBlueprintEditor::GetDefaultSchemaClass() const
```

Возвращает результат UEdGraphSchema_K2::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9859–9862

```
9861 Возвращает UEdGraphSchema_K2::StaticClass()
```

<a id="sym-1043241"></a>

## FBlueprintEditor::AddNewDelegateIsVisible

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9864 · function

```
bool FBlueprintEditor::AddNewDelegateIsVisible() const
```

AST · строки 9864–9871

```
9866 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
9867 Возвращает (nullptr != Blueprint) && (Blueprint->BlueprintType != BPTYPE_Interface) && (Blueprint->BlueprintType != BPTYPE_MacroLibrary) && (Blueprint->BlueprintType != BPTYPE_FunctionLibrary)
```

<a id="sym-1043242"></a>

## FBlueprintEditor::NotifyPreChange

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9873 · function

```
void FBlueprintEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 9873–9882

```
9877 Объявляет — FString PropertyName = PropertyAboutToChange->GetName();
9878 Если (FocusedGraphEdPtr.IsValid())
9880   Вызывает FocusedGraphEdPtr.Pin()->NotifyPrePropertyChange(PropertyName)
```

<a id="sym-1043243"></a>

## FBlueprintEditor::NotifyPostChange

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9884 · function

```
void FBlueprintEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 9884–9924

```
9886 Объявляет — FString PropertyName = PropertyThatChanged->GetName();
9887 Если (FocusedGraphEdPtr.IsValid())
9889   Вызывает FocusedGraphEdPtr.Pin()->NotifyPostPropertyChange(PropertyChangedEvent, PropertyName)
9892 Если (IsEditingSingleBlueprint())
9894   Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
9895   Объявляет — UPackage* BlueprintPackage = Blueprint->GetOutermost();
9898   Объявляет — bool bPropertyInBlueprint = false;
9899   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < PropertyChangedEvent.GetNumObjectsBeingEdited(); ++ObjectIndex)
9901     Объявляет — const UObject* Object = PropertyChangedEvent.GetObjectBeingEdited(ObjectIndex);
9902     Если (Object && Object->GetOutermost() == BlueprintPackage)
9904       Записывает в bPropertyInBlueprint значение true
9905       Выходит из ближайшего цикла или switch — break;
9909   Если (bPropertyInBlueprint)
9912     Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
9914       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint, PropertyChangedEvent)
9917       Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(Blueprint)
9921     Вызывает UpdateSubobjectPreview(PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
```

<a id="sym-1043244"></a>

## FBlueprintEditor::ShouldShowPublicViewControl

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9926 · function

```
bool FBlueprintEditor::ShouldShowPublicViewControl() const
```

AST · строки 9926–9930

```
9929 Возвращает !bWasOpenedInDefaultsMode || CurrentUISelection != FBlueprintEditor::SelectionState_ClassSettings
```

<a id="sym-1043245"></a>

## FBlueprintEditor::OnFinishedChangingProperties

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9932 · function

```
void FBlueprintEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9932–9946

```
9934 Объявляет — FName PropertyName = PropertyChangedEvent.GetPropertyName();
9935 Объявляет — FName MemberPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : PropertyName;
9938 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_Switch, bHasDefaultPin)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_SwitchInteger, StartIndex)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_SwitchString, PinNames)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_SwitchName, PinNames)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_SwitchString, bIsCaseSensitive)))
9944   Вызывает DocumentManager->RefreshAllTabs()
```

<a id="sym-1043246"></a>

## FBlueprintEditor::OnPreObjectPropertyChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9948 · function

```
void FBlueprintEditor::OnPreObjectPropertyChanged(UObject * InObject,const FEditPropertyChain & EditPropertyChain)
```

AST · строки 9948–10030

```
9950 Если (GetDefault<UBlueprintEditorSettings>()->bDoNotMarkAllInstancesDirtyOnDefaultValueChange)
9953   Объявляет — TSharedPtr<SKismetInspector> CurrentInspectorWidget;
9954   Если (GetCurrentMode() == FBlueprintEditorApplicationModes::BlueprintDefaultsMode)
9956     Записывает в CurrentInspectorWidget значение DefaultEditor
9958   Иначе
9960     Записывает в CurrentInspectorWidget значение Inspector
9967   Если (CurrentInspectorWidget.IsValid())
9969     Вызывает check(InObject)
9971     Объявляет — auto IsSubobjectOfAnySelectedObject = [](const UObject* InObject, const TArray<TWeakObjectPtr<UObject>>& SelectedObjects) { for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects) { if (SelectedObject.IsValid() && InObject->IsInOuter(SelectedObject.Get())) { return true; } } return false; };
9986     Объявляет — bool bIsObjectSelectedForEditing = false;
9987     Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = CurrentInspectorWidget->GetSelectedObjects();
9988     Если (SelectedObjects.Contains(InObject) || IsSubobjectOfAnySelectedObject(InObject, SelectedObjects))
9990       Записывает в bIsObjectSelectedForEditing значение true
9992     Иначе
9992       Если (IsEditingSingleBlueprint())
9995         Объявляет — FProperty* PropertyAboutToChange = nullptr;
9996         Если (FEditPropertyChain::TDoubleLinkedListNode* PropertyNode = EditPropertyChain.GetActiveNode())
9998           Записывает в PropertyAboutToChange значение PropertyNode->GetValue()
10004         Если (PropertyAboutToChange)
10006           Объявляет — const UBlueprint* BlueprintContext = GetBlueprintObj();
10007           Вызывает check(BlueprintContext)
10012           Объявляет — const UClass* OwnerClass = PropertyAboutToChange->GetOwnerClass();
10013           Если (OwnerClass && OwnerClass->ClassGeneratedBy == BlueprintContext && BlueprintContext->SkeletonGeneratedClass)
10015             Записывает в PropertyAboutToChange значение BlueprintContext->SkeletonGeneratedClass->FindPropertyByName(PropertyAboutToChange->GetFName())
10016             Если (PropertyAboutToChange && SelectedObjects.Contains(PropertyAboutToChange->GetUPropertyWrapper()) && InObject == OwnerClass->GetDefaultObject())
10018               Записывает в bIsObjectSelectedForEditing значение true
10024     Если (bIsObjectSelectedForEditing)
10026       Вызывает InObject->SetEditChangePropagationFlags(EEditChangePropagationFlags::OnlyMarkRealignedInstancesAsDirty)
```

<a id="sym-1043247"></a>

## FBlueprintEditor::OnPreObjectPropertyChanged::__anone448290e1802

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 9972 · function

```
FBlueprintEditor::OnPreObjectPropertyChanged::__anone448290e1802(const UObject* InObject, const TArray<TWeakObjectPtr<UObject>>& SelectedObjects)
```

Лямбда AST · строки 9972–9982

```
9971 Захват лямбды — []
9973 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
9975   Если (SelectedObject.IsValid() && InObject->IsInOuter(SelectedObject.Get()))
9977     Возвращает true
9981 Возвращает false
```

<a id="sym-1043248"></a>

## FBlueprintEditor::OnPostObjectPropertyChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10032 · function

```
void FBlueprintEditor::OnPostObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 10032–10038

```
10034 Вызывает check(InObject)
10037 Вызывает InObject->SetEditChangePropagationFlags(EEditChangePropagationFlags::None)
```

<a id="sym-1043249"></a>

## FBlueprintEditor::GetToolkitFName

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10040 · function

```
FName FBlueprintEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "BlueprintEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10040–10043

```
10042 Возвращает FName("BlueprintEditor")
```

<a id="sym-1043250"></a>

## FBlueprintEditor::GetContextFromBlueprintType

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10045 · function

```
FName FBlueprintEditor::GetContextFromBlueprintType(EBlueprintType InType)
```

AST · строки 10045–10059

```
10047 Выбор ветви — switch (InType)
10049   Ветка default
10050   Ветка BPTYPE_Normal
10051     Возвращает FName("BlueprintEditor")
10052   Ветка BPTYPE_MacroLibrary
10053     Возвращает FName("BlueprintEditor.MacroLibrary")
10054   Ветка BPTYPE_Interface
10055     Возвращает FName("BlueprintEditor.Interface")
10056   Ветка BPTYPE_LevelScript
10057     Возвращает FName("BlueprintEditor.LevelScript")
```

<a id="sym-1043251"></a>

## FBlueprintEditor::GetToolkitContextFName

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10061 · function

```
FName FBlueprintEditor::GetToolkitContextFName() const
```

AST · строки 10061–10069

```
10063 Если (GetBlueprintObj())
10065   Возвращает GetContextFromBlueprintType(GetBlueprintObj()->BlueprintType)
10068 Возвращает FName("BlueprintEditor")
```

<a id="sym-1043252"></a>

## FBlueprintEditor::GetBaseToolkitName

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10071 · function

```
FText FBlueprintEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Blueprint Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10071–10074

```
10073 Возвращает LOCTEXT( "AppLabel", "Blueprint Editor" )
```

<a id="sym-1043253"></a>

## FBlueprintEditor::GetToolkitName

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10076 · function

```
FText FBlueprintEditor::GetToolkitName() const
```

AST · строки 10076–10118

```
10078 Объявляет — const auto& EditingObjs = GetEditingObjects();
10080 Если ( IsEditingSingleBlueprint() )
10082   Если (FBlueprintEditorUtils::IsLevelScriptBlueprint(GetBlueprintObj()))
10084     Объявляет — const FString& LevelName = FPackageName::GetShortFName( GetBlueprintObj()->GetOutermost()->GetFName().GetPlainNameString() ).GetPlainNameString();
10085     Возвращает FText::FromString(LevelName)
10087   Иначе
10089     Возвращает FText::FromString(GetBlueprintObj()->GetName())
10093 Объявляет — TSubclassOf< UObject > SharedParentClass = nullptr;
10095 Перебор — for (UObject* EditingObj : EditingObjs)
10097   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(EditingObj);
10098   Вызывает check( Blueprint )
10101   Если ( *SharedParentClass == nullptr )
10103     Записывает в SharedParentClass значение Blueprint->ParentClass
10108   Цикл с условием — while( !Blueprint->ParentClass->IsChildOf( SharedParentClass ) )
10110     Записывает в SharedParentClass значение SharedParentClass->GetSuperClass()
10114 Объявляет — FFormatNamedArguments Args;
10115 Вызывает Args.Add( TEXT("NumberOfObjects"), EditingObjs.Num() )
10116 Вызывает Args.Add( TEXT("ObjectName"), FText::FromString( SharedParentClass->GetName() ) )
10117 Возвращает FText::Format( NSLOCTEXT("KismetEditor", "ToolkitTitle_UniqueLayerName", "{NumberOfObjects} {ClassName} - Class Defaults"), Args )
```

<a id="sym-1043254"></a>

## FBlueprintEditor::GetToolkitToolTipText

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10120 · function

```
FText FBlueprintEditor::GetToolkitToolTipText() const
```

AST · строки 10120–10165

```
10122 Объявляет — const auto& EditingObjs = GetEditingObjects();
10124 Если ( IsEditingSingleBlueprint() )
10126   Если (FBlueprintEditorUtils::IsLevelScriptBlueprint(GetBlueprintObj()))
10128     Объявляет — const FString& LevelName = FPackageName::GetShortFName( GetBlueprintObj()->GetOutermost()->GetFName().GetPlainNameString() ).GetPlainNameString();
10130     Объявляет — FFormatNamedArguments Args;
10131     Вызывает Args.Add( TEXT("LevelName"), FText::FromString( LevelName ) )
10132     Возвращает FText::Format( NSLOCTEXT("KismetEditor", "LevelScriptAppToolTip", "{LevelName} - Level Blueprint Editor"), Args )
10134   Иначе
10136     Возвращает FAssetEditorToolkit::GetToolTipTextForObject( GetBlueprintObj() )
10140 Объявляет — TSubclassOf< UObject > SharedParentClass = nullptr;
10142 Перебор — for (UObject* EditingObj : EditingObjs)
10144   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(EditingObj);
10145   Вызывает check( Blueprint )
10148   Если ( *SharedParentClass == nullptr )
10150     Записывает в SharedParentClass значение Blueprint->ParentClass
10155   Цикл с условием — while( !Blueprint->ParentClass->IsChildOf( SharedParentClass ) )
10157     Записывает в SharedParentClass значение SharedParentClass->GetSuperClass()
10161 Объявляет — FFormatNamedArguments Args;
10162 Вызывает Args.Add( TEXT("NumberOfObjects"), EditingObjs.Num() )
10163 Вызывает Args.Add( TEXT("ClassName"), FText::FromString( SharedParentClass->GetName() ) )
10164 Возвращает FText::Format( NSLOCTEXT("KismetEditor", "ToolkitTitle_UniqueLayerName", "{NumberOfObjects} {ClassName} - Class Defaults"), Args )
```

<a id="sym-1043255"></a>

## FBlueprintEditor::GetWorldCentricTabColorScale

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10167 · function

```
FLinearColor FBlueprintEditor::GetWorldCentricTabColorScale() const
```

AST · строки 10167–10177

```
10169 Если ((IsEditingSingleBlueprint()) && FBlueprintEditorUtils::IsLevelScriptBlueprint(GetBlueprintObj()))
10171   Возвращает FLinearColor( 0.0f, 0.2f, 0.3f, 0.5f )
10173 Иначе
10175   Возвращает FLinearColor( 0.0f, 0.0f, 0.3f, 0.5f )
```

<a id="sym-1043256"></a>

## FBlueprintEditor::IsBlueprintEditor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10179 · function

```
bool FBlueprintEditor::IsBlueprintEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 10179–10182

```
10181 Возвращает true
```

<a id="sym-1043257"></a>

## FBlueprintEditor::GetWorldCentricTabPrefix

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10184 · function

```
FString FBlueprintEditor::GetWorldCentricTabPrefix() const
```

AST · строки 10184–10196

```
10186 Вызывает check(IsEditingSingleBlueprint())
10188 Если (FBlueprintEditorUtils::IsLevelScriptBlueprint(GetBlueprintObj()))
10190   Возвращает NSLOCTEXT("KismetEditor", "WorldCentricTabPrefix_LevelScript", "Script ").ToString()
10192 Иначе
10194   Возвращает NSLOCTEXT("KismetEditor", "WorldCentricTabPrefix_Blueprint", "Blueprint ").ToString()
```

<a id="sym-1043258"></a>

## FBlueprintEditor::VariableListWasUpdated

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10198 · function

```
void FBlueprintEditor::VariableListWasUpdated()
```

Передаёт управление StartEditingDefaults с аргументами /*bAutoFocus=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 10198–10201

```
10200 Вызывает StartEditingDefaults(/*bAutoFocus=*/ false)
```

<a id="sym-1043259"></a>

## FBlueprintEditor::GetBoundsForSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10203 · function

```
bool FBlueprintEditor::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

AST · строки 10203–10211

```
10205 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
10206 Если (FocusedGraphEd.IsValid())
10208   Возвращает FocusedGraphEd->GetBoundsForSelectedNodes(Rect, Padding)
10210 Возвращает false
```

<a id="sym-1043260"></a>

## FBlueprintEditor::OnRenameNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10213 · function

```
void FBlueprintEditor::OnRenameNode()
```

AST · строки 10213–10229

```
10215 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
10216 Если (FocusedGraphEd.IsValid())
10218   Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
10219   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
10221     Объявляет — UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt);
10222     Если (SelectedNode != nullptr && SelectedNode->GetCanRenameNode())
10224       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(SelectedNode, true)
10225       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1043261"></a>

## FBlueprintEditor::CanRenameNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10231 · function

```
bool FBlueprintEditor::CanRenameNodes() const
```

AST · строки 10231–10241

```
10233 Если (IsEditable(GetFocusedGraph()))
10235   Если (const UEdGraphNode* SelectedNode = GetSingleSelectedNode())
10237     Возвращает SelectedNode->GetCanRenameNode()
10240 Возвращает false
```

<a id="sym-1043262"></a>

## FBlueprintEditor::OnNodeVerifyTitleCommit

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10243 · function

```
bool FBlueprintEditor::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

AST · строки 10243–10275

```
10245 Объявляет — bool bValid(false);
10247 Если (NodeBeingChanged && NodeBeingChanged->GetCanRenameNode())
10250   Вызывает NodeBeingChanged->ErrorMsg.Empty()
10251   Записывает в NodeBeingChanged->bHasCompilerMessage значение false
10253   Если (!NameEntryValidator.IsValid())
10255     Записывает в NameEntryValidator значение FNameValidatorFactory::MakeValidator(NodeBeingChanged)
10258   Объявляет — EValidatorResult VResult = NameEntryValidator->IsValid(NewText.ToString(), true);
10259   Если (VResult == EValidatorResult::Ok)
10261     Записывает в bValid значение true
10263   Иначе
10263     Если (FocusedGraphEdPtr.IsValid())
10265       Объявляет — EValidatorResult Valid = NameEntryValidator->IsValid(NewText.ToString(), false);
10267       Записывает в NodeBeingChanged->bHasCompilerMessage значение true
10268       Записывает в NodeBeingChanged->ErrorMsg значение NameEntryValidator->GetErrorString(NewText.ToString(), Valid)
10269       Записывает в NodeBeingChanged->ErrorType значение EMessageSeverity::Error
10272 Вызывает NameEntryValidator.Reset()
10274 Возвращает bValid
```

<a id="sym-1043263"></a>

## FBlueprintEditor::OnNodeTitleCommitted

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10277 · function

```
void FBlueprintEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 10277–10289

```
10279 Если (NodeBeingChanged)
10281   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT( "K2_RenameNode", "RenameNode", "Rename Node" ) );
10282   Вызывает NodeBeingChanged->Modify()
10283   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
10284   Если (BookmarksWidget.IsValid())
10286     Вызывает BookmarksWidget->RefreshBookmarksTree()
```

<a id="sym-1043264"></a>

## FBlueprintEditor::OnEditTabClosed

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10295 · function

```
void FBlueprintEditor::OnEditTabClosed(TSharedRef<SDockTab> Tab)
```

AST · строки 10295–10302

```
10298 Если (GetBlueprintObj())
10300   Вызывает SaveEditedObjectState()
```

<a id="sym-1043265"></a>

## FBlueprintEditor::OpenGraphAndBringToFront

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10305 · function

```
TSharedPtr<SGraphEditor> FBlueprintEditor::OpenGraphAndBringToFront(UEdGraph * Graph,bool bSetFocus)
```

AST · строки 10305–10335

```
10307 Если (!IsValid(Graph))
10309   Возвращает TSharedPtr<SGraphEditor>()
10313 Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
10316 Объявляет — TSharedPtr<SDockTab> TabWithGraph = OpenDocument(Graph, FDocumentTracker::OpenNewDocument);
10317 Если (TabWithGraph.IsValid())
10321   Объявляет — TSharedRef<SGraphEditor> NewGraphEditor = StaticCastSharedRef<SGraphEditor>(TabWithGraph->GetContent());
10324   Если (bSetFocus)
10326     Вызывает NewGraphEditor->CaptureKeyboard()
10329   Возвращает NewGraphEditor
10331 Иначе
10333   Возвращает TSharedPtr<SGraphEditor>()
```

<a id="sym-1043266"></a>

## FBlueprintEditor::OpenDocument

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10337 · function

```
TSharedPtr<SDockTab> FBlueprintEditor::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

AST · строки 10337–10341

```
10339 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
10340 Возвращает DocumentManager->OpenDocument(Payload, Cause)
```

<a id="sym-1043267"></a>

## FBlueprintEditor::NavigateTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10343 · function

```
void FBlueprintEditor::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

Передаёт управление OpenDocument с аргументами nullptr, InCause. Сам вызов записан как отдельная инструкция.

AST · строки 10343–10346

```
10345 Вызывает OpenDocument(nullptr, InCause)
```

<a id="sym-1043268"></a>

## FBlueprintEditor::CloseDocumentTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10348 · function

```
void FBlueprintEditor::CloseDocumentTab(const UObject * DocumentID)
```

AST · строки 10348–10352

```
10350 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
10351 Вызывает DocumentManager->CloseTab(Payload)
```

<a id="sym-1043269"></a>

## FBlueprintEditor::FindOpenTabsContainingDocument

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10355 · function

```
bool FBlueprintEditor::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

AST · строки 10355–10365

```
10357 Объявляет — int32 StartingCount = Results.Num();
10359 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
10361 Вызывает DocumentManager->FindMatchingTabs( Payload, /*inout*/ Results)
10364 Возвращает (StartingCount != Results.Num())
```

<a id="sym-1043270"></a>

## FBlueprintEditor::RestoreEditedObjectState

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10367 · function

```
void FBlueprintEditor::RestoreEditedObjectState()
```

AST · строки 10367–10449

```
10369 Вызывает check(IsEditingSingleBlueprint())
10371 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
10372 Если (Blueprint->LastEditedDocuments.Num() == 0)
10374   Если (FBlueprintEditorUtils::SupportsConstructionScript(Blueprint))
10376     Вызывает Blueprint->LastEditedDocuments.Add(FBlueprintEditorUtils::FindUserConstructionScript(Blueprint))
10379   Если (Blueprint->SupportsEventGraphs())
10381     Вызывает Blueprint->LastEditedDocuments.Add(FBlueprintEditorUtils::FindEventGraph(Blueprint))
10385 Объявляет — TSet<FSoftObjectPath> PathsToRemove;
10386 Цикл — for (int32 i = 0; i < Blueprint->LastEditedDocuments.Num(); i++)
10388   Если (UObject* Obj = Blueprint->LastEditedDocuments[i].EditedObjectPath.ResolveObject())
10390     Если (UEdGraph* Graph = Cast<UEdGraph>(Obj))
10392       Если (FBlueprintEditorUtils::IsEventGraph(Graph) && !Blueprint->SupportsEventGraphs())
10394         Переходит к следующей итерации — continue;
10397       Операция — struct LocalStruct { static TSharedPtr<SDockTab> OpenGraphTree(FBlueprintEditor* InBlueprintEditor, UEdGraph* InGraph) { FDocumentTracker::EOpenDocumentCause OpenCause = FDocumentTracker::QuickNavigateCurrentDocument; for (UObject* OuterObject = InGraph->GetOuter(); OuterObject; OuterObject = OuterObject->GetOuter()) { if (OuterObject->IsA<UBlueprint>()) { // reached up to the blueprint for the graph, we are done climbing the tree OpenCause = FDocumentTracker::RestorePreviousDocument; break; } else if(UEdGraph* OuterGraph = Cast<UEdGraph>(OuterObject)) { // Found another graph, open it up OpenGraphTree(InBlueprintEditor, OuterGraph); break; } } return InBlueprintEditor->OpenDocument(InGraph, OpenCause); } }
10422       Объявляет — TSharedPtr<SDockTab> TabWithGraph = LocalStruct::OpenGraphTree(this, Graph);
10423       Если (TabWithGraph.IsValid())
10425         Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(TabWithGraph->GetContent());
10426         Вызывает GraphEditor->SetViewLocation(UE::Slate::CastToVector2f(Blueprint->LastEditedDocuments[i].SavedViewOffset), Blueprint->LastEditedDocuments[i].SavedZoomAmount)
10429     Иначе
10431       Объявляет — TSharedPtr<SDockTab> TabWithGraph = OpenDocument(Obj, FDocumentTracker::RestorePreviousDocument);
10434   Иначе
10436     Вызывает PathsToRemove.Add(Blueprint->LastEditedDocuments[i].EditedObjectPath)
10442 Если (PathsToRemove.Num() > 0)
10444   Вызывает Blueprint->LastEditedDocuments.RemoveAll([&PathsToRemove](const FEditedDocumentInfo& Entry) { return PathsToRemove.Contains(Entry.EditedObjectPath); })
```

<a id="sym-1043271"></a>

## FBlueprintEditor::RestoreEditedObjectState::LocalStruct::OpenGraphTree

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10399 · function

```
TSharedPtr<SDockTab> FBlueprintEditor::RestoreEditedObjectState::LocalStruct::OpenGraphTree(FBlueprintEditor * InBlueprintEditor,UEdGraph * InGraph)
```

AST · строки 10399–10420

```
10401 Объявляет — FDocumentTracker::EOpenDocumentCause OpenCause = FDocumentTracker::QuickNavigateCurrentDocument;
10403 Цикл — for (UObject* OuterObject = InGraph->GetOuter(); OuterObject; OuterObject = OuterObject->GetOuter())
10405   Если (OuterObject->IsA<UBlueprint>())
10408     Записывает в OpenCause значение FDocumentTracker::RestorePreviousDocument
10409     Выходит из ближайшего цикла или switch — break;
10411   Иначе
10411     Если (UEdGraph* OuterGraph = Cast<UEdGraph>(OuterObject))
10414       Вызывает OpenGraphTree(InBlueprintEditor, OuterGraph)
10415       Выходит из ближайшего цикла или switch — break;
10419 Возвращает InBlueprintEditor->OpenDocument(InGraph, OpenCause)
```

<a id="sym-1043272"></a>

## FBlueprintEditor::RestoreEditedObjectState::__anone448290e1902

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10445 · function

```
FBlueprintEditor::RestoreEditedObjectState::__anone448290e1902(const FEditedDocumentInfo& Entry)
```

Лямбда AST · строки 10445–10447

```
10444 Захват лямбды — [&PathsToRemove]
10446 Возвращает PathsToRemove.Contains(Entry.EditedObjectPath)
```

<a id="sym-1043273"></a>

## FBlueprintEditor::CanRecompileModules

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10451 · function

```
bool FBlueprintEditor::CanRecompileModules()
```

AST · строки 10451–10455

```
10454 Возвращает !IHotReloadModule::Get().IsCurrentlyCompiling()
```

<a id="sym-1043274"></a>

## FBlueprintEditor::OnCreateComment

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10457 · function

```
void FBlueprintEditor::OnCreateComment()
```

AST · строки 10457–10474

```
10459 Объявляет — TSharedPtr<SGraphEditor> GraphEditor = FocusedGraphEdPtr.Pin();
10460 Если (GraphEditor.IsValid())
10462   Если (UEdGraph* Graph = GraphEditor->GetCurrentGraph())
10464     Если (const UEdGraphSchema* Schema = Graph->GetSchema())
10466       Если (Schema->IsA(UEdGraphSchema_K2::StaticClass()))
10468         Объявляет — FEdGraphSchemaAction_K2AddComment CommentAction;
10469         Вызывает CommentAction.PerformAction(Graph, nullptr, GraphEditor->GetPasteLocation2f())
```

<a id="sym-1043275"></a>

## FBlueprintEditor::OnCreateCustomEvent

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10476 · function

```
void FBlueprintEditor::OnCreateCustomEvent()
```

AST · строки 10476–10495

```
10478 Объявляет — TSharedPtr<SGraphEditor> GraphEditor = FocusedGraphEdPtr.Pin();
10479 Если (GraphEditor.IsValid())
10481   Если (UEdGraph* Graph = GraphEditor->GetCurrentGraph())
10483     Если (const UEdGraphSchema* Schema = Graph->GetSchema())
10485       Если (Schema->IsA(UEdGraphSchema_K2::StaticClass()))
10488         Объявляет — FEdGraphSchemaAction_K2AddCustomEvent EventAction;
10489         Записывает в EventAction.NodeTemplate значение NewObject<UK2Node_CustomEvent>()
10490         Вызывает EventAction.PerformAction(Graph, nullptr, GraphEditor->GetPasteLocation2f())
```

<a id="sym-1043276"></a>

## FBlueprintEditor::SetPinVisibility

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10497 · function

```
void FBlueprintEditor::SetPinVisibility(SGraphEditor::EPinVisibility Visibility)
```

AST · строки 10497–10501

```
10499 Записывает в PinVisibility значение Visibility
10500 Вызывает OnSetPinVisibility.Broadcast(PinVisibility)
```

<a id="sym-1043277"></a>

## FBlueprintEditor::OnFindReferences

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10503 · function

```
void FBlueprintEditor::OnFindReferences(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

AST · строки 10503–10523

```
10505 Объявляет — TSharedPtr<SGraphEditor> GraphEditor = FocusedGraphEdPtr.Pin();
10506 Если (GraphEditor.IsValid())
10508   Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
10509   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
10511     Если (UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt))
10513       Объявляет — FString SearchTerm = SelectedNode->GetFindReferenceSearchString(Flags);
10514       Если (!SearchTerm.IsEmpty())
10517         Объявляет — const bool bSetFindWithinBlueprint = !bSearchAllBlueprints;
10518         Вызывает SummonSearchUI(bSetFindWithinBlueprint, SearchTerm)
```

<a id="sym-1043278"></a>

## FBlueprintEditor::CanFindReferences

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10525 · function

```
bool FBlueprintEditor::CanFindReferences()
```

AST · строки 10525–10528

```
10527 Возвращает GetSingleSelectedNode() != nullptr
```

<a id="sym-1043279"></a>

## FBlueprintEditor::GetPreviewActor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10530 · function

```
AActor * FBlueprintEditor::GetPreviewActor() const
```

AST · строки 10530–10567

```
10532 Если (!PreviewScene.IsInitialized())
10538   Если (AActor* Actor = PreviewActorPtr.Get())
10540     Вызывает UE_LOGF(LogBlueprint, Warning, "Expected preview actor '%ls' to be garbage collected, but it was not:", *Actor->GetName())
10541     Вызывает GEngine->Exec(Actor->GetWorld(), *FString::Printf(TEXT("obj refs name=\"%s\""), *Actor->GetPathName()))
10543   Вызывает PreviewActorPtr.Reset()
10544   Возвращает nullptr
10547 Объявляет — UBlueprint* PreviewBlueprint = GetBlueprintObj();
10551 Если ( PreviewActorPtr.IsStale(true) && PreviewBlueprint )
10553   Объявляет — UWorld* PreviewWorld = PreviewScene.GetWorld();
10554   Цикл — for ( TActorIterator<AActor> It(PreviewWorld); It; ++It )
10556     Объявляет — AActor* Actor = *It;
10557     Если ( !Actor->IsPendingKillPending() && Actor->GetClass()->ClassGeneratedBy == PreviewBlueprint )
10560       Записывает в PreviewActorPtr значение Actor
10561       Выходит из ближайшего цикла или switch — break;
10566 Возвращает PreviewActorPtr.Get()
```

<a id="sym-1043280"></a>

## FBlueprintEditor::UpdatePreviewActor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10569 · function

```
void FBlueprintEditor::UpdatePreviewActor(UBlueprint * InBlueprint,bool bInForceFullUpdate)
```

AST · строки 10569–10646

```
10572 Если ( !CanAccessComponentsMode() )
10574   Завершает вызов без значения
10577 Объявляет — AActor* PreviewActor = GetPreviewActor();
10580 Если ( InBlueprint != nullptr && InBlueprint->SimpleConstructionScript != nullptr )
10582   Вызывает InBlueprint->SimpleConstructionScript->BeginEditorComponentConstruction()
10585 Объявляет — UBlueprint* PreviewBlueprint = GetBlueprintObj();
10588 Если ( InBlueprint != PreviewBlueprint || bInForceFullUpdate )
10591   Вызывает DestroyPreview()
10594   Записывает в PreviewBlueprint значение InBlueprint
10597   Если ( PreviewBlueprint && PreviewBlueprint->GeneratedClass && PreviewBlueprint->GeneratedClass->IsChildOf(AActor::StaticClass()) )
10599     Объявляет — FVector SpawnLocation = FVector::ZeroVector;
10600     Объявляет — FRotator SpawnRotation = FRotator::ZeroRotator;
10603     Объявляет — FActorSpawnParameters SpawnInfo;
10604     Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
10605     Записывает в SpawnInfo.bNoFail значение true
10606     Записывает в SpawnInfo.ObjectFlags значение RF_Transient|RF_Transactional
10609     Объявляет — FMakeClassSpawnableOnScope TemporarilySpawnable(PreviewBlueprint->GeneratedClass);
10610     Записывает в PreviewActorPtr значение PreviewActor = PreviewScene.GetWorld()->SpawnActor(PreviewBlueprint->GeneratedClass, &SpawnLocation, &SpawnRotation, SpawnInfo)
10613     Вызывает check(PreviewActor)
10616     Если ( PreviewActor->IsHidden() )
10618       Вызывает PreviewActor->SetHidden(false)
10619       Вызывает PreviewActor->MarkComponentsRenderStateDirty()
10623     Если (FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice())
10625       Вызывает AudioDevice->Flush(PreviewScene.GetWorld())
10629     Если ( PreviewBlueprint->SimpleConstructionScript != nullptr )
10631       Вызывает PreviewBlueprint->SimpleConstructionScript->SetComponentEditorActorInstance(PreviewActor)
10635 Иначе
10635   Если ( PreviewActor )
10637     Вызывает PreviewActor->ReregisterAllComponents()
10638     Вызывает PreviewActor->RerunConstructionScripts()
10642 Если ( InBlueprint != nullptr && InBlueprint->SimpleConstructionScript != nullptr )
10644   Вызывает InBlueprint->SimpleConstructionScript->EndEditorComponentConstruction()
```

<a id="sym-1043281"></a>

## FBlueprintEditor::DestroyPreview

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10648 · function

```
void FBlueprintEditor::DestroyPreview()
```

AST · строки 10648–10681

```
10651 Если ( !CanAccessComponentsMode() )
10653   Завершает вызов без значения
10656 Объявляет — AActor* PreviewActor = GetPreviewActor();
10657 Если ( PreviewActor != nullptr )
10659   Вызывает check(PreviewScene.GetWorld())
10660   Вызывает PreviewScene.GetWorld()->EditorDestroyActor(PreviewActor, false)
10663 Объявляет — UBlueprint* PreviewBlueprint = GetBlueprintObj();
10665 Если ( PreviewBlueprint != nullptr )
10667   Если ( PreviewBlueprint->SimpleConstructionScript != nullptr && PreviewActor == PreviewBlueprint->SimpleConstructionScript->GetComponentEditorActorInstance() )
10671     Вызывает PreviewBlueprint->SimpleConstructionScript->ClearEditorComponentReferences()
10674     Вызывает PreviewBlueprint->SimpleConstructionScript->SetComponentEditorActorInstance(nullptr)
10677   Записывает в PreviewBlueprint значение nullptr
10680 Записывает в PreviewActorPtr значение nullptr
```

<a id="sym-1043282"></a>

## FBlueprintEditor::OnSpawnGraphNodeByShortcut

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10684 · function

```
FReply FBlueprintEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

AST с фрагментами · строки 10684–10689

```
10686 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OnSpawnGraphNodeByShortcut(InChord, FVector2D(InPosition), InGraph);
10688 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1043283"></a>

## FBlueprintEditor::OnSpawnGraphNodeByShortcut

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10691 · function

```
FReply FBlueprintEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2D & InPosition,UEdGraph * InGraph)
```

AST · строки 10691–10723

```
10693 Объявляет — UEdGraph* Graph = InGraph;
10694 Если (Graph == nullptr)
10696   Возвращает FReply::Handled()
10699 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
10701 Объявляет — TArray<UEdGraphNode*> OutNodes;
10702 Объявляет — FVector2D NodeSpawnPos = InPosition;
10703 Вызывает FBlueprintSpawnNodeCommands::Get().GetGraphActionByChord(InChord, InGraph, NodeSpawnPos, OutNodes)
10705 Объявляет — TSet<const UEdGraphNode*> NodesToSelect;
10707 Перебор — for (UEdGraphNode* CurrentNode : OutNodes)
10709   Вызывает NodesToSelect.Add(CurrentNode)
10713 Если (OutNodes.Num() > 0)
10715   Вызывает Graph->SelectNodeSet(NodesToSelect, /*bFromUI =*/true)
10717 Иначе
10719   Вызывает Transaction.Cancel()
10722 Возвращает FReply::Handled()
```

<a id="sym-1043284"></a>

## FBlueprintEditor::OnNodeSpawnedByKeymap

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10725 · function

```
void FBlueprintEditor::OnNodeSpawnedByKeymap()
```

Передаёт управление UpdateNodeCreationStats с аргументами  ENodeCreateAction::Keymap . Сам вызов записан как отдельная инструкция.

AST · строки 10725–10728

```
10727 Вызывает UpdateNodeCreationStats( ENodeCreateAction::Keymap )
```

<a id="sym-1043285"></a>

## FBlueprintEditor::UpdateNodeCreationStats

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10730 · function

```
void FBlueprintEditor::UpdateNodeCreationStats(const ENodeCreateAction::Type CreateAction)
```

AST · строки 10730–10750

```
10732 Выбор ветви — switch( CreateAction )
10734   Ветка ENodeCreateAction::MyBlueprintDragPlacement
10735     Операция — AnalyticsStats.MyBlueprintNodeDragPlacementCount++
10736     Выходит из ближайшего цикла или switch — break;
10737   Ветка ENodeCreateAction::PaletteDragPlacement
10738     Операция — AnalyticsStats.PaletteNodeDragPlacementCount++
10739     Выходит из ближайшего цикла или switch — break;
10740   Ветка ENodeCreateAction::GraphContext
10741     Операция — AnalyticsStats.NodeGraphContextCreateCount++
10742     Выходит из ближайшего цикла или switch — break;
10743   Ветка ENodeCreateAction::PinContext
10744     Операция — AnalyticsStats.NodePinContextCreateCount++
10745     Выходит из ближайшего цикла или switch — break;
10746   Ветка ENodeCreateAction::Keymap
10747     Операция — AnalyticsStats.NodeKeymapCreateCount++
10748     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1043286"></a>

## FBlueprintEditor::CustomizeSubobjectEditor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10752 · function

```
TSharedPtr<ISCSEditorCustomization> FBlueprintEditor::CustomizeSubobjectEditor(const USceneComponent * InComponentToCustomize) const
```

AST · строки 10752–10762

```
10754 Вызывает check(InComponentToCustomize)
10755 Объявляет — const TSharedPtr<ISCSEditorCustomization>* FoundCustomization = SubobjectEditorCustomizations.Find(InComponentToCustomize->GetClass()->GetFName());
10756 Если (FoundCustomization)
10758   Возвращает *FoundCustomization
10761 Возвращает TSharedPtr<ISCSEditorCustomization>()
```

<a id="sym-1043287"></a>

## FBlueprintEditor::GetPIEStatus

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10764 · function

```
FText FBlueprintEditor::GetPIEStatus() const
```

AST · строки 10764–10814

```
10766 Объявляет — UBlueprint* CurrentBlueprint = GetBlueprintObj();
10767 Объявляет — UWorld *DebugWorld = nullptr;
10768 Объявляет — ENetMode NetMode = NM_Standalone;
10769 Если (CurrentBlueprint)
10771   Записывает в DebugWorld значение CurrentBlueprint->GetWorldBeingDebugged()
10772   Если (DebugWorld)
10774     Записывает в NetMode значение DebugWorld->GetNetMode()
10776   Иначе
10778     Объявляет — UObject* ObjOuter = CurrentBlueprint->GetObjectBeingDebugged();
10779     Цикл с условием — while(DebugWorld == nullptr && ObjOuter != nullptr)
10781       Записывает в ObjOuter значение ObjOuter->GetOuter()
10782       Записывает в DebugWorld значение Cast<UWorld>(ObjOuter)
10785     Если (DebugWorld)
10788       Если (DebugWorld->PersistentLevel != nullptr && DebugWorld->PersistentLevel->OwningWorld != nullptr)
10790         Записывает в DebugWorld значение DebugWorld->PersistentLevel->OwningWorld
10793       Записывает в NetMode значение DebugWorld->GetNetMode()
10798 Если (NetMode == NM_ListenServer || NetMode == NM_DedicatedServer)
10800   Возвращает LOCTEXT("PIEStatusServerSimulating", "SERVER - SIMULATING")
10802 Иначе
10802   Если (NetMode == NM_Client)
10804     Объявляет — FWorldContext* PIEContext = GEngine->GetWorldContextFromWorld(DebugWorld);
10805     Если (PIEContext && PIEContext->PIEInstance > 1)
10807       Возвращает FText::Format(LOCTEXT("PIEStatusClientSimulatingFormat", "CLIENT {0} - SIMULATING"), FText::AsNumber(PIEContext->PIEInstance - 1))
10810     Возвращает LOCTEXT("PIEStatusClientSimulating", "CLIENT - SIMULATING")
10813 Возвращает LOCTEXT("PIEStatusSimulating", "SIMULATING")
```

<a id="sym-1043288"></a>

## FBlueprintEditor::IsEditingAnimGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10816 · function

```
bool FBlueprintEditor::IsEditingAnimGraph() const
```

AST · строки 10816–10830

```
10818 Если (FocusedGraphEdPtr.IsValid())
10820   Если (UEdGraph* CurrentGraph = FocusedGraphEdPtr.Pin()->GetCurrentGraph())
10822     Если (CurrentGraph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()) || (CurrentGraph->Schema == UAnimationStateMachineSchema::StaticClass()))
10824       Возвращает true
10829 Возвращает false
```

<a id="sym-1043289"></a>

## FBlueprintEditor::GetFocusedGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10832 · function

```
UEdGraph * FBlueprintEditor::GetFocusedGraph() const
```

AST · строки 10832–10845

```
10834 Если (FocusedGraphEdPtr.IsValid())
10836   Если (UEdGraph* Graph = FocusedGraphEdPtr.Pin()->GetCurrentGraph())
10838     Если (IsValid(Graph))
10840       Возвращает Graph
10844 Возвращает nullptr
```

<a id="sym-1043290"></a>

## FBlueprintEditor::IsEditable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10847 · function

```
bool FBlueprintEditor::IsEditable(UEdGraph * InGraph) const
```

AST · строки 10847–10850

```
10849 Возвращает InEditingMode() && !FBlueprintEditorUtils::IsGraphReadOnly(InGraph)
```

<a id="sym-1043291"></a>

## FBlueprintEditor::IsGraphReadOnly

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10852 · function

```
bool FBlueprintEditor::IsGraphReadOnly(UEdGraph * InGraph) const
```

Возвращает результат FBlueprintEditorUtils::IsGraphReadOnly с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10852–10855

```
10854 Возвращает FBlueprintEditorUtils::IsGraphReadOnly(InGraph)
```

<a id="sym-1043292"></a>

## FBlueprintEditor::GetInstructionTextOpacity

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10857 · function

```
float FBlueprintEditor::GetInstructionTextOpacity(UEdGraph * InGraph) const
```

AST · строки 10857–10873

```
10859 Объявляет — UBlueprintEditorSettings const* Settings = GetDefault<UBlueprintEditorSettings>();
10860 Если ((InGraph == nullptr) || !IsEditable(InGraph) || FBlueprintEditorUtils::IsGraphReadOnly(InGraph) || !Settings->bShowGraphInstructionText)
10862   Возвращает 0.0f
10864 Иначе
10864   Если ((InstructionsFadeCountdown > 0.0f) || (HasOpenActionMenu == InGraph))
10866     Возвращает InstructionsFadeCountdown / BlueprintEditorImpl::InstructionFadeDuration
10868   Иначе
10868     Если (BlueprintEditorImpl::GraphHasUserPlacedNodes(InGraph))
10870       Возвращает 0.0f
10872 Возвращает 1.0f
```

<a id="sym-1043293"></a>

## FBlueprintEditor::GetGraphDisplayName

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10875 · function

```
FText FBlueprintEditor::GetGraphDisplayName(const UEdGraph * Graph)
```

Возвращает результат FLocalKismetCallbacks::GetGraphDisplayName с аргументами Graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10875–10878

```
10877 Возвращает FLocalKismetCallbacks::GetGraphDisplayName(Graph)
```

<a id="sym-1043294"></a>

## FBlueprintEditor::GetGraphDecorationString

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10881 · function

```
FText FBlueprintEditor::GetGraphDecorationString(UEdGraph * InGraph) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10881–10884

```
10883 Возвращает FText::GetEmpty()
```

<a id="sym-1043295"></a>

## FBlueprintEditor::IsGraphInCurrentBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10886 · function

```
bool FBlueprintEditor::IsGraphInCurrentBlueprint(const UEdGraph * InGraph) const
```

AST · строки 10886–10899

```
10888 Объявляет — bool bEditable = true;
10890 Объявляет — UBlueprint* EditingBP = GetBlueprintObj();
10891 Если (EditingBP)
10893   Объявляет — TArray<UEdGraph*> Graphs;
10894   Вызывает EditingBP->GetAllGraphs(Graphs)
10895   Обновляет bEditable операцией &= с Graphs.Contains(InGraph)
10898 Возвращает bEditable
```

<a id="sym-1043296"></a>

## FBlueprintEditor::IsFocusedGraphEditable

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10901 · function

```
bool FBlueprintEditor::IsFocusedGraphEditable() const
```

AST · строки 10901–10909

```
10903 Объявляет — UEdGraph* FocusedGraph = GetFocusedGraph();
10904 Если (FocusedGraph != nullptr)
10906   Возвращает IsEditable(FocusedGraph)
10908 Возвращает true
```

<a id="sym-1043297"></a>

## FBlueprintEditor::TryInvokingDetailsTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10911 · function

```
void FBlueprintEditor::TryInvokingDetailsTab(bool bFlash)
```

AST · строки 10911–10941

```
10913 Если ( TabManager->HasTabSpawner(FBlueprintEditorTabs::DetailsID) )
10915   Объявляет — TSharedPtr<SDockTab> BlueprintTab = FGlobalTabmanager::Get()->GetMajorTabForTabManager(TabManager.ToSharedRef());
10919   Если ( BlueprintTab.IsValid() && BlueprintTab->IsForeground() )
10921     Объявляет — TSharedPtr<SWindow> ParentWindow = BlueprintTab->GetParentWindow();
10922     Если ( ParentWindow.IsValid() && ParentWindow->HasFocusedDescendants() )
10924       Если ( !Inspector.IsValid() || !Inspector->GetOwnerTab().IsValid() || Inspector->GetOwnerTab()->GetDockArea().IsValid() )
10927         Вызывает TabManager->TryInvokeTab(FBlueprintEditorTabs::DetailsID)
10929         Если ( bFlash )
10931           Объявляет — TSharedPtr<SDockTab> OwnerTab = Inspector->GetOwnerTab();
10932           Если ( OwnerTab.IsValid() )
10934             Вызывает OwnerTab->FlashTab()
```

<a id="sym-1043298"></a>

## FBlueprintEditor::SelectGraphActionItemByName

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10943 · function

```
void FBlueprintEditor::SelectGraphActionItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo,int32 SectionId,bool bIsCategory)
```

AST · строки 10943–10960

```
10945 Если (MyBlueprintWidget.IsValid() && Inspector.IsValid())
10948   Вызывает MyBlueprintWidget->SelectItemByName(ItemName, SelectInfo, SectionId, bIsCategory)
10951   Если (FEdGraphSchemaAction_K2Var* SelectedVar = MyBlueprintWidget->SelectionAsVar())
10953     Если (FProperty* SelectedProperty = SelectedVar->GetProperty())
10956       Вызывает Inspector->ShowDetailsForSingleObject(SelectedProperty->GetUPropertyWrapper())
```

<a id="sym-1043299"></a>

## FBlueprintEditor::AddBookmark

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10962 · function

```
FBPEditorBookmarkNode * FBlueprintEditor::AddBookmark(const FText & DisplayName,const FEditedDocumentInfo & BookmarkInfo,bool bSharedBookmark)
```

AST · строки 10962–10994

```
10964 Объявляет — FBPEditorBookmarkNode* NewNode = nullptr;
10966 Если (bSharedBookmark)
10968   Если (UBlueprint* Blueprint = GetBlueprintObj())
10970     Записывает в NewNode значение new(Blueprint->BookmarkNodes) FBPEditorBookmarkNode
10971     Записывает в NewNode->NodeGuid значение FGuid::NewGuid()
10972     Записывает в NewNode->DisplayName значение DisplayName
10974     Вызывает Blueprint->Modify()
10975     Вызывает Blueprint->Bookmarks.Add(NewNode->NodeGuid, BookmarkInfo)
10978 Иначе
10978   Если (UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>())
10980     Записывает в NewNode значение new(LocalSettings->BookmarkNodes) FBPEditorBookmarkNode
10981     Записывает в NewNode->NodeGuid значение FGuid::NewGuid()
10982     Записывает в NewNode->DisplayName значение DisplayName
10984     Вызывает LocalSettings->Bookmarks.Add(NewNode->NodeGuid, BookmarkInfo)
10985     Вызывает LocalSettings->SaveConfig()
10988 Если (NewNode && BookmarksWidget.IsValid())
10990   Вызывает BookmarksWidget->RefreshBookmarksTree()
10993 Возвращает NewNode
```

<a id="sym-1043300"></a>

## FBlueprintEditor::RenameBookmark

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 10996 · function

```
void FBlueprintEditor::RenameBookmark(const FGuid & BookmarkNodeId,const FText & NewName)
```

AST · строки 10996–11033

```
10998 Объявляет — bool bFoundSharedBookmark = false;
10999 Если (UBlueprint* Blueprint = GetBlueprintObj())
11001   Перебор — for (FBPEditorBookmarkNode& BookmarkNode : Blueprint->BookmarkNodes)
11003     Если (BookmarkNode.NodeGuid == BookmarkNodeId)
11005       Вызывает Blueprint->Modify()
11006       Записывает в BookmarkNode.DisplayName значение NewName
11008       Записывает в bFoundSharedBookmark значение true
11009       Выходит из ближайшего цикла или switch — break;
11014 Если (!bFoundSharedBookmark)
11016   Объявляет — UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>();
11017   Перебор — for (FBPEditorBookmarkNode& BookmarkNode : LocalSettings->BookmarkNodes)
11019     Если (BookmarkNode.NodeGuid == BookmarkNodeId)
11021       Записывает в BookmarkNode.DisplayName значение NewName
11022       Вызывает LocalSettings->SaveConfig()
11024       Выходит из ближайшего цикла или switch — break;
11029 Если (BookmarksWidget.IsValid())
11031   Вызывает BookmarksWidget->RefreshBookmarksTree()
```

<a id="sym-1043301"></a>

## FBlueprintEditor::RemoveBookmark

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11035 · function

```
void FBlueprintEditor::RemoveBookmark(const FGuid & BookmarkNodeId,bool bRefreshUI)
```

AST · строки 11035–11090

```
11037 Объявляет — bool bFoundSharedBookmark = false;
11038 Если (UBlueprint* Blueprint = GetBlueprintObj())
11040   Цикл — for (int32 i = 0; i < Blueprint->BookmarkNodes.Num(); ++i)
11042     Объявляет — const FBPEditorBookmarkNode& BookmarkNode = Blueprint->BookmarkNodes[i];
11043     Если (BookmarkNode.NodeGuid == BookmarkNodeId)
11045       Вызывает Blueprint->Modify()
11046       Вызывает Blueprint->BookmarkNodes.RemoveAtSwap(i)
11047       Объявляет — FEditedDocumentInfo BookmarkInfo = Blueprint->Bookmarks.FindAndRemoveChecked(BookmarkNodeId);
11049       Объявляет — FGuid CurrentBookmarkId;
11050       Вызывает GetViewBookmark(CurrentBookmarkId)
11051       Если (CurrentBookmarkId == BookmarkNodeId)
11053         Вызывает SetViewLocation(BookmarkInfo.SavedViewOffset, BookmarkInfo.SavedZoomAmount)
11056       Записывает в bFoundSharedBookmark значение true
11057       Выходит из ближайшего цикла или switch — break;
11062 Если (!bFoundSharedBookmark)
11064   Объявляет — UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>();
11065   Цикл — for (int32 i = 0; i < LocalSettings->BookmarkNodes.Num(); ++i)
11067     Объявляет — const FBPEditorBookmarkNode& BookmarkNode = LocalSettings->BookmarkNodes[i];
11068     Если (BookmarkNode.NodeGuid == BookmarkNodeId)
11070       Вызывает LocalSettings->BookmarkNodes.RemoveAtSwap(i)
11071       Объявляет — FEditedDocumentInfo BookmarkInfo = LocalSettings->Bookmarks.FindAndRemoveChecked(BookmarkNodeId);
11072       Вызывает LocalSettings->SaveConfig()
11074       Объявляет — FGuid CurrentBookmarkId;
11075       Вызывает GetViewBookmark(CurrentBookmarkId)
11076       Если (CurrentBookmarkId == BookmarkNodeId)
11078         Вызывает SetViewLocation(BookmarkInfo.SavedViewOffset, BookmarkInfo.SavedZoomAmount)
11081       Выходит из ближайшего цикла или switch — break;
11086 Если (bRefreshUI && BookmarksWidget.IsValid())
11088   Вызывает BookmarksWidget->RefreshBookmarksTree()
```

<a id="sym-1043302"></a>

## FBlueprintEditor::SetGraphEditorQuickJump

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11092 · function

```
void FBlueprintEditor::SetGraphEditorQuickJump(int32 QuickJumpIndex)
```

AST · строки 11092–11110

```
11094 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
11095 Если (FocusedGraphEd.IsValid())
11097   Если (UEdGraph* GraphObject = FocusedGraphEd->GetCurrentGraph())
11099     Объявляет — UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>();
11100     Объявляет — FEditedDocumentInfo& QuickJumpInfo = LocalSettings->GraphEditorQuickJumps.FindOrAdd(QuickJumpIndex);
11102     Записывает в QuickJumpInfo.EditedObjectPath значение GraphObject
11103     Объявляет — FVector2f TempViewOffset = UE::Slate::CastToVector2f(QuickJumpInfo.SavedViewOffset);
11104     Вызывает FocusedGraphEd->GetViewLocation(TempViewOffset, QuickJumpInfo.SavedZoomAmount)
11105     Записывает в QuickJumpInfo.SavedViewOffset значение FDeprecateSlateVector2D(TempViewOffset)
11107     Вызывает LocalSettings->SaveConfig()
```

<a id="sym-1043303"></a>

## FBlueprintEditor::ClearGraphEditorQuickJump

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11112 · function

```
void FBlueprintEditor::ClearGraphEditorQuickJump(int32 QuickJumpIndex)
```

AST · строки 11112–11117

```
11114 Объявляет — UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>();
11115 Вызывает LocalSettings->GraphEditorQuickJumps.Remove(QuickJumpIndex)
11116 Вызывает LocalSettings->SaveConfig()
```

<a id="sym-1043304"></a>

## FBlueprintEditor::OnGraphEditorQuickJump

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11119 · function

```
void FBlueprintEditor::OnGraphEditorQuickJump(int32 QuickJumpIndex)
```

AST · строки 11119–11138

```
11121 Объявляет — const UBlueprintEditorSettings* LocalSettings = GetDefault<UBlueprintEditorSettings>();
11122 Если (const FEditedDocumentInfo* QuickJumpInfo = LocalSettings->GraphEditorQuickJumps.Find(QuickJumpIndex))
11124   Если (UObject* EditedObject = QuickJumpInfo->EditedObjectPath.TryLoad())
11126     Объявляет — TSharedPtr<IBlueprintEditor> IBlueprintEditorPtr = FKismetEditorUtilities::GetIBlueprintEditorForObject(EditedObject, true);
11127     Если (IBlueprintEditorPtr.IsValid())
11129       Вызывает IBlueprintEditorPtr->FocusWindow()
11130       Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = IBlueprintEditorPtr->OpenGraphAndBringToFront(Cast<UEdGraph>(EditedObject));
11131       Если (GraphEditorPtr.IsValid())
11133         Вызывает GraphEditorPtr->SetViewLocation(UE::Slate::CastToVector2f(QuickJumpInfo->SavedViewOffset), QuickJumpInfo->SavedZoomAmount)
```

<a id="sym-1043305"></a>

## FBlueprintEditor::ClearAllGraphEditorQuickJumps

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11140 · function

```
void FBlueprintEditor::ClearAllGraphEditorQuickJumps()
```

AST · строки 11140–11145

```
11142 Объявляет — UBlueprintEditorSettings* LocalSettings = GetMutableDefault<UBlueprintEditorSettings>();
11143 Вызывает LocalSettings->GraphEditorQuickJumps.Empty()
11144 Вызывает LocalSettings->SaveConfig()
```

<a id="sym-1043306"></a>

## FBlueprintEditor::IsNonImportedObject

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11147 · function

```
bool FBlueprintEditor::IsNonImportedObject(const UObject * InObject) const
```

AST · строки 11147–11155

```
11149 Если (ImportedNamespaceHelper.IsValid() && !ImportedNamespaceHelper->IsImportedObject(InObject))
11151   Возвращает true
11154 Возвращает false
```

<a id="sym-1043307"></a>

## FBlueprintEditor::IsNonImportedObject

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11157 · function

```
bool FBlueprintEditor::IsNonImportedObject(const FSoftObjectPath & InObject) const
```

AST · строки 11157–11165

```
11159 Если (ImportedNamespaceHelper.IsValid() && !ImportedNamespaceHelper->IsImportedObject(InObject))
11161   Возвращает true
11164 Возвращает false
```

<a id="sym-1043308"></a>

## FBlueprintEditor::OnBlueprintProjectSettingsChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11167 · function

```
void FBlueprintEditor::OnBlueprintProjectSettingsChanged(UObject *,struct FPropertyChangedEvent &)
```

Выполняет присваивание ModifyDuringPIEStatus из ESafeToModifyDuringPIEStatus::Unknown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11167–11170

```
11169 Записывает в ModifyDuringPIEStatus значение ESafeToModifyDuringPIEStatus::Unknown
```

<a id="sym-1043309"></a>

## FBlueprintEditor::OnBlueprintEditorPreferencesChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11172 · function

```
void FBlueprintEditor::OnBlueprintEditorPreferencesChanged(UObject *,struct FPropertyChangedEvent &)
```

Выполняет присваивание ModifyDuringPIEStatus из ESafeToModifyDuringPIEStatus::Unknown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11172–11175

```
11174 Записывает в ModifyDuringPIEStatus значение ESafeToModifyDuringPIEStatus::Unknown
```

<a id="sym-1043310"></a>

## FBlueprintEditor::AreEventGraphsAllowed

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11177 · function

```
bool FBlueprintEditor::AreEventGraphsAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11177–11180

```
11179 Возвращает true
```

<a id="sym-1043311"></a>

## FBlueprintEditor::AreMacrosAllowed

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11182 · function

```
bool FBlueprintEditor::AreMacrosAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11182–11185

```
11184 Возвращает true
```

<a id="sym-1043312"></a>

## FBlueprintEditor::AreDelegatesAllowed

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11187 · function

```
bool FBlueprintEditor::AreDelegatesAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11187–11190

```
11189 Возвращает true
```

<a id="sym-1043313"></a>

## FBlueprintEditor::GetViewportSelectabilityBridge

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11192 · function

```
FEditorViewportSelectabilityBridge * FBlueprintEditor::GetViewportSelectabilityBridge()
```

Возвращает результат ViewportSelectabilityBridge.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11192–11195

```
11194 Возвращает ViewportSelectabilityBridge.Get()
```

<a id="sym-1043314"></a>

## UBlueprintEditorToolMenuContext::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 11201 · function

```
UBlueprint * UBlueprintEditorToolMenuContext::GetBlueprintObj() const
```

AST · строки 11201–11204

```
11203 Возвращает BlueprintEditor.IsValid() ? BlueprintEditor.Pin()->GetBlueprintObj() : nullptr
```

<a id="sym-1043315"></a>

## FBlueprintEditorCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 51 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void FBlueprintEditorCommands::RegisterCommands()
```

AST · строки 51–106

```
54 Вызывает UI_COMMAND( FindInBlueprint, "Find", "Finds references to functions, events, variables, and pins in the current Blueprint (use Ctrl+Shift+F to search in all Blueprints)", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F) )
55 Вызывает UI_COMMAND( FindInBlueprints, "Find in Blueprints", "Find references to functions, events and variables in ALL Blueprints", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::F) )
56 Вызывает UI_COMMAND( ReparentBlueprint, "Reparent Blueprint", "Change the parent of this Blueprint", EUserInterfaceActionType::Button, FInputChord() )
58 Вызывает UI_COMMAND( CompileBlueprint, "Compile", "Compile the blueprint", EUserInterfaceActionType::Button, FInputChord(EKeys::F7) )
59 Вызывает UI_COMMAND( RefreshAllNodes, "Refresh All nodes", "Refreshes all nodes in the graph to account for external changes", EUserInterfaceActionType::Button, FInputChord() )
60 Вызывает UI_COMMAND( DeleteUnusedVariables, "Delete Unused Variables", "Deletes any variables that are never used", EUserInterfaceActionType::Button, FInputChord() )
62 Вызывает UI_COMMAND( FindReferencesFromClass, "List references (from class)", "Find all objects that the class references", EUserInterfaceActionType::Button, FInputChord() )
63 Вызывает UI_COMMAND( FindReferencesFromBlueprint, "List referenced (from blueprint)", "Find all objects that the blueprint references", EUserInterfaceActionType::Button, FInputChord() )
64 Вызывает UI_COMMAND( RepairCorruptedBlueprint, "Repair corrupted blueprint", "Attempts to repair a corrupted blueprint that cannot be saved", EUserInterfaceActionType::Button, FInputChord() )
67 Вызывает UI_COMMAND( ZoomToWindow, "Zoom to Graph Extents", "Fit the current view to the entire graph", EUserInterfaceActionType::Button, FInputChord() )
68 Вызывает UI_COMMAND( ZoomToSelection, "Zoom to Selection", "Fit the current view to the selection", EUserInterfaceActionType::Button, FInputChord(EKeys::Home) )
69 Вызывает UI_COMMAND( NavigateToParent, "Go to parent graph", "Open the parent graph", EUserInterfaceActionType::Button, FInputChord(EKeys::PageUp) )
70 Вызывает UI_COMMAND( NavigateToParentBackspace, "Go to parent graph", "Open the parent graph", EUserInterfaceActionType::Button, FInputChord(EKeys::BackSpace) )
71 Вызывает UI_COMMAND( NavigateToChild, "Go to child graph", "Open the child graph", EUserInterfaceActionType::Button, FInputChord(EKeys::PageDown) )
74 Вызывает UI_COMMAND( ResetCamera, "Reset Camera", "Resets the camera to focus on the mesh", EUserInterfaceActionType::Button, FInputChord() )
75 Вызывает UI_COMMAND( EnableSimulation, "Simulation", "Enables simulation of components in the viewport", EUserInterfaceActionType::ToggleButton, FInputChord() )
76 Вызывает UI_COMMAND( ShowFloor, "Show Floor", "Toggles a ground mesh for collision", EUserInterfaceActionType::ToggleButton, FInputChord() )
77 Вызывает UI_COMMAND( ShowGrid, "Show Grid", "Toggles viewport grid", EUserInterfaceActionType::ToggleButton, FInputChord() )
80 Вызывает UI_COMMAND( EnableAllBreakpoints,"Enable All Breakpoints", "Enable all breakpoints", EUserInterfaceActionType::Button, FInputChord() )
81 Вызывает UI_COMMAND( DisableAllBreakpoints, "Disable All Breakpoints", "Disable all breakpoints", EUserInterfaceActionType::Button, FInputChord() )
82 Вызывает UI_COMMAND( ClearAllBreakpoints, "Delete All Breakpoints", "Delete all breakpoints", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::F9) )
83 Вызывает UI_COMMAND( ClearAllWatches, "Delete All Watches", "Delete all watches", EUserInterfaceActionType::Button, FInputChord() )
84 Вызывает UI_COMMAND( OpenBlueprintDebugger, "Blueprint Debugger", "Open the Blueprint Debugger tab.", EUserInterfaceActionType::Button, FInputChord() )
87 Вызывает UI_COMMAND( AddNewVariable, "Variable", "Adds a new variable to this blueprint.", EUserInterfaceActionType::Button, FInputChord() )
88 Вызывает UI_COMMAND( AddNewLocalVariable, "Local Variable", "Adds a new local variable to this graph.", EUserInterfaceActionType::Button, FInputChord() )
89 Вызывает UI_COMMAND( AddNewFunction, "Function", "Add a new function graph", EUserInterfaceActionType::Button, FInputChord() )
90 Вызывает UI_COMMAND( AddNewMacroDeclaration, "Macro", "Add a new macro declaration graph", EUserInterfaceActionType::Button, FInputChord() )
91 Вызывает UI_COMMAND( AddNewAnimationLayer, "Animation Layer", "Add a new animation layer", EUserInterfaceActionType::Button, FInputChord() )
92 Вызывает UI_COMMAND( AddNewEventGraph, "Graph", "Add a new event graph", EUserInterfaceActionType::Button, FInputChord() )
93 Вызывает UI_COMMAND( AddNewDelegate, "Event Dispatcher", "Add a new event dispatcher", EUserInterfaceActionType::Button, FInputChord() )
96 Вызывает UI_COMMAND( SaveIntermediateBuildProducts, "Save Intermediate Build Products", "Should the compiler save intermediate build products for debugging.", EUserInterfaceActionType::ToggleButton, FInputChord() )
97 Вызывает UI_COMMAND(GenerateSearchIndex, "Generate Search Index", "Generate the search index for this blueprint.", EUserInterfaceActionType::Button, FInputChord())
98 Вызывает UI_COMMAND(DumpCachedIndexData, "Dump Cached Index Data", "Dump the cached index data for this blueprint.", EUserInterfaceActionType::Button, FInputChord())
99 Вызывает UI_COMMAND(ShowActionMenuItemSignatures, "Show Action Menu Item Signatures", "If enabled, tooltips on action menu items will show the associated action's signature id (can be used to setup custom favorites menus).", EUserInterfaceActionType::ToggleButton, FInputChord())
102 Вызывает UI_COMMAND( BeginBlueprintMerge, "Merge", "Shows the Blueprint merge panel and toolbar, allowing the user to resolve conflicted blueprints", EUserInterfaceActionType::Button, FInputChord() )
105 Вызывает UI_COMMAND( ToggleHideUnrelatedNodes, "Hide Unrelated", "Toggles automatically hiding nodes which are unrelated to the selected nodes.", EUserInterfaceActionType::ToggleButton, FInputChord() )
```

<a id="sym-1043316"></a>

## NodeSpawnInfoHelpers::IsFunctionAvailableAsEvent

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 120 · function

```
bool NodeSpawnInfoHelpers::IsFunctionAvailableAsEvent(const UBlueprint * InBlueprint,const UFunction * InFunction)
```

AST · строки 120–156

```
123 Объявляет — TArray<UClass*> InterfaceClasses;
124 Вызывает FBlueprintEditorUtils::FindImplementedInterfaces(InBlueprint, true, InterfaceClasses)
125 Вызывает InterfaceClasses.Add(InBlueprint->ParentClass)
128 Объявляет — const FString ExclusionListKeyName = TEXT("KismetHideOverrides");
129 Объявляет — TArray<FString> ExcludedEventNames;
130 Если ( InBlueprint->ParentClass->HasMetaData(*ExclusionListKeyName) )
132   Объявляет — const FString& ExcludedEventNameString = InBlueprint->ParentClass->GetMetaData(*ExclusionListKeyName);
133   Вызывает ExcludedEventNameString.ParseIntoArray(ExcludedEventNames, TEXT(","), true)
136 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
137 Если (K2Schema->FunctionCanBePlacedAsEvent(InFunction) && !ExcludedEventNames.Contains(InFunction->GetName()))
140   Цикл — for(auto It = InterfaceClasses.CreateConstIterator(); It; It++)
142     Объявляет — const UClass* Interface = (*It);
143     Цикл — for (TFieldIterator<UFunction> FunctionIt(Interface, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
145       Объявляет — UFunction* Function = *FunctionIt;
147       Если (Function->GetName() == InFunction->GetName())
149         Возвращает true
155 Возвращает false
```

<a id="sym-1043317"></a>

## NodeSpawnInfoHelpers::FindEventFunctionForClass

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 166 · function

```
UFunction * NodeSpawnInfoHelpers::FindEventFunctionForClass(const UBlueprint * InBlueprint,const UFunction * InFunction)
```

AST · строки 166–179

```
169 Цикл — for (TFieldIterator<UFunction> FunctionIt(InBlueprint->ParentClass, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
171   Объявляет — UFunction* Function = *FunctionIt;
172   Если (Function->GetName() == InFunction->GetName())
174     Возвращает Function
178 Возвращает NULL
```

<a id="sym-1043318"></a>

## FNodeSpawnInfo::~FNodeSpawnInfo

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 185 · function

```
FNodeSpawnInfo::~FNodeSpawnInfo()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1043319"></a>

## FNodeSpawnInfo::GetActions

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 199 · prototype

```
void FNodeSpawnInfo::GetActions(UEdGraph * InDestGraph,FVector2D & InOutDestPosition,TArray<UEdGraphNode * > & OutNodes)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1043320"></a>

## FEdGraphNodeSpawnInfo::FEdGraphNodeSpawnInfo

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 205 · function

```
FEdGraphNodeSpawnInfo::FEdGraphNodeSpawnInfo(UClass * InClass)
```

AST · строки 205–205

```
205 Инициализирует — : NodeClass(InClass)
205 Пустое тело функции.
```

<a id="sym-1043321"></a>

## FEdGraphNodeSpawnInfo::GetActions

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 208 · function

```
void FEdGraphNodeSpawnInfo::GetActions(UEdGraph * InDestGraph,FVector2D & InOutDestPosition,TArray<UEdGraphNode * > & OutNodes)
```

AST · строки 208–217

```
210 Объявляет — TSharedPtr<FEdGraphSchemaAction_NewNode> NewActionNode = TSharedPtr<FEdGraphSchemaAction_NewNode>(new FEdGraphSchemaAction_NewNode);
212 Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
213 Объявляет — UEdGraphNode* GraphNode = UBlueprintNodeSpawner::Create(NodeClass)->Invoke(InDestGraph, Bindings, InOutDestPosition);
215 Записывает в InOutDestPosition.Y значение FMath::Max(InOutDestPosition.Y, GraphNode->NodePosY + UEdGraphSchema_K2::EstimateNodeHeight(GraphNode))
216 Вызывает OutNodes.Add(GraphNode)
```

<a id="sym-1043322"></a>

## FFunctionNodeSpawnInfo::FFunctionNodeSpawnInfo

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 228 · function

```
FFunctionNodeSpawnInfo::FFunctionNodeSpawnInfo(UFunction * InFunctionPtr)
```

AST · строки 228–228

```
228 Инициализирует — : FunctionPtr(InFunctionPtr)
228 Пустое тело функции.
```

<a id="sym-1043323"></a>

## FFunctionNodeSpawnInfo::GetActions

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 231 · function

```
void FFunctionNodeSpawnInfo::GetActions(UEdGraph * InDestGraph,FVector2D & InOutDestPosition,TArray<UEdGraphNode * > & OutNodes)
```

AST · строки 231–267

```
233 Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(InDestGraph);
235 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
236 Если (NodeSpawnInfoHelpers::IsFunctionAvailableAsEvent(Blueprint, FunctionPtr))
238   Объявляет — UFunction* FunctionEvent = NodeSpawnInfoHelpers::FindEventFunctionForClass(Blueprint, FunctionPtr);
239   Если (FunctionEvent)
241     Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
242     Объявляет — UEdGraphNode* GraphNode = UBlueprintEventNodeSpawner::Create(FunctionEvent)->Invoke(InDestGraph, Bindings, InOutDestPosition);
244     Записывает в InOutDestPosition.Y значение FMath::Max(InOutDestPosition.Y, GraphNode->NodePosY + UEdGraphSchema_K2::EstimateNodeHeight(GraphNode))
245     Вызывает OutNodes.Add(GraphNode)
248 Иначе
250   Объявляет — const bool bAllowImpureFuncs = K2Schema->DoesGraphSupportImpureFunctions(InDestGraph);
252   Объявляет — uint32 FunctionTypes = UEdGraphSchema_K2::EFunctionType::FT_Pure | UEdGraphSchema_K2::EFunctionType::FT_Const | UEdGraphSchema_K2::EFunctionType::FT_Protected;
253   Если (bAllowImpureFuncs)
255     Обновляет FunctionTypes операцией |= с UEdGraphSchema_K2::EFunctionType::FT_Imperative
258   Если (K2Schema->CanFunctionBeUsedInGraph(Blueprint->GeneratedClass, FunctionPtr, InDestGraph, FunctionTypes, false))
260     Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
261     Объявляет — UEdGraphNode* GraphNode = UBlueprintFunctionNodeSpawner::Create(FunctionPtr)->Invoke(InDestGraph, Bindings, InOutDestPosition);
263     Записывает в InOutDestPosition.Y значение FMath::Max(InOutDestPosition.Y, GraphNode->NodePosY + UEdGraphSchema_K2::EstimateNodeHeight(GraphNode))
264     Вызывает OutNodes.Add(GraphNode)
```

<a id="sym-1043324"></a>

## FMacroNodeSpawnInfo::FMacroNodeSpawnInfo

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 278 · function

```
FMacroNodeSpawnInfo::FMacroNodeSpawnInfo(UEdGraph * InMacroGraph)
```

AST · строки 278–278

```
278 Инициализирует — : MacroGraph(InMacroGraph)
278 Пустое тело функции.
```

<a id="sym-1043325"></a>

## FMacroNodeSpawnInfo::GetActions

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 281 · function

```
void FMacroNodeSpawnInfo::GetActions(UEdGraph * InDestGraph,FVector2D & InOutDestPosition,TArray<UEdGraphNode * > & OutNodes)
```

AST · строки 281–288

```
283 Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
284 Объявляет — UK2Node_MacroInstance* MacroInstanceNode = Cast<UK2Node_MacroInstance>(UBlueprintNodeSpawner::Create(UK2Node_MacroInstance::StaticClass())->Invoke(InDestGraph, Bindings, InOutDestPosition));
285 Вызывает MacroInstanceNode->SetMacroGraph(MacroGraph)
286 Вызывает MacroInstanceNode->ReconstructNode()
287 Вызывает OutNodes.Add(MacroInstanceNode)
```

<a id="sym-1043326"></a>

## FActorRefSpawnInfo::GetActions

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 300 · function

```
void FActorRefSpawnInfo::GetActions(UEdGraph * InDestGraph,FVector2D & InOutDestPosition,TArray<UEdGraphNode * > & OutNodes)
```

AST · строки 300–316

```
302 Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(InDestGraph);
303 Объявляет — USelection* SelectedLvlActors = GEditor->GetSelectedActors();
305 Если ((Blueprint != nullptr) && Blueprint->ParentClass->IsChildOf<ALevelScriptActor>() && (SelectedLvlActors->Num() > 0))
307   Цикл — for (FSelectionIterator LvlActorIt(*SelectedLvlActors); LvlActorIt; ++LvlActorIt)
309     Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
310     Объявляет — UK2Node_Literal* TemplateRefNode = Cast<UK2Node_Literal>(UBlueprintNodeSpawner::Create(UK2Node_Literal::StaticClass())->Invoke(InDestGraph, Bindings, InOutDestPosition));
311     Вызывает TemplateRefNode->SetObjectRef(*LvlActorIt)
313     Вызывает OutNodes.Add(TemplateRefNode)
```

<a id="sym-1043327"></a>

## FBlueprintSpawnNodeCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 323 · function

```
void FBlueprintSpawnNodeCommands::RegisterCommands()
```

AST · строки 323–422

```
325 Объявляет — const FString ConfigSection = TEXT("BlueprintSpawnNodes");
326 Объявляет — const FString SettingName = TEXT("Node");
327 Объявляет — TArray< FString > NodeSpawns;
328 Вызывает GConfig->GetArray(*ConfigSection, *SettingName, NodeSpawns, GEditorPerProjectIni)
330 Цикл — for(int32 x = 0; x < NodeSpawns.Num(); ++x)
332   Объявляет — FString ClassName;
333   Если (!FParse::Value(*NodeSpawns[x], TEXT("Class="), ClassName))
336     Переходит к следующей итерации — continue;
339   Вызывает UE_CLOGF(FPackageName::IsShortPackageName(ClassName), LogClass, Warning, "Short class name found when parsing ini: [%ls] %ls", *ConfigSection, *SettingName)
341   Объявляет — FString CommandLabel;
342   Объявляет — UClass* FoundClass = FindFirstObject<UClass>(*ClassName, EFindFirstObjectOptions::ExactClass, ELogVerbosity::Warning, TEXT("looking for SpawnNodes"));
343   Объявляет — TSharedPtr< FNodeSpawnInfo > InfoPtr;
345   Если (FoundClass && FoundClass->IsChildOf(UEdGraphNode::StaticClass()))
348     Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(FoundClass->GetDefaultObject());
350     Записывает в CommandLabel значение GraphNode->GetNodeTitle(ENodeTitleType::ListView).ToString()
352     Если (CommandLabel.Len() == 0)
354       Записывает в CommandLabel значение FoundClass->GetName()
357     Записывает в InfoPtr значение MakeShareable( new FEdGraphNodeSpawnInfo( FoundClass ) )
359   Иначе
359     Если (UFunction* FoundFunction = FindFirstObject<UFunction>(*ClassName, EFindFirstObjectOptions::ExactClass, ELogVerbosity::Warning, TEXT("looking for SpawnNodes (function)")))
362       Записывает в InfoPtr значение MakeShareable( new FFunctionNodeSpawnInfo((UFunction*)FoundFunction))
364       Записывает в CommandLabel значение FoundFunction->GetName()
366     Иначе
366       Если (UEdGraph* FoundGraph = FindFirstObject<UEdGraph>(*ClassName, EFindFirstObjectOptions::ExactClass, ELogVerbosity::Warning, TEXT("looking for SpawnNodes (macro)")))
369         Если (const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(FoundGraph))
371           Если (Blueprint->BlueprintType == BPTYPE_MacroLibrary)
373             Записывает в CommandLabel значение FoundGraph->GetName()
375             Записывает в InfoPtr значение MakeShareable(new FMacroNodeSpawnInfo(FoundGraph))
381   Если (InfoPtr.IsValid())
383     Объявляет — TSharedPtr< FUICommandInfo > CommandInfo;
385     Объявляет — FKey Key;
386     Объявляет — bool bShift = false;
387     Объявляет — bool bCtrl = false;
388     Объявляет — bool bAlt = false;
389     Объявляет — bool bCmd = false;
392     Объявляет — FString KeyString;
393     Если ( FParse::Value(*NodeSpawns[x], TEXT("Key="), KeyString) )
395       Записывает в Key значение *KeyString
398     Если ( Key.IsValid() )
400       Вызывает FParse::Bool(*NodeSpawns[x], TEXT("Shift="), bShift)
401       Вызывает FParse::Bool(*NodeSpawns[x], TEXT("Alt="), bAlt)
402       Вызывает FParse::Bool(*NodeSpawns[x], TEXT("Ctrl="), bCtrl)
403       Вызывает FParse::Bool(*NodeSpawns[x], TEXT("Cmd="), bCmd)
406     Объявляет — FInputChord Chord(Key, EModifierKey::FromBools(bCtrl, bAlt, bShift, bCmd));
408     Объявляет — FText CommandLabelText = FText::FromString( CommandLabel );
409     Объявляет — FText Description = FText::Format( NSLOCTEXT("BlueprintEditor", "NodeSpawnDescription", "Hold down the bound keys and left click in the graph panel to spawn a {0} node."), CommandLabelText );
411     Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), CommandInfo, FName(*NodeSpawns[x]), CommandLabelText, Description, FSlateIcon(FAppStyle::GetAppStyleSetName(), *FString::Printf(TEXT("%s.%s"), *this->GetContextName().ToString(), *NodeSpawns[x])), EUserInterfaceActionType::Button, Chord )
413     Записывает в InfoPtr->CommandInfo значение CommandInfo
415     Вызывает NodeCommands.Add(InfoPtr)
419 Объявляет — TSharedPtr<FNodeSpawnInfo> AddActorRefAction = MakeShareable(new FActorRefSpawnInfo);
420 Вызывает UI_COMMAND(AddActorRefAction->CommandInfo, "Add Selected Actor Reference(s)", "Spawns node(s) which reference the currently selected actor(s) in the level.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::R))
421 Вызывает NodeCommands.Add(AddActorRefAction)
```

<a id="sym-1043328"></a>

## FBlueprintSpawnNodeCommands::GetGraphActionByChord

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 425 · function

```
void FBlueprintSpawnNodeCommands::GetGraphActionByChord(FInputChord & InChord,UEdGraph * InDestGraph,FVector2D & InOutDestPosition,TArray<UEdGraphNode * > & OutNodes) const
```

AST · строки 425–437

```
427 Если (InChord.IsValidChord())
429   Цикл — for(int32 x = 0; x < NodeCommands.Num(); ++x)
431     Если (NodeCommands[x]->CommandInfo->HasActiveChord(InChord))
433       Вызывает NodeCommands[x]->GetActions(InDestGraph, InOutDestPosition, OutNodes)
```

<a id="sym-1043329"></a>

## FSCSEditorViewportCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.cpp, строка 442 · function

```
void FSCSEditorViewportCommands::RegisterCommands()
```

AST · строки 442–445

```
444 Вызывает UI_COMMAND(DeleteComponent, "Delete", "Delete current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
```

<a id="sym-1043330"></a>

## FBlueprintEditorCommands::FBlueprintEditorCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.h, строка 28 · function

```
FBlueprintEditorCommands::FBlueprintEditorCommands()
```

AST · строки 28–31

```
29 Инициализирует — : TCommands<FBlueprintEditorCommands>( TEXT("BlueprintEditor"), NSLOCTEXT("Contexts", "BlueprintEditor", "Blueprint Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
30 Пустое тело функции.
```

<a id="sym-1043331"></a>

## FBlueprintEditorCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.h, строка 33 · prototype

```
void FBlueprintEditorCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1043332"></a>

## FBlueprintSpawnNodeCommands::FBlueprintSpawnNodeCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.h, строка 100 · function

```
FBlueprintSpawnNodeCommands::FBlueprintSpawnNodeCommands()
```

AST · строки 100–103

```
101 Инициализирует — : TCommands<FBlueprintSpawnNodeCommands>(TEXT("BlueprintEditorSpawnNodes"), NSLOCTEXT("Contexts", "BlueprintEditor_SpawnNodes", "Blueprint Editor - Spawn Nodes by chord"), NAME_None, FAppStyle::GetAppStyleSetName())
102 Пустое тело функции.
```

<a id="sym-1043333"></a>

## FBlueprintSpawnNodeCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.h, строка 105 · prototype

```
void FBlueprintSpawnNodeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043327)

<a id="sym-1043334"></a>

## FBlueprintSpawnNodeCommands::GetGraphActionByChord

Source/Editor/Kismet/Private/BlueprintEditorCommands.h, строка 115 · prototype

```
void FBlueprintSpawnNodeCommands::GetGraphActionByChord(FInputChord & InChord,UEdGraph * InDestGraph,FVector2D & InOutDestPosition,TArray<UEdGraphNode * > & OutNodes) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043328)

Комментарий исходника

```
Returns a graph action assigned to the passed in chord

@param InChord					The chord to use for lookup
@param InDestGraph				The graph to create the graph action for, used for validation purposes and to link any important node data to the graph
@param InOutDestPosition			Position to start placing nodes, will be updated to be at the next safe position for node placement
@param OutNodes					All nodes spawned by this operation
```

<a id="sym-1043335"></a>

## FSCSEditorViewportCommands::FSCSEditorViewportCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.h, строка 129 · function

```
FSCSEditorViewportCommands::FSCSEditorViewportCommands()
```

AST · строки 129–131

```
130 Инициализирует — : TCommands<FSCSEditorViewportCommands>(TEXT("SCSEditorViewport"), NSLOCTEXT("Contexts", "SCSEditorViewport", "SCS Editor Viewport"), NAME_None, FAppStyle::GetAppStyleSetName())
131 Пустое тело функции.
```

<a id="sym-1043336"></a>

## FSCSEditorViewportCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintEditorCommands.h, строка 133 · prototype

```
void FSCSEditorViewportCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043329)

<a id="sym-1043337"></a>

## UBlueprintEditorEdMode::UBlueprintEditorEdMode

Source/Editor/Kismet/Private/BlueprintEditorEdMode.cpp, строка 9 · function

```
UBlueprintEditorEdMode::UBlueprintEditorEdMode()
```

AST · строки 9–18

```
11 Записывает в Info значение FEditorModeInfo( Id, NSLOCTEXT("BlueprintEditorEdMode", "DisplayName", "AssetSelection"), FSlateIcon("EditorStyle", "LevelEditor.SelectMode", "LevelEditor.SelectMode.Small"), false, // Visibility 0 // Priority )
```

<a id="sym-1043338"></a>

## UBlueprintEditorEdMode::ShouldDrawWidget

Source/Editor/Kismet/Private/BlueprintEditorEdMode.cpp, строка 20 · function

```
bool UBlueprintEditorEdMode::ShouldDrawWidget() const
```

AST · строки 20–33

```
22 Если (Super::ShouldDrawWidget())
24   Возвращает true
27 Если (GUnrealEd && GUnrealEd->ComponentVisManager.IsActive() && GUnrealEd->ComponentVisManager.IsVisualizingArchetype())
29   Возвращает true
32 Возвращает false
```

<a id="sym-1043339"></a>

## UBlueprintEditorEdMode::GetActionDragDuplicate

Source/Editor/Kismet/Private/BlueprintEditorEdMode.cpp, строка 35 · function

```
EEditAction::Type UBlueprintEditorEdMode::GetActionDragDuplicate()
```

AST · строки 35–46

```
37 Объявляет — const EEditAction::Type BaseAction = Super::GetActionDragDuplicate();
39 Если (BaseAction == EEditAction::Skip && GUnrealEd && GUnrealEd->ComponentVisManager.IsActive() && GUnrealEd->ComponentVisManager.IsVisualizingArchetype())
42   Возвращает EEditAction::Process
45 Возвращает BaseAction
```

<a id="sym-1043340"></a>

## UBlueprintEditorEdMode::UBlueprintEditorEdMode

Source/Editor/Kismet/Private/BlueprintEditorEdMode.h, строка 17 · prototype

```
UBlueprintEditorEdMode::UBlueprintEditorEdMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043337)

<a id="sym-1043341"></a>

## UBlueprintEditorEdMode::ShouldDrawWidget

Source/Editor/Kismet/Private/BlueprintEditorEdMode.h, строка 19 · prototype

```
bool UBlueprintEditorEdMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043338)

<a id="sym-1043342"></a>

## UBlueprintEditorEdMode::GetActionDragDuplicate

Source/Editor/Kismet/Private/BlueprintEditorEdMode.h, строка 20 · prototype

```
EEditAction::Type UBlueprintEditorEdMode::GetActionDragDuplicate()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043339)

<a id="sym-1043343"></a>

## GetDefaltEditorLayout

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 41 · function

```
TSharedPtr<FTabManager::FLayout> GetDefaltEditorLayout(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

AST · строки 41–88

```
43 Возвращает FTabManager::NewLayout( "Standalone_BlueprintEditor_Layout_v7" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.70f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.80f ) ->AddTab( "Document", ETabState::ClosedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.20f ) ->AddTab( FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::BookmarksID, ETabState::ClosedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab ) ->AddTab( FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::DefaultEditorID, ETabState::ClosedTab ) ) ) ) )
```

<a id="sym-1043344"></a>

## FBlueprintEditorApplicationMode::FBlueprintEditorApplicationMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 90 · function

```
FBlueprintEditorApplicationMode::FBlueprintEditorApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FName InModeName,FText (* GetLocalizedMode)(const FName),const bool bRegisterViewport,const bool bRegisterDefaultsTab)
```

AST · строки 90–120

```
91 Инициализирует — : FApplicationMode(InModeName, GetLocalizedMode)
93 Записывает в MyBlueprintEditor значение InBlueprintEditor
96 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FPaletteSummoner(InBlueprintEditor)))
97 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FMyBlueprintSummoner(InBlueprintEditor)))
98 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FReplaceNodeReferencesSummoner(InBlueprintEditor)))
99 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FCompilerResultsSummoner(InBlueprintEditor)))
100 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FFindResultsSummoner(InBlueprintEditor)))
101 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FBookmarksSummoner(InBlueprintEditor)))
103 Если ( bRegisterViewport )
105   Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FSCSViewportSummoner(InBlueprintEditor)))
107 Если ( bRegisterDefaultsTab )
109   Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FDefaultsEditorSummoner(InBlueprintEditor)))
111 Вызывает CoreTabFactories.RegisterFactory(MakeShareable(new FSelectionDetailsSummoner(InBlueprintEditor)))
113 Записывает в TabLayout значение GetDefaltEditorLayout(InBlueprintEditor)
115 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
116 Вызывает BlueprintEditorModule.OnRegisterTabsForEditor().Broadcast(BlueprintEditorTabFactories, InModeName, InBlueprintEditor)
118 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
119 Вызывает BlueprintEditorModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
```

<a id="sym-1043345"></a>

## FBlueprintEditorApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 122 · function

```
void FBlueprintEditorApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 122–132

```
124 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
126 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
129 Вызывает BP->PushTabFactories(CoreTabFactories)
130 Вызывает BP->PushTabFactories(BlueprintEditorOnlyTabFactories)
131 Вызывает BP->PushTabFactories(BlueprintEditorTabFactories)
```

<a id="sym-1043346"></a>

## FBlueprintEditorApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 134 · function

```
void FBlueprintEditorApplicationMode::PreDeactivateMode()
```

AST · строки 134–142

```
136 Вызывает FApplicationMode::PreDeactivateMode()
138 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
140 Вызывает BP->SaveEditedObjectState()
141 Вызывает BP->GetMyBlueprintWidget()->ClearGraphActionMenuSelection()
```

<a id="sym-1043347"></a>

## FBlueprintEditorApplicationMode::PostActivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 144 · function

```
void FBlueprintEditorApplicationMode::PostActivateMode()
```

AST · строки 144–152

```
147 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
148 Вызывает BP->RestoreEditedObjectState()
149 Вызывает BP->SetupViewForBlueprintEditingMode()
151 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1043348"></a>

## FBlueprintDefaultsApplicationMode::FBlueprintDefaultsApplicationMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 155 · function

```
FBlueprintDefaultsApplicationMode::FBlueprintDefaultsApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

AST · строки 155–184

```
156 Инициализирует — : FApplicationMode(FBlueprintEditorApplicationModes::BlueprintDefaultsMode, FBlueprintEditorApplicationModes::GetLocalizedMode)
158 Записывает в MyBlueprintEditor значение InBlueprintEditor
160 Вызывает BlueprintDefaultsTabFactories.RegisterFactory(MakeShareable(new FDefaultsEditorSummoner(InBlueprintEditor)))
161 Вызывает BlueprintDefaultsTabFactories.RegisterFactory(MakeShareable(new FFindResultsSummoner(InBlueprintEditor)))
162 Вызывает BlueprintDefaultsTabFactories.RegisterFactory(MakeShareable(new FMyBlueprintSummoner(InBlueprintEditor)))
164 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_BlueprintDefaults_Layout_v7" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab( FBlueprintEditorTabs::DefaultEditorID, ETabState::OpenedTab ) ->SetHideTabWell(true) ) )
179 Если (UToolMenu* Toolbar = InBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
181   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
182   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
```

<a id="sym-1043349"></a>

## FBlueprintDefaultsApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 186 · function

```
void FBlueprintDefaultsApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 186–194

```
188 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
190 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
193 Вызывает BP->PushTabFactories(BlueprintDefaultsTabFactories)
```

<a id="sym-1043350"></a>

## FBlueprintDefaultsApplicationMode::PostActivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 196 · function

```
void FBlueprintDefaultsApplicationMode::PostActivateMode()
```

AST · строки 196–203

```
199 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
200 Вызывает BP->StartEditingDefaults()
202 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1043351"></a>

## FBlueprintComponentsApplicationMode::FBlueprintComponentsApplicationMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 206 · function

```
FBlueprintComponentsApplicationMode::FBlueprintComponentsApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

AST · строки 206–260

```
207 Инициализирует — : FApplicationMode(FBlueprintEditorApplicationModes::BlueprintComponentsMode, FBlueprintEditorApplicationModes::GetLocalizedMode)
209 Записывает в MyBlueprintEditor значение InBlueprintEditor
211 Вызывает BlueprintComponentsTabFactories.RegisterFactory(MakeShareable(new FConstructionScriptEditorSummoner(InBlueprintEditor)))
212 Вызывает BlueprintComponentsTabFactories.RegisterFactory(MakeShareable(new FSCSViewportSummoner(InBlueprintEditor)))
213 Вызывает BlueprintComponentsTabFactories.RegisterFactory(MakeShareable(new FSelectionDetailsSummoner(InBlueprintEditor)))
214 Вызывает BlueprintComponentsTabFactories.RegisterFactory(MakeShareable(new FDefaultsEditorSummoner(InBlueprintEditor)))
215 Вызывает BlueprintComponentsTabFactories.RegisterFactory(MakeShareable(new FFindResultsSummoner(InBlueprintEditor)))
217 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_BlueprintComponents_Layout_v6" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient( 0.15f ) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.35f ) ->AddTab( FBlueprintEditorTabs::ConstructionScriptEditorID, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.65f ) ->AddTab( FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab ) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.85f ) ->SetHideTabWell(true) ->AddTab( FBlueprintEditorTabs::SCSViewportID, ETabState::OpenedTab ) ) ) )
255 Если (UToolMenu* Toolbar = InBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
257   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
258   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar, false)
```

<a id="sym-1043352"></a>

## FBlueprintComponentsApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 262 · function

```
void FBlueprintComponentsApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 262–270

```
264 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
266 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
269 Вызывает BP->PushTabFactories(BlueprintComponentsTabFactories)
```

<a id="sym-1043353"></a>

## FBlueprintComponentsApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 272 · function

```
void FBlueprintComponentsApplicationMode::PreDeactivateMode()
```

AST · строки 272–290

```
274 Вызывает FApplicationMode::PreDeactivateMode()
276 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
277 Вызывает BP->GetSubobjectEditor()->SetEnabled(true)
278 Вызывает BP->GetSubobjectEditor()->UpdateTree()
279 Вызывает BP->GetInspector()->SetEnabled(true)
280 Вызывает BP->GetInspector()->EnableComponentDetailsCustomization(false)
281 Вызывает BP->EnableSubobjectPreview(false)
284 Перебор — for(FSubobjectEditorTreeNodePtrType& Node : BP->GetSubobjectEditor()->GetSelectedNodes())
286   Вызывает CachedComponentSelection.AddUnique(Node->GetComponentTemplate())
289 Вызывает BP->GetSubobjectEditor()->ClearSelection()
```

<a id="sym-1043354"></a>

## FBlueprintComponentsApplicationMode::PostActivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 292 · function

```
void FBlueprintComponentsApplicationMode::PostActivateMode()
```

AST · строки 292–321

```
294 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
295 Если (BP.IsValid())
297   Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = BP->GetSubobjectEditor();
298   Вызывает SubobjectEditor->UpdateTree()
299   Вызывает BP->EnableSubobjectPreview(true)
300   Вызывает BP->UpdateSubobjectPreview()
301   Вызывает BP->GetInspector()->EnableComponentDetailsCustomization(true)
304   Объявляет — TArray<TSharedPtr<FSCSEditorTreeNode>> Selection;
305   Перебор — for (TWeakObjectPtr<const UActorComponent>& Component : CachedComponentSelection)
307     Если (Component.IsValid())
309       Вызывает SubobjectEditor->GetDragDropTree()->SetItemSelection(SubobjectEditor->FindSlateNodeForObject(Component.Get()), true)
313   Если (BP->GetSubobjectViewport()->GetIsSimulateEnabled())
315     Вызывает SubobjectEditor->SetEnabled(false)
316     Вызывает BP->GetInspector()->SetEnabled(false)
320 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1043355"></a>

## FBlueprintInterfaceApplicationMode::FBlueprintInterfaceApplicationMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 325 · function

```
FBlueprintInterfaceApplicationMode::FBlueprintInterfaceApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FName InModeName,FText (* GetLocalizedMode)(const FName))
```

AST · строки 325–389

```
326 Инициализирует — : FApplicationMode(InModeName, GetLocalizedMode)
328 Записывает в MyBlueprintEditor значение InBlueprintEditor
331 Вызывает BlueprintInterfaceTabFactories.RegisterFactory(MakeShareable(new FMyBlueprintSummoner(InBlueprintEditor)))
332 Вызывает BlueprintInterfaceTabFactories.RegisterFactory(MakeShareable(new FReplaceNodeReferencesSummoner(InBlueprintEditor)))
333 Вызывает BlueprintInterfaceTabFactories.RegisterFactory(MakeShareable(new FCompilerResultsSummoner(InBlueprintEditor)))
334 Вызывает BlueprintInterfaceTabFactories.RegisterFactory(MakeShareable(new FBookmarksSummoner(InBlueprintEditor)))
335 Вызывает BlueprintInterfaceTabFactories.RegisterFactory(MakeShareable(new FFindResultsSummoner(InBlueprintEditor)))
336 Вызывает BlueprintInterfaceTabFactories.RegisterFactory(MakeShareable(new FSelectionDetailsSummoner(InBlueprintEditor)))
338 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_BlueprintInterface_Layout_v4" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.70f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.80f ) ->AddTab( "Document", ETabState::ClosedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.20f ) ->AddTab( FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::BookmarksID, ETabState::ClosedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab ) ->AddTab( FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab ) ) ) ) )
384 Если (UToolMenu* Toolbar = InBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
386   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
387   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
```

<a id="sym-1043356"></a>

## FBlueprintInterfaceApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 391 · function

```
void FBlueprintInterfaceApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 391–399

```
393 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
395 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
398 Вызывает BP->PushTabFactories(BlueprintInterfaceTabFactories)
```

<a id="sym-1043357"></a>

## FBlueprintInterfaceApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 401 · function

```
void FBlueprintInterfaceApplicationMode::PreDeactivateMode()
```

AST · строки 401–408

```
403 Вызывает FApplicationMode::PreDeactivateMode()
405 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
407 Вызывает BP->SaveEditedObjectState()
```

<a id="sym-1043358"></a>

## FBlueprintInterfaceApplicationMode::PostActivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 410 · function

```
void FBlueprintInterfaceApplicationMode::PostActivateMode()
```

AST · строки 410–417

```
413 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
414 Вызывает BP->RestoreEditedObjectState()
416 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1043359"></a>

## FBlueprintMacroApplicationMode::FBlueprintMacroApplicationMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 421 · function

```
FBlueprintMacroApplicationMode::FBlueprintMacroApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

AST · строки 421–485

```
422 Инициализирует — : FApplicationMode(FBlueprintEditorApplicationModes::BlueprintMacroMode, FBlueprintEditorApplicationModes::GetLocalizedMode)
424 Записывает в MyBlueprintEditor значение InBlueprintEditor
427 Вызывает BlueprintMacroTabFactories.RegisterFactory(MakeShareable(new FMyBlueprintSummoner(InBlueprintEditor)))
428 Вызывает BlueprintMacroTabFactories.RegisterFactory(MakeShareable(new FReplaceNodeReferencesSummoner(InBlueprintEditor)))
429 Вызывает BlueprintMacroTabFactories.RegisterFactory(MakeShareable(new FPaletteSummoner(InBlueprintEditor)))
430 Вызывает BlueprintMacroTabFactories.RegisterFactory(MakeShareable(new FBookmarksSummoner(InBlueprintEditor)))
431 Вызывает BlueprintMacroTabFactories.RegisterFactory(MakeShareable(new FFindResultsSummoner(InBlueprintEditor)))
432 Вызывает BlueprintMacroTabFactories.RegisterFactory(MakeShareable(new FSelectionDetailsSummoner(InBlueprintEditor)))
434 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_BlueprintMacro_Layout_v4" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation( Orient_Vertical ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.80f ) ->AddTab( "Document", ETabState::ClosedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.20f ) ->AddTab( FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::BookmarksID, ETabState::ClosedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab ) ->AddTab( FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab ) ) ) ) )
478 Если (UToolMenu* Toolbar = InBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
480   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
481   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddScriptingToolbar(Toolbar)
482   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
483   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddDebuggingToolbar(Toolbar)
```

<a id="sym-1043360"></a>

## FBlueprintMacroApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 486 · function

```
void FBlueprintMacroApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 486–494

```
488 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
490 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
493 Вызывает BP->PushTabFactories(BlueprintMacroTabFactories)
```

<a id="sym-1043361"></a>

## FBlueprintMacroApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 496 · function

```
void FBlueprintMacroApplicationMode::PreDeactivateMode()
```

AST · строки 496–503

```
498 Вызывает FApplicationMode::PreDeactivateMode()
500 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
502 Вызывает BP->SaveEditedObjectState()
```

<a id="sym-1043362"></a>

## FBlueprintMacroApplicationMode::PostActivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 505 · function

```
void FBlueprintMacroApplicationMode::PostActivateMode()
```

AST · строки 505–512

```
508 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
509 Вызывает BP->RestoreEditedObjectState()
511 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1043363"></a>

## FBlueprintEditorUnifiedMode::FBlueprintEditorUnifiedMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 516 · function

```
FBlueprintEditorUnifiedMode::FBlueprintEditorUnifiedMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FName InModeName,FText (* GetLocalizedMode)(const FName),const bool bRegisterViewport)
```

AST · строки 516–668

```
517 Инициализирует — : FApplicationMode(InModeName, GetLocalizedMode)
519 Записывает в MyBlueprintEditor значение InBlueprintEditor
522 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FPaletteSummoner(InBlueprintEditor)))
523 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FMyBlueprintSummoner(InBlueprintEditor)))
524 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FReplaceNodeReferencesSummoner(InBlueprintEditor)))
525 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FCompilerResultsSummoner(InBlueprintEditor)))
526 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FFindResultsSummoner(InBlueprintEditor)))
527 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FBookmarksSummoner(InBlueprintEditor)))
529 Если ( bRegisterViewport )
531   Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FConstructionScriptEditorSummoner(InBlueprintEditor)))
532   Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShareable(new FSCSViewportSummoner(InBlueprintEditor)))
535 Вызывает CoreTabFactories.RegisterFactory(MakeShareable(new FSelectionDetailsSummoner(InBlueprintEditor)))
537 Если ( bRegisterViewport )
539   Записывает в TabLayout значение FTabManager::NewLayout( "Blueprints_Unified_Components_v7" ) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.30f) ->AddTab( FBlueprintEditorTabs::ConstructionScriptEditorID, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.70f) ->AddTab( FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab ) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.60f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.80f ) ->AddTab(FBlueprintEditorTabs::SCSViewportID, ETabState::OpenedTab) ->AddTab( "Document", ETabState::ClosedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.20f ) ->AddTab( FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::BookmarksID, ETabState::ClosedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.50f) ->AddTab( FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab ) ->AddTab( FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab ) ) ) ) )
598 Иначе
600   Записывает в TabLayout значение FTabManager::NewLayout( "Blueprints_Unified_v5" ) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.50f) ->AddTab( FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab ) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.60f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.80f ) ->AddTab( "Document", ETabState::ClosedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.20f ) ->AddTab( FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::BookmarksID, ETabState::ClosedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.60f) ->AddTab( FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab ) ->AddTab( FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab ) ) ) ) )
655 Если (UToolMenu* Toolbar = InBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
657   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
658   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddScriptingToolbar(Toolbar)
659   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar, bRegisterViewport)
660   Вызывает InBlueprintEditor->GetToolbarBuilder()->AddDebuggingToolbar(Toolbar)
663 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
664 Вызывает BlueprintEditorModule.OnRegisterTabsForEditor().Broadcast(BlueprintEditorTabFactories, InModeName, InBlueprintEditor)
666 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
667 Вызывает BlueprintEditorModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
```

<a id="sym-1043364"></a>

## FBlueprintEditorUnifiedMode::RegisterTabFactories

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 670 · function

```
void FBlueprintEditorUnifiedMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 670–680

```
672 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
674 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
677 Вызывает BP->PushTabFactories(CoreTabFactories)
678 Вызывает BP->PushTabFactories(BlueprintEditorOnlyTabFactories)
679 Вызывает BP->PushTabFactories(BlueprintEditorTabFactories)
```

<a id="sym-1043365"></a>

## FBlueprintEditorUnifiedMode::PreDeactivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 682 · function

```
void FBlueprintEditorUnifiedMode::PreDeactivateMode()
```

AST · строки 682–690

```
684 Вызывает FApplicationMode::PreDeactivateMode()
686 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
688 Вызывает BP->SaveEditedObjectState()
689 Вызывает BP->GetMyBlueprintWidget()->ClearGraphActionMenuSelection()
```

<a id="sym-1043366"></a>

## FBlueprintEditorUnifiedMode::PostActivateMode

Source/Editor/Kismet/Private/BlueprintEditorModes.cpp, строка 692 · function

```
void FBlueprintEditorUnifiedMode::PostActivateMode()
```

AST · строки 692–700

```
695 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
696 Вызывает BP->RestoreEditedObjectState()
697 Вызывает BP->SetupViewForBlueprintEditingMode()
699 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1043367"></a>

## IMPLEMENT_MODULE

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 65 · prototype

```
IMPLEMENT_MODULE(FBlueprintEditorModule,Kismet)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1043368"></a>

## ExtendLevelViewportContextMenuForBlueprints

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 70 · prototype

```
TSharedRef<FExtender> ExtendLevelViewportContextMenuForBlueprints(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1043369"></a>

## FocusBlueprintEditorOnObject

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 74 · function

```
void FocusBlueprintEditorOnObject(const TSharedRef<IMessageToken> & Token)
```

AST · строки 74–84

```
76 Если ( Token->GetType() == EMessageToken::Object )
78   Объявляет — const TSharedRef<FUObjectToken> UObjectToken = StaticCastSharedRef<FUObjectToken>(Token);
79   Если (UObjectToken->GetObject().IsValid())
81     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(UObjectToken->GetObject().Get())
```

<a id="sym-1043370"></a>

## FBlueprintUndoRedoHandler::PostUndo

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 88 · prototype

```
void FBlueprintUndoRedoHandler::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043374)

<a id="sym-1043371"></a>

## FBlueprintUndoRedoHandler::PostRedo

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 89 · prototype

```
void FBlueprintUndoRedoHandler::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043375)

<a id="sym-1043372"></a>

## FixSubObjectReferencesPostUndoRedo

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 93 · function

```
void FixSubObjectReferencesPostUndoRedo(UObject * InObject)
```

AST · строки 93–151

```
96 Объявляет — TArray<UObject*> SubObjects;
97 Вызывает GetObjectsWithOuter(InObject, SubObjects, EGetObjectsFlags::None)
101 Объявляет — TMap<UObject*, UObject*> OldToNewInstanceMap;
102 Цикл — for (TPropertyValueIterator<FObjectProperty> It(InObject->GetClass(), InObject); It; ++It)
106   Объявляет — const FObjectProperty* Property = It.Key();
107   Если (!Property->HasAllPropertyFlags(CPF_InstancedReference | CPF_PersistentInstance))
109     Переходит к следующей итерации — continue;
113   Объявляет — UObject* PropertySubObject = Property->GetObjectPropertyValue(It.Value());
114   Если (!PropertySubObject)
116     Переходит к следующей итерации — continue;
119   Объявляет — bool bFoundMatchingSubObject = false;
120   Перебор — for (UObject* SubObject : SubObjects)
123     Если (PropertySubObject->GetFName() == SubObject->GetFName())
126       Записывает в bFoundMatchingSubObject значение true
129       Если (PropertySubObject->GetOuter() != InObject)
131         Вызывает OldToNewInstanceMap.Add(PropertySubObject, SubObject)
134       Вызывает FixSubObjectReferencesPostUndoRedo(SubObject)
135       Выходит из ближайшего цикла или switch — break;
141   Если (!bFoundMatchingSubObject)
143     Объявляет — UObject* NewSubObject = DuplicateObject(PropertySubObject, InObject, PropertySubObject->GetFName());
146     Вызывает OldToNewInstanceMap.Add(PropertySubObject, NewSubObject)
150 Объявляет — FArchiveReplaceObjectRef<UObject> Replacer(InObject, OldToNewInstanceMap);
```

<a id="sym-1043373"></a>

## FixSubObjectReferencesPostUndoRedo

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 153 · function

```
void FixSubObjectReferencesPostUndoRedo(const FTransaction * Transaction)
```

AST · строки 153–196

```
155 Объявляет — TArray<UBlueprint*> ModifiedBlueprints;
158 Если (Transaction != nullptr)
160   Объявляет — TArray<UObject*> TransactionObjects;
161   Вызывает Transaction->GetTransactionObjects(TransactionObjects)
162   Перебор — for (UObject* Object : TransactionObjects)
164     Объявляет — UBlueprint* Blueprint = nullptr;
166     Цикл с условием — while (Object != nullptr && Blueprint == nullptr)
168       Записывает в Blueprint значение Cast<UBlueprint>(Object)
169       Записывает в Object значение Object->GetOuter()
172     Если (Blueprint != nullptr)
174       Если (Blueprint->ShouldBeMarkedDirtyUponTransaction())
176         Вызывает ModifiedBlueprints.AddUnique(Blueprint)
183 Перебор — for (UBlueprint* Blueprint : ModifiedBlueprints)
185   Вызывает FixSubObjectReferencesPostUndoRedo(Blueprint->GeneratedClass->GetDefaultObject())
187   Если (Blueprint->ShouldBeMarkedDirtyUponTransaction())
189     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
191   Иначе
193     Вызывает Blueprint->MarkPackageDirty()
```

<a id="sym-1043374"></a>

## FBlueprintUndoRedoHandler::PostUndo

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 198 · function

```
void FBlueprintUndoRedoHandler::PostUndo(bool bSuccess)
```

AST · строки 198–201

```
200 Вызывает FixSubObjectReferencesPostUndoRedo(GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount()))
```

<a id="sym-1043375"></a>

## FBlueprintUndoRedoHandler::PostRedo

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 203 · function

```
void FBlueprintUndoRedoHandler::PostRedo(bool bSuccess)
```

AST · строки 203–210

```
206 Если ( GEditor->Trans->GetQueueLength() > 0 )
208   Вызывает FixSubObjectReferencesPostUndoRedo(GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - (GEditor->Trans->GetUndoCount() + 1)))
```

<a id="sym-1043376"></a>

## FBlueprintEditorModule::StartupModule

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 212 · function

```
void FBlueprintEditorModule::StartupModule()
```

AST · строки 212–271

```
214 Вызывает check(GEditor)
216 Операция — delete UndoRedoHandler
217 Записывает в UndoRedoHandler значение new FBlueprintUndoRedoHandler()
218 Вызывает GEditor->RegisterForUndo(UndoRedoHandler)
220 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
221 Записывает в SharedBlueprintEditorCommands значение MakeShareable(new FUICommandList)
223 Записывает в BlueprintDebugger значение MakeUnique<FBlueprintDebugger>()
225 Вызывает FBlueprintNamespaceRegistry::Get().Initialize()
230 Если (GIsEditor)
233   Записывает в LevelViewportContextMenuBlueprintExtender значение FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateStatic(&ExtendLevelViewportContextMenuForBlueprints)
234   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
235   Объявляет — auto& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
236   Вызывает MenuExtenders.Add(LevelViewportContextMenuBlueprintExtender)
237   Записывает в LevelViewportContextMenuBlueprintExtenderDelegateHandle значение MenuExtenders.Last().GetHandle()
239   Вызывает FModuleManager::Get().LoadModuleChecked<FKismetWidgetsModule>("KismetWidgets")
242 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
243 Объявляет — FMessageLogInitializationOptions InitOptions;
244 Записывает в InitOptions.bShowFilters значение true
245 Записывает в InitOptions.bShowPages значение true
246 Вызывает MessageLogModule.RegisterLogListing("BlueprintLog", LOCTEXT("BlueprintLog", "Blueprint Log"), InitOptions)
249 Вызывает MessageLogModule.GetLogListing("BlueprintLog")->OnMessageTokenClicked().AddStatic( &FocusBlueprintEditorOnObject )
252 Вызывает MessageLogModule.GetLogListing("PIE")->OnMessageTokenClicked().AddStatic( &FocusBlueprintEditorOnObject )
255 Вызывает MessageLogModule.GetLogListing("BlueprintLog")->NewPage(LOCTEXT("PreloadLogPageLabel", "Editor Load"))
257 Записывает в SCSEditorUICustomization значение FFBlueprintEditorSCSEditorUICustomization::GetInstance()
260 Вызывает RegisterSCSEditorCustomization("InstancedStaticMeshComponent", FSCSEditorCustomizationBuilder::CreateStatic(&FInstancedStaticMeshSCSEditorCustomization::MakeInstance))
261 Вызывает RegisterSCSEditorCustomization("HierarchicalInstancedStaticMeshComponent", FSCSEditorCustomizationBuilder::CreateStatic(&FInstancedStaticMeshSCSEditorCustomization::MakeInstance))
263 Объявляет — TSharedPtr<FBlueprintGraphPanelPinFactory> BlueprintGraphPanelPinFactory = MakeShareable(new FBlueprintGraphPanelPinFactory());
264 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(BlueprintGraphPanelPinFactory)
266 Вызывает PrepareAutoGeneratedDefaultEvents()
268 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
```

<a id="sym-1043377"></a>

## FBlueprintEditorModule::ShutdownModule

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 273 · function

```
void FBlueprintEditorModule::ShutdownModule()
```

AST · строки 273–307

```
275 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
277   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "Blueprints")
278   Записывает в ConfigurationPanel значение TSharedPtr<SWidget>()
283 Вызывает FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(this)
285 Вызывает SharedBlueprintEditorCommands.Reset()
286 Вызывает MenuExtensibilityManager.Reset()
289 Если ( FModuleManager::Get().IsModuleLoaded( "LevelEditor" ) )
291   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>( "LevelEditor" );
292   Вызывает LevelEditorModule.GetAllLevelViewportContextMenuExtenders().RemoveAll([&](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == LevelViewportContextMenuBlueprintExtenderDelegateHandle; })
297 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
298 Вызывает MessageLogModule.UnregisterLogListing("BlueprintLog")
301 Вызывает UnregisterSCSEditorCustomization("InstancedStaticMeshComponent")
303 Вызывает UEdGraphPin::ShutdownVerification()
304 Вызывает FPinValueInspectorTooltip::ShutdownTooltip()
306 Вызывает FBlueprintNamespaceRegistry::Get().Shutdown()
```

<a id="sym-1043378"></a>

## FBlueprintEditorModule::ShutdownModule::__anona7c80c140102

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 292 · function

```
FBlueprintEditorModule::ShutdownModule::__anona7c80c140102(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 292–294

```
292 Захват лямбды — [&]
293 Возвращает Delegate.GetHandle() == LevelViewportContextMenuBlueprintExtenderDelegateHandle
```

<a id="sym-1043379"></a>

## FBlueprintEditorModule::RegisterAdditionalBlueprintCategory

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 309 · function

```
FBlueprintEditorModule::FAdditionalCategoryHandle FBlueprintEditorModule::RegisterAdditionalBlueprintCategory(UE::BlueprintEditor::FAdditionalCategory InCategory)
```

AST · строки 309–315

```
311 Объявляет — const uint32 RawHandle = NextAdditionalCategoryHandle++;
312 Объявляет — const FAdditionalCategoryHandle Handle(RawHandle);
313 Вызывает RegisteredAdditionalCategories.Emplace(Handle, MoveTemp(InCategory))
314 Возвращает Handle
```

<a id="sym-1043380"></a>

## FBlueprintEditorModule::UnregisterAdditionalBlueprintCategory

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 317 · function

```
void FBlueprintEditorModule::UnregisterAdditionalBlueprintCategory(FAdditionalCategoryHandle Handle)
```

AST · строки 317–327

```
319 Если (Handle.IsValid())
321   Вызывает RegisteredAdditionalCategories.RemoveAllSwap( [Handle](const TTuple<FAdditionalCategoryHandle, UE::BlueprintEditor::FAdditionalCategory>& Category) { return Category.Get<0>() == Handle; })
```

<a id="sym-1043381"></a>

## FBlueprintEditorModule::UnregisterAdditionalBlueprintCategory::__anona7c80c140202

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 323 · function

```
FBlueprintEditorModule::UnregisterAdditionalBlueprintCategory::__anona7c80c140202(const TTuple<FAdditionalCategoryHandle, UE::BlueprintEditor::FAdditionalCategory>& Category)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [Handle]
324 Возвращает Category.Get<0>() == Handle
```

<a id="sym-1043382"></a>

## FBlueprintEditorModule::GetAdditionalBlueprintCategories

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 329 · function

```
TArray<UE::BlueprintEditor::FAdditionalCategory> FBlueprintEditorModule::GetAdditionalBlueprintCategories() const
```

AST · строки 329–354

```
331 Объявляет — TArray<UE::BlueprintEditor::FAdditionalCategory> Result;
333 Перебор — for (const TTuple<FAdditionalCategoryHandle, UE::BlueprintEditor::FAdditionalCategory>& Category : RegisteredAdditionalCategories)
335   Вызывает Result.Add(Category.Get<1>())
339 Перебор — for (const FAdditionalBlueprintCategory& Settings : GetDefault<UBlueprintEditorSettings>()->AdditionalBlueprintCategories)
341   Если (!Settings.Name.IsEmpty())
343     Объявляет — UE::BlueprintEditor::FAdditionalCategory Converted;
345     Если (!Settings.ClassFilter.IsNull())
347       Вызывает Converted.ClassFilters.Add(Settings.ClassFilter)
349     Записывает в Converted.Category значение Settings.Name
350     Вызывает Result.Add(MoveTemp(Converted))
353 Возвращает Result
```

<a id="sym-1043383"></a>

## FBlueprintEditorModule::GetAdditionalBlueprintCategories

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 356 · function

```
TArray<UE::BlueprintEditor::FAdditionalCategory> FBlueprintEditorModule::GetAdditionalBlueprintCategories(TNotNull<const UBlueprint * > Blueprint) const
```

AST · строки 356–393

```
358 Объявляет — TArray<UE::BlueprintEditor::FAdditionalCategory> Result;
360 Объявляет — auto Filter = [Blueprint](const FSoftClassPath& Filter) { // If null, then the class is not loaded. //The Blueprint can't be loaded if the parent is not loaded. Then no need to load the class to test IsChildOf. const UClass* FilterClass = Filter.ResolveClass(); return Blueprint->ParentClass && FilterClass && Blueprint->ParentClass->IsChildOf(FilterClass); };
368 Перебор — for (const TTuple<FAdditionalCategoryHandle, UE::BlueprintEditor::FAdditionalCategory>& Category : RegisteredAdditionalCategories)
370   Объявляет — const bool bPassesFilter = Category.Get<1>().ClassFilters.IsEmpty() || Category.Get<1>().ClassFilters.ContainsByPredicate(Filter);
371   Если (bPassesFilter)
373     Вызывает Result.Add(Category.Get<1>())
378 Перебор — for (const FAdditionalBlueprintCategory& Settings : GetDefault<UBlueprintEditorSettings>()->AdditionalBlueprintCategories)
380   Если (!Settings.Name.IsEmpty())
382     Если (Settings.ClassFilter.IsNull() || Filter(Settings.ClassFilter))
384       Объявляет — UE::BlueprintEditor::FAdditionalCategory Converted;
385       Записывает в Converted.Category значение Settings.Name
386       Вызывает Converted.ClassFilters.Add(Settings.ClassFilter)
387       Вызывает Result.Add(MoveTemp(Converted))
392 Возвращает Result
```

<a id="sym-1043384"></a>

## FBlueprintEditorModule::GetAdditionalBlueprintCategories::__anona7c80c140302

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 361 · function

```
FBlueprintEditorModule::GetAdditionalBlueprintCategories::__anona7c80c140302(const FSoftClassPath& Filter)
```

Лямбда AST · строки 361–366

```
360 Захват лямбды — [Blueprint]
364 Объявляет — const UClass* FilterClass = Filter.ResolveClass();
365 Возвращает Blueprint->ParentClass && FilterClass && Blueprint->ParentClass->IsChildOf(FilterClass)
```

<a id="sym-1043385"></a>

## FBlueprintEditorModule::CreateBlueprintEditor

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 395 · function

```
TSharedRef<IBlueprintEditor> FBlueprintEditorModule::CreateBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UBlueprint * Blueprint,bool bShouldOpenInDefaultsMode)
```

AST · строки 395–399

```
397 Объявляет — TArray<UBlueprint*> BlueprintsToEdit = { Blueprint };
398 Возвращает CreateBlueprintEditor(Mode, InitToolkitHost, BlueprintsToEdit, bShouldOpenInDefaultsMode)
```

<a id="sym-1043386"></a>

## FBlueprintEditorModule::CreateBlueprintEditor

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 401 · function

```
TSharedRef<IBlueprintEditor> FBlueprintEditorModule::CreateBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & BlueprintsToEdit,bool bShouldOpenInDefaultsMode)
```

AST · строки 401–423

```
403 Объявляет — TSharedRef< FBlueprintEditor > NewBlueprintEditor( new FBlueprintEditor() );
405 Вызывает NewBlueprintEditor->InitBlueprintEditor(Mode, InitToolkitHost, BlueprintsToEdit, bShouldOpenInDefaultsMode, SCSEditorUICustomization)
407 Вызывает NewBlueprintEditor->SetDetailsCustomization(DetailsObjectFilter, DetailsRootCustomization)
409 Цикл — for(auto It(SCSEditorCustomizations.CreateConstIterator()); It; ++It)
411   Вызывает NewBlueprintEditor->RegisterSCSEditorCustomization(It->Key, It->Value.Execute(NewBlueprintEditor))
414 Объявляет — EBlueprintType const BPType = ( (BlueprintsToEdit.Num() > 0) && (BlueprintsToEdit[0] != NULL) ) ? (EBlueprintType) BlueprintsToEdit[0]->BlueprintType : BPTYPE_Normal;
418 Вызывает BlueprintEditorOpened.Broadcast(BPType)
420 Вызывает BlueprintEditors.Add(NewBlueprintEditor)
422 Возвращает NewBlueprintEditor
```

<a id="sym-1043387"></a>

## FBlueprintEditorModule::GetBlueprintEditors

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 425 · function

```
TArray<TSharedRef<IBlueprintEditor>> FBlueprintEditorModule::GetBlueprintEditors() const
```

AST · строки 425–449

```
427 Объявляет — TArray<TSharedRef<IBlueprintEditor>> ValidBlueprintEditors;
428 Вызывает ValidBlueprintEditors.Reserve(BlueprintEditors.Num())
430 Перебор — for (TWeakPtr<FBlueprintEditor> BlueprintEditor : BlueprintEditors)
432   Если (TSharedPtr<FBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin())
434     Вызывает ValidBlueprintEditors.Add(BlueprintEditorPinned.ToSharedRef())
438 Если (BlueprintEditors.Num() > ValidBlueprintEditors.Num())
440   Объявляет — TArray<TWeakPtr<FBlueprintEditor>>& BlueprintEditorsNonConst = const_cast<TArray<TWeakPtr<FBlueprintEditor>>&>(BlueprintEditors);
441   Вызывает BlueprintEditorsNonConst.Reset(ValidBlueprintEditors.Num())
442   Перебор — for (const TSharedRef<IBlueprintEditor>& ValidBlueprintEditor : ValidBlueprintEditors)
444     Вызывает BlueprintEditorsNonConst.Add(StaticCastSharedRef<FBlueprintEditor>(ValidBlueprintEditor))
448 Возвращает ValidBlueprintEditors
```

<a id="sym-1043388"></a>

## FBlueprintEditorModule::CreateUserDefinedEnumEditor

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 451 · function

```
TSharedRef<IUserDefinedEnumEditor> FBlueprintEditorModule::CreateUserDefinedEnumEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUserDefinedEnum * UDEnum)
```

AST · строки 451–456

```
453 Объявляет — TSharedRef<FUserDefinedEnumEditor> UserDefinedEnumEditor(new FUserDefinedEnumEditor());
454 Вызывает UserDefinedEnumEditor->InitEditor(Mode, InitToolkitHost, UDEnum)
455 Возвращает UserDefinedEnumEditor
```

<a id="sym-1043389"></a>

## FBlueprintEditorModule::CreateUserDefinedStructEditor

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 458 · function

```
TSharedRef<IUserDefinedStructureEditor> FBlueprintEditorModule::CreateUserDefinedStructEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUserDefinedStruct * UDStruct)
```

AST · строки 458–463

```
460 Объявляет — TSharedRef<FUserDefinedStructureEditor> UserDefinedStructureEditor(new FUserDefinedStructureEditor());
461 Вызывает UserDefinedStructureEditor->InitEditor(Mode, InitToolkitHost, UDStruct)
462 Возвращает UserDefinedStructureEditor
```

<a id="sym-1043390"></a>

## FBlueprintEditorModule::SetDetailsCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 465 · function

```
void FBlueprintEditorModule::SetDetailsCustomization(TSharedPtr<FDetailsViewObjectFilter> InDetailsObjectFilter,TSharedPtr<IDetailRootObjectCustomization> InDetailsRootCustomization)
```

AST · строки 465–474

```
467 Записывает в DetailsObjectFilter значение InDetailsObjectFilter
468 Записывает в DetailsRootCustomization значение InDetailsRootCustomization
470 Перебор — for (const TSharedRef<IBlueprintEditor>& BlueprintEditor : GetBlueprintEditors())
472   Вызывает StaticCastSharedRef<FBlueprintEditor>(BlueprintEditor)->SetDetailsCustomization(DetailsObjectFilter, DetailsRootCustomization)
```

<a id="sym-1043391"></a>

## FBlueprintEditorModule::SetSubobjectEditorUICustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 476 · function

```
void FBlueprintEditorModule::SetSubobjectEditorUICustomization(TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

AST · строки 476–484

```
478 Вызывает AddCustomization(InSCSEditorUICustomization)
480 Перебор — for (const TSharedRef<IBlueprintEditor>& BlueprintEditor : GetBlueprintEditors())
482   Вызывает StaticCastSharedRef<FBlueprintEditor>(BlueprintEditor)->SetSubobjectEditorUICustomization(SCSEditorUICustomization)
```

<a id="sym-1043392"></a>

## FBlueprintEditorModule::AddCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 486 · function

```
void FBlueprintEditorModule::AddCustomization(TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

AST · строки 486–492

```
488 Если (SCSEditorUICustomization)
490   Вызывает SCSEditorUICustomization->AddCustomization(InSCSEditorUICustomization)
```

<a id="sym-1043393"></a>

## FBlueprintEditorModule::RemoveCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 494 · function

```
void FBlueprintEditorModule::RemoveCustomization(TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

AST · строки 494–500

```
496 Если (SCSEditorUICustomization)
498   Вызывает SCSEditorUICustomization->RemoveCustomization(InSCSEditorUICustomization)
```

<a id="sym-1043394"></a>

## FBlueprintEditorModule::RegisterSCSEditorCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 502 · function

```
void FBlueprintEditorModule::RegisterSCSEditorCustomization(const FName & InComponentName,FSCSEditorCustomizationBuilder InCustomizationBuilder)
```

Передаёт управление SCSEditorCustomizations.Add с аргументами InComponentName, InCustomizationBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает SCSEditorCustomizations.Add(InComponentName, InCustomizationBuilder)
```

<a id="sym-1043395"></a>

## FBlueprintEditorModule::UnregisterSCSEditorCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 507 · function

```
void FBlueprintEditorModule::UnregisterSCSEditorCustomization(const FName & InComponentName)
```

Передаёт управление SCSEditorCustomizations.Remove с аргументами InComponentName. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает SCSEditorCustomizations.Remove(InComponentName)
```

<a id="sym-1043396"></a>

## FBlueprintEditorModule::RegisterVariableCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 512 · function

```
FDelegateHandle FBlueprintEditorModule::RegisterVariableCustomization(FFieldClass * InFieldClass,FOnGetVariableCustomizationInstance InOnGetVariableCustomization)
```

AST · строки 512–517

```
514 Объявляет — FDelegateHandle Result = InOnGetVariableCustomization.GetHandle();
515 Вызывает VariableCustomizations.Add(InFieldClass, InOnGetVariableCustomization)
516 Возвращает Result
```

<a id="sym-1043397"></a>

## FBlueprintEditorModule::UnregisterVariableCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 519 · function

```
void FBlueprintEditorModule::UnregisterVariableCustomization(FFieldClass * InFieldClass,FDelegateHandle InHandle)
```

AST · строки 519–528

```
521 Цикл — for (TMultiMap<FFieldClass*, FOnGetVariableCustomizationInstance>::TKeyIterator It = VariableCustomizations.CreateKeyIterator(InFieldClass); It; ++It)
523   Если (It.Value().GetHandle() == InHandle)
525     Вызывает It.RemoveCurrent()
```

<a id="sym-1043398"></a>

## FBlueprintEditorModule::RegisterLocalVariableCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 530 · function

```
FDelegateHandle FBlueprintEditorModule::RegisterLocalVariableCustomization(FFieldClass * InFieldClass,FOnGetLocalVariableCustomizationInstance InOnGetLocalVariableCustomization)
```

AST · строки 530–535

```
532 Объявляет — FDelegateHandle Result = InOnGetLocalVariableCustomization.GetHandle();
533 Вызывает LocalVariableCustomizations.Add(InFieldClass, InOnGetLocalVariableCustomization)
534 Возвращает Result
```

<a id="sym-1043399"></a>

## FBlueprintEditorModule::UnregisterLocalVariableCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 537 · function

```
void FBlueprintEditorModule::UnregisterLocalVariableCustomization(FFieldClass * InFieldClass,FDelegateHandle InHandle)
```

AST · строки 537–546

```
539 Цикл — for (TMultiMap<FFieldClass*, FOnGetVariableCustomizationInstance>::TKeyIterator It = LocalVariableCustomizations.CreateKeyIterator(InFieldClass); It; ++It)
541   Если (It.Value().GetHandle() == InHandle)
543     Вызывает It.RemoveCurrent()
```

<a id="sym-1043400"></a>

## FBlueprintEditorModule::RegisterGraphCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 548 · function

```
void FBlueprintEditorModule::RegisterGraphCustomization(const UEdGraphSchema * InGraphSchema,FOnGetGraphCustomizationInstance InOnGetGraphCustomization)
```

Передаёт управление GraphCustomizations.Add с аргументами InGraphSchema, InOnGetGraphCustomization. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает GraphCustomizations.Add(InGraphSchema, InOnGetGraphCustomization)
```

<a id="sym-1043401"></a>

## FBlueprintEditorModule::UnregisterGraphCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 553 · function

```
void FBlueprintEditorModule::UnregisterGraphCustomization(const UEdGraphSchema * InGraphSchema)
```

Передаёт управление GraphCustomizations.Remove с аргументами InGraphSchema. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает GraphCustomizations.Remove(InGraphSchema)
```

<a id="sym-1043402"></a>

## FBlueprintEditorModule::RegisterFunctionCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 558 · function

```
FDelegateHandle FBlueprintEditorModule::RegisterFunctionCustomization(TSubclassOf<UK2Node_EditablePinBase> InFieldClass,FOnGetFunctionCustomizationInstance InOnGetFunctionCustomization)
```

AST · строки 558–563

```
560 Объявляет — FDelegateHandle Result = InOnGetFunctionCustomization.GetHandle();
561 Вызывает FunctionCustomizations.Add(InFieldClass, InOnGetFunctionCustomization)
562 Возвращает Result
```

<a id="sym-1043403"></a>

## FBlueprintEditorModule::UnregisterFunctionCustomization

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 565 · function

```
void FBlueprintEditorModule::UnregisterFunctionCustomization(TSubclassOf<UK2Node_EditablePinBase> InFieldClass,FDelegateHandle InHandle)
```

AST · строки 565–574

```
567 Цикл — for (TMultiMap<TSubclassOf<UK2Node_EditablePinBase>, FOnGetFunctionCustomizationInstance>::TKeyIterator It = FunctionCustomizations.CreateKeyIterator(InFieldClass); It; ++It)
569   Если (It.Value().GetHandle() == InHandle)
571     Вызывает It.RemoveCurrent()
```

<a id="sym-1043404"></a>

## FBlueprintEditorModule::CustomizeVariable

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 576 · function

```
TArray<TSharedPtr<IDetailCustomization>> FBlueprintEditorModule::CustomizeVariable(FFieldClass * InFieldClass,TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

AST · строки 576–610

```
578 Объявляет — TArray<TSharedPtr<IDetailCustomization>> DetailsCustomizations;
579 Объявляет — TArray<FFieldClass*> ParentClassesToQuery;
580 Если (InFieldClass)
582   Вызывает ParentClassesToQuery.Add(InFieldClass)
584   Объявляет — FFieldClass* ParentClass = InFieldClass->GetSuperClass();
585   Цикл с условием — while (ParentClass)
587     Вызывает ParentClassesToQuery.Add(ParentClass)
588     Записывает в ParentClass значение ParentClass->GetSuperClass()
591   Перебор — for (FFieldClass* ClassToQuery : ParentClassesToQuery)
593     Объявляет — TArray<FOnGetVariableCustomizationInstance*, TInlineAllocator<4>> CustomizationDelegates;
594     Вызывает VariableCustomizations.MultiFindPointer(ClassToQuery, CustomizationDelegates, false)
595     Перебор — for (FOnGetVariableCustomizationInstance* CustomizationDelegate : CustomizationDelegates)
597       Если (CustomizationDelegate && CustomizationDelegate->IsBound())
599         Объявляет — TSharedPtr<IDetailCustomization> Customization = CustomizationDelegate->Execute(InBlueprintEditor);
600         Если (Customization.IsValid())
602           Вызывает DetailsCustomizations.Add(Customization)
609 Возвращает DetailsCustomizations
```

<a id="sym-1043405"></a>

## FBlueprintEditorModule::CustomizeGraph

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 612 · function

```
TArray<TSharedPtr<IDetailCustomization>> FBlueprintEditorModule::CustomizeGraph(const UEdGraphSchema * InGraphSchema,TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

AST · строки 612–644

```
614 Объявляет — TArray<TSharedPtr<IDetailCustomization>> DetailsCustomizations;
615 Объявляет — TArray<UClass*> ParentSchemaClassesToQuery;
616 Если (InGraphSchema)
618   Объявляет — UClass* GraphSchemaClass = InGraphSchema->GetClass();
619   Вызывает ParentSchemaClassesToQuery.Add(InGraphSchema->GetClass())
621   Объявляет — UClass* ParentSchemaClass = GraphSchemaClass->GetSuperClass();
622   Цикл с условием — while (ParentSchemaClass && ParentSchemaClass->IsChildOf(UEdGraphSchema::StaticClass()))
624     Вызывает ParentSchemaClassesToQuery.Add(ParentSchemaClass)
625     Записывает в ParentSchemaClass значение ParentSchemaClass->GetSuperClass()
628   Перебор — for (UClass* ClassToQuery : ParentSchemaClassesToQuery)
630     Объявляет — UEdGraphSchema* SchemaToQuery = CastChecked<UEdGraphSchema>(ClassToQuery->GetDefaultObject());
631     Объявляет — FOnGetGraphCustomizationInstance* CustomizationDelegate = GraphCustomizations.Find(SchemaToQuery);
632     Если (CustomizationDelegate && CustomizationDelegate->IsBound())
634       Объявляет — TSharedPtr<IDetailCustomization> Customization = CustomizationDelegate->Execute(InBlueprintEditor);
635       Если (Customization.IsValid())
637         Вызывает DetailsCustomizations.Add(Customization)
643 Возвращает DetailsCustomizations
```

<a id="sym-1043406"></a>

## FBlueprintEditorModule::CustomizeFunction

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 646 · function

```
TArray<TSharedPtr<IDetailCustomization>> FBlueprintEditorModule::CustomizeFunction(const TSubclassOf<UK2Node_EditablePinBase> InFunctionClass,TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

AST · строки 646–681

```
648 Объявляет — TArray<TSharedPtr<IDetailCustomization>> DetailsCustomizations;
649 Объявляет — TArray<UClass*> ParentPinClassesToQuery;
650 Если (InFunctionClass)
652   Объявляет — UClass* FunctionClass = InFunctionClass.Get();
653   Вызывает ParentPinClassesToQuery.Add(FunctionClass)
655   Объявляет — UClass* ParentSchemaClass = FunctionClass->GetSuperClass();
656   Цикл с условием — while (ParentSchemaClass && ParentSchemaClass->IsChildOf(UK2Node_EditablePinBase::StaticClass()))
658     Вызывает ParentPinClassesToQuery.Add(ParentSchemaClass)
659     Записывает в ParentSchemaClass значение ParentSchemaClass->GetSuperClass()
662   Перебор — for (UClass* ClassToQuery : ParentPinClassesToQuery)
664     Объявляет — TArray<FOnGetFunctionCustomizationInstance*, TInlineAllocator<4>> CustomizationDelegates;
665     Вызывает FunctionCustomizations.MultiFindPointer(ClassToQuery, CustomizationDelegates, false)
666     Перебор — for (FOnGetFunctionCustomizationInstance* CustomizationDelegate : CustomizationDelegates)
668       Если (CustomizationDelegate && CustomizationDelegate->IsBound())
670         Объявляет — TSharedPtr<IDetailCustomization> Customization = CustomizationDelegate->Execute(InBlueprintEditor);
671         Если (Customization.IsValid())
673           Вызывает DetailsCustomizations.Add(Customization)
680 Возвращает DetailsCustomizations
```

<a id="sym-1043407"></a>

## FBlueprintEditorModule::PrepareAutoGeneratedDefaultEvents

Source/Editor/Kismet/Private/BlueprintEditorModule.cpp, строка 683 · function

```
void FBlueprintEditorModule::PrepareAutoGeneratedDefaultEvents()
```

AST · строки 683–717

```
686 Объявляет — const FString ConfigSection = TEXT("DefaultEventNodes");
687 Объявляет — const FString SettingName = TEXT("Node");
688 Объявляет — TArray< FString > NodeSpawns;
689 Вызывает GConfig->GetArray(*ConfigSection, *SettingName, NodeSpawns, GEditorPerProjectIni)
691 Перебор — for(FString CurrentNodeSpawn : NodeSpawns)
693   Объявляет — FString TargetClassName;
694   Если (!FParse::Value(*CurrentNodeSpawn, TEXT("TargetClass="), TargetClassName))
697     Переходит к следующей итерации — continue;
700   Объявляет — UClass* FoundTargetClass = FindFirstObject<UClass>(*TargetClassName, EFindFirstObjectOptions::None, ELogVerbosity::Fatal, TEXT("looking for DefaultEventNodes"));
701   Если (FoundTargetClass)
703     Объявляет — FString TargetEventFunction;
704     Если (!FParse::Value(*CurrentNodeSpawn, TEXT("TargetEvent="), TargetEventFunction))
707       Переходит к следующей итерации — continue;
710     Объявляет — FName TargetEventFunctionName(*TargetEventFunction);
711     Если ( FoundTargetClass->FindFunctionByName(TargetEventFunctionName) )
713       Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, FoundTargetClass, FName(*TargetEventFunction))
```

<a id="sym-1043408"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetInstance

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 9 · function

```
TSharedPtr<FFBlueprintEditorSCSEditorUICustomization> FFBlueprintEditorSCSEditorUICustomization::GetInstance()
```

AST · строки 9–17

```
11 Если (!Instance)
13   Записывает в Instance значение MakeShareable(new FFBlueprintEditorSCSEditorUICustomization())
16 Возвращает Instance
```

<a id="sym-1043409"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideComponentsTree

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 19 · function

```
bool FFBlueprintEditorSCSEditorUICustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

AST · строки 19–30

```
21 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
23   Если (Customization->HideComponentsTree(Context))
25     Возвращает true
29 Возвращает ISCSEditorUICustomization::HideComponentsTree(Context)
```

<a id="sym-1043410"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideComponentsFilterBox

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 32 · function

```
bool FFBlueprintEditorSCSEditorUICustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

AST · строки 32–43

```
34 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
36   Если (Customization->HideComponentsFilterBox(Context))
38     Возвращает true
42 Возвращает ISCSEditorUICustomization::HideComponentsFilterBox(Context)
```

<a id="sym-1043411"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideAddComponentButton

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 45 · function

```
bool FFBlueprintEditorSCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

AST · строки 45–56

```
47 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
49   Если (Customization->HideAddComponentButton(Context))
51     Возвращает true
55 Возвращает ISCSEditorUICustomization::HideAddComponentButton(Context)
```

<a id="sym-1043412"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideBlueprintButtons

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 58 · function

```
bool FFBlueprintEditorSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

AST · строки 58–69

```
60 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
62   Если (Customization->HideBlueprintButtons(Context))
64     Возвращает true
68 Возвращает ISCSEditorUICustomization::HideBlueprintButtons(Context)
```

<a id="sym-1043413"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetIconBrush

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 71 · function

```
const FSlateBrush * FFBlueprintEditorSCSEditorUICustomization::GetIconBrush(const FSubobjectData & SubobjectData) const
```

AST · строки 71–82

```
73 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
75   Если (const FSlateBrush* IconBrush = Customization->GetIconBrush(SubobjectData))
77     Возвращает IconBrush
81 Возвращает ISCSEditorUICustomization::GetIconBrush(SubobjectData)
```

<a id="sym-1043414"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetControlsWidget

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 84 · function

```
TSharedPtr<SWidget> FFBlueprintEditorSCSEditorUICustomization::GetControlsWidget(TSharedRef<SSubobjectEditor> & SubobjectEditor,const FSubobjectData & SubobjectData) const
```

AST · строки 84–95

```
86 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
88   Если (TSharedPtr<SWidget> ControlsWidget = Customization->GetControlsWidget(SubobjectEditor, SubobjectData))
90     Возвращает ControlsWidget
94 Возвращает ISCSEditorUICustomization::GetControlsWidget(SubobjectEditor, SubobjectData)
```

<a id="sym-1043415"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetChildActorVisualizationMode

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 97 · function

```
EChildActorComponentTreeViewVisualizationMode FFBlueprintEditorSCSEditorUICustomization::GetChildActorVisualizationMode() const
```

AST · строки 97–109

```
99 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
101   Объявляет — EChildActorComponentTreeViewVisualizationMode VisualizationMode = Customization->GetChildActorVisualizationMode();
102   Если (VisualizationMode != EChildActorComponentTreeViewVisualizationMode::UseDefault)
104     Возвращает VisualizationMode
108 Возвращает ISCSEditorUICustomization::GetChildActorVisualizationMode()
```

<a id="sym-1043416"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetComponentTypeFilter

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 111 · function

```
TSubclassOf<UActorComponent> FFBlueprintEditorSCSEditorUICustomization::GetComponentTypeFilter(TArrayView<UObject * > Context) const
```

AST · строки 111–122

```
113 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
115   Если (TSubclassOf<UActorComponent> SubClass = Customization->GetComponentTypeFilter(Context))
117     Возвращает SubClass
121 Возвращает ISCSEditorUICustomization::GetComponentTypeFilter(Context)
```

<a id="sym-1043417"></a>

## FFBlueprintEditorSCSEditorUICustomization::AddCustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 124 · function

```
void FFBlueprintEditorSCSEditorUICustomization::AddCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

Передаёт управление Customizations.AddUnique с аргументами Customization. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Customizations.AddUnique(Customization)
```

<a id="sym-1043418"></a>

## FFBlueprintEditorSCSEditorUICustomization::RemoveCustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 129 · function

```
void FFBlueprintEditorSCSEditorUICustomization::RemoveCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

Передаёт управление Customizations.Remove с аргументами Customization. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Customizations.Remove(Customization)
```

<a id="sym-1043419"></a>

## FFBlueprintEditorSCSEditorUICustomization::SortSubobjectData

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 134 · function

```
bool FFBlueprintEditorSCSEditorUICustomization::SortSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData)
```

AST · строки 134–145

```
136 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
138   Если (Customization->SortSubobjectData(SubobjectData))
140     Возвращает true
144 Возвращает ISCSEditorUICustomization::SortSubobjectData(SubobjectData)
```

<a id="sym-1043420"></a>

## FFBlueprintEditorSCSEditorUICustomization::FFBlueprintEditorSCSEditorUICustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 147 · function

```
FFBlueprintEditorSCSEditorUICustomization::FFBlueprintEditorSCSEditorUICustomization()
```

AST · строки 147–150

```
149 Вызывает Customizations.Add(FFBlueprintEditorDefaultSortUICustomization::GetInstance())
```

<a id="sym-1043421"></a>

## FFBlueprintEditorDefaultSortUICustomization::GetInstance

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 154 · function

```
TSharedPtr<FFBlueprintEditorDefaultSortUICustomization> FFBlueprintEditorDefaultSortUICustomization::GetInstance()
```

AST · строки 154–162

```
156 Если (!Instance)
158   Записывает в Instance значение MakeShareable(new FFBlueprintEditorDefaultSortUICustomization())
161 Возвращает Instance
```

<a id="sym-1043422"></a>

## FFBlueprintEditorDefaultSortUICustomization::SortSubobjectData

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 164 · function

```
bool FFBlueprintEditorDefaultSortUICustomization::SortSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData)
```

AST · строки 164–204

```
167 Вызывает SubobjectData.Sort([](const FSubobjectDataHandle& A, const FSubobjectDataHandle& B) { // If A is a child of B, sort B ahead if (A.GetData()->GetParentData() == B.GetData()) { return false; } // Scene components should sort ahead of non-scene components if (A.GetData()->IsSceneComponent()) { // If both are scene components, sort by display name if (B.GetData()->IsSceneComponent()) { return A.GetData()->GetDisplayName().CompareTo(B.GetData()->GetDisplayName()) < 0; } return !B.GetData()->IsActor(); } // Actors should go next if (A.GetData()->IsActor()) { // If both are actors, sort by display name if (B.GetData()->IsActor()) { return A.GetData()->GetDisplayName().CompareTo(B.GetData()->GetDisplayName()) < 0; } return true; } // Otherwise just sort by display name return A.GetData()->GetDisplayName().CompareTo(B.GetData()->GetDisplayName()) < 0; })
203 Возвращает true
```

<a id="sym-1043423"></a>

## FFBlueprintEditorDefaultSortUICustomization::SortSubobjectData::__anon354652b50102

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.cpp, строка 168 · function

```
FFBlueprintEditorDefaultSortUICustomization::SortSubobjectData::__anon354652b50102(const FSubobjectDataHandle& A, const FSubobjectDataHandle& B)
```

Лямбда AST · строки 168–201

```
167 Захват лямбды — []
170 Если (A.GetData()->GetParentData() == B.GetData())
172   Возвращает false
176 Если (A.GetData()->IsSceneComponent())
179   Если (B.GetData()->IsSceneComponent())
181     Возвращает A.GetData()->GetDisplayName().CompareTo(B.GetData()->GetDisplayName()) < 0
184   Возвращает !B.GetData()->IsActor()
188 Если (A.GetData()->IsActor())
191   Если (B.GetData()->IsActor())
193     Возвращает A.GetData()->GetDisplayName().CompareTo(B.GetData()->GetDisplayName()) < 0
196   Возвращает true
200 Возвращает A.GetData()->GetDisplayName().CompareTo(B.GetData()->GetDisplayName()) < 0
```

<a id="sym-1043424"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetInstance

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 12 · prototype

```
TSharedPtr<FFBlueprintEditorSCSEditorUICustomization> FFBlueprintEditorSCSEditorUICustomization::GetInstance()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043408)

<a id="sym-1043425"></a>

## FFBlueprintEditorSCSEditorUICustomization::~FFBlueprintEditorSCSEditorUICustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 14 · prototype

```
FFBlueprintEditorSCSEditorUICustomization::~FFBlueprintEditorSCSEditorUICustomization()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1043426"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideComponentsTree

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 16 · prototype

```
bool FFBlueprintEditorSCSEditorUICustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043409)

<a id="sym-1043427"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideComponentsFilterBox

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 18 · prototype

```
bool FFBlueprintEditorSCSEditorUICustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043410)

<a id="sym-1043428"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideAddComponentButton

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 20 · prototype

```
bool FFBlueprintEditorSCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043411)

<a id="sym-1043429"></a>

## FFBlueprintEditorSCSEditorUICustomization::HideBlueprintButtons

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 22 · prototype

```
bool FFBlueprintEditorSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043412)

<a id="sym-1043430"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetIconBrush

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 24 · prototype

```
const FSlateBrush * FFBlueprintEditorSCSEditorUICustomization::GetIconBrush(const FSubobjectData &) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043413)

<a id="sym-1043431"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetControlsWidget

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 25 · prototype

```
TSharedPtr<SWidget> FFBlueprintEditorSCSEditorUICustomization::GetControlsWidget(TSharedRef<SSubobjectEditor> & SubobjectEditor,const FSubobjectData &) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043414)

<a id="sym-1043432"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetChildActorVisualizationMode

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 27 · prototype

```
EChildActorComponentTreeViewVisualizationMode FFBlueprintEditorSCSEditorUICustomization::GetChildActorVisualizationMode() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043415)

<a id="sym-1043433"></a>

## FFBlueprintEditorSCSEditorUICustomization::GetComponentTypeFilter

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 29 · prototype

```
TSubclassOf<UActorComponent> FFBlueprintEditorSCSEditorUICustomization::GetComponentTypeFilter(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043416)

<a id="sym-1043434"></a>

## FFBlueprintEditorSCSEditorUICustomization::AddCustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 31 · prototype

```
void FFBlueprintEditorSCSEditorUICustomization::AddCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043417)

<a id="sym-1043435"></a>

## FFBlueprintEditorSCSEditorUICustomization::RemoveCustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 32 · prototype

```
void FFBlueprintEditorSCSEditorUICustomization::RemoveCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043418)

<a id="sym-1043436"></a>

## FFBlueprintEditorSCSEditorUICustomization::SortSubobjectData

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 34 · prototype

```
bool FFBlueprintEditorSCSEditorUICustomization::SortSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043419)

<a id="sym-1043437"></a>

## FFBlueprintEditorSCSEditorUICustomization::FFBlueprintEditorSCSEditorUICustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 37 · prototype

```
FFBlueprintEditorSCSEditorUICustomization::FFBlueprintEditorSCSEditorUICustomization()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043420)

<a id="sym-1043438"></a>

## FFBlueprintEditorDefaultSortUICustomization::GetInstance

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 46 · prototype

```
TSharedPtr<FFBlueprintEditorDefaultSortUICustomization> FFBlueprintEditorDefaultSortUICustomization::GetInstance()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043421)

<a id="sym-1043439"></a>

## FFBlueprintEditorDefaultSortUICustomization::SortSubobjectData

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 48 · prototype

```
bool FFBlueprintEditorDefaultSortUICustomization::SortSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043422)

<a id="sym-1043440"></a>

## FFBlueprintEditorDefaultSortUICustomization::FFBlueprintEditorDefaultSortUICustomization

Source/Editor/Kismet/Private/BlueprintEditorSCSEditorUICustomization.h, строка 51 · prototype

```
FFBlueprintEditorDefaultSortUICustomization::FFBlueprintEditorDefaultSortUICustomization()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1043441"></a>

## FGraphEditorSummoner::OnTabActivated

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 55 · function

```
void FGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 55–59

```
57 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
58 Вызывает BlueprintEditorPtr.Pin()->OnGraphEditorFocused(GraphEditor)
```

<a id="sym-1043442"></a>

## FGraphEditorSummoner::OnTabBackgrounded

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 61 · function

```
void FGraphEditorSummoner::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 61–65

```
63 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
64 Вызывает BlueprintEditorPtr.Pin()->OnGraphEditorBackgrounded(GraphEditor)
```

<a id="sym-1043443"></a>

## FGraphEditorSummoner::OnTabRefreshed

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 67 · function

```
void FGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 67–71

```
69 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
70 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-1043444"></a>

## FGraphEditorSummoner::SaveState

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 73 · function

```
void FGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 73–88

```
75 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
77 Объявляет — FVector2f ViewLocation;
78 Объявляет — float ZoomAmount;
79 Вызывает GraphEditor->GetViewLocation(ViewLocation, ZoomAmount)
81 Объявляет — UEdGraph* Graph = Payload->IsValid() ? FTabPayload_UObject::CastChecked<UEdGraph>(Payload) : nullptr;
83 Если (Graph && BlueprintEditorPtr.Pin()->IsGraphInCurrentBlueprint(Graph))
86   Вызывает BlueprintEditorPtr.Pin()->GetBlueprintObj()->LastEditedDocuments.Add(FEditedDocumentInfo(Graph, ViewLocation, ZoomAmount))
```

<a id="sym-1043445"></a>

## FGraphEditorSummoner::FGraphEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 90 · function

```
FGraphEditorSummoner::FGraphEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

AST · строки 90–95

```
90 Инициализирует — : FDocumentTabFactoryForObjects<UEdGraph>(FBlueprintEditorTabs::GraphEditorID, InBlueprintEditorPtr) , BlueprintEditorPtr(InBlueprintEditorPtr) , OnCreateGraphEditorWidget(CreateGraphEditorWidgetCallback)
93 Пустое тело функции.
```

<a id="sym-1043446"></a>

## FGraphEditorSummoner::CreateTabBodyForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 97 · function

```
TSharedRef<SWidget> FGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

AST · строки 97–101

```
99 Вызывает check(Info.TabInfo.IsValid())
100 Возвращает OnCreateGraphEditorWidget.Execute(Info.TabInfo.ToSharedRef(), DocumentID)
```

<a id="sym-1043447"></a>

## FGraphEditorSummoner::GetTabIconForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 103 · function

```
const FSlateBrush * FGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

Возвращает результат FBlueprintEditor::GetGlyphForGraph с аргументами DocumentID, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FBlueprintEditor::GetGlyphForGraph(DocumentID, false)
```

<a id="sym-1043448"></a>

## FGraphEditorSummoner::CreateTabHistoryNode

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 108 · function

```
TSharedRef<FGenericTabHistory> FGraphEditorSummoner::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

AST · строки 108–111

```
110 Возвращает MakeShareable(new FGraphTabHistory(SharedThis(this), Payload))
```

<a id="sym-1043449"></a>

## FTimelineEditorSummoner::OnTabRefreshed

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 113 · function

```
void FTimelineEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 113–117

```
115 Объявляет — TSharedRef<STimelineEditor> TimelineEditor = StaticCastSharedRef<STimelineEditor>(Tab->GetContent());
116 Вызывает TimelineEditor->OnTimelineChanged()
```

<a id="sym-1043450"></a>

## FTimelineEditorSummoner::FTimelineEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 119 · function

```
FTimelineEditorSummoner::FTimelineEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 119–124

```
120 Инициализирует — : FDocumentTabFactoryForObjects<UTimelineTemplate>(FBlueprintEditorTabs::TimelineEditorID, InBlueprintEditorPtr) , BlueprintEditorPtr(InBlueprintEditorPtr)
122 Пустое тело функции.
```

<a id="sym-1043451"></a>

## FTimelineEditorSummoner::CreateTabBodyForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 126 · function

```
TSharedRef<SWidget> FTimelineEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UTimelineTemplate * DocumentID) const
```

AST · строки 126–129

```
128 Возвращает SNew(STimelineEditor, BlueprintEditorPtr.Pin(), DocumentID)
```

<a id="sym-1043452"></a>

## FTimelineEditorSummoner::GetTabIconForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 131 · function

```
const FSlateBrush * FTimelineEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UTimelineTemplate * DocumentID) const
```

Возвращает результат FAppStyle::GetBrush с аргументами "GraphEditor.Timeline_16x". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FAppStyle::GetBrush("GraphEditor.Timeline_16x")
```

<a id="sym-1043453"></a>

## FTimelineEditorSummoner::SaveState

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 136 · function

```
void FTimelineEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 136–140

```
138 Объявляет — UTimelineTemplate* Timeline = FTabPayload_UObject::CastChecked<UTimelineTemplate>(Payload);
139 Вызывает BlueprintEditorPtr.Pin()->GetBlueprintObj()->LastEditedDocuments.Add(FEditedDocumentInfo(Timeline))
```

<a id="sym-1043454"></a>

## FTimelineEditorSummoner::ConstructTabNameForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 142 · function

```
TAttribute<FText> FTimelineEditorSummoner::ConstructTabNameForObject(UTimelineTemplate * DocumentID) const
```

AST · строки 142–145

```
144 Возвращает TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FLocalKismetCallbacks::GetObjectName, (UObject*)DocumentID))
```

<a id="sym-1043455"></a>

## FDefaultsEditorSummoner::FDefaultsEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 147 · function

```
FDefaultsEditorSummoner::FDefaultsEditorSummoner(TSharedPtr<FBlueprintEditor> InHostingApp)
```

AST · строки 147–158

```
148 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::DefaultEditorID, InHostingApp) , EditingBlueprint(InHostingApp->GetBlueprintObj())
151 Записывает в TabLabel значение LOCTEXT("ClassDefaultsTabTitle", "Class Defaults")
152 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.BlueprintDefaults")
154 Записывает в bIsSingleton значение true
156 Записывает в ViewMenuDescription значение LOCTEXT("DefaultEditorView", "Defaults")
157 Записывает в ViewMenuTooltip значение LOCTEXT("DefaultEditorView_ToolTip", "Shows the default editor view")
```

<a id="sym-1043456"></a>

## FDefaultsEditorSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 160 · function

```
TSharedRef<SWidget> FDefaultsEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 160–188

```
162 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
164 Объявляет — TSharedRef<SWidget> Message = CreateOptionalDataOnlyMessage();
165 Объявляет — TSharedRef<SWidget> EditableWarning = CreateOptionalEditableWarning();
167 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0,0,0,1)) [ Message ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0,0,0,1)) [ EditableWarning ] + SVerticalBox::Slot() .FillHeight(1.0f) [ BlueprintEditorPtr->GetDefaultEditor() ]
```

<a id="sym-1043457"></a>

## FDefaultsEditorSummoner::CreateOptionalEditableWarning

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 190 · function

```
TSharedRef<SWidget> FDefaultsEditorSummoner::CreateOptionalEditableWarning() const
```

AST · строки 190–240

```
192 Объявляет — bool bHasUneditableBlueprintComponent = false;
193 Если (EditingBlueprint.IsValid())
195   Если (EditingBlueprint->GeneratedClass && FBlueprintEditorUtils::IsDataOnlyBlueprint(EditingBlueprint.Get()))
197     Если (AActor* Actor = Cast<AActor>(EditingBlueprint->GeneratedClass->GetDefaultObject()))
199       Перебор — for (UActorComponent* Component : Actor->GetComponents())
201         Если (Component && !Component->IsCreatedByConstructionScript())
203           Объявляет — UActorComponent* ComponentArchetype = Cast<UActorComponent>(Component->GetArchetype());
204           Если (ComponentArchetype && !ComponentArchetype->bEditableWhenInherited)
206             Записывает в bHasUneditableBlueprintComponent значение true
207             Выходит из ближайшего цикла или switch — break;
215 Объявляет — TSharedRef<SWidget> Message = SNullWidget::NullWidget;
216 Если (bHasUneditableBlueprintComponent)
218   Записывает в Message значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(LOCTEXT("BlueprintUneditableInheritedComponentWarning", "Some properties are not editable due to belonging to a Component flagged as not editable when inherited.")) ]
239 Возвращает Message
```

<a id="sym-1043458"></a>

## FDefaultsEditorSummoner::CreateOptionalDataOnlyMessage

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 242 · function

```
TSharedRef<SWidget> FDefaultsEditorSummoner::CreateOptionalDataOnlyMessage() const
```

AST · строки 242–273

```
244 Объявляет — TSharedRef<SWidget> Message = SNullWidget::NullWidget;
245 Если (EditingBlueprint.IsValid() && FBlueprintEditorUtils::IsDataOnlyBlueprint(EditingBlueprint.Get()))
247   Записывает в Message значение SNew(SBorder) .Padding(FMargin(5)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(LOCTEXT("DataOnlyMessage_Part1", "NOTE: This is a data only blueprint, so only the default values are shown.  It does not have any script or variables.  If you want to add some, ")) ] + SWrapBox::Slot() [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .OnNavigate(const_cast<FDefaultsEditorSummoner*>(this), &FDefaultsEditorSummoner::OnChangeBlueprintToNotDataOnly) .Text(LOCTEXT("FullEditor", "Open Full Blueprint Editor")) .ToolTipText(LOCTEXT("FullEditorToolTip", "This opens the blueprint in the full editor.")) ] ]
272 Возвращает Message
```

<a id="sym-1043459"></a>

## FDefaultsEditorSummoner::OnChangeBlueprintToNotDataOnly

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 275 · function

```
void FDefaultsEditorSummoner::OnChangeBlueprintToNotDataOnly()
```

AST · строки 275–291

```
277 Если (!GEditor || !EditingBlueprint.IsValid())
279   Завершает вызов без значения
282 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
283 Если (!AssetEditorSubsystem)
285   Завершает вызов без значения
288 Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(EditingBlueprint.Get())
289 Записывает в EditingBlueprint->bForceFullEditor значение true
290 Вызывает AssetEditorSubsystem->OpenEditorForAsset(EditingBlueprint.Get())
```

<a id="sym-1043460"></a>

## FConstructionScriptEditorSummoner::FConstructionScriptEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 293 · function

```
FConstructionScriptEditorSummoner::FConstructionScriptEditorSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 293–303

```
294 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::ConstructionScriptEditorID, InHostingApp)
296 Записывает в TabLabel значение LOCTEXT("ComponentsTabLabel", "Components")
297 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Components")
299 Записывает в bIsSingleton значение true
301 Записывает в ViewMenuDescription значение LOCTEXT("ComponentsView", "Components")
302 Записывает в ViewMenuTooltip значение LOCTEXT("ComponentsView_ToolTip", "Show the components view")
```

<a id="sym-1043461"></a>

## FConstructionScriptEditorSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 305 · function

```
TSharedRef<SWidget> FConstructionScriptEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 305–310

```
307 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
309 Возвращает BlueprintEditorPtr->GetSubobjectEditor().ToSharedRef()
```

<a id="sym-1043462"></a>

## FSCSViewportSummoner::FSCSViewportSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 312 · function

```
FSCSViewportSummoner::FSCSViewportSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 312–323

```
313 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::SCSViewportID, InHostingApp)
315 Записывает в TabLabel значение LOCTEXT("SCSViewportTabLabel", "Viewport")
316 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")
318 Записывает в bIsSingleton значение true
319 Записывает в TabRole значение ETabRole::DocumentTab
321 Записывает в ViewMenuDescription значение LOCTEXT("SCSViewportView", "Viewport")
322 Записывает в ViewMenuTooltip значение LOCTEXT("SCSViewportView_ToolTip", "Show the viewport view")
```

<a id="sym-1043463"></a>

## FSCSViewportSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 325 · function

```
TSharedRef<SWidget> FSCSViewportSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 325–345

```
327 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
329 Объявляет — TSharedPtr<SWidget> Result;
330 Если (BlueprintEditorPtr->CanAccessComponentsMode())
332   Записывает в Result значение BlueprintEditorPtr->GetSubobjectViewport()
335 Если (Result.IsValid())
337   Возвращает Result.ToSharedRef()
339 Иначе
341   Возвращает SNew(SErrorText) .BackgroundColor(FLinearColor::Transparent) .ErrorText(LOCTEXT("SCSViewportView_Unavailable", "Viewport is not available for this Blueprint."))
```

<a id="sym-1043464"></a>

## FSCSViewportSummoner::SpawnTab

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 347 · function

```
TSharedRef<SDockTab> FSCSViewportSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 347–355

```
349 Объявляет — TSharedRef<SDockTab> Tab = FWorkflowTabFactory::SpawnTab(Info);
351 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
352 Вызывает BlueprintEditorPtr->GetSubobjectViewport()->SetOwnerTab(Tab)
354 Возвращает Tab
```

<a id="sym-1043465"></a>

## FPaletteSummoner::FPaletteSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 357 · function

```
FPaletteSummoner::FPaletteSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 357–367

```
358 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::PaletteID, InHostingApp)
360 Записывает в TabLabel значение LOCTEXT("PaletteTabTitle", "Palette")
361 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette")
363 Записывает в bIsSingleton значение true
365 Записывает в ViewMenuDescription значение LOCTEXT("PaletteView", "Palette")
366 Записывает в ViewMenuTooltip значение LOCTEXT("PaletteView_ToolTip", "Show palette of all functions and variables")
```

<a id="sym-1043466"></a>

## FPaletteSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 369 · function

```
TSharedRef<SWidget> FPaletteSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 369–374

```
371 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
373 Возвращает BlueprintEditorPtr->GetPalette()
```

<a id="sym-1043467"></a>

## FBookmarksSummoner::FBookmarksSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 376 · function

```
FBookmarksSummoner::FBookmarksSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 376–386

```
377 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::BookmarksID, InHostingApp)
379 Записывает в TabLabel значение LOCTEXT("BookmarksTabTitle", "Bookmarks")
380 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Bookmarks")
382 Записывает в bIsSingleton значение true
384 Записывает в ViewMenuDescription значение LOCTEXT("BookmarksView", "Bookmarks")
385 Записывает в ViewMenuTooltip значение LOCTEXT("BookmarksView_ToolTip", "Show bookmarks associated with this Blueprint")
```

<a id="sym-1043468"></a>

## FBookmarksSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 388 · function

```
TSharedRef<SWidget> FBookmarksSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 388–393

```
390 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
392 Возвращает BlueprintEditorPtr->GetBookmarksWidget()
```

<a id="sym-1043469"></a>

## FMyBlueprintSummoner::FMyBlueprintSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 395 · function

```
FMyBlueprintSummoner::FMyBlueprintSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 395–405

```
396 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::MyBlueprintID, InHostingApp)
398 Записывает в TabLabel значение LOCTEXT("MyBlueprintTabLabel", "My Blueprint")
399 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.BlueprintCore")
401 Записывает в bIsSingleton значение true
403 Записывает в ViewMenuDescription значение LOCTEXT("MyBlueprintTabView", "My Blueprint")
404 Записывает в ViewMenuTooltip значение LOCTEXT("MyBlueprintTabView_ToolTip", "Show the my blueprint view")
```

<a id="sym-1043470"></a>

## FMyBlueprintSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 407 · function

```
TSharedRef<SWidget> FMyBlueprintSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 407–412

```
409 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
411 Возвращает BlueprintEditorPtr->GetMyBlueprintWidget().ToSharedRef()
```

<a id="sym-1043471"></a>

## FReplaceNodeReferencesSummoner::FReplaceNodeReferencesSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 414 · function

```
FReplaceNodeReferencesSummoner::FReplaceNodeReferencesSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 414–424

```
415 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::ReplaceNodeReferencesID, InHostingApp)
417 Записывает в TabLabel значение LOCTEXT("ReplaceNodeReferences", "Replace References")
418 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.BlueprintCore")
420 Записывает в bIsSingleton значение true
422 Записывает в ViewMenuDescription значение LOCTEXT("ReplaceNodeReferences", "Replace References")
423 Записывает в ViewMenuTooltip значение LOCTEXT("ReplaceNodeReferences_Tooltip", "Show Replace References")
```

<a id="sym-1043472"></a>

## FReplaceNodeReferencesSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 426 · function

```
TSharedRef<SWidget> FReplaceNodeReferencesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 426–431

```
428 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
430 Возвращает BlueprintEditorPtr->GetReplaceReferencesWidget().ToSharedRef()
```

<a id="sym-1043473"></a>

## FCompilerResultsSummoner::FCompilerResultsSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 433 · function

```
FCompilerResultsSummoner::FCompilerResultsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 433–443

```
434 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::CompilerResultsID, InHostingApp)
436 Записывает в TabLabel значение LOCTEXT("CompilerResultsTabTitle", "Compiler Results")
437 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.CompilerResults")
439 Записывает в bIsSingleton значение true
441 Записывает в ViewMenuDescription значение LOCTEXT("CompilerResultsView", "Compiler Results")
442 Записывает в ViewMenuTooltip значение LOCTEXT("CompilerResultsView_ToolTip", "Show compiler results of all functions and variables")
```

<a id="sym-1043474"></a>

## FCompilerResultsSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 445 · function

```
TSharedRef<SWidget> FCompilerResultsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 445–450

```
447 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
449 Возвращает BlueprintEditorPtr->GetCompilerResults()
```

<a id="sym-1043475"></a>

## FFindResultsSummoner::FFindResultsSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 452 · function

```
FFindResultsSummoner::FFindResultsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 452–462

```
453 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::FindResultsID, InHostingApp)
455 Записывает в TabLabel значение LOCTEXT("FindResultsTabTitle", "Find Results")
456 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults")
458 Записывает в bIsSingleton значение true
460 Записывает в ViewMenuDescription значение LOCTEXT("FindResultsView", "Find Results")
461 Записывает в ViewMenuTooltip значение LOCTEXT("FindResultsView_ToolTip", "Show find results for searching in this blueprint")
```

<a id="sym-1043476"></a>

## FFindResultsSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 464 · function

```
TSharedRef<SWidget> FFindResultsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 464–469

```
466 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
468 Возвращает BlueprintEditorPtr->GetFindResults()
```

<a id="sym-1043477"></a>

## FGraphTabHistory::EvokeHistory

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 471 · function

```
void FGraphTabHistory::EvokeHistory(TSharedPtr<FTabInfo> InTabInfo,bool bPrevTabMatches)
```

AST · строки 471–488

```
473 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
474 Записывает в SpawnInfo.Payload значение Payload
475 Записывает в SpawnInfo.TabInfo значение InTabInfo
477 Если (bPrevTabMatches)
479   Объявляет — TSharedPtr<SDockTab> DockTab = InTabInfo->GetTab().Pin();
480   Записывает в GraphEditor значение StaticCastSharedRef<SGraphEditor>(DockTab->GetContent())
482 Иначе
484   Объявляет — TSharedRef< SGraphEditor > GraphEditorRef = StaticCastSharedRef< SGraphEditor >(FactoryPtr.Pin()->CreateTabBody(SpawnInfo));
485   Записывает в GraphEditor значение GraphEditorRef
486   Вызывает FactoryPtr.Pin()->UpdateTab(InTabInfo->GetTab().Pin(), SpawnInfo, GraphEditorRef)
```

<a id="sym-1043478"></a>

## FGraphTabHistory::SaveHistory

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 490 · function

```
void FGraphTabHistory::SaveHistory()
```

AST · строки 490–498

```
492 Если (IsHistoryValid())
494   Вызывает check(GraphEditor.IsValid())
495   Вызывает GraphEditor.Pin()->GetViewLocation(SavedLocation, SavedZoomAmount)
496   Вызывает GraphEditor.Pin()->GetViewBookmark(SavedBookmarkId)
```

<a id="sym-1043479"></a>

## FGraphTabHistory::RestoreHistory

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.cpp, строка 500 · function

```
void FGraphTabHistory::RestoreHistory()
```

AST · строки 500–507

```
502 Если (IsHistoryValid())
504   Вызывает check(GraphEditor.IsValid())
505   Вызывает GraphEditor.Pin()->SetViewLocation(SavedLocation, SavedZoomAmount, SavedBookmarkId)
```

<a id="sym-1043480"></a>

## FLocalKismetCallbacks::GetObjectName

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 36 · function

```
FText FLocalKismetCallbacks::GetObjectName(UObject * Object)
```

AST · строки 36–39

```
38 Возвращает (Object != NULL) ? FText::FromString( Object->GetName() ) : LOCTEXT("UnknownObjectName", "UNKNOWN")
```

<a id="sym-1043481"></a>

## FLocalKismetCallbacks::GetGraphDisplayName

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 41 · function

```
FText FLocalKismetCallbacks::GetGraphDisplayName(const UEdGraph * Graph)
```

AST · строки 41–62

```
43 Если (Graph)
45   Если (const UEdGraphSchema* Schema = Graph->GetSchema())
47     Объявляет — FGraphDisplayInfo Info;
48     Вызывает Schema->GetGraphDisplayInformation(*Graph, /*out*/ Info)
50     Возвращает Info.DisplayName
52   Иначе
57     Возвращает FText::FromString(Graph->GetPathName())
61 Возвращает LOCTEXT("UnknownGraphName", "UNKNOWN")
```

<a id="sym-1043482"></a>

## FDefaultsEditorSummoner::FDefaultsEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 71 · prototype

```
FDefaultsEditorSummoner::FDefaultsEditorSummoner(TSharedPtr<class FBlueprintEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043455)

<a id="sym-1043483"></a>

## FDefaultsEditorSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 73 · prototype

```
TSharedRef<SWidget> FDefaultsEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043456)

<a id="sym-1043484"></a>

## FDefaultsEditorSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 75 · function

```
FText FDefaultsEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "DefaultsEditorTooltip", "The class defaults editor lets you set the default value for all variables in your Blueprint.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("DefaultsEditorTooltip", "The class defaults editor lets you set the default value for all variables in your Blueprint.")
```

<a id="sym-1043485"></a>

## FDefaultsEditorSummoner::CreateOptionalDataOnlyMessage

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 81 · prototype

```
TSharedRef<SWidget> FDefaultsEditorSummoner::CreateOptionalDataOnlyMessage() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043458)

<a id="sym-1043486"></a>

## FDefaultsEditorSummoner::CreateOptionalEditableWarning

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 82 · prototype

```
TSharedRef<SWidget> FDefaultsEditorSummoner::CreateOptionalEditableWarning() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043457)

<a id="sym-1043487"></a>

## FDefaultsEditorSummoner::OnChangeBlueprintToNotDataOnly

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 84 · prototype

```
void FDefaultsEditorSummoner::OnChangeBlueprintToNotDataOnly()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043459)

<a id="sym-1043488"></a>

## FGraphTabHistory::FGraphTabHistory

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 99 · function

```
FGraphTabHistory::FGraphTabHistory(TSharedPtr<FDocumentTabFactory> InFactory,TSharedPtr<FTabPayload> InPayload)
```

AST · строки 99–105

```
100 Инициализирует — : FGenericTabHistory(InFactory, InPayload) , SavedLocation(FVector2f::ZeroVector) , SavedZoomAmount(INDEX_NONE)
103 Пустое тело функции.
```

<a id="sym-1043489"></a>

## FGraphTabHistory::EvokeHistory

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 107 · prototype

```
void FGraphTabHistory::EvokeHistory(TSharedPtr<FTabInfo> InTabInfo,bool bPrevTabMatches)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043477)

<a id="sym-1043490"></a>

## FGraphTabHistory::SaveHistory

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 109 · prototype

```
void FGraphTabHistory::SaveHistory()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043478)

<a id="sym-1043491"></a>

## FGraphTabHistory::RestoreHistory

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 111 · prototype

```
void FGraphTabHistory::RestoreHistory()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043479)

<a id="sym-1043492"></a>

## FGraphEditorSummoner::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 130 · prototype

```
FGraphEditorSummoner::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1043493"></a>

## FGraphEditorSummoner::FGraphEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 132 · prototype

```
FGraphEditorSummoner::FGraphEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043445)

<a id="sym-1043494"></a>

## FGraphEditorSummoner::OnTabActivated

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 134 · prototype

```
void FGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043441)

<a id="sym-1043495"></a>

## FGraphEditorSummoner::OnTabBackgrounded

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 136 · prototype

```
void FGraphEditorSummoner::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043442)

<a id="sym-1043496"></a>

## FGraphEditorSummoner::OnTabRefreshed

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 138 · prototype

```
void FGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043443)

<a id="sym-1043497"></a>

## FGraphEditorSummoner::SaveState

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 140 · prototype

```
void FGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043444)

<a id="sym-1043498"></a>

## FGraphEditorSummoner::ConstructTabNameForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 143 · function

```
TAttribute<FText> FGraphEditorSummoner::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

AST · строки 143–146

```
145 Возвращает TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FLocalKismetCallbacks::GetGraphDisplayName, (const UEdGraph*)DocumentID))
```

<a id="sym-1043499"></a>

## FGraphEditorSummoner::CreateTabBodyForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 148 · prototype

```
TSharedRef<SWidget> FGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043446)

<a id="sym-1043500"></a>

## FGraphEditorSummoner::GetTabIconForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 150 · prototype

```
const FSlateBrush * FGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043447)

<a id="sym-1043501"></a>

## FGraphEditorSummoner::CreateTabHistoryNode

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 152 · prototype

```
TSharedRef<FGenericTabHistory> FGraphEditorSummoner::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043448)

<a id="sym-1043502"></a>

## FTimelineEditorSummoner::FTimelineEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 165 · prototype

```
FTimelineEditorSummoner::FTimelineEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditorPtr)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043450)

<a id="sym-1043503"></a>

## FTimelineEditorSummoner::ConstructTabNameForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 167 · prototype

```
TAttribute<FText> FTimelineEditorSummoner::ConstructTabNameForObject(UTimelineTemplate * DocumentID) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043454)

<a id="sym-1043504"></a>

## FTimelineEditorSummoner::CreateTabBodyForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 169 · prototype

```
TSharedRef<SWidget> FTimelineEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UTimelineTemplate * DocumentID) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043451)

<a id="sym-1043505"></a>

## FTimelineEditorSummoner::GetTabIconForObject

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 171 · prototype

```
const FSlateBrush * FTimelineEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UTimelineTemplate * DocumentID) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043452)

<a id="sym-1043506"></a>

## FTimelineEditorSummoner::SaveState

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 173 · prototype

```
void FTimelineEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043453)

<a id="sym-1043507"></a>

## FTimelineEditorSummoner::OnTabRefreshed

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 180 · prototype

```
void FTimelineEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043449)

<a id="sym-1043508"></a>

## FTimelineEditorSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 182 · function

```
FText FTimelineEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "TimelineEditorTooltip", "The Timeline editor lets you add tracks and visually keyframe values over time, to be used inside a Blueprint graph.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает LOCTEXT("TimelineEditorTooltip", "The Timeline editor lets you add tracks and visually keyframe values over time, to be used inside a Blueprint graph.")
```

<a id="sym-1043509"></a>

## FConstructionScriptEditorSummoner::FConstructionScriptEditorSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 197 · prototype

```
FConstructionScriptEditorSummoner::FConstructionScriptEditorSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043460)

<a id="sym-1043510"></a>

## FConstructionScriptEditorSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 199 · prototype

```
TSharedRef<SWidget> FConstructionScriptEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043461)

<a id="sym-1043511"></a>

## FConstructionScriptEditorSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 201 · function

```
FText FConstructionScriptEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "ComponentsTabTooltip", "The Components tab is for easily adding, selecting and attaching Components within your Blueprint.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает LOCTEXT("ComponentsTabTooltip", "The Components tab is for easily adding, selecting and attaching Components within your Blueprint.")
```

<a id="sym-1043512"></a>

## FSCSViewportSummoner::FSCSViewportSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 213 · prototype

```
FSCSViewportSummoner::FSCSViewportSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043462)

<a id="sym-1043513"></a>

## FSCSViewportSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 215 · prototype

```
TSharedRef<SWidget> FSCSViewportSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043463)

<a id="sym-1043514"></a>

## FSCSViewportSummoner::SpawnTab

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 216 · prototype

```
TSharedRef<SDockTab> FSCSViewportSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043464)

<a id="sym-1043515"></a>

## FPaletteSummoner::FPaletteSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 225 · prototype

```
FPaletteSummoner::FPaletteSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043465)

<a id="sym-1043516"></a>

## FPaletteSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 227 · prototype

```
TSharedRef<SWidget> FPaletteSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043466)

<a id="sym-1043517"></a>

## FPaletteSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 229 · function

```
FText FPaletteSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 229–232

```
231 Возвращает LOCTEXT("PaletteTooltip", "The Palette tab provides access to _all_ nodes that can be placed (functions, variables, events etc).")
```

<a id="sym-1043518"></a>

## FBookmarksSummoner::FBookmarksSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 241 · prototype

```
FBookmarksSummoner::FBookmarksSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043467)

<a id="sym-1043519"></a>

## FBookmarksSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 243 · prototype

```
TSharedRef<SWidget> FBookmarksSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043468)

<a id="sym-1043520"></a>

## FBookmarksSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 245 · function

```
FText FBookmarksSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "BookmarksTooltip", "The Bookmarks tab allows you to create, edit and select bookmarks associated with this Blueprint.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает LOCTEXT("BookmarksTooltip", "The Bookmarks tab allows you to create, edit and select bookmarks associated with this Blueprint.")
```

<a id="sym-1043521"></a>

## FMyBlueprintSummoner::FMyBlueprintSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 257 · prototype

```
FMyBlueprintSummoner::FMyBlueprintSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043469)

<a id="sym-1043522"></a>

## FMyBlueprintSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 259 · prototype

```
TSharedRef<SWidget> FMyBlueprintSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043470)

<a id="sym-1043523"></a>

## FMyBlueprintSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 261 · function

```
FText FMyBlueprintSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 261–264

```
263 Возвращает LOCTEXT("MyBlueprintTooltip", "The MyBlueprint tab shows you elements that belong to _this_ Blueprint (variables, graphs etc.)")
```

<a id="sym-1043524"></a>

## FReplaceNodeReferencesSummoner::FReplaceNodeReferencesSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 273 · prototype

```
FReplaceNodeReferencesSummoner::FReplaceNodeReferencesSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043471)

<a id="sym-1043525"></a>

## FReplaceNodeReferencesSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 275 · prototype

```
TSharedRef<SWidget> FReplaceNodeReferencesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043472)

<a id="sym-1043526"></a>

## FReplaceNodeReferencesSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 277 · function

```
FText FReplaceNodeReferencesSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "ReplaceNodeReferencesTooltip", "Allows the user to replace node references in all Blueprint graphs with another node reference.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает LOCTEXT("ReplaceNodeReferencesTooltip", "Allows the user to replace node references in all Blueprint graphs with another node reference.")
```

<a id="sym-1043527"></a>

## FFindResultsSummoner::FFindResultsSummoner

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 289 · prototype

```
FFindResultsSummoner::FFindResultsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043475)

<a id="sym-1043528"></a>

## FFindResultsSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 291 · prototype

```
TSharedRef<SWidget> FFindResultsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043476)

<a id="sym-1043529"></a>

## FFindResultsSummoner::GetTabToolTipText

Source/Editor/Kismet/Private/BlueprintEditorTabFactories.h, строка 293 · function

```
FText FFindResultsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 293–296

```
295 Возвращает LOCTEXT("FindResultsTooltip", "The find results tab shows results of searching this Blueprint (or all Blueprints).")
```

<a id="sym-1043530"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogViewportBlueprintMenu,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1043531"></a>

## EditKismetCodeFor

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 56 · function

```
void EditKismetCodeFor(TWeakObjectPtr<UBlueprint> BlueprintRef)
```

AST · строки 56–69

```
59 Если (UBlueprint* Blueprint = BlueprintRef.Get())
63   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset( Blueprint )
65 Иначе
67   Вызывает UE_LOGF(LogViewportBlueprintMenu, Warning, "Failed to find blueprint")
```

<a id="sym-1043532"></a>

## FillEditCodeMenu

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 76 · function

```
void FillEditCodeMenu(class FMenuBuilder & MenuBuilder,TArray<FMenuBlueprintClass> Classes)
```

AST · строки 76–93

```
78 Цикл — for( int32 CurClassIndex = 0; CurClassIndex < Classes.Num(); ++CurClassIndex )
80   Объявляет — FMenuBlueprintClass& CurClass = Classes[ CurClassIndex ];
82   Объявляет — FText LabelName = FText::FromString( CurClass.Name );
84   Объявляет — const FText ToolTipName = LOCTEXT("EditCodeMenu_ClassToolTip", "Opens this Blueprint in the Blueprint Editor");
86   Объявляет — FUIAction UIAction;
87   Вызывает UIAction.ExecuteAction.BindStatic( &EditKismetCodeFor, CurClass.Blueprint )
91   Вызывает MenuBuilder.AddMenuEntry( LabelName, ToolTipName, FSlateIcon(), UIAction )
```

<a id="sym-1043533"></a>

## RecompileOutOfDateKismetForSelection

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 98 · function

```
void RecompileOutOfDateKismetForSelection()
```

AST · строки 98–123

```
100 Объявляет — int32 BlueprintFailures = 0;
103 Объявляет — FSelectionIterator SelectedActorItr( GEditor->GetSelectedActorIterator() );
104 Цикл — for ( ; SelectedActorItr; ++SelectedActorItr)
106   Объявляет — AActor* CurrentActor = Cast<AActor>(*SelectedActorItr);
108   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(CurrentActor->GetClass()->ClassGeneratedBy);
109   Если ((Blueprint != NULL) && (!Blueprint->IsUpToDate()))
111     Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
112     Если (Blueprint->Status == BS_Error)
114       Операция — ++BlueprintFailures
119 Если (BlueprintFailures)
121   Вызывает UE_LOGF(LogViewportBlueprintMenu, Warning, "%d blueprints failed to be recompiled", BlueprintFailures)
```

<a id="sym-1043534"></a>

## GatherBlueprintsForActors

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 128 · function

```
void GatherBlueprintsForActors(TArray<AActor * > & Actors,TArray<FMenuBlueprintClass> & Classes)
```

AST · строки 128–184

```
130 Операция — struct Local { static void AddBlueprint( TArray< FMenuBlueprintClass >& InClasses, const FString& ClassName, UBlueprint* Blueprint = NULL ) { check( !ClassName.IsEmpty() ); // Check to see if we already have this class name in our list FMenuBlueprintClass* FoundClass = NULL; for( int32 CurClassIndex = 0; CurClassIndex < InClasses.Num(); ++CurClassIndex ) { FMenuBlueprintClass& CurClass = InClasses[ CurClassIndex ]; if( CurClass.Name == ClassName ) { FoundClass = &CurClass; break; } } // Add a new class to our list if we need to if( FoundClass == NULL ) { FoundClass = new( InClasses ) FMenuBlueprintClass(); FoundClass->Name = ClassName; FoundClass->Blueprint = Blueprint; } else { check(FoundClass->Blueprint.Get() == Blueprint); } } }
163 Цикл — for( TArray< AActor* >::TIterator It( Actors ); It; ++It )
165   Объявляет — AActor* Actor = static_cast<AActor*>( *It );
166   Вызывает checkSlow( Actor->IsA(AActor::StaticClass()) )
169   Объявляет — UClass* ActorClass = Actor->GetClass();
170   Вызывает check( ActorClass != NULL )
173   Цикл — for( UClass* CurClass = ActorClass; CurClass != NULL; CurClass = CurClass->GetSuperClass() )
175     Если (UBlueprint* Blueprint = Cast<UBlueprint>(CurClass->ClassGeneratedBy))
180       Вызывает Local::AddBlueprint( Classes, CurClass->GetName(), Blueprint )
```

<a id="sym-1043535"></a>

## GatherBlueprintsForActors::Local::AddBlueprint

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 132 · function

```
void GatherBlueprintsForActors::Local::AddBlueprint(TArray<FMenuBlueprintClass> & InClasses,const FString & ClassName,UBlueprint * Blueprint=NULL)
```

AST · строки 132–159

```
134 Вызывает check( !ClassName.IsEmpty() )
137 Объявляет — FMenuBlueprintClass* FoundClass = NULL;
138 Цикл — for( int32 CurClassIndex = 0; CurClassIndex < InClasses.Num(); ++CurClassIndex )
140   Объявляет — FMenuBlueprintClass& CurClass = InClasses[ CurClassIndex ];
141   Если ( CurClass.Name == ClassName )
143     Записывает в FoundClass значение &CurClass
144     Выходит из ближайшего цикла или switch — break;
149 Если ( FoundClass == NULL )
151   Записывает в FoundClass значение new( InClasses ) FMenuBlueprintClass()
152   Записывает в FoundClass->Name значение ClassName
153   Записывает в FoundClass->Blueprint значение Blueprint
155 Иначе
157   Вызывает check(FoundClass->Blueprint.Get() == Blueprint)
```

<a id="sym-1043536"></a>

## FillBlueprintOptions

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 189 · function

```
void FillBlueprintOptions(FMenuBuilder & MenuBuilder,TArray<AActor * > SelectedActors)
```

AST · строки 189–283

```
192 Объявляет — TArray< FMenuBlueprintClass > BlueprintClasses;
193 Вызывает GatherBlueprintsForActors( SelectedActors, BlueprintClasses )
195 Вызывает MenuBuilder.BeginSection("ActorBlueprint", LOCTEXT("BlueprintsHeading", "Blueprints") )
199 Объявляет — int NumBlueprintableActors = 0;
200 Объявляет — bool IsBlueprintBased = BlueprintClasses.Num() > 1;
202 Если (!BlueprintClasses.Num())
204   Цикл — for(auto It(SelectedActors.CreateIterator());It;++It)
206     Объявляет — AActor* Actor = *It;
207     Если ( FKismetEditorUtilities::CanCreateBlueprintOfClass(Actor->GetClass()))
209       Операция — NumBlueprintableActors++
214 Объявляет — const bool bCanHarvestComponentsForBlueprint = (!IsBlueprintBased && (NumBlueprintableActors > 0));
216 Если (bCanHarvestComponentsForBlueprint)
218   Объявляет — AActor* ActorOverride = nullptr;
219   Объявляет — FUIAction CreateBlueprintAction( FExecuteAction::CreateStatic( &FCreateBlueprintFromActorDialog::OpenDialog, ECreateBlueprintFromActorMode::Harvest, ActorOverride, true ) );
220   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CreateBlueprint", "Create Blueprint..."), LOCTEXT("CreateBlueprint_Tooltip", "Harvest Components from Selected Actors and create Blueprint"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.HarvestBlueprintFromActors"), CreateBlueprintAction)
225 Если ( BlueprintClasses.Num() > 0 )
228   Объявляет — UBlueprint* FirstBlueprint = BlueprintClasses[0].Blueprint.Get();
231   Объявляет — bool bAllAreSameType = true;
232   Объявляет — bool bAreAnyNotUpToDate = false;
233   Цикл — for (int32 ClassIndex = 0; ClassIndex < BlueprintClasses.Num(); ++ClassIndex)
235     Объявляет — UBlueprint* CurrentBlueprint = BlueprintClasses[ClassIndex].Blueprint.Get();
237     Записывает в bAllAreSameType значение bAllAreSameType && (CurrentBlueprint == FirstBlueprint)
239     Если (CurrentBlueprint != NULL)
241       Обновляет bAreAnyNotUpToDate операцией |= с !CurrentBlueprint->IsUpToDate()
246   Если (bAllAreSameType && (FirstBlueprint != NULL))
249     Объявляет — FUIAction UIAction;
250     Вызывает UIAction.ExecuteAction.BindStatic( &EditKismetCodeFor, /*Blueprint=*/ MakeWeakObjectPtr(FirstBlueprint) )
254     Объявляет — const FText Label = LOCTEXT("EditBlueprint", "Edit Blueprint");
255     Объявляет — const FText Description = FText::Format( LOCTEXT("EditBlueprint_ToolTip", "Opens {0} in the Blueprint editor"), FText::FromString( FirstBlueprint->GetName() ) );
257     Вызывает MenuBuilder.AddMenuEntry( Label, Description, FSlateIcon(), UIAction )
259   Иначе
262     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EditBlueprintSubMenu", "Edit Blueprint"), LOCTEXT("EditBlueprintSubMenu_ToolTip", "Shows Blueprints that can be opened for editing"), FNewMenuDelegate::CreateStatic( &FillEditCodeMenu, BlueprintClasses ) )
269   Если (bAreAnyNotUpToDate)
272     Объявляет — FUIAction UIAction;
273     Вызывает UIAction.ExecuteAction.BindStatic(&RecompileOutOfDateKismetForSelection)
275     Объявляет — const FText Label = LOCTEXT("CompileOutOfDateBPs", "Compile Out-of-Date Blueprints");
276     Объявляет — const FText Description = LOCTEXT("CompileOutOfDateBPs_ToolTip", "Compiles out-of-date blueprints for selected actors");
278     Вызывает MenuBuilder.AddMenuEntry( Label, Description, FSlateIcon(), UIAction )
282 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1043537"></a>

## ExtendLevelViewportContextMenuForBlueprints

Source/Editor/Kismet/Private/BlueprintEditorViewportContextMenuExtender.cpp, строка 288 · function

```
TSharedRef<FExtender> ExtendLevelViewportContextMenuForBlueprints(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

AST · строки 288–296

```
290 Объявляет — TSharedPtr<FExtender> Extender = MakeShareable(new FExtender);
292 Вызывает Extender->AddMenuExtension("LevelViewportEdit", EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateStatic(&FillBlueprintOptions, SelectedActors))
295 Возвращает Extender.ToSharedRef()
```

<a id="sym-1043538"></a>

## FBlueprintManagedListDetails::GenerateHeaderRowContent

Source/Editor/Kismet/Private/BlueprintManagedListDetails.cpp, строка 25 · function

```
void FBlueprintManagedListDetails::GenerateHeaderRowContent(FDetailWidgetRow & HeaderRow)
```

AST · строки 25–58

```
27 Объявляет — TSharedPtr<SWidget> AddItemWidget = MakeAddItemWidget();
28 Если (!AddItemWidget.IsValid())
30   Записывает в AddItemWidget значение SNullWidget::NullWidget
33 Вызывает HeaderRow .NameContent() [ SNew(STextBlock) .Text(DisplayOptions.TitleText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(DisplayOptions.TitleTooltipText) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ AddItemWidget.ToSharedRef() ] ] .FilterString( DisplayOptions.TitleText ) .EditCondition( DisplayOptions.EditCondition, FOnBooleanValueChanged() )
```

<a id="sym-1043539"></a>

## FBlueprintManagedListDetails::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintManagedListDetails.cpp, строка 61 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlueprintManagedListDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 61–159

```
63 Объявляет — TArray<FManagedListItem> Items;
64 Вызывает GetManagedListItems(Items)
66 Вызывает Algo::Sort(Items, [](const FManagedListItem& ItemA, const FManagedListItem& ItemB) { return ItemA.ItemName.Compare(ItemB.ItemName) < 0; })
71 Если (Items.Num() > 0)
73   Перебор — for (const FManagedListItem& Item : Items)
75     Объявляет — TSharedPtr<SHorizontalBox> Box;
76     Вызывает ChildrenBuilder.AddCustomRow(FText::GetEmpty()) [ SAssignNew(Box, SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item.DisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .FilterString( Item.DisplayName ) .EditCondition( DisplayOptions.EditCondition, FOnBooleanValueChanged() ) .PropertyHandleList(Item.PropertyHandles)
97     Если (Item.AssetPtr.IsValid())
99       Объявляет — TSharedRef<SWidget> BrowseButton = PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateLambda([this, AssetPtr = Item.AssetPtr]() -> void { if (AssetPtr.IsValid()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetPtr.Get()); } }));
107       Вызывает BrowseButton->SetToolTipText(DisplayOptions.BrowseButtonToolTipText)
109       Операция — Box->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ BrowseButton ]
119     Если (Item.bIsRemovable)
121       Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateLambda([this, Item]() -> void { OnRemoveItem(Item); }));
126       Вызывает RemoveButton->SetToolTipText(DisplayOptions.RemoveButtonToolTipText)
128       Операция — Box->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ RemoveButton ]
139 Иначе
141   Вызывает ChildrenBuilder.AddCustomRow(FText::GetEmpty()) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(DisplayOptions.NoItemsLabelText) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ] ] .FilterString( DisplayOptions.NoItemsLabelText ) .EditCondition( DisplayOptions.EditCondition, FOnBooleanValueChanged() )
```

<a id="sym-1043540"></a>

## FBlueprintManagedListDetails::GenerateChildContent::__anon076197360102

Source/Editor/Kismet/Private/BlueprintManagedListDetails.cpp, строка 67 · function

```
FBlueprintManagedListDetails::GenerateChildContent::__anon076197360102(const FManagedListItem& ItemA, const FManagedListItem& ItemB)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Возвращает ItemA.ItemName.Compare(ItemB.ItemName) < 0
```

<a id="sym-1043541"></a>

## FBlueprintManagedListDetails::GenerateChildContent::__anon076197360202

Source/Editor/Kismet/Private/BlueprintManagedListDetails.cpp, строка 100 · function

```
void FBlueprintManagedListDetails::GenerateChildContent::__anon076197360202()
```

Лямбда AST · строки 100–105

```
99 Захват лямбды — [this, AssetPtr = Item.AssetPtr]
101 Если (AssetPtr.IsValid())
103   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetPtr.Get())
```

<a id="sym-1043542"></a>

## FBlueprintManagedListDetails::GenerateChildContent::__anon076197360302

Source/Editor/Kismet/Private/BlueprintManagedListDetails.cpp, строка 122 · function

```
void FBlueprintManagedListDetails::GenerateChildContent::__anon076197360302()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this, Item]
123 Вызывает OnRemoveItem(Item)
```

<a id="sym-1043543"></a>

## FBlueprintManagedListDetails::RegenerateChildContent

Source/Editor/Kismet/Private/BlueprintManagedListDetails.cpp, строка 162 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlueprintManagedListDetails::RegenerateChildContent()
```

Передаёт управление RegenerateChildrenDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает RegenerateChildrenDelegate.ExecuteIfBound()
```

<a id="sym-1043544"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 51 · function

```
void FBlueprintMemberReferenceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 51–382

```
53 Если (IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
55   Объявляет — UBlueprint* Blueprint = MyBlueprint.IsValid() ? MyBlueprint.Pin()->GetBlueprintObj() : nullptr;
56   Если (Blueprint == nullptr)
59     Объявляет — TArray<UObject*> OuterObjects;
60     Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
61     Если (OuterObjects.Num() > 0)
63       Если (UK2Node* Node = Cast<UK2Node>(OuterObjects[0]))
65         Записывает в Blueprint значение Node->HasValidBlueprint() ? Node->GetBlueprint() : nullptr
70   Если (Blueprint == nullptr)
72     Завершает вызов без значения
75   Объявляет — const bool bAllowOnlyVisibleProperties = InStructPropertyHandle->HasMetaData("AllowOnlyVisibleProperties");
76   Объявляет — const bool bFunctionReference = InStructPropertyHandle->HasMetaData("FunctionReference");
77   Объявляет — const bool bPropertyReference = InStructPropertyHandle->HasMetaData("PropertyReference");
78   Если (!bPropertyReference && !bFunctionReference)
81     Завершает вызов без значения
84   Объявляет — const bool bAllowFunctionLibraryReferences = InStructPropertyHandle->HasMetaData("AllowFunctionLibraries");
87   Объявляет — const FString& PrototypeFunctionName = InStructPropertyHandle->GetMetaData("PrototypeFunction");
88   Объявляет — UFunction* PrototypeFunction = PrototypeFunctionName.IsEmpty() ? nullptr : FindObject<UFunction>(nullptr, *PrototypeFunctionName);
90   Объявляет — FString DefaultBindingName = InStructPropertyHandle->HasMetaData("DefaultBindingName") ? InStructPropertyHandle->GetMetaData("DefaultBindingName") : TEXT("NewFunction");
93   Вызывает DefaultBindingName.RemoveFromStart(TEXT("On"))
95   Объявляет — auto OnGenerateBindingName = [DefaultBindingName]() -> FString { return DefaultBindingName; };
100   Объявляет — auto OnCanBindProperty = [bPropertyReference, bAllowOnlyVisibleProperties](FProperty* InPropertyOnCanBindProperty, TConstArrayView<FBindingChainElement> InBindingChain) { if (bPropertyReference) { if (bAllowOnlyVisibleProperties && InPropertyOnCanBindProperty) { return InPropertyOnCanBindProperty->HasAnyPropertyFlags(CPF_Edit) && (!InPropertyOnCanBindProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPrivate | CPF_NativeAccessSpecifierProtected) || InPropertyOnCanBindProperty->GetBoolMetaData(FBlueprintMetadata::MD_AllowPrivateAccess)); } return true; } return false; };
115   Объявляет — auto OnGoToBinding = [InStructPropertyHandle, Blueprint](FName InPropertyName) { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); UFunction* Function = MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass); if(Function) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint); if(IBlueprintEditor* BlueprintEditor = static_cast<IBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, true))) { BlueprintEditor->JumpToHyperlink(Function, false); return true; } } } return false; };
139   Объявляет — auto OnCanGotoBinding = [InStructPropertyHandle, Blueprint](FName InPropertyName) { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { check(StructData); const FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); // Only support to go to functions for now. const bool bHasValidFunction = MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass) != nullptr; return bHasValidFunction; } return false; };
156   Объявляет — auto OnCanBindFunction = [PrototypeFunction, bFunctionReference](UFunction* InFunction) { if (PrototypeFunction != nullptr && bFunctionReference) { return PrototypeFunction->IsSignatureCompatibleWith(InFunction) && FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(PrototypeFunction) == FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(InFunction); } return false; };
168   Объявляет — auto OnAddBinding = [InStructPropertyHandle, Blueprint](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { InStructPropertyHandle->NotifyPreChange(); check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); if (UFunction* Function = InBindingChain[0].Field.Get<UFunction>()) { UClass* OwnerClass = Function ? Function->GetOwnerClass() : nullptr; bool bSelfContext = false; if(OwnerClass != nullptr) { bSelfContext = (Blueprint->GeneratedClass != nullptr && Blueprint->GeneratedClass->IsChildOf(OwnerClass)) || (Blueprint->SkeletonGeneratedClass != nullptr && Blueprint->SkeletonGeneratedClass->IsChildOf(OwnerClass)); } MemberReference->SetFromField<UFunction>(Function, bSelfContext); } else if (const FProperty* Property = InBindingChain[0].Field.Get<FProperty>()) { UClass* OwnerClass = Property ? Property->GetOwnerClass() : nullptr; bool bSelfContext = false; if(OwnerClass != nullptr) { bSelfContext = (Blueprint->GeneratedClass != nullptr && Blueprint->GeneratedClass->IsChildOf(OwnerClass)) || (Blueprint->SkeletonGeneratedClass != nullptr && Blueprint->SkeletonGeneratedClass->IsChildOf(OwnerClass)); } MemberReference->SetFromField<FProperty>(Property, bSelfContext); } InStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); } };
206   Объявляет — auto OnRemoveBinding = [InStructPropertyHandle](FName InPropertyName) { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { InStructPropertyHandle->NotifyPreChange(); check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); *MemberReference = FMemberReference(); InStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); } };
222   Объявляет — auto CanRemoveBinding = [InStructPropertyHandle](FName InPropertyName) { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); return MemberReference->GetMemberName() != NAME_None; } return false; };
236   Объявляет — auto OnNewFunctionBindingCreated = [PrototypeFunction](UEdGraph* InFunctionGraph, UFunction* InFunction) { // Ensure newly created function is thread safe if(PrototypeFunction && FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(PrototypeFunction)) { TArray<UK2Node_FunctionEntry*> EntryNodes; InFunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes); if(EntryNodes.Num() > 0) { EntryNodes[0]->MetaData.bThreadSafe = true; } } };
250   Объявляет — auto CurrentBindingText = [Blueprint, InStructPropertyHandle]() { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); if (UFunction* Function = MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass)) { return FText::FromName(Function->GetFName()); } else if (const FProperty* Property = MemberReference->ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass)) { return FText::FromName(Property->GetFName()); } return FText::FromName(MemberReference->GetMemberName()); } else if(Result == FPropertyAccess::MultipleValues) { return LOCTEXT("MultipleValues", "Multiple Values"); } return FText::GetEmpty(); };
277   Объявляет — auto CurrentBindingToolTipText = [InStructPropertyHandle]() { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); return FText::FromName(MemberReference->GetMemberName()); } else if(Result == FPropertyAccess::MultipleValues) { return LOCTEXT("MultipleValues", "Multiple Values"); } return FText::GetEmpty(); };
295   Объявляет — auto CurrentBindingImage = [Blueprint, InStructPropertyHandle]() -> const FSlateBrush* { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); if (MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass)) { return FAppStyle::GetBrush("GraphEditor.Function_16x"); } else if (MemberReference->ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass)) { return FAppStyle::GetBrush("Kismet.Tabs.Variables"); } } return nullptr; };
316   Объявляет — auto CurrentBindingColor = [Blueprint, InStructPropertyHandle]() -> FLinearColor { void* StructData = nullptr; const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { check(StructData); FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData); if (MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass)) { return FAppStyle::GetSlateColor("Colors.Foreground").GetSpecifiedColor(); } else if (const FProperty* Property = MemberReference->ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass)) { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); check(Schema); FEdGraphPinType PinType; Schema->ConvertPropertyToPinType(Property, PinType); return Schema->GetPinTypeColor(PinType); } } return FAppStyle::GetSlateColor("Colors.Foreground").GetSpecifiedColor(); };
341   Объявляет — FPropertyBindingWidgetArgs Args;
342   Записывает в Args.BindableSignature значение PrototypeFunction
343   Записывает в Args.OnGenerateBindingName значение FOnGenerateBindingName::CreateLambda(OnGenerateBindingName)
344   Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda(OnCanBindProperty)
345   Записывает в Args.OnGotoBinding значение FOnGotoBinding::CreateLambda(OnGoToBinding)
346   Записывает в Args.OnCanGotoBinding значение FOnCanGotoBinding::CreateLambda(OnCanGotoBinding)
347   Записывает в Args.OnCanBindFunction значение FOnCanBindFunction::CreateLambda(OnCanBindFunction)
348   Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass){ return true; })
349   Записывает в Args.OnAddBinding значение FOnAddBinding::CreateLambda(OnAddBinding)
350   Записывает в Args.OnRemoveBinding значение FOnRemoveBinding::CreateLambda(OnRemoveBinding)
351   Записывает в Args.OnCanRemoveBinding значение FOnCanRemoveBinding::CreateLambda(CanRemoveBinding)
352   Записывает в Args.OnNewFunctionBindingCreated значение FOnNewFunctionBindingCreated::CreateLambda(OnNewFunctionBindingCreated)
353   Записывает в Args.CurrentBindingText значение MakeAttributeLambda(CurrentBindingText)
354   Записывает в Args.CurrentBindingToolTipText значение MakeAttributeLambda(CurrentBindingToolTipText)
355   Записывает в Args.CurrentBindingImage значение MakeAttributeLambda(CurrentBindingImage)
356   Записывает в Args.CurrentBindingColor значение MakeAttributeLambda(CurrentBindingColor)
357   Записывает в Args.bGeneratePureBindings значение bPropertyReference
358   Записывает в Args.bAllowFunctionBindings значение bFunctionReference
359   Записывает в Args.bAllowFunctionLibraryBindings значение bAllowFunctionLibraryReferences
360   Записывает в Args.bAllowPropertyBindings значение bPropertyReference
361   Записывает в Args.bAllowNewBindings значение bFunctionReference
362   Записывает в Args.bAllowArrayElementBindings значение false
363   Записывает в Args.bAllowUObjectFunctions значение false
364   Записывает в Args.bAllowStructFunctions значение false
365   Записывает в Args.bAllowStructMemberBindings значение false
367   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
368   Операция — InHeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .MaxDesiredWidth(200.0f) [ PropertyAccessEditor.MakePropertyBindingWidget(Blueprint, Args) ] ]
```

<a id="sym-1043545"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870102

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 96 · function

```
FString FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870102()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [DefaultBindingName]
97 Возвращает DefaultBindingName
```

<a id="sym-1043546"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870202

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 101 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870202(FProperty* InPropertyOnCanBindProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 101–113

```
100 Захват лямбды — [bPropertyReference, bAllowOnlyVisibleProperties]
102 Если (bPropertyReference)
104   Если (bAllowOnlyVisibleProperties && InPropertyOnCanBindProperty)
106     Возвращает InPropertyOnCanBindProperty->HasAnyPropertyFlags(CPF_Edit) && (!InPropertyOnCanBindProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPrivate | CPF_NativeAccessSpecifierProtected) || InPropertyOnCanBindProperty->GetBoolMetaData(FBlueprintMetadata::MD_AllowPrivateAccess))
110   Возвращает true
112 Возвращает false
```

<a id="sym-1043547"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870302

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 116 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870302(FName InPropertyName)
```

Лямбда AST · строки 116–137

```
115 Захват лямбды — [InStructPropertyHandle, Blueprint]
117 Объявляет — void* StructData = nullptr;
118 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
119 Если (Result == FPropertyAccess::Success)
121   Вызывает check(StructData)
122   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
123   Объявляет — UFunction* Function = MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass);
124   Если (Function)
126     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
128     Если (IBlueprintEditor* BlueprintEditor = static_cast<IBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, true)))
130       Вызывает BlueprintEditor->JumpToHyperlink(Function, false)
131       Возвращает true
136 Возвращает false
```

<a id="sym-1043548"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870402

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 140 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870402(FName InPropertyName)
```

Лямбда AST · строки 140–154

```
139 Захват лямбды — [InStructPropertyHandle, Blueprint]
141 Объявляет — void* StructData = nullptr;
142 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
143 Если (Result == FPropertyAccess::Success)
145   Вызывает check(StructData)
146   Объявляет — const FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
148   Объявляет — const bool bHasValidFunction = MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass) != nullptr;
150   Возвращает bHasValidFunction
153 Возвращает false
```

<a id="sym-1043549"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870502

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 157 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870502(UFunction* InFunction)
```

Лямбда AST · строки 157–166

```
156 Захват лямбды — [PrototypeFunction, bFunctionReference]
158 Если (PrototypeFunction != nullptr && bFunctionReference)
161   Возвращает PrototypeFunction->IsSignatureCompatibleWith(InFunction) && FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(PrototypeFunction) == FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(InFunction)
165 Возвращает false
```

<a id="sym-1043550"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870602

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 169 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870602(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 169–204

```
168 Захват лямбды — [InStructPropertyHandle, Blueprint]
170 Объявляет — void* StructData = nullptr;
171 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
172 Если (Result == FPropertyAccess::Success)
174   Вызывает InStructPropertyHandle->NotifyPreChange()
176   Вызывает check(StructData)
177   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
179   Если (UFunction* Function = InBindingChain[0].Field.Get<UFunction>())
181     Объявляет — UClass* OwnerClass = Function ? Function->GetOwnerClass() : nullptr;
182     Объявляет — bool bSelfContext = false;
183     Если (OwnerClass != nullptr)
185       Записывает в bSelfContext значение (Blueprint->GeneratedClass != nullptr && Blueprint->GeneratedClass->IsChildOf(OwnerClass)) || (Blueprint->SkeletonGeneratedClass != nullptr && Blueprint->SkeletonGeneratedClass->IsChildOf(OwnerClass))
188     Вызывает MemberReference->SetFromField<UFunction>(Function, bSelfContext)
190   Иначе
190     Если (const FProperty* Property = InBindingChain[0].Field.Get<FProperty>())
192       Объявляет — UClass* OwnerClass = Property ? Property->GetOwnerClass() : nullptr;
193       Объявляет — bool bSelfContext = false;
194       Если (OwnerClass != nullptr)
196         Записывает в bSelfContext значение (Blueprint->GeneratedClass != nullptr && Blueprint->GeneratedClass->IsChildOf(OwnerClass)) || (Blueprint->SkeletonGeneratedClass != nullptr && Blueprint->SkeletonGeneratedClass->IsChildOf(OwnerClass))
199       Вызывает MemberReference->SetFromField<FProperty>(Property, bSelfContext)
202   Вызывает InStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1043551"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870702

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 207 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870702(FName InPropertyName)
```

Лямбда AST · строки 207–220

```
206 Захват лямбды — [InStructPropertyHandle]
208 Объявляет — void* StructData = nullptr;
209 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
210 Если (Result == FPropertyAccess::Success)
212   Вызывает InStructPropertyHandle->NotifyPreChange()
214   Вызывает check(StructData)
215   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
216   Записывает в *MemberReference значение FMemberReference()
218   Вызывает InStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1043552"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870802

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 223 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870802(FName InPropertyName)
```

Лямбда AST · строки 223–234

```
222 Захват лямбды — [InStructPropertyHandle]
224 Объявляет — void* StructData = nullptr;
225 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
226 Если (Result == FPropertyAccess::Success)
228   Вызывает check(StructData)
229   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
230   Возвращает MemberReference->GetMemberName() != NAME_None
233 Возвращает false
```

<a id="sym-1043553"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870902

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 237 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870902(UEdGraph* InFunctionGraph, UFunction* InFunction)
```

Лямбда AST · строки 237–248

```
236 Захват лямбды — [PrototypeFunction]
239 Если (PrototypeFunction && FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(PrototypeFunction))
241   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
242   Вызывает InFunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes)
243   Если (EntryNodes.Num() > 0)
245     Записывает в EntryNodes[0]->MetaData.bThreadSafe значение true
```

<a id="sym-1043554"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870a02

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 251 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870a02()
```

Лямбда AST · строки 251–275

```
250 Захват лямбды — [Blueprint, InStructPropertyHandle]
252 Объявляет — void* StructData = nullptr;
253 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
254 Если (Result == FPropertyAccess::Success)
256   Вызывает check(StructData)
257   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
259   Если (UFunction* Function = MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass))
261     Возвращает FText::FromName(Function->GetFName())
263   Иначе
263     Если (const FProperty* Property = MemberReference->ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass))
265       Возвращает FText::FromName(Property->GetFName())
267   Возвращает FText::FromName(MemberReference->GetMemberName())
269 Иначе
269   Если (Result == FPropertyAccess::MultipleValues)
271     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
274 Возвращает FText::GetEmpty()
```

<a id="sym-1043555"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870b02

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 278 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870b02()
```

Лямбда AST · строки 278–293

```
277 Захват лямбды — [InStructPropertyHandle]
279 Объявляет — void* StructData = nullptr;
280 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
281 Если (Result == FPropertyAccess::Success)
283   Вызывает check(StructData)
284   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
285   Возвращает FText::FromName(MemberReference->GetMemberName())
287 Иначе
287   Если (Result == FPropertyAccess::MultipleValues)
289     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
292 Возвращает FText::GetEmpty()
```

<a id="sym-1043556"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870c02

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 296 · function

```
const FSlateBrush * FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870c02()
```

Лямбда AST · строки 296–314

```
295 Захват лямбды — [Blueprint, InStructPropertyHandle]
297 Объявляет — void* StructData = nullptr;
298 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
299 Если (Result == FPropertyAccess::Success)
301   Вызывает check(StructData)
302   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
304   Если (MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass))
306     Возвращает FAppStyle::GetBrush("GraphEditor.Function_16x")
308   Иначе
308     Если (MemberReference->ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass))
310       Возвращает FAppStyle::GetBrush("Kismet.Tabs.Variables")
313 Возвращает nullptr
```

<a id="sym-1043557"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870d02

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 317 · function

```
FLinearColor FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870d02()
```

Лямбда AST · строки 317–339

```
316 Захват лямбды — [Blueprint, InStructPropertyHandle]
318 Объявляет — void* StructData = nullptr;
319 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
320 Если (Result == FPropertyAccess::Success)
322   Вызывает check(StructData)
323   Объявляет — FMemberReference* MemberReference = static_cast<FMemberReference*>(StructData);
325   Если (MemberReference->ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass))
327     Возвращает FAppStyle::GetSlateColor("Colors.Foreground").GetSpecifiedColor()
329   Иначе
329     Если (const FProperty* Property = MemberReference->ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass))
331       Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
332       Вызывает check(Schema)
333       Объявляет — FEdGraphPinType PinType;
334       Вызывает Schema->ConvertPropertyToPinType(Property, PinType)
335       Возвращает Schema->GetPinTypeColor(PinType)
338 Возвращает FAppStyle::GetSlateColor("Colors.Foreground").GetSpecifiedColor()
```

<a id="sym-1043558"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870e02

Source/Editor/Kismet/Private/BlueprintMemberReferenceCustomization.cpp, строка 348 · function

```
FBlueprintMemberReferenceDetails::CustomizeHeader::__anon900a74870e02(UClass* InClass)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — []
348 Возвращает true
```

<a id="sym-1043559"></a>

## FClassViewerNamespaceFilter::FClassViewerNamespaceFilter

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 55 · function

```
FClassViewerNamespaceFilter::FClassViewerNamespaceFilter(const FBlueprintNamespaceHelper * InNamespaceHelper)
```

AST · строки 55–58

```
56 Инициализирует — : CachedNamespaceHelper(InNamespaceHelper)
57 Пустое тело функции.
```

<a id="sym-1043560"></a>

## FClassViewerNamespaceFilter::IsClassAllowed

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 60 · function

```
bool FClassViewerNamespaceFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 60–68

```
62 Если (!CachedNamespaceHelper)
64   Возвращает true
67 Возвращает CachedNamespaceHelper->IsImportedObject(InClass)
```

<a id="sym-1043561"></a>

## FClassViewerNamespaceFilter::IsUnloadedClassAllowed

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 70 · function

```
bool FClassViewerNamespaceFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InBlueprint,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 70–79

```
72 Если (!CachedNamespaceHelper)
74   Возвращает true
77 Объявляет — FSoftObjectPath ClassPath(InBlueprint->GetClassPathName());
78 Возвращает CachedNamespaceHelper->IsImportedObject(ClassPath)
```

<a id="sym-1043562"></a>

## FPinTypeSelectorNamespaceFilter::DECLARE_MULTICAST_DELEGATE

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 90 · prototype

```
FPinTypeSelectorNamespaceFilter::DECLARE_MULTICAST_DELEGATE(FOnFilterChanged)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1043563"></a>

## FPinTypeSelectorNamespaceFilter::FPinTypeSelectorNamespaceFilter

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 93 · function

```
FPinTypeSelectorNamespaceFilter::FPinTypeSelectorNamespaceFilter(const FBlueprintNamespaceHelper * InNamespaceHelper)
```

AST · строки 93–96

```
94 Инициализирует — : CachedNamespaceHelper(InNamespaceHelper)
95 Пустое тело функции.
```

<a id="sym-1043564"></a>

## FPinTypeSelectorNamespaceFilter::ShouldShowPinTypeTreeItem

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 98 · function

```
bool FPinTypeSelectorNamespaceFilter::ShouldShowPinTypeTreeItem(FPinTypeTreeItem InItem) const
```

AST · строки 98–122

```
100 Если (!CachedNamespaceHelper)
102   Возвращает true
105 Объявляет — const FEdGraphPinType& PinType = InItem->GetPinTypeNoResolve();
107 Если (PinType.PinSubCategoryObject.IsValid() && !CachedNamespaceHelper->IsImportedObject(PinType.PinSubCategoryObject.Get()))
110   Возвращает false
112 Иначе
114   Если (!CachedNamespaceHelper->IsImportedAsset(InItem->GetCachedAssetData()))
117     Возвращает false
121 Возвращает true
```

<a id="sym-1043565"></a>

## FBlueprintNamespaceHelper::FBlueprintNamespaceHelper

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 131 · function

```
FBlueprintNamespaceHelper::FBlueprintNamespaceHelper()
```

AST · строки 131–144

```
134 Записывает в NamespacePathTree значение MakeUnique<FBlueprintNamespacePathTree>()
137 Объявляет — TSet<FString> GlobalImports;
138 Вызывает FBlueprintNamespaceUtilities::GetSharedGlobalImports(GlobalImports)
139 Вызывает AddNamespaces(GlobalImports)
142 Записывает в ClassViewerFilter значение MakeShared<FClassViewerNamespaceFilter>(this)
143 Записывает в PinTypeSelectorFilter значение MakeShared<FPinTypeSelectorNamespaceFilter>(this)
```

<a id="sym-1043566"></a>

## FBlueprintNamespaceHelper::~FBlueprintNamespaceHelper

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 146 · function

```
FBlueprintNamespaceHelper::~FBlueprintNamespaceHelper()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1043567"></a>

## FBlueprintNamespaceHelper::AddBlueprint

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 150 · function

```
void FBlueprintNamespaceHelper::AddBlueprint(const UBlueprint * InBlueprint)
```

AST · строки 150–164

```
152 Если (!InBlueprint)
154   Завершает вызов без значения
158 Объявляет — TSet<FString> DefaultImports;
159 Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(InBlueprint, DefaultImports)
160 Вызывает AddNamespaces(DefaultImports)
163 Вызывает AddNamespaces(InBlueprint->ImportedNamespaces)
```

<a id="sym-1043568"></a>

## FBlueprintNamespaceHelper::AddNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 166 · function

```
void FBlueprintNamespaceHelper::AddNamespace(const FString & Namespace)
```

AST · строки 166–173

```
168 Если (!Namespace.IsEmpty())
171   Вызывает NamespacePathTree->AddPath(Namespace)
```

<a id="sym-1043569"></a>

## FBlueprintNamespaceHelper::RemoveNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 175 · function

```
void FBlueprintNamespaceHelper::RemoveNamespace(const FString & Namespace)
```

AST · строки 175–182

```
177 Если (!Namespace.IsEmpty())
180   Вызывает NamespacePathTree->RemovePath(Namespace)
```

<a id="sym-1043570"></a>

## FBlueprintNamespaceHelper::IsIncludedInNamespaceList

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 184 · function

```
bool FBlueprintNamespaceHelper::IsIncludedInNamespaceList(const FString & TestNamespace) const
```

AST · строки 184–198

```
187 Если (TestNamespace.IsEmpty())
189   Возвращает true
193 Объявляет — const bool bMatchFirstInclusivePath = true;
194 Объявляет — TSharedPtr<FBlueprintNamespacePathTree::FNode> PathNode = NamespacePathTree->FindPathNode(TestNamespace, bMatchFirstInclusivePath);
197 Возвращает PathNode.IsValid()
```

<a id="sym-1043571"></a>

## FBlueprintNamespaceHelper::IsImportedObject

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 200 · function

```
bool FBlueprintNamespaceHelper::IsImportedObject(const UObject * InObject) const
```

AST · строки 200–207

```
203 Объявляет — FString Namespace = FBlueprintNamespaceUtilities::GetObjectNamespace(InObject);
206 Возвращает IsIncludedInNamespaceList(Namespace)
```

<a id="sym-1043572"></a>

## FBlueprintNamespaceHelper::IsImportedObject

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 209 · function

```
bool FBlueprintNamespaceHelper::IsImportedObject(const FSoftObjectPath & InObjectPath) const
```

AST · строки 209–216

```
212 Объявляет — FString Namespace = FBlueprintNamespaceUtilities::GetObjectNamespace(InObjectPath);
215 Возвращает IsIncludedInNamespaceList(Namespace)
```

<a id="sym-1043573"></a>

## FBlueprintNamespaceHelper::IsImportedAsset

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 218 · function

```
bool FBlueprintNamespaceHelper::IsImportedAsset(const FAssetData & InAssetData) const
```

AST · строки 218–225

```
221 Объявляет — FString Namespace = FBlueprintNamespaceUtilities::GetAssetNamespace(InAssetData);
224 Возвращает IsIncludedInNamespaceList(Namespace)
```

<a id="sym-1043574"></a>

## UE::Editor::Kismet::Private::OnUpdateNamespaceEditorFeatureConsoleFlag

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 229 · function

```
void UE::Editor::Kismet::Private::OnUpdateNamespaceEditorFeatureConsoleFlag(IConsoleVariable * InCVar,bool * InValuePtr)
```

AST · строки 229–245

```
231 Вызывает check(InCVar)
234 Если ((InCVar->GetFlags() & ECVF_SetByMask) != ECVF_SetByConsole)
236   Завершает вызов без значения
240 Вызывает check(InValuePtr)
241 Записывает в *InValuePtr значение InCVar->GetBool()
244 Вызывает FBlueprintNamespaceUtilities::RefreshBlueprintEditorFeatures()
```

<a id="sym-1043575"></a>

## FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 248 · function

```
void FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags()
```

AST · строки 248–284

```
250 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
253 Объявляет — static bool bIsInitialized = false;
254 Если (!bIsInitialized)
256   Объявляет — auto InitCVarFlag = [](IConsoleVariable* InCVar, bool& InValueRef) { using namespace UE::Editor::Kismet::Private; InCVar->OnChangedDelegate().AddStatic(&OnUpdateNamespaceEditorFeatureConsoleFlag, &InValueRef); };
262   Вызывает InitCVarFlag(CVarBPEnableNamespaceFilteringFeatures.AsVariable(), BlueprintEditorSettings->bEnableNamespaceFilteringFeatures)
263   Вызывает InitCVarFlag(CVarBPEnableNamespaceImportingFeatures.AsVariable(), BlueprintEditorSettings->bEnableNamespaceImportingFeatures)
264   Вызывает InitCVarFlag(CVarBPImportParentClassNamespaces.AsVariable(), BlueprintEditorSettings->bInheritImportedNamespacesFromParentBP)
266   Записывает в bIsInitialized значение true
270 Объявляет — static bool bIsUpdating = false;
271 Если (!bIsUpdating)
273   Объявляет — TGuardValue<bool> ScopeGuard(bIsUpdating, true);
275   Объявляет — auto SetCVarFlag = [](IConsoleVariable* InCVar, bool& InValueRef) { InCVar->Set(InValueRef); };
280   Вызывает SetCVarFlag(CVarBPEnableNamespaceFilteringFeatures.AsVariable(), BlueprintEditorSettings->bEnableNamespaceFilteringFeatures)
281   Вызывает SetCVarFlag(CVarBPEnableNamespaceImportingFeatures.AsVariable(), BlueprintEditorSettings->bEnableNamespaceImportingFeatures)
282   Вызывает SetCVarFlag(CVarBPImportParentClassNamespaces.AsVariable(), BlueprintEditorSettings->bInheritImportedNamespacesFromParentBP)
```

<a id="sym-1043576"></a>

## FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags::__anonecd543340102

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 257 · function

```
FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags::__anonecd543340102(IConsoleVariable* InCVar, bool& InValueRef)
```

Лямбда AST · строки 257–260

```
256 Захват лямбды — []
258 Объявляет — using namespace UE::Editor::Kismet::Private;
259 Вызывает InCVar->OnChangedDelegate().AddStatic(&OnUpdateNamespaceEditorFeatureConsoleFlag, &InValueRef)
```

<a id="sym-1043577"></a>

## FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags::__anonecd543340202

Source/Editor/Kismet/Private/BlueprintNamespaceHelper.cpp, строка 276 · function

```
FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags::__anonecd543340202(IConsoleVariable* InCVar, bool& InValueRef)
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — []
277 Вызывает InCVar->Set(InValueRef)
```

<a id="sym-1043578"></a>

## FBlueprintNamespacePathTree::FNode::FindOrAddChild

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 27 · function

```
TSharedRef<FNode> FBlueprintNamespacePathTree::FNode::FindOrAddChild(const FName & InKey)
```

AST · строки 27–38

```
29 Если (const TSharedPtr<FNode>* NodePtr = Children.Find(InKey))
31   Возвращает NodePtr->ToSharedRef()
34 Объявляет — TSharedPtr<FNode> NewNode = MakeShared<FNode>();
35 Вызывает Children.Add(InKey, NewNode)
37 Возвращает NewNode.ToSharedRef()
```

<a id="sym-1043579"></a>

## FBlueprintNamespacePathTree::FBlueprintNamespacePathTree

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 41 · function

```
FBlueprintNamespacePathTree::FBlueprintNamespacePathTree()
```

AST · строки 41–45

```
44 Записывает в RootNode значение MakeShared<FNode>()
```

<a id="sym-1043580"></a>

## FBlueprintNamespacePathTree::GetRootNode

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 47 · function

```
TSharedRef<FNode> FBlueprintNamespacePathTree::GetRootNode() const
```

AST · строки 47–51

```
49 Вызывает check(RootNode.IsValid())
50 Возвращает RootNode.ToSharedRef()
```

<a id="sym-1043581"></a>

## FBlueprintNamespacePathTree::FindPathNode

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 61 · function

```
TSharedPtr<FNode> FBlueprintNamespacePathTree::FindPathNode(const FString & InPath,bool bMatchFirstInclusivePath=false) const
```

AST · строки 61–86

```
63 Объявляет — TSharedPtr<FNode> Node = GetRootNode();
65 Объявляет — TArray<FString> PathSegments;
66 Вызывает InPath.ParseIntoArray(PathSegments, PathSeparator)
67 Перебор — for (const FString& PathSegment : PathSegments)
69   Если (const TSharedPtr<FNode>* ChildNodePtr = Node->Children.Find(FName(*PathSegment)))
71     Записывает в Node значение *ChildNodePtr
73     Если (bMatchFirstInclusivePath && Node->bIsAddedPath)
75       Выходит из ближайшего цикла или switch — break;
78   Иначе
80     Записывает в Node значение nullptr
81     Выходит из ближайшего цикла или switch — break;
85 Возвращает Node
```

<a id="sym-1043582"></a>

## FBlueprintNamespacePathTree::AddPath

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 93 · function

```
void FBlueprintNamespacePathTree::AddPath(const FString & InPath)
```

AST · строки 93–105

```
95 Объявляет — TSharedRef<FNode> Node = GetRootNode();
97 Объявляет — TArray<FString> PathSegments;
98 Вызывает InPath.ParseIntoArray(PathSegments, PathSeparator)
99 Перебор — for (const FString& PathSegment : PathSegments)
101   Записывает в Node значение Node->FindOrAddChild(FName(*PathSegment))
104 Записывает в Node->bIsAddedPath значение true
```

<a id="sym-1043583"></a>

## FBlueprintNamespacePathTree::RemovePath

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 112 · function

```
void FBlueprintNamespacePathTree::RemovePath(const FString & InPath)
```

AST · строки 112–175

```
114 Объявляет — TArray<FString> PathSegments;
115 Вызывает InPath.ParseIntoArray(PathSegments, PathSeparator)
117 Операция — using FPathTraceNode = TTuple<FName, TSharedPtr<FNode>>;
118 Объявляет — TArray<FPathTraceNode> PathTrace;
119 Вызывает PathTrace.Reserve(PathSegments.Num() + 1)
121 Объявляет — TSharedPtr<FNode> Node = GetRootNode();
122 Вызывает PathTrace.Push(MakeTuple(NAME_None, Node))
123 Перебор — for (const FString& PathSegment : PathSegments)
125   Объявляет — FName SubPathName = FName(*PathSegment);
126   Если (const TSharedPtr<FNode>* NodePtr = Node->Children.Find(SubPathName))
128     Записывает в Node значение *NodePtr
129     Вызывает PathTrace.Push(MakeTuple(SubPathName, Node))
133 Объявляет — FName LastKey = NAME_None;
134 Объявляет — TSharedPtr<FNode> LastNode;
135 Цикл с условием — while (PathTrace.Num() > 0)
137   Объявляет — const FPathTraceNode& PathTraceNode = PathTrace.Pop();
139   Объявляет — TSharedPtr<FNode> CurrNode = PathTraceNode.Get<1>();
140   Вызывает check(CurrNode.IsValid())
162   Если (!LastNode.IsValid())
164     Записывает в CurrNode->bIsAddedPath значение false
166   Иначе
166     Если (!LastNode->bIsAddedPath && LastNode->Children.Num() == 0)
168       Объявляет — TSharedPtr<FNode> RemovedNode = CurrNode->Children.FindAndRemoveChecked(LastKey);
169       Вызывает check(RemovedNode == LastNode)
172   Записывает в LastKey значение PathTraceNode.Get<0>()
173   Записывает в LastNode значение CurrNode
```

<a id="sym-1043584"></a>

## FBlueprintNamespacePathTree::ForeachNode

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 189 · function

```
void FBlueprintNamespacePathTree::ForeachNode(FNodeVisitorFunc VisitorFunc) const
```

AST · строки 189–193

```
191 Объявляет — TArray<FName> CurrentPath;
192 Вызывает RecursiveNodeVisitor(GetRootNode(), CurrentPath, VisitorFunc)
```

<a id="sym-1043585"></a>

## FBlueprintNamespacePathTree::RecursiveNodeVisitor

Source/Editor/Kismet/Private/BlueprintNamespacePathTree.h, строка 197 · function

```
void FBlueprintNamespacePathTree::RecursiveNodeVisitor(TSharedPtr<FBlueprintNamespacePathTree::FNode> Node,TArray<FName> & CurrentPath,FNodeVisitorFunc VisitorFunc) const
```

AST · строки 197–209

```
199 Цикл — for (auto ChildIt = Node->Children.CreateConstIterator(); ChildIt; ++ChildIt)
201   Вызывает CurrentPath.Push(ChildIt.Key())
203   Объявляет — TSharedPtr<FNode> ChildNode = ChildIt.Value();
204   Вызывает VisitorFunc(CurrentPath, ChildNode.ToSharedRef())
206   Вызывает RecursiveNodeVisitor(ChildNode, CurrentPath, VisitorFunc)
207   Вызывает CurrentPath.Pop()
```

<a id="sym-1043586"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNamespace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1043587"></a>

## FBlueprintNamespaceRegistry::FBlueprintNamespaceRegistry

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 41 · function

```
FBlueprintNamespaceRegistry::FBlueprintNamespaceRegistry()
```

AST · строки 41–59

```
42 Инициализирует — : bIsInitialized(false)
44 Вызывает IConsoleManager::Get().RegisterConsoleCommand ( TEXT("BP.ToggleUsePackagePathAsDefaultNamespace"), TEXT("Toggle the use of a type's package path as its default namespace when not explicitly assigned. Otherwise, all types default to the global namespace."), FConsoleCommandDelegate::CreateRaw(this, &FBlueprintNamespaceRegistry::ToggleDefaultNamespace), ECVF_Default )
52 Вызывает IConsoleManager::Get().RegisterConsoleCommand ( TEXT("BP.DumpAllRegisteredNamespacePaths"), TEXT("Dumps all registered namespace paths."), FConsoleCommandDelegate::CreateRaw(this, &FBlueprintNamespaceRegistry::DumpAllRegisteredPaths), ECVF_Default )
```

<a id="sym-1043588"></a>

## FBlueprintNamespaceRegistry::~FBlueprintNamespaceRegistry

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 61 · function

```
FBlueprintNamespaceRegistry::~FBlueprintNamespaceRegistry()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Shutdown()
```

<a id="sym-1043589"></a>

## FBlueprintNamespaceRegistry::Initialize

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 66 · function

```
void FBlueprintNamespaceRegistry::Initialize()
```

AST · строки 66–93

```
68 Если (bIsInitialized)
70   Завершает вызов без значения
73 Записывает в PathTree значение MakeUnique<FBlueprintNamespacePathTree>()
76 Если (GIsEditor && !IsRunningCommandlet())
78   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
79   Если (AssetRegistry.IsLoadingAssets())
81     Записывает в OnFilesLoadedDelegateHandle значение AssetRegistry.OnFilesLoaded().AddRaw(this, &FBlueprintNamespaceRegistry::OnAssetRegistryFilesLoaded)
83   Иначе
85     Вызывает OnAssetRegistryFilesLoaded()
88   Записывает в OnReloadCompleteDelegateHandle значение FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FBlueprintNamespaceRegistry::OnReloadComplete)
89   Записывает в OnDefaultNamespaceTypeChangedDelegateHandle значение FBlueprintNamespaceUtilities::OnDefaultBlueprintNamespaceTypeChanged().AddRaw(this, &FBlueprintNamespaceRegistry::OnDefaultNamespaceTypeChanged)
92 Записывает в bIsInitialized значение true
```

<a id="sym-1043590"></a>

## FBlueprintNamespaceRegistry::Shutdown

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 95 · function

```
void FBlueprintNamespaceRegistry::Shutdown()
```

AST · строки 95–118

```
97 Если (!bIsInitialized)
99   Завершает вызов без значения
102 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.Remove(OnReloadCompleteDelegateHandle)
103 Вызывает FBlueprintNamespaceUtilities::OnDefaultBlueprintNamespaceTypeChanged().Remove(OnDefaultNamespaceTypeChangedDelegateHandle)
105 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
107   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
108   Если (AssetRegistry)
110     Вызывает AssetRegistry->OnAssetAdded().Remove(OnAssetAddedDelegateHandle)
111     Вызывает AssetRegistry->OnAssetRemoved().Remove(OnAssetRemovedDelegateHandle)
112     Вызывает AssetRegistry->OnAssetRenamed().Remove(OnAssetRenamedDelegateHandle)
113     Вызывает AssetRegistry->OnFilesLoaded().Remove(OnFilesLoadedDelegateHandle)
117 Записывает в bIsInitialized значение false
```

<a id="sym-1043591"></a>

## FBlueprintNamespaceRegistry::OnAssetAdded

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 120 · function

```
void FBlueprintNamespaceRegistry::OnAssetAdded(const FAssetData & AssetData)
```

AST · строки 120–133

```
122 Если (const UClass* AssetClass = AssetData.GetClass())
124   Если (AssetClass->IsChildOf<UBlueprint>() || AssetClass->IsChildOf<UBlueprintGeneratedClass>() || AssetClass->IsChildOf<UUserDefinedEnum>() || AssetClass->IsChildOf<UUserDefinedStruct>() || AssetClass->IsChildOf<UBlueprintFunctionLibrary>())
130     Вызывает RegisterNamespace(AssetData)
```

<a id="sym-1043592"></a>

## FBlueprintNamespaceRegistry::OnAssetRemoved

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 135 · function

```
void FBlueprintNamespaceRegistry::OnAssetRemoved(const FAssetData & AssetData)
```

AST · строки 135–153

```
138 Объявляет — FString AssetNamespace = FBlueprintNamespaceUtilities::GetAssetNamespace(AssetData);
139 Если (!AssetNamespace.IsEmpty() && IsRegisteredPath(AssetNamespace))
141   Вызывает PathTree->RemovePath(AssetNamespace)
144   Объявляет — FSoftObjectPath RemovedObjectPath = AssetData.ToSoftObjectPath();
145   Вызывает ExcludedObjectPaths.Add(RemovedObjectPath)
148   Вызывает FindAndRegisterAllNamespaces()
151   Вызывает ExcludedObjectPaths.Remove(RemovedObjectPath)
```

<a id="sym-1043593"></a>

## FBlueprintNamespaceRegistry::OnAssetRenamed

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 155 · function

```
void FBlueprintNamespaceRegistry::OnAssetRenamed(const FAssetData & AssetData,const FString & InOldPath)
```

AST · строки 155–174

```
157 Объявляет — FString OldDefaultNamespacePath;
158 Вызывает FBlueprintNamespaceUtilities::ConvertPackagePathToNamespacePath(InOldPath, OldDefaultNamespacePath)
161 Если (IsRegisteredPath(OldDefaultNamespacePath))
163   Вызывает PathTree->RemovePath(OldDefaultNamespacePath)
167 Если (FBlueprintNamespaceUtilities::GetDefaultBlueprintNamespaceType() == EDefaultBlueprintNamespaceType::UsePackagePathAsDefaultNamespace)
169   Объявляет — FString NewDefaultNamespacePath;
170   Вызывает FBlueprintNamespaceUtilities::ConvertPackagePathToNamespacePath(AssetData.PackageName.ToString(), NewDefaultNamespacePath)
172   Вызывает PathTree->AddPath(NewDefaultNamespacePath)
```

<a id="sym-1043594"></a>

## FBlueprintNamespaceRegistry::OnAssetRegistryFilesLoaded

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 176 · function

```
void FBlueprintNamespaceRegistry::OnAssetRegistryFilesLoaded()
```

AST · строки 176–186

```
179 Вызывает FindAndRegisterAllNamespaces()
182 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
183 Записывает в OnAssetAddedDelegateHandle значение AssetRegistry.OnAssetAdded().AddRaw(this, &FBlueprintNamespaceRegistry::OnAssetAdded)
184 Записывает в OnAssetRemovedDelegateHandle значение AssetRegistry.OnAssetRemoved().AddRaw(this, &FBlueprintNamespaceRegistry::OnAssetRemoved)
185 Записывает в OnAssetRenamedDelegateHandle значение AssetRegistry.OnAssetRenamed().AddRaw(this, &FBlueprintNamespaceRegistry::OnAssetRenamed)
```

<a id="sym-1043595"></a>

## FBlueprintNamespaceRegistry::OnReloadComplete

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 188 · function

```
void FBlueprintNamespaceRegistry::OnReloadComplete(EReloadCompleteReason InReason)
```

Передаёт управление Rebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–192

```
191 Вызывает Rebuild()
```

<a id="sym-1043596"></a>

## FBlueprintNamespaceRegistry::IsInclusivePath

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 194 · function

```
bool FBlueprintNamespaceRegistry::IsInclusivePath(const FString & InPath) const
```

AST · строки 194–199

```
197 Объявляет — TSharedPtr<FBlueprintNamespacePathTree::FNode> Node = PathTree->FindPathNode(InPath);
198 Возвращает Node.IsValid()
```

<a id="sym-1043597"></a>

## FBlueprintNamespaceRegistry::IsRegisteredPath

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 201 · function

```
bool FBlueprintNamespaceRegistry::IsRegisteredPath(const FString & InPath) const
```

AST · строки 201–206

```
204 Объявляет — TSharedPtr<FBlueprintNamespacePathTree::FNode> Node = PathTree->FindPathNode(InPath);
205 Возвращает Node.IsValid() && Node->bIsAddedPath
```

<a id="sym-1043598"></a>

## FBlueprintNamespaceRegistry::GetNamesUnderPath

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 208 · function

```
void FBlueprintNamespaceRegistry::GetNamesUnderPath(const FString & InPath,TArray<FName> & OutNames) const
```

AST · строки 208–218

```
210 Объявляет — TSharedPtr<FBlueprintNamespacePathTree::FNode> Node = PathTree->FindPathNode(InPath);
211 Если (Node.IsValid())
213   Цикл — for (auto ChildIt = Node->Children.CreateConstIterator(); ChildIt; ++ChildIt)
215     Вызывает OutNames.Add(ChildIt.Key())
```

<a id="sym-1043599"></a>

## FBlueprintNamespaceRegistry::GetAllRegisteredPaths

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 220 · function

```
void FBlueprintNamespaceRegistry::GetAllRegisteredPaths(TArray<FString> & OutPaths) const
```

AST · строки 220–241

```
222 Вызывает PathTree->ForeachNode([&OutPaths](const TArray<FName>& CurrentPath, TSharedRef<const FBlueprintNamespacePathTree::FNode> Node) { if (Node->bIsAddedPath) { // Note: This is not a hard limit on namespace path identifier string length, it's an optimization to try and avoid reallocation during path construction. TStringBuilder<128> PathBuilder; for (FName PathSegment : CurrentPath) { if (PathBuilder.Len() > 0) { PathBuilder += FBlueprintNamespacePathTree::PathSeparator; } PathBuilder += PathSegment.ToString(); } FString FullPath = PathBuilder.ToString(); OutPaths.Add(MoveTemp(FullPath)); } })
```

<a id="sym-1043600"></a>

## FBlueprintNamespaceRegistry::GetAllRegisteredPaths::__anon42af438d0102

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 223 · function

```
FBlueprintNamespaceRegistry::GetAllRegisteredPaths::__anon42af438d0102(const TArray<FName>& CurrentPath, TSharedRef<const FBlueprintNamespacePathTree::FNode> Node)
```

Лямбда AST · строки 223–240

```
222 Захват лямбды — [&OutPaths]
224 Если (Node->bIsAddedPath)
227   Объявляет — TStringBuilder<128> PathBuilder;
228   Перебор — for (FName PathSegment : CurrentPath)
230     Если (PathBuilder.Len() > 0)
232       Обновляет PathBuilder операцией += с FBlueprintNamespacePathTree::PathSeparator
234     Обновляет PathBuilder операцией += с PathSegment.ToString()
237   Объявляет — FString FullPath = PathBuilder.ToString();
238   Вызывает OutPaths.Add(MoveTemp(FullPath))
```

<a id="sym-1043601"></a>

## FBlueprintNamespaceRegistry::FindAndRegisterAllNamespaces

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 243 · function

```
void FBlueprintNamespaceRegistry::FindAndRegisterAllNamespaces()
```

AST · строки 243–325

```
245 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintNamespaceRegistry::FindAndRegisterAllNamespaces)
248 Объявляет — TSet<const UObject*> ExcludedObjects;
249 Перебор — for (const FSoftObjectPath& ExcludedObjectPath : ExcludedObjectPaths)
251   Если (const UObject* ExcludedObject = ExcludedObjectPath.ResolveObject())
253     Вызывает ExcludedObjects.Add(ExcludedObject)
258 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
260   Объявляет — const UClass* ClassObject = *ClassIt;
263   Объявляет — const bool bShouldRegisterClassObject = UEdGraphSchema_K2::IsAllowableBlueprintVariableType(ClassObject) || ClassObject->IsChildOf<UBlueprintFunctionLibrary>();
267   Объявляет — const UBlueprint* BlueprintObject = UBlueprint::GetBlueprintFromClass(ClassObject);
269   Если (bShouldRegisterClassObject && !ExcludedObjects.Contains(ClassObject) && (!BlueprintObject || !ExcludedObjects.Contains(BlueprintObject)))
271     Вызывает RegisterNamespace(ClassObject)
276 Цикл — for (TObjectIterator<UBlueprint> BlueprintIt; BlueprintIt; ++BlueprintIt)
278   Объявляет — const UBlueprint* BlueprintObject = *BlueprintIt;
280   Если (BlueprintObject->BlueprintType == BPTYPE_MacroLibrary && !ExcludedObjects.Contains(BlueprintObject))
282     Вызывает RegisterNamespace(BlueprintObject)
287 Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
289   Объявляет — const UScriptStruct* StructObject = *StructIt;
290   Если (UEdGraphSchema_K2::IsAllowableBlueprintVariableType(StructObject) && !ExcludedObjects.Contains(StructObject))
292     Вызывает RegisterNamespace(StructObject)
297 Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
299   Объявляет — const UEnum* EnumObject = *EnumIt;
300   Если (UEdGraphSchema_K2::IsAllowableBlueprintVariableType(EnumObject) && !ExcludedObjects.Contains(EnumObject))
302     Вызывает RegisterNamespace(EnumObject)
306 Объявляет — FARFilter ClassFilter;
307 Вызывает ClassFilter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
308 Вызывает ClassFilter.ClassPaths.Add(UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
309 Вызывает ClassFilter.ClassPaths.Add(UUserDefinedStruct::StaticClass()->GetClassPathName())
310 Вызывает ClassFilter.ClassPaths.Add(UUserDefinedEnum::StaticClass()->GetClassPathName())
311 Вызывает ClassFilter.ClassPaths.Add(UBlueprintFunctionLibrary::StaticClass()->GetClassPathName())
312 Записывает в ClassFilter.bRecursiveClasses значение true
315 Объявляет — TArray<FAssetData> BlueprintAssets;
316 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
317 Вызывает AssetRegistry.GetAssets(ClassFilter, BlueprintAssets)
318 Перебор — for (const FAssetData& BlueprintAsset : BlueprintAssets)
320   Если (!BlueprintAsset.IsAssetLoaded() && !ExcludedObjectPaths.Contains(BlueprintAsset.ToSoftObjectPath()))
322     Вызывает RegisterNamespace(BlueprintAsset)
```

<a id="sym-1043602"></a>

## FBlueprintNamespaceRegistry::RegisterNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 327 · function

```
void FBlueprintNamespaceRegistry::RegisterNamespace(const FString & InPath)
```

AST · строки 327–333

```
329 Если (!InPath.IsEmpty())
331   Вызывает PathTree->AddPath(InPath)
```

<a id="sym-1043603"></a>

## FBlueprintNamespaceRegistry::RegisterNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 335 · function

```
void FBlueprintNamespaceRegistry::RegisterNamespace(const UObject * InObject)
```

AST · строки 335–339

```
337 Объявляет — FString ObjectNamespace = FBlueprintNamespaceUtilities::GetObjectNamespace(InObject);
338 Вызывает RegisterNamespace(ObjectNamespace)
```

<a id="sym-1043604"></a>

## FBlueprintNamespaceRegistry::RegisterNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 341 · function

```
void FBlueprintNamespaceRegistry::RegisterNamespace(const FAssetData & AssetData)
```

AST · строки 341–345

```
343 Объявляет — FString AssetNamespace = FBlueprintNamespaceUtilities::GetAssetNamespace(AssetData);
344 Вызывает RegisterNamespace(AssetNamespace)
```

<a id="sym-1043605"></a>

## FBlueprintNamespaceRegistry::ToggleDefaultNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 347 · function

```
void FBlueprintNamespaceRegistry::ToggleDefaultNamespace()
```

AST · строки 347–358

```
349 Объявляет — const EDefaultBlueprintNamespaceType OldType = FBlueprintNamespaceUtilities::GetDefaultBlueprintNamespaceType();
350 Если (OldType == EDefaultBlueprintNamespaceType::DefaultToGlobalNamespace)
352   Вызывает FBlueprintNamespaceUtilities::SetDefaultBlueprintNamespaceType(EDefaultBlueprintNamespaceType::UsePackagePathAsDefaultNamespace)
354 Иначе
354   Если (OldType == EDefaultBlueprintNamespaceType::UsePackagePathAsDefaultNamespace)
356     Вызывает FBlueprintNamespaceUtilities::SetDefaultBlueprintNamespaceType(EDefaultBlueprintNamespaceType::DefaultToGlobalNamespace)
```

<a id="sym-1043606"></a>

## FBlueprintNamespaceRegistry::DumpAllRegisteredPaths

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 360 · function

```
void FBlueprintNamespaceRegistry::DumpAllRegisteredPaths()
```

AST · строки 360–378

```
362 Если (!bIsInitialized)
364   Вызывает Initialize()
367 Объявляет — TArray<FString> AllPaths;
368 Вызывает GetAllRegisteredPaths(AllPaths)
370 Вызывает UE_LOGF(LogNamespace, Log, "=== Registered Blueprint namespace paths:")
372 Перебор — for (const FString& Path : AllPaths)
374   Вызывает UE_LOGF(LogNamespace, Log, "%ls", *Path)
377 Вызывает UE_LOGF(LogNamespace, Log, "=== (end) %d total paths ===", AllPaths.Num())
```

<a id="sym-1043607"></a>

## FBlueprintNamespaceRegistry::OnDefaultNamespaceTypeChanged

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 380 · function

```
void FBlueprintNamespaceRegistry::OnDefaultNamespaceTypeChanged()
```

Передаёт управление Rebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 380–384

```
383 Вызывает Rebuild()
```

<a id="sym-1043608"></a>

## FBlueprintNamespaceRegistry::Rebuild

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 386 · function

```
void FBlueprintNamespaceRegistry::Rebuild()
```

AST · строки 386–390

```
388 Записывает в PathTree значение MakeUnique<FBlueprintNamespacePathTree>()
389 Вызывает FindAndRegisterAllNamespaces()
```

<a id="sym-1043609"></a>

## FBlueprintNamespaceRegistry::Get

Source/Editor/Kismet/Private/BlueprintNamespaceRegistry.cpp, строка 392 · function

```
FBlueprintNamespaceRegistry & FBlueprintNamespaceRegistry::Get()
```

Границы Ctags · строки 392–396

```
394 Объявляет — static FBlueprintNamespaceRegistry* Singleton = new FBlueprintNamespaceRegistry();
395 Возвращает *Singleton
```

<a id="sym-1043610"></a>

## FBlueprintNamespaceUtilities::ConvertPackagePathToNamespacePath

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 46 · function

```
void FBlueprintNamespaceUtilities::ConvertPackagePathToNamespacePath(const FString & InPackagePath,FString & OutNamespacePath)
```

AST · строки 46–54

```
48 Записывает в OutNamespacePath значение InPackagePath
49 Вызывает OutNamespacePath.ReplaceCharInline(TEXT('/'), FBlueprintNamespacePathTree::PathSeparator[0])
50 Если (OutNamespacePath.StartsWith(FBlueprintNamespacePathTree::PathSeparator))
52   Вызывает OutNamespacePath.RemoveAt(0)
```

<a id="sym-1043611"></a>

## FBlueprintNamespaceUtilities::GetAssetNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 56 · function

```
FString FBlueprintNamespaceUtilities::GetAssetNamespace(const FAssetData & InAssetData)
```

AST · строки 56–78

```
59 Объявляет — FString Namespace;
61 Если (InAssetData.IsValid())
63   Объявляет — using namespace UE::Editor::Kismet::Private;
66   Объявляет — FString TagValue;
67   Если (InAssetData.GetTagValue<FString>(GET_MEMBER_NAME_STRING_CHECKED(UBlueprint, BlueprintNamespace), TagValue))
69     Записывает в Namespace значение MoveTemp(TagValue)
71   Иначе
71     Если (DefaultBlueprintNamespaceType == EDefaultBlueprintNamespaceType::UsePackagePathAsDefaultNamespace)
73       Вызывает ConvertPackagePathToNamespacePath(InAssetData.PackageName.ToString(), Namespace)
77 Возвращает Namespace
```

<a id="sym-1043612"></a>

## FBlueprintNamespaceUtilities::GetObjectNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 80 · function

```
FString FBlueprintNamespaceUtilities::GetObjectNamespace(const UObject * InObject)
```

AST · строки 80–149

```
83 Объявляет — FString Namespace;
85 Если (const UField* Field = Cast<UField>(InObject))
87   Объявляет — const UStruct* OwnerStruct = Field->GetOwnerStruct();
90   Если (const UFunction* OwnerAsUFunction = Cast<UFunction>(OwnerStruct))
92     Записывает в OwnerStruct значение OwnerAsUFunction->GetOwnerClass()
95   Если (OwnerStruct)
97     Записывает в Field значение OwnerStruct
100   Объявляет — const UBlueprint* Blueprint = nullptr;
101   Если (const UClass* Class = Cast<UClass>(Field))
103     Записывает в Blueprint значение UBlueprint::GetBlueprintFromClass(Class)
106   Если (Blueprint)
108     Записывает в Namespace значение GetObjectNamespace(Blueprint)
110   Иначе
110     Если (const FString * TypeNamespace = Field->FindMetaData(FBlueprintMetadata::MD_Namespace))
112       Записывает в Namespace значение *TypeNamespace
114     Иначе
116       Записывает в Namespace значение GetObjectNamespace(Field->GetPackage())
119 Иначе
119   Если (const UBlueprint* Blueprint = Cast<UBlueprint>(InObject))
121     Если (!Blueprint->BlueprintNamespace.IsEmpty())
123       Записывает в Namespace значение Blueprint->BlueprintNamespace
125     Иначе
127       Записывает в Namespace значение GetObjectNamespace(Blueprint->GetPackage())
130   Иначе
130     Если (const UPackage* Package = Cast<UPackage>(InObject))
132       Объявляет — using namespace UE::Editor::Kismet::Private;
134       Если (DefaultBlueprintNamespaceType == EDefaultBlueprintNamespaceType::UsePackagePathAsDefaultNamespace)
136         Объявляет — const bool bIsTransientPackage = Package->HasAnyFlags(RF_Transient) || Package == GetTransientPackage();
137         Если (!bIsTransientPackage)
139           Вызывает ConvertPackagePathToNamespacePath(Package->GetPathName(), Namespace)
143     Иначе
143       Если (InObject)
145         Записывает в Namespace значение GetObjectNamespace(InObject->GetPackage())
148 Возвращает Namespace
```

<a id="sym-1043613"></a>

## FBlueprintNamespaceUtilities::GetObjectNamespace

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 151 · function

```
FString FBlueprintNamespaceUtilities::GetObjectNamespace(const FSoftObjectPath & InObjectPath)
```

AST · строки 151–166

```
153 Объявляет — const bool bIncludeOnlyOnDiskAssets = false;
154 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
155 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(InObjectPath, bIncludeOnlyOnDiskAssets);
156 Если (!AssetData.IsValid())
158   Объявляет — FString ObjectPathAsString = InObjectPath.ToString();
159   Если (ObjectPathAsString.RemoveFromEnd(TEXT("_C")))
161     Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPathAsString), bIncludeOnlyOnDiskAssets)
165 Возвращает GetAssetNamespace(AssetData)
```

<a id="sym-1043614"></a>

## FBlueprintNamespaceUtilities::GetPropertyValueNamespaces

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 168 · function

```
void FBlueprintNamespaceUtilities::GetPropertyValueNamespaces(const FProperty * InProperty,const void * InContainer,TSet<FString> & OutNamespaces)
```

AST · строки 168–231

```
170 Если (!InProperty || !InContainer)
172   Завершает вызов без значения
175 Цикл — for (int32 ArrayIdx = 0; ArrayIdx < InProperty->ArrayDim; ++ArrayIdx)
177   Объявляет — const uint8* ValuePtr = InProperty->ContainerPtrToValuePtr<uint8>(InContainer, ArrayIdx);
179   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
181     Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
183       Вызывает GetPropertyValueNamespaces(*It, ValuePtr, OutNamespaces)
186   Иначе
186     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
188       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ValuePtr);
189       Цикл — for (int32 ValueIdx = 0; ValueIdx < ArrayHelper.Num(); ++ValueIdx)
191         Вызывает GetPropertyValueNamespaces(ArrayProperty->Inner, ArrayHelper.GetRawPtr(ValueIdx), OutNamespaces)
194     Иначе
194       Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
196         Объявляет — FScriptSetHelper SetHelper(SetProperty, ValuePtr);
197         Цикл — for (FScriptSetHelper::FIterator SetIt = SetHelper.CreateIterator(); SetIt; ++SetIt)
199           Вызывает GetPropertyValueNamespaces(SetProperty->ElementProp, SetHelper.GetElementPtr(SetIt), OutNamespaces)
202       Иначе
202         Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
204           Объявляет — FScriptMapHelper MapHelper(MapProperty, ValuePtr);
205           Цикл — for (FScriptMapHelper::FIterator MapIt = MapHelper.CreateIterator(); MapIt; ++MapIt)
207             Объявляет — const uint8* MapValuePtr = MapHelper.GetPairPtr(MapIt);
208             Вызывает GetPropertyValueNamespaces(MapProperty->KeyProp, MapValuePtr, OutNamespaces)
209             Вызывает GetPropertyValueNamespaces(MapProperty->ValueProp, MapValuePtr, OutNamespaces)
212         Иначе
212           Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InProperty))
214             Объявляет — const FSoftObjectPath& ObjectPath = SoftObjectProperty->GetPropertyValue(ValuePtr).ToSoftObjectPath();
215             Если (ObjectPath.IsValid())
217               Объявляет — FString Namespace = GetObjectNamespace(ObjectPath);
218               Вызывает OutNamespaces.Add(Namespace)
221           Иначе
221             Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InProperty))
223               Объявляет — const UObject* ObjectValue = ObjectProperty->GetObjectPropertyValue(ValuePtr);
224               Если (ObjectValue)
226                 Объявляет — FString Namespace = GetObjectNamespace(ObjectValue);
227                 Вызывает OutNamespaces.Add(Namespace)
```

<a id="sym-1043615"></a>

## FBlueprintNamespaceUtilities::GetSharedGlobalImports

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 233 · function

```
void FBlueprintNamespaceUtilities::GetSharedGlobalImports(TSet<FString> & OutNamespaces)
```

AST · строки 233–243

```
236 Вызывает OutNamespaces.Append(GetDefault<UBlueprintEditorSettings>()->NamespacesToAlwaysInclude)
239 Вызывает OutNamespaces.Append(GetDefault<UBlueprintEditorProjectSettings>()->NamespacesToAlwaysInclude)
242 Вызывает OutNamespaces.Remove(FString())
```

<a id="sym-1043616"></a>

## FBlueprintNamespaceUtilities::GetDefaultImportsForObject

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 245 · function

```
void FBlueprintNamespaceUtilities::GetDefaultImportsForObject(const UObject * InObject,TSet<FString> & OutNamespaces)
```

AST · строки 245–294

```
247 Если (!InObject)
249   Завершает вызов без значения
253 Объявляет — FString ObjectNamespace = GetObjectNamespace(InObject);
254 Если (!ObjectNamespace.IsEmpty())
256   Вызывает OutNamespaces.Add(ObjectNamespace)
259 Если (const UBlueprint* Blueprint = Cast<UBlueprint>(InObject))
262   Вызывает GetDefaultImportsForObject(Blueprint->ParentClass, OutNamespaces)
264 Иначе
264   Если (const UStruct* StructType = Cast<UStruct>(InObject))
266     Объявляет — const bool bAddParentClassImportedNamespaces = GetDefault<UBlueprintEditorSettings>()->bInheritImportedNamespacesFromParentBP;
268     Объявляет — UStruct* ParentStruct = StructType->GetSuperStruct();
269     Цикл с условием — while (ParentStruct)
272       Объявляет — FString ParentTypeNamespace = GetObjectNamespace(ParentStruct);
273       Если (!ParentTypeNamespace.IsEmpty())
275         Вызывает OutNamespaces.Add(ParentTypeNamespace)
279       Если (bAddParentClassImportedNamespaces)
281         Если (const UClass* ParentClass = Cast<UClass>(ParentStruct))
283           Объявляет — const UBlueprint* ParentBP = UBlueprint::GetBlueprintFromClass(ParentClass);
284           Если (ParentBP)
286             Вызывает OutNamespaces.Append(ParentBP->ImportedNamespaces)
291       Записывает в ParentStruct значение ParentStruct->GetSuperStruct()
```

<a id="sym-1043617"></a>

## FBlueprintNamespaceUtilities::SetDefaultBlueprintNamespaceType

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 296 · function

```
void FBlueprintNamespaceUtilities::SetDefaultBlueprintNamespaceType(EDefaultBlueprintNamespaceType InType)
```

AST · строки 296–306

```
298 Объявляет — using namespace UE::Editor::Kismet::Private;
300 Если (InType != DefaultBlueprintNamespaceType)
302   Записывает в DefaultBlueprintNamespaceType значение InType
304   Вызывает OnDefaultBlueprintNamespaceTypeChangedDelegate.Broadcast()
```

<a id="sym-1043618"></a>

## FBlueprintNamespaceUtilities::GetDefaultBlueprintNamespaceType

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 308 · function

```
EDefaultBlueprintNamespaceType FBlueprintNamespaceUtilities::GetDefaultBlueprintNamespaceType()
```

AST · строки 308–312

```
310 Объявляет — using namespace UE::Editor::Kismet::Private;
311 Возвращает DefaultBlueprintNamespaceType
```

<a id="sym-1043619"></a>

## FBlueprintNamespaceUtilities::OnDefaultBlueprintNamespaceTypeChanged

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 314 · function

```
FBlueprintNamespaceUtilities::FOnDefaultBlueprintNamespaceTypeChanged & FBlueprintNamespaceUtilities::OnDefaultBlueprintNamespaceTypeChanged()
```

Границы Ctags · строки 314–318

```
316 Объявляет — using namespace UE::Editor::Kismet::Private;
317 Возвращает OnDefaultBlueprintNamespaceTypeChangedDelegate
```

<a id="sym-1043620"></a>

## FBlueprintNamespaceUtilities::RefreshBlueprintEditorFeatures

Source/Editor/Kismet/Private/BlueprintNamespaceUtilities.cpp, строка 320 · function

```
void FBlueprintNamespaceUtilities::RefreshBlueprintEditorFeatures()
```

AST · строки 320–345

```
322 Если (!GEditor)
324   Завершает вызов без значения
328 Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
330   Объявляет — TArray<UObject*> EditedAssets = AssetEditorSubsystem->GetAllEditedAssets();
331   Перебор — for (UObject* Asset : EditedAssets)
333     Если (Asset && Asset->IsA<UBlueprint>())
335       Объявляет — TSharedPtr<IToolkit> AssetEditorPtr = FToolkitManager::Get().FindEditorForAsset(Asset);
336       Если (AssetEditorPtr.IsValid() && AssetEditorPtr->IsBlueprintEditor())
338         Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<IBlueprintEditor>(AssetEditorPtr);
339         Вызывает BlueprintEditorPtr->RefreshEditors()
340         Вызывает BlueprintEditorPtr->RefreshInspector()
```

<a id="sym-1043621"></a>

## BlueprintPaletteFavoritesImpl::ConstructLegacySignature

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 70 · prototype

```
FBlueprintNodeSignature BlueprintPaletteFavoritesImpl::ConstructLegacySignature(const FEdGraphSchemaAction & PaletteAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043622)

Комментарий исходника

```
Before we refactored the blueprint menu system, signatures were manually
constructed based off node type, by combining a series of objects and 
names. Here we construct a new FBlueprintNodeSignature from the 
old code (so as to mirror functionality).

@param  PaletteAction	The action you want a signature for.
@return A signature object, distinguishing the palette action from others (could also be invalid).
```

<a id="sym-1043622"></a>

## BlueprintPaletteFavoritesImpl::ConstructLegacySignature

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 74 · function

```
FBlueprintNodeSignature BlueprintPaletteFavoritesImpl::ConstructLegacySignature(const FEdGraphSchemaAction & InPaletteAction)
```

AST · строки 74–170

```
76 Объявляет — TSubclassOf<UEdGraphNode> SignatureNodeClass;
77 Объявляет — FFieldVariant SignatureSubObject;
78 Объявляет — FName SignatureSubObjName;
80 Объявляет — FName const ActionId = InPaletteAction.GetTypeId();
81 Если (ActionId == FEdGraphSchemaAction_K2AddComponent::StaticGetTypeId())
83   Объявляет — const FEdGraphSchemaAction_K2AddComponent& AddComponentAction = (const FEdGraphSchemaAction_K2AddComponent&)InPaletteAction;
84   Вызывает checkSlow(AddComponentAction.NodeTemplate != nullptr)
86   Записывает в SignatureNodeClass значение AddComponentAction.NodeTemplate->GetClass()
87   Записывает в SignatureSubObject значение AddComponentAction.ComponentClass.Get()
89 Иначе
89   Если (ActionId == FEdGraphSchemaAction_K2AddComment::StaticGetTypeId())
91     Записывает в SignatureNodeClass значение UEdGraphNode_Comment::StaticClass()
93   Иначе
93     Если (ActionId == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
95       Объявляет — const FEdGraphSchemaAction_K2Delegate& DelegateAction = (const FEdGraphSchemaAction_K2Delegate&)InPaletteAction;
97       Записывает в SignatureNodeClass значение UK2Node_BaseMCDelegate::StaticClass()
98       Записывает в SignatureSubObject значение DelegateAction.GetDelegateProperty()
101     Иначе
101       Если (UK2Node const* NodeTemplate = FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(InPaletteAction))
103         Объявляет — bool bIsSupported = false;
109         Если (UK2Node_CallFunction const* CallFuncNode = Cast<UK2Node_CallFunction const>(NodeTemplate))
111           Записывает в SignatureSubObject значение CallFuncNode->FunctionReference.ResolveMember<UFunction>(CallFuncNode->GetBlueprintClassFromNode())
112           Записывает в bIsSupported значение SignatureSubObject.IsValid()
114         Иначе
114           Если (UK2Node_InputAxisEvent const* InputAxisEventNode = Cast<UK2Node_InputAxisEvent const>(NodeTemplate))
116             Записывает в SignatureSubObjName значение InputAxisEventNode->InputAxisName
117             Записывает в bIsSupported значение (SignatureSubObjName != NAME_None)
119           Иначе
119             Если (UK2Node_Event const* EventNode = Cast<UK2Node_Event const>(NodeTemplate))
121               Записывает в SignatureSubObject значение EventNode->EventReference.ResolveMember<UFunction>(EventNode->GetBlueprintClassFromNode())
122               Записывает в bIsSupported значение SignatureSubObject.IsValid()
124             Иначе
124               Если (UK2Node_MacroInstance const* MacroNode = Cast<UK2Node_MacroInstance const>(NodeTemplate))
126                 Записывает в SignatureSubObject значение MacroNode->GetMacroGraph()
127                 Записывает в bIsSupported значение SignatureSubObject.IsValid()
129               Иначе
129                 Если (UK2Node_InputKey const* InputKeyNode = Cast<UK2Node_InputKey const>(NodeTemplate))
131                   Записывает в SignatureSubObjName значение InputKeyNode->InputKey.GetFName()
132                   Записывает в bIsSupported значение (SignatureSubObjName != NAME_None)
134                 Иначе
134                   Если (UK2Node_InputAction const* InputActionNode = Cast<UK2Node_InputAction const>(NodeTemplate))
136                     Записывает в SignatureSubObjName значение InputActionNode->InputActionName
137                     Записывает в bIsSupported значение (SignatureSubObjName != NAME_None)
139                   Иначе
139                     Если (Cast<UK2Node_IfThenElse const>(NodeTemplate) || Cast<UK2Node_MakeArray const>(NodeTemplate) || Cast<UK2Node_SpawnActorFromClass const>(NodeTemplate) || Cast<UK2Node_SpawnActor const>(NodeTemplate) || Cast<UK2Node_Timeline const>(NodeTemplate) || Cast<UK2Node_InputTouch const>(NodeTemplate))
146                       Записывает в bIsSupported значение true
149         Если (bIsSupported)
151           Записывает в SignatureNodeClass значение NodeTemplate->GetClass()
155 Объявляет — FBlueprintNodeSignature LegacySignatureSet;
156 Если (SignatureNodeClass != nullptr)
158   Вызывает LegacySignatureSet.SetNodeClass(SignatureNodeClass)
159   Если (SignatureSubObject.IsValid())
161     Вызывает LegacySignatureSet.AddSubObject(SignatureSubObject)
163   Иначе
163     Если (SignatureSubObjName != NAME_None)
165       Вызывает LegacySignatureSet.AddKeyValue(SignatureSubObjName.ToString())
169 Возвращает LegacySignatureSet
```

<a id="sym-1043623"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 176 · function

```
FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem()
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-1043624"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 181 · function

```
FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(FString const & SerializedAction)
```

AST · строки 181–184

```
182 Инициализирует — : ActionSignature(SerializedAction)
183 Пустое тело функции.
```

<a id="sym-1043625"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 187 · function

```
FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(TSharedPtr<FEdGraphSchemaAction> InPaletteAction)
```

AST · строки 187–216

```
189 Объявляет — using namespace BlueprintPaletteFavoritesImpl;
191 Если (InPaletteAction.IsValid())
193   Если (InPaletteAction->GetTypeId() == FBlueprintActionMenuItem::StaticGetTypeId())
195     Объявляет — FBlueprintActionMenuItem* ActionMenuItem = (FBlueprintActionMenuItem*)InPaletteAction.Get();
196     Записывает в ActionSignature значение ActionMenuItem->GetRawAction()->GetSpawnerSignature()
198   Иначе
198     Если (InPaletteAction->GetTypeId() == FBlueprintDragDropMenuItem::StaticGetTypeId())
200       Объявляет — FBlueprintDragDropMenuItem* CollectionMenuItem = (FBlueprintDragDropMenuItem*)InPaletteAction.Get();
201       Записывает в ActionSignature значение CollectionMenuItem->GetSampleAction()->GetSpawnerSignature()
206       Вызывает ActionSignature.SetNodeClass(nullptr)
208       Объявляет — static const FName CollectionSignatureKey(TEXT("ActionCollection"));
209       Вызывает ActionSignature.AddNamedValue(CollectionSignatureKey, TEXT("true"))
211     Иначе
213       Записывает в ActionSignature значение BlueprintPaletteFavoritesImpl::ConstructLegacySignature(*InPaletteAction)
```

<a id="sym-1043626"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 218 · function

```
FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(const FEdGraphSchemaAction & InPaletteAction)
```

AST · строки 218–242

```
220 Если (InPaletteAction.GetTypeId() == FBlueprintActionMenuItem::StaticGetTypeId())
222   Объявляет — const FBlueprintActionMenuItem& ActionMenuItem = (const FBlueprintActionMenuItem&)InPaletteAction;
223   Записывает в ActionSignature значение ActionMenuItem.GetRawAction()->GetSpawnerSignature()
225 Иначе
225   Если (InPaletteAction.GetTypeId() == FBlueprintDragDropMenuItem::StaticGetTypeId())
227     Объявляет — const FBlueprintDragDropMenuItem& CollectionMenuItem = (const FBlueprintDragDropMenuItem&)InPaletteAction;
228     Записывает в ActionSignature значение CollectionMenuItem.GetSampleAction()->GetSpawnerSignature()
233     Вызывает ActionSignature.SetNodeClass(nullptr)
235     Объявляет — static const FName CollectionSignatureKey(TEXT("ActionCollection"));
236     Вызывает ActionSignature.AddNamedValue(CollectionSignatureKey, TEXT("true"))
238   Иначе
240     Записывает в ActionSignature значение BlueprintPaletteFavoritesImpl::ConstructLegacySignature(InPaletteAction)
```

<a id="sym-1043627"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 245 · function

```
FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(UBlueprintNodeSpawner const * BlueprintAction)
```

AST · строки 245–248

```
246 Инициализирует — : ActionSignature(BlueprintAction->GetSpawnerSignature())
247 Пустое тело функции.
```

<a id="sym-1043628"></a>

## FFavoritedBlueprintPaletteItem::IsValid

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 251 · function

```
bool FFavoritedBlueprintPaletteItem::IsValid() const
```

Возвращает результат ActionSignature.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает ActionSignature.IsValid()
```

<a id="sym-1043629"></a>

## FFavoritedBlueprintPaletteItem::operator ==

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 257 · function

```
bool FFavoritedBlueprintPaletteItem::operator ==(FFavoritedBlueprintPaletteItem const & Rhs) const
```

AST · строки 257–260

```
259 Возвращает (ActionSignature.AsGuid() == Rhs.ActionSignature.AsGuid())
```

<a id="sym-1043630"></a>

## FFavoritedBlueprintPaletteItem::operator ==

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 263 · function

```
bool FFavoritedBlueprintPaletteItem::operator ==(TSharedPtr<FEdGraphSchemaAction> PaletteAction) const
```

AST · строки 263–266

```
265 Возвращает PaletteAction.IsValid() && (*this == FFavoritedBlueprintPaletteItem(*PaletteAction))
```

<a id="sym-1043631"></a>

## FFavoritedBlueprintPaletteItem::ToString

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 269 · function

```
FString const & FFavoritedBlueprintPaletteItem::ToString() const
```

Возвращает результат ActionSignature.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–272

```
271 Возвращает ActionSignature.ToString()
```

<a id="sym-1043632"></a>

## UBlueprintPaletteFavorites::UBlueprintPaletteFavorites

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 279 · function

```
UBlueprintPaletteFavorites::UBlueprintPaletteFavorites(FObjectInitializer const & ObjectInitializer)
```

AST · строки 279–282

```
280 Инициализирует — : Super(ObjectInitializer)
281 Пустое тело функции.
```

<a id="sym-1043633"></a>

## UBlueprintPaletteFavorites::PostInitProperties

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 285 · function

```
void UBlueprintPaletteFavorites::PostInitProperties()
```

AST · строки 285–297

```
287 Вызывает Super::PostInitProperties()
289 Если (CurrentProfile == BlueprintPaletteFavoritesImpl::CustomProfileId)
291   Вызывает LoadCustomFavorites()
293 Иначе
295   Вызывает LoadSetProfile()
```

<a id="sym-1043634"></a>

## UBlueprintPaletteFavorites::PostEditChangeProperty

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 300 · function

```
void UBlueprintPaletteFavorites::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 300–315

```
302 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
304 Вызывает CustomFavorites.Empty()
305 Если (CurrentProfile == BlueprintPaletteFavoritesImpl::CustomProfileId)
307   Перебор — for (FFavoritedBlueprintPaletteItem const& Favorite : CurrentFavorites)
309     Вызывает CustomFavorites.Add(Favorite.ToString())
313 Вызывает SaveConfig()
314 Вызывает OnFavoritesUpdated.Broadcast()
```

<a id="sym-1043635"></a>

## UBlueprintPaletteFavorites::CanBeFavorited

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 318 · function

```
bool UBlueprintPaletteFavorites::CanBeFavorited(TSharedPtr<FEdGraphSchemaAction> PaletteAction) const
```

AST · строки 318–321

```
320 Возвращает PaletteAction.IsValid() ? FFavoritedBlueprintPaletteItem(*PaletteAction).IsValid() : false
```

<a id="sym-1043636"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 324 · function

```
bool UBlueprintPaletteFavorites::IsFavorited(TSharedPtr<FEdGraphSchemaAction> PaletteAction) const
```

AST · строки 324–327

```
326 Возвращает PaletteAction.IsValid() ? IsFavorited(*PaletteAction) : false
```

<a id="sym-1043637"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 330 · function

```
bool UBlueprintPaletteFavorites::IsFavorited(const FEdGraphSchemaAction & PaletteAction) const
```

AST · строки 330–363

```
332 Объявляет — bool bIsFavorited = false;
333 Если (PaletteAction.GetTypeId() == FBlueprintDragDropMenuItem::StaticGetTypeId())
335   Объявляет — const FBlueprintDragDropMenuItem& CollectionMenuItem = (FBlueprintDragDropMenuItem&)PaletteAction;
337   Записывает в bIsFavorited значение true
338   Перебор — for (UBlueprintNodeSpawner const* Action : CollectionMenuItem.GetActionSet())
340     Если (!IsFavorited(Action))
342       Записывает в bIsFavorited значение false
343       Выходит из ближайшего цикла или switch — break;
347 Иначе
349   Объявляет — FFavoritedBlueprintPaletteItem ActionAsFavorite(PaletteAction);
350   Если (ActionAsFavorite.IsValid())
352     Перебор — for (FFavoritedBlueprintPaletteItem const& Favorite : CurrentFavorites)
354       Если (Favorite == ActionAsFavorite)
356         Записывает в bIsFavorited значение true
357         Выходит из ближайшего цикла или switch — break;
362 Возвращает bIsFavorited
```

<a id="sym-1043638"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 366 · function

```
bool UBlueprintPaletteFavorites::IsFavorited(FBlueprintActionInfo & BlueprintAction) const
```

Возвращает результат IsFavorited с аргументами BlueprintAction.NodeSpawner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает IsFavorited(BlueprintAction.NodeSpawner)
```

<a id="sym-1043639"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 372 · function

```
bool UBlueprintPaletteFavorites::IsFavorited(UBlueprintNodeSpawner const * BlueprintAction) const
```

AST · строки 372–386

```
374 Объявляет — bool bIsFavorited = false;
376 Объявляет — FFavoritedBlueprintPaletteItem ActionAsFavorite(BlueprintAction);
377 Перебор — for (FFavoritedBlueprintPaletteItem const& Favorite : CurrentFavorites)
379   Если (Favorite == ActionAsFavorite)
381     Записывает в bIsFavorited значение true
382     Выходит из ближайшего цикла или switch — break;
385 Возвращает bIsFavorited
```

<a id="sym-1043640"></a>

## UBlueprintPaletteFavorites::AddFavorite

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 389 · function

```
void UBlueprintPaletteFavorites::AddFavorite(TSharedPtr<FEdGraphSchemaAction> PaletteAction)
```

AST · строки 389–407

```
391 Если (!IsFavorited(PaletteAction) && CanBeFavorited(PaletteAction))
393   Если (PaletteAction->GetTypeId() == FBlueprintDragDropMenuItem::StaticGetTypeId())
395     Объявляет — FBlueprintDragDropMenuItem* CollectionMenuItem = (FBlueprintDragDropMenuItem*)PaletteAction.Get();
396     Перебор — for (UBlueprintNodeSpawner const* Action : CollectionMenuItem->GetActionSet())
398       Вызывает CurrentFavorites.Add(FFavoritedBlueprintPaletteItem(Action))
401   Иначе
403     Вызывает CurrentFavorites.Add(FFavoritedBlueprintPaletteItem(*PaletteAction))
405   Вызывает SetProfile(BlueprintPaletteFavoritesImpl::CustomProfileId)
```

<a id="sym-1043641"></a>

## UBlueprintPaletteFavorites::AddFavorites

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 410 · function

```
void UBlueprintPaletteFavorites::AddFavorites(TArray<TSharedPtr<FEdGraphSchemaAction>> PaletteActions)
```

AST · строки 410–416

```
412 Перебор — for (TSharedPtr<FEdGraphSchemaAction>& NewFave : PaletteActions)
414   Вызывает AddFavorite(NewFave)
```

<a id="sym-1043642"></a>

## UBlueprintPaletteFavorites::RemoveFavorite

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 419 · function

```
void UBlueprintPaletteFavorites::RemoveFavorite(TSharedPtr<FEdGraphSchemaAction> PaletteAction)
```

AST · строки 419–445

```
421 Если (PaletteAction->GetTypeId() == FBlueprintDragDropMenuItem::StaticGetTypeId())
423   Объявляет — bool bAnyRemoved = false;
425   Объявляет — FBlueprintDragDropMenuItem* CollectionMenuItem = (FBlueprintDragDropMenuItem*)PaletteAction.Get();
426   Перебор — for (UBlueprintNodeSpawner const* Action : CollectionMenuItem->GetActionSet())
428     Если (IsFavorited(Action))
430       Вызывает CurrentFavorites.Remove(Action)
431       Записывает в bAnyRemoved значение true
435   Если (bAnyRemoved)
437     Вызывает SetProfile(BlueprintPaletteFavoritesImpl::CustomProfileId)
440 Иначе
440   Если (IsFavorited(*PaletteAction))
442     Вызывает CurrentFavorites.Remove(*PaletteAction)
443     Вызывает SetProfile(BlueprintPaletteFavoritesImpl::CustomProfileId)
```

<a id="sym-1043643"></a>

## UBlueprintPaletteFavorites::RemoveFavorites

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 448 · function

```
void UBlueprintPaletteFavorites::RemoveFavorites(TArray<TSharedPtr<FEdGraphSchemaAction>> PaletteActions)
```

AST · строки 448–455

```
450 Объявляет — bool bAnyRemoved = false;
451 Перебор — for (TSharedPtr<FEdGraphSchemaAction>& OldFave : PaletteActions)
453   Вызывает RemoveFavorite(OldFave)
```

<a id="sym-1043644"></a>

## UBlueprintPaletteFavorites::LoadProfile

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 458 · function

```
void UBlueprintPaletteFavorites::LoadProfile(FString const & ProfileName)
```

AST · строки 458–466

```
460 Вызывает PreEditChange(FindFProperty<FProperty>(GetClass(), TEXT("CurrentProfile")))
462 Записывает в CurrentProfile значение ProfileName
463 Вызывает LoadSetProfile()
465 Вызывает PostEditChange()
```

<a id="sym-1043645"></a>

## UBlueprintPaletteFavorites::IsUsingCustomProfile

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 469 · function

```
bool UBlueprintPaletteFavorites::IsUsingCustomProfile() const
```

AST · строки 469–472

```
471 Возвращает (GetCurrentProfile() == BlueprintPaletteFavoritesImpl::CustomProfileId)
```

<a id="sym-1043646"></a>

## UBlueprintPaletteFavorites::GetCurrentProfile

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 475 · function

```
FString const & UBlueprintPaletteFavorites::GetCurrentProfile() const
```

Границы Ctags · строки 475–482

```
477 Если (CurrentProfile.IsEmpty())
479   Возвращает GetDefaultProfileId()
481 Возвращает CurrentProfile
```

<a id="sym-1043647"></a>

## UBlueprintPaletteFavorites::ClearAllFavorites

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 485 · function

```
void UBlueprintPaletteFavorites::ClearAllFavorites()
```

AST · строки 485–492

```
487 Если (CurrentFavorites.Num() > 0)
489   Вызывает CurrentFavorites.Empty()
490   Вызывает SetProfile(BlueprintPaletteFavoritesImpl::CustomProfileId)
```

<a id="sym-1043648"></a>

## UBlueprintPaletteFavorites::GetDefaultProfileId

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 499 · function

```
FString const & UBlueprintPaletteFavorites::GetDefaultProfileId() const
```

Границы Ctags · строки 499–504

```
501 Объявляет — static FString DefaultProfileId("DefaultFavorites");
502 Вызывает GConfig->GetString(*BlueprintPaletteFavoritesImpl::ConfigSection, *BlueprintPaletteFavoritesImpl::DefaultProfileConfigKey, DefaultProfileId, GEditorIni)
503 Возвращает DefaultProfileId
```

<a id="sym-1043649"></a>

## UBlueprintPaletteFavorites::LoadSetProfile

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 507 · function

```
void UBlueprintPaletteFavorites::LoadSetProfile()
```

AST · строки 507–528

```
509 Вызывает CustomFavorites.Empty()
510 Вызывает CurrentFavorites.Empty()
512 Объявляет — TArray<FString> ProfileFavorites;
514 Если (CurrentProfile.IsEmpty() || (GConfig->GetArray(*BlueprintPaletteFavoritesImpl::ConfigSection, *CurrentProfile, ProfileFavorites, GEditorIni) == 0))
517   Вызывает GConfig->GetArray(*BlueprintPaletteFavoritesImpl::ConfigSection, *GetDefaultProfileId(), ProfileFavorites, GEditorIni)
520 Перебор — for (FString const& Favorite : ProfileFavorites)
522   Объявляет — FFavoritedBlueprintPaletteItem FavoriteItem(Favorite);
523   Если (ensure(FavoriteItem.IsValid()))
525     Вызывает CurrentFavorites.Add(FavoriteItem)
```

<a id="sym-1043650"></a>

## UBlueprintPaletteFavorites::LoadCustomFavorites

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 531 · function

```
void UBlueprintPaletteFavorites::LoadCustomFavorites()
```

AST · строки 531–544

```
533 Вызывает CurrentFavorites.Empty()
534 Вызывает check(CurrentProfile == BlueprintPaletteFavoritesImpl::CustomProfileId)
536 Перебор — for (FString const& Favorite : CustomFavorites)
538   Объявляет — FFavoritedBlueprintPaletteItem FavoriteItem(Favorite);
539   Если (ensure(FavoriteItem.IsValid()))
541     Вызывает CurrentFavorites.Add(FavoriteItem)
```

<a id="sym-1043651"></a>

## UBlueprintPaletteFavorites::SetProfile

Source/Editor/Kismet/Private/BlueprintPaletteFavorites.cpp, строка 547 · function

```
void UBlueprintPaletteFavorites::SetProfile(FString const & ProfileName)
```

AST · строки 547–554

```
549 Вызывает PreEditChange(FindFProperty<FProperty>(GetClass(), TEXT("CurrentProfile")))
551 Записывает в CurrentProfile значение ProfileName
553 Вызывает PostEditChange()
```

<a id="sym-1043652"></a>

## SBlueprintWarningRow::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 61 · function

```
SBlueprintWarningRow::SLATE_BEGIN_ARGS(SBlueprintWarningRow)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1043653"></a>

## SBlueprintWarningRow::SLATE_STYLE_ARGUMENT

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 62 · function

```
SBlueprintWarningRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

Границы Ctags · строки 62–71

```
67 Записывает в WarningInfo значение InWarningInfo
68 Записывает в Parent значение InParent
70 Вызывает SMultiColumnTableRow<FBlueprintWarningListEntry>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1043654"></a>

## SBlueprintWarningRow::GenerateWidgetForColumn

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 73 · function

```
TSharedRef<SWidget> SBlueprintWarningRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 73–145

```
75 Если (InColumnName == ColumnWarningIdentifier)
77   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(WarningInfo->WarningIdentifier)) ]
85 Иначе
85   Если (InColumnName == ColumnWarningDescription )
87     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(WarningInfo->WarningDescription) ]
95   Иначе
95     Если (InColumnName == ColumnWarningBehavior )
97       Объявляет — const auto& GetWarningText = [this]() -> FText { UEnum* const BlueprintWarningBehaviorEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/BlueprintRuntime.EBlueprintWarningBehavior")); EBlueprintWarningBehavior Behavior = EBlueprintWarningBehavior::Warn; FName WarningIdentifier = this->WarningInfo->WarningIdentifier; if (FBlueprintSupport::ShouldTreatWarningAsError(WarningIdentifier)) { Behavior = EBlueprintWarningBehavior::Error; } else if (FBlueprintSupport::ShouldSuppressWarning(WarningIdentifier)) { Behavior = EBlueprintWarningBehavior::Suppress; } return BlueprintWarningBehaviorEnum->GetDisplayNameTextByValue(static_cast<int64>(Behavior)); };
113       Возвращает SNew(FBlueprintWarningBehaviorComboBox) .Content() [ SNew(STextBlock) .Text_Lambda(GetWarningText) ] .OptionsSource(&(Parent->CachedBlueprintWarningBehaviors)) .OnSelectionChanged( FBlueprintWarningBehaviorComboBox::FOnSelectionChanged::CreateLambda( [this]( TSharedPtr<EBlueprintWarningBehavior> Behavior, ESelectInfo::Type ) { // apply result to each selected entry: this->Parent->UpdateSelectedWarningBehaviors(*Behavior, *(this->WarningInfo)); } ) ) .OnGenerateWidget( FBlueprintWarningBehaviorComboBox::FOnGenerateWidget::CreateStatic( []( TSharedPtr<EBlueprintWarningBehavior> Behavior )->TSharedRef<SWidget> { UEnum* const BlueprintWarningBehaviorEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/BlueprintRuntime.EBlueprintWarningBehavior")); return SNew(STextBlock) .Text(BlueprintWarningBehaviorEnum->GetDisplayNameTextByValue(static_cast<int64>(*Behavior))); } ) )
140     Иначе
142       Вызывает ensure(false)
143       Возвращает SNew(SBorder)
```

<a id="sym-1043655"></a>

## SBlueprintWarningRow::GenerateWidgetForColumn::__anond05bd4180102

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 98 · function

```
FText SBlueprintWarningRow::GenerateWidgetForColumn::__anond05bd4180102()
```

Лямбда AST · строки 98–111

```
97 Захват лямбды — [this]
99 Объявляет — UEnum* const BlueprintWarningBehaviorEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/BlueprintRuntime.EBlueprintWarningBehavior"));
100 Объявляет — EBlueprintWarningBehavior Behavior = EBlueprintWarningBehavior::Warn;
101 Объявляет — FName WarningIdentifier = this->WarningInfo->WarningIdentifier;
102 Если (FBlueprintSupport::ShouldTreatWarningAsError(WarningIdentifier))
104   Записывает в Behavior значение EBlueprintWarningBehavior::Error
106 Иначе
106   Если (FBlueprintSupport::ShouldSuppressWarning(WarningIdentifier))
108     Записывает в Behavior значение EBlueprintWarningBehavior::Suppress
110 Возвращает BlueprintWarningBehaviorEnum->GetDisplayNameTextByValue(static_cast<int64>(Behavior))
```

<a id="sym-1043656"></a>

## SBlueprintWarningRow::GenerateWidgetForColumn::__anond05bd4180202

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 123 · function

```
SBlueprintWarningRow::GenerateWidgetForColumn::__anond05bd4180202( TSharedPtr<EBlueprintWarningBehavior> Behavior, ESelectInfo::Type )
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [this]
125 Вызывает this->Parent->UpdateSelectedWarningBehaviors(*Behavior, *(this->WarningInfo))
```

<a id="sym-1043657"></a>

## SBlueprintWarningRow::GenerateWidgetForColumn::__anond05bd4180302

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 132 · function

```
TSharedRef<SWidget> SBlueprintWarningRow::GenerateWidgetForColumn::__anond05bd4180302( TSharedPtr<EBlueprintWarningBehavior> Behavior )
```

Лямбда AST · строки 132–136

```
131 Захват лямбды — []
133 Объявляет — UEnum* const BlueprintWarningBehaviorEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/BlueprintRuntime.EBlueprintWarningBehavior"));
134 Возвращает SNew(STextBlock) .Text(BlueprintWarningBehaviorEnum->GetDisplayNameTextByValue(static_cast<int64>(*Behavior)))
```

<a id="sym-1043658"></a>

## SBlueprintWarningsConfigurationPanel::Construct

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 152 · function

```
void SBlueprintWarningsConfigurationPanel::Construct(const FArguments & InArgs)
```

AST · строки 152–253

```
154 Объявляет — IBlueprintRuntime* SettingsModule = FModuleManager::GetModulePtr<IBlueprintRuntime>("BlueprintRuntime");
155 Если (!SettingsModule)
157   Завершает вызов без значения
160 Объявляет — UBlueprintRuntimeSettings* RuntimeSettings = SettingsModule->GetMutableBlueprintRuntimeSettings();
162 Объявляет — const TArray<FBlueprintWarningDeclaration>& Warnings = FBlueprintSupport::GetBlueprintWarnings();
163 Перебор — for (const FBlueprintWarningDeclaration& Warning : Warnings )
165   Вызывает CachedBlueprintWarningData.Add(MakeShareable(new FBlueprintWarningDeclaration(Warning)))
169 Вызывает CachedBlueprintWarningBehaviors.Add( MakeShareable( new EBlueprintWarningBehavior( EBlueprintWarningBehavior::Warn ) ) )
170 Вызывает CachedBlueprintWarningBehaviors.Add( MakeShareable( new EBlueprintWarningBehavior( EBlueprintWarningBehavior::Error ) ) )
171 Вызывает CachedBlueprintWarningBehaviors.Add( MakeShareable( new EBlueprintWarningBehavior( EBlueprintWarningBehavior::Suppress ) ) )
173 Объявляет — FString RelativeConfigFilePath = RuntimeSettings->GetDefaultConfigFilename();
174 Объявляет — FString FullSettingsPath = FPaths::ConvertRelativePathToFull(RelativeConfigFilePath);
176 Объявляет — TSharedPtr<SSettingsEditorCheckoutNotice> SettingsFile;
177 Объявляет — TSharedPtr<SBorder> Label;
179 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SettingsFile, SSettingsEditorCheckoutNotice) .ConfigFilePath(FullSettingsPath) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) [ SAssignNew(Label, SBorder) .Padding(3.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .Text(LOCTEXT("BlueprintWarningSettings", "Warning Behavior")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ListView, FBlueprintWarningListView) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&CachedBlueprintWarningData) .OnGenerateRow( FBlueprintWarningListView::FOnGenerateRow::CreateLambda( [this](FBlueprintWarningListEntry Warning, const TSharedRef<STableViewBase>& Owner) -> TSharedRef< ITableRow > { return SNew(SBlueprintWarningRow, Owner, Warning, this); } ) ) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ColumnWarningIdentifier) .DefaultLabel(LOCTEXT("BlueprintWarningIdentifierHeaderLabel", "Identifier")) .DefaultTooltip(LOCTEXT("BlueprintWarningIdentifierHeaderTooltip", "Identifier used in game runtime when warning is raised")) .FillWidth(0.15f) + SHeaderRow::Column(ColumnWarningDescription) .DefaultLabel(LOCTEXT("BlueprintWarningDescriptionHeaderLabel", "Description")) .DefaultTooltip(LOCTEXT("BlueprintWarningDescriptionHeaderTooltip", "Description of when the warning is raised")) .FillWidth(0.55f) + SHeaderRow::Column(ColumnWarningBehavior) .DefaultLabel(LOCTEXT("BlueprintWarningBehaviorHeaderLabel", "Behavior")) .DefaultTooltip(LOCTEXT("BlueprintWarningBehaviorHeaderTooltip", "Determines what happens when the warning is raised - warnings can be treated more strictly or suppressed entirely")) .FillWidth(0.3f) ) ] ] + SVerticalBox::Slot() [ SNew(SSpacer) ] ]
243 Объявляет — TAttribute<bool> Enabled = TAttribute<bool>::Create( TAttribute<bool>::FGetter::CreateLambda( [SettingsFile]() { return SettingsFile->IsUnlocked(); } ) );
251 Вызывает ListView->SetEnabled(Enabled)
252 Вызывает Label->SetEnabled(Enabled)
```

<a id="sym-1043659"></a>

## SBlueprintWarningsConfigurationPanel::Construct::__anond05bd4180402

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 214 · function

```
TSharedRef<ITableRow> SBlueprintWarningsConfigurationPanel::Construct::__anond05bd4180402(FBlueprintWarningListEntry Warning, const TSharedRef<STableViewBase>& Owner)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [this]
215 Возвращает SNew(SBlueprintWarningRow, Owner, Warning, this)
```

<a id="sym-1043660"></a>

## SBlueprintWarningsConfigurationPanel::Construct::__anond05bd4180502

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 246 · function

```
SBlueprintWarningsConfigurationPanel::Construct::__anond05bd4180502()
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [SettingsFile]
247 Возвращает SettingsFile->IsUnlocked()
```

<a id="sym-1043661"></a>

## SBlueprintWarningsConfigurationPanel::UpdateSelectedWarningBehaviors

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 255 · function

```
void SBlueprintWarningsConfigurationPanel::UpdateSelectedWarningBehaviors(EBlueprintWarningBehavior NewBehavior,const FBlueprintWarningDeclaration & AlteredWarning)
```

AST · строки 255–309

```
257 Объявляет — IBlueprintRuntime* SettingsModule = FModuleManager::GetModulePtr<IBlueprintRuntime>("BlueprintRuntime");
258 Если (!SettingsModule)
260   Завершает вызов без значения
263 Объявляет — UBlueprintRuntimeSettings* RuntimeSettings = SettingsModule->GetMutableBlueprintRuntimeSettings();
266 Перебор — for (const TSharedPtr<FBlueprintWarningDeclaration>& Declaration : CachedBlueprintWarningData)
268   Если (ListView->IsItemSelected(Declaration) || Declaration->WarningIdentifier == AlteredWarning.WarningIdentifier)
271     Объявляет — FName CurrentIdentifer = Declaration->WarningIdentifier;
272     Объявляет — int WarningEntryIndex = RuntimeSettings->WarningSettings.IndexOfByPredicate( [CurrentIdentifer](const FBlueprintWarningSettings& Entry) -> bool { return Entry.WarningIdentifier == CurrentIdentifer; } );
279     Выбор ветви — switch(NewBehavior)
281       Ветка EBlueprintWarningBehavior::Warn
282         Если (WarningEntryIndex >= 0)
284           Вызывает RuntimeSettings->WarningSettings.RemoveAtSwap(WarningEntryIndex)
286         Выходит из ближайшего цикла или switch — break;
287       Ветка EBlueprintWarningBehavior::Error
288       Ветка EBlueprintWarningBehavior::Suppress
289         Если (WarningEntryIndex >= 0)
291           Объявляет — FBlueprintWarningSettings& WarningEntry = RuntimeSettings->WarningSettings[WarningEntryIndex];
292           Записывает в WarningEntry.WarningBehavior значение NewBehavior
294         Иначе
296           Объявляет — FBlueprintWarningSettings NewEntry;
297           Записывает в NewEntry.WarningIdentifier значение CurrentIdentifer
298           Записывает в NewEntry.WarningDescription значение Declaration->WarningDescription
299           Записывает в NewEntry.WarningBehavior значение NewBehavior
300           Вызывает RuntimeSettings->WarningSettings.Add(NewEntry)
302         Выходит из ближайшего цикла или switch — break;
308 Вызывает SettingsModule->PropagateWarningSettings()
```

<a id="sym-1043662"></a>

## SBlueprintWarningsConfigurationPanel::UpdateSelectedWarningBehaviors::__anond05bd4180602

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.cpp, строка 274 · function

```
bool SBlueprintWarningsConfigurationPanel::UpdateSelectedWarningBehaviors::__anond05bd4180602(const FBlueprintWarningSettings& Entry)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [CurrentIdentifer]
275 Возвращает Entry.WarningIdentifier == CurrentIdentifer
```

<a id="sym-1043663"></a>

## SBlueprintWarningsConfigurationPanel::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.h, строка 24 · function

```
SBlueprintWarningsConfigurationPanel::SLATE_BEGIN_ARGS(SBlueprintWarningsConfigurationPanel)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1043664"></a>

## SBlueprintWarningsConfigurationPanel::SLATE_END_ARGS

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.h, строка 25 · prototype

```
SBlueprintWarningsConfigurationPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1043665"></a>

## SBlueprintWarningsConfigurationPanel::UpdateSelectedWarningBehaviors

Source/Editor/Kismet/Private/BlueprintWarningsConfigurationPanel.h, строка 31 · prototype

```
void SBlueprintWarningsConfigurationPanel::UpdateSelectedWarningBehaviors(EBlueprintWarningBehavior NewBehavior,const FBlueprintWarningDeclaration & AlteredWarning)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043661)

<a id="sym-1043666"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogCookBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1043667"></a>

## UE::Private::GetAllImportedObjects

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 60 · prototype

```
void UE::Private::GetAllImportedObjects(TConstArrayView<const UObject * > Roots,TArray<const UObject * > & OutImports,TSet<FName> & OutSoftImports,TSet<FName> & OutTagNames)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043685)

Комментарий исходника

```
gathering helpers:
```

<a id="sym-1043668"></a>

## UE::Private::GetAllImportedObjects

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 66 · prototype

```
void UE::Private::GetAllImportedObjects(const UBlueprint * ForBP,TArray<const UObject * > & OutImports,TSet<FName> & OutSoftImports,TSet<FName> & OutTagNames)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043693)

<a id="sym-1043669"></a>

## UE::Private::AddStructDependencyImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 69 · prototype

```
void UE::Private::AddStructDependencyImpl(const UScriptStruct * Struct,TSet<const UScriptStruct * > & ReferencedStructs)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043694)

Комментарий исходника

```
helpers for handling transitiveness of dependencies (e.g. if i use a struct, i also depend on its member structs):
```

<a id="sym-1043670"></a>

## UE::Private::AddClassDependencyImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 70 · prototype

```
void UE::Private::AddClassDependencyImpl(const UClass * Class,TSet<const UClass * > & ReferencedClasses)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043695)

<a id="sym-1043671"></a>

## UE::Private::GetAllDependencies

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 73 · prototype

```
void UE::Private::GetAllDependencies(const UBlueprint * ForBP,TArray<FName> & AssetDependencies,TArray<const UClass * > & NativeClassDependencies,TArray<const UScriptStruct * > & NativeStructDependencies,TArray<FName> & GameplayTagsArray)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043696)

Комментарий исходника

```
returns all the dependencies of a bp, for recording/generating a snapshot of dependencies:
```

<a id="sym-1043672"></a>

## UE::Private::HashNativeStruct

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 81 · prototype

```
FString UE::Private::HashNativeStruct(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043699)

Комментарий исходника

```
Native struct and class canonization:
```

<a id="sym-1043673"></a>

## UE::Private::HashNativeClass

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 82 · prototype

```
FString UE::Private::HashNativeClass(const UClass * NativeClass)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043701)

<a id="sym-1043674"></a>

## UE::Private::HashPackageFile

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 84 · prototype

```
FString UE::Private::HashPackageFile(FName PackageName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043702)

Комментарий исходника

```
Asset canonization:
```

<a id="sym-1043675"></a>

## UE::Private::FBPDependencyCache::LookupCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 98 · prototype

```
FBPDependencyCacheEntry * UE::Private::FBPDependencyCache::LookupCache(const UClass * Class)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043703)

<a id="sym-1043676"></a>

## UE::Private::FBPDependencyCache::LookupCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 99 · prototype

```
FBPDependencyCacheEntry * UE::Private::FBPDependencyCache::LookupCache(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043704)

<a id="sym-1043677"></a>

## UE::Private::FBPDependencyCache::LookupCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 100 · prototype

```
FBPDependencyCacheEntry * UE::Private::FBPDependencyCache::LookupCache(FName PackageName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043705)

<a id="sym-1043678"></a>

## UE::Private::FBPDependencyCache::GetCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 102 · prototype

```
FBPDependencyCache & UE::Private::FBPDependencyCache::GetCache()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043706)

<a id="sym-1043679"></a>

## UE::Private::ReadBytesFromFile

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 114 · prototype

```
bool UE::Private::ReadBytesFromFile(const TCHAR * Filename,TArray64<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043707)

Комментарий исходника

```
Filesystem helper:
```

<a id="sym-1043680"></a>

## UE::Private::NotCacheable

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 116 · prototype

```
void UE::Private::NotCacheable(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043708)

Комментарий исходника

```
Fail caching helper:
```

<a id="sym-1043681"></a>

## UE::Private::ValidateBPCookDependenciesImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 118 · prototype

```
void UE::Private::ValidateBPCookDependenciesImpl(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043710)

Комментарий исходника

```
Main implementation, validate and generate are pairs, as are load and save:
```

<a id="sym-1043682"></a>

## UE::Private::GenerateBlueprintDependencies

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 119 · prototype

```
void UE::Private::GenerateBlueprintDependencies(const UBlueprint * ForBP,FBlueprintDependencies & OutDependencies)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043712)

<a id="sym-1043683"></a>

## UE::Private::LoadBPCookDependenciesImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 120 · prototype

```
bool UE::Private::LoadBPCookDependenciesImpl(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context,FBlueprintDependencies & OutDependencies)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043713)

<a id="sym-1043684"></a>

## UE::Private::SaveBPCookDepenenciesImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 121 · prototype

```
void UE::Private::SaveBPCookDepenenciesImpl(FCbWriter & Writer,const FBlueprintDependencies & Dependencies)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043715)

<a id="sym-1043685"></a>

## UE::Private::GetAllImportedObjects

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 124 · function

```
void UE::Private::GetAllImportedObjects(TConstArrayView<const UObject * > Roots,TArray<const UObject * > & OutImports,TSet<FName> & OutSoftImports,TSet<FName> & OutTagNames)
```

Границы Ctags · строки 124–264

```
133 Операция — struct FExternalReferenceFinder : public FArchiveUObject { FExternalReferenceFinder(const UObject* Obj, TSet<const UObject*>& InReferences, const TSet<const UObject*>& InRoots) : FArchiveUObject() , SearchRoots(InRoots) , References(InReferences) { SetIsPersistent(true); // to avoid transient properties - these often contain unstable caches which cannot be used in key calculation! SetIsSaving(true); SetShouldSkipCompilingAssets(true); SetWantBinaryPropertySerialization(true); SetUseUnversionedPropertySerialization(true); SetShouldSkipUpdateCustomVersion(true); ArIsModifyingWeakAndStrongReferences = true; ArIsObjectReferenceCollector = true; ArShouldSkipBulkData = true; if (Obj->HasAnyFlags(RF_ClassDefaultObject)) { Obj->GetClass()->SerializeDefaultObject((UObject*)Obj, *this); } else { ((UObject*)Obj)->Serialize(*this); } } private: bool ShouldTraverseProperty() { FProperty* SerializedProperty = GetSerializedProperty(); if (!SerializedProperty || !SerializedProperty->HasAnyPropertyFlags(CPF_Transient)) { return true; } return false; } virtual FArchive& operator<<(FLazyObjectPtr& Value) override { return ShouldTraverseProperty() ? FArchiveUObject::operator<<(Value) : *this; } virtual FArchive& operator<<(FObjectPtr& Value) override { return ShouldTraverseProperty() ? FArchiveUObject::operator<<(Value) : *this; } virtual FArchive& operator<<(FWeakObjectPtr& Value) override { return ShouldTraverseProperty() ? FArchiveUObject::operator<<(Value) : *this; } virtual FArchive& operator<<(UObject*& ObjRef) override { if (ShouldTraverseProperty() && ObjRef != nullptr && // uht objects are tagged as RF_Transient but they 'are native' // so still referencable: (!ObjRef->HasAnyFlags(RF_Transient) || ObjRef->IsNative()) && !ObjRef->IsA<UPackage>() && !IsInRoots(ObjRef)) { References.Add(ObjRef); } return *this; } bool IsInRoots(const UObject* Obj) { const UObject* Iter = Obj; while(Iter) { if(SearchRoots.Contains(Iter)) { return true; } Iter = Iter->GetOuter(); } return false; } const TSet<const UObject*>& SearchRoots; TSet<const UObject*>& References; }
208 Объявляет — TSet<const UObject*> RootSet(Roots);
209 Объявляет — TSet<const UObject*> Result;
210 Объявляет — TArray<const UObject*> Objects;
211 Перебор — for(const UObject* Obj : Roots)
213   Вызывает GetObjectsWithOuter(Obj, (TArray<UObject*>&)Objects, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
214   Вызывает Objects.Add(Obj)
219   Если (const UClass* AsClass = Cast<UClass>(Obj))
221     Объявляет — const UClass* Iter = AsClass->GetSuperClass();
222     Цикл с условием — while(Iter)
224       Вызывает Objects.Add(Iter)
225       Записывает в Iter значение Iter->GetSuperClass()
230 Перебор — for(const UObject* Obj: Objects)
232   Объявляет — FExternalReferenceFinder References(Obj, Result, RootSet);
234   Если (const UK2Node_CallFunction* Node = Cast<UK2Node_CallFunction>(Obj))
236     Объявляет — int PinIndex = 0;
237     Цикл с условием — while (const UEdGraphPin* Pin = Node->GetPinAt(PinIndex))
239       Операция — ++PinIndex
241       Объявляет — const FEdGraphPinType& PinType = Pin->PinType;
242       Объявляет — const UScriptStruct* PinStruct = Cast<UScriptStruct>(PinType.PinSubCategoryObject);
244       Если (PinStruct != FGameplayTag::StaticStruct())
246         Переходит к следующей итерации — continue;
249       Объявляет — FString DefaultValue = Pin->GetDefaultAsString();
251       Если (DefaultValue.IsEmpty())
253         Переходит к следующей итерации — continue;
256       Объявляет — FGameplayTag Tag;
257       Вызывает PinStruct->ImportText(*DefaultValue, &Tag, nullptr, 0, nullptr, PinStruct->GetName(), false)
258       Вызывает OutTagNames.Add(Tag.GetTagName())
263 Записывает в OutImports значение Result.Array()
```

<a id="sym-1043686"></a>

## UE::Private::GetAllImportedObjects::FExternalReferenceFinder::FExternalReferenceFinder

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 135 · function

```
UE::Private::GetAllImportedObjects::FExternalReferenceFinder::FExternalReferenceFinder(const UObject * Obj,TSet<const UObject * > & InReferences,const TSet<const UObject * > & InRoots)
```

AST · строки 135–157

```
136 Инициализирует — : FArchiveUObject() , SearchRoots(InRoots) , References(InReferences)
140 Вызывает SetIsPersistent(true)
141 Вызывает SetIsSaving(true)
142 Вызывает SetShouldSkipCompilingAssets(true)
143 Вызывает SetWantBinaryPropertySerialization(true)
144 Вызывает SetUseUnversionedPropertySerialization(true)
145 Вызывает SetShouldSkipUpdateCustomVersion(true)
146 Записывает в ArIsModifyingWeakAndStrongReferences значение true
147 Записывает в ArIsObjectReferenceCollector значение true
148 Записывает в ArShouldSkipBulkData значение true
149 Если (Obj->HasAnyFlags(RF_ClassDefaultObject))
151   Вызывает Obj->GetClass()->SerializeDefaultObject((UObject*)Obj, *this)
153 Иначе
155   Вызывает ((UObject*)Obj)->Serialize(*this)
```

<a id="sym-1043687"></a>

## UE::Private::GetAllImportedObjects::FExternalReferenceFinder::ShouldTraverseProperty

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 160 · function

```
bool UE::Private::GetAllImportedObjects::FExternalReferenceFinder::ShouldTraverseProperty()
```

AST · строки 160–168

```
162 Объявляет — FProperty* SerializedProperty = GetSerializedProperty();
163 Если (!SerializedProperty || !SerializedProperty->HasAnyPropertyFlags(CPF_Transient))
165   Возвращает true
167 Возвращает false
```

<a id="sym-1043688"></a>

## UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 170 · function

```
FArchive & UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 170–170

```
170 Возвращает ShouldTraverseProperty() ? FArchiveUObject::operator<<(Value) : *this
```

<a id="sym-1043689"></a>

## UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 171 · function

```
FArchive & UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 171–171

```
171 Возвращает ShouldTraverseProperty() ? FArchiveUObject::operator<<(Value) : *this
```

<a id="sym-1043690"></a>

## UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 172 · function

```
FArchive & UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 172–172

```
172 Возвращает ShouldTraverseProperty() ? FArchiveUObject::operator<<(Value) : *this
```

<a id="sym-1043691"></a>

## UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 174 · function

```
FArchive & UE::Private::GetAllImportedObjects::FExternalReferenceFinder::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 174–188

```
176 Если (ShouldTraverseProperty() && ObjRef != nullptr && // uht objects are tagged as RF_Transient but they 'are native' // so still referencable: (!ObjRef->HasAnyFlags(RF_Transient) || ObjRef->IsNative()) && !ObjRef->IsA<UPackage>() && !IsInRoots(ObjRef))
184   Вызывает References.Add(ObjRef)
187 Возвращает *this
```

<a id="sym-1043692"></a>

## UE::Private::GetAllImportedObjects::FExternalReferenceFinder::IsInRoots

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 190 · function

```
bool UE::Private::GetAllImportedObjects::FExternalReferenceFinder::IsInRoots(const UObject * Obj)
```

AST · строки 190–202

```
192 Объявляет — const UObject* Iter = Obj;
193 Цикл с условием — while(Iter)
195   Если (SearchRoots.Contains(Iter))
197     Возвращает true
199   Записывает в Iter значение Iter->GetOuter()
201 Возвращает false
```

<a id="sym-1043693"></a>

## UE::Private::GetAllImportedObjects

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 266 · function

```
void UE::Private::GetAllImportedObjects(const UBlueprint * ForBP,TArray<const UObject * > & OutImports,TSet<FName> & OutSoftImports,TSet<FName> & OutTagNames)
```

Границы Ctags · строки 266–269

```
268 Возвращает GetAllImportedObjects({ForBP, ForBP->GeneratedClass, ForBP->GeneratedClass->GetDefaultObject(false) }, OutImports, OutSoftImports, OutTagNames)
```

<a id="sym-1043694"></a>

## UE::Private::AddStructDependencyImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 271 · function

```
void UE::Private::AddStructDependencyImpl(const UScriptStruct * Struct,TSet<const UScriptStruct * > & ReferencedStructs)
```

Границы Ctags · строки 271–291

```
273 Объявляет — bool bWasAlreadyPresent = false;
274 Вызывает ReferencedStructs.Add(Struct, &bWasAlreadyPresent)
275 Если (bWasAlreadyPresent)
277   Завершает вызов без значения
281 Цикл — for (TFieldIterator<FStructProperty> It(Struct, EFieldIteratorFlags::ExcludeSuper); It; ++It)
283   Вызывает AddStructDependencyImpl(It->Struct, ReferencedStructs)
286 Объявляет — const UScriptStruct* Super = Cast<UScriptStruct>(Struct->GetSuperStruct());
287 Если (Super)
289   Вызывает AddStructDependencyImpl(Super, ReferencedStructs)
```

<a id="sym-1043695"></a>

## UE::Private::AddClassDependencyImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 293 · function

```
void UE::Private::AddClassDependencyImpl(const UClass * Class,TSet<const UClass * > & ReferencedClasses)
```

Границы Ctags · строки 293–307

```
295 Объявляет — const UClass* Iter = Class;
296 Цикл с условием — while (Iter)
298   Объявляет — bool bWasAlreadyPresent = false;
299   Вызывает ReferencedClasses.Add(Iter, &bWasAlreadyPresent)
300   Если (bWasAlreadyPresent)
302     Завершает вызов без значения
305   Записывает в Iter значение Iter->GetSuperClass()
```

<a id="sym-1043696"></a>

## UE::Private::GetAllDependencies

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 309 · function

```
void UE::Private::GetAllDependencies(const UBlueprint * ForBP,TArray<FName> & AssetDependencies,TArray<const UClass * > & NativeClassDependencies,TArray<const UScriptStruct * > & NativeStructDependencies,TArray<FName> & GameplayTagsArray)
```

Границы Ctags · строки 309–403

```
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::GetAllDependencies)
319 Объявляет — TArray<const UObject*> ImportedObjects;
320 Объявляет — TSet<FName> ReferencedAssets;
321 Объявляет — TSet<FName> TagNames;
322 Вызывает GetAllImportedObjects(ForBP, ImportedObjects, ReferencedAssets, TagNames)
326 Объявляет — TSet<const UScriptStruct*> ReferencedStructs;
327 Объявляет — TSet<const UClass*> ReferencedClasses;
328 Перебор — for(const UObject* Object : ImportedObjects)
330   Объявляет — const UPackage* Package = Object->GetPackage();
331   Если (const UClass* AsClass = Cast<UClass>(Object))
333     Вызывает AddClassDependencyImpl(AsClass, ReferencedClasses)
335   Иначе
335     Если (const UScriptStruct* AsStruct = Cast<UScriptStruct>(Object))
337       Вызывает AddStructDependencyImpl(AsStruct, ReferencedStructs)
339     Иначе
339       Если (const UFunction* AsFunction = Cast<UFunction>(Object))
341         Вызывает AddClassDependencyImpl(AsFunction->GetOwnerClass(), ReferencedClasses)
343       Иначе
343         Если (!Package->HasAnyPackageFlags(PKG_CompiledIn))
345           Вызывает ReferencedAssets.Add(Package->GetFName())
350 Перебор — for(const UClass* Class : ReferencedClasses)
352   Если (Class->HasAnyClassFlags(CLASS_Native))
354     Вызывает NativeClassDependencies.Add(Class)
356   Иначе
358     Вызывает ReferencedAssets.Add(Class->GetPackage()->GetFName())
362 Перебор — for(const UScriptStruct* Struct : ReferencedStructs)
364   Если (Struct->StructFlags & STRUCT_Native)
366     Вызывает NativeStructDependencies.Add(Struct)
368   Иначе
370     Вызывает ReferencedAssets.Add(Struct->GetPackage()->GetFName())
374 Записывает в AssetDependencies значение ReferencedAssets.Array()
378 Объявляет — const auto SortTopLevelObject = [](const UObject& ObjA, const UObject& ObjB) { ensure(ObjA.GetOuter()->IsA<UPackage>()); ensure(ObjB.GetOuter()->IsA<UPackage>()); // sort by packagename/objectname: const FName PackageNameA = ObjA.GetOuter()->GetFName(); const FName PackageNameB = ObjB.GetOuter()->GetFName(); if(PackageNameA == PackageNameB) { return ObjA.GetFName().LexicalLess(ObjB.GetFName()); } else { return PackageNameA.LexicalLess(PackageNameB); } };
394 Вызывает NativeStructDependencies.Sort(SortTopLevelObject)
395 Вызывает NativeClassDependencies.Sort(SortTopLevelObject)
396 Вызывает AssetDependencies.Sort([](FName A, FName B) { return A.LexicalLess(B); })
401 Записывает в GameplayTagsArray значение TagNames.Array()
402 Вызывает GameplayTagsArray.Sort(FNameLexicalLess())
```

<a id="sym-1043697"></a>

## UE::Private::GetAllDependencies::__anonbf81bc050102

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 379 · function

```
UE::Private::GetAllDependencies::__anonbf81bc050102(const UObject& ObjA, const UObject& ObjB)
```

Лямбда AST · строки 379–393

```
378 Захват лямбды — []
380 Вызывает ensure(ObjA.GetOuter()->IsA<UPackage>())
381 Вызывает ensure(ObjB.GetOuter()->IsA<UPackage>())
383 Объявляет — const FName PackageNameA = ObjA.GetOuter()->GetFName();
384 Объявляет — const FName PackageNameB = ObjB.GetOuter()->GetFName();
385 Если (PackageNameA == PackageNameB)
387   Возвращает ObjA.GetFName().LexicalLess(ObjB.GetFName())
389 Иначе
391   Возвращает PackageNameA.LexicalLess(PackageNameB)
```

<a id="sym-1043698"></a>

## UE::Private::GetAllDependencies::__anonbf81bc050202

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 397 · function

```
UE::Private::GetAllDependencies::__anonbf81bc050202(FName A, FName B)
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — []
398 Возвращает A.LexicalLess(B)
```

<a id="sym-1043699"></a>

## UE::Private::HashNativeStruct

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 405 · function

```
FString UE::Private::HashNativeStruct(const UScriptStruct * Struct)
```

Границы Ctags · строки 405–465

```
413 Вызывает UE_COOK_DISABLE_PACKAGE_ACCESS_TRACKING_SCOPED()
415 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::HashNativeStruct)
416 Объявляет — FBPDependencyCacheEntry* CachedValue = FBPDependencyCache::LookupCache(Struct);
417 Если (CachedValue->Hash.Len() > 0)
419   Возвращает *CachedValue->Hash
422 Вызывает check(Struct->StructFlags & STRUCT_Native)
423 Объявляет — FUtf8String StringifiedStruct = UE::JsonObjectGraph::Stringify( {Struct}, FJsonStringifyOptions(EJsonStringifyFlags::FilterEditorOnlyData));
436 Объявляет — FJsonObjectConverter::CustomExportCallback ExportCb = FJsonObjectConverter::CustomExportCallback::CreateLambda( [](FProperty* Prop, const void* Data) -> TSharedPtr<FJsonValue> { static const FName NAME_IgnoreForMemberInitializationTest(TEXT("IgnoreForMemberInitializationTest")); if (Prop->HasMetaData(NAME_IgnoreForMemberInitializationTest)) { return MakeShared<FJsonValueString>(TEXT("")); // export unstable members as the empty string } return {}; });
447 Объявляет — FStructOnScope Defaults(Struct);
448 Объявляет — FString DefaultValues;
449 Вызывает FJsonObjectConverter::UStructToJsonObjectString(Struct, Defaults.GetStructMemory(), DefaultValues, /*CheckFlags = */ 0, /*SkipFlags =*/ 0, /*int32 Indent =*/ 0, &ExportCb)
454 Вызывает StringifiedStruct.Append(DefaultValues)
456 Объявляет — FBlake3 Hash;
457 Вызывает Hash.Update(StringifiedStruct.GetCharArray().GetData(), StringifiedStruct.GetCharArray().Num())
458 Записывает в CachedValue->Hash значение LexToString(Hash.Finalize())
460 Ветка препроцессора — #if UE_STORE_DEPENDENCY_SNAPSHOT
461   Записывает в CachedValue->Source значение StringifiedStruct
464 Возвращает CachedValue->Hash
```

<a id="sym-1043700"></a>

## UE::Private::HashNativeStruct::__anonbf81bc050302

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 438 · function

```
TSharedPtr<FJsonValue> UE::Private::HashNativeStruct::__anonbf81bc050302(FProperty* Prop, const void* Data)
```

Лямбда AST · строки 438–446

```
437 Захват лямбды — []
439 Объявляет — static const FName NAME_IgnoreForMemberInitializationTest(TEXT("IgnoreForMemberInitializationTest"));
440 Если (Prop->HasMetaData(NAME_IgnoreForMemberInitializationTest))
442   Возвращает MakeShared<FJsonValueString>(TEXT(""))
445 Возвращает {}
```

<a id="sym-1043701"></a>

## UE::Private::HashNativeClass

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 467 · function

```
FString UE::Private::HashNativeClass(const UClass * NativeClass)
```

Границы Ctags · строки 467–523

```
475 Вызывает UE_COOK_DISABLE_PACKAGE_ACCESS_TRACKING_SCOPED()
477 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::HashNativeClass)
478 Объявляет — FBPDependencyCacheEntry* CachedValue = FBPDependencyCache::LookupCache(NativeClass);
479 Если (CachedValue->Hash.Len() > 0)
481   Возвращает CachedValue->Hash
488 Объявляет — TArray<const UObject*, TInlineAllocator<2>> RootObjects;
489 Если (NativeClass->HasAnyClassFlags(CLASS_Transient))
491   Записывает в RootObjects значение {NativeClass}
493 Иначе
495   Записывает в RootObjects значение {NativeClass, NativeClass->GetDefaultObject(false)}
498 Объявляет — FUtf8String StringifiedClass = UE::JsonObjectGraph::Stringify( RootObjects, FJsonStringifyOptions(EJsonStringifyFlags::FilterEditorOnlyData));
502 Объявляет — static FString ClassToDump;
503 Объявляет — static bool bDumpNativeClass = FParse::Value(FCommandLine::Get(), TEXT("-DumpBPNativeClassSerialization="), ClassToDump);
504 Объявляет — static FName ClassNameToDump(ClassToDump);
506 Если (bDumpNativeClass && NativeClass->GetFName() == ClassNameToDump)
508   Вызывает UE_LOGF(LogCookBlueprint, Display, "---Start Blueprint native class serialization---")
509   Вызывает UE_LOGF(LogCookBlueprint, Display, "%ls", *ClassToDump)
510   Вызывает UE_LOGF(LogCookBlueprint, Display, "%s", *StringifiedClass)
511   Вызывает UE_LOGF(LogCookBlueprint, Display, "---End---")
514 Объявляет — FBlake3 Hash;
515 Вызывает Hash.Update(StringifiedClass.GetCharArray().GetData(), StringifiedClass.GetCharArray().Num())
516 Записывает в CachedValue->Hash значение LexToString(Hash.Finalize())
518 Ветка препроцессора — #if UE_STORE_DEPENDENCY_SNAPSHOT
519   Записывает в CachedValue->Source значение StringifiedClass
522 Возвращает CachedValue->Hash
```

<a id="sym-1043702"></a>

## UE::Private::HashPackageFile

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 525 · function

```
FString UE::Private::HashPackageFile(FName PackageName)
```

Границы Ctags · строки 525–548

```
527 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::HashPackage)
528 Объявляет — FBPDependencyCacheEntry* CachedValue = FBPDependencyCache::LookupCache(PackageName);
529 Если (CachedValue->Hash.Len() > 0)
531   Возвращает CachedValue->Hash
534 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
535 Объявляет — TOptional<FAssetPackageData> PackageData = AssetRegistry.GetAssetPackageDataCopy(PackageName);
536 Если (!PackageData)
538   Возвращает FString()
540 Объявляет — FIoHash PackageHash = PackageData->GetPackageSavedHash();
541 Записывает в CachedValue->Hash значение LexToString(PackageHash)
543 Ветка препроцессора — #if UE_STORE_DEPENDENCY_SNAPSHOT
544   Записывает в CachedValue->Source значение "File hashed on disk"
547 Возвращает CachedValue->Hash
```

<a id="sym-1043703"></a>

## UE::Private::FBPDependencyCache::LookupCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 550 · function

```
UE::Private::FBPDependencyCacheEntry * UE::Private::FBPDependencyCache::LookupCache(const UClass * Class)
```

Границы Ctags · строки 550–560

```
552 Объявляет — FBPDependencyCache& Cache = GetCache();
553 Если (Cache.bCacheDisabled)
555   Записывает в Cache.ScratchEntry значение {}
556   Возвращает &Cache.ScratchEntry
558 Объявляет — FBPDependencyCacheEntry& Value = Cache.ClassToHash.FindOrAdd(Class);
559 Возвращает &Value
```

<a id="sym-1043704"></a>

## UE::Private::FBPDependencyCache::LookupCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 562 · function

```
UE::Private::FBPDependencyCacheEntry * UE::Private::FBPDependencyCache::LookupCache(const UScriptStruct * Struct)
```

Границы Ctags · строки 562–572

```
564 Объявляет — FBPDependencyCache& Cache = GetCache();
565 Если (Cache.bCacheDisabled)
567   Записывает в Cache.ScratchEntry значение {}
568   Возвращает &Cache.ScratchEntry
570 Объявляет — FBPDependencyCacheEntry& Value = Cache.StructToHash.FindOrAdd(Struct);
571 Возвращает &Value
```

<a id="sym-1043705"></a>

## UE::Private::FBPDependencyCache::LookupCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 574 · function

```
UE::Private::FBPDependencyCacheEntry * UE::Private::FBPDependencyCache::LookupCache(FName PackageName)
```

Границы Ctags · строки 574–584

```
576 Объявляет — FBPDependencyCache& Cache = GetCache();
577 Если (Cache.bCacheDisabled)
579   Записывает в Cache.ScratchEntry значение {}
580   Возвращает &Cache.ScratchEntry
582 Объявляет — FBPDependencyCacheEntry& Value = Cache.PackageToHash.FindOrAdd(PackageName);
583 Возвращает &Value
```

<a id="sym-1043706"></a>

## UE::Private::FBPDependencyCache::GetCache

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 587 · function

```
UE::Private::FBPDependencyCache & UE::Private::FBPDependencyCache::GetCache()
```

Границы Ctags · строки 587–601

```
589 Если (!GBPDependencyCache)
591   Записывает в GBPDependencyCache значение MakeUnique<FBPDependencyCache>()
595   Если (!IsRunningCookCommandlet())
597     Записывает в GBPDependencyCache->bCacheDisabled значение true
600 Возвращает *GBPDependencyCache
```

<a id="sym-1043707"></a>

## UE::Private::ReadBytesFromFile

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 603 · function

```
bool UE::Private::ReadBytesFromFile(const TCHAR * Filename,TArray64<uint8> & OutBytes)
```

Границы Ctags · строки 603–621

```
605 Вызывает OutBytes.Reset()
606 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateFileReader(Filename));
607 Если (FileArchive == TUniquePtr<FArchive>())
609   Возвращает false
612 Объявляет — const int64 TotalSize = FileArchive->TotalSize();
613 Если (TotalSize <= 0)
615   Возвращает false
618 Вызывает OutBytes.AddUninitialized(TotalSize)
619 Вызывает FileArchive->Serialize(OutBytes.GetData(), TotalSize)
620 Возвращает true
```

<a id="sym-1043708"></a>

## UE::Private::NotCacheable

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 623 · function

```
void UE::Private::NotCacheable(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

Границы Ctags · строки 623–627

```
625 Вызывает Context.LogInvalidated( TEXT("Package is not yet cacheable"))
```

<a id="sym-1043709"></a>

## UE_COOK_DEPENDENCY_FUNCTION

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 628 · prototype

```
UE_COOK_DEPENDENCY_FUNCTION(NotCacheable,UE::Private::NotCacheable)
```

[Одноимённые определения макроса](macros.md#macro-1910)

<a id="sym-1043710"></a>

## UE::Private::ValidateBPCookDependenciesImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 631 · function

```
void UE::Private::ValidateBPCookDependenciesImpl(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

Границы Ctags · строки 631–720

```
634 Объявляет — FBlueprintDependencies Dependencies;
635 Если (!LoadBPCookDependenciesImpl(Args, Context, Dependencies))
637   Завершает вызов без значения
640 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::ValidateBPCookDependenciesImpl)
643 Перебор — for(const FBlueprintDependency& BPDep : Dependencies.BlueprintDependencies)
645   Выбор ветви — switch(BPDep.DependencyType)
647     Ветка EBPDependencyType::Asset
649       Если (!BPDep.Hash.Equals(UE::Private::HashPackageFile(BPDep.PackageName)))
651         Вызывает Context.LogInvalidated(FString::Printf(TEXT("Peer Package Changed: %s"), *BPDep.PackageName.ToString()))
652         Завершает вызов без значения
654       Выходит из ближайшего цикла или switch — break;
656     Ветка EBPDependencyType::Struct
658       Объявляет — const UPackage* Package = FindObjectFast<UPackage>(nullptr, BPDep.PackageName);
659       Если (!Package)
661         Вызывает Context.LogInvalidated( FString::Printf(TEXT("Native Package Missing: %s"), *BPDep.PackageName.ToString()))
663         Завершает вызов без значения
665       Объявляет — const UScriptStruct* Struct = FindObjectFast<UScriptStruct>( const_cast<UPackage*>(Package), BPDep.NativeObjectName);
667       Если (!Struct)
669         Вызывает Context.LogInvalidated( FString::Printf(TEXT("Native Struct Missing: %s"), *BPDep.NativeObjectName.ToString()))
671         Завершает вызов без значения
673       Если (!BPDep.Hash.Equals(UE::Private::HashNativeStruct(Struct)))
675         Вызывает Context.LogInvalidated(FString::Printf(TEXT("Native Struct Changed: %s"), *Struct->GetPathName()))
676         Завершает вызов без значения
678       Выходит из ближайшего цикла или switch — break;
680     Ветка EBPDependencyType::Class
682       Объявляет — const UPackage* Package = FindObjectFast<UPackage>(nullptr, BPDep.PackageName);
683       Если (!Package)
685         Вызывает Context.LogInvalidated( FString::Printf(TEXT("Native Package Missing: %s"), *BPDep.PackageName.ToString()))
687         Завершает вызов без значения
689       Объявляет — const UClass* Class = FindObjectFast<UClass>( const_cast<UPackage*>(Package), BPDep.NativeObjectName);
691       Если (!Class)
693         Вызывает Context.LogInvalidated( FString::Printf(TEXT("Native Class Missing: %s"), *BPDep.NativeObjectName.ToString()))
695         Завершает вызов без значения
697       Если (!BPDep.Hash.Equals(UE::Private::HashNativeClass(Class)))
699         Вызывает Context.LogInvalidated(FString::Printf(TEXT("Native Class Changed: %s"), *Class->GetPathName()))
700         Завершает вызов без значения
702       Выходит из ближайшего цикла или switch — break;
704     Ветка EBPDependencyType::GameplayTag
706       Объявляет — FBlake3 Hasher;
707       Вызывает UGameplayTagsManager::Get().AppendDependencyHash(BPDep.NativeObjectName, Hasher)
708       Объявляет — FBlake3Hash NewHash = Hasher.Finalize();
710       Объявляет — FBlake3Hash OldHash(BPDep.Hash);
711       Если (NewHash != OldHash)
713         Вызывает Context.LogInvalidated(FString::Printf(TEXT("Gameplay tag changed : %s"), *BPDep.NativeObjectName.ToString()))
714         Завершает вызов без значения
716       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1043711"></a>

## UE_COOK_DEPENDENCY_FUNCTION

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 721 · prototype

```
UE_COOK_DEPENDENCY_FUNCTION(ValidateBPCookDependenciesImpl,UE::Private::ValidateBPCookDependenciesImpl)
```

[Одноимённые определения макроса](macros.md#macro-1910)

<a id="sym-1043712"></a>

## UE::Private::GenerateBlueprintDependencies

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 723 · function

```
void UE::Private::GenerateBlueprintDependencies(const UBlueprint * ForBP,FBlueprintDependencies & OutDependencies)
```

Границы Ctags · строки 723–791

```
725 Объявляет — TArray<FName> AssetDependencies;
726 Объявляет — TArray<const UClass*> NativeClassDependencies;
727 Объявляет — TArray<const UScriptStruct*> NativeStructDependencies;
728 Объявляет — TArray<FName> GameplayTagsArray;
729 Вызывает UE::Private::GetAllDependencies(ForBP, AssetDependencies, NativeClassDependencies, NativeStructDependencies, GameplayTagsArray)
731 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::GenerateBlueprintDependencies)
736 Перебор — for(FName PackageName : AssetDependencies)
738   Объявляет — FBlueprintDependency Dependency = { .DependencyType = EBPDependencyType::Asset, .PackageName = PackageName, .NativeObjectName = FName(), .Hash = UE::Private::HashPackageFile(PackageName) };
745   Вызывает OutDependencies.BlueprintDependencies.Emplace( MoveTemp(Dependency) )
749 Перебор — for(const UClass* Class : NativeClassDependencies)
751   Объявляет — FBlueprintDependency Dependency = { .DependencyType = EBPDependencyType::Class, .PackageName = Class->GetPackage()->GetFName(), .NativeObjectName = Class->GetFName(), .Hash = UE::Private::HashNativeClass(Class) };
758   Вызывает OutDependencies.BlueprintDependencies.Emplace( MoveTemp(Dependency) )
762 Перебор — for(const UScriptStruct* Struct : NativeStructDependencies)
764   Объявляет — FBlueprintDependency Dependency = { .DependencyType = EBPDependencyType::Struct, .PackageName = Struct->GetPackage()->GetFName(), .NativeObjectName = Struct->GetFName(), .Hash = UE::Private::HashNativeStruct(Struct) };
771   Вызывает OutDependencies.BlueprintDependencies.Emplace( MoveTemp(Dependency) )
776 Перебор — for (const FName& SingleTagName : GameplayTagsArray)
778   Объявляет — FBlake3 Hasher;
779   Вызывает UGameplayTagsManager::Get().AppendDependencyHash(SingleTagName, Hasher)
780   Объявляет — FBlake3Hash Hash = Hasher.Finalize();
782   Объявляет — FBlueprintDependency Dependency = { .DependencyType = EBPDependencyType::GameplayTag, .PackageName = FName(), .NativeObjectName = SingleTagName, .Hash = LexToString(Hash) };
789   Вызывает OutDependencies.BlueprintDependencies.Emplace(MoveTemp(Dependency))
```

<a id="sym-1043713"></a>

## UE::Private::LoadBPCookDependenciesImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 795 · function

```
bool UE::Private::LoadBPCookDependenciesImpl(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context,FBlueprintDependencies & OutDependencies)
```

Границы Ctags · строки 795–819

```
797 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::LoadBPCookDependenciesImpl)
799 Объявляет — FCbFieldViewIterator ArgField(Args);
800 Объявляет — const int32 ArgsVersion = (ArgField++).AsInt32();
801 Если (ArgsVersion != BlueprintCookDependenciesVersion)
803   Вызывает Context.LogInvalidated(TEXT("Blueprint Cook Dependency Version Changed"))
804   Возвращает false
807 Объявляет — FUtf8StringView DependencyData = (ArgField++).AsString();
808 Объявляет — FString AsFString(DependencyData);
809 Объявляет — FStringOutputDevice Errors;
810 Вызывает FBlueprintDependencies::StaticStruct()->ImportText( *AsFString, &OutDependencies, nullptr, 0, &Errors, []() {return FString(); })
812 Если (!Errors.IsEmpty())
814   Вызывает Context.LogError(FString::Printf(TEXT("Could not load Blueprint dependencies: %s"), *Errors))
815   Возвращает false
818 Возвращает true
```

<a id="sym-1043714"></a>

## UE::Private::LoadBPCookDependenciesImpl::__anonbf81bc050402

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 811 · function

```
UE::Private::LoadBPCookDependenciesImpl::__anonbf81bc050402()
```

Лямбда AST · строки 811–811

```
811 Захват лямбды — []
811 Возвращает FString()
```

<a id="sym-1043715"></a>

## UE::Private::SaveBPCookDepenenciesImpl

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 821 · function

```
void UE::Private::SaveBPCookDepenenciesImpl(FCbWriter & Writer,const FBlueprintDependencies & Dependencies)
```

Границы Ctags · строки 821–831

```
823 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlueprintDependencies::SaveBPCookDepenenciesImpl)
825 Объявляет — FString DependenciesSerialized;
826 Вызывает FBlueprintDependencies::StaticStruct()->ExportText( DependenciesSerialized, &Dependencies, nullptr, nullptr, 0, nullptr)
829 Операция — Writer << BlueprintCookDependenciesVersion
830 Операция — Writer << DependenciesSerialized
```

<a id="sym-1043716"></a>

## UE::Private::BlueprintDependencies::RecordCookDependencies

Source/Editor/Kismet/Private/Blueprints/BlueprintDependencies.cpp, строка 834 · function

```
UE::Cook::FCookDependency UE::Private::BlueprintDependencies::RecordCookDependencies(const UBlueprint * BP)
```

Границы Ctags · строки 834–857

```
836 Если (!BP->ParentClass || !BP->GeneratedClass || !BP->GeneratedClass->IsChildOf(UObject::StaticClass()) || (BP->Status == BS_Error || BP->Status == BS_Unknown))
845   Возвращает UE::Cook::FCookDependency::Function( UE_COOK_DEPENDENCY_FUNCTION_CALL(NotCacheable), FCbFieldIterator())
849 Объявляет — FBlueprintDependencies Deps;
850 Вызывает UE::Private::GenerateBlueprintDependencies(BP, Deps)
852 Объявляет — FCbWriter Writer;
853 Вызывает UE::Private::SaveBPCookDepenenciesImpl(Writer, Deps)
855 Возвращает UE::Cook::FCookDependency::Function( UE_COOK_DEPENDENCY_FUNCTION_CALL(ValidateBPCookDependenciesImpl), Writer.Save())
```

<a id="sym-1043717"></a>

## UE::Private::FBulkNewClassReinstancer::FBulkNewClassReinstancer

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.cpp, строка 22 · function

```
UE::Private::FBulkNewClassReinstancer::FBulkNewClassReinstancer(TArray<UClass * > & InOutClasses)
```

Передаёт управление StoreIdentities с аргументами InOutClasses. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает StoreIdentities(InOutClasses)
```

<a id="sym-1043718"></a>

## UE::Private::FBulkNewClassReinstancer::~FBulkNewClassReinstancer

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.cpp, строка 27 · function

```
UE::Private::FBulkNewClassReinstancer::~FBulkNewClassReinstancer()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1043719"></a>

## UE::Private::FBulkNewClassReinstancer::DoReinstance

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.cpp, строка 31 · function

```
void UE::Private::FBulkNewClassReinstancer::DoReinstance(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

AST · строки 31–42

```
33 Если (OldClassToNewClass.Num() == 0)
35   Завершает вызов без значения
38 Объявляет — TMap<UClass*, UClass*> OldToNewFastReinstancing;
39 Вызывает MapIdenticalClasses(OldClassToNewClass, OldToNewFastReinstancing)
40 Вызывает ReparentHierarchiesFast(OldToNewFastReinstancing)
41 Вызывает FBlueprintSupport::ReparentHierarchies(OldClassToNewClass)
```

<a id="sym-1043720"></a>

## UE::Private::FBulkNewClassReinstancer::ReparentHierarchiesFast

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.cpp, строка 44 · function

```
void UE::Private::FBulkNewClassReinstancer::ReparentHierarchiesFast(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

AST · строки 44–60

```
46 Объявляет — const bool bIncludeDerivedClasses = false;
48 Перебор — for(TPair<UClass*, UClass*> OldToNew : OldClassToNewClass)
50   Объявляет — TArray< UObject* > ObjectsToReplace;
51   Вызывает GetObjectsOfClass(OldToNew.Key, ObjectsToReplace, bIncludeDerivedClasses, RF_ClassDefaultObject | RF_MirroredGarbage)
52   Перебор — for (UObject* Object : ObjectsToReplace)
57     Вызывает Object->SetClass(OldToNew.Value)
```

<a id="sym-1043721"></a>

## UE::Private::FBulkNewClassReinstancer::MapIdenticalClasses

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.cpp, строка 62 · function

```
void UE::Private::FBulkNewClassReinstancer::MapIdenticalClasses(const TMap<UClass *,UClass * > & OldClassToNewClass,TMap<UClass *,UClass * > & OutOldToNewFastReinstancing)
```

AST · строки 62–103

```
64 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MapIdenticalClasses)
67 Перебор — for(const TPair<UClass*, UClass*>& Pair : OldClassToNewClass)
69   Объявляет — const UClass* NewClass = Pair.Value;
70   Если (!NewClass)
72     Переходит к следующей итерации — continue;
75   Объявляет — FUtf8String OriginalId;
76   Если (UE::Private::bPrintFastReinstancingMismatches)
79     Если (FUtf8String* OriginalEntry = DebugClassIdentity.Find(NewClass->GetPathName()))
81       Записывает в OriginalId значение *OriginalEntry
83     Иначе
85       Записывает в OriginalId значение "Class has been unexpected mapped to a new class with a different name"
89   Объявляет — FBlake3Hash NewId = FBulkNewClassReinstancer::CalculateClassIdentity(NewClass);
90   Объявляет — const FBlake3Hash* OldHash = OriginalClassIdentities.Find(Pair.Key);
91   Если (OldHash)
93     Если ( *OldHash == NewId)
95       Вызывает OutOldToNewFastReinstancing.Add(Pair.Key, Pair.Value)
97     Иначе
97       Если (UE::Private::bPrintFastReinstancingMismatches)
99         Вызывает UE_LOGFMT(LogTemp, Warning, "original: {OriginalId} new: {NewId}", OriginalId, DebugClassIdentity.FindChecked(NewClass->GetPathName()))
```

<a id="sym-1043722"></a>

## UE::Private::FBulkNewClassReinstancer::StoreIdentities

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.cpp, строка 105 · function

```
void UE::Private::FBulkNewClassReinstancer::StoreIdentities(TArrayView<UClass * > InClasses)
```

AST · строки 105–114

```
107 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StoreIdentities)
110 Перебор — for(UClass* Class : InClasses)
112   Вызывает OriginalClassIdentities.Add(Class, FBulkNewClassReinstancer::CalculateClassIdentity(Class))
```

<a id="sym-1043723"></a>

## UE::Private::FBulkNewClassReinstancer::CalculateClassIdentity

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.cpp, строка 116 · function

```
FBlake3Hash UE::Private::FBulkNewClassReinstancer::CalculateClassIdentity(const UClass * ForClass)
```

AST · строки 116–132

```
119 Объявляет — FUtf8String ClassIdString = UE::JsonObjectGraph::Stringify( {ForClass, ForClass->GetDefaultObject(false)}, EJsonStringifyFlags::DisableDeltaEncoding);
122 Объявляет — FBlake3 Hash;
123 Вызывает Hash.Update(ClassIdString.GetCharArray().GetData(), ClassIdString.GetCharArray().Num())
124 Объявляет — FBlake3Hash Result = Hash.Finalize();
126 Если (UE::Private::bPrintFastReinstancingMismatches)
128   Вызывает DebugClassIdentity.Add(ForClass->GetPathName(), ClassIdString)
131 Возвращает Result
```

<a id="sym-1043724"></a>

## UE::Private::FBulkNewClassReinstancer::FBulkNewClassReinstancer

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.h, строка 19 · prototype

```
UE::Private::FBulkNewClassReinstancer::FBulkNewClassReinstancer(TArray<UClass * > & InOutClasses)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043717)

<a id="sym-1043725"></a>

## UE::Private::FBulkNewClassReinstancer::~FBulkNewClassReinstancer

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.h, строка 20 · prototype

```
UE::Private::FBulkNewClassReinstancer::~FBulkNewClassReinstancer()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043718)

<a id="sym-1043726"></a>

## UE::Private::FBulkNewClassReinstancer::DoReinstance

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.h, строка 21 · prototype

```
void UE::Private::FBulkNewClassReinstancer::DoReinstance(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043719)

<a id="sym-1043727"></a>

## UE::Private::FBulkNewClassReinstancer::ReparentHierarchiesFast

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.h, строка 23 · prototype

```
void UE::Private::FBulkNewClassReinstancer::ReparentHierarchiesFast(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043720)

<a id="sym-1043728"></a>

## UE::Private::FBulkNewClassReinstancer::MapIdenticalClasses

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.h, строка 24 · prototype

```
void UE::Private::FBulkNewClassReinstancer::MapIdenticalClasses(const TMap<UClass *,UClass * > & OldClassToNewClass,TMap<UClass *,UClass * > & OutOldToNewFastReinstancing)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043721)

<a id="sym-1043729"></a>

## UE::Private::FBulkNewClassReinstancer::StoreIdentities

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.h, строка 25 · prototype

```
void UE::Private::FBulkNewClassReinstancer::StoreIdentities(TArrayView<UClass * > InClasses)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043722)

<a id="sym-1043730"></a>

## UE::Private::FBulkNewClassReinstancer::CalculateClassIdentity

Source/Editor/Kismet/Private/Blueprints/BulkNewClassReinstancer.h, строка 26 · prototype

```
FBlake3Hash UE::Private::FBulkNewClassReinstancer::CalculateClassIdentity(const UClass * ForClass)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043723)

<a id="sym-1043731"></a>

## UE::Private::GetIntermediateAssetName

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 15 · prototype

```
FString UE::Private::GetIntermediateAssetName(const UObject * RootObject,const TCHAR * Prefix)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043735)

<a id="sym-1043732"></a>

## UE::Private::SnapshotBlueprints

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 19 · function

```
void UE::Private::SnapshotBlueprints(const TArray<FString> & Args)
```

AST · строки 19–34

```
21 Если (Args.Num() == 0)
23   Вызывает UE_LOGF(LogEngine, Display, "%ls", SnapshotBlueprintsHelp)
24   Завершает вызов без значения
27 Объявляет — const FString& Label = Args[0];
28 Объявляет — FString ScratchFilenameWritten;
29 Цикл — for (TObjectIterator<UBlueprint> BPIt; BPIt; ++BPIt)
31   Объявляет — const UBlueprint* BP = *BPIt;
32   Вызывает UJsonObjectGraphFunctionLibrary::WritePackageToTempFile(BP, Label, FJsonStringifyOptions(), ScratchFilenameWritten)
```

<a id="sym-1043733"></a>

## UE::Private::SnapshotBlueprintClasses

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 45 · function

```
void UE::Private::SnapshotBlueprintClasses(const TArray<FString> & Args)
```

AST · строки 45–67

```
47 Если (Args.Num() == 0)
49   Вызывает UE_LOGF(LogEngine, Display, "%ls", SnapshotBlueprintClassesHelp)
50   Завершает вызов без значения
53 Объявляет — const FString& Label = Args[0];
54 Объявляет — FString ScratchFilenameWritten;
55 Цикл — for (TObjectIterator<UBlueprint> BPIt; BPIt; ++BPIt)
57   Объявляет — const UBlueprint* BP = *BPIt;
60   Если (!BP->GeneratedClass || IsEditorOnlyObject(BP->GeneratedClass))
62     Переходит к следующей итерации — continue;
65   Вызывает UJsonObjectGraphFunctionLibrary::WriteBlueprintClassToTempFile(BP, Label, FJsonStringifyOptions(), ScratchFilenameWritten)
```

<a id="sym-1043734"></a>

## UE::Private::SnapshotClasses

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 78 · function

```
void UE::Private::SnapshotClasses(const TArray<FString> & Args)
```

AST · строки 78–110

```
80 Если (Args.Num() == 0)
82   Вызывает UE_LOGF(LogEngine, Display, "%ls", SnapshotClassesHelp)
83   Завершает вызов без значения
86 Объявляет — const FString& Label = Args[0];
87 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
89   Объявляет — const UClass* Class = *ClassIt;
91   Если (!IsValid(Class) || !Class->GetDefaultObject(false) || Class->GetAuthoritativeClass() != Class || Class->HasAnyClassFlags(CLASS_Transient) // transient classes often have huge amounts of data, or are even incapable of being serialized )
97     Переходит к следующей итерации — continue;
100   Объявляет — FJsonStringifyOptions Options;
101   Обновляет Options.Flags операцией |= с EJsonStringifyFlags::FilterEditorOnlyData
102   Объявляет — FUtf8String Result = UE::JsonObjectGraph::Stringify({ Class, Class->GetDefaultObject(false) }, Options);
103   Объявляет — FString Filename = UE::Private::GetIntermediateAssetName(Class, *Label);
104   Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*Filename));
105   Если (FileArchive)
107     Вызывает FileArchive->Serialize((void*)Result.GetCharArray().GetData(), Result.GetCharArray().Num() - 1)
```

<a id="sym-1043735"></a>

## UE::Private::GetIntermediateAssetName

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 119 · function

```
FString UE::Private::GetIntermediateAssetName(const UObject * RootObject,const TCHAR * Prefix)
```

AST · строки 119–126

```
121 Возвращает FPaths::ProjectSavedDir() + FString(TEXT("Temp/")) + Prefix + RootObject->GetPathName() + FString(TEXT("_snap.json"))
```

<a id="sym-1043736"></a>

## UJsonObjectGraphFunctionLibrary::Stringify

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 129 · function

```
void UJsonObjectGraphFunctionLibrary::Stringify(const TArray<UObject * > & Objects,FJsonStringifyOptions Options,FString & ResultString)
```

AST · строки 129–133

```
131 Объявляет — FUtf8String Result = UE::JsonObjectGraph::Stringify(Objects, Options);
132 Записывает в ResultString значение FString(Result)
```

<a id="sym-1043737"></a>

## UJsonObjectGraphFunctionLibrary::WritePackageToTempFile

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 135 · function

```
void UJsonObjectGraphFunctionLibrary::WritePackageToTempFile(const UObject * Object,const FString & Label,FJsonStringifyOptions Options,FString & OutFilename)
```

AST · строки 135–158

```
137 Записывает в OutFilename значение FString()
138 Если (Object == nullptr)
140   Завершает вызов без значения
143 Объявляет — const UPackage* Package = Object->GetPackage();
144 Если (Package == GetTransientPackage())
146   Вызывает UE_LOGF(LogBlueprint, Warning, "Attempted to snapshot the transient package")
147   Завершает вызов без значения
150 Объявляет — FUtf8String Result = UE::JsonObjectGraph::Stringify({Package}, Options);
151 Объявляет — FString Filename = UE::Private::GetIntermediateAssetName(Package, *Label);
152 Если (ensure(!Result.IsEmpty()))
154   Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*Filename));
155   Вызывает FileArchive->Serialize((void*)Result.GetCharArray().GetData(), Result.GetCharArray().Num() - 1)
156   Записывает в OutFilename значение MoveTemp(Filename)
```

<a id="sym-1043738"></a>

## UJsonObjectGraphFunctionLibrary::WriteBlueprintClassToTempFile

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.cpp, строка 160 · function

```
void UJsonObjectGraphFunctionLibrary::WriteBlueprintClassToTempFile(const UBlueprint * BP,const FString & Label,FJsonStringifyOptions Options,FString & OutFilename)
```

AST · строки 160–188

```
162 Записывает в OutFilename значение FString()
163 Если (BP == nullptr)
165   Завершает вызов без значения
168 Объявляет — UClass* BPGC = BP->GeneratedClass;
169 Если (BP->BlueprintType == BPTYPE_MacroLibrary || !BPGC)
172   Завершает вызов без значения
175 Если (!BPGC->GetDefaultObject(false))
177   Вызывает UE_LOGF(LogBlueprint, Warning, "Attempted to serialize class with no CDO: %ls", *BPGC->GetPathName())
178   Завершает вызов без значения
182 Обновляет Options.Flags операцией |= с EJsonStringifyFlags::FilterEditorOnlyData
183 Объявляет — FUtf8String Result = UE::JsonObjectGraph::Stringify({ BPGC, BPGC->GetDefaultObject(false) }, Options);
184 Объявляет — FString Filename = UE::Private::GetIntermediateAssetName(BP->GetPackage(), *Label);
185 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*Filename));
186 Вызывает FileArchive->Serialize((void*)Result.GetCharArray().GetData(), Result.GetCharArray().Num() - 1)
187 Записывает в OutFilename значение MoveTemp(Filename)
```

<a id="sym-1043739"></a>

## UJsonObjectGraphFunctionLibrary::Stringify

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.h, строка 36 · prototype

```
void UJsonObjectGraphFunctionLibrary::Stringify(const TArray<UObject * > & RootObjects,FJsonStringifyOptions Options,FString & ResultString)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043736)

Комментарий исходника

```
! EXPERIMENTAL ! 

Writes the provided objects to a string output, using the JsonObjectGraph format. Reachable
nested objects will be included automatically. Objects not within a root should be included in 
RootObjects if they want to be deeply represented in the result string

Examples of invocation from python:
 Print an object:
print( unreal.JsonObjectGraphFunctionLibrary.stringify([object], tuple()) )
 Print a list objects:
print( unreal.JsonObjectGraphFunctionLibrary.stringify(objects, tuple()) )
 Print an object's entire package:
print( unreal.JsonObjectGraphFunctionLibrary.stringify([unreal.EditorAssetLibrary.get_package_for_object(object)], tuple()) )

@param	RootObjects		The objects to write at the root level
@param	Options			Options controlling the written format
@param	ResultString	The objects stringified
```

<a id="sym-1043740"></a>

## UJsonObjectGraphFunctionLibrary::WritePackageToTempFile

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.h, строка 50 · prototype

```
void UJsonObjectGraphFunctionLibrary::WritePackageToTempFile(const UObject * Object,const FString & Label,FJsonStringifyOptions Options,FString & OutFilename)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043737)

Комментарий исходника

```
! EXPERIMENTAL ! 

Writes all objects in the provided object's package to a temporary file
using the JsonObjectGraph format.

@param	Object			The object whose package will be written to the file
@param	Label			A label to disambiguate the temporary file
@param	Options			Options controlling the written format
@param	OutFilename		The filename written, empty if no file written
```

<a id="sym-1043741"></a>

## UJsonObjectGraphFunctionLibrary::WriteBlueprintClassToTempFile

Source/Editor/Kismet/Private/Blueprints/JsonObjectGraphFunctionLibrary.h, строка 63 · prototype

```
void UJsonObjectGraphFunctionLibrary::WriteBlueprintClassToTempFile(const UBlueprint * BP,const FString & Label,FJsonStringifyOptions Options,FString & OutFilename)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043738)

Комментарий исходника

```
! EXPERIMENTAL ! 

Writes only the provided blueprint's Class and CDO to a temporary file
using the JsonObjectGraph format. Always excludes editor only data.

@param	BP				The blueprint to write to a file
@param	Label			A label to disambiguate the temporary file
@param	OutFilename		The filename written, empty if no file written
```

<a id="sym-1043742"></a>

## FCallStackRow::FCallStackRow

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 88 · function

```
FCallStackRow::FCallStackRow(UObject * InContextObject,const UFunction * InFunction,const FName & InScopeName,const FName & InFunctionName,int32 InScriptOffset,ECallstackLanguages InLanguage,const FText & InScopeDisplayName,const FText & InFunctionDisplayName)
```

AST · строки 88–107

```
98 Инициализирует — : ContextObject(InContextObject) , Function(InFunction) , ScopeName(InScopeName) , FunctionName(InFunctionName) , ScriptOffset(InScriptOffset) , Language(InLanguage) , ScopeDisplayName(InScopeDisplayName) , FunctionDisplayName(InFunctionDisplayName)
106 Пустое тело функции.
```

<a id="sym-1043743"></a>

## FCallStackRow::GetTextForEntry

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 121 · function

```
FText FCallStackRow::GetTextForEntry() const
```

AST · строки 121–136

```
123 Выбор ветви — switch(Language)
125   Ветка ECallstackLanguages::Blueprints
126     Возвращает FText::Format( LOCTEXT("CallStackEntry", "{0}: {1}"), ScopeDisplayName, FunctionDisplayName )
131   Ветка ECallstackLanguages::NativeCPP
132     Возвращает ScopeDisplayName
135 Возвращает FText()
```

<a id="sym-1043744"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 139 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisplayedCallstackChanged,TArray<TSharedRef<FCallStackRow>> *)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisplayedCallstackChanged,TArray<TSharedRef<FCallStackRow>> *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1043745"></a>

## SCallStackViewer::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 147 · function

```
SCallStackViewer::SLATE_BEGIN_ARGS(SCallStackViewer)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1043746"></a>

## SCallStackViewer::SLATE_END_ARGS

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 148 · prototype

```
SCallStackViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1043747"></a>

## SCallStackViewer::UpdateCallStack

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 151 · prototype

```
void SCallStackViewer::UpdateCallStack(TArray<TSharedRef<FCallStackRow>> * ScriptStack)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043766)

<a id="sym-1043748"></a>

## SCallStackViewer::CopySelectedRows

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 152 · prototype

```
void SCallStackViewer::CopySelectedRows() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043767)

<a id="sym-1043749"></a>

## SCallStackViewer::JumpToEntry

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 153 · prototype

```
void SCallStackViewer::JumpToEntry(TSharedRef<FCallStackRow> Entry)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043768)

<a id="sym-1043750"></a>

## SCallStackViewer::JumpToSelectedEntry

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 154 · prototype

```
void SCallStackViewer::JumpToSelectedEntry()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043769)

<a id="sym-1043751"></a>

## SCallStackViewer::OnKeyDown

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 157 · prototype

```
FReply SCallStackViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043770)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1043752"></a>

## SCallStackViewerTableRow::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 171 · function

```
SCallStackViewerTableRow::SLATE_BEGIN_ARGS(SCallStackViewerTableRow)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1043753"></a>

## SCallStackViewerTableRow::SLATE_END_ARGS

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 172 · function

```
SCallStackViewerTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 172–193

```
176 Записывает в CallStackEntry значение InEntry
177 Записывает в Owner значение InOwner
178 Вызывает SMultiColumnTableRow< TSharedRef<FCallStackRow> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
180 Объявляет — TSharedPtr<FCallStackRow> EntryPinned = InEntry.Pin();
181 Если (EntryPinned.IsValid())
183   Выбор ветви — switch(EntryPinned->Language)
185     Ветка ECallstackLanguages::Blueprints
186       Вызывает SetEnabled(true)
187       Выходит из ближайшего цикла или switch — break;
188     Ветка ECallstackLanguages::NativeCPP
189       Вызывает SetEnabled(false)
190       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1043754"></a>

## SCallStackViewerTableRow::GenerateWidgetForColumn

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 195 · function

```
TSharedRef<SWidget> SCallStackViewerTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 195–288

```
197 Объявляет — TSharedPtr<FCallStackRow> CallStackEntryPinned = CallStackEntry.Pin();
199 Если (InColumnName == TEXT("ProgramCounter") || !CallStackEntryPinned.IsValid())
201   Объявляет — TSharedPtr<SCallStackViewer> OwnerPinned = Owner.Pin();
202   Если (CallStackEntryPinned.IsValid() && OwnerPinned.IsValid())
204     Объявляет — TSharedPtr<SImage> Icon;
205     Если (OwnerPinned->CallStackSource->Num() > 0 && (*OwnerPinned->CallStackSource)[0] == CallStackEntryPinned)
207       Записывает в Icon значение SNew(SImage) .Image(FAppStyle::GetBrush("Kismet.CallStackViewer.CurrentStackFrame")) .ColorAndOpacity( FAppStyle::GetColor("Kismet.CallStackViewer.CurrentStackFrameColor") )
211     Иначе
213       Объявляет — const auto NavigationTrackerVisibility = [](TWeakPtr<SCallStackViewer> InOwner, TWeakPtr<FCallStackRow> InCallStackEntry) -> EVisibility { TSharedPtr<SCallStackViewer> InOwnerPinned = InOwner.Pin(); TSharedPtr<FCallStackRow> InCallStackEntryPinned = InCallStackEntry.Pin(); if(InOwnerPinned.IsValid() && InCallStackEntryPinned.IsValid() && InOwnerPinned->LastFrameNavigatedTo == InCallStackEntryPinned) { return EVisibility::Visible; } return EVisibility::Hidden; };
225       Записывает в Icon значение SNew(SImage) .Image(FAppStyle::GetBrush("Kismet.CallStackViewer.CurrentStackFrame")) .ColorAndOpacity( FAppStyle::GetColor("Kismet.CallStackViewer.LastStackFrameNavigatedToColor") ) .Visibility( TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(NavigationTrackerVisibility, Owner, CallStackEntry)) )
233     Если (Icon.IsValid())
235       Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 2, 2, 2) [ Icon.ToSharedRef() ]
244   Возвращает SNew(SBox)
246 Иначе
246   Если ( InColumnName == TEXT("FunctionName"))
248     Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 2, 2, 2) [ SNew(STextBlock) .Text( CallStackEntryPinned->GetTextForEntry() ) ]
260   Иначе
260     Если (InColumnName == TEXT("Language"))
262       Объявляет — FText Language;
263       Выбор ветви — switch( CallStackEntryPinned->Language)
265         Ветка ECallstackLanguages::Blueprints
266           Записывает в Language значение LOCTEXT("BlueprintsLanguageName", "Blueprints")
267           Выходит из ближайшего цикла или switch — break;
268         Ветка ECallstackLanguages::NativeCPP
269           Записывает в Language значение LOCTEXT("CPPLanguageName", "C++")
270           Выходит из ближайшего цикла или switch — break;
273       Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 2, 2, 2) [ SNew(STextBlock) .Text(Language) ]
282     Иначе
284       Вызывает ensure(false)
285       Возвращает SNew(STextBlock) .Text(LOCTEXT("UnexpectedColumn", "Unexpected Column"))
```

<a id="sym-1043755"></a>

## SCallStackViewerTableRow::GenerateWidgetForColumn::__anone16929960102

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 214 · function

```
EVisibility SCallStackViewerTableRow::GenerateWidgetForColumn::__anone16929960102(TWeakPtr<SCallStackViewer> InOwner, TWeakPtr<FCallStackRow> InCallStackEntry)
```

Лямбда AST · строки 214–223

```
213 Захват лямбды — []
215 Объявляет — TSharedPtr<SCallStackViewer> InOwnerPinned = InOwner.Pin();
216 Объявляет — TSharedPtr<FCallStackRow> InCallStackEntryPinned = InCallStackEntry.Pin();
217 Если (InOwnerPinned.IsValid() && InCallStackEntryPinned.IsValid() && InOwnerPinned->LastFrameNavigatedTo == InCallStackEntryPinned)
219   Возвращает EVisibility::Visible
222 Возвращает EVisibility::Hidden
```

<a id="sym-1043756"></a>

## SCallStackViewerTableRow::OnMouseButtonUp

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 290 · function

```
FReply SCallStackViewerTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 290–301

```
294 Объявляет — TSharedPtr<SCallStackViewer> OwnerPinned = Owner.Pin();
295 Если (OwnerPinned.IsValid())
297   Записывает в OwnerPinned->LastFrameClickedOn значение CallStackEntry
300 Возвращает SMultiColumnTableRow< TSharedRef<FCallStackRow> >::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1043757"></a>

## SCallStackViewer::Construct

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 308 · function

```
void SCallStackViewer::Construct(const FArguments & InArgs,TArray<TSharedRef<FCallStackRow>> * InCallStackSource)
```

AST · строки 308–469

```
310 Записывает в CommandList значение MakeShareable( new FUICommandList )
311 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP( this, &SCallStackViewer::CopySelectedRows ), // we need to override the default 'can execute' because we want to be available during debugging: FCanExecuteAction::CreateStatic( [](){ return true; } ) )
318 Записывает в CallStackSource значение InCallStackSource
322 Объявляет — const auto RowGenerator = [](TSharedRef< FCallStackRow > Entry, const TSharedRef<STableViewBase>& TableOwner, TWeakPtr<SCallStackViewer> ControlOwner) -> TSharedRef< ITableRow > { return SNew(SCallStackViewerTableRow, Entry, ControlOwner, TableOwner); };
327 Объявляет — const auto ContextMenuOpened = [](TWeakPtr<FUICommandList> InCommandList, TWeakPtr<SCallStackViewer> ControlOwnerWeak) -> TSharedPtr<SWidget> { const bool CloseAfterSelection = true; FMenuBuilder MenuBuilder( CloseAfterSelection, InCommandList.Pin() ); TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin(); if(ControlOwner.IsValid()) { MenuBuilder.AddMenuEntry( LOCTEXT("GoToDefinition", "Go to Function Definition"), LOCTEXT("GoToDefinitionTooltip", "Opens the Blueprint that declares the function"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlOwner.ToSharedRef(), &SCallStackViewer::JumpToSelectedEntry), FCanExecuteAction::CreateStatic( [](){ return true; } ) ) ); } MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy); return MenuBuilder.MakeWidget(); };
349 Объявляет — const auto ChildrenAccessor = [](TSharedRef<FCallStackRow> InTreeItem, TArray< TSharedRef< FCallStackRow > >& OutChildren) { };
353 Объявляет — const auto EmptyWarningVisibility = [](TWeakPtr<SCallStackViewer> ControlOwnerWeak) -> EVisibility { TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin(); if( ControlOwner.IsValid() && ControlOwner->CallStackSource && ControlOwner->CallStackSource->Num() > 0) { return EVisibility::Hidden; } return EVisibility::Visible; };
365 Объявляет — const auto StaleCallStackWarning = [](TWeakPtr<SCallStackViewer> ControlOwnerWeak)->FText { TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin(); if (ControlOwner.IsValid() && ControlOwner->CallStackSource && ControlOwner->CallStackSource->Num() > 0) { if (!GUnrealEd->PlayWorld) { return LOCTEXT("SessionOver", "Warning: The session has ended and therefore the displayed call stack is out of date"); } if (!GUnrealEd->PlayWorld->bDebugPauseExecution) { return LOCTEXT("CurrentlyRunning", "Warning: The game is currently running - the callstack will be updated when excution is paused"); } } return FText(); };
384 Объявляет — const auto CallStackViewIsEnabled = [](TWeakPtr<SCallStackViewer> ControlOwnerWeak) -> bool { TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin(); if(ControlOwner.IsValid() && ControlOwner->CallStackSource && ControlOwner->CallStackSource->Num() > 0) { return true; } return false; };
397 Объявляет — TSharedRef<SCallStackViewer> SelfTyped = StaticCastSharedRef<SCallStackViewer>(AsShared());
398 Объявляет — TWeakPtr<SCallStackViewer> SelfWeak = SelfTyped;
399 Объявляет — TWeakPtr<FUICommandList> CommandListWeak = CommandList;
401 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CallStackTreeWidget, SCallStackTree) .TreeItemsSource(CallStackSource) .OnGenerateRow(SCallStackTree::FOnGenerateRow::CreateStatic(RowGenerator, SelfWeak)) .OnGetChildren(SCallStackTree::FOnGetChildren::CreateStatic(ChildrenAccessor)) .OnMouseButtonDoubleClick(SCallStackTree::FOnMouseButtonClick::CreateSP(SelfTyped, &SCallStackViewer::JumpToEntry)) .OnContextMenuOpening(FOnContextMenuOpening::CreateStatic(ContextMenuOpened, CommandListWeak, SelfWeak)) .IsEnabled( TAttribute<bool>::Create( TAttribute<bool>::FGetter::CreateStatic(CallStackViewIsEnabled, SelfWeak) ) ) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(TEXT("ProgramCounter")) .DefaultLabel(FText::GetEmpty()) .FixedWidth(16.f) +SHeaderRow::Column(TEXT("FunctionName")) .FillWidth(.8f) .DefaultLabel(LOCTEXT("FunctionName", "Function Name")) +SHeaderRow::Column(TEXT("Language")) .DefaultLabel(LOCTEXT("Language", "Language")) .FillWidth(.15f) ) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text( TAttribute<FText>::Create( TAttribute<FText>::FGetter::CreateStatic(StaleCallStackWarning, SelfWeak) ) ) .ColorAndOpacity(FLinearColor::Yellow) .Justification(ETextJustify::Center) ] ] +SOverlay::Slot() .Padding(32.f) [ SNew(STextBlock) .Text( LOCTEXT("NoCallStack", "No call stack to display - set a breakpoint and Play in Editor") ) .Justification(ETextJustify::Center) .Visibility( TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateStatic(EmptyWarningVisibility, SelfWeak) ) ) ] ] ]
468 Вызывает ListSubscribers.AddSP(StaticCastSharedRef<SCallStackViewer>(AsShared()), &SCallStackViewer::UpdateCallStack)
```

<a id="sym-1043758"></a>

## SCallStackViewer::Construct::__anone16929960202

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 315 · function

```
SCallStackViewer::Construct::__anone16929960202()
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — []
315 Возвращает true
```

<a id="sym-1043759"></a>

## SCallStackViewer::Construct::__anone16929960302

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 323 · function

```
TSharedRef<ITableRow> SCallStackViewer::Construct::__anone16929960302(TSharedRef< FCallStackRow > Entry, const TSharedRef<STableViewBase>& TableOwner, TWeakPtr<SCallStackViewer> ControlOwner)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — []
324 Возвращает SNew(SCallStackViewerTableRow, Entry, ControlOwner, TableOwner)
```

<a id="sym-1043760"></a>

## SCallStackViewer::Construct::__anone16929960402

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 328 · function

```
TSharedPtr<SWidget> SCallStackViewer::Construct::__anone16929960402(TWeakPtr<FUICommandList> InCommandList, TWeakPtr<SCallStackViewer> ControlOwnerWeak)
```

Лямбда AST · строки 328–346

```
327 Захват лямбды — []
329 Объявляет — const bool CloseAfterSelection = true;
330 Объявляет — FMenuBuilder MenuBuilder( CloseAfterSelection, InCommandList.Pin() );
331 Объявляет — TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin();
332 Если (ControlOwner.IsValid())
334   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GoToDefinition", "Go to Function Definition"), LOCTEXT("GoToDefinitionTooltip", "Opens the Blueprint that declares the function"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlOwner.ToSharedRef(), &SCallStackViewer::JumpToSelectedEntry), FCanExecuteAction::CreateStatic( [](){ return true; } ) ) )
344 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
345 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1043761"></a>

## SCallStackViewer::Construct::__anone16929960402::__anone16929960502

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 340 · function

```
SCallStackViewer::Construct::__anone16929960402::__anone16929960502()
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — []
340 Возвращает true
```

<a id="sym-1043762"></a>

## SCallStackViewer::Construct::__anone16929960602

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 350 · function

```
SCallStackViewer::Construct::__anone16929960602(TSharedRef<FCallStackRow> InTreeItem, TArray< TSharedRef< FCallStackRow > >& OutChildren)
```

Лямбда AST · строки 350–351

```
349 Захват лямбды — []
350 Пустое тело функции.
```

<a id="sym-1043763"></a>

## SCallStackViewer::Construct::__anone16929960702

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 354 · function

```
EVisibility SCallStackViewer::Construct::__anone16929960702(TWeakPtr<SCallStackViewer> ControlOwnerWeak)
```

Лямбда AST · строки 354–363

```
353 Захват лямбды — []
355 Объявляет — TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin();
356 Если ( ControlOwner.IsValid() && ControlOwner->CallStackSource && ControlOwner->CallStackSource->Num() > 0)
360   Возвращает EVisibility::Hidden
362 Возвращает EVisibility::Visible
```

<a id="sym-1043764"></a>

## SCallStackViewer::Construct::__anone16929960802

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 366 · function

```
FText SCallStackViewer::Construct::__anone16929960802(TWeakPtr<SCallStackViewer> ControlOwnerWeak)
```

Лямбда AST · строки 366–382

```
365 Захват лямбды — []
367 Объявляет — TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin();
368 Если (ControlOwner.IsValid() && ControlOwner->CallStackSource && ControlOwner->CallStackSource->Num() > 0)
372   Если (!GUnrealEd->PlayWorld)
374     Возвращает LOCTEXT("SessionOver", "Warning: The session has ended and therefore the displayed call stack is out of date")
376   Если (!GUnrealEd->PlayWorld->bDebugPauseExecution)
378     Возвращает LOCTEXT("CurrentlyRunning", "Warning: The game is currently running - the callstack will be updated when excution is paused")
381 Возвращает FText()
```

<a id="sym-1043765"></a>

## SCallStackViewer::Construct::__anone16929960902

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 385 · function

```
bool SCallStackViewer::Construct::__anone16929960902(TWeakPtr<SCallStackViewer> ControlOwnerWeak)
```

Лямбда AST · строки 385–394

```
384 Захват лямбды — []
386 Объявляет — TSharedPtr<SCallStackViewer> ControlOwner = ControlOwnerWeak.Pin();
387 Если (ControlOwner.IsValid() && ControlOwner->CallStackSource && ControlOwner->CallStackSource->Num() > 0)
391   Возвращает true
393 Возвращает false
```

<a id="sym-1043766"></a>

## SCallStackViewer::UpdateCallStack

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 471 · function

```
void SCallStackViewer::UpdateCallStack(TArray<TSharedRef<FCallStackRow>> * ScriptStack)
```

Передаёт управление CallStackTreeWidget->RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает CallStackTreeWidget->RequestTreeRefresh()
```

<a id="sym-1043767"></a>

## SCallStackViewer::CopySelectedRows

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 476 · function

```
void SCallStackViewer::CopySelectedRows() const
```

AST · строки 476–497

```
478 Объявляет — FString StringToCopy;
481 Если (CallStackSource)
483   Перебор — for(const TSharedRef<FCallStackRow>& Item : *CallStackSource)
485     Если (CallStackTreeWidget->IsItemSelected(Item))
487       Вызывает StringToCopy.Append(Item->GetTextForEntry().ToString())
488       Вызывает StringToCopy.Append(TEXT("\r\n"))
493 Если ( !StringToCopy.IsEmpty() )
495   Вызывает FPlatformApplicationMisc::ClipboardCopy(*StringToCopy)
```

<a id="sym-1043768"></a>

## SCallStackViewer::JumpToEntry

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 499 · function

```
void SCallStackViewer::JumpToEntry(TSharedRef<FCallStackRow> Entry)
```

AST · строки 499–516

```
501 Записывает в LastFrameNavigatedTo значение Entry
503 Объявляет — const UFunction* Function = Entry->Function.Get();
504 Если (Function)
506   Объявляет — UEdGraphNode* Node = FKismetDebugUtilities::FindSourceNodeForCodeLocation(Entry->ContextObject.Get(), Function, Entry->ScriptOffset, true);
507   Если (Node)
509     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Node)
511   Иначе
513     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Function)
```

<a id="sym-1043769"></a>

## SCallStackViewer::JumpToSelectedEntry

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 518 · function

```
void SCallStackViewer::JumpToSelectedEntry()
```

AST · строки 518–535

```
520 Объявляет — TSharedPtr<FCallStackRow> LastFrameClickedOnPinned = LastFrameClickedOn.Pin();
521 Если (LastFrameClickedOnPinned.IsValid())
523   Вызывает JumpToEntry(LastFrameClickedOnPinned.ToSharedRef())
525 Иначе
525   Если (CallStackSource)
527     Перебор — for(const TSharedRef<FCallStackRow>& Item : *CallStackSource)
529       Если (CallStackTreeWidget->IsItemSelected(Item))
531         Вызывает JumpToEntry(Item)
```

<a id="sym-1043770"></a>

## SCallStackViewer::OnKeyDown

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 537 · function

```
FReply SCallStackViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 537–544

```
539 Если (CommandList->ProcessCommandBindings(InKeyEvent))
541   Возвращает FReply::Handled()
543 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1043771"></a>

## CallStackViewer::UpdateDisplayedCallstack

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 549 · function

```
void CallStackViewer::UpdateDisplayedCallstack(TArrayView<const FFrame * const> ScriptStack)
```

AST · строки 549–620

```
551 Вызывает Private_CallStackSource.Empty()
552 Если (ScriptStack.Num() > 0)
554   Цикл — for (int32 I = ScriptStack.Num() - 1; I >= 0; --I)
556     Объявляет — const FFrame* StackNode = ScriptStack[I];
558     Объявляет — bool bExactClass = false;
559     Объявляет — bool bAnyPackage = true;
560     Объявляет — UClass* SourceClass = Cast<UClass>(StackNode->Node->GetOuter());
563     Объявляет — FText ScopeDisplayName = SourceClass ? FText::FromString(FBlueprintEditorUtils::GetClassNameWithoutSuffix(SourceClass)) : FText::FromName(StackNode->Node->GetOuter()->GetFName());
564     Объявляет — FText FunctionDisplayName = FText::FromName(StackNode->Node->GetFName());
565     Если (SourceClass)
567       Если (const UBlueprint* SourceBP = Cast<UBlueprint>(SourceClass->ClassGeneratedBy))
569         Если ( StackNode->Node->GetFName() == FBlueprintEditorUtils::GetUbergraphFunctionName(SourceBP))
571           Записывает в FunctionDisplayName значение LOCTEXT("EventGraphCallStackName", "Event Graph")
573         Иначе
575           Объявляет — UEdGraphNode* Node = FKismetDebugUtilities::FindSourceNodeForCodeLocation(StackNode->Object, StackNode->Node, 0, true);
576           Если (Node)
578             Записывает в FunctionDisplayName значение Node->GetNodeTitle(ENodeTitleType::ListView)
584     Объявляет — int32 ScriptOffset = UE_PTRDIFF_TO_INT32(StackNode->Code - StackNode->Node->Script.GetData() - 1);
585     Вызывает Private_CallStackSource.Add( MakeShared<FCallStackRow>( StackNode->Object, StackNode->Node, StackNode->Node->GetOuter()->GetFName(), StackNode->Node->GetFName(), ScriptOffset, ECallstackLanguages::Blueprints, ScopeDisplayName, FunctionDisplayName ) )
600     Если (StackNode->PreviousFrame == nullptr)
602       Вызывает Private_CallStackSource.Add( MakeShared<FCallStackRow>( nullptr, nullptr, FName(), FName(), 0, ECallstackLanguages::NativeCPP, LOCTEXT("NativeCodeLabel", "Native Code"), FText() ) )
619 Вызывает ListSubscribers.Broadcast(&Private_CallStackSource)
```

<a id="sym-1043772"></a>

## CallStackViewer::GetTabName

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 622 · function

```
FName CallStackViewer::GetTabName()
```

AST · строки 622–626

```
624 Объявляет — const FName TabName = TEXT("CallStackViewer");
625 Возвращает TabName
```

<a id="sym-1043773"></a>

## CallStackViewer::RegisterTabSpawner

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 628 · function

```
void CallStackViewer::RegisterTabSpawner(FTabManager & TabManager)
```

AST · строки 628–664

```
630 Объявляет — const auto SpawnCallStackViewTab = []( const FSpawnTabArgs& Args ) { static const FName ToolbarName = TEXT("Kismet.DebuggingViewToolBar"); FToolMenuContext MenuContext(FPlayWorldCommands::GlobalPlayWorldActions); TSharedRef<SWidget> ToolbarWidget = UToolMenus::Get()->GenerateWidget(ToolbarName, MenuContext); return SNew(SDockTab) .TabRole( ETabRole::PanelTab ) .Label( LOCTEXT("TabTitle", "Call Stack") ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("NoBorder") ) ) [ ToolbarWidget ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush") ) [ SNew(SCallStackViewer, &Private_CallStackSource) ] ] ]; };
661 Вызывает TabManager.RegisterTabSpawner(CallStackViewer::GetTabName(), FOnSpawnTab::CreateStatic(SpawnCallStackViewTab) ) .SetDisplayName( LOCTEXT("TabTitle", "Call Stack") ) .SetTooltipText( LOCTEXT("TooltipText", "Open the Call Stack tab") )
```

<a id="sym-1043774"></a>

## CallStackViewer::RegisterTabSpawner::__anone16929960a02

Source/Editor/Kismet/Private/CallStackViewer.cpp, строка 631 · function

```
CallStackViewer::RegisterTabSpawner::__anone16929960a02( const FSpawnTabArgs& Args )
```

Лямбда AST · строки 631–659

```
630 Захват лямбды — []
632 Объявляет — static const FName ToolbarName = TEXT("Kismet.DebuggingViewToolBar");
633 Объявляет — FToolMenuContext MenuContext(FPlayWorldCommands::GlobalPlayWorldActions);
634 Объявляет — TSharedRef<SWidget> ToolbarWidget = UToolMenus::Get()->GenerateWidget(ToolbarName, MenuContext);
635 Возвращает SNew(SDockTab) .TabRole( ETabRole::PanelTab ) .Label( LOCTEXT("TabTitle", "Call Stack") ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("NoBorder") ) ) [ ToolbarWidget ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush") ) [ SNew(SCallStackViewer, &Private_CallStackSource) ] ] ]
```

<a id="sym-1043775"></a>

## PrintBatchProcessCommandletUsage

Source/Editor/Kismet/Private/Commandlets/BatchProcessCommandlet.cpp, строка 11 · function

```
void PrintBatchProcessCommandletUsage()
```

Передаёт управление UE_LOGF с аргументами LogBatchProcess, Display, "Repro command: UnrealEditor ProjectName -run=BatchProcessCommandlet Jobs.json [-resultsfile=Path/To/results.txt] [-numworkers=N]". Сам вызов записан как отдельная инструкция.

AST · строки 11–15

```
13 Вызывает UE_LOGF(LogBatchProcess, Display, "Repro command: UnrealEditor ProjectName -run=BatchProcessCommandlet Jobs.json [-resultsfile=Path/To/results.txt] [-numworkers=N]")
```

<a id="sym-1043776"></a>

## UBatchProcessCommandlet::UBatchProcessCommandlet

Source/Editor/Kismet/Private/Commandlets/BatchProcessCommandlet.cpp, строка 17 · function

```
UBatchProcessCommandlet::UBatchProcessCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1043777"></a>

## UBatchProcessCommandlet::Main

Source/Editor/Kismet/Private/Commandlets/BatchProcessCommandlet.cpp, строка 22 · function

```
int32 UBatchProcessCommandlet::Main(const FString & Params)
```

AST · строки 22–102

```
24 Объявляет — TArray<FString> Tokens;
25 Объявляет — TArray<FString> Switches;
26 Объявляет — TMap<FString, FString> ParamsMap;
27 Вызывает UCommandlet::ParseCommandLine(*Params, Tokens, Switches, ParamsMap)
29 Если (Tokens.Num() != 1)
31   Вызывает PrintBatchProcessCommandletUsage()
32   Возвращает -1
35 Объявляет — FString JobJson;
36 Если (!FFileHelper::LoadFileToString(JobJson, *Tokens[0]))
38   Вызывает UE_LOGF(LogBatchProcess, Error, "Failed to read job file: %ls", *Tokens[0])
39   Возвращает -1
42 Объявляет — UE::Private::FBatchRunOptions Options;
43 Записывает в Options.ClientAddress значение ParamsMap.Find(TEXT("launchforclient"))
44 Записывает в Options.NumWorkers значение ParamsMap.Contains(TEXT("numworkers")) ? FMath::Max(1, FCString::Atoi(*ParamsMap[TEXT("numworkers")])) : 0
48 Объявляет — const UE::Private::FBatchRunResult RunResult = UE::Private::RunBatchFromJson(JobJson, Options);
50 Если (RunResult.bHasCoordinatorErrors)
52   Вызывает UE_LOGF(LogBatchProcess, Error, "%ls", *RunResult.CoordinatorErrorString)
53   Возвращает -1
57 Объявляет — FString ResultsFile;
58 Если (const FString* Override = ParamsMap.Find(TEXT("resultsfile")))
60   Записывает в ResultsFile значение *Override
62 Иначе
64   Записывает в ResultsFile значение FPaths::ProjectSavedDir() / TEXT("MultiprocessResults") / TEXT("results.txt")
66 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(ResultsFile), /*Tree=*/true)
68 Объявляет — int32 NumFailed = 0;
69 Объявляет — TArray<FString> FailLines;
70 Объявляет — TArray<FString> PassLines;
71 Цикл — for (int32 Idx = 0; Idx < RunResult.Jobs.Num(); ++Idx)
73   Объявляет — const FBatchJobResult& Job = RunResult.Jobs[Idx];
74   Объявляет — const FString Output = !Job.Output.IsEmpty() ? Job.Output : FString::Printf(TEXT("(no output) arg: %s"), *Job.ArgumentSummary);
77   Объявляет — FString Line = FString::Printf(TEXT("[%s job %4d]  %s"), Job.bEncounteredError ? TEXT("FAIL") : TEXT("PASS"), Idx, *Output);
79   Если (Job.bEncounteredError)
81     Операция — ++NumFailed
82     Вызывает FailLines.Add(MoveTemp(Line))
84   Иначе
86     Вызывает PassLines.Add(MoveTemp(Line))
90 Объявляет — TArray<FString> AllLines;
91 Вызывает AllLines.Append(MoveTemp(FailLines))
92 Вызывает AllLines.Append(MoveTemp(PassLines))
93 Вызывает AllLines.Add(FString::Printf(TEXT("\n--- %d total | %d passed | %d failed ---"), RunResult.Jobs.Num(), RunResult.Jobs.Num() - NumFailed, NumFailed))
95 Вызывает FFileHelper::SaveStringArrayToFile(AllLines, *ResultsFile)
97 Вызывает UE_LOGF(LogBatchProcess, Display, "Results: %d/%d passed  —  report: %ls", RunResult.Jobs.Num() - NumFailed, RunResult.Jobs.Num(), *ResultsFile)
101 Возвращает NumFailed > 0 ? -1 : 0
```

<a id="sym-1043778"></a>

## UBatchProcessCommandlet::UBatchProcessCommandlet

Source/Editor/Kismet/Private/Commandlets/BatchProcessCommandlet.h, строка 15 · prototype

```
UBatchProcessCommandlet::UBatchProcessCommandlet(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043776)

<a id="sym-1043779"></a>

## UBatchProcessCommandlet::Main

Source/Editor/Kismet/Private/Commandlets/BatchProcessCommandlet.h, строка 18 · prototype

```
int32 UBatchProcessCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043777)

Комментарий исходника

```
Begin UCommandlet Interface
```

<a id="sym-1043780"></a>

## UE::Private::PrintBatchWorkerCommandletUsage

Source/Editor/Kismet/Private/Commandlets/BatchWorkerCommandlet.cpp, строка 12 · prototype

```
void UE::Private::PrintBatchWorkerCommandletUsage()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043781)

<a id="sym-1043781"></a>

## UE::Private::PrintBatchWorkerCommandletUsage

Source/Editor/Kismet/Private/Commandlets/BatchWorkerCommandlet.cpp, строка 15 · function

```
void UE::Private::PrintBatchWorkerCommandletUsage()
```

Границы Ctags · строки 15–19

```
17 Вызывает UE_LOGF(LogBatchProcess, Display, "UnrealEditor ProjectName -run=BatchWorkerCommandlet <CoordinatorIP> <WorkerId>")
18 Вызывает UE_LOGF(LogBatchProcess, Display, "  or: -run=BatchWorkerCommandlet -singlecommand='{\"function\":\"...\",\"arguments\":[{...}]}'")
```

<a id="sym-1043782"></a>

## UBatchWorkerCommandlet::UBatchWorkerCommandlet

Source/Editor/Kismet/Private/Commandlets/BatchWorkerCommandlet.cpp, строка 21 · function

```
UBatchWorkerCommandlet::UBatchWorkerCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1043783"></a>

## UBatchWorkerCommandlet::Main

Source/Editor/Kismet/Private/Commandlets/BatchWorkerCommandlet.cpp, строка 26 · function

```
int32 UBatchWorkerCommandlet::Main(const FString & Params)
```

AST · строки 26–77

```
28 Объявляет — TArray<FString> Tokens;
29 Объявляет — TArray<FString> Switches;
30 Объявляет — TMap<FString, FString> ParamsMap;
31 Вызывает UCommandlet::ParseCommandLine(*Params, Tokens, Switches, ParamsMap)
34 Если (const FString* SingleCommand = ParamsMap.Find(TEXT("singlecommand")))
36   Объявляет — const bool bOk = FBatchProcessWorker::RunSingleCommand(*SingleCommand);
37   Возвращает bOk ? 0 : -1
40 Если (Tokens.Num() > 2 || Tokens.Num() == 0)
42   Вызывает UE::Private::PrintBatchWorkerCommandletUsage()
43   Возвращает -1
46 Объявляет — FBatchProcessWorker Worker;
48 Объявляет — FString CoordinatorAddrStr;
49 Объявляет — int32 WorkerId = 0;
50 Если (Tokens.Num() == 1)
53   Объявляет — const bool bLocalCoordinatorLaunched = Worker.LaunchLocalCoordinator(Tokens[0], CoordinatorAddrStr);
54   Если (!bLocalCoordinatorLaunched)
56     Возвращает -1
59 Иначе
61   Записывает в CoordinatorAddrStr значение Tokens[0]
62   Записывает в WorkerId значение FCString::Atoi(*Tokens[1])
65 Объявляет — uint32 CoordinatorPid = 0;
66 Если (const FString* PidStr = ParamsMap.Find(TEXT("coordinatorpid")))
68   Записывает в CoordinatorPid значение (uint32)FCString::Atoi64(**PidStr)
71 Объявляет — const bool bSucceeded = Worker.PerformWork(CoordinatorAddrStr, WorkerId, CoordinatorPid);
72 Если (!bSucceeded)
74   Вызывает UE_LOGF(LogBatchProcess, Error, "Worker failed")
76 Возвращает bSucceeded ? 0 : -1
```

<a id="sym-1043784"></a>

## UBatchWorkerCommandlet::UBatchWorkerCommandlet

Source/Editor/Kismet/Private/Commandlets/BatchWorkerCommandlet.h, строка 15 · prototype

```
UBatchWorkerCommandlet::UBatchWorkerCommandlet(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043782)

<a id="sym-1043785"></a>

## UBatchWorkerCommandlet::Main

Source/Editor/Kismet/Private/Commandlets/BatchWorkerCommandlet.h, строка 18 · prototype

```
int32 UBatchWorkerCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043783)

Комментарий исходника

```
Begin UCommandlet Interface
```

<a id="sym-1043786"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 99 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintDebugTreeView,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1043787"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 130 · function

```
__anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::SLATE_BEGIN_ARGS(SKismetDebugTreePropertyValueWidget)
```

AST · строки 130–133

```
131 Инициализирует — : _PropertyInfo(nullptr) , _TreeItem(nullptr)
133 Пустое тело функции.
```

<a id="sym-1043788"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::Construct

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 142 · function

```
void __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::Construct(const FArguments & InArgs,TSharedPtr<FString> InSearchString)
```

AST · строки 142–216

```
144 Записывает в PropertyInfo значение InArgs._PropertyInfo
145 Записывает в TreeItem значение InArgs._TreeItem
146 Вызывает check(TreeItem.IsValid())
148 Объявляет — TSharedPtr<FPropertyInstanceInfo> Data = PropertyInfo.Get();
149 Если (Data.IsValid())
151   Если (Data->Property->IsA<FObjectProperty>() || Data->Property->IsA<FInterfaceProperty>())
153     Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &SKismetDebugTreePropertyValueWidget::GetObjectValueText) .HighlightText(this, &SKismetDebugTreePropertyValueWidget::GetHighlightText, InSearchString) [ SNew(STextBlock) .ToolTipText(this, &SKismetDebugTreePropertyValueWidget::GetValueTooltipText) .Text(this, &SKismetDebugTreePropertyValueWidget::GetObjectValueText) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(2.0f, 1.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .ToolTipText(this, &SKismetDebugTreePropertyValueWidget::GetClassLinkTooltipText) .Text(this, &SKismetDebugTreePropertyValueWidget::GetObjectClassText) .OnNavigate(this, &SKismetDebugTreePropertyValueWidget::OnNavigateToClass) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(2.0f, 1.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ObjectValueEnd", ")")) ] ]
201   Иначе
203     Операция — ChildSlot [ SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &SKismetDebugTreePropertyValueWidget::GetDescription) .HighlightText(this, &SKismetDebugTreePropertyValueWidget::GetHighlightText, InSearchString) [ SNew(STextBlock) .ToolTipText(this, &SKismetDebugTreePropertyValueWidget::GetDescription) .Text(this, &SKismetDebugTreePropertyValueWidget::GetDescription) ] ]
```

<a id="sym-1043789"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 220 · function

```
FText __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetDescription() const
```

Возвращает результат TreeItem->GetDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает TreeItem->GetDescription()
```

<a id="sym-1043790"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetHighlightText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 225 · function

```
FText __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetHighlightText(TSharedPtr<FString> InSearchString) const
```

Возвращает результат TreeItem->GetHighlightText с аргументами InSearchString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает TreeItem->GetHighlightText(InSearchString)
```

<a id="sym-1043791"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetObjectValueText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 230 · function

```
FText __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetObjectValueText() const
```

AST · строки 230–242

```
232 Объявляет — TSharedPtr<FPropertyInstanceInfo> Data = PropertyInfo.Get();
233 Если (Data.IsValid())
235   Если (const UObject* Object = Data->Object.Get())
237     Возвращает FText::Format(LOCTEXT("ObjectValueBegin", "{0} (Class: "), FText::FromString(Object->GetName()))
241 Возвращает LOCTEXT("UnknownObjectValueBegin", "[Unknown] (Class: ")
```

<a id="sym-1043792"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetValueTooltipText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 244 · function

```
FText __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetValueTooltipText() const
```

AST · строки 244–259

```
246 Объявляет — TSharedPtr<FPropertyInstanceInfo> Data = PropertyInfo.Get();
247 Если (Data.IsValid())
250   Если (const UObject* Object = Data->Object.Get())
252     Возвращает FText::Format(LOCTEXT("ObjectValueTooltip", "{0}\nClass: {1}"), FText::FromString(Object->GetFullName()), FText::FromString(Object->GetClass()->GetFullName()))
258 Возвращает GetDescription()
```

<a id="sym-1043793"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetClassLinkTooltipText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 261 · function

```
FText __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetClassLinkTooltipText() const
```

AST · строки 261–284

```
263 Объявляет — TSharedPtr<FPropertyInstanceInfo> Data = PropertyInfo.Get();
264 Если (Data.IsValid())
266   Если (const UObject* Object = Data->Object.Get())
268     Если (UClass* Class = Object->GetClass())
270       Если (UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy))
272         Возвращает LOCTEXT("OpenBlueprintClass", "Opens this Class in the Blueprint Editor")
274       Иначе
277         Возвращает LOCTEXT("OpenNativeClass", "Navigates to this class' source file")
283 Возвращает LOCTEXT("UnknownClassName", "[Unknown]")
```

<a id="sym-1043794"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetObjectClassText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 286 · function

```
FText __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::GetObjectClassText() const
```

AST · строки 286–298

```
288 Объявляет — TSharedPtr<FPropertyInstanceInfo> Data = PropertyInfo.Get();
289 Если (Data.IsValid())
291   Если (const UObject* Object = Data->Object.Get())
293     Возвращает FText::FromString(Object->GetClass()->GetName())
297 Возвращает LOCTEXT("UnknownClassName", "[Unknown]")
```

<a id="sym-1043795"></a>

## __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::OnNavigateToClass

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 300 · function

```
void __anon4a0a141f0111::SKismetDebugTreePropertyValueWidget::OnNavigateToClass() const
```

AST · строки 300–321

```
302 Объявляет — TSharedPtr<FPropertyInstanceInfo> Data = PropertyInfo.Get();
303 Если (Data.IsValid())
305   Если (const UObject* Object = Data->Object.Get())
307     Если (UClass* Class = Object->GetClass())
309       Если (UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy))
311         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
313       Иначе
316         Вызывает FSourceCodeNavigation::NavigateToClass(Class)
```

<a id="sym-1043796"></a>

## FDebugLineItem::GetName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 333 · function

```
FText FDebugLineItem::GetName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает FText::GetEmpty()
```

<a id="sym-1043797"></a>

## FDebugLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 338 · function

```
FText FDebugLineItem::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FText::GetEmpty()
```

<a id="sym-1043798"></a>

## FDebugLineItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 343 · function

```
FText FDebugLineItem::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает FText::GetEmpty()
```

<a id="sym-1043799"></a>

## FDebugLineItem::HasName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 348 · function

```
bool FDebugLineItem::HasName() const
```

AST · строки 348–351

```
350 Возвращает !GetDisplayName().IsEmpty()
```

<a id="sym-1043800"></a>

## FDebugLineItem::HasValue

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 353 · function

```
bool FDebugLineItem::HasValue() const
```

AST · строки 353–356

```
355 Возвращает !GetDescription().IsEmpty()
```

<a id="sym-1043801"></a>

## FDebugLineItem::CopyNameToClipboard

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 358 · function

```
void FDebugLineItem::CopyNameToClipboard() const
```

AST · строки 358–361

```
360 Вызывает FPlatformApplicationMisc::ClipboardCopy(ToCStr(GetDisplayName().ToString()))
```

<a id="sym-1043802"></a>

## FDebugLineItem::CopyValueToClipboard

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 363 · function

```
void FDebugLineItem::CopyValueToClipboard() const
```

AST · строки 363–366

```
365 Вызывает FPlatformApplicationMisc::ClipboardCopy(ToCStr(GetDescription().ToString()))
```

<a id="sym-1043803"></a>

## FDebugLineItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 368 · function

```
TSharedRef<SWidget> FDebugLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 368–378

```
370 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FDebugLineItem::GetDisplayName) .HighlightText(this, &FDebugLineItem::GetHighlightText, InSearchString) [ SNew(STextBlock) .ToolTipText(this, &FDebugLineItem::GetDisplayName) .Text(this, &FDebugLineItem::GetDisplayName) ]
```

<a id="sym-1043804"></a>

## FDebugLineItem::GenerateValueWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 380 · function

```
TSharedRef<SWidget> FDebugLineItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 380–390

```
382 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FDebugLineItem::GetDescription) .HighlightText(this, &FDebugLineItem::GetHighlightText, InSearchString) [ SNew(STextBlock) .ToolTipText(this, &FDebugLineItem::GetDescription) .Text(this, &FDebugLineItem::GetDescription) ]
```

<a id="sym-1043805"></a>

## FDebugLineItem::MakeMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 392 · function

```
void FDebugLineItem::MakeMenu(FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

AST · строки 392–425

```
394 Если (HasName())
396   Объявляет — const FUIAction CopyName( FExecuteAction::CreateSP(this, &FDebugLineItem::CopyNameToClipboard), FCanExecuteAction::CreateSP(this, &FDebugLineItem::HasName) );
401   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyName", "Copy Name"), LOCTEXT("CopyName_ToolTip", "Copy name to clipboard"), FSlateIcon(), CopyName )
409 Если (HasValue())
411   Объявляет — const FUIAction CopyValue( FExecuteAction::CreateSP(this, &FDebugLineItem::CopyValueToClipboard), FCanExecuteAction::CreateSP(this, &FDebugLineItem::HasValue) );
416   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyValue", "Copy Value"), LOCTEXT("CopyValue_ToolTip", "Copy value to clipboard"), FSlateIcon(), CopyValue )
424 Вызывает ExtendContextMenu(MenuBuilder, bInDebuggerTab)
```

<a id="sym-1043806"></a>

## FDebugLineItem::ExtendContextMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 427 · function

```
void FDebugLineItem::ExtendContextMenu(class FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

AST · строки 427–429

```
428 Пустое тело функции.
```

<a id="sym-1043807"></a>

## FDebugLineItem::UpdateSearch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 431 · function

```
void FDebugLineItem::UpdateSearch(const FString & InSearchString,FDebugLineItem::ESearchFlags SearchFlags)
```

AST · строки 431–446

```
433 Объявляет — const bool bIsRootNode = SearchFlags & SF_RootNode;
434 Объявляет — const bool bIsContainerElement = SearchFlags & SF_ContainerElement;
437 Записывает в bVisible значение (!bIsContainerElement && GetName().ToString().Contains(InSearchString)) || GetDisplayName().ToString().Contains(InSearchString) || GetDescription().ToString().Contains(InSearchString)
442 Если (bVisible || bIsRootNode)
444   Записывает в bParentsMatchSearch значение bVisible
```

<a id="sym-1043808"></a>

## FDebugLineItem::IsVisible

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 448 · function

```
bool FDebugLineItem::IsVisible()
```

AST · строки 448–451

```
450 Возвращает bVisible
```

<a id="sym-1043809"></a>

## FDebugLineItem::DoParentsMatchSearch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 453 · function

```
bool FDebugLineItem::DoParentsMatchSearch()
```

AST · строки 453–456

```
455 Возвращает bParentsMatchSearch
```

<a id="sym-1043810"></a>

## FDebugLineItem::HasChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 458 · function

```
bool FDebugLineItem::HasChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 458–461

```
460 Возвращает false
```

<a id="sym-1043811"></a>

## FDebugLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 463 · function

```
TSharedRef<SWidget> FDebugLineItem::GetNameIcon()
```

AST · строки 463–467

```
465 Объявляет — static const FSlateBrush* CachedBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
466 Возвращает SNew(SImage).Image(CachedBrush)
```

<a id="sym-1043812"></a>

## FDebugLineItem::GetValueIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 469 · function

```
TSharedRef<SWidget> FDebugLineItem::GetValueIcon()
```

AST · строки 469–473

```
471 Объявляет — static const FSlateBrush* CachedBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
472 Возвращает SNew(SImage).Image(CachedBrush)
```

<a id="sym-1043813"></a>

## FDebugLineItem::GetHighlightText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 475 · function

```
FText FDebugLineItem::GetHighlightText(const TSharedPtr<FString> InSearchString) const
```

Возвращает результат FText::FromString с аргументами *InSearchString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает FText::FromString(*InSearchString)
```

<a id="sym-1043814"></a>

## FDebugLineItem::GetBlueprintForObject

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 480 · function

```
UBlueprint * FDebugLineItem::GetBlueprintForObject(UObject * ParentObject)
```

AST · строки 480–502

```
482 Если (ParentObject == nullptr)
484   Возвращает nullptr
487 Если (UBlueprint* ParentBlueprint = Cast<UBlueprint>(ParentObject))
489   Возвращает ParentBlueprint
492 Если (UClass* ParentClass = ParentObject->GetClass())
494   Если (UBlueprint* ParentBlueprint = Cast<UBlueprint>(ParentClass->ClassGeneratedBy))
496     Возвращает ParentBlueprint
501 Возвращает GetBlueprintForObject(ParentObject->GetOuter())
```

<a id="sym-1043815"></a>

## FDebugLineItem::GetClassForObject

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 504 · function

```
UBlueprintGeneratedClass * FDebugLineItem::GetClassForObject(UObject * ParentObject)
```

AST · строки 504–523

```
506 Если (ParentObject != nullptr)
508   Если (UBlueprint* Blueprint = Cast<UBlueprint>(ParentObject))
510     Возвращает Cast<UBlueprintGeneratedClass>(*Blueprint->GeneratedClass)
512   Иначе
512     Если (UBlueprintGeneratedClass* Result = Cast<UBlueprintGeneratedClass>(ParentObject))
514       Возвращает Result
516     Иначе
518       Возвращает Cast<UBlueprintGeneratedClass>(ParentObject->GetClass())
522 Возвращает nullptr
```

<a id="sym-1043816"></a>

## FDebugLineItem::IsDebugLineTypeActive

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 525 · function

```
bool FDebugLineItem::IsDebugLineTypeActive(EDebugLineType Type)
```

AST · строки 525–529

```
527 Объявляет — const uint16 Mask = 1 << Type;
528 Возвращает ActiveTypeBitset & Mask
```

<a id="sym-1043817"></a>

## FDebugLineItem::OnDebugLineTypeActiveChanged

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 531 · function

```
void FDebugLineItem::OnDebugLineTypeActiveChanged(ECheckBoxState CheckState,EDebugLineType Type)
```

AST · строки 531–543

```
533 Объявляет — const uint16 Mask = 1 << Type;
534 Выбор ветви — switch (CheckState)
536   Ветка ECheckBoxState::Checked
537     Обновляет ActiveTypeBitset операцией |= с Mask
538     Выходит из ближайшего цикла или switch — break;
539   Ветка default
540     Обновляет ActiveTypeBitset операцией &= с ~Mask
541     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1043818"></a>

## FLineItemWithChildren::FLineItemWithChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 551 · function

```
FLineItemWithChildren::FLineItemWithChildren(EDebugLineType InType)
```

AST · строки 551–553

```
551 Инициализирует — : FDebugLineItem(InType)
553 Пустое тело функции.
```

<a id="sym-1043819"></a>

## FLineItemWithChildren::~FLineItemWithChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 555 · prototype

```
FLineItemWithChildren::~FLineItemWithChildren()
```

Явное объявление · строки 555–555

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1043820"></a>

## FLineItemWithChildren::HasChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 557 · function

```
bool FLineItemWithChildren::HasChildren() const
```

AST · строки 557–560

```
559 Возвращает !ChildrenMirrors.IsEmpty()
```

<a id="sym-1043821"></a>

## FLineItemWithChildren::CanHaveChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 562 · function

```
bool FLineItemWithChildren::CanHaveChildren()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 562–562

```
562 Возвращает true
```

<a id="sym-1043822"></a>

## FLineItemWithChildren::SearchRecursive

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 565 · function

```
bool FLineItemWithChildren::SearchRecursive(const FString & InSearchString,TSharedPtr<STreeView<FDebugTreeItemPtr>> DebugTreeView)
```

AST · строки 565–569

```
567 Объявляет — TArray<FLineItemWithChildren*> Parents;
568 Возвращает SearchRecursive(InSearchString, DebugTreeView, Parents)
```

<a id="sym-1043823"></a>

## FLineItemWithChildren::GatherChildrenBase

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 572 · function

```
void FLineItemWithChildren::GatherChildrenBase(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 572–577

```
574 Вызывает Swap(PrevChildrenMirrors, ChildrenMirrors)
575 Вызывает ChildrenMirrors.Empty()
576 Вызывает GatherChildren(OutChildren, InSearchString, bRespectSearch)
```

<a id="sym-1043824"></a>

## FLineItemWithChildren::FDebugTreeItemKeyFuncs::GetSetKey

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 591 · function

```
KeyInitType FLineItemWithChildren::FDebugTreeItemKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 591–594

```
593 Возвращает Element
```

<a id="sym-1043825"></a>

## FLineItemWithChildren::FDebugTreeItemKeyFuncs::Matches

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 599 · function

```
bool FLineItemWithChildren::FDebugTreeItemKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 599–608

```
601 Объявляет — const FDebugLineItem* APtr = A.Get();
602 Объявляет — const FDebugLineItem* BPtr = B.Get();
603 Если (APtr && BPtr)
605   Возвращает (APtr->Type == BPtr->Type) && APtr->Compare(BPtr)
607 Возвращает APtr == BPtr
```

<a id="sym-1043826"></a>

## FLineItemWithChildren::FDebugTreeItemKeyFuncs::GetKeyHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 611 · function

```
uint32 FLineItemWithChildren::FDebugTreeItemKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 611–618

```
613 Если (const FDebugLineItem* KeyPtr = Key.Get())
615   Возвращает KeyPtr->GetHash()
617 Возвращает GetTypeHash(Key)
```

<a id="sym-1043827"></a>

## FLineItemWithChildren::IsContainer

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 627 · function

```
bool FLineItemWithChildren::IsContainer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 627–630

```
629 Возвращает false
```

<a id="sym-1043828"></a>

## FLineItemWithChildren::GatherChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 632 · function

```
void FLineItemWithChildren::GatherChildren(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 632–632

```
632 Пустое тело функции.
```

<a id="sym-1043829"></a>

## FLineItemWithChildren::GetRelatedObject

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 635 · function

```
const UObject * FLineItemWithChildren::GetRelatedObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 635–635

```
635 Возвращает nullptr
```

<a id="sym-1043830"></a>

## FLineItemWithChildren::IsExternalTo

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 638 · function

```
bool FLineItemWithChildren::IsExternalTo(const FLineItemWithChildren * Parent) const
```

AST · строки 638–652

```
640 Если (const UObject* ChildObj = GetRelatedObject())
642   Если (const UObject* ParentObj = Parent->GetRelatedObject())
644     Если (!ChildObj->IsIn(ParentObj))
646       Возвращает true
651 Возвращает false
```

<a id="sym-1043831"></a>

## FLineItemWithChildren::SearchRecursive

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 660 · function

```
bool FLineItemWithChildren::SearchRecursive(const FString & InSearchString,TSharedPtr<STreeView<FDebugTreeItemPtr>> DebugTreeView,TArray<FLineItemWithChildren * > & Parents,ESearchFlags SearchFlags=SF_None)
```

AST · строки 660–755

```
665 Записывает в bVisible значение false
667 Вызывает UpdateSearch(InSearchString, SearchFlags)
669 Объявляет — bool bChildMatch = false;
670 Вызывает Parents.Push(this)
672 Объявляет — ESearchFlags ChildSearchFlags = IsContainer() ? SF_ContainerElement : SF_None;
674 Объявляет — TArray<FDebugTreeItemPtr> Children;
675 Вызывает GatherChildrenBase(Children, InSearchString,/*bRespectSearch =*/ false)
676 Перебор — for (const FDebugTreeItemPtr& ChildRef : Children)
678   Если (ChildRef->CanHaveChildren())
680     Записывает в ChildRef->bParentsMatchSearch значение bParentsMatchSearch
681     Объявляет — FLineItemWithChildren* Child = StaticCast<FLineItemWithChildren*>(ChildRef.Get());
685     Если (Parents.FindByPredicate( [Child](const FLineItemWithChildren* Relative) { return (Relative->Type == Child->Type) && Relative->Compare(Child); } ))
692       Переходит к следующей итерации — continue;
696     Если (DebuggerMaxSearchDepth > 0 && Parents.Num() > DebuggerMaxSearchDepth)
698       Переходит к следующей итерации — continue;
701     Если (!bDebuggerEnableExternalSearch)
703       Объявляет — FLineItemWithChildren* ObjectParent = nullptr;
704       Перебор — for (FLineItemWithChildren* Parent : Parents)
706         Если (Parent->GetRelatedObject())
708           Записывает в ObjectParent значение Parent
709           Выходит из ближайшего цикла или switch — break;
713       Если (ObjectParent && Child->IsExternalTo(ObjectParent))
716         Вызывает Child->UpdateSearch(InSearchString, ChildSearchFlags)
719         Если (ChildRef->IsVisible())
721           Записывает в bVisible значение true
722           Записывает в bChildMatch значение true
724         Переходит к следующей итерации — continue;
729     Если (Child->SearchRecursive(InSearchString, DebugTreeView, Parents, ChildSearchFlags))
731       Записывает в bVisible значение true
732       Записывает в bChildMatch значение true
735   Иначе
737     Вызывает ChildRef->UpdateSearch(InSearchString, ChildSearchFlags)
740     Если (ChildRef->IsVisible())
742       Записывает в bVisible значение true
743       Записывает в bChildMatch значение true
748 Вызывает Parents.Pop(EAllowShrinking::No)
749 Если (bChildMatch)
751   Вызывает DebugTreeView->SetItemExpansion(SharedThis(this), true)
754 Возвращает bVisible
```

<a id="sym-1043832"></a>

## FLineItemWithChildren::SearchRecursive::__anon4a0a141f0302

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 687 · function

```
FLineItemWithChildren::SearchRecursive::__anon4a0a141f0302(const FLineItemWithChildren* Relative)
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [Child]
688 Возвращает (Relative->Type == Child->Type) && Relative->Compare(Child)
```

<a id="sym-1043833"></a>

## FLineItemWithChildren::EnsureChildIsAdded

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 763 · function

```
void FLineItemWithChildren::EnsureChildIsAdded(TArray<FDebugTreeItemPtr> & OutChildren,const FDebugLineItem & Item,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 763–783

```
765 Объявляет — const FDebugTreeItemPtr Shareable = MakeShareable(Item.Duplicate());
766 Если (FDebugTreeItemPtr* Found = PrevChildrenMirrors.Find(Shareable))
768   Объявляет — FDebugTreeItemPtr FoundItem = *Found;
769   Вызывает FoundItem->UpdateData(Item)
770   Вызывает ChildrenMirrors.Add(FoundItem)
773   Если (!bRespectSearch || InSearchString.IsEmpty() || FoundItem->IsVisible())
775     Вызывает OutChildren.Add(FoundItem)
778 Иначе
780   Вызывает ChildrenMirrors.Add(Shareable)
781   Вызывает OutChildren.Add(Shareable)
```

<a id="sym-1043834"></a>

## FMessageLineItem::FMessageLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 796 · function

```
FMessageLineItem::FMessageLineItem(const FString & InMessage)
```

AST · строки 796–800

```
797 Инициализирует — : FDebugLineItem(DLT_Message) , Message(InMessage)
799 Пустое тело функции.
```

<a id="sym-1043835"></a>

## FMessageLineItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 802 · function

```
FText FMessageLineItem::GetDescription() const
```

Возвращает результат FText::FromString с аргументами Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–805

```
804 Возвращает FText::FromString(Message)
```

<a id="sym-1043836"></a>

## FMessageLineItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 808 · function

```
FDebugLineItem * FMessageLineItem::Duplicate() const
```

AST · строки 808–811

```
810 Возвращает new FMessageLineItem(Message)
```

<a id="sym-1043837"></a>

## FMessageLineItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 813 · function

```
bool FMessageLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 813–817

```
815 Объявляет — FMessageLineItem* Other = (FMessageLineItem*)BaseOther;
816 Возвращает Message == Other->Message
```

<a id="sym-1043838"></a>

## FMessageLineItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 819 · function

```
uint32 FMessageLineItem::GetHash() const
```

Возвращает результат GetTypeHash с аргументами Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает GetTypeHash(Message)
```

<a id="sym-1043839"></a>

## FLatentActionLineItem::FLatentActionLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 835 · function

```
FLatentActionLineItem::FLatentActionLineItem(int32 InUUID,UObject * ParentObject)
```

AST · строки 835–841

```
836 Инициализирует — : FDebugLineItem(DLT_LatentAction)
838 Записывает в UUID значение InUUID
839 Вызывает check(UUID != INDEX_NONE)
840 Записывает в ParentObjectRef значение ParentObject
```

<a id="sym-1043840"></a>

## FLatentActionLineItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 843 · prototype

```
TSharedRef<SWidget> FLatentActionLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043850)

<a id="sym-1043841"></a>

## FLatentActionLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 844 · prototype

```
TSharedRef<SWidget> FLatentActionLineItem::GetNameIcon()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043851)

<a id="sym-1043842"></a>

## FLatentActionLineItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 845 · prototype

```
FText FLatentActionLineItem::GetDescription() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043849)

<a id="sym-1043843"></a>

## FLatentActionLineItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 848 · function

```
FDebugLineItem * FLatentActionLineItem::Duplicate() const
```

AST · строки 848–851

```
850 Возвращает new FLatentActionLineItem(UUID, ParentObjectRef.Get())
```

<a id="sym-1043844"></a>

## FLatentActionLineItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 853 · function

```
bool FLatentActionLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 853–858

```
855 Объявляет — FLatentActionLineItem* Other = (FLatentActionLineItem*)BaseOther;
856 Возвращает (ParentObjectRef.Get() == Other->ParentObjectRef.Get()) && (UUID == Other->UUID)
```

<a id="sym-1043845"></a>

## FLatentActionLineItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 860 · function

```
uint32 FLatentActionLineItem::GetHash() const
```

AST · строки 860–863

```
862 Возвращает HashCombine(GetTypeHash(UUID), GetTypeHash(ParentObjectRef))
```

<a id="sym-1043846"></a>

## FLatentActionLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 866 · prototype

```
FText FLatentActionLineItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043853)

<a id="sym-1043847"></a>

## FLatentActionLineItem::OnNavigateToLatentNode

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 867 · prototype

```
void FLatentActionLineItem::OnNavigateToLatentNode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043854)

<a id="sym-1043848"></a>

## FLatentActionLineItem::FindAssociatedNode

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 869 · prototype

```
class:UEdGraphNode * FLatentActionLineItem::FindAssociatedNode() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043852)

<a id="sym-1043849"></a>

## FLatentActionLineItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 872 · function

```
FText FLatentActionLineItem::GetDescription() const
```

AST · строки 872–884

```
874 Если (UObject* ParentObject = ParentObjectRef.Get())
876   Если (UWorld* World = GEngine->GetWorldFromContextObject(ParentObject, EGetWorldErrorMode::ReturnNull))
878     Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
879     Возвращает FText::FromString(LatentActionManager.GetDescription(ParentObject, UUID))
883 Возвращает LOCTEXT("nullptrObject", "Object has been destroyed")
```

<a id="sym-1043850"></a>

## FLatentActionLineItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 886 · function

```
TSharedRef<SWidget> FLatentActionLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 886–898

```
888 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FLatentActionLineItem::GetDisplayName) .HighlightText(this, &FLatentActionLineItem::GetHighlightText, InSearchString) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .OnNavigate(this, &FLatentActionLineItem::OnNavigateToLatentNode) .Text(this, &FLatentActionLineItem::GetDisplayName) .ToolTipText(LOCTEXT("NavLatentActionLoc_Tooltip", "Navigate to the latent action location")) ]
```

<a id="sym-1043851"></a>

## FLatentActionLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 900 · function

```
TSharedRef<SWidget> FLatentActionLineItem::GetNameIcon()
```

AST · строки 900–904

```
902 Возвращает SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Kismet.LatentActionIcon")))
```

<a id="sym-1043852"></a>

## FLatentActionLineItem::FindAssociatedNode

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 906 · function

```
UEdGraphNode * FLatentActionLineItem::FindAssociatedNode() const
```

AST · строки 906–914

```
908 Если (UBlueprintGeneratedClass* Class = GetClassForObject(ParentObjectRef.Get()))
910   Возвращает Class->GetDebugData().FindNodeFromUUID(UUID)
913 Возвращает nullptr
```

<a id="sym-1043853"></a>

## FLatentActionLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 916 · function

```
FText FLatentActionLineItem::GetDisplayName() const
```

AST · строки 916–930

```
918 Объявляет — FFormatNamedArguments Args;
919 Вызывает Args.Add(TEXT("ID"), UUID)
920 Если (UK2Node* Node = Cast<UK2Node>(FindAssociatedNode()))
922   Вызывает Args.Add(TEXT("Title"), Node->GetCompactNodeTitle())
924   Возвращает FText::Format(LOCTEXT("ID", "{Title} (ID: {ID})"), Args)
926 Иначе
928   Возвращает FText::Format(LOCTEXT("LatentAction", "Latent action # {ID}"), Args)
```

<a id="sym-1043854"></a>

## FLatentActionLineItem::OnNavigateToLatentNode

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 932 · function

```
void FLatentActionLineItem::OnNavigateToLatentNode()
```

AST · строки 932–938

```
934 Если (UEdGraphNode* Node = FindAssociatedNode())
936   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Node)
```

<a id="sym-1043855"></a>

## FWatchChildLineItem::FWatchChildLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 951 · function

```
FWatchChildLineItem::FWatchChildLineItem(TSharedRef<FPropertyInstanceInfo> Child,const FDebugTreeItemPtr & InParentTreeItem)
```

AST · строки 951–955

```
951 Инициализирует — : FLineItemWithChildren(DLT_WatchChild), Data(Child), ParentTreeItem(InParentTreeItem)
955 Пустое тело функции.
```

<a id="sym-1043856"></a>

## FWatchChildLineItem::GenerateValueWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 957 · function

```
TSharedRef<SWidget> FWatchChildLineItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 957–962

```
959 Возвращает SNew(SKismetDebugTreePropertyValueWidget, InSearchString) .PropertyInfo(this, &FWatchChildLineItem::GetPropertyInfo) .TreeItem(AsShared())
```

<a id="sym-1043857"></a>

## FWatchChildLineItem::ExtendContextMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 964 · function

```
void FWatchChildLineItem::ExtendContextMenu(FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

AST · строки 964–1016

```
970 Объявляет — TArray<FName> PathToProperty;
971 Если (UEdGraphPin* PinParent = BuildPathToProperty(PathToProperty))
974   Объявляет — FUIAction AddThisWatch( FExecuteAction::CreateSP(this, &FWatchChildLineItem::AddWatch), FCanExecuteAction::CreateSP(this, &FWatchChildLineItem::CanAddWatch) );
979   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddPropertyWatch", "Start Watching"), LOCTEXT("AddPropertyWatchTooltip", "Start Watching This Variable"), FSlateIcon(), AddThisWatch )
987   Объявляет — FUIAction ClearThisWatch( FExecuteAction::CreateSP(this, &FWatchChildLineItem::ClearWatch), FCanExecuteAction::CreateSP(this, &FWatchChildLineItem::CanClearWatch) );
992   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearPropertyWatch", "Stop Watching"), LOCTEXT("ClearPropertyWatchTooltip", "Stop Watching This Variable"), FSlateIcon(), ClearThisWatch )
1000 Если (!bInDebuggerTab)
1003   Объявляет — FUIAction ViewInDebugger( FExecuteAction::CreateSP(this, &FWatchChildLineItem::ViewInDebugger), FCanExecuteAction::CreateSP(this, &FWatchChildLineItem::CanViewInDebugger) );
1008   Вызывает MenuBuilder.AddMenuEntry( ViewInDebuggerText, ViewInDebuggerTooltipText, FSlateIcon(), ViewInDebugger )
```

<a id="sym-1043858"></a>

## FWatchChildLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1019 · function

```
TSharedRef<SWidget> FWatchChildLineItem::GetNameIcon()
```

AST · строки 1019–1069

```
1021 Объявляет — FSlateColor BaseColor;
1022 Объявляет — FSlateColor SecondaryColor;
1023 Объявляет — FSlateBrush const* SecondaryIcon = nullptr;
1024 Объявляет — const FSlateBrush* Icon = FBlueprintEditor::GetVarIconAndColorFromProperty( Data->Property.Get(), BaseColor, SecondaryIcon, SecondaryColor );
1031 Объявляет — TSharedPtr<SLayeredImage> LayeredImage;
1034 Объявляет — TSharedRef<SWidget> NameIcon = SNew(SButton) .OnClicked(this, &FWatchChildLineItem::OnFocusAsset) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0.0f) .OnHovered_Lambda( [&bIconHovered = bIconHovered]() {bIconHovered = true; } ) .OnUnhovered_Lambda( [&bIconHovered = bIconHovered]() {bIconHovered = false; } ) [ SNew(SOverlay) .ToolTipText(this, &FWatchChildLineItem::IconTooltipText) + SOverlay::Slot() .Padding(FMargin(10.f, 0.f, 0.f, 0.f)) [ SAssignNew(LayeredImage, SLayeredImage) .Image(Icon) .ColorAndOpacity(this, &FWatchChildLineItem::ModifiedIconColor, BaseColor) ] + SOverlay::Slot() .HAlign(HAlign_Left) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Kismet.WatchIcon"))) .Visibility(this, &FWatchChildLineItem::GetWatchIconVisibility) ] ];
1063 Вызывает LayeredImage->AddLayer( SecondaryIcon, TAttribute<FSlateColor>::CreateSP(this, &FWatchChildLineItem::ModifiedIconColor, SecondaryColor) )
1068 Возвращает NameIcon
```

<a id="sym-1043859"></a>

## FWatchChildLineItem::GetNameIcon::__anon4a0a141f0402

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1039 · function

```
FWatchChildLineItem::GetNameIcon::__anon4a0a141f0402()
```

Лямбда AST · строки 1039–1039

```
1039 Захват лямбды — [&bIconHovered = bIconHovered]
1039 Записывает в bIconHovered значение true
```

<a id="sym-1043860"></a>

## FWatchChildLineItem::GetNameIcon::__anon4a0a141f0502

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1042 · function

```
FWatchChildLineItem::GetNameIcon::__anon4a0a141f0502()
```

Лямбда AST · строки 1042–1042

```
1042 Захват лямбды — [&bIconHovered = bIconHovered]
1042 Записывает в bIconHovered значение false
```

<a id="sym-1043861"></a>

## FWatchChildLineItem::GetValueIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1071 · function

```
TSharedRef<SWidget> FWatchChildLineItem::GetValueIcon()
```

AST · строки 1071–1101

```
1073 Если (UObject* Object = Data->Object.Get())
1075   Если (Object->IsAsset())
1077     Объявляет — FAssetThumbnailConfig ThumbnailConfig;
1079     Если (FSlateApplication::Get().InKismetDebuggingMode())
1081       Записывает в ThumbnailConfig.bForceGenericThumbnail значение true
1084     Объявляет — TSharedPtr<FAssetThumbnail> Thumb = MakeShared<FAssetThumbnail>(Object, ThumbnailIconResolution, ThumbnailIconResolution, UThumbnailManager::Get().GetSharedThumbnailPool());
1085     Возвращает SNew(SButton) .OnClicked(this, &FWatchChildLineItem::OnFocusAsset) .ToolTipText(this, &FWatchChildLineItem::IconTooltipText) .ButtonStyle(FAppStyle::Get(), "NoBorder") [ SNew(SBox) .MaxDesiredHeight(ThumbnailIconSize) .MaxDesiredWidth(ThumbnailIconSize) [ Thumb->MakeThumbnailWidget(ThumbnailConfig) ] ]
1100 Возвращает FDebugLineItem::GetValueIcon()
```

<a id="sym-1043862"></a>

## FWatchChildLineItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1103 · function

```
FText FWatchChildLineItem::GetDescription() const
```

AST · строки 1103–1107

```
1105 Объявляет — const FString ValStr = Data->Value.ToString();
1106 Возвращает FText::FromString(ValStr.Replace(TEXT("\n"), TEXT(" ")))
```

<a id="sym-1043863"></a>

## FWatchChildLineItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1110 · function

```
FDebugLineItem * FWatchChildLineItem::Duplicate() const
```

AST · строки 1110–1113

```
1112 Возвращает new FWatchChildLineItem(Data, ParentTreeItem.Pin())
```

<a id="sym-1043864"></a>

## FWatchChildLineItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1115 · function

```
bool FWatchChildLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 1115–1121

```
1117 Объявляет — FWatchChildLineItem* Other = (FWatchChildLineItem*)BaseOther;
1119 Возвращает Data->Property == Other->Data->Property && Data->DisplayName.CompareTo(Other->Data->DisplayName) == 0
```

<a id="sym-1043865"></a>

## FWatchChildLineItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1123 · function

```
uint32 FWatchChildLineItem::GetHash() const
```

AST · строки 1123–1126

```
1125 Возвращает HashCombine(GetTypeHash(Data->Property), GetTypeHash(Data->DisplayName.ToString()))
```

<a id="sym-1043866"></a>

## FWatchChildLineItem::UpdateData

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1128 · function

```
void FWatchChildLineItem::UpdateData(const FDebugLineItem & NewerData)
```

AST · строки 1128–1135

```
1133 Объявляет — FWatchChildLineItem& Other = (FWatchChildLineItem&)NewerData;
1134 Записывает в Data значение Other.Data
```

<a id="sym-1043867"></a>

## FWatchChildLineItem::GetName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1137 · function

```
FText FWatchChildLineItem::GetName() const
```

AST · строки 1137–1140

```
1139 Возвращает Data->Name
```

<a id="sym-1043868"></a>

## FWatchChildLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1142 · function

```
FText FWatchChildLineItem::GetDisplayName() const
```

AST · строки 1142–1145

```
1144 Возвращает Data->DisplayName
```

<a id="sym-1043869"></a>

## FWatchChildLineItem::GetDataPackage

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1148 · function

```
const UPackage * FWatchChildLineItem::GetDataPackage() const
```

AST · строки 1148–1165

```
1150 Если (Data->Object.IsValid())
1152   Если (const UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(Data->Object->GetClass()))
1154     Если (const UPackage* Package = GeneratedClass->GetPackage())
1156       Возвращает Package
1159   Если (const UPackage* Package = Data->Object->GetPackage())
1161     Возвращает Package
1164 Возвращает {}
```

<a id="sym-1043870"></a>

## FWatchChildLineItem::GetRelatedObject

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1167 · function

```
const UObject * FWatchChildLineItem::GetRelatedObject() const
```

Возвращает результат Data->Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1167–1170

```
1169 Возвращает Data->Object.Get()
```

<a id="sym-1043871"></a>

## FWatchChildLineItem::CanOpenAsset

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1172 · function

```
bool FWatchChildLineItem::CanOpenAsset() const
```

AST · строки 1172–1187

```
1174 Если (FSlateApplication::Get().InKismetDebuggingMode())
1176   Если (const UPackage* Package = GetDataPackage())
1179     Объявляет — UObject* ReferencedAsset = Package->FindAssetInPackage();
1182     Возвращает Cast<UBlueprint>(ReferencedAsset) != nullptr
1186 Возвращает true
```

<a id="sym-1043872"></a>

## FWatchChildLineItem::OnFocusAsset

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1190 · function

```
FReply FWatchChildLineItem::OnFocusAsset() const
```

AST · строки 1190–1211

```
1192 Если (!CanOpenAsset())
1194   Возвращает FReply::Unhandled()
1197 Объявляет — const UPackage* Package = GetDataPackage();
1198 Если (!Package)
1200   Возвращает FReply::Unhandled()
1203 Объявляет — const FString Path = Package->GetPathName();
1204 Если (Path.IsEmpty())
1206   Возвращает FReply::Unhandled()
1209 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Path)
1210 Возвращает FReply::Handled()
```

<a id="sym-1043873"></a>

## FWatchChildLineItem::ModifiedIconColor

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1215 · function

```
FSlateColor FWatchChildLineItem::ModifiedIconColor(FSlateColor BaseColor) const
```

AST · строки 1215–1253

```
1217 Объявляет — FLinearColor LinearRGB = BaseColor.GetSpecifiedColor();
1220 Если (CastField<FObjectPropertyBase>(Data->Property.Get()))
1222   Объявляет — FLinearColor LinearHSV = LinearRGB.LinearRGBToHSV();
1225   Если (Data->Object == nullptr)
1227     Обновляет LinearHSV.B операцией *= с 0.5f
1228     Обновляет LinearHSV.A операцией *= с 0.5f
1229     Записывает в LinearRGB значение LinearHSV.HSVToLinearRGB()
1232   Иначе
1232     Если (bIconHovered)
1234       Обновляет LinearHSV.B операцией *= с 2.f
1235       Обновляет LinearHSV.G операцией *= с 0.8f
1236       Записывает в LinearRGB значение LinearHSV.HSVToLinearRGB()
1240 Объявляет — bool bPinWatched = false;
1241 Объявляет — TArray<FName> PathToProperty;
1242 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
1244   Записывает в bPinWatched значение FKismetDebugUtilities::IsPinBeingWatched(FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode()), PinToWatch, PathToProperty)
1247 Если (bPinWatched)
1249   Обновляет LinearRGB.A операцией *= с 0.3f
1252 Возвращает LinearRGB
```

<a id="sym-1043874"></a>

## FWatchChildLineItem::IconTooltipText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1255 · function

```
FText FWatchChildLineItem::IconTooltipText() const
```

AST · строки 1255–1266

```
1257 Объявляет — const UPackage* Package = GetDataPackage();
1258 Если (Package)
1260   Если (CanOpenAsset())
1262     Возвращает FText::Format(LOCTEXT("OpenPackage", "Open: {0}"), FText::FromString(Package->GetName()))
1265 Возвращает Data->Type
```

<a id="sym-1043875"></a>

## FWatchChildLineItem::GatherChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1268 · function

```
void FWatchChildLineItem::GatherChildren(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 1268–1274

```
1270 Перебор — for (const TSharedPtr<FPropertyInstanceInfo>& ChildData : Data->GetChildren())
1272   Вызывает EnsureChildIsAdded(OutChildren, FWatchChildLineItem(ChildData.ToSharedRef(), AsShared()), InSearchString, bRespectSearch)
```

<a id="sym-1043876"></a>

## FWatchChildLineItem::IsContainer

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1276 · function

```
bool FWatchChildLineItem::IsContainer() const
```

AST · строки 1276–1279

```
1278 Возвращает Data->Property->IsA<FSetProperty>() || Data->Property->IsA<FArrayProperty>() || Data->Property->IsA<FMapProperty>()
```

<a id="sym-1043877"></a>

## FWatchChildLineItem::GetWatchIconVisibility

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1281 · function

```
EVisibility FWatchChildLineItem::GetWatchIconVisibility() const
```

AST · строки 1281–1291

```
1283 Объявляет — bool bPinWatched = false;
1284 Объявляет — TArray<FName> PathToProperty;
1285 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
1287   Записывает в bPinWatched значение FKismetDebugUtilities::IsPinBeingWatched(FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode()), PinToWatch, PathToProperty)
1290 Возвращает bPinWatched ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1043878"></a>

## FWatchChildLineItem::GetPropertyInfo

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1293 · function

```
TSharedPtr<FPropertyInstanceInfo> FWatchChildLineItem::GetPropertyInfo() const
```

AST · строки 1293–1296

```
1295 Возвращает Data
```

<a id="sym-1043879"></a>

## FWatchChildLineItem::AddWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1298 · prototype

```
void FWatchChildLineItem::AddWatch()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043942)

<a id="sym-1043880"></a>

## FWatchChildLineItem::CanAddWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1299 · prototype

```
bool FWatchChildLineItem::CanAddWatch() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043943)

<a id="sym-1043881"></a>

## FWatchChildLineItem::ClearWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1300 · prototype

```
void FWatchChildLineItem::ClearWatch()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043944)

<a id="sym-1043882"></a>

## FWatchChildLineItem::CanClearWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1301 · prototype

```
bool FWatchChildLineItem::CanClearWatch() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043945)

<a id="sym-1043883"></a>

## FWatchChildLineItem::ViewInDebugger

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1302 · prototype

```
void FWatchChildLineItem::ViewInDebugger()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043946)

<a id="sym-1043884"></a>

## FWatchChildLineItem::CanViewInDebugger

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1303 · prototype

```
bool FWatchChildLineItem::CanViewInDebugger() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043947)

<a id="sym-1043885"></a>

## FWatchChildLineItem::BuildPathToProperty

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1304 · prototype

```
UEdGraphPin * FWatchChildLineItem::BuildPathToProperty(TArray<FName> & OutPathToProperty) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043948)

<a id="sym-1043886"></a>

## FSelfWatchLineItem::FSelfWatchLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1316 · function

```
FSelfWatchLineItem::FSelfWatchLineItem(UObject * Object)
```

AST · строки 1316–1319

```
1316 Инициализирует — : FLineItemWithChildren(DLT_SelfWatch), ObjectToWatch(Object)
1319 Пустое тело функции.
```

<a id="sym-1043887"></a>

## FSelfWatchLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1321 · function

```
TSharedRef<SWidget> FSelfWatchLineItem::GetNameIcon()
```

AST · строки 1321–1325

```
1323 Возвращает SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Kismet.WatchIcon")))
```

<a id="sym-1043888"></a>

## FSelfWatchLineItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1328 · function

```
FDebugLineItem * FSelfWatchLineItem::Duplicate() const
```

AST · строки 1328–1331

```
1330 Возвращает new FSelfWatchLineItem(ObjectToWatch.Get())
```

<a id="sym-1043889"></a>

## FSelfWatchLineItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1333 · function

```
bool FSelfWatchLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 1333–1337

```
1335 Объявляет — FSelfWatchLineItem* Other = (FSelfWatchLineItem*)BaseOther;
1336 Возвращает (ObjectToWatch.Get() == Other->ObjectToWatch.Get())
```

<a id="sym-1043890"></a>

## FSelfWatchLineItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1339 · function

```
uint32 FSelfWatchLineItem::GetHash() const
```

Возвращает результат GetTypeHash с аргументами ObjectToWatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1339–1342

```
1341 Возвращает GetTypeHash(ObjectToWatch)
```

<a id="sym-1043891"></a>

## FSelfWatchLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1344 · function

```
FText FSelfWatchLineItem::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SelfName", "Self". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1344–1347

```
1346 Возвращает LOCTEXT("SelfName", "Self")
```

<a id="sym-1043892"></a>

## FSelfWatchLineItem::GatherChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1349 · function

```
void FSelfWatchLineItem::GatherChildren(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 1349–1366

```
1351 Если (UObject* Object = ObjectToWatch.Get())
1353   Цикл — for (TFieldIterator<FProperty> It(Object->GetClass()); It; ++It)
1355     Объявляет — TSharedPtr<FPropertyInstanceInfo> DebugInfo;
1356     Объявляет — FProperty* Property = *It;
1357     Если (Property->HasAllPropertyFlags(CPF_BlueprintVisible))
1359       Объявляет — void* Value = Property->ContainerPtrToValuePtr<void*>(Object);
1360       Вызывает FKismetDebugUtilities::GetDebugInfoInternal(DebugInfo, Property, Value)
1362       Вызывает EnsureChildIsAdded(OutChildren, FWatchChildLineItem(DebugInfo.ToSharedRef(), AsShared()), InSearchString, bRespectSearch)
```

<a id="sym-1043893"></a>

## FWatchLineItem::FWatchLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1383 · function

```
FWatchLineItem::FWatchLineItem(const UEdGraphPin * PinToWatch,UObject * ParentObject)
```

AST · строки 1383–1389

```
1384 Инициализирует — : FLineItemWithChildren(DLT_Watch) , ObjectRef(PinToWatch) , PathToProperty()
1388 Записывает в ParentObjectRef значение ParentObject
```

<a id="sym-1043894"></a>

## FWatchLineItem::FWatchLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1391 · function

```
FWatchLineItem::FWatchLineItem(const UEdGraphPin * PinToWatch,UObject * ParentObject,const TArray<FName> & InPathToProperty)
```

AST · строки 1391–1397

```
1392 Инициализирует — : FLineItemWithChildren(DLT_Watch) , ObjectRef(PinToWatch) , PathToProperty(InPathToProperty)
1396 Записывает в ParentObjectRef значение ParentObject
```

<a id="sym-1043895"></a>

## FWatchLineItem::ExtendContextMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1399 · function

```
void FWatchLineItem::ExtendContextMenu(class FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

AST · строки 1399–1440

```
1401 Если (UEdGraphPin* WatchedPin = ObjectRef.Get())
1403   Объявляет — FUIAction AddThisWatch( FExecuteAction::CreateSP(this, &FWatchLineItem::AddWatch), FCanExecuteAction::CreateSP(this, &FWatchLineItem::CanAddWatch) );
1408   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddWatch", "Start Watching"), LOCTEXT("AddWatch_ToolTip", "Start watching this variable"), FSlateIcon(), AddThisWatch)
1414   Объявляет — FUIAction ClearThisWatch( FExecuteAction::CreateSP(this, &FWatchLineItem::ClearWatch), FCanExecuteAction::CreateSP(this, &FWatchLineItem::CanClearWatch) );
1419   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearWatch", "Stop watching"), LOCTEXT("ClearWatch_ToolTip", "Stop watching this variable"), FSlateIcon(), ClearThisWatch)
1425   Если (bInDebuggerTab)
1427     Объявляет — FUIAction ViewInDebugger( FExecuteAction::CreateSP(this, &FWatchLineItem::ViewInDebugger), FCanExecuteAction::CreateSP(this, &FWatchLineItem::CanViewInDebugger) );
1432     Вызывает MenuBuilder.AddMenuEntry( ViewInDebuggerText, ViewInDebuggerTooltipText, FSlateIcon(), ViewInDebugger )
```

<a id="sym-1043896"></a>

## FWatchLineItem::GetPin

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1443 · function

```
const FEdGraphPinReference & FWatchLineItem::GetPin() const
```

Границы Ctags · строки 1443–1446

```
1445 Возвращает ObjectRef
```

<a id="sym-1043897"></a>

## FWatchLineItem::GetPathToProperty

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1448 · function

```
const TArray<FName> & FWatchLineItem::GetPathToProperty() const
```

Границы Ctags · строки 1448–1451

```
1450 Возвращает PathToProperty
```

<a id="sym-1043898"></a>

## FWatchLineItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1453 · prototype

```
FText FWatchLineItem::GetDescription() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043929)

<a id="sym-1043899"></a>

## FWatchLineItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1454 · prototype

```
TSharedRef<SWidget> FWatchLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043930)

<a id="sym-1043900"></a>

## FWatchLineItem::GenerateValueWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1455 · prototype

```
TSharedRef<SWidget> FWatchLineItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043931)

<a id="sym-1043901"></a>

## FWatchLineItem::GetValueIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1456 · prototype

```
TSharedRef<SWidget> FWatchLineItem::GetValueIcon()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043932)

<a id="sym-1043902"></a>

## FWatchLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1457 · prototype

```
TSharedRef<SWidget> FWatchLineItem::GetNameIcon()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043933)

<a id="sym-1043903"></a>

## FWatchLineItem::GetPropertyInfo

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1460 · prototype

```
TSharedPtr<FPropertyInstanceInfo> FWatchLineItem::GetPropertyInfo() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043941)

Комментарий исходника

```
Returns a SharedPtr to the debug info for the property being represented by this TreeItem
```

<a id="sym-1043904"></a>

## FWatchLineItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1463 · function

```
FDebugLineItem * FWatchLineItem::Duplicate() const
```

AST · строки 1463–1466

```
1465 Возвращает new FWatchLineItem(ObjectRef.Get(), ParentObjectRef.Get(), PathToProperty)
```

<a id="sym-1043905"></a>

## FWatchLineItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1468 · function

```
bool FWatchLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 1468–1474

```
1470 Объявляет — FWatchLineItem* Other = (FWatchLineItem*)BaseOther;
1471 Возвращает (ParentObjectRef == Other->ParentObjectRef) && (ObjectRef == Other->ObjectRef) && (PathToProperty == Other->PathToProperty)
```

<a id="sym-1043906"></a>

## FWatchLineItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1476 · function

```
uint32 FWatchLineItem::GetHash() const
```

AST · строки 1476–1479

```
1478 Возвращает HashCombine(GetTypeHash(ParentObjectRef), GetTypeHash(ObjectRef))
```

<a id="sym-1043907"></a>

## FWatchLineItem::GatherChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1481 · function

```
void FWatchLineItem::GatherChildren(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 1481–1491

```
1483 Объявляет — TSharedPtr<FPropertyInstanceInfo> ThisDebugInfo = GetPropertyInfo();
1484 Если (ThisDebugInfo.IsValid())
1486   Перебор — for (const TSharedPtr<FPropertyInstanceInfo>& ChildData : ThisDebugInfo->GetChildren())
1488     Вызывает EnsureChildIsAdded(OutChildren, FWatchChildLineItem(ChildData.ToSharedRef(), AsShared()), InSearchString, bRespectSearch)
```

<a id="sym-1043908"></a>

## FWatchLineItem::GetRelatedObject

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1493 · function

```
const UObject * FWatchLineItem::GetRelatedObject() const
```

AST · строки 1493–1500

```
1495 Если (CachedPropertyInfo.Get())
1497   Возвращает CachedPropertyInfo->Object.Get()
1499 Возвращает nullptr
```

<a id="sym-1043909"></a>

## FWatchLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1502 · prototype

```
FText FWatchLineItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043928)

<a id="sym-1043910"></a>

## FWatchLineItem::GetPinIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1503 · prototype

```
const FSlateBrush * FWatchLineItem::GetPinIcon() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043934)

<a id="sym-1043911"></a>

## FWatchLineItem::GetSecondaryPinIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1504 · prototype

```
const FSlateBrush * FWatchLineItem::GetSecondaryPinIcon() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043935)

<a id="sym-1043912"></a>

## FWatchLineItem::GetPinIconColor

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1505 · prototype

```
FSlateColor FWatchLineItem::GetPinIconColor() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043936)

<a id="sym-1043913"></a>

## FWatchLineItem::GetSecondaryPinIconColor

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1506 · prototype

```
FSlateColor FWatchLineItem::GetSecondaryPinIconColor() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043937)

<a id="sym-1043914"></a>

## FWatchLineItem::GetWatchIconVisibility

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1507 · prototype

```
EVisibility FWatchLineItem::GetWatchIconVisibility() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043938)

<a id="sym-1043915"></a>

## FWatchLineItem::GetTypename

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1508 · prototype

```
FText FWatchLineItem::GetTypename() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043939)

<a id="sym-1043916"></a>

## FWatchLineItem::OnNavigateToWatchLocation

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1510 · prototype

```
void FWatchLineItem::OnNavigateToWatchLocation()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043940)

<a id="sym-1043917"></a>

## FWatchLineItem::AddWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1513 · function

```
void FWatchLineItem::AddWatch() const
```

AST · строки 1513–1520

```
1515 Если (UEdGraphPin* PinToWatch = ObjectRef.Get())
1517   Объявляет — UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
1518   Вызывает FKismetDebugUtilities::AddPinWatch(ParentBlueprint, FBlueprintWatchedPin(PinToWatch, TArray<FName>(PathToProperty)))
```

<a id="sym-1043918"></a>

## FWatchLineItem::CanAddWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1522 · function

```
bool FWatchLineItem::CanAddWatch() const
```

AST · строки 1522–1531

```
1524 Если (UEdGraphPin* PinToWatch = ObjectRef.Get())
1526   Объявляет — UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
1527   Возвращает FKismetDebugUtilities::CanWatchPin(ParentBlueprint, PinToWatch, PathToProperty)
1530 Возвращает false
```

<a id="sym-1043919"></a>

## FWatchLineItem::ClearWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1533 · function

```
void FWatchLineItem::ClearWatch() const
```

AST · строки 1533–1541

```
1535 Если (UEdGraphPin* PinToWatch = ObjectRef.Get())
1537   Объявляет — UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
1538   Объявляет — TArray<FName> PathToPropertyCopy = PathToProperty;
1539   Вызывает FKismetDebugUtilities::RemovePinWatch(ParentBlueprint, PinToWatch, MoveTemp(PathToPropertyCopy))
```

<a id="sym-1043920"></a>

## FWatchLineItem::CanClearWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1543 · function

```
bool FWatchLineItem::CanClearWatch() const
```

AST · строки 1543–1552

```
1545 Если (UEdGraphPin* PinToWatch = ObjectRef.Get())
1547   Объявляет — UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
1548   Возвращает FKismetDebugUtilities::IsPinBeingWatched(ParentBlueprint, PinToWatch, PathToProperty)
1551 Возвращает false
```

<a id="sym-1043921"></a>

## FWatchLineItem::ViewInDebugger

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1554 · function

```
void FWatchLineItem::ViewInDebugger() const
```

AST · строки 1554–1565

```
1557 Если (CanAddWatch())
1559   Вызывает AddWatch()
1562 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FBlueprintEditorTabs::BlueprintDebuggerID)
1563 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::Get().LoadModuleChecked<FBlueprintEditorModule>(TEXT("Kismet"));
1564 Вызывает BlueprintEditorModule.GetBlueprintDebugger()->SetDebuggedBlueprint(GetBlueprintForObject(ParentObjectRef.Get()))
```

<a id="sym-1043922"></a>

## FWatchLineItem::CanViewInDebugger

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1567 · function

```
bool FWatchLineItem::CanViewInDebugger() const
```

AST · строки 1567–1577

```
1569 Если (UEdGraphPin* PinToWatch = ObjectRef.Get())
1571   Объявляет — UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
1572   Возвращает FKismetDebugUtilities::IsPinBeingWatched(ParentBlueprint, PinToWatch, PathToProperty) || FKismetDebugUtilities::CanWatchPin(ParentBlueprint, PinToWatch, PathToProperty)
1576 Возвращает false
```

<a id="sym-1043923"></a>

## FWatchLineItem::CanOpenAsset

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1579 · function

```
bool FWatchLineItem::CanOpenAsset(UObject * AssetObject) const
```

AST · строки 1579–1588

```
1581 Если (FSlateApplication::Get().InKismetDebuggingMode())
1584   Возвращает Cast<UBlueprint>(AssetObject) != nullptr
1587 Возвращает false
```

<a id="sym-1043924"></a>

## FWatchLineItem::OpenEditorForAsset

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1590 · function

```
FReply FWatchLineItem::OpenEditorForAsset() const
```

AST · строки 1590–1606

```
1592 Объявляет — TSharedPtr<FPropertyInstanceInfo> PropertyInfo = GetPropertyInfo();
1593 Если (PropertyInfo.IsValid())
1595   Если (UObject* Object = PropertyInfo->Object.Get())
1597     Если (Object->IsAsset() && CanOpenAsset(Object))
1599       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
1600       Возвращает FReply::Handled()
1605 Возвращает FReply::Unhandled()
```

<a id="sym-1043925"></a>

## FWatchLineItem::OpenEditorForType

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1608 · function

```
FReply FWatchLineItem::OpenEditorForType() const
```

AST · строки 1608–1624

```
1610 Объявляет — TSharedPtr<FPropertyInstanceInfo> PropertyInfo = GetPropertyInfo();
1611 Если (PropertyInfo.IsValid())
1613   Если (UObject* Object = PropertyInfo->Object.Get())
1615     Если (UBlueprint* Blueprint = Cast<UBlueprint>(PropertyInfo->Object->GetClass()->ClassGeneratedBy))
1617       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
1618       Возвращает FReply::Handled()
1623 Возвращает FReply::Unhandled()
```

<a id="sym-1043926"></a>

## FWatchLineItem::GetAssetThumbnailTooltip

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1626 · function

```
FText FWatchLineItem::GetAssetThumbnailTooltip() const
```

AST · строки 1626–1642

```
1628 Объявляет — TSharedPtr<FPropertyInstanceInfo> PropertyInfo = GetPropertyInfo();
1629 Если (PropertyInfo.IsValid())
1631   Если (UObject* Object = PropertyInfo->Object.Get())
1633     Если (CanOpenAsset(Object))
1635       Возвращает FText::Format(LOCTEXT("OpenPackage", "Open: {0}"), FText::FromString(Object->GetFullName()))
1638   Возвращает PropertyInfo->Type
1641 Возвращает FText::GetEmpty()
```

<a id="sym-1043927"></a>

## FWatchLineItem::GetIconTooltipText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1644 · function

```
FText FWatchLineItem::GetIconTooltipText() const
```

AST · строки 1644–1660

```
1646 Объявляет — TSharedPtr<FPropertyInstanceInfo> PropertyInfo = GetPropertyInfo();
1647 Если (PropertyInfo.IsValid())
1649   Если (UObject* Object = PropertyInfo->Object.Get())
1651     Если (UBlueprint* Blueprint = Cast<UBlueprint>(Object->GetClass()->ClassGeneratedBy))
1653       Возвращает FText::Format(LOCTEXT("OpenPackage", "Open: {0}"), FText::FromString(Blueprint->GetFullName()))
1656   Возвращает PropertyInfo->Type
1659 Возвращает FText::GetEmpty()
```

<a id="sym-1043928"></a>

## FWatchLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1663 · function

```
FText FWatchLineItem::GetDisplayName() const
```

AST · строки 1663–1689

```
1665 Если (UEdGraphPin* PinToWatch = ObjectRef.Get())
1667   Если (UBlueprint* Blueprint = GetBlueprintForObject(ParentObjectRef.Get()))
1669     Если (FProperty* Property = FKismetDebugUtilities::FindClassPropertyForPin(Blueprint, PinToWatch))
1671       Объявляет — FString PathString;
1672       Перебор — for (FName PropertyName : PathToProperty)
1674         Вызывает PathString.Append(TEXT("/") + PropertyName.ToString())
1677       Возвращает FText::FromString(UEditorEngine::GetFriendlyName(Property) + PathString)
1681   Объявляет — FFormatNamedArguments Args;
1682   Вызывает Args.Add(TEXT("PinWatchName"), PinToWatch->GetDisplayName())
1683   Возвращает FText::Format(LOCTEXT("DisplayNameNoProperty", "{PinWatchName} (no prop)"), Args)
1685 Иначе
1687   Возвращает FText::GetEmpty()
```

<a id="sym-1043929"></a>

## FWatchLineItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1691 · function

```
FText FWatchLineItem::GetDescription() const
```

AST · строки 1691–1713

```
1693 Если (UEdGraphPin* PinToWatch = ObjectRef.Get())
1696   Объявляет — UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
1699   Объявляет — UObject* ParentObject = ParentObjectRef.Get();
1700   Если ((ParentBlueprint != ParentObject) && (ParentBlueprint != nullptr))
1702     Объявляет — TSharedPtr<FPropertyInstanceInfo> DebugInfo = GetPropertyInfo();
1703     Если (DebugInfo.IsValid())
1705       Объявляет — const FString ValStr = DebugInfo->Value.ToString();
1706       Возвращает FText::FromString(ValStr.Replace(TEXT("\n"), TEXT(" ")))
1708     Возвращает CachedErrorString
1712 Возвращает FText::GetEmpty()
```

<a id="sym-1043930"></a>

## FWatchLineItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1715 · function

```
TSharedRef<SWidget> FWatchLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 1715–1746

```
1717 Объявляет — FText NodeName = LOCTEXT("UnknownNode", "[Unknown]");
1718 Объявляет — FText GraphName = LOCTEXT("UnknownGraph", "[Unknown]");
1719 Если (const UEdGraphPin* Pin = ObjectRef.Get())
1721   Если (const UEdGraphNode* Node = Pin->GetOwningNode())
1723     Записывает в NodeName значение FText::FromString(Node->GetName())
1724     Если (const UEdGraph* Graph = Node->GetGraph())
1726       Записывает в GraphName значение FText::FromString(Graph->GetName())
1731 Объявляет — const FText ToolTipText = FText::FormatNamed(LOCTEXT("NavWatchLoc", "Navigate to the watch location\nGraph: {GraphName}\nNode: {NodeName}"), TEXT("GraphName"), GraphName, TEXT("NodeName"), NodeName );
1736 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FWatchLineItem::GetDisplayName) .HighlightText(this, &FWatchLineItem::GetHighlightText, InSearchString) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .OnNavigate(this, &FWatchLineItem::OnNavigateToWatchLocation) .Text(this, &FWatchLineItem::GetDisplayName) .ToolTipText(ToolTipText) ]
```

<a id="sym-1043931"></a>

## FWatchLineItem::GenerateValueWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1748 · function

```
TSharedRef<SWidget> FWatchLineItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 1748–1753

```
1750 Возвращает SNew(SKismetDebugTreePropertyValueWidget, InSearchString) .PropertyInfo(this, &FWatchLineItem::GetPropertyInfo) .TreeItem(AsShared())
```

<a id="sym-1043932"></a>

## FWatchLineItem::GetValueIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1755 · function

```
TSharedRef<SWidget> FWatchLineItem::GetValueIcon()
```

AST · строки 1755–1789

```
1757 Объявляет — TSharedPtr<FPropertyInstanceInfo> PropertyInfo = GetPropertyInfo();
1758 Если (PropertyInfo.IsValid())
1760   Если (UObject* Object = PropertyInfo->Object.Get())
1762     Если (Object->IsAsset())
1764       Объявляет — FAssetThumbnailConfig ThumbnailConfig;
1766       Если (FSlateApplication::Get().InKismetDebuggingMode())
1768         Записывает в ThumbnailConfig.bForceGenericThumbnail значение true
1771       Объявляет — TSharedPtr<FAssetThumbnail> Thumb = MakeShared<FAssetThumbnail>(Object, ThumbnailIconResolution, ThumbnailIconResolution, UThumbnailManager::Get().GetSharedThumbnailPool());
1772       Возвращает SNew(SButton) .OnClicked(this, &FWatchLineItem::OpenEditorForAsset) .ToolTipText(this, &FWatchLineItem::GetAssetThumbnailTooltip) .ButtonStyle(FAppStyle::Get(), "NoBorder") [ SNew(SBox) .MaxDesiredHeight(ThumbnailIconSize) .MaxDesiredWidth(ThumbnailIconSize) [ Thumb->MakeThumbnailWidget(ThumbnailConfig) ] ]
1788 Возвращает FDebugLineItem::GetValueIcon()
```

<a id="sym-1043933"></a>

## FWatchLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1792 · function

```
TSharedRef<SWidget> FWatchLineItem::GetNameIcon()
```

AST · строки 1792–1824

```
1794 Объявляет — TSharedPtr<SLayeredImage> LayeredImage;
1795 Объявляет — TSharedRef<SWidget> NameIcon = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(this, &FWatchLineItem::GetIconTooltipText) .OnClicked(this, &FWatchLineItem::OpenEditorForType) [ SNew(SOverlay) .ToolTipText(this, &FWatchLineItem::GetTypename) + SOverlay::Slot() .Padding(FMargin(10.f, 0.f, 0.f, 0.f)) [ SAssignNew(LayeredImage, SLayeredImage) .Image(this, &FWatchLineItem::GetPinIcon) .ColorAndOpacity(this, &FWatchLineItem::GetPinIconColor) ] + SOverlay::Slot() .HAlign(HAlign_Left) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Kismet.WatchIcon"))) .Visibility(this, &FWatchLineItem::GetWatchIconVisibility) ] ];
1818 Вызывает LayeredImage->AddLayer( TAttribute<const FSlateBrush*>(this, &FWatchLineItem::GetSecondaryPinIcon), TAttribute<FSlateColor>(this, &FWatchLineItem::GetSecondaryPinIconColor) )
1823 Возвращает NameIcon
```

<a id="sym-1043934"></a>

## FWatchLineItem::GetPinIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1826 · function

```
const FSlateBrush * FWatchLineItem::GetPinIcon() const
```

AST · строки 1826–1845

```
1828 Объявляет — TSharedPtr<FPropertyInstanceInfo> ThisDebugInfo = GetPropertyInfo();
1829 Если (ThisDebugInfo.IsValid())
1831   Объявляет — FSlateColor BaseColor;
1832   Объявляет — FSlateColor SecondaryColor;
1833   Объявляет — FSlateBrush const* SecondaryIcon;
1834   Объявляет — const FSlateBrush* Icon = FBlueprintEditor::GetVarIconAndColorFromProperty( ThisDebugInfo->Property.Get(), BaseColor, SecondaryIcon, SecondaryColor );
1841   Возвращает Icon
1844 Возвращает FAppStyle::GetBrush(TEXT("NoBrush"))
```

<a id="sym-1043935"></a>

## FWatchLineItem::GetSecondaryPinIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1847 · function

```
const FSlateBrush * FWatchLineItem::GetSecondaryPinIcon() const
```

AST · строки 1847–1866

```
1849 Объявляет — TSharedPtr<FPropertyInstanceInfo> ThisDebugInfo = GetPropertyInfo();
1850 Если (ThisDebugInfo.IsValid())
1852   Объявляет — FSlateColor BaseColor;
1853   Объявляет — FSlateColor SecondaryColor;
1854   Объявляет — FSlateBrush const* SecondaryIcon;
1855   Объявляет — const FSlateBrush* Icon = FBlueprintEditor::GetVarIconAndColorFromProperty( ThisDebugInfo->Property.Get(), BaseColor, SecondaryIcon, SecondaryColor );
1862   Возвращает SecondaryIcon
1865 Возвращает FAppStyle::GetBrush(TEXT("NoBrush"))
```

<a id="sym-1043936"></a>

## FWatchLineItem::GetPinIconColor

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1868 · function

```
FSlateColor FWatchLineItem::GetPinIconColor() const
```

AST · строки 1868–1892

```
1870 Объявляет — FSlateColor PinIconColor = FLinearColor::White;
1872 Если (UEdGraphPin* ObjectToFocus = ObjectRef.Get())
1874   Объявляет — TSharedPtr<FPropertyInstanceInfo> ThisDebugInfo = GetPropertyInfo();
1875   Если (ThisDebugInfo.IsValid())
1877     Если (const UEdGraphSchema* Schema = ObjectToFocus->GetSchema())
1879       Записывает в PinIconColor значение Schema->GetPinTypeColor(ObjectToFocus->PinType)
1883   Если (FKismetDebugUtilities::IsPinBeingWatched(FBlueprintEditorUtils::FindBlueprintForNode(ObjectToFocus->GetOwningNode()), ObjectToFocus, PathToProperty))
1885     Объявляет — FLinearColor Color = PinIconColor.GetSpecifiedColor();
1886     Записывает в Color.A значение 0.3f
1887     Записывает в PinIconColor значение Color
1891 Возвращает PinIconColor
```

<a id="sym-1043937"></a>

## FWatchLineItem::GetSecondaryPinIconColor

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1894 · function

```
FSlateColor FWatchLineItem::GetSecondaryPinIconColor() const
```

AST · строки 1894–1919

```
1896 Объявляет — FSlateColor PinIconColor = FLinearColor::White;
1898 Если (UEdGraphPin* ObjectToFocus = ObjectRef.Get())
1900   Объявляет — TSharedPtr<FPropertyInstanceInfo> ThisDebugInfo = GetPropertyInfo();
1901   Если (ThisDebugInfo.IsValid())
1903     Если (const UEdGraphSchema* Schema = ObjectToFocus->GetSchema())
1905       Записывает в PinIconColor значение Schema->GetSecondaryPinTypeColor(ObjectToFocus->PinType)
1909   Если (FKismetDebugUtilities::IsPinBeingWatched(FBlueprintEditorUtils::FindBlueprintForNode(ObjectToFocus->GetOwningNode()), ObjectToFocus, PathToProperty))
1911     Объявляет — FLinearColor Color = PinIconColor.GetSpecifiedColor();
1912     Записывает в Color.A значение 0.3f
1913     Записывает в PinIconColor значение Color
1918 Возвращает PinIconColor
```

<a id="sym-1043938"></a>

## FWatchLineItem::GetWatchIconVisibility

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1921 · function

```
EVisibility FWatchLineItem::GetWatchIconVisibility() const
```

AST · строки 1921–1931

```
1923 Если (const UEdGraphPin* Pin = ObjectRef.Get())
1925   Возвращает FKismetDebugUtilities::IsPinBeingWatched(FBlueprintEditorUtils::FindBlueprintForNode(Pin->GetOwningNode()), Pin, PathToProperty) ? EVisibility::Visible : EVisibility::Collapsed
1930 Возвращает EVisibility::Collapsed
```

<a id="sym-1043939"></a>

## FWatchLineItem::GetTypename

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1933 · function

```
FText FWatchLineItem::GetTypename() const
```

AST · строки 1933–1942

```
1935 Объявляет — TSharedPtr<FPropertyInstanceInfo> ThisDebugInfo = GetPropertyInfo();
1936 Если (ThisDebugInfo.IsValid())
1938   Возвращает UEdGraphSchema_K2::TypeToText(ThisDebugInfo->Property.Get())
1941 Возвращает FText::GetEmpty()
```

<a id="sym-1043940"></a>

## FWatchLineItem::OnNavigateToWatchLocation

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1944 · function

```
void FWatchLineItem::OnNavigateToWatchLocation()
```

AST · строки 1944–1950

```
1946 Если (UEdGraphPin* ObjectToFocus = ObjectRef.Get())
1948   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnPin(ObjectToFocus)
```

<a id="sym-1043941"></a>

## FWatchLineItem::GetPropertyInfo

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 1952 · function

```
TSharedPtr<FPropertyInstanceInfo> FWatchLineItem::GetPropertyInfo() const
```

AST · строки 1952–2000

```
1954 Если (CachedPropertyInfo.IsValid())
1956   Возвращает CachedPropertyInfo
1959 Если (UEdGraphPin* ObjectToFocus = ObjectRef.Get())
1962   Объявляет — UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
1965   Объявляет — UObject* ParentObject = ParentObjectRef.Get();
1966   Если ((ParentBlueprint != ParentObject) && (ParentBlueprint != nullptr))
1968     Объявляет — TSharedPtr<FPropertyInstanceInfo> DebugInfo;
1969     Объявляет — const FKismetDebugUtilities::EWatchTextResult WatchStatus = FKismetDebugUtilities::GetDebugInfo(DebugInfo, ParentBlueprint, ParentObject, ObjectToFocus);
1970     Выбор ветви — switch (WatchStatus)
1972       Ветка FKismetDebugUtilities::EWTR_Valid
1974         Вызывает check(DebugInfo)
1975         Если (PathToProperty.IsEmpty())
1977           Записывает в CachedPropertyInfo значение DebugInfo
1979         Иначе
1981           Записывает в CachedPropertyInfo значение DebugInfo->ResolvePathToProperty(PathToProperty)
1983         Возвращает CachedPropertyInfo
1986       Ветка FKismetDebugUtilities::EWTR_NotInScope
1987         Записывает в CachedErrorString значение LOCTEXT("NotInScope", "Not in scope")
1989       Ветка FKismetDebugUtilities::EWTR_NoProperty
1990         Записывает в CachedErrorString значение LOCTEXT("UnknownProperty", "No debug data")
1992       Ветка default
1993       Ветка FKismetDebugUtilities::EWTR_NoDebugObject
1994         Записывает в CachedErrorString значение LOCTEXT("NoDebugObject", "No debug object")
1999 Возвращает nullptr
```

<a id="sym-1043942"></a>

## FWatchChildLineItem::AddWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2005 · function

```
void FWatchChildLineItem::AddWatch()
```

AST · строки 2005–2012

```
2007 Объявляет — TArray<FName> PathToProperty;
2008 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
2010   Вызывает FKismetDebugUtilities::AddPinWatch(FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode()), FBlueprintWatchedPin(PinToWatch, MoveTemp(PathToProperty)))
```

<a id="sym-1043943"></a>

## FWatchChildLineItem::CanAddWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2014 · function

```
bool FWatchChildLineItem::CanAddWatch() const
```

AST · строки 2014–2023

```
2016 Объявляет — TArray<FName> PathToProperty;
2017 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
2019   Возвращает FKismetDebugUtilities::CanWatchPin(FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode()), PinToWatch, PathToProperty)
2022 Возвращает false
```

<a id="sym-1043944"></a>

## FWatchChildLineItem::ClearWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2025 · function

```
void FWatchChildLineItem::ClearWatch()
```

AST · строки 2025–2032

```
2027 Объявляет — TArray<FName> PathToProperty;
2028 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
2030   Вызывает FKismetDebugUtilities::RemovePinWatch(FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode()), PinToWatch, PathToProperty)
```

<a id="sym-1043945"></a>

## FWatchChildLineItem::CanClearWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2034 · function

```
bool FWatchChildLineItem::CanClearWatch() const
```

AST · строки 2034–2043

```
2036 Объявляет — TArray<FName> PathToProperty;
2037 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
2039   Возвращает FKismetDebugUtilities::IsPinBeingWatched(FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode()), PinToWatch, PathToProperty)
2042 Возвращает false
```

<a id="sym-1043946"></a>

## FWatchChildLineItem::ViewInDebugger

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2045 · function

```
void FWatchChildLineItem::ViewInDebugger()
```

AST · строки 2045–2061

```
2048 Если (CanAddWatch())
2050   Вызывает AddWatch()
2053 Объявляет — TArray<FName> PathToProperty;
2054 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
2056   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode());
2057   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FBlueprintEditorTabs::BlueprintDebuggerID)
2058   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::Get().LoadModuleChecked<FBlueprintEditorModule>(TEXT("Kismet"));
2059   Вызывает BlueprintEditorModule.GetBlueprintDebugger()->SetDebuggedBlueprint(Blueprint)
```

<a id="sym-1043947"></a>

## FWatchChildLineItem::CanViewInDebugger

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2063 · function

```
bool FWatchChildLineItem::CanViewInDebugger() const
```

AST · строки 2063–2073

```
2065 Объявляет — TArray<FName> PathToProperty;
2066 Если (UEdGraphPin* PinToWatch = BuildPathToProperty(PathToProperty))
2068   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(PinToWatch->GetOwningNode());
2069   Возвращает FKismetDebugUtilities::IsPinBeingWatched(Blueprint, PinToWatch, PathToProperty) || FKismetDebugUtilities::CanWatchPin(Blueprint, PinToWatch, PathToProperty)
2072 Возвращает false
```

<a id="sym-1043948"></a>

## FWatchChildLineItem::BuildPathToProperty

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2075 · function

```
UEdGraphPin * FWatchChildLineItem::BuildPathToProperty(TArray<FName> & OutPathToProperty) const
```

AST · строки 2075–2133

```
2077 Объявляет — UEdGraphPin* PinToWatch = nullptr;
2078 Вызывает OutPathToProperty.Reset()
2080 Объявляет — auto AddPropertyToPath = [&OutPathToProperty](const TSharedRef<FPropertyInstanceInfo>& InPropertyInfo) { if (InPropertyInfo->bIsInContainer) { // display name of map elements is their key exported to text OutPathToProperty.Emplace(InPropertyInfo->DisplayName.ToString()); } else { OutPathToProperty.Emplace(InPropertyInfo->Property->GetAuthoredName()); } };
2093 Вызывает AddPropertyToPath(Data)
2095 Объявляет — FDebugTreeItemPtr Parent = ParentTreeItem.Pin();
2096 Цикл с условием — while (Parent.IsValid())
2098   Если (Parent->GetType() == DLT_Watch)
2101     Объявляет — TSharedPtr<FWatchLineItem> ParentAsWatch = StaticCastSharedPtr<FWatchLineItem>(Parent);
2102     Записывает в PinToWatch значение ParentAsWatch->GetPin().Get()
2105     Объявляет — const TArray<FName>& ParentPath = ParentAsWatch->GetPathToProperty();
2106     Цикл — for (int32 PathIndex = ParentPath.Num() - 1; PathIndex >= 0; --PathIndex)
2108       Вызывает OutPathToProperty.Emplace(ParentPath[PathIndex])
2111     Выходит из ближайшего цикла или switch — break;
2114   Если (Parent->GetType() == DLT_WatchChild)
2117     Объявляет — TSharedPtr<FWatchChildLineItem> ParentAsChild = StaticCastSharedPtr<FWatchChildLineItem>(Parent);
2119     Вызывает AddPropertyToPath(ParentAsChild->Data)
2121     Записывает в Parent значение ParentAsChild->ParentTreeItem.Pin()
2123   Иначе
2125     Вызывает Parent.Reset()
2130 Вызывает Algo::Reverse(OutPathToProperty)
2132 Возвращает PinToWatch
```

<a id="sym-1043949"></a>

## FWatchChildLineItem::BuildPathToProperty::__anon4a0a141f0602

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2081 · function

```
FWatchChildLineItem::BuildPathToProperty::__anon4a0a141f0602(const TSharedRef<FPropertyInstanceInfo>& InPropertyInfo)
```

Лямбда AST · строки 2081–2091

```
2080 Захват лямбды — [&OutPathToProperty]
2082 Если (InPropertyInfo->bIsInContainer)
2085   Вызывает OutPathToProperty.Emplace(InPropertyInfo->DisplayName.ToString())
2087 Иначе
2089   Вызывает OutPathToProperty.Emplace(InPropertyInfo->Property->GetAuthoredName())
```

<a id="sym-1043950"></a>

## FBreakpointLineItem::FBreakpointLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2144 · function

```
FBreakpointLineItem::FBreakpointLineItem(TSoftObjectPtr<UEdGraphNode> BreakpointToWatch,UObject * ParentObject)
```

AST · строки 2144–2149

```
2145 Инициализирует — : FDebugLineItem(DLT_Breakpoint)
2147 Записывает в BreakpointNode значение BreakpointToWatch
2148 Записывает в ParentObjectRef значение ParentObject
```

<a id="sym-1043951"></a>

## FBreakpointLineItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2151 · function

```
TSharedRef<SWidget> FBreakpointLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 2151–2163

```
2153 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FBreakpointLineItem::GetDisplayName) .HighlightText(this, &FBreakpointLineItem::GetHighlightText, InSearchString) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .Text(this, &FBreakpointLineItem::GetDisplayName) .ToolTipText(LOCTEXT("NavBreakpointLoc", "Navigate to the breakpoint location")) .OnNavigate(this, &FBreakpointLineItem::OnNavigateToBreakpointLocation) ]
```

<a id="sym-1043952"></a>

## FBreakpointLineItem::ExtendContextMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2165 · function

```
void FBreakpointLineItem::ExtendContextMenu(class FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

AST · строки 2165–2216

```
2167 Объявляет — FBlueprintBreakpoint* Breakpoint = GetBreakpoint();
2168 Объявляет — const UBlueprint* ParentBlueprint = GetBlueprintForObject(ParentObjectRef.Get());
2172 Объявляет — FCanExecuteAction AlwaysAllowExecute;
2174 Если (Breakpoint != nullptr)
2176   Объявляет — const bool bNewEnabledState = !Breakpoint->IsEnabledByUser();
2178   Объявляет — FUIAction ToggleThisBreakpoint( FExecuteAction::CreateSP(this, &FBreakpointLineItem::ToggleBreakpoint), AlwaysAllowExecute );
2183   Если (bNewEnabledState)
2186     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableBreakpoint", "Enable breakpoint"), LOCTEXT("EnableBreakpoint_ToolTip", "Enable this breakpoint; the debugger will appear when this node is about to be executed."), FSlateIcon(), ToggleThisBreakpoint)
2192   Иначе
2195     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisableBreakpoint", "Disable breakpoint"), LOCTEXT("DisableBreakpoint_ToolTip", "Disable this breakpoint."), FSlateIcon(), ToggleThisBreakpoint)
2203 Если ((Breakpoint != nullptr) && (ParentBlueprint != nullptr))
2205   Объявляет — FUIAction ClearThisBreakpoint( FExecuteAction::CreateSP(this, &FBreakpointLineItem::ClearBreakpoint), AlwaysAllowExecute );
2210   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearBreakpoint", "Remove breakpoint"), LOCTEXT("ClearBreakpoint_ToolTip", "Remove the breakpoint from this node."), FSlateIcon(), ClearThisBreakpoint)
```

<a id="sym-1043953"></a>

## FBreakpointLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2218 · function

```
TSharedRef<SWidget> FBreakpointLineItem::GetNameIcon()
```

AST · строки 2218–2230

```
2220 Возвращает SNew(SButton) .OnClicked(this, &FBreakpointLineItem::OnUserToggledEnabled) .ToolTipText(LOCTEXT("ToggleBreakpointButton_ToolTip", "Toggle this breakpoint")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0.0f) [ SNew(SImage) .Image(this, &FBreakpointLineItem::GetStatusImage) .ToolTipText(this, &FBreakpointLineItem::GetStatusTooltip) ]
```

<a id="sym-1043954"></a>

## FBreakpointLineItem::GetBreakpoint

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2233 · function

```
FBlueprintBreakpoint * FBreakpointLineItem::GetBreakpoint() const
```

AST · строки 2233–2243

```
2235 Если (UEdGraphNode* Node = BreakpointNode.Get())
2237   Если (const UBlueprint* Blueprint = GetBlueprintForObject(Node))
2239     Возвращает FKismetDebugUtilities::FindBreakpointForNode(Node, Blueprint)
2242 Возвращает nullptr
```

<a id="sym-1043955"></a>

## FBreakpointLineItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2245 · function

```
FDebugLineItem * FBreakpointLineItem::Duplicate() const
```

AST · строки 2245–2248

```
2247 Возвращает new FBreakpointLineItem(BreakpointNode, ParentObjectRef.Get())
```

<a id="sym-1043956"></a>

## FBreakpointLineItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2250 · function

```
bool FBreakpointLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 2250–2255

```
2252 Объявляет — FBreakpointLineItem* Other = (FBreakpointLineItem*)BaseOther;
2253 Возвращает (ParentObjectRef.Get() == Other->ParentObjectRef.Get()) && (BreakpointNode == Other->BreakpointNode)
```

<a id="sym-1043957"></a>

## FBreakpointLineItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2257 · function

```
uint32 FBreakpointLineItem::GetHash() const
```

AST · строки 2257–2260

```
2259 Возвращает HashCombine(GetTypeHash(ParentObjectRef), GetTypeHash(BreakpointNode))
```

<a id="sym-1043958"></a>

## FBreakpointLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2262 · prototype

```
FText FBreakpointLineItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043965)

<a id="sym-1043959"></a>

## FBreakpointLineItem::ToggleBreakpoint

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2265 · function

```
void FBreakpointLineItem::ToggleBreakpoint() const
```

AST · строки 2265–2271

```
2267 Если (FBlueprintBreakpoint* Breakpoint = GetBreakpoint())
2269   Вызывает FKismetDebugUtilities::SetBreakpointEnabled(*Breakpoint, !Breakpoint->IsEnabled())
```

<a id="sym-1043960"></a>

## FBreakpointLineItem::ClearBreakpoint

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2273 · function

```
void FBreakpointLineItem::ClearBreakpoint() const
```

AST · строки 2273–2282

```
2275 Если (UEdGraphNode* Node = BreakpointNode.Get())
2277   Если (UBlueprint* Blueprint = GetBlueprintForObject(Node))
2279     Вызывает FKismetDebugUtilities::RemoveBreakpointFromNode(Node, Blueprint)
```

<a id="sym-1043961"></a>

## FBreakpointLineItem::OnUserToggledEnabled

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2284 · prototype

```
FReply FBreakpointLineItem::OnUserToggledEnabled()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043966)

<a id="sym-1043962"></a>

## FBreakpointLineItem::OnNavigateToBreakpointLocation

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2285 · prototype

```
void FBreakpointLineItem::OnNavigateToBreakpointLocation()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043967)

<a id="sym-1043963"></a>

## FBreakpointLineItem::GetStatusImage

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2286 · prototype

```
const FSlateBrush * FBreakpointLineItem::GetStatusImage() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043968)

<a id="sym-1043964"></a>

## FBreakpointLineItem::GetStatusTooltip

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2287 · prototype

```
FText FBreakpointLineItem::GetStatusTooltip() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043969)

<a id="sym-1043965"></a>

## FBreakpointLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2290 · function

```
FText FBreakpointLineItem::GetDisplayName() const
```

AST · строки 2290–2297

```
2292 Если (FBlueprintBreakpoint* MyBreakpoint = GetBreakpoint())
2294   Возвращает MyBreakpoint->GetLocationDescription()
2296 Возвращает FText::GetEmpty()
```

<a id="sym-1043966"></a>

## FBreakpointLineItem::OnUserToggledEnabled

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2299 · function

```
FReply FBreakpointLineItem::OnUserToggledEnabled()
```

AST · строки 2299–2306

```
2301 Если (FBlueprintBreakpoint* MyBreakpoint = GetBreakpoint())
2303   Вызывает FKismetDebugUtilities::SetBreakpointEnabled(*MyBreakpoint, !MyBreakpoint->IsEnabledByUser())
2305 Возвращает FReply::Handled()
```

<a id="sym-1043967"></a>

## FBreakpointLineItem::OnNavigateToBreakpointLocation

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2308 · function

```
void FBreakpointLineItem::OnNavigateToBreakpointLocation()
```

AST · строки 2308–2314

```
2310 Если (FBlueprintBreakpoint* MyBreakpoint = GetBreakpoint())
2312   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(MyBreakpoint->GetLocation())
```

<a id="sym-1043968"></a>

## FBreakpointLineItem::GetStatusImage

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2316 · function

```
const FSlateBrush * FBreakpointLineItem::GetStatusImage() const
```

AST · строки 2316–2331

```
2318 Если (FBlueprintBreakpoint* MyBreakpoint = GetBreakpoint())
2320   Если (MyBreakpoint->IsEnabledByUser())
2322     Возвращает FAppStyle::GetBrush(FKismetDebugUtilities::IsBreakpointValid(*MyBreakpoint) ? TEXT("Kismet.Breakpoint.EnabledAndValid") : TEXT("Kismet.Breakpoint.EnabledAndInvalid"))
2324   Иначе
2326     Возвращает FAppStyle::GetBrush(TEXT("Kismet.Breakpoint.Disabled"))
2330 Возвращает FAppStyle::GetDefaultBrush()
```

<a id="sym-1043969"></a>

## FBreakpointLineItem::GetStatusTooltip

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2333 · function

```
FText FBreakpointLineItem::GetStatusTooltip() const
```

AST · строки 2333–2350

```
2335 Если (FBlueprintBreakpoint* MyBreakpoint = GetBreakpoint())
2337   Если (!FKismetDebugUtilities::IsBreakpointValid(*MyBreakpoint))
2339     Возвращает LOCTEXT("Breakpoint_NoHit", "This breakpoint will not be hit because its node generated no code")
2341   Иначе
2343     Возвращает MyBreakpoint->IsEnabledByUser() ? LOCTEXT("ActiveBreakpoint", "Active breakpoint") : LOCTEXT("InactiveBreakpoint", "Inactive breakpoint")
2346 Иначе
2348   Возвращает LOCTEXT("NoBreakpoint", "No Breakpoint")
```

<a id="sym-1043970"></a>

## FBreakpointParentItem::FBreakpointParentItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2361 · function

```
FBreakpointParentItem::FBreakpointParentItem(TWeakObjectPtr<UBlueprint> InBlueprint)
```

AST · строки 2361–2365

```
2362 Инициализирует — : FLineItemWithChildren(DLT_BreakpointParent) , Blueprint(InBlueprint)
2364 Пустое тело функции.
```

<a id="sym-1043971"></a>

## FBreakpointParentItem::ExtendContextMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2367 · function

```
void FBreakpointParentItem::ExtendContextMenu(FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

AST · строки 2367–2426

```
2369 Если (FKismetDebugUtilities::BlueprintHasBreakpoints(Blueprint.Get()))
2371   Объявляет — const FUIAction ClearAllBreakpoints( FExecuteAction::CreateSP(this, &FBreakpointParentItem::ClearAllBreakpoints), FCanExecuteAction() // always allow );
2376   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearBreakpoints", "Remove all breakpoints"), LOCTEXT("ClearBreakpoints_ToolTip", "Clear all breakpoints in this blueprint"), FSlateIcon(), ClearAllBreakpoints)
2382   Объявляет — const bool bEnabledBreakpointExists = FKismetDebugUtilities::FindBreakpointByPredicate( Blueprint.Get(), [](const FBlueprintBreakpoint& Breakpoint)->bool { return Breakpoint.IsEnabled(); } ) != nullptr;
2390   Если (bEnabledBreakpointExists)
2392     Объявляет — const FUIAction DisableAllBreakpoints( FExecuteAction::CreateSP(this, &FBreakpointParentItem::DisableAllBreakpoints), FCanExecuteAction() // always allow );
2397     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisableBreakpoints", "Disable all breakpoints"), LOCTEXT("DisableBreakpoints_ToolTip", "Disable all breakpoints in this blueprint"), FSlateIcon(), DisableAllBreakpoints)
2404   Объявляет — const bool bDisabledBreakpointExists = FKismetDebugUtilities::FindBreakpointByPredicate( Blueprint.Get(), [](const FBlueprintBreakpoint& Breakpoint)->bool { return !Breakpoint.IsEnabled(); } ) != nullptr;
2412   Если (bDisabledBreakpointExists)
2414     Объявляет — const FUIAction EnableAllBreakpoints( FExecuteAction::CreateSP(this, &FBreakpointParentItem::EnableAllBreakpoints), FCanExecuteAction() // always allow );
2419     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableBreakpoints", "Enable all breakpoints"), LOCTEXT("EnableBreakpoints_ToolTip", "Enable all breakpoints in this blueprint"), FSlateIcon(), EnableAllBreakpoints)
```

<a id="sym-1043972"></a>

## FBreakpointParentItem::ExtendContextMenu::__anon4a0a141f0702

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2385 · function

```
bool FBreakpointParentItem::ExtendContextMenu::__anon4a0a141f0702(const FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 2385–2387

```
2384 Захват лямбды — []
2386 Возвращает Breakpoint.IsEnabled()
```

<a id="sym-1043973"></a>

## FBreakpointParentItem::ExtendContextMenu::__anon4a0a141f0802

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2407 · function

```
bool FBreakpointParentItem::ExtendContextMenu::__anon4a0a141f0802(const FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 2407–2409

```
2406 Захват лямбды — []
2408 Возвращает !Breakpoint.IsEnabled()
```

<a id="sym-1043974"></a>

## FBreakpointParentItem::GatherChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2429 · function

```
void FBreakpointParentItem::GatherChildren(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 2429–2455

```
2432 Вызывает UpdateSearch(InSearchString, FDebugLineItem::SF_RootNode)
2434 Если (!Blueprint.IsValid())
2436   Завершает вызов без значения
2440 Вызывает FKismetDebugUtilities::ForeachBreakpoint( Blueprint.Get(), [this, &OutChildren, &InSearchString, bRespectSearch](FBlueprintBreakpoint& Breakpoint) { EnsureChildIsAdded(OutChildren, FBreakpointLineItem(Breakpoint.GetLocation(), Blueprint.Get()), InSearchString, bRespectSearch); } )
2450 Если (OutChildren.Num() == 0)
2452   Вызывает EnsureChildIsAdded(OutChildren, FMessageLineItem(LOCTEXT("NoBreakpoints", "No breakpoints").ToString()), InSearchString, bRespectSearch)
```

<a id="sym-1043975"></a>

## FBreakpointParentItem::GatherChildren::__anon4a0a141f0902

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2443 · function

```
FBreakpointParentItem::GatherChildren::__anon4a0a141f0902(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 2443–2446

```
2442 Захват лямбды — [this, &OutChildren, &InSearchString, bRespectSearch]
2444 Вызывает EnsureChildIsAdded(OutChildren, FBreakpointLineItem(Breakpoint.GetLocation(), Blueprint.Get()), InSearchString, bRespectSearch)
```

<a id="sym-1043976"></a>

## FBreakpointParentItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2457 · function

```
FText FBreakpointParentItem::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Breakpoints", "Breakpoints". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2457–2460

```
2459 Возвращает LOCTEXT("Breakpoints", "Breakpoints")
```

<a id="sym-1043977"></a>

## FBreakpointParentItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2462 · function

```
FDebugLineItem * FBreakpointParentItem::Duplicate() const
```

AST · строки 2462–2466

```
2464 Вызывает check(false)
2465 Возвращает nullptr
```

<a id="sym-1043978"></a>

## FBreakpointParentItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2468 · function

```
bool FBreakpointParentItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 2468–2472

```
2470 Вызывает check(false)
2471 Возвращает false
```

<a id="sym-1043979"></a>

## FBreakpointParentItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2474 · function

```
uint32 FBreakpointParentItem::GetHash() const
```

AST · строки 2474–2478

```
2476 Вызывает check(false)
2477 Возвращает 0
```

<a id="sym-1043980"></a>

## FBreakpointParentItem::DisableAllBreakpoints

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2482 · function

```
void FBreakpointParentItem::DisableAllBreakpoints() const
```

AST · строки 2482–2490

```
2484 Вызывает FKismetDebugUtilities::ForeachBreakpoint(Blueprint.Get(), [](FBlueprintBreakpoint& Breakpoint) { FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, false); } )
```

<a id="sym-1043981"></a>

## FBreakpointParentItem::DisableAllBreakpoints::__anon4a0a141f0a02

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2486 · function

```
FBreakpointParentItem::DisableAllBreakpoints::__anon4a0a141f0a02(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 2486–2488

```
2485 Захват лямбды — []
2487 Вызывает FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, false)
```

<a id="sym-1043982"></a>

## FBreakpointParentItem::EnableAllBreakpoints

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2492 · function

```
void FBreakpointParentItem::EnableAllBreakpoints() const
```

AST · строки 2492–2500

```
2494 Вызывает FKismetDebugUtilities::ForeachBreakpoint(Blueprint.Get(), [](FBlueprintBreakpoint& Breakpoint) { FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, true); } )
```

<a id="sym-1043983"></a>

## FBreakpointParentItem::EnableAllBreakpoints::__anon4a0a141f0b02

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2496 · function

```
FBreakpointParentItem::EnableAllBreakpoints::__anon4a0a141f0b02(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 2496–2498

```
2495 Захват лямбды — []
2497 Вызывает FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, true)
```

<a id="sym-1043984"></a>

## FBreakpointParentItem::ClearAllBreakpoints

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2502 · function

```
void FBreakpointParentItem::ClearAllBreakpoints() const
```

AST · строки 2502–2505

```
2504 Вызывает FKismetDebugUtilities::ClearBreakpoints(Blueprint.Get())
```

<a id="sym-1043985"></a>

## FDebugLineItem::SetBreakpointParentItemBlueprint

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2508 · function

```
void FDebugLineItem::SetBreakpointParentItemBlueprint(FDebugTreeItemPtr InBreakpointParentItem,TWeakObjectPtr<UBlueprint> InBlueprint)
```

AST · строки 2508–2515

```
2510 Если (ensureMsgf(InBreakpointParentItem.IsValid() && InBreakpointParentItem->Type == DLT_BreakpointParent, TEXT("TreeItem is not Valid!")))
2512   Объявляет — TSharedPtr<FBreakpointParentItem> BreakpointItem = StaticCastSharedPtr<FBreakpointParentItem>(InBreakpointParentItem);
2513   Записывает в BreakpointItem->Blueprint значение InBlueprint
```

<a id="sym-1043986"></a>

## FParentLineItem::FParentLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2526 · function

```
FParentLineItem::FParentLineItem(UObject * Object)
```

AST · строки 2526–2530

```
2527 Инициализирует — : FLineItemWithChildren(DLT_Parent)
2529 Записывает в ObjectRef значение Object
```

<a id="sym-1043987"></a>

## FParentLineItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2532 · function

```
TSharedRef<SWidget> FParentLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 2532–2542

```
2534 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FParentLineItem::GetDisplayName) .HighlightText(this, &FParentLineItem::GetHighlightText, InSearchString) [ SNew(STextBlock) .ToolTipText(this, &FParentLineItem::GetTooltipText) .Text(this, &FParentLineItem::GetDisplayName) ]
```

<a id="sym-1043988"></a>

## FParentLineItem::GetParentObject

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2544 · function

```
UObject * FParentLineItem::GetParentObject() const
```

Возвращает результат ObjectRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2544–2547

```
2546 Возвращает ObjectRef.Get()
```

<a id="sym-1043989"></a>

## FParentLineItem::GatherChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2549 · function

```
void FParentLineItem::GatherChildren(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 2549–2604

```
2552 Вызывает UpdateSearch(InSearchString, SF_RootNode)
2554 Если (UObject* ParentObject = ObjectRef.Get())
2557   Вызывает EnsureChildIsAdded(OutChildren, FSelfWatchLineItem(ParentObject), InSearchString, bRespectSearch)
2559   Объявляет — UBlueprint* ParentBP = FDebugLineItem::GetBlueprintForObject(ParentObject);
2560   Если (ParentBP != nullptr)
2563     Если (IsDebugLineTypeActive(DLT_Watch))
2565       Вызывает FKismetDebugUtilities::ForeachPinPropertyWatch(ParentBP, [this, &OutChildren, ParentObject, &InSearchString, bRespectSearch] (FBlueprintWatchedPin& WatchedPin) { EnsureChildIsAdded(OutChildren, FWatchLineItem(WatchedPin.Get(), ParentObject, WatchedPin.GetPathToProperty()), InSearchString, bRespectSearch); } )
2575     Если (IsDebugLineTypeActive(DLT_LatentAction))
2577       Если (UWorld* World = GEngine->GetWorldFromContextObject(ParentObject, EGetWorldErrorMode::ReturnNull))
2579         Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
2582         Объявляет — TSet<int32> UUIDSet;
2583         Вызывает LatentActionManager.GetActiveUUIDs(ParentObject, /*inout*/ UUIDSet)
2586         Цикл — for (TSet<int32>::TConstIterator RemainingIt(UUIDSet); RemainingIt; ++RemainingIt)
2588           Объявляет — const int32 UUID = *RemainingIt;
2589           Вызывает EnsureChildIsAdded(OutChildren, FLatentActionLineItem(UUID, ParentObject), InSearchString, bRespectSearch)
2596     Если (OutChildren.Num() == 0)
2598       Вызывает EnsureChildIsAdded(OutChildren, FMessageLineItem(LOCTEXT("NoDebugInfo", "No debugging info").ToString()), InSearchString, bRespectSearch)
```

<a id="sym-1043990"></a>

## FParentLineItem::GatherChildren::__anon4a0a141f0c02

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2567 · function

```
FParentLineItem::GatherChildren::__anon4a0a141f0c02(FBlueprintWatchedPin& WatchedPin)
```

Лямбда AST · строки 2567–2570

```
2566 Захват лямбды — [this, &OutChildren, ParentObject, &InSearchString, bRespectSearch]
2568 Вызывает EnsureChildIsAdded(OutChildren, FWatchLineItem(WatchedPin.Get(), ParentObject, WatchedPin.GetPathToProperty()), InSearchString, bRespectSearch)
```

<a id="sym-1043991"></a>

## FParentLineItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2606 · function

```
TSharedRef<SWidget> FParentLineItem::GetNameIcon()
```

AST · строки 2606–2612

```
2608 Возвращает SNew(SImage) .Image(this, &FParentLineItem::GetStatusImage) .ColorAndOpacity_Raw(this, &FParentLineItem::GetStatusColor) .ToolTipText(this, &FParentLineItem::GetStatusTooltip)
```

<a id="sym-1043992"></a>

## FParentLineItem::GetStatusImage

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2614 · function

```
const FSlateBrush * FParentLineItem::GetStatusImage() const
```

AST · строки 2614–2625

```
2616 Если (SKismetDebuggingView::CurrentActiveObject == ObjectRef)
2618   Возвращает FAppStyle::GetBrush(TEXT("Kismet.Trace.CurrentIndex"))
2620 Если (ObjectRef.IsValid())
2622   Возвращает FSlateIconFinder::FindIconBrushForClass(ObjectRef->GetClass())
2624 Возвращает FAppStyle::GetBrush(TEXT("None"))
```

<a id="sym-1043993"></a>

## FParentLineItem::GetStatusColor

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2627 · function

```
FSlateColor FParentLineItem::GetStatusColor() const
```

AST · строки 2627–2635

```
2629 Если (SKismetDebuggingView::CurrentActiveObject == ObjectRef)
2631   Возвращает FSlateColor(EStyleColor::AccentYellow)
2633 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
2634 Возвращает Settings->ObjectPinTypeColor
```

<a id="sym-1043994"></a>

## FParentLineItem::GetStatusTooltip

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2637 · function

```
FText FParentLineItem::GetStatusTooltip() const
```

AST · строки 2637–2644

```
2639 Если (SKismetDebuggingView::CurrentActiveObject == ObjectRef)
2641   Возвращает LOCTEXT("BreakpointHIt", "Breakpoint Hit")
2643 Возвращает FText::GetEmpty()
```

<a id="sym-1043995"></a>

## FParentLineItem::ExtendContextMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2646 · function

```
void FParentLineItem::ExtendContextMenu(class FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

AST · строки 2646–2664

```
2648 Если (UBlueprint* BP = Cast<UBlueprint>(ObjectRef.Get()))
2650   Если (FKismetDebugUtilities::BlueprintHasPinWatches(BP))
2652     Объявляет — FUIAction ClearAllWatches( FExecuteAction::CreateSP(this, &FParentLineItem::ClearAllWatches), FCanExecuteAction() // always allow );
2657     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearWatches", "Clear all watches"), LOCTEXT("ClearWatches_ToolTip", "Clear all watches in this blueprint"), FSlateIcon(), ClearAllWatches)
```

<a id="sym-1043996"></a>

## FParentLineItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2666 · function

```
FDebugLineItem * FParentLineItem::Duplicate() const
```

AST · строки 2666–2669

```
2668 Возвращает new FParentLineItem(ObjectRef.Get())
```

<a id="sym-1043997"></a>

## FParentLineItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2671 · function

```
bool FParentLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 2671–2675

```
2673 Объявляет — FParentLineItem* Other = (FParentLineItem*)BaseOther;
2674 Возвращает ObjectRef.Get() == Other->ObjectRef.Get()
```

<a id="sym-1043998"></a>

## FParentLineItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2677 · function

```
uint32 FParentLineItem::GetHash() const
```

Возвращает результат GetTypeHash с аргументами ObjectRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2677–2680

```
2679 Возвращает GetTypeHash(ObjectRef)
```

<a id="sym-1043999"></a>

## FParentLineItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2682 · function

```
FText FParentLineItem::GetDisplayName() const
```

AST · строки 2682–2695

```
2684 Объявляет — UObject* Object = ObjectRef.Get();
2685 Объявляет — AActor* Actor = Cast<AActor>(Object);
2687 Если (Actor != nullptr)
2689   Возвращает FText::FromString(Actor->GetActorLabel())
2691 Иначе
2693   Возвращает (Object != nullptr) ? FText::FromString(Object->GetName()) : LOCTEXT("nullptr", "(nullptr)")
```

<a id="sym-1044000"></a>

## FParentLineItem::ClearAllWatches

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2699 · function

```
void FParentLineItem::ClearAllWatches() const
```

AST · строки 2699–2705

```
2701 Если (UBlueprint* Blueprint = Cast<UBlueprint>(ObjectRef.Get()))
2703   Вызывает FKismetDebugUtilities::ClearPinWatches(Blueprint)
```

