# Записи 1046001–1047000

[По модулям](README.md) · [Предыдущий том](symbols-1046.md) · [Следующий том](symbols-1048.md)

<a id="sym-1046001"></a>

## STimelineEditor::SetInputViewRange

Source/Editor/Kismet/Private/STimelineEditor.h, строка 287 · prototype

```
void STimelineEditor::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045922)

<a id="sym-1046002"></a>

## STimelineEditor::SetOutputViewRange

Source/Editor/Kismet/Private/STimelineEditor.h, строка 288 · prototype

```
void STimelineEditor::SetOutputViewRange(float InViewMinOutput,float InViewMaxOutput)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045923)

<a id="sym-1046003"></a>

## STimelineEditor::OnVerifyTrackNameCommit

Source/Editor/Kismet/Private/STimelineEditor.h, строка 291 · prototype

```
bool STimelineEditor::OnVerifyTrackNameCommit(const FText & TrackName,FText & OutErrorMessage,FTTTrackBase * TrackBase,STimelineEdTrack * Track)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045944)

Комментарий исходника

```
When user attempts to commit the name of a track
```

<a id="sym-1046004"></a>

## STimelineEditor::OnTrackNameCommitted

Source/Editor/Kismet/Private/STimelineEditor.h, строка 293 · prototype

```
void STimelineEditor::OnTrackNameCommitted(const FText & Name,ETextCommit::Type CommitInfo,FTTTrackBase * TrackBase,STimelineEdTrack * Track)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045945)

Комментарий исходника

```
When user commits the name of a track
```

<a id="sym-1046005"></a>

## STimelineEditor::CreateNewCurve

Source/Editor/Kismet/Private/STimelineEditor.h, строка 296 · prototype

```
UCurveBase * STimelineEditor::CreateNewCurve(FTTTrackBase::ETrackType Type)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045926)

Комментарий исходника

```
Create curve object based on curve type
```

<a id="sym-1046006"></a>

## STimelineEditor::OnReorderTracks

Source/Editor/Kismet/Private/STimelineEditor.h, строка 298 · prototype

```
void STimelineEditor::OnReorderTracks(int32 DisplayIndex,int32 DirectionDelta)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045946)

<a id="sym-1046007"></a>

## STimelineEditor::GetTimelineDesiredSize

Source/Editor/Kismet/Private/STimelineEditor.h, строка 301 · prototype

```
FVector2D STimelineEditor::GetTimelineDesiredSize() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045954)

Комментарий исходника

```
Gets the desired size for timelines
```

<a id="sym-1046008"></a>

## STimelineEditor::OnKeyDown

Source/Editor/Kismet/Private/STimelineEditor.h, строка 304 · prototype

```
FReply STimelineEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045951)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1046009"></a>

## STimelineEditor::MakeTrackWidget

Source/Editor/Kismet/Private/STimelineEditor.h, строка 308 · prototype

```
TSharedRef<ITableRow> STimelineEditor::MakeTrackWidget(TSharedPtr<FTimelineEdTrack> Track,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045924)

Комментарий исходника

```
Used by list view to create a track widget from the track item struct
```

<a id="sym-1046010"></a>

## STimelineEditor::CreateNewTrack

Source/Editor/Kismet/Private/STimelineEditor.h, строка 310 · prototype

```
void STimelineEditor::CreateNewTrack(FTTTrackBase::ETrackType Type)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045925)

Комментарий исходника

```
Add a new track to the timeline
```

<a id="sym-1046011"></a>

## STimelineEditor::CanDeleteSelectedTracks

Source/Editor/Kismet/Private/STimelineEditor.h, строка 313 · prototype

```
bool STimelineEditor::CanDeleteSelectedTracks() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045927)

Комментарий исходника

```
Checks if the user can delete the selected tracks
```

<a id="sym-1046012"></a>

## STimelineEditor::OnDeleteSelectedTracks

Source/Editor/Kismet/Private/STimelineEditor.h, строка 315 · prototype

```
void STimelineEditor::OnDeleteSelectedTracks()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045928)

Комментарий исходника

```
Deletes the currently selected tracks
```

<a id="sym-1046013"></a>

## STimelineEditor::GetTimelineName

Source/Editor/Kismet/Private/STimelineEditor.h, строка 318 · prototype

```
FText STimelineEditor::GetTimelineName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045916)

Комментарий исходника

```
Get the name of the timeline we are editing
```

<a id="sym-1046014"></a>

## STimelineEditor::IsAutoPlayChecked

Source/Editor/Kismet/Private/STimelineEditor.h, строка 321 · prototype

```
ECheckBoxState STimelineEditor::IsAutoPlayChecked() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045932)

Комментарий исходника

```
Get state of autoplay box
```

<a id="sym-1046015"></a>

## STimelineEditor::OnAutoPlayChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 323 · prototype

```
void STimelineEditor::OnAutoPlayChanged(ECheckBoxState NewType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045933)

Комментарий исходника

```
Handle play box being changed
```

<a id="sym-1046016"></a>

## STimelineEditor::IsLoopChecked

Source/Editor/Kismet/Private/STimelineEditor.h, строка 326 · prototype

```
ECheckBoxState STimelineEditor::IsLoopChecked() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045934)

Комментарий исходника

```
Get state of loop box
```

<a id="sym-1046017"></a>

## STimelineEditor::OnLoopChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 328 · prototype

```
void STimelineEditor::OnLoopChanged(ECheckBoxState NewType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045935)

Комментарий исходника

```
Handle loop box being changed
```

<a id="sym-1046018"></a>

## STimelineEditor::IsReplicatedChecked

Source/Editor/Kismet/Private/STimelineEditor.h, строка 331 · prototype

```
ECheckBoxState STimelineEditor::IsReplicatedChecked() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045936)

Комментарий исходника

```
Get state of replicated box
```

<a id="sym-1046019"></a>

## STimelineEditor::OnReplicatedChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 333 · prototype

```
void STimelineEditor::OnReplicatedChanged(ECheckBoxState NewType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045937)

Комментарий исходника

```
Handle loop box being changed
```

<a id="sym-1046020"></a>

## STimelineEditor::IsUseLastKeyframeChecked

Source/Editor/Kismet/Private/STimelineEditor.h, строка 336 · prototype

```
ECheckBoxState STimelineEditor::IsUseLastKeyframeChecked() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045938)

Комментарий исходника

```
Get state of the use last keyframe checkbox
```

<a id="sym-1046021"></a>

## STimelineEditor::OnUseLastKeyframeChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 338 · prototype

```
void STimelineEditor::OnUseLastKeyframeChanged(ECheckBoxState NewType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045939)

Комментарий исходника

```
Handle toggling between use last keyframe and use length
```

<a id="sym-1046022"></a>

## STimelineEditor::IsIgnoreTimeDilationChecked

Source/Editor/Kismet/Private/STimelineEditor.h, строка 341 · prototype

```
ECheckBoxState STimelineEditor::IsIgnoreTimeDilationChecked() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045940)

Комментарий исходника

```
Get state of replicated box
```

<a id="sym-1046023"></a>

## STimelineEditor::OnIgnoreTimeDilationChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 343 · prototype

```
void STimelineEditor::OnIgnoreTimeDilationChanged(ECheckBoxState NewType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045941)

Комментарий исходника

```
Handle loop box being changed
```

<a id="sym-1046024"></a>

## STimelineEditor::GetLengthString

Source/Editor/Kismet/Private/STimelineEditor.h, строка 346 · prototype

```
FText STimelineEditor::GetLengthString() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045942)

Комментарий исходника

```
Get current length of timeline as string
```

<a id="sym-1046025"></a>

## STimelineEditor::OnLengthStringChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 348 · prototype

```
void STimelineEditor::OnLengthStringChanged(const FText & NewString,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045943)

Комментарий исходника

```
Handle length string being changed
```

<a id="sym-1046026"></a>

## STimelineEditor::IsCurveAssetSelected

Source/Editor/Kismet/Private/STimelineEditor.h, строка 351 · prototype

```
bool STimelineEditor::IsCurveAssetSelected() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045947)

Комментарий исходника

```
Function to check whether a curve asset is selected in content browser in order to enable "Add Curve Asset" button
```

<a id="sym-1046027"></a>

## STimelineEditor::CreateNewTrackFromAsset

Source/Editor/Kismet/Private/STimelineEditor.h, строка 354 · prototype

```
void STimelineEditor::CreateNewTrackFromAsset()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045948)

Комментарий исходника

```
Create new track from curve asset
```

<a id="sym-1046028"></a>

## STimelineEditor::OnItemScrolledIntoView

Source/Editor/Kismet/Private/STimelineEditor.h, строка 357 · prototype

```
void STimelineEditor::OnItemScrolledIntoView(TSharedPtr<FTimelineEdTrack> InTrackNode,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045931)

Комментарий исходника

```
Callback when a track item is scrolled into view
```

<a id="sym-1046029"></a>

## STimelineEditor::OnTimelineTickGroupChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 360 · prototype

```
void STimelineEditor::OnTimelineTickGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

Комментарий исходника

```
Callback when the TimelineTickGroup is changed via Editor controls
```

<a id="sym-1046030"></a>

## STimelineEditor::CanRenameSelectedTrack

Source/Editor/Kismet/Private/STimelineEditor.h, строка 363 · prototype

```
bool STimelineEditor::CanRenameSelectedTrack() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045949)

Комментарий исходника

```
Checks if you can rename the selected track
```

<a id="sym-1046031"></a>

## STimelineEditor::OnRequestTrackRename

Source/Editor/Kismet/Private/STimelineEditor.h, строка 365 · prototype

```
void STimelineEditor::OnRequestTrackRename() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045950)

Комментарий исходника

```
Informs the selected track that the user wants to rename it
```

<a id="sym-1046032"></a>

## STimelineEditor::MakeContextMenu

Source/Editor/Kismet/Private/STimelineEditor.h, строка 368 · prototype

```
TSharedPtr<SWidget> STimelineEditor::MakeContextMenu() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045952)

Комментарий исходника

```
Creates the right click context menu for the track list
```

<a id="sym-1046033"></a>

## STimelineEditor::SetSizeScaleValue

Source/Editor/Kismet/Private/STimelineEditor.h, строка 370 · prototype

```
void STimelineEditor::SetSizeScaleValue(float NewValue)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045955)

<a id="sym-1046034"></a>

## STimelineEditor::GetSizeScaleValue

Source/Editor/Kismet/Private/STimelineEditor.h, строка 371 · prototype

```
float STimelineEditor::GetSizeScaleValue() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045956)

<a id="sym-1046035"></a>

## STimelineEditor::MakeAddButton

Source/Editor/Kismet/Private/STimelineEditor.h, строка 373 · prototype

```
TSharedRef<SWidget> STimelineEditor::MakeAddButton()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045953)

<a id="sym-1046036"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 58 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintEditorPromotionTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1046037"></a>

## BlueprintEditorPromotionUtils::GetFullPath

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 76 · function

```
FString BlueprintEditorPromotionUtils::GetFullPath()
```

AST · строки 76–79

```
78 Возвращает FPackageName::FilenameToLongPackageName(FPaths::ProjectContentDir() + TEXT("BlueprintEditorPromotionTest"))
```

<a id="sym-1046038"></a>

## BlueprintEditorPromotionUtils::FDelayHelper::FDelayHelper

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 90 · function

```
BlueprintEditorPromotionUtils::FDelayHelper::FDelayHelper()
```

AST · строки 90–95

```
90 Инициализирует — : bIsRunning(false), StartTime(0.f), Duration(0.f)
94 Пустое тело функции.
```

<a id="sym-1046039"></a>

## BlueprintEditorPromotionUtils::FDelayHelper::IsRunning

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 100 · function

```
bool BlueprintEditorPromotionUtils::FDelayHelper::IsRunning()
```

AST · строки 100–103

```
102 Возвращает bIsRunning
```

<a id="sym-1046040"></a>

## BlueprintEditorPromotionUtils::FDelayHelper::Reset

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 108 · function

```
void BlueprintEditorPromotionUtils::FDelayHelper::Reset()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bIsRunning значение false
```

<a id="sym-1046041"></a>

## BlueprintEditorPromotionUtils::FDelayHelper::Start

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 118 · function

```
void BlueprintEditorPromotionUtils::FDelayHelper::Start(double InDuration)
```

AST · строки 118–123

```
120 Записывает в bIsRunning значение true
121 Записывает в StartTime значение FPlatformTime::Seconds()
122 Записывает в Duration значение InDuration
```

<a id="sym-1046042"></a>

## BlueprintEditorPromotionUtils::FDelayHelper::IsComplete

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 128 · function

```
bool BlueprintEditorPromotionUtils::FDelayHelper::IsComplete()
```

AST · строки 128–139

```
130 Если (IsRunning())
132   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
133   Возвращает CurrentTime - StartTime >= Duration
135 Иначе
137   Возвращает false
```

<a id="sym-1046043"></a>

## BlueprintEditorPromotionUtils::SendBlueprintResetViewCommand

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 153 · function

```
void BlueprintEditorPromotionUtils::SendBlueprintResetViewCommand()
```

AST · строки 153–162

```
155 Объявляет — const FString Context = TEXT("BlueprintEditor");
156 Объявляет — const FString Command = TEXT("ResetCamera");
158 Объявляет — FInputChord CurrentSaveChord = FEditorPromotionTestUtilities::GetOrSetUICommand(Context, Command);
160 Объявляет — const FName FocusWidgetType(TEXT("SSCSEditorViewport"));
161 Вызывает FEditorPromotionTestUtilities::SendCommandToCurrentEditor(CurrentSaveChord, FocusWidgetType)
```

<a id="sym-1046044"></a>

## BlueprintEditorPromotionUtils::CompileBlueprint

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 169 · function

```
void BlueprintEditorPromotionUtils::CompileBlueprint(UBlueprint * InBlueprint)
```

AST · строки 169–190

```
171 Вызывает FBlueprintEditorUtils::RefreshAllNodes(InBlueprint)
173 Вызывает FKismetEditorUtilities::CompileBlueprint(InBlueprint, EBlueprintCompileOptions::SkipGarbageCollection)
174 Если (InBlueprint->Status == EBlueprintStatus::BS_UpToDate)
176   Вызывает UE_LOGF(LogBlueprintEditorPromotionTests, Display, "Blueprint compiled successfully (%ls)", *InBlueprint->GetName())
178 Иначе
178   Если (InBlueprint->Status == EBlueprintStatus::BS_UpToDateWithWarnings)
180     Вызывает UE_LOGF(LogBlueprintEditorPromotionTests, Display, "Blueprint compiled successfully with warnings(%ls)", *InBlueprint->GetName())
182   Иначе
182     Если (InBlueprint->Status == EBlueprintStatus::BS_Error)
184       Вызывает UE_LOGF(LogBlueprintEditorPromotionTests, Display, "Blueprint failed to compile (%ls)", *InBlueprint->GetName())
186     Иначе
188       Вызывает UE_LOGF(LogBlueprintEditorPromotionTests, Error, "Blueprint is in an unexpected state after compiling (%ls)", *InBlueprint->GetName())
```

<a id="sym-1046045"></a>

## BlueprintEditorPromotionUtils::CreateBlueprintComponent

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 198 · function

```
USCS_Node * BlueprintEditorPromotionUtils::CreateBlueprintComponent(UBlueprint * InBlueprint,UObject * InAsset)
```

AST · строки 198–228

```
200 Объявляет — IAssetEditorInstance* OpenEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(InBlueprint, true);
201 Объявляет — FBlueprintEditor* CurrentBlueprintEditor = (FBlueprintEditor*)OpenEditor;
202 Объявляет — TSubclassOf<UActorComponent> ComponentClass = FComponentAssetBrokerage::GetPrimaryComponentForAsset(InAsset->GetClass());
204 Объявляет — USCS_Node* NewNode = InBlueprint->SimpleConstructionScript->CreateNode(ComponentClass);
206 Вызывает FComponentAssetBrokerage::AssignAssetToComponent(NewNode->ComponentTemplate, InAsset)
209 Объявляет — TArray<USCS_Node*> AllNodes = InBlueprint->SimpleConstructionScript->GetAllNodes();
210 Объявляет — USCS_Node* RootNode = AllNodes.Num() > 0 ? AllNodes[0] : NULL;
211 Если (!RootNode || (RootNode == InBlueprint->SimpleConstructionScript->GetDefaultSceneRootNode()))
214   Вызывает InBlueprint->SimpleConstructionScript->AddNode(NewNode)
216 Иначе
219   Вызывает RootNode->AddChildNode(NewNode)
223 Вызывает FKismetEditorUtilities::GenerateBlueprintSkeleton(InBlueprint, true)
225 Вызывает CurrentBlueprintEditor->UpdateSubobjectPreview(true)
227 Возвращает NewNode
```

<a id="sym-1046046"></a>

## BlueprintEditorPromotionUtils::SetComponentAsRoot

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 236 · function

```
void BlueprintEditorPromotionUtils::SetComponentAsRoot(UBlueprint * InBlueprint,USCS_Node * NewRoot)
```

AST · строки 236–266

```
240 Объявляет — TArray<USCS_Node*> AllNodes = InBlueprint->SimpleConstructionScript->GetAllNodes();
242 Объявляет — USCS_Node* OldRootNode = AllNodes[0];
243 Объявляет — USCS_Node* OldParent = NULL;
246 Цикл — for (int32 NodeIndex = 0; NodeIndex < AllNodes.Num(); ++NodeIndex)
248   Если (AllNodes[NodeIndex]->ChildNodes.Contains(NewRoot))
250     Записывает в OldParent значение AllNodes[NodeIndex]
251     Выходит из ближайшего цикла или switch — break;
255 Вызывает check(OldParent)
258 Вызывает OldParent->RemoveChildNode(NewRoot)
259 Вызывает NewRoot->Modify()
260 Записывает в NewRoot->AttachToName значение NAME_None
263 Вызывает InBlueprint->SimpleConstructionScript->RemoveNode(OldRootNode)
264 Вызывает InBlueprint->SimpleConstructionScript->AddNode(NewRoot)
265 Вызывает NewRoot->AddChildNode(OldRootNode)
```

<a id="sym-1046047"></a>

## BlueprintEditorPromotionUtils::RemoveBlueprintComponent

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 274 · function

```
void BlueprintEditorPromotionUtils::RemoveBlueprintComponent(UBlueprint * InBlueprint,USCS_Node * InNode)
```

AST · строки 274–284

```
276 Если (InNode != NULL)
279   Вызывает InNode->GetSCS()->RemoveNodeAndPromoteChildren(InNode)
282   Вызывает InNode->SetOnNameChanged(FSCSNodeNameChanged())
```

<a id="sym-1046048"></a>

## BlueprintEditorPromotionUtils::CreateNewGraphNodeFromTemplate

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 294 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::CreateNewGraphNodeFromTemplate(UK2Node * NodeTemplate,UEdGraph * InGraph,const FVector2f & GraphLocation,UEdGraphPin * ConnectPin=NULL)
```

AST · строки 294–300

```
296 Объявляет — TSharedPtr<FEdGraphSchemaAction_K2NewNode> Action = TSharedPtr<FEdGraphSchemaAction_K2NewNode>(new FEdGraphSchemaAction_K2NewNode(FText::GetEmpty(), FText::GetEmpty(), FText::GetEmpty(), 0));
297 Записывает в Action->NodeTemplate значение NodeTemplate
299 Возвращает Action->PerformAction(InGraph, ConnectPin, GraphLocation, false)
```

<a id="sym-1046049"></a>

## BlueprintEditorPromotionUtils::CreateAddComponentActionNode

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 309 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::CreateAddComponentActionNode(UBlueprint * InBlueprint,UEdGraph * InGraph,UObject * InAsset)
```

AST · строки 309–359

```
311 Объявляет — UEdGraph* TempOuter = NewObject<UEdGraph>((UObject*)InBlueprint);
312 Вызывает TempOuter->SetFlags(RF_Transient)
314 Объявляет — const FScopedTransaction PropertyChanged(LOCTEXT("AddedGraphNode", "Added a graph node"));
315 Вызывает InGraph->Modify()
318 Объявляет — UK2Node_CallFunction* CallFuncNode = NewObject<UK2Node_AddComponent>(TempOuter);
319 Объявляет — UFunction* AddComponentFn = FindFieldChecked<UFunction>(AActor::StaticClass(), UK2Node_AddComponent::GetAddComponentFunctionName());
320 Вызывает CallFuncNode->FunctionReference.SetFromField<UFunction>(AddComponentFn, FBlueprintEditorUtils::IsActorBased(InBlueprint))
322 Объявляет — UEdGraphNode* NewNode = CreateNewGraphNodeFromTemplate(CallFuncNode, InGraph, FVector2f(200.0f, 0.0f));
324 Объявляет — TSubclassOf<UActorComponent> ComponentClass = InAsset ? FComponentAssetBrokerage::GetPrimaryComponentForAsset(InAsset->GetClass()) : NULL;
325 Если ((NewNode != NULL) && (InBlueprint != NULL))
327   Объявляет — UK2Node_AddComponent* AddCompNode = CastChecked<UK2Node_AddComponent>(NewNode);
329   Вызывает ensure(NULL != Cast<UBlueprintGeneratedClass>(InBlueprint->GeneratedClass))
331   Объявляет — UActorComponent* NewTemplate = NewObject<UActorComponent>(InBlueprint->GeneratedClass, ComponentClass, NAME_None, RF_ArchetypeObject | RF_Public);
332   Вызывает InBlueprint->ComponentTemplates.Add(NewTemplate)
335   Объявляет — UEdGraphPin* TemplateNamePin = AddCompNode->GetTemplateNamePinChecked();
336   Если (TemplateNamePin)
338     Записывает в TemplateNamePin->DefaultValue значение NewTemplate->GetName()
342   Объявляет — UEdGraphPin* ReturnPin = AddCompNode->GetReturnValuePin();
343   Если (ReturnPin)
345     Записывает в ReturnPin->PinType.PinSubCategoryObject значение *ComponentClass
349   Если (InAsset != NULL)
351     Вызывает FComponentAssetBrokerage::AssignAssetToComponent(NewTemplate, InAsset)
354   Вызывает AddCompNode->ReconstructNode()
357 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(InBlueprint)
358 Возвращает NewNode
```

<a id="sym-1046050"></a>

## BlueprintEditorPromotionUtils::AddSetStaticMeshNode

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 367 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::AddSetStaticMeshNode(UBlueprint * InBlueprint,UEdGraph * InGraph)
```

AST · строки 367–379

```
369 Объявляет — UEdGraph* TempOuter = NewObject<UEdGraph>((UObject*)InBlueprint);
370 Вызывает TempOuter->SetFlags(RF_Transient)
373 Объявляет — UK2Node_CallFunction* CallFuncNode = NewObject<UK2Node_CallFunction>(TempOuter);
374 Объявляет — static FName PrintStringFunctionName(TEXT("SetStaticMesh"));
375 Объявляет — UFunction* DelayFn = FindFieldChecked<UFunction>(UStaticMeshComponent::StaticClass(), PrintStringFunctionName);
376 Вызывает CallFuncNode->FunctionReference.SetFromField<UFunction>(DelayFn, false)
378 Возвращает CreateNewGraphNodeFromTemplate(CallFuncNode, InGraph, FVector2f(850.0f, 0.0f))
```

<a id="sym-1046051"></a>

## BlueprintEditorPromotionUtils::ConnectGraphNodes

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 389 · function

```
void BlueprintEditorPromotionUtils::ConnectGraphNodes(UEdGraphNode * NodeA,const FName & PinAName,UEdGraphNode * NodeB,const FName & PinBName)
```

AST · строки 389–405

```
391 Объявляет — const FScopedTransaction PropertyChanged(LOCTEXT("ConnectedNode", "Connected graph nodes"));
392 Вызывает NodeA->GetGraph()->Modify()
394 Объявляет — UEdGraphPin* PinA = NodeA->FindPin(PinAName);
395 Объявляет — UEdGraphPin* PinB = NodeB->FindPin(PinBName);
397 Если (PinA && PinB)
399   Вызывает PinA->MakeLinkTo(PinB)
401 Иначе
403   Вызывает UE_LOGF(LogBlueprintEditorPromotionTests, Error, "Could not connect pins %ls and %ls ", *PinAName.ToString(), *PinBName.ToString())
```

<a id="sym-1046052"></a>

## BlueprintEditorPromotionUtils::PromotePinToVariable

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 414 · function

```
void BlueprintEditorPromotionUtils::PromotePinToVariable(UBlueprint * InBlueprint,UEdGraphNode * Node,const FName & PinName)
```

AST · строки 414–421

```
416 Объявляет — IAssetEditorInstance* OpenEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(InBlueprint, true);
417 Объявляет — FBlueprintEditor* CurrentBlueprintEditor = (FBlueprintEditor*)OpenEditor;
419 Объявляет — UEdGraphPin* PinToPromote = Node->FindPin(PinName);
420 Вызывает CurrentBlueprintEditor->DoPromoteToVariable2f(InBlueprint, PinToPromote, true)
```

<a id="sym-1046053"></a>

## BlueprintEditorPromotionUtils::CreatePostBeginPlayEvent

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 429 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::CreatePostBeginPlayEvent(UBlueprint * InBlueprint,UEdGraph * InGraph)
```

AST · строки 429–447

```
431 Объявляет — UEdGraph* TempOuter = NewObject<UEdGraph>((UObject*)InBlueprint);
432 Вызывает TempOuter->SetFlags(RF_Transient)
435 Объявляет — UK2Node_Event* NewEventNode = NewObject<UK2Node_Event>(TempOuter);
436 Вызывает NewEventNode->EventReference.SetExternalMember(FName(TEXT("ReceiveBeginPlay")), AActor::StaticClass())
437 Записывает в NewEventNode->bOverrideFunction значение true
440 Объявляет — UK2Node_Event* ExistingEvent = FBlueprintEditorUtils::FindOverrideForFunction(InBlueprint, NewEventNode->EventReference.GetMemberParentClass(NewEventNode->GetBlueprintClassFromNode()), NewEventNode->EventReference.GetMemberName());
442 Если (!ExistingEvent)
444   Возвращает CreateNewGraphNodeFromTemplate(NewEventNode, InGraph, FVector2f(200.0f, 0.0f))
446 Возвращает ExistingEvent
```

<a id="sym-1046054"></a>

## BlueprintEditorPromotionUtils::CreateCustomEvent

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 456 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::CreateCustomEvent(UBlueprint * InBlueprint,UEdGraph * InGraph,const FString & EventName)
```

AST · строки 456–466

```
458 Объявляет — UEdGraph* TempOuter = NewObject<UEdGraph>((UObject*)InBlueprint);
459 Вызывает TempOuter->SetFlags(RF_Transient)
462 Объявляет — UK2Node_CustomEvent* NewEventNode = NewObject<UK2Node_CustomEvent>(TempOuter);
463 Записывает в NewEventNode->CustomFunctionName значение "EventName"
465 Возвращает CreateNewGraphNodeFromTemplate(NewEventNode, InGraph, FVector2f(1200.0f, 0.0f))
```

<a id="sym-1046055"></a>

## BlueprintEditorPromotionUtils::CreateKismetFunctionTemplate

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 474 · function

```
UK2Node * BlueprintEditorPromotionUtils::CreateKismetFunctionTemplate(UObject * NodeOuter,const FName & FunctionName)
```

AST · строки 474–481

```
477 Объявляет — UK2Node_CallFunction* CallFuncNode = NewObject<UK2Node_CallFunction>(NodeOuter);
478 Объявляет — UFunction* Function = FindFieldChecked<UFunction>(UKismetSystemLibrary::StaticClass(), FunctionName);
479 Вызывает CallFuncNode->FunctionReference.SetFromField<UFunction>(Function, false)
480 Возвращает CallFuncNode
```

<a id="sym-1046056"></a>

## BlueprintEditorPromotionUtils::AddDelayNode

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 490 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::AddDelayNode(UBlueprint * InBlueprint,UEdGraph * InGraph,UEdGraphPin * ConnectPin=NULL)
```

AST · строки 490–504

```
492 Объявляет — UEdGraph* TempOuter = NewObject<UEdGraph>((UObject*)InBlueprint);
493 Вызывает TempOuter->SetFlags(RF_Transient)
495 Объявляет — const FScopedTransaction PropertyChanged(LOCTEXT("AddedGraphNode", "Added a graph node"));
496 Вызывает InGraph->Modify()
499 Объявляет — static FName DelayFunctionName(TEXT("Delay"));
500 Объявляет — UK2Node* CallFuncNode = CreateKismetFunctionTemplate(TempOuter, DelayFunctionName);
503 Возвращает CreateNewGraphNodeFromTemplate(CallFuncNode, InGraph, FVector2f(400.0f, 0.0f), ConnectPin)
```

<a id="sym-1046057"></a>

## BlueprintEditorPromotionUtils::AddPrintStringNode

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 513 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::AddPrintStringNode(UBlueprint * InBlueprint,UEdGraph * InGraph,UEdGraphPin * ConnectPin=NULL)
```

AST · строки 513–523

```
515 Объявляет — UEdGraph* TempOuter = NewObject<UEdGraph>((UObject*)InBlueprint);
516 Вызывает TempOuter->SetFlags(RF_Transient)
519 Объявляет — static FName PrintStringFunctionName(TEXT("PrintString"));
520 Объявляет — UK2Node* CallFuncNode = CreateKismetFunctionTemplate(TempOuter, PrintStringFunctionName);
522 Возвращает CreateNewGraphNodeFromTemplate(CallFuncNode, InGraph, FVector2f(680.0f, 0.0f), ConnectPin)
```

<a id="sym-1046058"></a>

## BlueprintEditorPromotionUtils::AddCallFunctionGraphNode

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 533 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::AddCallFunctionGraphNode(UBlueprint * InBlueprint,UEdGraph * InGraph,const FName & FunctionName,UEdGraphPin * ConnectPin=NULL)
```

AST · строки 533–543

```
535 Объявляет — UEdGraph* TempOuter = NewObject<UEdGraph>((UObject*)InBlueprint);
536 Вызывает TempOuter->SetFlags(RF_Transient)
539 Объявляет — UK2Node_CallFunction* CallFuncNode = NewObject<UK2Node_CallFunction>(TempOuter);
540 Вызывает CallFuncNode->FunctionReference.SetSelfMember(FunctionName)
542 Возвращает CreateNewGraphNodeFromTemplate(CallFuncNode, InGraph, FVector2f(1200.0f, 0.0f), ConnectPin)
```

<a id="sym-1046059"></a>

## BlueprintEditorPromotionUtils::AddGetSetNode

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 554 · function

```
UEdGraphNode * BlueprintEditorPromotionUtils::AddGetSetNode(UBlueprint * InBlueprint,UEdGraph * InGraph,const FString & VarName,bool bGet,float XOffset=0.f)
```

AST · строки 554–575

```
556 Объявляет — const FScopedTransaction PropertyChanged(LOCTEXT("AddedGraphNode", "Added a graph node"));
557 Вызывает InGraph->Modify()
559 Объявляет — FEdGraphSchemaAction_K2NewNode NodeInfo;
561 Объявляет — UK2Node_Variable* TemplateNode = NULL;
562 Если (bGet)
564   Записывает в TemplateNode значение NewObject<UK2Node_VariableGet>()
566 Иначе
568   Записывает в TemplateNode значение NewObject<UK2Node_VariableSet>()
571 Вызывает TemplateNode->VariableReference.SetSelfMember(FName(*VarName))
572 Записывает в NodeInfo.NodeTemplate значение TemplateNode
574 Возвращает NodeInfo.PerformAction(InGraph, NULL, FVector2f(XOffset, 130.0f), true)
```

<a id="sym-1046060"></a>

## BlueprintEditorPromotionUtils::SetPinDefaultValue

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 584 · function

```
void BlueprintEditorPromotionUtils::SetPinDefaultValue(UEdGraphNode * Node,const FName PinName,const FString & PinValue)
```

AST · строки 584–588

```
586 Объявляет — UEdGraphPin* Pin = Node->FindPin(PinName);
587 Записывает в Pin->DefaultValue значение PinValue
```

<a id="sym-1046061"></a>

## BlueprintEditorPromotionUtils::SetPinDefaultObject

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 597 · function

```
void BlueprintEditorPromotionUtils::SetPinDefaultObject(UEdGraphNode * Node,const FName PinName,UObject * PinObject)
```

AST · строки 597–601

```
599 Объявляет — UEdGraphPin* Pin = Node->FindPin(PinName);
600 Записывает в Pin->DefaultObject значение PinObject
```

<a id="sym-1046062"></a>

## BlueprintEditorPromotionUtils::AddStringMemberValue

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 609 · function

```
void BlueprintEditorPromotionUtils::AddStringMemberValue(UBlueprint * InBlueprint,const FName & VariableName)
```

AST · строки 609–613

```
611 Объявляет — FEdGraphPinType StringPinType(UEdGraphSchema_K2::PC_String, NAME_None, nullptr, EPinContainerType::None, false, FEdGraphTerminalType());
612 Вызывает FBlueprintEditorUtils::AddMemberVariable(InBlueprint, VariableName, StringPinType)
```

<a id="sym-1046063"></a>

## BlueprintEditorPromotionUtils::CreateNewFunctionGraph

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 621 · function

```
UEdGraph * BlueprintEditorPromotionUtils::CreateNewFunctionGraph(UBlueprint * InBlueprint,const FName & FunctionName)
```

AST · строки 621–626

```
623 Объявляет — UEdGraph* NewGraph = FBlueprintEditorUtils::CreateNewGraph(InBlueprint, FunctionName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
624 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(InBlueprint, NewGraph, /*bIsUserCreated=*/ true, NULL)
625 Возвращает NewGraph
```

<a id="sym-1046064"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 707 · function

```
BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper()
```

AST · строки 707–732

```
708 Инициализирует — : CurrentStage(0)
710 Вызывает FMemory::Memzero(this, sizeof(FBlueprintEditorPromotionTestHelper))
712 Вызывает ADD_TEST_STAGE(Cleanup, TEXT("Pre-start cleanup"))
713 Вызывает ADD_TEST_STAGE(Setup, TEXT("Setup"))
714 Вызывает ADD_TEST_STAGE(Blueprint_CreateNewBlueprint_Part1, TEXT("Create a new Blueprint"))
715 Вызывает ADD_TEST_STAGE(Blueprint_CreateNewBlueprint_Part2, TEXT("Create a new Blueprint"))
716 Вызывает ADD_TEST_STAGE(Blueprint_DataOnlyBlueprint_Part1, TEXT("Data-only Blueprint"))
717 Вызывает ADD_TEST_STAGE(Blueprint_DataOnlyBlueprint_Part2, TEXT("Data-only Blueprint"))
718 Вызывает ADD_TEST_STAGE(Blueprint_DataOnlyBlueprint_Part3, TEXT("Data-only Blueprint"))
719 Вызывает ADD_TEST_STAGE(Blueprint_ComponentsMode_Part1, TEXT("Components Mode"))
720 Вызывает ADD_TEST_STAGE(Blueprint_ComponentsMode_Part2, TEXT("Components Mode"))
721 Вызывает ADD_TEST_STAGE(Blueprint_ConstructionScript, TEXT("Construction Script"))
722 Вызывает ADD_TEST_STAGE(Blueprint_PromoteVariable_Part1, TEXT("Variable from Component Mode 1"))
723 Вызывает ADD_TEST_STAGE(Blueprint_PromoteVariable_Part2, TEXT("Variable from Component Mode 2"))
725 Вызывает ADD_TEST_STAGE(Blueprint_EventGraph, TEXT("Event Graph"))
726 Вызывает ADD_TEST_STAGE(Blueprint_CustomVariable, TEXT("Custom Variables"))
727 Вызывает ADD_TEST_STAGE(Blueprint_UsingVariables, TEXT("Using Variables"))
728 Вызывает ADD_TEST_STAGE(Blueprint_RenameCustomEvent, TEXT("Renaming Custom Event"))
729 Вызывает ADD_TEST_STAGE(Blueprint_NewFunctions, TEXT("New Function"))
730 Вызывает ADD_TEST_STAGE(Blueprint_CompleteBlueprint, TEXT("Completing the Blueprint"))
731 Вызывает ADD_TEST_STAGE(Cleanup, TEXT("Teardown"))
```

<a id="sym-1046065"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Update

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 737 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Update()
```

AST с фрагментами · строки 737–749

```
739 Вызывает Test->PushContext(StageNames[CurrentStage])
740 Объявляет — bool bStageComplete = (this->*TestStages[CurrentStage])();
741 Вызывает Test->PopContext()
743 Если (bStageComplete)
745   Операция — CurrentStage++
748 Возвращает CurrentStage >= TestStages.Num()
```

<a id="sym-1046066"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Cleanup

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 753 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Cleanup()
```

AST · строки 753–804

```
756 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllAssetEditors()
760 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
763 Объявляет — FARFilter Filter;
764 Записывает в Filter.bRecursivePaths значение true
765 Операция — new (Filter.PackagePaths) FName(*FEditorPromotionTestUtilities::GetGamePath())
768 Объявляет — TArray<FAssetData> AssetList;
769 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
772 Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetList.Num(); ++AssetIdx)
774   Вызывает Test->AddInfo(*FString::Printf(TEXT("Removing asset: %s"), *AssetList[AssetIdx].AssetName.ToString()))
775   Если (AssetList[AssetIdx].IsAssetLoaded())
777     Объявляет — UObject* LoadedAsset = AssetList[AssetIdx].GetAsset();
778     Вызывает AssetRegistry.AssetDeleted(LoadedAsset)
780     Объявляет — bool bSuccessful = ObjectTools::DeleteSingleObject(LoadedAsset, false);
783     Если (!bSuccessful)
786       Вызывает FAutomationEditorCommonUtils::NullReferencesToObject(LoadedAsset)
788       Записывает в bSuccessful значение ObjectTools::DeleteSingleObject(LoadedAsset, false)
793 Вызывает Test->AddInfo(*FString::Printf(TEXT("Clearing Path: %s"), *FEditorPromotionTestUtilities::GetGamePath()))
794 Вызывает AssetRegistry.RemovePath(FEditorPromotionTestUtilities::GetGamePath())
797 Объявляет — bool bEnsureExists = false;
798 Объявляет — bool bDeleteEntireTree = true;
799 Объявляет — FString PackageDirectory = FPaths::ProjectContentDir() / TEXT("BuildPromotionTest");
800 Вызывает IFileManager::Get().DeleteDirectory(*PackageDirectory, bEnsureExists, bDeleteEntireTree)
801 Вызывает Test->AddInfo(*FString::Printf(TEXT("Deleting Folder: %s"), *PackageDirectory))
803 Возвращает true
```

<a id="sym-1046067"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Setup

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 806 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Setup()
```

AST · строки 806–848

```
809 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
810 Вызывает check(AutomationTestSettings)
811 Объявляет — FAssetData AssetData;
813 Объявляет — const FString FirstMeshPath = AutomationTestSettings->BlueprintEditorPromotionTest.FirstMeshPath.FilePath;
814 Если (FirstMeshPath.Len() > 0)
816   Записывает в AssetData значение FAutomationEditorCommonUtils::GetAssetDataFromPackagePath(FirstMeshPath)
817   Записывает в FirstBlueprintMesh значение Cast<UStaticMesh>(AssetData.GetAsset())
820 Объявляет — const FString SecondMeshPath = AutomationTestSettings->BlueprintEditorPromotionTest.SecondMeshPath.FilePath;
821 Если (SecondMeshPath.Len() > 0)
823   Записывает в AssetData значение FAutomationEditorCommonUtils::GetAssetDataFromPackagePath(SecondMeshPath)
824   Записывает в SecondBlueprintMesh значение Cast<UStaticMesh>(AssetData.GetAsset())
827 Объявляет — const FString ParticleSystemPath = AutomationTestSettings->BlueprintEditorPromotionTest.DefaultParticleAsset.FilePath;
828 Если (ParticleSystemPath.Len() > 0)
830   Записывает в AssetData значение FAutomationEditorCommonUtils::GetAssetDataFromPackagePath(ParticleSystemPath)
831   Записывает в LoadedParticleSystem значение Cast<UParticleSystem>(AssetData.GetAsset())
834 Если (!(FirstBlueprintMesh && SecondBlueprintMesh && LoadedParticleSystem))
836   Вызывает SkippedTests.Add(TEXT("All Blueprint tests. (Missing a required mesh or particle system)"))
837   Если (FirstMeshPath.IsEmpty() || SecondMeshPath.IsEmpty())
839     Вызывает Test->AddInfo(TEXT("SKIPPING BLUEPRINT TESTS.  FirstMeshPath or SecondMeshPath not configured in AutomationTestSettings."))
841   Иначе
843     Вызывает Test->AddWarning(TEXT("SKIPPING BLUEPRINT TESTS.  Invalid FirstMeshPath or SecondMeshPath in AutomationTestSettings, or particle system was not created."))
847 Возвращает true
```

<a id="sym-1046068"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CreateNewBlueprint_Part1

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 854 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CreateNewBlueprint_Part1()
```

AST · строки 854–890

```
857 Если (!(FirstBlueprintMesh && SecondBlueprintMesh && LoadedParticleSystem))
859   Возвращает true
862 Объявляет — UBlueprintFactory* Factory = NewObject<UBlueprintFactory>();
863 Записывает в Factory->ParentClass значение AActor::StaticClass()
865 Объявляет — const FString PackageName = FEditorPromotionTestUtilities::GetGamePath() + TEXT("/") + BlueprintEditorPromotionUtils::BlueprintNameString;
866 Записывает в BlueprintPackage значение CreatePackage( *PackageName)
867 Объявляет — EObjectFlags Flags = RF_Public | RF_Standalone;
869 Объявляет — UObject* ExistingBlueprint = FindObject<UBlueprint>(BlueprintPackage, *BlueprintEditorPromotionUtils::BlueprintNameString);
870 Вызывает Test->TestNull(TEXT("Blueprint asset does not already exist (delete blueprint and restart editor)"), ExistingBlueprint)
872 Если (ExistingBlueprint)
874   Возвращает true
877 Записывает в BlueprintObject значение Cast<UBlueprint>(Factory->FactoryCreateNew(UBlueprint::StaticClass(), BlueprintPackage, FName(*BlueprintEditorPromotionUtils::BlueprintNameString), Flags, NULL, GWarn))
878 Вызывает Test->TestNotNull(TEXT("Created new Actor-based blueprint"), BlueprintObject)
879 Если (BlueprintObject)
882   Вызывает FAssetRegistryModule::AssetCreated(BlueprintObject)
883   Вызывает BlueprintPackage->MarkPackageDirty()
885   Вызывает Test->AddInfo(TEXT("Opening the blueprint editor for the first time"))
886   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BlueprintObject)
889 Возвращает true
```

<a id="sym-1046069"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CreateNewBlueprint_Part2

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 896 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CreateNewBlueprint_Part2()
```

AST · строки 896–906

```
898 Если (BlueprintObject)
900   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
901   Объявляет — IBlueprintEditor* BlueprintEditor = (IBlueprintEditor*)AssetEditor;
902   Вызывает Test->TestTrue(TEXT("Opened correct initial editor"), BlueprintEditor->GetCurrentMode() != FBlueprintEditorApplicationModes::BlueprintDefaultsMode)
905 Возвращает true
```

<a id="sym-1046070"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_DataOnlyBlueprint_Part1

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 912 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_DataOnlyBlueprint_Part1()
```

AST · строки 912–920

```
914 Если (BlueprintObject)
916   Вызывает Test->AddInfo(TEXT("Closing the blueprint editor"))
917   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllAssetEditors()
919 Возвращает true
```

<a id="sym-1046071"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_DataOnlyBlueprint_Part2

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 926 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_DataOnlyBlueprint_Part2()
```

AST · строки 926–934

```
928 Если (BlueprintObject)
930   Вызывает Test->AddInfo(TEXT("Opening the blueprint editor for the second time"))
931   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BlueprintObject)
933 Возвращает true
```

<a id="sym-1046072"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_DataOnlyBlueprint_Part3

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 940 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_DataOnlyBlueprint_Part3()
```

AST · строки 940–957

```
942 Если (BlueprintObject)
944   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
945   Объявляет — IBlueprintEditor* BlueprintEditor = (IBlueprintEditor*)AssetEditor;
947   Объявляет — bool bCorrectEditorOpened = BlueprintEditor->GetCurrentMode() == FBlueprintEditorApplicationModes::BlueprintDefaultsMode;
948   Вызывает Test->TestTrue(TEXT("Correct defaults editor opened"), bCorrectEditorOpened)
950   Если (bCorrectEditorOpened)
952     Вызывает Test->AddInfo(TEXT("Switching to components mode"))
953     Вызывает BlueprintEditor->SetCurrentMode(FBlueprintEditorApplicationModes::BlueprintComponentsMode)
956 Возвращает true
```

<a id="sym-1046073"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_ComponentsMode_Part1

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 963 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_ComponentsMode_Part1()
```

AST · строки 963–1002

```
965 Если (BlueprintObject)
967   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
968   Объявляет — IBlueprintEditor* BlueprintEditor = (IBlueprintEditor*)AssetEditor;
970   Записывает в MeshNode значение BlueprintEditorPromotionUtils::CreateBlueprintComponent(BlueprintObject, FirstBlueprintMesh)
971   Вызывает Test->TestNotNull(TEXT("First mesh component added"), MeshNode)
973   Записывает в OtherMeshNode значение BlueprintEditorPromotionUtils::CreateBlueprintComponent(BlueprintObject, SecondBlueprintMesh)
974   Вызывает Test->TestNotNull(TEXT("Second mesh component added"), OtherMeshNode)
976   Записывает в PSNode значение BlueprintEditorPromotionUtils::CreateBlueprintComponent(BlueprintObject, LoadedParticleSystem)
977   Вызывает Test->TestNotNull(TEXT("Particle system component added"), PSNode)
980   Вызывает BlueprintEditorPromotionUtils::SetComponentAsRoot(BlueprintObject, PSNode)
981   Вызывает Test->TestTrue(TEXT("Particle system set as root"), PSNode->IsRootNode())
984   Объявляет — const FName MeshName(TEXT("FirstMesh"));
985   Вызывает FBlueprintEditorUtils::RenameComponentMemberVariable(BlueprintObject, MeshNode, MeshName)
986   Вызывает Test->AddInfo(TEXT("Renamed the first mesh component to FirstMesh"))
988   Объявляет — const FName OtherMeshName(TEXT("SecondMesh"));
989   Вызывает FBlueprintEditorUtils::RenameComponentMemberVariable(BlueprintObject, OtherMeshNode, OtherMeshName)
990   Вызывает Test->AddInfo(TEXT("Renamed the second mesh component to SecondMesh"))
992   Объявляет — const FName PSName(TEXT("ParticleSys"));
993   Вызывает FBlueprintEditorUtils::RenameComponentMemberVariable(BlueprintObject, PSNode, PSName)
994   Вызывает Test->AddInfo(TEXT("Renamed the particle system component to ParticleSys"))
996   Вызывает BlueprintEditorPromotionUtils::CompileBlueprint(BlueprintObject)
998   Вызывает Test->AddInfo(TEXT("Switched to graph editing mode"))
999   Вызывает BlueprintEditor->SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
1001 Возвращает true
```

<a id="sym-1046074"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_ComponentsMode_Part2

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1008 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_ComponentsMode_Part2()
```

AST · строки 1008–1037

```
1010 Если (BlueprintObject)
1012   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
1013   Объявляет — IBlueprintEditor* BlueprintEditor = (IBlueprintEditor*)AssetEditor;
1017   Вызывает Test->AddInfo(TEXT("Switched to components mode"))
1018   Вызывает BlueprintEditor->SetCurrentMode(FBlueprintEditorApplicationModes::BlueprintComponentsMode)
1020   Вызывает BlueprintEditorPromotionUtils::RemoveBlueprintComponent(BlueprintObject, MeshNode)
1021   Вызывает BlueprintEditorPromotionUtils::RemoveBlueprintComponent(BlueprintObject, OtherMeshNode)
1022   Вызывает BlueprintEditorPromotionUtils::RemoveBlueprintComponent(BlueprintObject, PSNode)
1025   Вызывает Test->TestTrue(TEXT("Successfully removed blueprint components"), BlueprintObject->SimpleConstructionScript->GetAllNodes().Num() == 1)
1027   Записывает в MeshNode значение NULL
1028   Записывает в OtherMeshNode значение NULL
1029   Записывает в PSNode значение NULL
1031   Вызывает Test->AddInfo(TEXT("Switched to graph mode"))
1032   Вызывает BlueprintEditor->SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
1034   Вызывает BlueprintEditorPromotionUtils::CompileBlueprint(BlueprintObject)
1036 Возвращает true
```

<a id="sym-1046075"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_ConstructionScript

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1043 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_ConstructionScript()
```

AST · строки 1043–1085

```
1045 Если (BlueprintObject)
1047   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
1048   Объявляет — FBlueprintEditor* BlueprintEditor = (FBlueprintEditor*)AssetEditor;
1050   Объявляет — UEdGraph* ConstructionGraph = FBlueprintEditorUtils::FindUserConstructionScript(BlueprintObject);
1051   Вызывает BlueprintEditor->OpenGraphAndBringToFront(ConstructionGraph)
1053   Записывает в AddMeshNode значение BlueprintEditorPromotionUtils::CreateAddComponentActionNode(BlueprintObject, ConstructionGraph, FirstBlueprintMesh)
1054   Вызывает Test->TestNotNull(TEXT("Add Static Mesh Component node created"), AddMeshNode)
1056   Вызывает GEditor->UndoTransaction()
1057   Вызывает Test->TestTrue(TEXT("Undo add component node completed"), ConstructionGraph->Nodes.Num() == 0 || ConstructionGraph->Nodes[ConstructionGraph->Nodes.Num() - 1] != AddMeshNode)
1059   Вызывает GEditor->RedoTransaction()
1060   Вызывает Test->TestTrue(TEXT("Redo add component node completed"), ConstructionGraph->Nodes.Num() > 0 && ConstructionGraph->Nodes[ConstructionGraph->Nodes.Num() - 1] == AddMeshNode)
1062   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
1063   Вызывает ConstructionGraph->GetNodesOfClass(EntryNodes)
1064   Объявляет — UEdGraphNode* EntryNode = EntryNodes.Num() > 0 ? EntryNodes[0] : NULL;
1065   Вызывает Test->TestNotNull(TEXT("Found entry node to connect Add Static Mesh to"), EntryNode)
1066   Если (EntryNode)
1068     Вызывает BlueprintEditorPromotionUtils::ConnectGraphNodes(AddMeshNode, UEdGraphSchema_K2::PN_Execute, EntryNode, UEdGraphSchema_K2::PN_Then)
1070     Объявляет — UEdGraphPin* EntryOutPin = EntryNode->FindPin(UEdGraphSchema_K2::PN_Then);
1071     Объявляет — UEdGraphPin* AddStaticMeshInPin = AddMeshNode->FindPin(UEdGraphSchema_K2::PN_Execute);
1073     Вызывает Test->TestTrue(TEXT("Connected entry node to Add Static Mesh node"), EntryOutPin->LinkedTo.Contains(AddStaticMeshInPin))
1075     Вызывает GEditor->UndoTransaction()
1076     Вызывает Test->TestTrue(TEXT("Undo connection to Add Static Mesh Node succeeded"), EntryOutPin->LinkedTo.Num() == 0)
1078     Вызывает GEditor->RedoTransaction()
1079     Вызывает Test->TestTrue(TEXT("Redo connection to Add Static Mesh Node succeeded"), EntryOutPin->LinkedTo.Contains(AddStaticMeshInPin))
1082   Вызывает BlueprintEditorPromotionUtils::CompileBlueprint(BlueprintObject)
1084 Возвращает true
```

<a id="sym-1046076"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::SaveBlueprint

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1090 · function

```
void BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::SaveBlueprint()
```

AST · строки 1090–1105

```
1092 Если (BlueprintObject && BlueprintPackage)
1094   Вызывает BlueprintPackage->SetDirtyFlag(true)
1095   Вызывает BlueprintPackage->FullyLoad()
1096   Объявляет — const FString PackagePath = FEditorPromotionTestUtilities::GetGamePath() + TEXT("/") + BlueprintEditorPromotionUtils::BlueprintNameString;
1097   Объявляет — FSavePackageArgs SaveArgs;
1098   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
1099   Записывает в SaveArgs.Error значение GLog
1100   Объявляет — bool bBlueprintSaved = UPackage::SavePackage(BlueprintPackage, nullptr, *FPackageName::LongPackageNameToFilename(PackagePath, FPackageName::GetAssetPackageExtension()), SaveArgs);
1103   Вызывает Test->TestTrue(*FString::Printf(TEXT("Blueprint saved successfully (%s)"), *BlueprintObject->GetName()), bBlueprintSaved)
```

<a id="sym-1046077"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_PromoteVariable_Part1

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1111 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_PromoteVariable_Part1()
```

AST · строки 1111–1133

```
1113 Если (BlueprintObject)
1115   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
1116   Объявляет — FBlueprintEditor* BlueprintEditor = (FBlueprintEditor*)AssetEditor;
1118   Вызывает BlueprintEditorPromotionUtils::PromotePinToVariable(BlueprintObject, AddMeshNode, UEdGraphSchema_K2::PN_ReturnValue)
1120   Вызывает Test->AddInfo(TEXT("Promoted the return pin on the add mesh node to a variable"))
1122   Объявляет — const FName OldVarName(TEXT("NewVar"));
1123   Объявляет — const FName NewVarName(TEXT("MyMesh"));
1124   Вызывает FBlueprintEditorUtils::RenameMemberVariable(BlueprintObject, OldVarName, NewVarName)
1125   Вызывает Test->TestNotEqual(TEXT("New variable was renamed"), FBlueprintEditorUtils::FindMemberVariableGuidByName(BlueprintObject, OldVarName), FBlueprintEditorUtils::FindMemberVariableGuidByName(BlueprintObject, NewVarName))
1127   Вызывает BlueprintEditorPromotionUtils::CompileBlueprint(BlueprintObject)
1129   Вызывает Test->AddInfo(TEXT("Switched to graph mode"))
1130   Вызывает BlueprintEditor->SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
1132 Возвращает true
```

<a id="sym-1046078"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_PromoteVariable_Part2

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1135 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_PromoteVariable_Part2()
```

AST · строки 1135–1150

```
1137 Если (BlueprintObject)
1139   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
1140   Объявляет — FBlueprintEditor* BlueprintEditor = (FBlueprintEditor*)AssetEditor;
1144   Вызывает Test->AddInfo(TEXT("Switched to components mode"))
1145   Вызывает BlueprintEditor->SetCurrentMode(FBlueprintEditorApplicationModes::BlueprintComponentsMode)
1147   Вызывает BlueprintEditorPromotionUtils::SendBlueprintResetViewCommand()
1149 Возвращает true
```

<a id="sym-1046079"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_EventGraph

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1169 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_EventGraph()
```

AST · строки 1169–1205

```
1171 Если (BlueprintObject)
1173   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BlueprintObject, true);
1174   Объявляет — FBlueprintEditor* BlueprintEditor = (FBlueprintEditor*)AssetEditor;
1176   Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(BlueprintObject);
1177   Вызывает BlueprintEditor->OpenGraphAndBringToFront(EventGraph)
1178   Вызывает Test->AddInfo(TEXT("Opened the event graph"))
1180   Записывает в PostBeginPlayEventNode значение BlueprintEditorPromotionUtils::CreatePostBeginPlayEvent(BlueprintObject, EventGraph)
1181   Вызывает Test->TestNotNull(TEXT("Created EventBeginPlay node"), PostBeginPlayEventNode)
1183   Объявляет — UEdGraphPin* PlayThenPin = PostBeginPlayEventNode->FindPin(UEdGraphSchema_K2::PN_Then);
1185   Записывает в DelayNode значение BlueprintEditorPromotionUtils::AddDelayNode(BlueprintObject, EventGraph, PlayThenPin)
1186   Вызывает Test->TestNotNull(TEXT("Created Delay node"), DelayNode)
1188   Вызывает GEditor->UndoTransaction()
1189   Вызывает Test->TestTrue(TEXT("Undo adding Delay node succeeded"), EventGraph->Nodes.Num() == 0 || EventGraph->Nodes[EventGraph->Nodes.Num() - 1] != DelayNode)
1191   Вызывает GEditor->RedoTransaction()
1192   Вызывает Test->TestTrue(TEXT("Redo adding Delay node succeeded"), EventGraph->Nodes.Num() > 0 && EventGraph->Nodes[EventGraph->Nodes.Num() - 1] == DelayNode)
1195   Объявляет — const FName DelayDurationPinName = TEXT("Duration");
1196   Объявляет — const FString NewDurationDefaultValue = TEXT("2.0");
1198   Вызывает BlueprintEditorPromotionUtils::SetPinDefaultValue(DelayNode, DelayDurationPinName, NewDurationDefaultValue)
1199   Вызывает Test->TestEqual(TEXT("Delay node default duration set to 2.0 seconds"), DelayNode->FindPin(DelayDurationPinName)->DefaultValue, NewDurationDefaultValue)
1201   Вызывает BlueprintEditorPromotionUtils::CompileBlueprint(BlueprintObject)
1204 Возвращает true
```

<a id="sym-1046080"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CustomVariable

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1211 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CustomVariable()
```

AST · строки 1211–1243

```
1213 Если (BlueprintObject)
1215   Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(BlueprintObject);
1217   Вызывает Test->AddInfo(TEXT("Added a string member variable"))
1218   Вызывает BlueprintEditorPromotionUtils::AddStringMemberValue(BlueprintObject, BlueprintEditorPromotionUtils::BlueprintStringVariableName)
1220   Записывает в SetNode значение BlueprintEditorPromotionUtils::AddGetSetNode(BlueprintObject, EventGraph, BlueprintEditorPromotionUtils::BlueprintStringVariableName.ToString(), false)
1221   Вызывает Test->TestNotNull(TEXT("Added Set node for string variable"), SetNode)
1223   Вызывает GEditor->UndoTransaction()
1224   Вызывает Test->TestTrue(TEXT("Undo adding Set node succeeded"), EventGraph->Nodes.Num() == 0 || EventGraph->Nodes[EventGraph->Nodes.Num() - 1] != SetNode)
1226   Вызывает GEditor->RedoTransaction()
1227   Вызывает Test->TestTrue(TEXT("Redo adding Set node succeeded"), EventGraph->Nodes.Num() > 0 && EventGraph->Nodes[EventGraph->Nodes.Num() - 1] == SetNode)
1229   Записывает в GetNode значение BlueprintEditorPromotionUtils::AddGetSetNode(BlueprintObject, EventGraph, BlueprintEditorPromotionUtils::BlueprintStringVariableName.ToString(), true, 400)
1230   Вызывает Test->TestNotNull(TEXT("Added Get node for string variable"), GetNode)
1232   Вызывает GEditor->UndoTransaction()
1233   Вызывает Test->TestTrue(TEXT("Undo adding Get node succeeded"), EventGraph->Nodes.Num() == 0 || EventGraph->Nodes[EventGraph->Nodes.Num() - 1] != GetNode)
1235   Вызывает GEditor->RedoTransaction()
1236   Вызывает Test->TestTrue(TEXT("Redo adding Get node succeeded"), EventGraph->Nodes.Num() > 0 && EventGraph->Nodes[EventGraph->Nodes.Num() - 1] == GetNode)
1238   Вызывает EventGraph->RemoveNode(SetNode)
1239   Вызывает Test->TestFalse(TEXT("Set node removed from EventGraph"), EventGraph->Nodes.Contains(SetNode))
1240   Записывает в SetNode значение NULL
1242 Возвращает true
```

<a id="sym-1046081"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_UsingVariables

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1249 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_UsingVariables()
```

AST · строки 1249–1297

```
1251 Если (BlueprintObject)
1253   Объявляет — const bool bVariableIsHidden = false;
1254   Вызывает FBlueprintEditorUtils::SetBlueprintOnlyEditableFlag(BlueprintObject, BlueprintEditorPromotionUtils::BlueprintStringVariableName, bVariableIsHidden)
1255   Вызывает Test->AddInfo(TEXT("Exposed the blueprint string variable"))
1257   Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(BlueprintObject);
1258   Записывает в PrintNode значение BlueprintEditorPromotionUtils::AddPrintStringNode(BlueprintObject, EventGraph)
1259   Вызывает Test->TestNotNull(TEXT("Added Print String node"), PrintNode)
1262   Объявляет — UEdGraphPin* GetVarPin = GetNode->FindPin(BlueprintEditorPromotionUtils::BlueprintStringVariableName);
1263   Объявляет — UEdGraphPin* InStringPin = PrintNode->FindPin(TEXT("InString"));
1264   Вызывает GetVarPin->MakeLinkTo(InStringPin)
1265   Вызывает Test->TestTrue(TEXT("Connected string variable Get node to the Print String node"), GetVarPin->LinkedTo.Contains(InStringPin))
1269   Объявляет — UEdGraphPin* DelayExecPin = DelayNode->FindPin(UEdGraphSchema_K2::PN_Then);
1270   Объявляет — UEdGraphPin* PrintStringPin = PrintNode->FindPin(UEdGraphSchema_K2::PN_Execute);
1271   Вызывает DelayExecPin->MakeLinkTo(PrintStringPin)
1272   Вызывает Test->TestTrue(TEXT("Connected Delay nod to Print String node"), DelayExecPin->LinkedTo.Contains(PrintStringPin))
1274   Объявляет — const FName MyMeshVarName(TEXT("MyMesh"));
1275   Записывает в GetNode значение BlueprintEditorPromotionUtils::AddGetSetNode(BlueprintObject, EventGraph, MyMeshVarName.ToString(), true, 680)
1276   Вызывает Test->TestNotNull(TEXT("Added Get node for MyMesh variable"), GetNode)
1278   Записывает в SetStaticMeshNode значение BlueprintEditorPromotionUtils::AddSetStaticMeshNode(BlueprintObject, EventGraph)
1279   Вызывает Test->TestNotNull(TEXT("Added Set Static Mesh node"), SetStaticMeshNode)
1281   Объявляет — UEdGraphPin* GetExecPin = GetNode->FindPin(TEXT("MyMesh"));
1282   Объявляет — UEdGraphPin* SetStaticMeshSelfPin = SetStaticMeshNode->FindPin(UEdGraphSchema_K2::PN_Self);
1283   Вызывает GetExecPin->MakeLinkTo(SetStaticMeshSelfPin)
1284   Вызывает Test->TestTrue(TEXT("Connected Get MyMesh node to Set Static Mesh node"), GetExecPin->LinkedTo.Contains(SetStaticMeshSelfPin))
1286   Объявляет — UEdGraphPin* SetStaticMeshMeshPin = SetStaticMeshNode->FindPin(TEXT("NewMesh"));
1287   Записывает в SetStaticMeshMeshPin->DefaultObject значение SecondBlueprintMesh
1288   Вызывает Test->TestEqual(*FString::Printf(TEXT("Set Static Mesh default mesh updated to %s"), *SecondBlueprintMesh->GetName()), Cast<UStaticMesh>(SetStaticMeshMeshPin->DefaultObject), SecondBlueprintMesh)
1291   Объявляет — UEdGraphPin* PrintStringThenPin = PrintNode->FindPin(UEdGraphSchema_K2::PN_Then);
1292   Объявляет — UEdGraphPin* SetStaticMeshExecPin = SetStaticMeshNode->FindPin(UEdGraphSchema_K2::PN_Execute);
1293   Вызывает PrintStringThenPin->MakeLinkTo(SetStaticMeshExecPin)
1294   Вызывает Test->TestTrue(TEXT("Connected Print String node to Set Static Mesh node"), PrintStringThenPin->LinkedTo.Contains(SetStaticMeshExecPin))
1296 Возвращает true
```

<a id="sym-1046082"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_RenameCustomEvent

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1303 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_RenameCustomEvent()
```

AST · строки 1303–1324

```
1305 Если (BlueprintObject)
1307   Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(BlueprintObject);
1308   Записывает в CustomEventNode значение BlueprintEditorPromotionUtils::CreateCustomEvent(BlueprintObject, EventGraph, TEXT("NewEvent"))
1309   Вызывает Test->TestNotNull(TEXT("Custom event node created"), CustomEventNode)
1310   Если (CustomEventNode)
1313     Объявляет — const FString NewEventNodeName = TEXT("RenamedEvent");
1314     Вызывает CustomEventNode->Rename(*NewEventNodeName)
1315     Вызывает Test->TestEqual(TEXT("Custom event rename succeeded"), CustomEventNode->GetName(), NewEventNodeName)
1317     Вызывает EventGraph->RemoveNode(CustomEventNode)
1318     Вызывает Test->TestFalse(TEXT("Blueprint EventGraph does not contain removed custom event node"), EventGraph->Nodes.Contains(CustomEventNode))
1319     Записывает в CustomEventNode значение NULL
1323 Возвращает true
```

<a id="sym-1046083"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_NewFunctions

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1330 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_NewFunctions()
```

AST · строки 1330–1356

```
1332 Если (BlueprintObject)
1334   Записывает в CustomGraph значение BlueprintEditorPromotionUtils::CreateNewFunctionGraph(BlueprintObject, TEXT("NewFunction"))
1335   Вызывает Test->TestNotNull(TEXT("Created new function graph"), CustomGraph)
1337   Записывает в AddParticleSystemNode значение BlueprintEditorPromotionUtils::CreateAddComponentActionNode(BlueprintObject, CustomGraph, LoadedParticleSystem)
1338   Вызывает Test->TestNotNull(TEXT("Created Add Particle System node"), AddParticleSystemNode)
1340   Объявляет — UEdGraphPin* ExecutePin = AddParticleSystemNode ? AddParticleSystemNode->FindPin(UEdGraphSchema_K2::PN_Execute) : NULL;
1343   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
1344   Вызывает CustomGraph->GetNodesOfClass(EntryNodes)
1345   Объявляет — UEdGraphNode* EntryNode = EntryNodes.Num() > 0 ? EntryNodes[0] : NULL;
1346   Если (EntryNode && ExecutePin)
1348     Объявляет — UEdGraphPin* EntryPin = EntryNode->FindPin(UEdGraphSchema_K2::PN_Then);
1349     Вызывает EntryPin->MakeLinkTo(ExecutePin)
1350     Вызывает Test->TestTrue(TEXT("Connected Add Particle System node to entry node"), EntryPin->LinkedTo.Contains(ExecutePin))
1353   Вызывает BlueprintEditorPromotionUtils::CompileBlueprint(BlueprintObject)
1355 Возвращает true
```

<a id="sym-1046084"></a>

## BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CompleteBlueprint

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1362 · function

```
bool BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper::Blueprint_CompleteBlueprint()
```

AST · строки 1362–1380

```
1364 Если (BlueprintObject)
1366   Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(BlueprintObject);
1367   Объявляет — UEdGraphPin* SetStaticMeshThenPin = SetStaticMeshNode->FindPin(UEdGraphSchema_K2::PN_Then);
1368   Записывает в CallFunctionNode значение BlueprintEditorPromotionUtils::AddCallFunctionGraphNode(BlueprintObject, EventGraph, TEXT("NewFunction"), SetStaticMeshThenPin)
1369   Вызывает Test->TestNotNull(TEXT("Created Call Function node"), CallFunctionNode)
1370   Если (CallFunctionNode)
1372     Вызывает Test->TestTrue(TEXT("Connected Set Static Mesh node to Call Function node"), SetStaticMeshThenPin->LinkedTo.Contains(CallFunctionNode->FindPin(UEdGraphSchema_K2::PN_Execute)))
1375   Вызывает BlueprintEditorPromotionUtils::CompileBlueprint(BlueprintObject)
1377   Вызывает SaveBlueprint()
1379 Возвращает true
```

<a id="sym-1046085"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1387 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FRunPromotionTestCommand,TSharedPtr<BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper>,BlueprintEditorTestInfo)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command to run the main build promotion test
```

<a id="sym-1046086"></a>

## FRunPromotionTestCommand::Update

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1388 · function

```
bool FRunPromotionTestCommand::Update()
```

Возвращает результат BlueprintEditorTestInfo->Update без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1388–1391

```
1390 Возвращает BlueprintEditorTestInfo->Update()
```

<a id="sym-1046087"></a>

## FBlueprintEditorPromotionTest::RunTest

Source/Editor/Kismet/Private/Tests/BlueprintEditorTests.cpp, строка 1396 · function

```
bool FBlueprintEditorPromotionTest::RunTest(const FString & Parameters)
```

AST · строки 1396–1402

```
1398 Объявляет — TSharedPtr<BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper> BuildPromotionTest = MakeShareable(new BlueprintEditorPromotionTestHelper::FBlueprintEditorPromotionTestHelper());
1399 Записывает в BuildPromotionTest->Test значение this
1400 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRunPromotionTestCommand(BuildPromotionTest))
1401 Возвращает true
```

<a id="sym-1046088"></a>

## FEditableTextUserDefinedEnum::FEditableTextUserDefinedEnum

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 40 · function

```
FEditableTextUserDefinedEnum::FEditableTextUserDefinedEnum(UUserDefinedEnum * InTargetEnum,const int32 InEnumeratorIndex)
```

AST · строки 40–45

```
41 Инициализирует — : TargetEnum(InTargetEnum) , EnumeratorIndex(InEnumeratorIndex) , bCausedChange(false)
44 Пустое тело функции.
```

<a id="sym-1046089"></a>

## FEditableTextUserDefinedEnum::IsMultiLineText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 47 · function

```
bool FEditableTextUserDefinedEnum::IsMultiLineText() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1046090"></a>

## FEditableTextUserDefinedEnum::IsPassword

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 52 · function

```
bool FEditableTextUserDefinedEnum::IsPassword() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-1046091"></a>

## FEditableTextUserDefinedEnum::IsReadOnly

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 57 · function

```
bool FEditableTextUserDefinedEnum::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-1046092"></a>

## FEditableTextUserDefinedEnum::IsDefaultValue

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 62 · function

```
bool FEditableTextUserDefinedEnum::IsDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-1046093"></a>

## FEditableTextUserDefinedEnum::GetToolTipText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 67 · function

```
FText FEditableTextUserDefinedEnum::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает FText::GetEmpty()
```

<a id="sym-1046094"></a>

## FEditableTextUserDefinedEnum::GetNumTexts

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 72 · function

```
int32 FEditableTextUserDefinedEnum::GetNumTexts() const
```

AST · строки 72–75

```
74 Возвращает 1
```

<a id="sym-1046095"></a>

## FEditableTextUserDefinedEnum::GetText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 77 · function

```
FText FEditableTextUserDefinedEnum::GetText(const int32 InIndex) const
```

AST · строки 77–81

```
79 Вызывает check(InIndex == 0)
80 Возвращает TargetEnum->GetDisplayNameTextByIndex(EnumeratorIndex)
```

<a id="sym-1046096"></a>

## FEditableTextUserDefinedEnum::SetText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 83 · function

```
void FEditableTextUserDefinedEnum::SetText(const int32 InIndex,const FText & InText)
```

AST · строки 83–88

```
85 Вызывает check(InIndex == 0)
86 Объявляет — TGuardValue<bool> CausingChange(bCausedChange, true);
87 Вызывает FEnumEditorUtils::SetEnumeratorDisplayName(TargetEnum, EnumeratorIndex, InText)
```

<a id="sym-1046097"></a>

## FEditableTextUserDefinedEnum::IsValidText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 90 · function

```
bool FEditableTextUserDefinedEnum::IsValidText(const FText & InText,FText & OutErrorMsg) const
```

AST · строки 90–107

```
92 Объявляет — bool bValidName = true;
94 Объявляет — bool bUnchangedName = (InText.ToString().Equals(TargetEnum->GetDisplayNameTextByIndex(EnumeratorIndex).ToString()));
95 Если (InText.IsEmpty())
97   Записывает в OutErrorMsg значение LOCTEXT("NameMissingError", "You must provide a name.")
98   Записывает в bValidName значение false
100 Иначе
100   Если (!FEnumEditorUtils::IsEnumeratorDisplayNameValid(TargetEnum, EnumeratorIndex, InText))
102     Записывает в OutErrorMsg значение FText::Format(LOCTEXT("NameInUseError", "'{0}' is already in use."), InText)
103     Записывает в bValidName значение false
106 Возвращает bValidName && !bUnchangedName
```

<a id="sym-1046098"></a>

## FEditableTextUserDefinedEnum::GetStableTextId

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 110 · function

```
void FEditableTextUserDefinedEnum::GetStableTextId(const int32 InIndex,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey) const
```

AST · строки 110–114

```
112 Вызывает check(InIndex == 0)
113 Возвращает StaticStableTextId(TargetEnum, InEditAction, InTextSource, InProposedNamespace, InProposedKey, OutStableNamespace, OutStableKey)
```

<a id="sym-1046099"></a>

## FEditableTextUserDefinedEnum::CausedChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 117 · function

```
bool FEditableTextUserDefinedEnum::CausedChange() const
```

AST · строки 117–120

```
119 Возвращает bCausedChange
```

<a id="sym-1046100"></a>

## FEditableTextUserDefinedEnumTooltip::FEditableTextUserDefinedEnumTooltip

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 139 · function

```
FEditableTextUserDefinedEnumTooltip::FEditableTextUserDefinedEnumTooltip(UUserDefinedEnum * InTargetEnum,const int32 InEnumeratorIndex)
```

AST · строки 139–144

```
140 Инициализирует — : TargetEnum(InTargetEnum) , EnumeratorIndex(InEnumeratorIndex) , bCausedChange(false)
143 Пустое тело функции.
```

<a id="sym-1046101"></a>

## FEditableTextUserDefinedEnumTooltip::IsMultiLineText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 146 · function

```
bool FEditableTextUserDefinedEnumTooltip::IsMultiLineText() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–149

```
148 Возвращает true
```

<a id="sym-1046102"></a>

## FEditableTextUserDefinedEnumTooltip::IsPassword

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 151 · function

```
bool FEditableTextUserDefinedEnumTooltip::IsPassword() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–154

```
153 Возвращает false
```

<a id="sym-1046103"></a>

## FEditableTextUserDefinedEnumTooltip::IsReadOnly

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 156 · function

```
bool FEditableTextUserDefinedEnumTooltip::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–159

```
158 Возвращает false
```

<a id="sym-1046104"></a>

## FEditableTextUserDefinedEnumTooltip::IsDefaultValue

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 161 · function

```
bool FEditableTextUserDefinedEnumTooltip::IsDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–164

```
163 Возвращает false
```

<a id="sym-1046105"></a>

## FEditableTextUserDefinedEnumTooltip::GetToolTipText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 166 · function

```
FText FEditableTextUserDefinedEnumTooltip::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FText::GetEmpty()
```

<a id="sym-1046106"></a>

## FEditableTextUserDefinedEnumTooltip::GetNumTexts

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 171 · function

```
int32 FEditableTextUserDefinedEnumTooltip::GetNumTexts() const
```

AST · строки 171–174

```
173 Возвращает 1
```

<a id="sym-1046107"></a>

## FEditableTextUserDefinedEnumTooltip::GetText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 176 · function

```
FText FEditableTextUserDefinedEnumTooltip::GetText(const int32 InIndex) const
```

AST · строки 176–180

```
178 Вызывает check(InIndex == 0)
179 Возвращает TargetEnum->GetToolTipTextByIndex(EnumeratorIndex)
```

<a id="sym-1046108"></a>

## FEditableTextUserDefinedEnumTooltip::SetText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 182 · function

```
void FEditableTextUserDefinedEnumTooltip::SetText(const int32 InIndex,const FText & InText)
```

AST · строки 182–190

```
184 Вызывает check(InIndex == 0)
185 Объявляет — TGuardValue<bool> CausingChange(bCausedChange, true);
188 Вызывает TargetEnum->Modify()
189 Вызывает TargetEnum->SetMetaData(TEXT("ToolTip"), *InText.ToString(), EnumeratorIndex)
```

<a id="sym-1046109"></a>

## FEditableTextUserDefinedEnumTooltip::IsValidText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 192 · function

```
bool FEditableTextUserDefinedEnumTooltip::IsValidText(const FText & InText,FText & OutErrorMsg) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 192–195

```
194 Возвращает true
```

<a id="sym-1046110"></a>

## FEditableTextUserDefinedEnumTooltip::GetStableTextId

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 198 · function

```
void FEditableTextUserDefinedEnumTooltip::GetStableTextId(const int32 InIndex,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey) const
```

AST · строки 198–202

```
200 Вызывает check(InIndex == 0)
201 Возвращает StaticStableTextId(TargetEnum, InEditAction, InTextSource, InProposedNamespace, InProposedKey, OutStableNamespace, OutStableKey)
```

<a id="sym-1046111"></a>

## FEditableTextUserDefinedEnumTooltip::CausedChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 205 · function

```
bool FEditableTextUserDefinedEnumTooltip::CausedChange() const
```

AST · строки 205–208

```
207 Возвращает bCausedChange
```

<a id="sym-1046112"></a>

## FUserDefinedEnumIndexDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 226 · prototype

```
FUserDefinedEnumIndexDragDropOp::DRAG_DROP_OPERATOR_TYPE(FUserDefinedEnumIndexDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1046113"></a>

## FUserDefinedEnumIndexDragDropOp::FUserDefinedEnumIndexDragDropOp

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 228 · function

```
FUserDefinedEnumIndexDragDropOp::FUserDefinedEnumIndexDragDropOp(UUserDefinedEnum * InTargetEnum,int32 InEnumeratorIndex)
```

AST · строки 228–237

```
229 Инициализирует — : TargetEnum(InTargetEnum) , EnumeratorIndex(InEnumeratorIndex)
232 Вызывает check(InTargetEnum)
233 Вызывает check(InEnumeratorIndex >= 0 && InEnumeratorIndex < InTargetEnum->NumEnums())
235 Записывает в EnumDisplayText значение InTargetEnum->GetDisplayNameTextByIndex(InEnumeratorIndex)
236 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-1046114"></a>

## FUserDefinedEnumIndexDragDropOp::Init

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 239 · function

```
void FUserDefinedEnumIndexDragDropOp::Init()
```

AST · строки 239–244

```
241 Вызывает SetValidTarget(false)
242 Вызывает SetupDefaults()
243 Вызывает Construct()
```

<a id="sym-1046115"></a>

## FUserDefinedEnumIndexDragDropOp::SetValidTarget

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 246 · function

```
void FUserDefinedEnumIndexDragDropOp::SetValidTarget(bool IsValidTarget)
```

AST · строки 246–261

```
248 Объявляет — FFormatNamedArguments Args;
249 Вызывает Args.Add(TEXT("EnumeratorName"), EnumDisplayText)
251 Если (IsValidTarget)
253   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("MoveEnumeratorHere", "Move '{EnumeratorName}' Here"), Args)
254   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.OK")
256 Иначе
258   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("CannotMoveEnumeratorHere", "Cannot Move '{EnumeratorName}' Here"), Args)
259   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-1046116"></a>

## FUserDefinedEnumIndexDragDropOp::GetTargetEnum

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 263 · function

```
UUserDefinedEnum * FUserDefinedEnumIndexDragDropOp::GetTargetEnum() const
```

AST · строки 263–266

```
265 Возвращает TargetEnum
```

<a id="sym-1046117"></a>

## FUserDefinedEnumIndexDragDropOp::GetEnumeratorIndex

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 268 · function

```
int32 FUserDefinedEnumIndexDragDropOp::GetEnumeratorIndex() const
```

AST · строки 268–271

```
270 Возвращает EnumeratorIndex
```

<a id="sym-1046118"></a>

## FUserDefinedEnumIndexDragDropHandler::FUserDefinedEnumIndexDragDropHandler

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 284 · function

```
FUserDefinedEnumIndexDragDropHandler::FUserDefinedEnumIndexDragDropHandler(UUserDefinedEnum * InTargetEnum,int32 InEnumeratorIndex)
```

AST · строки 284–290

```
285 Инициализирует — : TargetEnum(InTargetEnum) , EnumeratorIndex(InEnumeratorIndex)
288 Вызывает check(InTargetEnum)
289 Вызывает check(InEnumeratorIndex >= 0 && InEnumeratorIndex < InTargetEnum->NumEnums())
```

<a id="sym-1046119"></a>

## FUserDefinedEnumIndexDragDropHandler::CreateDragDropOperation

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 292 · function

```
TSharedPtr<FDragDropOperation> FUserDefinedEnumIndexDragDropHandler::CreateDragDropOperation() const
```

AST · строки 292–297

```
294 Объявляет — TSharedPtr<FUserDefinedEnumIndexDragDropOp> DragOp = MakeShared<FUserDefinedEnumIndexDragDropOp>(TargetEnum, EnumeratorIndex);
295 Вызывает DragOp->Init()
296 Возвращает DragOp
```

<a id="sym-1046120"></a>

## FUserDefinedEnumIndexDragDropHandler::ComputeNewIndex

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 300 · function

```
int32 FUserDefinedEnumIndexDragDropHandler::ComputeNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone)
```

AST · строки 300–317

```
302 Вызывает check(DropZone != EItemDropZone::OntoItem)
304 Объявляет — int32 NewIndex = DropOntoIndex;
305 Если (DropZone == EItemDropZone::BelowItem)
308   Операция — NewIndex++
310 Если (OriginalIndex < NewIndex)
313   Операция — NewIndex--
316 Возвращает ensure(NewIndex >= 0) ? NewIndex : 0
```

<a id="sym-1046121"></a>

## FUserDefinedEnumIndexDragDropHandler::AcceptDrop

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 319 · function

```
bool FUserDefinedEnumIndexDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 319–330

```
321 Объявляет — const TSharedPtr<FUserDefinedEnumIndexDragDropOp> DragOp = DragDropEvent.GetOperationAs<FUserDefinedEnumIndexDragDropOp>();
322 Если (!DragOp.IsValid() || DragOp->GetTargetEnum() != TargetEnum || DropZone == EItemDropZone::OntoItem)
324   Возвращает false
327 Объявляет — const int32 NewIndex = ComputeNewIndex(DragOp->GetEnumeratorIndex(), EnumeratorIndex, DropZone);
328 Вызывает FEnumEditorUtils::MoveEnumeratorInUserDefinedEnum(TargetEnum, DragOp->GetEnumeratorIndex(), NewIndex)
329 Возвращает true
```

<a id="sym-1046122"></a>

## FUserDefinedEnumIndexDragDropHandler::CanAcceptDrop

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 332 · function

```
TOptional<EItemDropZone> FUserDefinedEnumIndexDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 332–353

```
334 Объявляет — const TSharedPtr<FUserDefinedEnumIndexDragDropOp> DragOp = DragDropEvent.GetOperationAs<FUserDefinedEnumIndexDragDropOp>();
335 Если (!DragOp.IsValid() || DragOp->GetTargetEnum() != TargetEnum)
337   Возвращает TOptional<EItemDropZone>()
342 Объявляет — const EItemDropZone OverrideZone = (DropZone == EItemDropZone::BelowItem) ? EItemDropZone::BelowItem : EItemDropZone::AboveItem;
343 Объявляет — const int32 NewIndex = ComputeNewIndex(DragOp->GetEnumeratorIndex(), EnumeratorIndex, OverrideZone);
346 Если (NewIndex < 0 || NewIndex >= TargetEnum->NumEnums() || NewIndex == DragOp->GetEnumeratorIndex())
348   Возвращает TOptional<EItemDropZone>()
351 Вызывает DragOp->SetValidTarget(true)
352 Возвращает OverrideZone
```

<a id="sym-1046123"></a>

## FUserDefinedEnumEditor::RegisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 361 · function

```
void FUserDefinedEnumEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 361–371

```
363 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_UserDefinedEnumEditor", "User-Defined Enum Editor"))
365 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
367 Вызывает InTabManager->RegisterTabSpawner( EnumeratorsTabId, FOnSpawnTab::CreateSP(this, &FUserDefinedEnumEditor::SpawnEnumeratorsTab) ) .SetDisplayName( LOCTEXT("EnumeratorEditor", "Enumerators") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Enum_16x"))
```

<a id="sym-1046124"></a>

## FUserDefinedEnumEditor::UnregisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 373 · function

```
void FUserDefinedEnumEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 373–378

```
375 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
377 Вызывает InTabManager->UnregisterTabSpawner( EnumeratorsTabId )
```

<a id="sym-1046125"></a>

## FUserDefinedEnumEditor::InitEditor

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 380 · function

```
void FUserDefinedEnumEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UUserDefinedEnum * EnumToEdit)
```

AST · строки 380–419

```
382 Записывает в TargetEnum значение EnumToEdit
384 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_UserDefinedEnumEditor_Layout_v3" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->AddTab( EnumeratorsTabId, ETabState::OpenedTab ) ->SetHideTabWell(true) ) ) );
400 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
401 Объявляет — const bool bCreateDefaultToolbar = true;
402 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, UserDefinedEnumEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, EnumToEdit )
404 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
405 Вызывает Extender->AddToolBarExtension("Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FUserDefinedEnumEditor::FillToolbar))
407 Вызывает AddToolbarExtender(Extender)
408 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-1046126"></a>

## FUserDefinedEnumEditor::SpawnEnumeratorsTab

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 421 · function

```
TSharedRef<SDockTab> FUserDefinedEnumEditor::SpawnEnumeratorsTab(const FSpawnTabArgs & Args)
```

AST · строки 421–455

```
423 Вызывает check( Args.GetTabId() == EnumeratorsTabId )
425 Объявляет — UUserDefinedEnum* EditedEnum = NULL;
426 Объявляет — const auto& EditingObjs = GetEditingObjects();
427 Если (EditingObjs.Num())
429   Записывает в EditedEnum значение Cast<UUserDefinedEnum>(EditingObjs[ 0 ])
433 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
435 Объявляет — FDetailsViewArgs DetailsViewArgs;
436 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
437 Записывает в DetailsViewArgs.bAllowSearch значение false
438 Записывает в DetailsViewArgs.bHideSelectionTip значение true
439 Записывает в DetailsViewArgs.bShowOptions значение false
440 Записывает в DetailsViewArgs.ColumnWidth значение 0.85f
442 Записывает в PropertyView значение EditModule.CreateDetailView( DetailsViewArgs )
444 Объявляет — FOnGetDetailCustomizationInstance LayoutEnumDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FEnumDetails::MakeInstance);
445 Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UUserDefinedEnum::StaticClass(), LayoutEnumDetails)
447 Вызывает PropertyView->SetObject(EditedEnum)
449 Возвращает SNew(SDockTab) .Label( LOCTEXT("EnumeratorEditor", "Enumerators") ) .TabColorScale( GetTabColorScale() ) [ PropertyView.ToSharedRef() ]
```

<a id="sym-1046127"></a>

## FUserDefinedEnumEditor::FillToolbar

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 457 · function

```
void FUserDefinedEnumEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 457–473

```
459 Объявляет — const FToolBarStyle& ToolBarStyle = ToolbarBuilder.GetStyleSet()->GetWidgetStyle<FToolBarStyle>(ToolbarBuilder.GetStyleName());
461 Вызывает ToolbarBuilder.BeginSection("Enumerators")
462 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(ToolBarStyle.ButtonPadding) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddEnumeratorButtonText", "Add Enumerator")) .OnClicked(this, &FUserDefinedEnumEditor::OnAddNewEnumerator) ])
472 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1046128"></a>

## FUserDefinedEnumEditor::OnAddNewEnumerator

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 475 · function

```
FReply FUserDefinedEnumEditor::OnAddNewEnumerator()
```

AST · строки 475–484

```
477 Если (!ensure(TargetEnum.IsValid()))
479   Возвращает FReply::Handled()
482 Вызывает FEnumEditorUtils::AddNewEnumeratorForUserDefinedEnum(TargetEnum.Get())
483 Возвращает FReply::Handled()
```

<a id="sym-1046129"></a>

## FUserDefinedEnumEditor::~FUserDefinedEnumEditor

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 486 · function

```
FUserDefinedEnumEditor::~FUserDefinedEnumEditor()
```

AST · строки 486–488

```
487 Пустое тело функции.
```

<a id="sym-1046130"></a>

## FUserDefinedEnumEditor::GetToolkitFName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 490 · function

```
FName FUserDefinedEnumEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "EnumEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает FName("EnumEditor")
```

<a id="sym-1046131"></a>

## FUserDefinedEnumEditor::GetBaseToolkitName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 495 · function

```
FText FUserDefinedEnumEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Enum Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает LOCTEXT( "AppLabel", "Enum Editor" )
```

<a id="sym-1046132"></a>

## FUserDefinedEnumEditor::GetToolkitName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 500 · function

```
FText FUserDefinedEnumEditor::GetToolkitName() const
```

AST · строки 500–507

```
502 Если (1 == GetEditingObjects().Num())
504   Возвращает FAssetEditorToolkit::GetToolkitName()
506 Возвращает GetBaseToolkitName()
```

<a id="sym-1046133"></a>

## FUserDefinedEnumEditor::GetToolkitToolTipText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 509 · function

```
FText FUserDefinedEnumEditor::GetToolkitToolTipText() const
```

AST · строки 509–516

```
511 Если (1 == GetEditingObjects().Num())
513   Возвращает FAssetEditorToolkit::GetToolkitToolTipText()
515 Возвращает GetBaseToolkitName()
```

<a id="sym-1046134"></a>

## FUserDefinedEnumEditor::GetWorldCentricTabPrefix

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 518 · function

```
FString FUserDefinedEnumEditor::GetWorldCentricTabPrefix() const
```

AST · строки 518–521

```
520 Возвращает LOCTEXT("UDEnumWorldCentricTabPrefix", "Enum ").ToString()
```

<a id="sym-1046135"></a>

## FUserDefinedEnumEditor::GetWorldCentricTabColorScale

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 523 · function

```
FLinearColor FUserDefinedEnumEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.5f, 0.0f, 0.0f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает FLinearColor( 0.5f, 0.0f, 0.0f, 0.5f )
```

<a id="sym-1046136"></a>

## FEnumDetails::CustomizeDetails

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 528 · function

```
void FEnumDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 528–566

```
530 Объявляет — const TArray<TWeakObjectPtr<UObject>>& Objects = DetailLayout.GetSelectedObjects();
531 Вызывает check(Objects.Num() > 0)
533 Если (Objects.Num() == 1)
535   Записывает в TargetEnum значение CastChecked<UUserDefinedEnum>(Objects[0].Get())
536   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(FName("Names"), UEnum::StaticClass());
538   Объявляет — const FString DocLink = TEXT("Shared/Editors/BlueprintEditor/EnumDetails");
540   Вызывает DetailLayout.EditCategory("Description")
542   Объявляет — IDetailCategoryBuilder& InputsCategory = DetailLayout.EditCategory("Enumerators", LOCTEXT("EnumDetailsEnumerators", "Enumerators"));
544   Записывает в Layout значение MakeShareable( new FUserDefinedEnumLayout(TargetEnum.Get()) )
545   Вызывает InputsCategory.AddCustomBuilder( Layout.ToSharedRef() )
547   Объявляет — TSharedPtr<SToolTip> BitmaskFlagsTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("BitmaskFlagsTooltip", "When enabled, this enumeration can be used as a set of explicitly-named bitmask flags. Each enumerator's value will correspond to the index of the bit (flag) in the mask."), nullptr, DocLink, TEXT("Bitmask Flags"));
549   Операция — InputsCategory.AddCustomRow(LOCTEXT("BitmaskFlagsAttributeLabel", "Bitmask Flags"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BitmaskFlagsAttributeLabel", "Bitmask Flags")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(BitmaskFlagsTooltip) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FEnumDetails::OnGetBitmaskFlagsAttributeState) .OnCheckStateChanged(this, &FEnumDetails::OnBitmaskFlagsAttributeStateChanged) .ToolTip(BitmaskFlagsTooltip) ]
```

<a id="sym-1046137"></a>

## FEnumDetails::FEnumDetails

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 568 · function

```
FEnumDetails::FEnumDetails()
```

AST · строки 568–572

```
569 Инициализирует — : TargetEnum(nullptr)
571 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1046138"></a>

## FEnumDetails::~FEnumDetails

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 574 · function

```
FEnumDetails::~FEnumDetails()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает GEditor->UnregisterForUndo( this )
```

<a id="sym-1046139"></a>

## FEnumDetails::OnForceRefresh

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 579 · function

```
void FEnumDetails::OnForceRefresh()
```

AST · строки 579–585

```
581 Если (Layout.IsValid())
583   Вызывает Layout->Refresh()
```

<a id="sym-1046140"></a>

## FEnumDetails::PostUndo

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 587 · function

```
void FEnumDetails::PostUndo(bool bSuccess)
```

Передаёт управление OnForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает OnForceRefresh()
```

<a id="sym-1046141"></a>

## FEnumDetails::PreChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 592 · function

```
void FEnumDetails::PreChange(const class UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

AST · строки 592–594

```
593 Пустое тело функции.
```

<a id="sym-1046142"></a>

## FEnumDetails::PostChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 596 · function

```
void FEnumDetails::PostChange(const class UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

AST · строки 596–602

```
598 Если (Enum && (TargetEnum.Get() == Enum))
600   Вызывает OnForceRefresh()
```

<a id="sym-1046143"></a>

## FEnumDetails::OnGetBitmaskFlagsAttributeState

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 604 · function

```
ECheckBoxState FEnumDetails::OnGetBitmaskFlagsAttributeState() const
```

AST · строки 604–607

```
606 Возвращает FEnumEditorUtils::IsEnumeratorBitflagsType(TargetEnum.Get()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1046144"></a>

## FEnumDetails::OnBitmaskFlagsAttributeStateChanged

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 609 · function

```
void FEnumDetails::OnBitmaskFlagsAttributeStateChanged(ECheckBoxState InNewState)
```

AST · строки 609–612

```
611 Вызывает FEnumEditorUtils::SetEnumeratorBitflagsTypeState(TargetEnum.Get(), InNewState == ECheckBoxState::Checked)
```

<a id="sym-1046145"></a>

## FUserDefinedEnumLayout::CausedChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 614 · function

```
bool FUserDefinedEnumLayout::CausedChange() const
```

AST · строки 614–624

```
616 Перебор — for (const TWeakPtr<class FUserDefinedEnumIndexLayout>& Child : Children)
618   Если (Child.IsValid() && Child.Pin()->CausedChange())
620     Возвращает true
623 Возвращает false
```

<a id="sym-1046146"></a>

## FUserDefinedEnumLayout::GenerateChildContent

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 626 · function

```
void FUserDefinedEnumLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 626–636

```
628 Объявляет — const int32 EnumToShowNum = FMath::Max<int32>(0, TargetEnum->NumEnums() - 1);
629 Вызывает Children.Reset(EnumToShowNum)
630 Цикл — for (int32 EnumIdx = 0; EnumIdx < EnumToShowNum; ++EnumIdx)
632   Объявляет — TSharedRef<class FUserDefinedEnumIndexLayout> EnumIndexLayout = MakeShareable(new FUserDefinedEnumIndexLayout(TargetEnum.Get(), EnumIdx) );
633   Вызывает ChildrenBuilder.AddCustomBuilder(EnumIndexLayout)
634   Вызывает Children.Add(EnumIndexLayout)
```

<a id="sym-1046147"></a>

## FUserDefinedEnumIndexLayout::CausedChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 639 · function

```
bool FUserDefinedEnumIndexLayout::CausedChange() const
```

AST · строки 639–642

```
641 Возвращает (DisplayNameEditor.IsValid() && DisplayNameEditor->CausedChange()) || (TooltipEditor.IsValid() && TooltipEditor->CausedChange())
```

<a id="sym-1046148"></a>

## FUserDefinedEnumIndexLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 644 · function

```
void FUserDefinedEnumIndexLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 644–705

```
646 Записывает в DisplayNameEditor значение MakeShared<FEditableTextUserDefinedEnum>(TargetEnum, EnumeratorIndex)
648 Записывает в TooltipEditor значение MakeShared<FEditableTextUserDefinedEnumTooltip>(TargetEnum, EnumeratorIndex)
650 Объявляет — const bool bIsEditable = !DisplayNameEditor->IsReadOnly();
652 Объявляет — TSharedRef< SWidget > ClearButton = PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateSP(this, &FUserDefinedEnumIndexLayout::OnEnumeratorRemove), LOCTEXT("RemoveEnumToolTip", "Remove enumerator"));
655 Вызывает ClearButton->SetEnabled(bIsEditable)
657 Вызывает NodeRow .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("EnumDisplayNameLabel", "Display Name")) .Font(IDetailLayoutBuilder::GetDetailFont()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextPropertyEditableTextBox, DisplayNameEditor.ToSharedRef()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(36, 0, 12, 0) [ SNew(STextBlock) .Text(LOCTEXT("EnumTooltipLabel", "Description")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextPropertyEditableTextBox, TooltipEditor.ToSharedRef()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .VAlign(VAlign_Center) [ ClearButton ] ] .DragDropHandler(MakeShared<FUserDefinedEnumIndexDragDropHandler>(TargetEnum, EnumeratorIndex))
```

<a id="sym-1046149"></a>

## FUserDefinedEnumIndexLayout::OnEnumeratorRemove

Source/Editor/Kismet/Private/UserDefinedEnumEditor.cpp, строка 707 · function

```
void FUserDefinedEnumIndexLayout::OnEnumeratorRemove()
```

Передаёт управление FEnumEditorUtils::RemoveEnumeratorFromUserDefinedEnum с аргументами TargetEnum, EnumeratorIndex. Сам вызов записан как отдельная инструкция.

AST · строки 707–710

```
709 Вызывает FEnumEditorUtils::RemoveEnumeratorFromUserDefinedEnum(TargetEnum, EnumeratorIndex)
```

<a id="sym-1046150"></a>

## FUserDefinedEnumEditor::InitEditor

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 56 · prototype

```
UE_API void FUserDefinedEnumEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UUserDefinedEnum * EnumToEdit)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046125)

Комментарий исходника

```
Edits the specified enum

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	EnumToEdit				The user defined enum to edit
```

<a id="sym-1046151"></a>

## FUserDefinedEnumEditor::~FUserDefinedEnumEditor

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 59 · prototype

```
UE_API FUserDefinedEnumEditor::~FUserDefinedEnumEditor()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046129)

Комментарий исходника

```
Destructor
```

<a id="sym-1046152"></a>

## FUserDefinedEnumEditor::GetToolkitFName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 62 · prototype

```
UE_API FName FUserDefinedEnumEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046130)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1046153"></a>

## FUserDefinedEnumEditor::GetBaseToolkitName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 63 · prototype

```
UE_API FText FUserDefinedEnumEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046131)

<a id="sym-1046154"></a>

## FUserDefinedEnumEditor::GetToolkitName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 64 · prototype

```
UE_API FText FUserDefinedEnumEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046132)

<a id="sym-1046155"></a>

## FUserDefinedEnumEditor::GetToolkitToolTipText

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 65 · prototype

```
UE_API FText FUserDefinedEnumEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046133)

<a id="sym-1046156"></a>

## FUserDefinedEnumEditor::GetWorldCentricTabPrefix

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 66 · prototype

```
UE_API FString FUserDefinedEnumEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046134)

<a id="sym-1046157"></a>

## FUserDefinedEnumEditor::GetWorldCentricTabColorScale

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 67 · prototype

```
UE_API FLinearColor FUserDefinedEnumEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046135)

<a id="sym-1046158"></a>

## FUserDefinedEnumEditor::RegisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 69 · prototype

```
UE_API void FUserDefinedEnumEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046123)

<a id="sym-1046159"></a>

## FUserDefinedEnumEditor::UnregisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 70 · prototype

```
UE_API void FUserDefinedEnumEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046124)

<a id="sym-1046160"></a>

## FUserDefinedEnumEditor::SpawnEnumeratorsTab

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 73 · prototype

```
UE_API TSharedRef<SDockTab> FUserDefinedEnumEditor::SpawnEnumeratorsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046126)

<a id="sym-1046161"></a>

## FUserDefinedEnumEditor::FillToolbar

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 76 · prototype

```
UE_API void FUserDefinedEnumEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046127)

<a id="sym-1046162"></a>

## FUserDefinedEnumEditor::OnAddNewEnumerator

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 79 · prototype

```
UE_API FReply FUserDefinedEnumEditor::OnAddNewEnumerator()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046128)

Комментарий исходника

```
Handles new enum element request
```

<a id="sym-1046163"></a>

## FEnumDetails::MakeInstance

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 90 · function

```
TSharedRef<class IDetailCustomization> FEnumDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FEnumDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает MakeShareable(new FEnumDetails)
```

<a id="sym-1046164"></a>

## FEnumDetails::FEnumDetails

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 95 · prototype

```
FEnumDetails::FEnumDetails()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046137)

<a id="sym-1046165"></a>

## FEnumDetails::~FEnumDetails

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 96 · prototype

```
FEnumDetails::~FEnumDetails()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046138)

<a id="sym-1046166"></a>

## FEnumDetails::CustomizeDetails

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 99 · prototype

```
void FEnumDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046136)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1046167"></a>

## FEnumDetails::OnForceRefresh

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 102 · prototype

```
void FEnumDetails::OnForceRefresh()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046139)

Комментарий исходника

```
Forces a refresh on the details customization
```

<a id="sym-1046168"></a>

## FEnumDetails::PreChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 105 · prototype

```
void FEnumDetails::PreChange(const class UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046141)

Комментарий исходника

```
FEnumEditorUtils::INotifyOnEnumChanged
```

<a id="sym-1046169"></a>

## FEnumDetails::PostChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 106 · prototype

```
void FEnumDetails::PostChange(const class UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046142)

<a id="sym-1046170"></a>

## FEnumDetails::PostUndo

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 109 · prototype

```
void FEnumDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046140)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-1046171"></a>

## FEnumDetails::PostRedo

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 110 · function

```
void FEnumDetails::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает PostUndo(bSuccess)
```

<a id="sym-1046172"></a>

## FEnumDetails::OnGetBitmaskFlagsAttributeState

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 114 · prototype

```
ECheckBoxState FEnumDetails::OnGetBitmaskFlagsAttributeState() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046143)

Комментарий исходника

```
Handles the optional bitmask flags attribute
```

<a id="sym-1046173"></a>

## FEnumDetails::OnBitmaskFlagsAttributeStateChanged

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 115 · prototype

```
void FEnumDetails::OnBitmaskFlagsAttributeStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046144)

<a id="sym-1046174"></a>

## FUserDefinedEnumLayout::FUserDefinedEnumLayout

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 127 · function

```
FUserDefinedEnumLayout::FUserDefinedEnumLayout(UUserDefinedEnum * InTargetEnum)
```

AST · строки 127–129

```
128 Инициализирует — : TargetEnum(InTargetEnum)
129 Пустое тело функции.
```

<a id="sym-1046175"></a>

## FUserDefinedEnumLayout::Refresh

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 131 · function

```
void FUserDefinedEnumLayout::Refresh()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1046176"></a>

## FUserDefinedEnumLayout::CausedChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 136 · prototype

```
bool FUserDefinedEnumLayout::CausedChange() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046145)

<a id="sym-1046177"></a>

## FUserDefinedEnumLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 140 · function

```
void FUserDefinedEnumLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-1046178"></a>

## FUserDefinedEnumLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 141 · function

```
void FUserDefinedEnumLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1046179"></a>

## FUserDefinedEnumLayout::GenerateChildContent

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 142 · prototype

```
void FUserDefinedEnumLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046146)

<a id="sym-1046180"></a>

## FUserDefinedEnumLayout::Tick

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 143 · function

```
void FUserDefinedEnumLayout::Tick(float DeltaTime)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1046181"></a>

## FUserDefinedEnumLayout::RequiresTick

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 144 · function

```
bool FUserDefinedEnumLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-1046182"></a>

## FUserDefinedEnumLayout::GetName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 145 · function

```
FName FUserDefinedEnumLayout::GetName() const
```

AST · строки 145–145

```
145 Возвращает NAME_None
```

<a id="sym-1046183"></a>

## FUserDefinedEnumLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 146 · function

```
bool FUserDefinedEnumLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-1046184"></a>

## FUserDefinedEnumIndexLayout::FUserDefinedEnumIndexLayout

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 160 · function

```
FUserDefinedEnumIndexLayout::FUserDefinedEnumIndexLayout(UUserDefinedEnum * InTargetEnum,int32 InEnumeratorIndex)
```

AST · строки 160–163

```
161 Инициализирует — : TargetEnum(InTargetEnum) , EnumeratorIndex(InEnumeratorIndex)
163 Пустое тело функции.
```

<a id="sym-1046185"></a>

## FUserDefinedEnumIndexLayout::CausedChange

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 165 · prototype

```
bool FUserDefinedEnumIndexLayout::CausedChange() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046147)

<a id="sym-1046186"></a>

## FUserDefinedEnumIndexLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 169 · function

```
void FUserDefinedEnumIndexLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Границы Ctags · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1046187"></a>

## FUserDefinedEnumIndexLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 170 · prototype

```
void FUserDefinedEnumIndexLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046148)

<a id="sym-1046188"></a>

## FUserDefinedEnumIndexLayout::GenerateChildContent

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 171 · function

```
void FUserDefinedEnumIndexLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Границы Ctags · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1046189"></a>

## FUserDefinedEnumIndexLayout::Tick

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 172 · function

```
void FUserDefinedEnumIndexLayout::Tick(float DeltaTime)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1046190"></a>

## FUserDefinedEnumIndexLayout::RequiresTick

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 173 · function

```
bool FUserDefinedEnumIndexLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-1046191"></a>

## FUserDefinedEnumIndexLayout::GetName

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 174 · function

```
FName FUserDefinedEnumIndexLayout::GetName() const
```

AST · строки 174–174

```
174 Возвращает NAME_None
```

<a id="sym-1046192"></a>

## FUserDefinedEnumIndexLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 175 · function

```
bool FUserDefinedEnumIndexLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-1046193"></a>

## FUserDefinedEnumIndexLayout::OnEnumeratorRemove

Source/Editor/Kismet/Private/UserDefinedEnumEditor.h, строка 179 · prototype

```
void FUserDefinedEnumIndexLayout::OnEnumeratorRemove()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046149)

Комментарий исходника

```
Deletes the enumerator
```

<a id="sym-1046194"></a>

## FDefaultValueDetails::MakeInstance

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 85 · function

```
TSharedRef<IDetailCustomization> FDefaultValueDetails::MakeInstance(TWeakPtr<class FStructureDefaultValueView> InDefaultValueView,TSharedPtr<FStructOnScope> InStructData)
```

AST · строки 85–88

```
87 Возвращает MakeShareable(new FDefaultValueDetails(InDefaultValueView, InStructData))
```

<a id="sym-1046195"></a>

## FDefaultValueDetails::FDefaultValueDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 90 · function

```
FDefaultValueDetails::FDefaultValueDetails(TWeakPtr<class FStructureDefaultValueView> InDefaultValueView,TSharedPtr<FStructOnScope> InStructData)
```

AST · строки 90–93

```
91 Инициализирует — : DefaultValueView(InDefaultValueView) , StructData(InStructData)
93 Пустое тело функции.
```

<a id="sym-1046196"></a>

## FDefaultValueDetails::~FDefaultValueDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 95 · function

```
FDefaultValueDetails::~FDefaultValueDetails()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1046197"></a>

## FDefaultValueDetails::CustomizeDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 100 · prototype

```
void FDefaultValueDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046199)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1046198"></a>

## FDefaultValueDetails::OnFinishedChangingProperties

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 103 · prototype

```
void FDefaultValueDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046210)

Комментарий исходника

```
Callback when finished changing properties to export the default value from the property to where strings are stored
```

<a id="sym-1046199"></a>

## FDefaultValueDetails::CustomizeDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 112 · function

```
void FDefaultValueDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailLayout)
```

AST · строки 112–134

```
114 Записывает в DetailLayoutPtr значение &DetailLayout
115 Объявляет — const TArray<TWeakObjectPtr<UObject>>& Objects = DetailLayout.GetSelectedObjects();
116 Вызывает check(Objects.Num() > 0)
118 Если (Objects.Num() == 1)
120   Записывает в UserDefinedStruct значение CastChecked<UUserDefinedStruct>(Objects[0].Get())
122   Если (TSharedPtr<const IDetailsView> DetailsView = DetailLayout.GetDetailsViewSharedPtr())
124     Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FDefaultValueDetails::OnFinishedChangingProperties)
127   Объявляет — IDetailCategoryBuilder& StructureCategory = DetailLayout.EditCategory("DefaultValues", LOCTEXT("DefaultValues", "Default Values"));
129   Цикл — for (TFieldIterator<FProperty> PropertyIter(UserDefinedStruct.Get()); PropertyIter; ++PropertyIter)
131     Вызывает StructureCategory.AddExternalStructureProperty(StructData, (*PropertyIter)->GetFName())
```

<a id="sym-1046200"></a>

## FStructureDefaultValueView::FStructureDefaultValueView

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 142 · function

```
FStructureDefaultValueView::FStructureDefaultValueView(UUserDefinedStruct * EditedStruct)
```

AST · строки 142–146

```
143 Инициализирует — : UserDefinedStruct(EditedStruct) , PropertyChangeRecursionGuard(0)
145 Пустое тело функции.
```

<a id="sym-1046201"></a>

## FStructureDefaultValueView::Initialize

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 148 · function

```
void FStructureDefaultValueView::Initialize()
```

AST · строки 148–166

```
150 Записывает в StructData значение MakeShareable(new FStructOnScope(UserDefinedStruct.Get()))
151 Вызывает UserDefinedStruct.Get()->InitializeDefaultValue(StructData->GetStructMemory())
152 Вызывает StructData->SetPackage(UserDefinedStruct->GetOutermost())
154 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
155 Объявляет — FDetailsViewArgs ViewArgs;
156 Записывает в ViewArgs.bAllowSearch значение false
157 Записывает в ViewArgs.bHideSelectionTip значение false
158 Записывает в ViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
159 Записывает в ViewArgs.NotifyHook значение this
161 Записывает в DetailsView значение PropertyModule.CreateDetailView(ViewArgs)
162 Объявляет — TWeakPtr< FStructureDefaultValueView > LocalWeakThis = SharedThis(this);
163 Объявляет — FOnGetDetailCustomizationInstance LayoutStructDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FDefaultValueDetails::MakeInstance, LocalWeakThis, StructData);
164 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UUserDefinedStruct::StaticClass(), LayoutStructDetails)
165 Вызывает DetailsView->SetObject(UserDefinedStruct.Get())
```

<a id="sym-1046202"></a>

## FStructureDefaultValueView::~FStructureDefaultValueView

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 168 · function

```
FStructureDefaultValueView::~FStructureDefaultValueView()
```

AST · строки 168–170

```
169 Пустое тело функции.
```

<a id="sym-1046203"></a>

## FStructureDefaultValueView::GetUserDefinedStruct

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 172 · function

```
UUserDefinedStruct * FStructureDefaultValueView::GetUserDefinedStruct()
```

Возвращает результат UserDefinedStruct.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает UserDefinedStruct.Get()
```

<a id="sym-1046204"></a>

## FStructureDefaultValueView::GetWidget

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 177 · function

```
TSharedPtr<class SWidget> FStructureDefaultValueView::GetWidget()
```

AST · строки 177–180

```
179 Возвращает DetailsView
```

<a id="sym-1046205"></a>

## FStructureDefaultValueView::PreChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 182 · function

```
void FStructureDefaultValueView::PreChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 182–191

```
185 Если (Info != FStructureEditorUtils::DefaultValueChanged)
187   Вызывает StructData->Destroy()
188   Вызывает DetailsView->SetObject(nullptr)
189   Вызывает DetailsView->OnFinishedChangingProperties().Clear()
```

<a id="sym-1046206"></a>

## FStructureDefaultValueView::PostChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 193 · function

```
void FStructureDefaultValueView::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 193–205

```
196 Если (Info != FStructureEditorUtils::DefaultValueChanged)
198   Вызывает StructData->Initialize(UserDefinedStruct.Get())
201   Вызывает DetailsView->SetObject(UserDefinedStruct.Get(), true)
204 Вызывает UserDefinedStruct.Get()->InitializeDefaultValue(StructData->GetStructMemory())
```

<a id="sym-1046207"></a>

## FStructureDefaultValueView::NotifyPreChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 208 · function

```
void FStructureDefaultValueView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 208–211

```
210 Операция — ++PropertyChangeRecursionGuard
```

<a id="sym-1046208"></a>

## FStructureDefaultValueView::NotifyPostChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 213 · function

```
void FStructureDefaultValueView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 213–216

```
215 Операция — --PropertyChangeRecursionGuard
```

<a id="sym-1046209"></a>

## FStructureDefaultValueView::IsPropertyChangeComplete

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 220 · function

```
bool FStructureDefaultValueView::IsPropertyChangeComplete()
```

Результат определяет оператор == для левого операнда PropertyChangeRecursionGuard и правого операнда 0.

AST · строки 220–220

```
220 Возвращает PropertyChangeRecursionGuard == 0
```

<a id="sym-1046210"></a>

## FDefaultValueDetails::OnFinishedChangingProperties

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 239 · function

```
void FDefaultValueDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 239–275

```
241 Если (DefaultValueView.Pin()->IsPropertyChangeComplete())
243   Объявляет — UStruct* OwnerStruct = PropertyChangedEvent.MemberProperty->GetOwnerStruct();
245   Вызывает check(PropertyChangedEvent.MemberProperty && OwnerStruct)
247   Если ( ensure(OwnerStruct == UserDefinedStruct.Get()) )
249     Объявляет — const FProperty* DirectProperty = PropertyChangedEvent.MemberProperty;
250     Цикл с условием — while (DirectProperty && !DirectProperty->GetOwner<const UUserDefinedStruct>())
252       Записывает в DirectProperty значение DirectProperty->GetOwner<const FProperty>()
254     Вызывает ensure(nullptr != DirectProperty)
256     Если (DirectProperty)
258       Объявляет — FString DefaultValueString;
259       Объявляет — bool bDefaultValueSet = false;
261       Если (StructData.IsValid() && StructData->IsValid())
263         Записывает в bDefaultValueSet значение FBlueprintEditorUtils::PropertyValueToString(DirectProperty, StructData->GetStructMemory(), DefaultValueString, OwnerStruct)
267       Объявляет — const FGuid VarGuid = FStructureEditorUtils::GetGuidForProperty(DirectProperty);
268       Если (bDefaultValueSet && VarGuid.IsValid())
270         Вызывает FStructureEditorUtils::ChangeVariableDefaultValue(UserDefinedStruct.Get(), VarGuid, DefaultValueString)
```

<a id="sym-1046211"></a>

## FUserDefinedStructureDetails::MakeInstance

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 284 · function

```
TSharedRef<IDetailCustomization> FUserDefinedStructureDetails::MakeInstance(TWeakPtr<FUserDefinedStructureEditor> InStructureEditor)
```

AST · строки 284–287

```
286 Возвращает MakeShareable(new FUserDefinedStructureDetails(InStructureEditor))
```

<a id="sym-1046212"></a>

## FUserDefinedStructureDetails::FUserDefinedStructureDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 289 · function

```
FUserDefinedStructureDetails::FUserDefinedStructureDetails(TWeakPtr<FUserDefinedStructureEditor> InStructureEditor)
```

AST · строки 289–292

```
290 Инициализирует — : StructureEditor(InStructureEditor)
291 Пустое тело функции.
```

<a id="sym-1046213"></a>

## FUserDefinedStructureDetails::~FUserDefinedStructureDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 294 · function

```
FUserDefinedStructureDetails::~FUserDefinedStructureDetails()
```

AST · строки 294–296

```
295 Пустое тело функции.
```

<a id="sym-1046214"></a>

## FUserDefinedStructureDetails::GetUserDefinedStruct

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 298 · function

```
UUserDefinedStruct * FUserDefinedStructureDetails::GetUserDefinedStruct()
```

Возвращает результат UserDefinedStruct.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает UserDefinedStruct.Get()
```

<a id="sym-1046215"></a>

## FUserDefinedStructureDetails::FindStructureFieldByGuid

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 303 · function

```
struct:FStructVariableDescription * FUserDefinedStructureDetails::FindStructureFieldByGuid(FGuid Guid)
```

AST · строки 303–310

```
305 Если (auto Struct = GetUserDefinedStruct())
307   Возвращает FStructureEditorUtils::GetVarDesc(Struct).FindByPredicate(FStructureEditorUtils::FFindByGuidHelper<FStructVariableDescription>(Guid))
309 Возвращает NULL
```

<a id="sym-1046216"></a>

## FUserDefinedStructureDetails::GetStructureEditor

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 312 · function

```
const TWeakPtr<FUserDefinedStructureEditor> & FUserDefinedStructureDetails::GetStructureEditor() const
```

Границы Ctags · строки 312–315

```
314 Возвращает StructureEditor
```

<a id="sym-1046217"></a>

## FUserDefinedStructureDetails::CustomizeDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 318 · prototype

```
void FUserDefinedStructureDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046292)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1046218"></a>

## FUserDefinedStructureDetails::PreChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 321 · function

```
void FUserDefinedStructureDetails::PreChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-1046219"></a>

## FUserDefinedStructureDetails::PostChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 322 · prototype

```
void FUserDefinedStructureDetails::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046293)

<a id="sym-1046220"></a>

## FUserDefinedStructureEditor::RegisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 337 · function

```
void FUserDefinedStructureEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 337–352

```
339 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_UserDefinedStructureEditor", "User-Defined Structure Editor"))
341 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
343 Вызывает InTabManager->RegisterTabSpawner( MemberVariablesTabId, FOnSpawnTab::CreateSP(this, &FUserDefinedStructureEditor::SpawnStructureTab) ) .SetDisplayName( LOCTEXT("MemberVariablesEditor", "Structure") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Kismet.Tabs.Variables"))
348 Вызывает InTabManager->RegisterTabSpawner( DefaultValuesTabId, FOnSpawnTab::CreateSP(this, &FUserDefinedStructureEditor::SpawnStructureDefaultValuesTab)) .SetDisplayName(LOCTEXT("DefaultValuesEditor", "Default Values")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Details"))
```

<a id="sym-1046221"></a>

## FUserDefinedStructureEditor::UnregisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 354 · function

```
void FUserDefinedStructureEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 354–359

```
356 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
358 Вызывает InTabManager->UnregisterTabSpawner( MemberVariablesTabId )
```

<a id="sym-1046222"></a>

## FUserDefinedStructureEditor::InitEditor

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 361 · function

```
void FUserDefinedStructureEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UUserDefinedStruct * Struct)
```

AST · строки 361–393

```
363 Записывает в UserDefinedStruct значение Struct
364 Записывает в InitialPinType значение FEdGraphPinType(UEdGraphSchema_K2::PC_Boolean, NAME_None, nullptr, EPinContainerType::None, false, FEdGraphTerminalType())
366 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_UserDefinedStructureEditor_Layout_v3" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->AddTab( MemberVariablesTabId, ETabState::OpenedTab ) ->AddTab( DefaultValuesTabId, ETabState::OpenedTab ) ->SetForegroundTab(MemberVariablesTabId) ) ) );
384 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
385 Объявляет — const bool bCreateDefaultToolbar = true;
386 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, UserDefinedStructureEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Struct )
388 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
389 Вызывает Extender->AddToolBarExtension("Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FUserDefinedStructureEditor::FillToolbar))
391 Вызывает AddToolbarExtender(Extender)
392 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-1046223"></a>

## FUserDefinedStructureEditor::SetInitialPinType

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 395 · function

```
void FUserDefinedStructureEditor::SetInitialPinType(FEdGraphPinType PinType)
```

Выполняет присваивание InitialPinType из PinType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–398

```
397 Записывает в InitialPinType значение PinType
```

<a id="sym-1046224"></a>

## FUserDefinedStructureEditor::~FUserDefinedStructureEditor

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 400 · function

```
FUserDefinedStructureEditor::~FUserDefinedStructureEditor()
```

AST · строки 400–402

```
401 Пустое тело функции.
```

<a id="sym-1046225"></a>

## FUserDefinedStructureEditor::GetToolkitFName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 404 · function

```
FName FUserDefinedStructureEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "UserDefinedStructureEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает FName("UserDefinedStructureEditor")
```

<a id="sym-1046226"></a>

## FUserDefinedStructureEditor::GetBaseToolkitName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 409 · function

```
FText FUserDefinedStructureEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Struct Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает LOCTEXT( "AppLabel", "Struct Editor" )
```

<a id="sym-1046227"></a>

## FUserDefinedStructureEditor::GetToolkitName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 414 · function

```
FText FUserDefinedStructureEditor::GetToolkitName() const
```

AST · строки 414–421

```
416 Если (1 == GetEditingObjects().Num())
418   Возвращает FAssetEditorToolkit::GetToolkitName()
420 Возвращает GetBaseToolkitName()
```

<a id="sym-1046228"></a>

## FUserDefinedStructureEditor::GetToolkitToolTipText

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 423 · function

```
FText FUserDefinedStructureEditor::GetToolkitToolTipText() const
```

AST · строки 423–430

```
425 Если (1 == GetEditingObjects().Num())
427   Возвращает FAssetEditorToolkit::GetToolkitToolTipText()
429 Возвращает GetBaseToolkitName()
```

<a id="sym-1046229"></a>

## FUserDefinedStructureEditor::GetWorldCentricTabPrefix

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 432 · function

```
FString FUserDefinedStructureEditor::GetWorldCentricTabPrefix() const
```

AST · строки 432–435

```
434 Возвращает LOCTEXT("UDStructWorldCentricTabPrefix", "Struct ").ToString()
```

<a id="sym-1046230"></a>

## FUserDefinedStructureEditor::GetWorldCentricTabColorScale

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 437 · function

```
FLinearColor FUserDefinedStructureEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 1.0f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает FLinearColor( 0.0f, 0.0f, 1.0f, 0.5f )
```

<a id="sym-1046231"></a>

## FUserDefinedStructureEditor::SpawnStructureTab

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 442 · function

```
TSharedRef<SDockTab> FUserDefinedStructureEditor::SpawnStructureTab(const FSpawnTabArgs & Args)
```

AST · строки 442–472

```
444 Вызывает check( Args.GetTabId() == MemberVariablesTabId )
446 Объявляет — UUserDefinedStruct* EditedStruct = NULL;
447 Объявляет — const auto& EditingObjs = GetEditingObjects();
448 Если (EditingObjs.Num())
450   Записывает в EditedStruct значение Cast<UUserDefinedStruct>(EditingObjs[ 0 ])
454 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
455 Объявляет — FDetailsViewArgs DetailsViewArgs;
456 Записывает в DetailsViewArgs.bAllowSearch значение false
457 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
458 Записывает в DetailsViewArgs.bHideSelectionTip значение true
459 Записывает в DetailsViewArgs.bShowOptions значение false
460 Записывает в PropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
461 Объявляет — TWeakPtr<FUserDefinedStructureEditor> LocalWeakThis = SharedThis(this);
462 Объявляет — FOnGetDetailCustomizationInstance LayoutStructDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FUserDefinedStructureDetails::MakeInstance, LocalWeakThis);
463 Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UUserDefinedStruct::StaticClass(), LayoutStructDetails)
464 Вызывает PropertyView->SetObject(EditedStruct)
466 Возвращает SNew(SDockTab) .Label( LOCTEXT("UserDefinedStructureEditor", "Structure") ) .TabColorScale( GetTabColorScale() ) [ PropertyView.ToSharedRef() ]
```

<a id="sym-1046232"></a>

## FUserDefinedStructureEditor::SpawnStructureDefaultValuesTab

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 474 · function

```
TSharedRef<SDockTab> FUserDefinedStructureEditor::SpawnStructureDefaultValuesTab(const FSpawnTabArgs & Args)
```

AST · строки 474–494

```
476 Вызывает check(Args.GetTabId() == DefaultValuesTabId)
478 Объявляет — UUserDefinedStruct* EditedStruct = NULL;
479 Объявляет — const auto& EditingObjs = GetEditingObjects();
480 Если (EditingObjs.Num())
482   Записывает в EditedStruct значение Cast<UUserDefinedStruct>(EditingObjs[0])
485 Записывает в DefaultValueView значение MakeShareable(new FStructureDefaultValueView(EditedStruct))
486 Вызывает DefaultValueView->Initialize()
488 Возвращает SNew(SDockTab) .Label(LOCTEXT("UserDefinedStructureDefaultValuesEditor", "Default Values")) .TabColorScale(GetTabColorScale()) [ DefaultValueView->GetWidget().ToSharedRef() ]
```

<a id="sym-1046233"></a>

## FUserDefinedStructureEditor::FillToolbar

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 496 · function

```
void FUserDefinedStructureEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 496–528

```
498 Объявляет — const FToolBarStyle& ToolBarStyle = ToolbarBuilder.GetStyleSet()->GetWidgetStyle<FToolBarStyle>(ToolbarBuilder.GetStyleName());
500 Вызывает ToolbarBuilder.BeginSection("UserDefinedStructure")
502 Объявляет — TSharedPtr<SLayeredImage> CompileStatusImage;
503 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(ToolBarStyle.ButtonPadding) [ SAssignNew(CompileStatusImage, SLayeredImage) .Image(FAppStyle::Get().GetBrush("Blueprint.CompileStatus.Background")) .ToolTipText(this, &FUserDefinedStructureEditor::OnGetStatusTooltip) ])
513 Вызывает CompileStatusImage->AddLayer(TAttribute<const FSlateBrush*>::CreateSP(this, &FUserDefinedStructureEditor::OnGetStructureStatus))
515 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(ToolBarStyle.ButtonPadding) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddStructVariable", "Add Variable")) .ToolTipText(LOCTEXT("AddStructVariableToolTip", "Adds a new member variable to the end of this structure")) .OnClicked(this, &FUserDefinedStructureEditor::OnAddNewField) ])
527 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1046234"></a>

## FUserDefinedStructureEditor::OnAddNewField

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 530 · function

```
FReply FUserDefinedStructureEditor::OnAddNewField()
```

AST · строки 530–541

```
532 Если (UserDefinedStruct.IsValid())
534   Вызывает FStructureEditorUtils::AddVariable(UserDefinedStruct.Get(), InitialPinType)
537   Вызывает InvokeTab(MemberVariablesTabId)
540 Возвращает FReply::Handled()
```

<a id="sym-1046235"></a>

## FUserDefinedStructureEditor::OnGetStructureStatus

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 543 · function

```
const FSlateBrush * FUserDefinedStructureEditor::OnGetStructureStatus() const
```

AST · строки 543–558

```
545 Если (UserDefinedStruct.IsValid())
547   Выбор ветви — switch (UserDefinedStruct->Status.GetValue())
549     Ветка EUserDefinedStructureStatus::UDSS_Error
550       Возвращает FAppStyle::Get().GetBrush("Blueprint.CompileStatus.Overlay.Error")
551     Ветка EUserDefinedStructureStatus::UDSS_UpToDate
552       Возвращает FAppStyle::Get().GetBrush("Blueprint.CompileStatus.Overlay.Good")
553     Ветка default
554       Возвращает FAppStyle::Get().GetBrush("Blueprint.CompileStatus.Overlay.Unknown")
557 Возвращает nullptr
```

<a id="sym-1046236"></a>

## FUserDefinedStructureEditor::OnGetStatusTooltip

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 560 · function

```
FText FUserDefinedStructureEditor::OnGetStatusTooltip() const
```

AST · строки 560–573

```
562 Если (UserDefinedStruct.IsValid())
564   Выбор ветви — switch (UserDefinedStruct->Status.GetValue())
566     Ветка EUserDefinedStructureStatus::UDSS_Error
567       Возвращает FText::FromString(UserDefinedStruct->ErrorMessage)
568     Ветка default
569       Возвращает LOCTEXT("GoodToGo_Status", "Good to go")
572 Возвращает FText::GetEmpty()
```

<a id="sym-1046237"></a>

## FUserDefinedStructureLayout::FUserDefinedStructureLayout

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 582 · function

```
FUserDefinedStructureLayout::FUserDefinedStructureLayout(TWeakPtr<class FUserDefinedStructureDetails> InStructureDetails)
```

AST · строки 582–584

```
583 Инициализирует — : StructureDetails(InStructureDetails)
584 Пустое тело функции.
```

<a id="sym-1046238"></a>

## FUserDefinedStructureLayout::OnChanged

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 586 · function

```
void FUserDefinedStructureLayout::OnChanged()
```

Передаёт управление OnRegenerateChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 586–589

```
588 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1046239"></a>

## FUserDefinedStructureLayout::OnGetTooltipText

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 591 · function

```
FText FUserDefinedStructureLayout::OnGetTooltipText() const
```

AST · строки 591–602

```
593 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
594 Если (StructureDetailsSP.IsValid())
596   Если (auto Struct = StructureDetailsSP->GetUserDefinedStruct())
598     Возвращает FText::FromString(FStructureEditorUtils::GetTooltip(Struct))
601 Возвращает FText()
```

<a id="sym-1046240"></a>

## FUserDefinedStructureLayout::OnTooltipCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 604 · function

```
void FUserDefinedStructureLayout::OnTooltipCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 604–614

```
606 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
607 Если (StructureDetailsSP.IsValid())
609   Если (auto Struct = StructureDetailsSP->GetUserDefinedStruct())
611     Вызывает FStructureEditorUtils::ChangeTooltip(Struct, NewText.ToString())
```

<a id="sym-1046241"></a>

## FUserDefinedStructureLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 617 · function

```
void FUserDefinedStructureLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 617–620

```
619 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-1046242"></a>

## FUserDefinedStructureLayout::GenerateChildContent

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 621 · prototype

```
void FUserDefinedStructureLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046291)

<a id="sym-1046243"></a>

## FUserDefinedStructureLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 623 · function

```
void FUserDefinedStructureLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 623–623

```
623 Пустое тело функции.
```

<a id="sym-1046244"></a>

## FUserDefinedStructureLayout::Tick

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 625 · function

```
void FUserDefinedStructureLayout::Tick(float DeltaTime)
```

AST · строки 625–625

```
625 Пустое тело функции.
```

<a id="sym-1046245"></a>

## FUserDefinedStructureLayout::RequiresTick

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 626 · function

```
bool FUserDefinedStructureLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 626–626

```
626 Возвращает false
```

<a id="sym-1046246"></a>

## FUserDefinedStructureLayout::GetName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 627 · function

```
FName FUserDefinedStructureLayout::GetName() const
```

AST · строки 627–638

```
629 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
630 Если (StructureDetailsSP.IsValid())
632   Если (auto Struct = StructureDetailsSP->GetUserDefinedStruct())
634     Возвращает Struct->GetFName()
637 Возвращает NAME_None
```

<a id="sym-1046247"></a>

## FUserDefinedStructureLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 639 · function

```
bool FUserDefinedStructureLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 639–639

```
639 Возвращает false
```

<a id="sym-1046248"></a>

## FUserDefinedStructureFieldDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 653 · prototype

```
FUserDefinedStructureFieldDragDropOp::DRAG_DROP_OPERATOR_TYPE(FUserDefinedStructureFieldDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1046249"></a>

## FUserDefinedStructureFieldDragDropOp::FUserDefinedStructureFieldDragDropOp

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 655 · function

```
FUserDefinedStructureFieldDragDropOp::FUserDefinedStructureFieldDragDropOp(TWeakPtr<FUserDefinedStructureDetails> InStructureDetails,const FGuid & InFieldGuid)
```

AST · строки 655–664

```
656 Инициализирует — : StructureDetails(InStructureDetails) , FieldGuid(InFieldGuid)
659 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
660 Если (TSharedPtr<FUserDefinedStructureDetails> StructureDetailsSP = InStructureDetails.Pin())
662   Записывает в VariableFriendlyName значение FStructureEditorUtils::GetVariableFriendlyName(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid)
```

<a id="sym-1046250"></a>

## FUserDefinedStructureFieldDragDropOp::Init

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 666 · function

```
void FUserDefinedStructureFieldDragDropOp::Init()
```

AST · строки 666–671

```
668 Вызывает SetValidTarget(false)
669 Вызывает SetupDefaults()
670 Вызывает Construct()
```

<a id="sym-1046251"></a>

## FUserDefinedStructureFieldDragDropOp::SetValidTarget

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 673 · function

```
void FUserDefinedStructureFieldDragDropOp::SetValidTarget(bool IsValidTarget)
```

AST · строки 673–688

```
675 Объявляет — FFormatNamedArguments Args;
676 Вызывает Args.Add(TEXT("StructVariableName"), FText::FromString(VariableFriendlyName))
678 Если (IsValidTarget)
680   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("MoveVariableHere", "Move '{StructVariableName}' Here"), Args)
681   Записывает в CurrentIconBrush значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK")
683 Иначе
685   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("CannotMoveVariableHere", "Cannot Move '{StructVariableName}' Here"), Args)
686   Записывает в CurrentIconBrush значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-1046252"></a>

## FUserDefinedStructureFieldDragDropOp::GetStructureDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 690 · function

```
const TWeakPtr<FUserDefinedStructureDetails> & FUserDefinedStructureFieldDragDropOp::GetStructureDetails() const
```

Границы Ctags · строки 690–693

```
692 Возвращает StructureDetails
```

<a id="sym-1046253"></a>

## FUserDefinedStructureFieldDragDropOp::GetFieldGuid

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 695 · function

```
const FGuid & FUserDefinedStructureFieldDragDropOp::GetFieldGuid() const
```

Границы Ctags · строки 695–698

```
697 Возвращает FieldGuid
```

<a id="sym-1046254"></a>

## FUserDefinedStructureFieldDragDropHandler::FUserDefinedStructureFieldDragDropHandler

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 713 · function

```
FUserDefinedStructureFieldDragDropHandler::FUserDefinedStructureFieldDragDropHandler(TWeakPtr<FUserDefinedStructureDetails> InStructureDetails,const FGuid & InFieldGuid)
```

AST · строки 713–717

```
714 Инициализирует — : StructureDetails(InStructureDetails) , FieldGuid(InFieldGuid)
716 Пустое тело функции.
```

<a id="sym-1046255"></a>

## FUserDefinedStructureFieldDragDropHandler::CreateDragDropOperation

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 719 · function

```
TSharedPtr<FDragDropOperation> FUserDefinedStructureFieldDragDropHandler::CreateDragDropOperation() const
```

AST · строки 719–724

```
721 Объявляет — TSharedPtr<FUserDefinedStructureFieldDragDropOp> DragOp = MakeShared<FUserDefinedStructureFieldDragDropOp>(StructureDetails, FieldGuid);
722 Вызывает DragOp->Init()
723 Возвращает DragOp
```

<a id="sym-1046256"></a>

## FUserDefinedStructureFieldDragDropHandler::CanAcceptDrop

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 726 · function

```
TOptional<EItemDropZone> FUserDefinedStructureFieldDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropSource,EItemDropZone DropZone) const
```

AST · строки 726–754

```
728 Объявляет — const TSharedPtr<FUserDefinedStructureFieldDragDropOp> DragOp = DragDropSource.GetOperationAs<FUserDefinedStructureFieldDragDropOp>();
729 Если (!DragOp.IsValid())
731   Возвращает TOptional<EItemDropZone>()
735 Объявляет — const TSharedPtr<FUserDefinedStructureDetails> OtherStructureDetailsSP = DragOp->GetStructureDetails().Pin();
736 Объявляет — const TSharedPtr<FUserDefinedStructureDetails> MyStructureDetailsSP = StructureDetails.Pin();
737 Если (!OtherStructureDetailsSP.IsValid() || !MyStructureDetailsSP.IsValid() || OtherStructureDetailsSP->GetUserDefinedStruct() != MyStructureDetailsSP->GetUserDefinedStruct())
739   Вызывает DragOp->SetValidTarget(false)
740   Возвращает TOptional<EItemDropZone>()
744 Объявляет — const EItemDropZone OverrideZone = (DropZone == EItemDropZone::BelowItem) ? EItemDropZone::BelowItem : EItemDropZone::AboveItem;
745 Объявляет — const FStructureEditorUtils::EMovePosition MovePosition = (OverrideZone == EItemDropZone::BelowItem) ? FStructureEditorUtils::PositionBelow : FStructureEditorUtils::PositionAbove;
746 Если (!FStructureEditorUtils::CanMoveVariable(MyStructureDetailsSP->GetUserDefinedStruct(), DragOp->GetFieldGuid(), FieldGuid, MovePosition))
748   Вызывает DragOp->SetValidTarget(false)
749   Возвращает TOptional<EItemDropZone>()
752 Вызывает DragOp->SetValidTarget(true)
753 Возвращает OverrideZone
```

<a id="sym-1046257"></a>

## FUserDefinedStructureFieldDragDropHandler::AcceptDrop

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 756 · function

```
bool FUserDefinedStructureFieldDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropSource,EItemDropZone DropZone) const
```

AST · строки 756–774

```
758 Объявляет — const TSharedPtr<FUserDefinedStructureFieldDragDropOp> DragOp = DragDropSource.GetOperationAs<FUserDefinedStructureFieldDragDropOp>();
759 Если (!DragOp.IsValid())
761   Возвращает false
765 Объявляет — const TSharedPtr<FUserDefinedStructureDetails> OtherStructureDetailsSP = DragOp->GetStructureDetails().Pin();
766 Объявляет — const TSharedPtr<FUserDefinedStructureDetails> MyStructureDetailsSP = StructureDetails.Pin();
767 Если (!OtherStructureDetailsSP.IsValid() || !MyStructureDetailsSP.IsValid() || OtherStructureDetailsSP->GetUserDefinedStruct() != MyStructureDetailsSP->GetUserDefinedStruct())
769   Возвращает false
772 Объявляет — const FStructureEditorUtils::EMovePosition MovePosition = (DropZone == EItemDropZone::BelowItem) ? FStructureEditorUtils::PositionBelow : FStructureEditorUtils::PositionAbove;
773 Возвращает FStructureEditorUtils::MoveVariable(MyStructureDetailsSP->GetUserDefinedStruct(), DragOp->GetFieldGuid(), FieldGuid, MovePosition)
```

<a id="sym-1046258"></a>

## FUserDefinedStructureFieldLayout::FUserDefinedStructureFieldLayout

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 788 · function

```
FUserDefinedStructureFieldLayout::FUserDefinedStructureFieldLayout(TWeakPtr<class FUserDefinedStructureDetails> InStructureDetails,TWeakPtr<class FUserDefinedStructureLayout> InStructureLayout,FGuid InFieldGuid)
```

AST · строки 788–792

```
789 Инициализирует — : StructureDetails(InStructureDetails) , StructureLayout(InStructureLayout) , FieldGuid(InFieldGuid)
792 Пустое тело функции.
```

<a id="sym-1046259"></a>

## FUserDefinedStructureFieldLayout::OnChanged

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 794 · function

```
void FUserDefinedStructureFieldLayout::OnChanged()
```

Передаёт управление OnRegenerateChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1046260"></a>

## FUserDefinedStructureFieldLayout::OnGetNameText

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 799 · function

```
FText FUserDefinedStructureFieldLayout::OnGetNameText() const
```

AST · строки 799–807

```
801 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
802 Если (StructureDetailsSP.IsValid())
804   Возвращает FText::FromString(FStructureEditorUtils::GetVariableFriendlyName(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid))
806 Возвращает FText::GetEmpty()
```

<a id="sym-1046261"></a>

## FUserDefinedStructureFieldLayout::OnNameTextCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 809 · function

```
void FUserDefinedStructureFieldLayout::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 809–817

```
811 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
812 Если (StructureDetailsSP.IsValid())
814   Объявляет — const FString NewNameStr = NewText.ToString();
815   Вызывает FStructureEditorUtils::RenameVariable(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, NewNameStr)
```

<a id="sym-1046262"></a>

## FUserDefinedStructureFieldLayout::OnGetPinInfo

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 819 · function

```
FEdGraphPinType FUserDefinedStructureFieldLayout::OnGetPinInfo() const
```

AST · строки 819–830

```
821 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
822 Если (StructureDetailsSP.IsValid())
824   Если (const FStructVariableDescription* FieldDesc = StructureDetailsSP->FindStructureFieldByGuid(FieldGuid))
826     Возвращает FieldDesc->ToPinType()
829 Возвращает FEdGraphPinType()
```

<a id="sym-1046263"></a>

## FUserDefinedStructureFieldLayout::PinInfoChanged

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 832 · function

```
void FUserDefinedStructureFieldLayout::PinInfoChanged(const FEdGraphPinType & PinType)
```

AST · строки 832–851

```
834 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
835 Если (StructureDetailsSP.IsValid())
837   Если (FStructureEditorUtils::ChangeVariableType(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, PinType))
839     Если (TSharedPtr<FUserDefinedStructureEditor> StructureEditorSP = StructureDetailsSP->GetStructureEditor().Pin())
841       Вызывает StructureEditorSP->SetInitialPinType(PinType)
844   Иначе
846     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("VariableTypeChange_FailureNotification", "Variable type change failed (the selected type may not be compatible with this struct). See log for details."));
847     Записывает в NotificationInfo.ExpireDuration значение 5.0f
848     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-1046264"></a>

## FUserDefinedStructureFieldLayout::OnPrePinInfoChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 853 · function

```
void FUserDefinedStructureFieldLayout::OnPrePinInfoChange(const FEdGraphPinType & PinType)
```

AST · строки 853–856

```
854 Пустое тело функции.
```

<a id="sym-1046265"></a>

## FUserDefinedStructureFieldLayout::OnRemovField

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 858 · function

```
void FUserDefinedStructureFieldLayout::OnRemovField()
```

AST · строки 858–865

```
860 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
861 Если (StructureDetailsSP.IsValid())
863   Вызывает FStructureEditorUtils::RemoveVariable(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid)
```

<a id="sym-1046266"></a>

## FUserDefinedStructureFieldLayout::IsRemoveButtonEnabled

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 867 · function

```
bool FUserDefinedStructureFieldLayout::IsRemoveButtonEnabled()
```

AST · строки 867–878

```
869 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
870 Если (StructureDetailsSP.IsValid())
872   Если (auto UDStruct = StructureDetailsSP->GetUserDefinedStruct())
874     Возвращает (FStructureEditorUtils::GetVarDesc(UDStruct).Num() > 1)
877 Возвращает false
```

<a id="sym-1046267"></a>

## FUserDefinedStructureFieldLayout::OnGetTooltipText

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 880 · function

```
FText FUserDefinedStructureFieldLayout::OnGetTooltipText() const
```

AST · строки 880–891

```
882 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
883 Если (StructureDetailsSP.IsValid())
885   Если (const FStructVariableDescription* FieldDesc = StructureDetailsSP->FindStructureFieldByGuid(FieldGuid))
887     Возвращает FText::FromString(FieldDesc->ToolTip)
890 Возвращает FText()
```

<a id="sym-1046268"></a>

## FUserDefinedStructureFieldLayout::OnTooltipCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 893 · function

```
void FUserDefinedStructureFieldLayout::OnTooltipCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 893–900

```
895 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
896 Если (StructureDetailsSP.IsValid())
898   Вызывает FStructureEditorUtils::ChangeVariableTooltip(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, NewText.ToString())
```

<a id="sym-1046269"></a>

## FUserDefinedStructureFieldLayout::OnGetEditableOnBPInstanceState

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 902 · function

```
ECheckBoxState FUserDefinedStructureFieldLayout::OnGetEditableOnBPInstanceState() const
```

AST · строки 902–913

```
904 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
905 Если (StructureDetailsSP.IsValid())
907   Если (const FStructVariableDescription* FieldDesc = StructureDetailsSP->FindStructureFieldByGuid(FieldGuid))
909     Возвращает !FieldDesc->bDontEditOnInstance ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
912 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1046270"></a>

## FUserDefinedStructureFieldLayout::OnEditableOnBPInstanceCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 915 · function

```
void FUserDefinedStructureFieldLayout::OnEditableOnBPInstanceCommitted(ECheckBoxState InNewState)
```

AST · строки 915–922

```
917 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
918 Если (StructureDetailsSP.IsValid())
920   Вызывает FStructureEditorUtils::ChangeEditableOnBPInstance(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, ECheckBoxState::Unchecked != InNewState)
```

<a id="sym-1046271"></a>

## FUserDefinedStructureFieldLayout::OnGetSaveGameState

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 924 · function

```
ECheckBoxState FUserDefinedStructureFieldLayout::OnGetSaveGameState() const
```

AST · строки 924–935

```
926 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
927 Если (StructureDetailsSP.IsValid())
929   Если (const FStructVariableDescription* FieldDesc = StructureDetailsSP->FindStructureFieldByGuid(FieldGuid))
931     Возвращает FieldDesc->bEnableSaveGame ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
934 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1046272"></a>

## FUserDefinedStructureFieldLayout::OnSaveGameCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 937 · function

```
void FUserDefinedStructureFieldLayout::OnSaveGameCommitted(ECheckBoxState InNewState)
```

AST · строки 937–944

```
939 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
940 Если (StructureDetailsSP.IsValid() && (ECheckBoxState::Undetermined != InNewState))
942   Вызывает FStructureEditorUtils::ChangeSaveGameEnabled(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, InNewState == ECheckBoxState::Checked)
```

<a id="sym-1046273"></a>

## FUserDefinedStructureFieldLayout::IsMultiLineTextOptionVisible

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 947 · function

```
EVisibility FUserDefinedStructureFieldLayout::IsMultiLineTextOptionVisible() const
```

AST · строки 947–955

```
949 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
950 Если (StructureDetailsSP.IsValid())
952   Возвращает FStructureEditorUtils::CanEnableMultiLineText(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid) ? EVisibility::Visible : EVisibility::Collapsed
954 Возвращает EVisibility::Collapsed
```

<a id="sym-1046274"></a>

## FUserDefinedStructureFieldLayout::OnGetMultiLineTextEnabled

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 957 · function

```
ECheckBoxState FUserDefinedStructureFieldLayout::OnGetMultiLineTextEnabled() const
```

AST · строки 957–965

```
959 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
960 Если (StructureDetailsSP.IsValid())
962   Возвращает FStructureEditorUtils::IsMultiLineTextEnabled(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
964 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1046275"></a>

## FUserDefinedStructureFieldLayout::OnMultiLineTextEnabledCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 967 · function

```
void FUserDefinedStructureFieldLayout::OnMultiLineTextEnabledCommitted(ECheckBoxState InNewState)
```

AST · строки 967–974

```
969 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
970 Если (StructureDetailsSP.IsValid() && (ECheckBoxState::Undetermined != InNewState))
972   Вызывает FStructureEditorUtils::ChangeMultiLineTextEnabled(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, ECheckBoxState::Checked == InNewState)
```

<a id="sym-1046276"></a>

## FUserDefinedStructureFieldLayout::Is3dWidgetOptionVisible

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 977 · function

```
EVisibility FUserDefinedStructureFieldLayout::Is3dWidgetOptionVisible() const
```

AST · строки 977–985

```
979 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
980 Если (StructureDetailsSP.IsValid())
982   Возвращает FStructureEditorUtils::CanEnable3dWidget(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid) ? EVisibility::Visible : EVisibility::Collapsed
984 Возвращает EVisibility::Collapsed
```

<a id="sym-1046277"></a>

## FUserDefinedStructureFieldLayout::OnGet3dWidgetEnabled

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 987 · function

```
ECheckBoxState FUserDefinedStructureFieldLayout::OnGet3dWidgetEnabled() const
```

AST · строки 987–995

```
989 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
990 Если (StructureDetailsSP.IsValid())
992   Возвращает FStructureEditorUtils::Is3dWidgetEnabled(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
994 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1046278"></a>

## FUserDefinedStructureFieldLayout::On3dWidgetEnabledCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 997 · function

```
void FUserDefinedStructureFieldLayout::On3dWidgetEnabledCommitted(ECheckBoxState InNewState)
```

AST · строки 997–1004

```
999 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
1000 Если (StructureDetailsSP.IsValid() && (ECheckBoxState::Undetermined != InNewState))
1002   Вызывает FStructureEditorUtils::Change3dWidgetEnabled(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, ECheckBoxState::Checked == InNewState)
```

<a id="sym-1046279"></a>

## FUserDefinedStructureFieldLayout::IsValueRangeOptionVisible

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1007 · function

```
EVisibility FUserDefinedStructureFieldLayout::IsValueRangeOptionVisible() const
```

AST · строки 1007–1016

```
1009 Если (const TSharedPtr<FUserDefinedStructureDetails> StructureDetailsSP = StructureDetails.Pin())
1011   Возвращает FStructureEditorUtils::CanEditValueRange(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid) ? EVisibility::Visible : EVisibility::Collapsed
1015 Возвращает EVisibility::Collapsed
```

<a id="sym-1046280"></a>

## FUserDefinedStructureFieldLayout::OnGetMetaData

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1019 · function

```
FText FUserDefinedStructureFieldLayout::OnGetMetaData(const FName Key) const
```

AST · строки 1019–1029

```
1021 Объявляет — const TSharedPtr<FUserDefinedStructureDetails> Details = StructureDetails.Pin();
1022 Если (!Details)
1024   Возвращает FText()
1027 Объявляет — const FString* Value = FStructureEditorUtils::GetMetaData(Details->GetUserDefinedStruct(), FieldGuid, Key);
1028 Возвращает Value ? FText::FromString(*Value) : FText()
```

<a id="sym-1046281"></a>

## FUserDefinedStructureFieldLayout::OnMetaDataCommitted

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1031 · function

```
void FUserDefinedStructureFieldLayout::OnMetaDataCommitted(const FText & NewText,ETextCommit::Type,const FName Key)
```

AST · строки 1031–1037

```
1033 Если (const TSharedPtr<FUserDefinedStructureDetails> StructureDetailsSP = StructureDetails.Pin())
1035   Вызывает FStructureEditorUtils::SetMetaData(StructureDetailsSP->GetUserDefinedStruct(), FieldGuid, Key, NewText.ToString())
```

<a id="sym-1046282"></a>

## FUserDefinedStructureFieldLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1040 · function

```
void FUserDefinedStructureFieldLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1040–1043

```
1042 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-1046283"></a>

## FUserDefinedStructureFieldLayout::GetErrorIconVisibility

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1045 · function

```
EVisibility FUserDefinedStructureFieldLayout::GetErrorIconVisibility()
```

AST · строки 1045–1058

```
1047 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
1048 Если (StructureDetailsSP.IsValid())
1050   Объявляет — auto FieldDesc = StructureDetailsSP->FindStructureFieldByGuid(FieldGuid);
1051   Если (FieldDesc && FieldDesc->bInvalidMember)
1053     Возвращает EVisibility::Visible
1057 Возвращает EVisibility::Collapsed
```

<a id="sym-1046284"></a>

## FUserDefinedStructureFieldLayout::GetFilteredVariableTypeTree

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1060 · function

```
void FUserDefinedStructureFieldLayout::GetFilteredVariableTypeTree(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> & TypeTree,ETypeTreeFilter TypeTreeFilter) const
```

AST · строки 1060–1068

```
1062 Объявляет — auto K2Schema = GetDefault<UEdGraphSchema_K2>();
1063 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
1064 Если (StructureDetailsSP.IsValid() && K2Schema)
1066   Вызывает K2Schema->GetVariableTypeTree(TypeTree, TypeTreeFilter)
```

<a id="sym-1046285"></a>

## FUserDefinedStructureFieldLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1070 · function

```
void FUserDefinedStructureFieldLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 1070–1141

```
1072 Объявляет — auto K2Schema = GetDefault<UEdGraphSchema_K2>();
1074 Объявляет — TSharedPtr<SImage> ErrorIcon;
1076 Объявляет — const float ValueContentWidth = 200.0f;
1078 Вызывает NodeRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(ErrorIcon, SImage) .Image(FAppStyle::Get().GetBrush("Icons.Error") ) .ToolTipText(LOCTEXT("MemberVariableErrorToolTip", "Member variable is invalid")) ] +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text( this, &FUserDefinedStructureFieldLayout::OnGetNameText ) .OnTextCommitted( this, &FUserDefinedStructureFieldLayout::OnNameTextCommitted ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] .ValueContent() .MaxDesiredWidth(ValueContentWidth) .MinDesiredWidth(ValueContentWidth) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateSP(this, &FUserDefinedStructureFieldLayout::GetFilteredVariableTypeTree)) .TargetPinType(this, &FUserDefinedStructureFieldLayout::OnGetPinInfo) .OnPinTypePreChanged(this, &FUserDefinedStructureFieldLayout::OnPrePinInfoChange) .OnPinTypeChanged(this, &FUserDefinedStructureFieldLayout::PinInfoChanged) .Schema(K2Schema) .TypeTreeFilter(ETypeTreeFilter::None) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateSP(this, &FUserDefinedStructureFieldLayout::OnRemovField), LOCTEXT("RemoveVariable", "Remove member variable"), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FUserDefinedStructureFieldLayout::IsRemoveButtonEnabled))) ] ] .DragDropHandler(MakeShared<FUserDefinedStructureFieldDragDropHandler>(StructureDetails, FieldGuid))
1134 Если (ErrorIcon.IsValid())
1136   Вызывает ErrorIcon->SetVisibility( TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateSP( this, &FUserDefinedStructureFieldLayout::GetErrorIconVisibility)))
```

<a id="sym-1046286"></a>

## FUserDefinedStructureFieldLayout::GenerateChildContent

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1143 · function

```
void FUserDefinedStructureFieldLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1143–1292

```
1145 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Tooltip", "Tooltip")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Tooltip", "Tooltip")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FUserDefinedStructureFieldLayout::OnGetTooltipText) .OnTextCommitted(this, &FUserDefinedStructureFieldLayout::OnTooltipCommitted) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1160 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("EditableOnInstance", "EditableOnInstance")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Editable", "Editable")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EditableOnBPInstance", "Variable can be edited on an instance of a Blueprint.")) .OnCheckStateChanged(this, &FUserDefinedStructureFieldLayout::OnEditableOnBPInstanceCommitted) .IsChecked(this, &FUserDefinedStructureFieldLayout::OnGetEditableOnBPInstanceState) ]
1175 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("SaveGame", "Save Game")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SaveGameText", "Save Game")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("SaveGame_Tooltip", "Should variable be serialized for saved games")) .OnCheckStateChanged(this, &FUserDefinedStructureFieldLayout::OnSaveGameCommitted) .IsChecked(this, &FUserDefinedStructureFieldLayout::OnGetSaveGameState) ]
1190 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("MultiLineText", "Multi-line Text")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("MultiLineText", "Multi-line Text")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("MultiLineTextToolTip", "Should this property allow multiple lines of text to be entered?")) .OnCheckStateChanged(this, &FUserDefinedStructureFieldLayout::OnMultiLineTextEnabledCommitted) .IsChecked(this, &FUserDefinedStructureFieldLayout::OnGetMultiLineTextEnabled) ] .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FUserDefinedStructureFieldLayout::IsMultiLineTextOptionVisible)))
1206 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("3dWidget", "3D Widget")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("3dWidget", "3D Widget")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FUserDefinedStructureFieldLayout::On3dWidgetEnabledCommitted) .IsChecked(this, &FUserDefinedStructureFieldLayout::OnGet3dWidgetEnabled) ] .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FUserDefinedStructureFieldLayout::Is3dWidgetOptionVisible)))
1221 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("ClampRange", "Value Range")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ValueRangeLabel", "Value Range")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .OnTextCommitted(this, &FUserDefinedStructureFieldLayout::OnMetaDataCommitted, FStructVariableMetaData::ClampMin) .Text(this, &FUserDefinedStructureFieldLayout::OnGetMetaData, FStructVariableMetaData::ClampMin) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Min .. Max Separator", " .. ")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .OnTextCommitted(this, &FUserDefinedStructureFieldLayout::OnMetaDataCommitted, FStructVariableMetaData::ClampMax) .Text(this, &FUserDefinedStructureFieldLayout::OnGetMetaData, FStructVariableMetaData::ClampMax) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FUserDefinedStructureFieldLayout::IsValueRangeOptionVisible)))
1257 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("UIRange", "Slider Range")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SliderRangeLabel", "Slider Range")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .OnTextCommitted(this, &FUserDefinedStructureFieldLayout::OnMetaDataCommitted, FStructVariableMetaData::UIMin) .Text(this, &FUserDefinedStructureFieldLayout::OnGetMetaData, FStructVariableMetaData::UIMin) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Min .. Max Separator", " .. ")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .OnTextCommitted(this, &FUserDefinedStructureFieldLayout::OnMetaDataCommitted, FStructVariableMetaData::UIMax) .Text(this, &FUserDefinedStructureFieldLayout::OnGetMetaData, FStructVariableMetaData::UIMax) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FUserDefinedStructureFieldLayout::IsValueRangeOptionVisible)))
```

<a id="sym-1046287"></a>

## FUserDefinedStructureFieldLayout::Tick

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1294 · function

```
void FUserDefinedStructureFieldLayout::Tick(float DeltaTime)
```

AST · строки 1294–1294

```
1294 Пустое тело функции.
```

<a id="sym-1046288"></a>

## FUserDefinedStructureFieldLayout::RequiresTick

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1295 · function

```
bool FUserDefinedStructureFieldLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1295–1295

```
1295 Возвращает false
```

<a id="sym-1046289"></a>

## FUserDefinedStructureFieldLayout::GetName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1296 · function

```
FName FUserDefinedStructureFieldLayout::GetName() const
```

AST · строки 1296–1296

```
1296 Возвращает FName(*FieldGuid.ToString())
```

<a id="sym-1046290"></a>

## FUserDefinedStructureFieldLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1297 · function

```
bool FUserDefinedStructureFieldLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1297–1297

```
1297 Возвращает true
```

<a id="sym-1046291"></a>

## FUserDefinedStructureLayout::GenerateChildContent

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1311 · function

```
void FUserDefinedStructureLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1311–1343

```
1313 Операция — ChildrenBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Tooltip", "Tooltip")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(400.0f) [ SNew(SEditableTextBox) .Text(this, &FUserDefinedStructureLayout::OnGetTooltipText) .OnTextCommitted(this, &FUserDefinedStructureLayout::OnTooltipCommitted) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1329 Объявляет — auto StructureDetailsSP = StructureDetails.Pin();
1330 Если (StructureDetailsSP.IsValid())
1332   Если (auto Struct = StructureDetailsSP->GetUserDefinedStruct())
1334     Объявляет — auto& VarDescArrayRef = FStructureEditorUtils::GetVarDesc(Struct);
1335     Цикл — for (int32 Index = 0; Index < VarDescArrayRef.Num(); ++Index)
1337       Объявляет — auto& VarDesc = VarDescArrayRef[Index];
1338       Объявляет — TSharedRef<class FUserDefinedStructureFieldLayout> VarLayout = MakeShareable(new FUserDefinedStructureFieldLayout(StructureDetails, SharedThis(this), VarDesc.VarGuid));
1339       Вызывает ChildrenBuilder.AddCustomBuilder(VarLayout)
```

<a id="sym-1046292"></a>

## FUserDefinedStructureDetails::CustomizeDetails

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1349 · function

```
void FUserDefinedStructureDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1349–1362

```
1351 Объявляет — const TArray<TWeakObjectPtr<UObject>>& Objects = DetailLayout.GetSelectedObjects();
1352 Вызывает check(Objects.Num() > 0)
1354 Если (Objects.Num() == 1)
1356   Записывает в UserDefinedStruct значение CastChecked<UUserDefinedStruct>(Objects[0].Get())
1358   Объявляет — IDetailCategoryBuilder& StructureCategory = DetailLayout.EditCategory("Structure", LOCTEXT("StructureCategory", "Structure"));
1359   Записывает в Layout значение MakeShareable(new FUserDefinedStructureLayout(SharedThis(this)))
1360   Вызывает StructureCategory.AddCustomBuilder(Layout.ToSharedRef())
```

<a id="sym-1046293"></a>

## FUserDefinedStructureDetails::PostChange

Source/Editor/Kismet/Private/UserDefinedStructureEditor.cpp, строка 1365 · function

```
void FUserDefinedStructureDetails::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 1365–1374

```
1367 Если (Struct && (GetUserDefinedStruct() == Struct))
1369   Если (Layout.IsValid())
1371     Вызывает Layout->OnChanged()
```

<a id="sym-1046294"></a>

## FUserDefinedStructureEditor::InitEditor

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 43 · prototype

```
void FUserDefinedStructureEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UUserDefinedStruct * EnumToEdit)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046222)

Комментарий исходника

```
Edits the specified enum

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	EnumToEdit				The user defined enum to edit
```

<a id="sym-1046295"></a>

## FUserDefinedStructureEditor::SetInitialPinType

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 46 · prototype

```
void FUserDefinedStructureEditor::SetInitialPinType(FEdGraphPinType PinType)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046223)

Комментарий исходника

```
Sets the pin type for new struct members added via the Add Variable toolbar button
```

<a id="sym-1046296"></a>

## FUserDefinedStructureEditor::~FUserDefinedStructureEditor

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 49 · prototype

```
FUserDefinedStructureEditor::~FUserDefinedStructureEditor()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046224)

Комментарий исходника

```
Destructor
```

<a id="sym-1046297"></a>

## FUserDefinedStructureEditor::GetToolkitFName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 52 · prototype

```
FName FUserDefinedStructureEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046225)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1046298"></a>

## FUserDefinedStructureEditor::GetBaseToolkitName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 53 · prototype

```
FText FUserDefinedStructureEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046226)

<a id="sym-1046299"></a>

## FUserDefinedStructureEditor::GetToolkitName

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 54 · prototype

```
FText FUserDefinedStructureEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046227)

<a id="sym-1046300"></a>

## FUserDefinedStructureEditor::GetToolkitToolTipText

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 55 · prototype

```
FText FUserDefinedStructureEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046228)

<a id="sym-1046301"></a>

## FUserDefinedStructureEditor::GetWorldCentricTabPrefix

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 56 · prototype

```
FString FUserDefinedStructureEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046229)

<a id="sym-1046302"></a>

## FUserDefinedStructureEditor::GetWorldCentricTabColorScale

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 57 · prototype

```
FLinearColor FUserDefinedStructureEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046230)

<a id="sym-1046303"></a>

## FUserDefinedStructureEditor::RegisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 59 · prototype

```
void FUserDefinedStructureEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046220)

<a id="sym-1046304"></a>

## FUserDefinedStructureEditor::UnregisterTabSpawners

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 60 · prototype

```
void FUserDefinedStructureEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046221)

<a id="sym-1046305"></a>

## FUserDefinedStructureEditor::SpawnStructureTab

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 63 · prototype

```
TSharedRef<SDockTab> FUserDefinedStructureEditor::SpawnStructureTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046231)

<a id="sym-1046306"></a>

## FUserDefinedStructureEditor::SpawnStructureDefaultValuesTab

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 64 · prototype

```
TSharedRef<SDockTab> FUserDefinedStructureEditor::SpawnStructureDefaultValuesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046232)

<a id="sym-1046307"></a>

## FUserDefinedStructureEditor::FillToolbar

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 67 · prototype

```
void FUserDefinedStructureEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1047.md#sym-1046233)

<a id="sym-1046308"></a>

## FUserDefinedStructureEditor::OnAddNewField

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 70 · prototype

```
FReply FUserDefinedStructureEditor::OnAddNewField()
```

[Разбор связанной реализации](symbols-1047.md#sym-1046234)

Комментарий исходника

```
Handles adding a new member variable from the toolbar button
```

<a id="sym-1046309"></a>

## FUserDefinedStructureEditor::OnGetStructureStatus

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 73 · prototype

```
const FSlateBrush * FUserDefinedStructureEditor::OnGetStructureStatus() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046235)

Комментарий исходника

```
Returns the overlay image to indicate the compile status
```

<a id="sym-1046310"></a>

## FUserDefinedStructureEditor::OnGetStatusTooltip

Source/Editor/Kismet/Private/UserDefinedStructureEditor.h, строка 76 · prototype

```
FText FUserDefinedStructureEditor::OnGetStatusTooltip() const
```

[Разбор связанной реализации](symbols-1047.md#sym-1046236)

Комментарий исходника

```
Returns the tooltip describing the compile status
```

<a id="sym-1046311"></a>

## FKismetVariableDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 36 · prototype

```
FKismetVariableDragDropAction::DRAG_DROP_OPERATOR_TYPE(FKismetVariableDragDropAction,FMyBlueprintItemDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1046312"></a>

## FKismetVariableDragDropAction::DroppedOnPin

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 40 · prototype

```
UE_API FReply FKismetVariableDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041736)

<a id="sym-1046313"></a>

## FKismetVariableDragDropAction::DroppedOnNode

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 41 · prototype

```
UE_API FReply FKismetVariableDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041737)

<a id="sym-1046314"></a>

## FKismetVariableDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 42 · prototype

```
UE_API FReply FKismetVariableDragDropAction::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041741)

<a id="sym-1046315"></a>

## FKismetVariableDragDropAction::New

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 45 · function

```
TSharedRef<FKismetVariableDragDropAction> FKismetVariableDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InAction,FName InVariableName,UStruct * InVariableSource,FNodeCreationAnalytic AnalyticCallback)
```

AST · строки 45–54

```
47 Объявляет — TSharedRef<FKismetVariableDragDropAction> Operation = MakeShareable(new FKismetVariableDragDropAction);
48 Записывает в Operation->VariableName значение InVariableName
49 Записывает в Operation->VariableSource значение InVariableSource
50 Записывает в Operation->AnalyticCallback значение AnalyticCallback
51 Записывает в Operation->SourceAction значение InAction
52 Вызывает Operation->Construct()
53 Возвращает Operation
```

<a id="sym-1046316"></a>

## FKismetVariableDragDropAction::GetVariableProperty

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 56 · function

```
FProperty * FKismetVariableDragDropAction::GetVariableProperty()
```

AST · строки 56–63

```
58 Если (VariableSource.IsValid() && VariableName != NAME_None)
60   Возвращает FindFProperty<FProperty>(VariableSource.Get(), VariableName)
62 Возвращает nullptr
```

<a id="sym-1046317"></a>

## FKismetVariableDragDropAction::FKismetVariableDragDropAction

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 67 · prototype

```
UE_API FKismetVariableDragDropAction::FKismetVariableDragDropAction()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041730)

Комментарий исходника

```
Construct a FKismetVariableDragDropAction
```

<a id="sym-1046318"></a>

## FKismetVariableDragDropAction::GetDefaultStatusSymbol

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 79 · prototype

```
UE_API void FKismetVariableDragDropAction::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041735)

Комментарий исходника

```
FGraphSchemaActionDragDropAction interface
```

<a id="sym-1046319"></a>

## FKismetVariableDragDropAction::GetSourceBlueprint

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 83 · prototype

```
UE_API UBlueprint * FKismetVariableDragDropAction::GetSourceBlueprint() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041731)

Комментарий исходника

```
FMyBlueprintItemDragDropAction interface
```

<a id="sym-1046320"></a>

## FKismetVariableDragDropAction::MakeGetter

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 87 · prototype

```
UE_API void FKismetVariableDragDropAction::MakeGetter(FNodeConstructionParams InParams)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041738)

Комментарий исходника

```
Called when user selects to create a Getter for the variable
```

<a id="sym-1046321"></a>

## FKismetVariableDragDropAction::MakeSetter

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 89 · prototype

```
UE_API void FKismetVariableDragDropAction::MakeSetter(FNodeConstructionParams InParams)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041739)

Комментарий исходника

```
Called when user selects to create a Setter for the variable
```

<a id="sym-1046322"></a>

## FKismetVariableDragDropAction::CanExecuteMakeSetter

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 91 · prototype

```
UE_API bool FKismetVariableDragDropAction::CanExecuteMakeSetter(FNodeConstructionParams InParams,FProperty * InVariableProperty)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041740)

Комментарий исходника

```
Called too check if we can execute a setter on a given property
```

<a id="sym-1046323"></a>

## FKismetVariableDragDropAction::GetLinksThatWillBreak

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 100 · prototype

```
UE_API void FKismetVariableDragDropAction::GetLinksThatWillBreak(UEdGraphNode * Node,FProperty * NewVariableProperty,TArray<class UEdGraphPin * > & OutBroken)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041732)

Комментарий исходника

```
Test new variable type against existing links for node and get any links that will break

@param	Node						The node with existing links
@param	NewVariableProperty			the property for the new variable type 
@param	OutBroken						All of the links which are NOT compatible with the new type
```

<a id="sym-1046324"></a>

## FKismetVariableDragDropAction::WillBreakLinks

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 103 · function

```
bool FKismetVariableDragDropAction::WillBreakLinks(UEdGraphNode * Node,FProperty * NewVariableProperty)
```

AST · строки 103–108

```
105 Объявляет — TArray<class UEdGraphPin*> BadLinks;
106 Вызывает GetLinksThatWillBreak(Node,NewVariableProperty,BadLinks)
107 Возвращает BadLinks.Num() > 0
```

<a id="sym-1046325"></a>

## FKismetVariableDragDropAction::CanVariableBeDropped

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 116 · prototype

```
UE_API bool FKismetVariableDragDropAction::CanVariableBeDropped(const FProperty * InVariableProperty,const UEdGraph & InGraph) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041742)

Комментарий исходника

```
Checks if the property can be dropped in a graph

@param InVariableProperty		The variable property to check with
@param InGraph					The graph to check against placing the variable
```

<a id="sym-1046326"></a>

## FKismetVariableDragDropAction::GetLocalVariableScope

Source/Editor/Kismet/Public/BPVariableDragDropAction.h, строка 120 · prototype

```
UE_API UStruct * FKismetVariableDragDropAction::GetLocalVariableScope() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041743)

Комментарий исходника

```
Returns the local variable's scope, if any
```

<a id="sym-1046327"></a>

## FBlueprintActionMenuBuilder::FBlueprintActionMenuBuilder

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 70 · prototype

```
UE_API FBlueprintActionMenuBuilder::FBlueprintActionMenuBuilder(EConfigFlags Flags=EConfigFlags::DefaultConfig)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041911)

Комментарий исходника

```
Default constructor.

@param Flags	- Optional configuration flags.
```

<a id="sym-1046328"></a>

## FBlueprintActionMenuBuilder::Empty

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 73 · prototype

```
UE_API void FBlueprintActionMenuBuilder::Empty()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041912)

Комментарий исходника

```
FGraphActionListBuilderBase interface
```

<a id="sym-1046329"></a>

## FBlueprintActionMenuBuilder::AddMenuSection

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 88 · prototype

```
UE_API void FBlueprintActionMenuBuilder::AddMenuSection(FBlueprintActionFilter const & Filter,FText const & Heading=FText::GetEmpty (),int32 MenuOrder=0,uint32 const Flags=0)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041913)

Комментарий исходника

```
Some action menus require multiple sections. One option is to create 
multiple FBlueprintActionMenuBuilders and append them together, but that
can be unperformant (each builder will run through the entire database
separately)... This method provides an alternative, where you can specify
a separate filter/heading/ordering for a sub-section of the menu.

@param  Filter	 The filter you want applied to this section of the menu.
@param  Heading	 The root category for this section of the menu (can be left blank).
@param  MenuOrder The sort order to assign this section of the menu (higher numbers come first).
@param  Flags	 Set of ESectionFlags to customize this menu section.
```

<a id="sym-1046330"></a>

## FBlueprintActionMenuBuilder::RebuildActionList

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 95 · prototype

```
UE_API void FBlueprintActionMenuBuilder::RebuildActionList()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041914)

Комментарий исходника

```
Regenerates the entire menu list from the cached menu sections. Filters 
and adds action items from the blueprint action database (as defined by 
the MenuSections list).
```

<a id="sym-1046331"></a>

## FBlueprintActionMenuBuilder::GetNumPendingActions

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 98 · prototype

```
UE_API int32 FBlueprintActionMenuBuilder::GetNumPendingActions() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041916)

Комментарий исходника

```
Returns the current number of actions that are still pending
```

<a id="sym-1046332"></a>

## FBlueprintActionMenuBuilder::ProcessPendingActions

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 101 · prototype

```
UE_API bool FBlueprintActionMenuBuilder::ProcessPendingActions()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041918)

Комментарий исходника

```
Processes any actions that may be added asynchronously or across multiple frames. Returns true if one or more actions were added into the list.
```

<a id="sym-1046333"></a>

## FBlueprintActionMenuBuilder::GetPendingActionsProgress

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 104 · prototype

```
UE_API float FBlueprintActionMenuBuilder::GetPendingActionsProgress() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041917)

Комментарий исходника

```
Returns the normalized completion state when processing pending actions (e.g. for a status indicator)
```

<a id="sym-1046334"></a>

## FBlueprintActionMenuBuilder::MakeMenuItems

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 108 · prototype

```
UE_API void FBlueprintActionMenuBuilder::MakeMenuItems(FBlueprintActionInfo & InAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041915)

Комментарий исходника

```
Adds menu items for the given database action.
```

<a id="sym-1046335"></a>

## FBlueprintActionMenuBuilder::BuildCompleted

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 111 · prototype

```
UE_API void FBlueprintActionMenuBuilder::BuildCompleted()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041919)

Комментарий исходника

```
Called when all menu items have been constructed.
```

<a id="sym-1046336"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Kismet/Public/BlueprintActionMenuBuilder.h, строка 131 · prototype

```
ENUM_CLASS_FLAGS(FBlueprintActionMenuBuilder::EConfigFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1046337"></a>

## FBlueprintActionMenuItem::GENERATED_USTRUCT_BODY

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 41 · prototype

```
FBlueprintActionMenuItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1046338"></a>

## FBlueprintActionMenuItem::StaticGetTypeId

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 42 · function

```
FName FBlueprintActionMenuItem::StaticGetTypeId()
```

AST · строки 42–42

```
42 Объявляет — static FName const TypeId("FBlueprintActionMenuItem");
42 Возвращает TypeId
```

<a id="sym-1046339"></a>

## FBlueprintActionMenuItem::FBlueprintActionMenuItem

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 46 · function

```
FBlueprintActionMenuItem::FBlueprintActionMenuItem(UBlueprintNodeSpawner const * NodeSpawner=nullptr)
```

AST · строки 46–46

```
46 Инициализирует — : Action(NodeSpawner), IconTint(FLinearColor::White), IconBrush(nullptr)
46 Пустое тело функции.
```

<a id="sym-1046340"></a>

## FBlueprintActionMenuItem::FBlueprintActionMenuItem

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 47 · prototype

```
UE_API FBlueprintActionMenuItem::FBlueprintActionMenuItem(UBlueprintNodeSpawner const * NodeSpawner,FBlueprintActionUiSpec const & UiDef,IBlueprintNodeBinder::FBindingSet const & Bindings=IBlueprintNodeBinder::FBindingSet (),FText InNodeCategory=FText (),int32 InGrouping=0)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041930)

<a id="sym-1046341"></a>

## FBlueprintActionMenuItem::GetTypeId

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 50 · function

```
FName FBlueprintActionMenuItem::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает StaticGetTypeId()
```

<a id="sym-1046342"></a>

## FBlueprintActionMenuItem::PerformAction

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 52 · prototype

```
UE_API UEdGraphNode * FBlueprintActionMenuItem::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041931)

<a id="sym-1046343"></a>

## FBlueprintActionMenuItem::PerformAction

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 53 · prototype

```
UE_API UEdGraphNode * FBlueprintActionMenuItem::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041932)

<a id="sym-1046344"></a>

## FBlueprintActionMenuItem::AddReferencedObjects

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 54 · prototype

```
UE_API void FBlueprintActionMenuItem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041933)

<a id="sym-1046345"></a>

## FBlueprintActionMenuItem::GetRawAction

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 58 · prototype

```
UE_API UBlueprintNodeSpawner const * FBlueprintActionMenuItem::GetRawAction() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041938)

Комментарий исходника

```
@return
```

<a id="sym-1046346"></a>

## FBlueprintActionMenuItem::AppendBindings

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 60 · prototype

```
UE_API void FBlueprintActionMenuItem::AppendBindings(const FBlueprintActionContext & Context,IBlueprintNodeBinder::FBindingSet const & BindingSet)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041934)

<a id="sym-1046347"></a>

## FBlueprintActionMenuItem::GetMenuIcon

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 69 · prototype

```
UE_API FSlateBrush const * FBlueprintActionMenuItem::GetMenuIcon(FSlateColor & ColorOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041935)

Комментарий исходника

```
Retrieves the icon brush for this menu entry (to be displayed alongside
in the menu).

@param  ColorOut	An output parameter that's filled in with the color to tint the brush with.
@return An slate brush to be used for this menu item in the action menu.
```

<a id="sym-1046348"></a>

## FBlueprintActionMenuItem::FDocExcerptRef::IsValid

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 74 · prototype

```
UE_API bool FBlueprintActionMenuItem::FDocExcerptRef::IsValid() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041937)

<a id="sym-1046349"></a>

## FBlueprintActionMenuItem::GetDocumentationExcerpt

Source/Editor/Kismet/Public/BlueprintActionMenuItem.h, строка 80 · prototype

```
UE_API const FDocExcerptRef & FBlueprintActionMenuItem::GetDocumentationExcerpt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1046350"></a>

## FBlueprintActionMenuUtils::MakePaletteMenu

Source/Editor/Kismet/Public/BlueprintActionMenuUtils.h, строка 49 · prototype

```
void FBlueprintActionMenuUtils::MakePaletteMenu(FBlueprintActionContext const & Context,UClass * FilterClass,FBlueprintActionMenuBuilder & MenuOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041962)

Комментарий исходника

```
A centralized utility function for constructing blueprint palette menus.
Rolls the supplied Context and FilterClass into a filter that's used to
construct the palette.

@param  Context		Contains the blueprint that the palette is for.
@param  FilterClass	If not null, then this specifies the class whose members we want listed (and nothing else).
@param  MenuOut		The structure that will be populated with palette menu items.
```

<a id="sym-1046351"></a>

## FBlueprintActionMenuUtils::MakeContextMenu

Source/Editor/Kismet/Public/BlueprintActionMenuUtils.h, строка 61 · prototype

```
void FBlueprintActionMenuUtils::MakeContextMenu(FBlueprintActionContext const & Context,bool bIsContextSensitive,uint32 ClassTargetMask,FBlueprintActionMenuBuilder & MenuOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041963)

Комментарий исходника

```
A centralized utility function for constructing blueprint context menus.
Rolls the supplied Context and SelectedProperties into a series of 
filters that're used to construct the menu.

@param  Context				Contains the blueprint/graph/pin that the menu is for.
@param  bIsContextSensitive	
@param  ClassTargetMask		
@param  MenuOut				The structure that will be populated with context menu items.
```

<a id="sym-1046352"></a>

## FBlueprintActionMenuUtils::MakeFavoritesMenu

Source/Editor/Kismet/Public/BlueprintActionMenuUtils.h, строка 71 · prototype

```
void FBlueprintActionMenuUtils::MakeFavoritesMenu(FBlueprintActionContext const & Context,FBlueprintActionMenuBuilder & MenuOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041964)

Комментарий исходника

```
A centralized utility function for constructing the blueprint favorites
menu. Takes the palette menu building code and folds in an additional 
"IsFavorited" filter check.

@param  Context	Contains the blueprint that the palette is for.
@param  MenuOut	The structure that will be populated with favorite menu items.
```

<a id="sym-1046353"></a>

## FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction

Source/Editor/Kismet/Public/BlueprintActionMenuUtils.h, строка 81 · prototype

```
const UK2Node * FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(const FEdGraphSchemaAction & PaletteAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041966)

Комментарий исходника

```
A number of different palette actions hold onto node-templates in different 
ways. This handles most of those cases and looks to extract said node- 
template from the specified action.

@param  PaletteAction	The action you want a node-template for.
@return A pointer to the extracted node (NULL if the action doesn't have one, or we don't support the specific action type yet)
```

<a id="sym-1046354"></a>

## FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction

Source/Editor/Kismet/Public/BlueprintActionMenuUtils.h, строка 82 · prototype

```
const UK2Node * FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(const TSharedPtr<FEdGraphSchemaAction> & PaletteAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041965)

<a id="sym-1046355"></a>

## IBlueprintAssetHandler::~IBlueprintAssetHandler

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 24 · prototype

```
IBlueprintAssetHandler::~IBlueprintAssetHandler()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1046356"></a>

## IBlueprintAssetHandler::RetrieveBlueprint

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 32 · prototype

```
UBlueprint * IBlueprintAssetHandler::RetrieveBlueprint(UObject * InAsset) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046357"></a>

## IBlueprintAssetHandler::AssetContainsBlueprint

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 41 · prototype

```
bool IBlueprintAssetHandler::AssetContainsBlueprint(const FAssetData & InAssetData) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046358"></a>

## FBlueprintAssetHandler::Get

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 55 · prototype

```
FBlueprintAssetHandler & FBlueprintAssetHandler::Get()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041972)

Комментарий исходника

```
Retrieve the singleton instance of this class
```

<a id="sym-1046359"></a>

## FBlueprintAssetHandler::GetRegisteredClassNames

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 61 · function

```
TArrayView<const FTopLevelAssetPath> FBlueprintAssetHandler::GetRegisteredClassNames() const
```

AST · строки 61–64

```
63 Возвращает ClassNames
```

<a id="sym-1046360"></a>

## FBlueprintAssetHandler::RegisterHandler

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 74 · function

```
void FBlueprintAssetHandler::RegisterHandler(FTopLevelAssetPath ClassPathName)
```

AST · строки 74–77

```
76 Вызывает RegisterHandler(ClassPathName, MakeUnique<HandlerType>())
```

<a id="sym-1046361"></a>

## FBlueprintAssetHandler::RegisterHandler

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 87 · prototype

```
void FBlueprintAssetHandler::RegisterHandler(FTopLevelAssetPath ClassPathName,TUniquePtr<IBlueprintAssetHandler> && InHandler)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041973)

Комментарий исходника

```
Register an asset for the specified class name
@note: Any assets whose class is a child of the specified class will use this handler (unless there is a more specific handler registered)

@param ClassPathName  The path name of the class this handler relates to.
@param InHandler      The implementation of the handler to use
```

<a id="sym-1046362"></a>

## FBlueprintAssetHandler::FindHandler

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 96 · prototype

```
const IBlueprintAssetHandler * FBlueprintAssetHandler::FindHandler(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041974)

Комментарий исходника

```
Find a handler that applies to the specified class

@param InClass        The class to find a handler for
@return A valid asset handler, or nullptr if none exists for this class
```

<a id="sym-1046363"></a>

## FBlueprintAssetHandler::FBlueprintAssetHandler

Source/Editor/Kismet/Public/BlueprintAssetHandler.h, строка 102 · prototype

```
FBlueprintAssetHandler::FBlueprintAssetHandler()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041971)

Комментарий исходника

```
Private constructor - use singleton accessor (::Get)
```

<a id="sym-1046364"></a>

## FBPCompileRequest::FBPCompileRequest

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 25 · prototype

```
FBPCompileRequest::FBPCompileRequest(UBlueprint * InBPToCompile,EBlueprintCompileOptions InCompileOptions,FCompilerResultsLog * InClientResultsLog)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042106)

<a id="sym-1046365"></a>

## FBlueprintCompilationManager::Initialize

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 40 · prototype

```
UE_API void FBlueprintCompilationManager::Initialize()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042107)

<a id="sym-1046366"></a>

## FBlueprintCompilationManager::Shutdown

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 41 · prototype

```
UE_API void FBlueprintCompilationManager::Shutdown()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042108)

<a id="sym-1046367"></a>

## FBlueprintCompilationManager::FlushCompilationQueue

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 50 · prototype

```
UE_API void FBlueprintCompilationManager::FlushCompilationQueue(FUObjectSerializeContext * InLoadContext)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042109)

Комментарий исходника

```
Compiles all blueprints that have been placed in the compilation queue. 
ObjLoaded is a list of objects that need to be PostLoaded by the linker,
when changing CDOs we will replace objects in this list. It is not a list
of objects the compilation manager has loaded. The compilation manager
will not load data while processing the compilation queue)
```

<a id="sym-1046368"></a>

## FBlueprintCompilationManager::FlushCompilationQueueAndReinstance

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 55 · prototype

```
UE_API void FBlueprintCompilationManager::FlushCompilationQueueAndReinstance(const bool bFindAndReplaceCDOReferences=false)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042110)

Комментарий исходника

```
Flushes the compilation queue and finishes reinstancing
```

<a id="sym-1046369"></a>

## FBlueprintCompilationManager::CompileSynchronously

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 62 · prototype

```
UE_API void FBlueprintCompilationManager::CompileSynchronously(const FBPCompileRequest & Request)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042111)

Комментарий исходника

```
Immediately compiles the blueprint, no expectation that related blueprints be subsequently compiled.
It will be significantly more efficient to queue blueprints and then flush the compilation queue
if there are several blueprints that require compilation (e.g. typical case on PIE):
```

<a id="sym-1046370"></a>

## FBlueprintCompilationManager::NotifyBlueprintLoaded

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 67 · prototype

```
UE_API void FBlueprintCompilationManager::NotifyBlueprintLoaded(UBlueprint * BPLoaded)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042112)

Комментарий исходника

```
Adds a newly loaded blueprint to the compilation queue
```

<a id="sym-1046371"></a>

## FBlueprintCompilationManager::QueueForCompilation

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 72 · prototype

```
UE_API void FBlueprintCompilationManager::QueueForCompilation(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042113)

Комментарий исходника

```
Adds a blueprint to the compilation queue - useful for batch compilation
```

<a id="sym-1046372"></a>

## FBlueprintCompilationManager::IsGeneratedClassLayoutReady

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 75 · prototype

```
UE_API bool FBlueprintCompilationManager::IsGeneratedClassLayoutReady()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042114)

Комментарий исходника

```
Returns true when UBlueprint::GeneratedClass members are up to date
```

<a id="sym-1046373"></a>

## FBlueprintCompilationManager::GetDefaultValue

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 82 · prototype

```
UE_API bool FBlueprintCompilationManager::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042115)

Комментарий исходника

```
Returns the Default Value associated with ForClass::Property, if ForClass is currently 
being compiled this function can look at the old version of the CDO and read the default
value from there
```

<a id="sym-1046374"></a>

## FBlueprintCompilationManager::ReparentHierarchies

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 89 · prototype

```
UE_API void FBlueprintCompilationManager::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042116)

Комментарий исходника

```
Safely reparents all child classes of every Key in OldClassToNewClass to the class in 
the corresponding Value. Typically this means every child type will be reinstanced - although
reinstancing could be avoided when layouts match.
```

<a id="sym-1046375"></a>

## FBlueprintCompilationManager::RegisterCompilerExtension

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 97 · prototype

```
UE_API void FBlueprintCompilationManager::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,UBlueprintCompilerExtension * Extension)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042117)

Комментарий исходника

```
Registers a blueprint compiler extension - anytime a blueprint of the provided type is compiled
the extension will be activated. Note that because editor initialization may require blueprint
compilation there may be blueprints compiled before the extension is registed unless special
care has been taken.
```

<a id="sym-1046376"></a>

## FBlueprintCompilationManager::ReinstanceStruct

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 100 · prototype

```
UE_API void FBlueprintCompilationManager::ReinstanceStruct(class UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042118)

Комментарий исходника

```
Safely updates all instances using the provided UUserDefinedStruct so that it can be mutated (inc. deletion)
```

<a id="sym-1046377"></a>

## FBlueprintCompilationManager::FBlueprintCompilationManager

Source/Editor/Kismet/Public/BlueprintCompilationManager.h, строка 102 · prototype

```
UE_API FBlueprintCompilationManager::FBlueprintCompilationManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1046378"></a>

## UBlueprintCompilerExtension::UBlueprintCompilerExtension

Source/Editor/Kismet/Public/BlueprintCompilerExtension.h, строка 32 · prototype

```
UE_API UBlueprintCompilerExtension::UBlueprintCompilerExtension(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042119)

<a id="sym-1046379"></a>

## UBlueprintCompilerExtension::BlueprintCompiled

Source/Editor/Kismet/Public/BlueprintCompilerExtension.h, строка 34 · prototype

```
UE_API void UBlueprintCompilerExtension::BlueprintCompiled(const FKismetCompilerContext & CompilationContext,const FBlueprintCompiledData & Data)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042120)

<a id="sym-1046380"></a>

## UBlueprintCompilerExtension::ProcessBlueprintCompiled

Source/Editor/Kismet/Public/BlueprintCompilerExtension.h, строка 41 · function

```
void UBlueprintCompilerExtension::ProcessBlueprintCompiled(const FKismetCompilerContext & CompilationContext,const FBlueprintCompiledData & Data)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1046381"></a>

## FBlueprintDragDropMenuItem::GENERATED_USTRUCT_BODY

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 49 · prototype

```
FBlueprintDragDropMenuItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1046382"></a>

## FBlueprintDragDropMenuItem::StaticGetTypeId

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 52 · function

```
FName FBlueprintDragDropMenuItem::StaticGetTypeId()
```

AST · строки 52–52

```
52 Объявляет — static FName const TypeId("FBlueprintDragDropMenuItem");
52 Возвращает TypeId
```

<a id="sym-1046383"></a>

## FBlueprintDragDropMenuItem::FBlueprintDragDropMenuItem

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 54 · function

```
FBlueprintDragDropMenuItem::FBlueprintDragDropMenuItem()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1046384"></a>

## FBlueprintDragDropMenuItem::FBlueprintDragDropMenuItem

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 63 · prototype

```
UE_API FBlueprintDragDropMenuItem::FBlueprintDragDropMenuItem(FBlueprintActionContext const & Context,UBlueprintNodeSpawner const * SampleAction,int32 MenuGrouping,FText InNodeCategory,FText InMenuDesc,FText InToolTip)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042839)

Комментарий исходника

```
Sole constructor, which ensures that the RepresentativeAction member is
set (and valid).

@param  SampleAction	One of the node-spawners that this "consolidated" menu item represents (shouldn't matter which one).
@param  MenuGrouping	Defines the order in which this entry is listed in the menu.
```

<a id="sym-1046385"></a>

## FBlueprintDragDropMenuItem::GetTypeId

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 66 · function

```
FName FBlueprintDragDropMenuItem::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает StaticGetTypeId()
```

<a id="sym-1046386"></a>

## FBlueprintDragDropMenuItem::PerformAction

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 67 · prototype

```
UE_API UEdGraphNode * FBlueprintDragDropMenuItem::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042840)

<a id="sym-1046387"></a>

## FBlueprintDragDropMenuItem::PerformAction

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 68 · prototype

```
UE_API UEdGraphNode * FBlueprintDragDropMenuItem::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042841)

<a id="sym-1046388"></a>

## FBlueprintDragDropMenuItem::AddReferencedObjects

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 69 · prototype

```
UE_API void FBlueprintDragDropMenuItem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042842)

<a id="sym-1046389"></a>

## FBlueprintDragDropMenuItem::GetMenuIcon

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 79 · prototype

```
UE_API FSlateBrush const * FBlueprintDragDropMenuItem::GetMenuIcon(FSlateColor & ColorOut)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042844)

Комментарий исходника

```
Retrieves the icon brush for this menu entry (to be displayed alongside
in the menu).

@param  ColorOut	An output parameter that's filled in with the color to tint the brush with.
@return An slate brush to be used for this menu item in the action menu.
```

<a id="sym-1046390"></a>

## FBlueprintDragDropMenuItem::AppendAction

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 82 · prototype

```
UE_API void FBlueprintDragDropMenuItem::AppendAction(UBlueprintNodeSpawner const * Action)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042843)

<a id="sym-1046391"></a>

## FBlueprintDragDropMenuItem::GetSampleAction

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 85 · prototype

```
UE_API UBlueprintNodeSpawner const * FBlueprintDragDropMenuItem::GetSampleAction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042845)

Комментарий исходника

```
@return
```

<a id="sym-1046392"></a>

## FBlueprintDragDropMenuItem::GetActionSet

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 88 · prototype

```
UE_API TSet<UBlueprintNodeSpawner const * > const & FBlueprintDragDropMenuItem::GetActionSet() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042846)

Комментарий исходника

```
@return
```

<a id="sym-1046393"></a>

## FBlueprintDragDropMenuItem::OnDragged

Source/Editor/Kismet/Public/BlueprintDragDropMenuItem.h, строка 97 · prototype

```
UE_API TSharedPtr<FDragDropOperation> FBlueprintDragDropMenuItem::OnDragged(FNodeCreationAnalytic AnalyticsDelegate) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042847)

Комментарий исходника

```
Attempts to create a certain drag/drop action with respect to the 
set UBlueprintNodeSpawner.

@param  AnalyticsDelegate	The analytics callback to assign the drag/drop operation.
@return An empty TSharedPtr if we failed to determine the FDragDropOperation type to use, else a newly instantiated drag/drop op.
```

<a id="sym-1046394"></a>

## FCustomDebugObject::FCustomDebugObject

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 123 · function

```
FCustomDebugObject::FCustomDebugObject()
```

AST · строки 123–126

```
124 Инициализирует — : Object(nullptr)
125 Пустое тело функции.
```

<a id="sym-1046395"></a>

## FCustomDebugObject::FCustomDebugObject

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 128 · function

```
FCustomDebugObject::FCustomDebugObject(UObject * InObject,const FString & InLabel)
```

AST · строки 128–132

```
129 Инициализирует — : Object(InObject) , NameOverride(InLabel)
131 Пустое тело функции.
```

<a id="sym-1046396"></a>

## FSelectionDetailsSummoner::FSelectionDetailsSummoner

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 143 · prototype

```
UE_API FSelectionDetailsSummoner::FSelectionDetailsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042849)

<a id="sym-1046397"></a>

## FSelectionDetailsSummoner::CreateTabBody

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 145 · prototype

```
UE_API TSharedRef<SWidget> FSelectionDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042850)

<a id="sym-1046398"></a>

## FSelectionDetailsSummoner::SpawnTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 146 · prototype

```
UE_API TSharedRef<SDockTab> FSelectionDetailsSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042851)

<a id="sym-1046399"></a>

## FSelectionDetailsSummoner::GetTabToolTipText

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 148 · function

```
FText FSelectionDetailsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "SelectionDetailsTooltip", "The Details tab allows you see and edit properties of whatever is selected.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает LOCTEXT("SelectionDetailsTooltip", "The Details tab allows you see and edit properties of whatever is selected.")
```

<a id="sym-1046400"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 167 · prototype

```
DECLARE_DELEGATE_OneParam(FGetSelectedObjectsDelegate,TArray<FComponentEventConstructionData> &)
```

Явное объявление · строки 167–167

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetSelectedObjectsDelegate,TArray<FComponentEventConstructionData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1046401"></a>

## DECLARE_DELEGATE

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 170 · prototype

```
DECLARE_DELEGATE(FNodeCreationAnalytic)
```

Явное объявление · строки 170–170

```
Объявляет одноадресный делегат. Аргументы объявления — (FNodeCreationAnalytic). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1046402"></a>

## FBlueprintEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 192 · prototype

```
FBlueprintEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSetPinVisibility,SGraphEditor::EPinVisibility)
```

Явное объявление · строки 192–192

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetPinVisibility,SGraphEditor::EPinVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1046403"></a>

## FBlueprintEditor::RegisterTabSpawners

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 211 · prototype

```
UE_API void FBlueprintEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042940)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-1046404"></a>

## FBlueprintEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 214 · prototype

```
FBlueprintEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnModeSet,FName)
```

Явное объявление · строки 214–214

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModeSet,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1046405"></a>

## FBlueprintEditor::OnModeSet

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 215 · function

```
FOnModeSet & FBlueprintEditor::OnModeSet()
```

Границы Ctags · строки 215–215

```
215 Возвращает OnModeSetData
```

<a id="sym-1046406"></a>

## FBlueprintEditor::SetCurrentMode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 216 · prototype

```
UE_API void FBlueprintEditor::SetCurrentMode(FName NewMode)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042941)

<a id="sym-1046407"></a>

## FBlueprintEditor::InitBlueprintEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 228 · prototype

```
UE_API void FBlueprintEditor::InitBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization=nullptr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042942)

Комментарий исходника

```
Edits the specified blueprint

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InBlueprints			The blueprints to edit
@param	bShouldOpenInDefaultsMode	If true, the editor will open in defaults editing mode
@param	InSCSEditorUICustomization	UI customizations for the SCS editor inside the blueprint editor
```

<a id="sym-1046408"></a>

## FBlueprintEditor::OnRequestClose

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 232 · prototype

```
UE_API bool FBlueprintEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042890)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface
```

<a id="sym-1046409"></a>

## FBlueprintEditor::OnClose

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 233 · prototype

```
UE_API void FBlueprintEditor::OnClose()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042891)

<a id="sym-1046410"></a>

## FBlueprintEditor::AddViewportOverlayWidget

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 234 · prototype

```
UE_API void FBlueprintEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042892)

<a id="sym-1046411"></a>

## FBlueprintEditor::RemoveViewportOverlayWidget

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 235 · prototype

```
UE_API void FBlueprintEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042893)

<a id="sym-1046412"></a>

## FBlueprintEditor::CreateEditorModeManager

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 236 · prototype

```
UE_API void FBlueprintEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042889)

<a id="sym-1046413"></a>

## FBlueprintEditor::GetToolkitContextFName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 240 · prototype

```
UE_API FName FBlueprintEditor::GetToolkitContextFName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043251)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-1046414"></a>

## FBlueprintEditor::GetToolkitFName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 241 · prototype

```
UE_API FName FBlueprintEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043249)

<a id="sym-1046415"></a>

## FBlueprintEditor::GetBaseToolkitName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 242 · prototype

```
UE_API FText FBlueprintEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043252)

<a id="sym-1046416"></a>

## FBlueprintEditor::GetToolkitName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 243 · prototype

```
UE_API FText FBlueprintEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043253)

<a id="sym-1046417"></a>

## FBlueprintEditor::GetToolkitToolTipText

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 244 · prototype

```
UE_API FText FBlueprintEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043254)

<a id="sym-1046418"></a>

## FBlueprintEditor::GetWorldCentricTabPrefix

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 245 · prototype

```
UE_API FString FBlueprintEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043257)

<a id="sym-1046419"></a>

## FBlueprintEditor::GetWorldCentricTabColorScale

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 246 · prototype

```
UE_API FLinearColor FBlueprintEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043255)

<a id="sym-1046420"></a>

## FBlueprintEditor::IsBlueprintEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 247 · prototype

```
UE_API bool FBlueprintEditor::IsBlueprintEditor() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043256)

<a id="sym-1046421"></a>

## FBlueprintEditor::AddReferencedObjects

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 251 · prototype

```
UE_API void FBlueprintEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043039)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-1046422"></a>

## FBlueprintEditor::GetReferencerName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 252 · prototype

```
UE_API FString FBlueprintEditor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043040)

<a id="sym-1046423"></a>

## FBlueprintEditor::RefreshEditors

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 256 · prototype

```
UE_API void FBlueprintEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type Reason=ERefreshBlueprintEditorReason::UnknownReason)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042905)

Комментарий исходника

```
~ Begin IBlueprintEditor Interface
```

<a id="sym-1046424"></a>

## FBlueprintEditor::RefreshMyBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 257 · prototype

```
UE_API void FBlueprintEditor::RefreshMyBlueprint()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042906)

<a id="sym-1046425"></a>

## FBlueprintEditor::RefreshInspector

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 258 · prototype

```
UE_API void FBlueprintEditor::RefreshInspector()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042907)

<a id="sym-1046426"></a>

## FBlueprintEditor::AddToSelection

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 259 · prototype

```
UE_API void FBlueprintEditor::AddToSelection(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042909)

<a id="sym-1046427"></a>

## FBlueprintEditor::JumpToHyperlink

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 260 · prototype

```
UE_API void FBlueprintEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043037)

<a id="sym-1046428"></a>

## FBlueprintEditor::JumpToPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 261 · prototype

```
UE_API void FBlueprintEditor::JumpToPin(const class UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043038)

<a id="sym-1046429"></a>

## FBlueprintEditor::SummonSearchUI

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 262 · prototype

```
UE_API void FBlueprintEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042911)

<a id="sym-1046430"></a>

## FBlueprintEditor::SummonFindAndReplaceUI

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 263 · prototype

```
UE_API void FBlueprintEditor::SummonFindAndReplaceUI()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042912)

<a id="sym-1046431"></a>

## FBlueprintEditor::GetFocusedGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 264 · prototype

```
UE_API UEdGraph * FBlueprintEditor::GetFocusedGraph() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043289)

<a id="sym-1046432"></a>

## FBlueprintEditor::OpenGraphAndBringToFront

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 265 · prototype

```
UE_API TSharedPtr<SGraphEditor> FBlueprintEditor::OpenGraphAndBringToFront(UEdGraph * Graph,bool bSetFocus=true)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043265)

<a id="sym-1046433"></a>

## FBlueprintEditor::GetSelectedSubobjectEditorTreeNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 266 · prototype

```
UE_API TArray<TSharedPtr<FSubobjectEditorTreeNode>> FBlueprintEditor::GetSelectedSubobjectEditorTreeNodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1046434"></a>

## FBlueprintEditor::FindAndSelectSubobjectEditorTreeNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 267 · prototype

```
UE_API TSharedPtr<FSubobjectEditorTreeNode> FBlueprintEditor::FindAndSelectSubobjectEditorTreeNode(const UActorComponent * InComponent,bool IsCntrlDown)
```

Реализация для этой записи пока не установлена.

<a id="sym-1046435"></a>

## FBlueprintEditor::GetNumberOfSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 268 · prototype

```
UE_API int32 FBlueprintEditor::GetNumberOfSelectedNodes() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042899)

<a id="sym-1046436"></a>

## FBlueprintEditor::AnalyticsTrackNodeEvent

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 269 · prototype

```
UE_API void FBlueprintEditor::AnalyticsTrackNodeEvent(UBlueprint * Blueprint,UEdGraphNode * GraphNode,bool bNodeDelete=false) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042902)

<a id="sym-1046437"></a>

## FBlueprintEditor::AnalyticsTrackCompileEvent

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 270 · prototype

```
UE_API void FBlueprintEditor::AnalyticsTrackCompileEvent(UBlueprint * Blueprint,int32 NumErrors,int32 NumWarnings) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042903)

<a id="sym-1046438"></a>

## FBlueprintEditor::GetImportedClassViewerFilter

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 271 · function

```
TSharedPtr<class IClassViewerFilter> FBlueprintEditor::GetImportedClassViewerFilter() const
```

AST · строки 271–271

```
271 Возвращает ImportedClassViewerFilter
```

<a id="sym-1046439"></a>

## FBlueprintEditor::GetPinTypeSelectorFilters

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 272 · prototype

```
UE_API void FBlueprintEditor::GetPinTypeSelectorFilters(TArray<TSharedPtr<class IPinTypeSelectorFilter>> & OutFilters) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042904)

<a id="sym-1046440"></a>

## FBlueprintEditor::IsNonImportedObject

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 273 · prototype

```
UE_API bool FBlueprintEditor::IsNonImportedObject(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043306)

<a id="sym-1046441"></a>

## FBlueprintEditor::IsNonImportedObject

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 274 · prototype

```
UE_API bool FBlueprintEditor::IsNonImportedObject(const FSoftObjectPath & InObject) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043307)

<a id="sym-1046442"></a>

## FBlueprintEditor::Tick

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 278 · prototype

```
UE_API void FBlueprintEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043224)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-1046443"></a>

## FBlueprintEditor::GetTickableTickType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 279 · function

```
ETickableTickType FBlueprintEditor::GetTickableTickType() const
```

AST · строки 279–279

```
279 Возвращает ETickableTickType::Always
```

<a id="sym-1046444"></a>

## FBlueprintEditor::GetStatId

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 280 · prototype

```
UE_API TStatId FBlueprintEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043225)

<a id="sym-1046445"></a>

## FBlueprintEditor::FBlueprintEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 284 · prototype

```
UE_API FBlueprintEditor::FBlueprintEditor()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042926)

<a id="sym-1046446"></a>

## FBlueprintEditor::~FBlueprintEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 286 · prototype

```
UE_API FBlueprintEditor::~FBlueprintEditor()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042964)

<a id="sym-1046447"></a>

## FBlueprintEditor::InitToolMenuContext

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 289 · prototype

```
UE_API void FBlueprintEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042943)

Комментарий исходника

```
Add context objects for menus and toolbars
```

<a id="sym-1046448"></a>

## FBlueprintEditor::IsNodeTitleVisible

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 292 · prototype

```
UE_API bool FBlueprintEditor::IsNodeTitleVisible(const UEdGraphNode * Node,bool bRequestRename)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043041)

Комментарий исходника

```
Check the Node Title is visible
```

<a id="sym-1046449"></a>

## FBlueprintEditor::JumpToNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 295 · prototype

```
UE_API void FBlueprintEditor::JumpToNode(const class UEdGraphNode * Node,bool bRequestRename=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043042)

Комментарий исходника

```
Pan the view to center on a particular node
```

<a id="sym-1046450"></a>

## FBlueprintEditor::GetBlueprintObj

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 298 · prototype

```
UE_API UBlueprint * FBlueprintEditor::GetBlueprintObj() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043043)

Комментарий исходника

```
Returns a pointer to the Blueprint object we are currently editing, as long as we are editing exactly one
```

<a id="sym-1046451"></a>

## FBlueprintEditor::IsEditingSingleBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 301 · prototype

```
UE_API bool FBlueprintEditor::IsEditingSingleBlueprint() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043044)

Комментарий исходника

```
Returns whether the editor is currently editing a single blueprint object
```

<a id="sym-1046452"></a>

## FBlueprintEditor::SetKeyboardFocus

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 304 · prototype

```
UE_API void FBlueprintEditor::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042993)

Комментарий исходника

```
Ensures the blueprint has keyboard focus.
```

<a id="sym-1046453"></a>

## FBlueprintEditor::GetInspector

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 307 · function

```
TSharedRef<SKismetInspector> FBlueprintEditor::GetInspector() const
```

Возвращает результат Inspector.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает Inspector.ToSharedRef()
```

<a id="sym-1046454"></a>

## FBlueprintEditor::GetDefaultEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 308 · function

```
TSharedRef<SKismetInspector> FBlueprintEditor::GetDefaultEditor() const
```

Возвращает результат DefaultEditor.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает DefaultEditor.ToSharedRef()
```

<a id="sym-1046455"></a>

## FBlueprintEditor::GetPalette

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 309 · prototype

```
UE_API TSharedRef<SBlueprintPalette> FBlueprintEditor::GetPalette()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042994)

<a id="sym-1046456"></a>

## FBlueprintEditor::GetBookmarksWidget

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 310 · function

```
TSharedRef<SBlueprintBookmarks> FBlueprintEditor::GetBookmarksWidget() const
```

Возвращает результат BookmarksWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает BookmarksWidget.ToSharedRef()
```

<a id="sym-1046457"></a>

## FBlueprintEditor::GetCompilerResults

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 311 · function

```
TSharedRef<SWidget> FBlueprintEditor::GetCompilerResults() const
```

Возвращает результат CompilerResults.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает CompilerResults.ToSharedRef()
```

<a id="sym-1046458"></a>

## FBlueprintEditor::GetFindResults

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 312 · function

```
TSharedRef<SFindInBlueprints> FBlueprintEditor::GetFindResults() const
```

Возвращает результат FindResults.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает FindResults.ToSharedRef()
```

<a id="sym-1046459"></a>

## FBlueprintEditor::GetSubobjectEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 315 · function

```
TSharedPtr<SSubobjectEditor> FBlueprintEditor::GetSubobjectEditor() const
```

AST · строки 315–315

```
315 Возвращает SubobjectEditor
```

<a id="sym-1046460"></a>

## FBlueprintEditor::GetSubobjectViewport

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 316 · function

```
TSharedPtr<SSCSEditorViewport> FBlueprintEditor::GetSubobjectViewport() const
```

AST · строки 316–316

```
316 Возвращает SubobjectViewport
```

<a id="sym-1046461"></a>

## FBlueprintEditor::GetMyBlueprintWidget

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 317 · function

```
TSharedPtr<SMyBlueprint> FBlueprintEditor::GetMyBlueprintWidget() const
```

AST · строки 317–317

```
317 Возвращает MyBlueprintWidget
```

<a id="sym-1046462"></a>

## FBlueprintEditor::GetReplaceReferencesWidget

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 318 · function

```
TSharedPtr<SReplaceNodeReferences> FBlueprintEditor::GetReplaceReferencesWidget() const
```

AST · строки 318–318

```
318 Возвращает ReplaceReferencesWidget
```

<a id="sym-1046463"></a>

## FBlueprintEditor::GetPreviewActor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 323 · prototype

```
UE_API AActor * FBlueprintEditor::GetPreviewActor() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043279)

Комментарий исходника

```
Provides access to the preview actor.
```

<a id="sym-1046464"></a>

## FBlueprintEditor::GetPreviewScene

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 328 · function

```
FPreviewScene * FBlueprintEditor::GetPreviewScene()
```

Применяет унарный оператор & к PreviewScene и возвращает результат.

AST · строки 328–331

```
330 Возвращает &PreviewScene
```

<a id="sym-1046465"></a>

## FBlueprintEditor::UpdatePreviewActor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 339 · prototype

```
UE_API void FBlueprintEditor::UpdatePreviewActor(UBlueprint * InBlueprint,bool bInForceFullUpdate=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043280)

Комментарий исходника

```
Creates/updates the preview actor for the given blueprint.

@param InBlueprint			The Blueprint to create or update the preview for.
@param bInForceFullUpdate	Force a full update to respawn actors.
```

<a id="sym-1046466"></a>

## FBlueprintEditor::DestroyPreview

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 344 · prototype

```
UE_API void FBlueprintEditor::DestroyPreview()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043281)

Комментарий исходника

```
Destroy the Blueprint preview.
```

<a id="sym-1046467"></a>

## FBlueprintEditor::GetToolbarBuilder

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 346 · function

```
TSharedPtr<class FBlueprintEditorToolbar> FBlueprintEditor::GetToolbarBuilder()
```

AST · строки 346–346

```
346 Возвращает Toolbar
```

<a id="sym-1046468"></a>

## FBlueprintEditor::GetDocumentationLink

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 349 · prototype

```
UE_API FString FBlueprintEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043045)

Комментарий исходника

```
@return the documentation location for this editor
```

<a id="sym-1046469"></a>

## FBlueprintEditor::CanAccessComponentsMode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 352 · prototype

```
UE_API bool FBlueprintEditor::CanAccessComponentsMode() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043046)

Комментарий исходника

```
Returns whether the edited blueprint has components
```

<a id="sym-1046470"></a>

## FBlueprintEditor::IsEditorClosing

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 355 · prototype

```
UE_API bool FBlueprintEditor::IsEditorClosing() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043047)

Комментарий исходника

```
Returns if we are currently closing the editor
```

<a id="sym-1046471"></a>

## FBlueprintEditor::RegisterToolbarTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 358 · prototype

```
UE_API void FBlueprintEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043048)

Комментарий исходника

```
@todo This is a hack for now until we reconcile the default toolbar with application modes
```

<a id="sym-1046472"></a>

## FBlueprintEditor::LogSimpleMessage

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 360 · prototype

```
UE_API void FBlueprintEditor::LogSimpleMessage(const FText & MessageText)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043049)

Комментарий исходника

```
Throw a simple message into the log
```

<a id="sym-1046473"></a>

## FBlueprintEditor::DumpMessagesToCompilerLog

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 363 · prototype

```
UE_API void FBlueprintEditor::DumpMessagesToCompilerLog(const TArray<TSharedRef<class FTokenizedMessage>> & Messages,bool bForceMessageDisplay)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043050)

Комментарий исходника

```
Dumps messages to the compiler log, with an option to force it to display/come to front
```

<a id="sym-1046474"></a>

## FBlueprintEditor::IsPlayInEditorActive

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 366 · prototype

```
UE_API bool FBlueprintEditor::IsPlayInEditorActive() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042897)

Комментарий исходника

```
Returns true if PIE is active
```

<a id="sym-1046475"></a>

## FBlueprintEditor::GetSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 369 · prototype

```
UE_API FGraphPanelSelectionSet FBlueprintEditor::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042900)

Комментарий исходника

```
Get the currently selected set of nodes
```

<a id="sym-1046476"></a>

## FBlueprintEditor::GetSingleSelectedNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 372 · prototype

```
UE_API UEdGraphNode * FBlueprintEditor::GetSingleSelectedNode() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042901)

Комментарий исходника

```
Returns the currently selected node if there is a single node selected (if there are multiple nodes selected or none selected, it will return nullptr)
```

<a id="sym-1046477"></a>

## FBlueprintEditor::SaveEditedObjectState

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 375 · prototype

```
UE_API void FBlueprintEditor::SaveEditedObjectState()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043218)

Комментарий исходника

```
Save the current set of edited objects in the LastEditedObjects array so it will be opened next time we open K2
```

<a id="sym-1046478"></a>

## FBlueprintEditor::RestoreEditedObjectState

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 378 · prototype

```
UE_API void FBlueprintEditor::RestoreEditedObjectState()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043270)

Комментарий исходника

```
Create new tab for each element of LastEditedObjects array
```

<a id="sym-1046479"></a>

## FBlueprintEditor::RequestSaveEditedObjectState

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 382 · prototype

```
UE_API void FBlueprintEditor::RequestSaveEditedObjectState()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043219)

Комментарий исходника

```
Request a save of the edited object state
This is used to delay it by one frame when triggered by a tab being closed, so it can finish closing before remembering the new state
```

<a id="sym-1046480"></a>

## FBlueprintEditor::GetBoundsForNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 385 · prototype

```
UE_API void FBlueprintEditor::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & OutRect,float InPadding) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043220)

Комментарий исходника

```
Get the visible bounds of the given graph node
```

<a id="sym-1046481"></a>

## FBlueprintEditor::GetViewBookmark

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 388 · prototype

```
UE_API void FBlueprintEditor::GetViewBookmark(FGuid & BookmarkId)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043221)

Комментарий исходника

```
Gets the focused graph current view bookmark ID
```

<a id="sym-1046482"></a>

## FBlueprintEditor::GetViewLocation

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 391 · prototype

```
UE_API void FBlueprintEditor::GetViewLocation(FVector2D & Location,float & ZoomAmount)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043222)

Комментарий исходника

```
Gets the focused graph view location/zoom amount
```

<a id="sym-1046483"></a>

## FBlueprintEditor::SetViewLocation

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 394 · prototype

```
UE_API void FBlueprintEditor::SetViewLocation(const FVector2D & Location,float ZoomAmount,const FGuid & BookmarkId=FGuid ())
```

[Разбор связанной реализации](symbols-1044.md#sym-1043223)

Комментарий исходника

```
Sets the focused graph view location/zoom amount
```

<a id="sym-1046484"></a>

## FBlueprintEditor::IsEditable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 397 · prototype

```
UE_API bool FBlueprintEditor::IsEditable(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043290)

Комментарий исходника

```
Returns whether a graph is editable or not
```

<a id="sym-1046485"></a>

## FBlueprintEditor::IsGraphReadOnly

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 399 · prototype

```
UE_API bool FBlueprintEditor::IsGraphReadOnly(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043291)

Комментарий исходника

```
Determines if the graph is ReadOnly, this differs from editable in that it is never expected to be edited and is in a read-only state
```

<a id="sym-1046486"></a>

## FBlueprintEditor::GetInstructionTextOpacity

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 402 · prototype

```
UE_API float FBlueprintEditor::GetInstructionTextOpacity(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043292)

Комментарий исходника

```
Used to determine the visibility of the graph's instruction text.
```

<a id="sym-1046487"></a>

## FBlueprintEditor::InEditingMode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 405 · prototype

```
UE_API bool FBlueprintEditor::InEditingMode() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042894)

Комментарий исходника

```
Returns true if in editing mode
```

<a id="sym-1046488"></a>

## FBlueprintEditor::IsCompilingEnabled

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 408 · prototype

```
UE_API bool FBlueprintEditor::IsCompilingEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042896)

Комментарий исходника

```
Returns true if able to compile
```

<a id="sym-1046489"></a>

## FBlueprintEditor::IsParentClassABlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 411 · prototype

```
UE_API bool FBlueprintEditor::IsParentClassABlueprint() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042950)

Комментарий исходника

```
Returns true if the parent class of the Blueprint being edited is also a Blueprint
```

<a id="sym-1046490"></a>

## FBlueprintEditor::IsParentClassAnEditableBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 414 · prototype

```
UE_API bool FBlueprintEditor::IsParentClassAnEditableBlueprint() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042951)

Комментарий исходника

```
Returns true if the parent class of the Blueprint being edited is an editable Blueprint
```

<a id="sym-1046491"></a>

## FBlueprintEditor::IsParentClassNative

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 417 · prototype

```
UE_API bool FBlueprintEditor::IsParentClassNative() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042954)

Комментарий исходника

```
Returns true if the parent class of the Blueprint being edited is native
```

<a id="sym-1046492"></a>

## FBlueprintEditor::IsNativeParentClassCodeLinkEnabled

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 420 · prototype

```
UE_API bool FBlueprintEditor::IsNativeParentClassCodeLinkEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042955)

Комментарий исходника

```
Returns true if the parent class is native and the link to it's header can be shown
```

<a id="sym-1046493"></a>

## FBlueprintEditor::OnEditParentClassNativeCodeClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 423 · prototype

```
UE_API void FBlueprintEditor::OnEditParentClassNativeCodeClicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042958)

Комментарий исходника

```
Handles opening the header file of native parent class
```

<a id="sym-1046494"></a>

## FBlueprintEditor::GetTextForNativeParentClassHeaderLink

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 426 · prototype

```
UE_API FText FBlueprintEditor::GetTextForNativeParentClassHeaderLink() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042959)

Комментарий исходника

```
Returns: "(<NativeParentClass>.h)"
```

<a id="sym-1046495"></a>

## FBlueprintEditor::GetNativeParentClassButtonsVisibility

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 429 · prototype

```
UE_API EVisibility FBlueprintEditor::GetNativeParentClassButtonsVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042956)

Комментарий исходника

```
Determines visibility of the native parent class manipulation buttons on the menu bar overlay
```

<a id="sym-1046496"></a>

## FBlueprintEditor::GetParentClassNameVisibility

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 432 · prototype

```
UE_API EVisibility FBlueprintEditor::GetParentClassNameVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042957)

Комментарий исходника

```
Determines visibility of the standard parent class label on the menu bar overlay
```

<a id="sym-1046497"></a>

## FBlueprintEditor::GetPIEStatus

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 435 · prototype

```
UE_API FText FBlueprintEditor::GetPIEStatus() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043287)

Комментарий исходника

```
Returns our PIE Status - SIMULATING / SERVER / CLIENT
```

<a id="sym-1046498"></a>

## FBlueprintEditor::GetGlyphForGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 444 · prototype

```
UE_API const FSlateBrush * FBlueprintEditor::GetGlyphForGraph(const UEdGraph * Graph,bool bInLargeIcon=false)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042884)

Комментарий исходника

```
Util for finding a glyph for a graph

@param Graph - The graph to evaluate
@param bInLargeIcon - if true the icon returned is 22x22 pixels, else it is 16x16
@return An appropriate brush to use to represent the graph, if the graph is an unknown type the function will return the default "function" glyph
```

<a id="sym-1046499"></a>

## FBlueprintEditor::GetVarIconAndColor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 456 · prototype

```
UE_API FSlateBrush const * FBlueprintEditor::GetVarIconAndColor(const UStruct * VarScope,FName VarName,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042885)

Комментарий исходника

```
Util for finding a glyph and color for a variable.

@param VarScope			Scope to find the variable in
@param VarName			Name of variable
@param IconColorOut		The resulting color for the glyph
@param SecondaryBrushOut The resulting secondary glyph brush (used for Map types)
@param SecondaryColorOut The resulting secondary color for the glyph (used for Map types)
@return					The resulting glyph brush
```

<a id="sym-1046500"></a>

## FBlueprintEditor::GetVarIconAndColorFromProperty

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 467 · prototype

```
UE_API FSlateBrush const * FBlueprintEditor::GetVarIconAndColorFromProperty(const FProperty * Property,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042886)

Комментарий исходника

```
Util for finding a glyph and color for a variable.

@param Property       The variable's property
@param IconColorOut      The resulting color for the glyph
@param SecondaryBrushOut The resulting secondary glyph brush (used for Map types)
@param SecondaryColorOut The resulting secondary color for the glyph (used for Map types)
@return					The resulting glyph brush
```

<a id="sym-1046501"></a>

## FBlueprintEditor::GetVarIconAndColorFromPinType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 478 · prototype

```
UE_API FSlateBrush const * FBlueprintEditor::GetVarIconAndColorFromPinType(const FEdGraphPinType & PinType,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042887)

Комментарий исходника

```
Util for finding a glyph and color for a variable.

@param PinType       The variable's pin type
@param IconColorOut      The resulting color for the glyph
@param SecondaryBrushOut The resulting secondary glyph brush (used for Map types)
@param SecondaryColorOut The resulting secondary color for the glyph (used for Map types)
@return					The resulting glyph brush
```

<a id="sym-1046502"></a>

## FBlueprintEditor::IsInAScriptingMode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 481 · prototype

```
UE_API bool FBlueprintEditor::IsInAScriptingMode() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042888)

Комментарий исходника

```
Overridable function for determining if the current mode can script
```

<a id="sym-1046503"></a>

## FBlueprintEditor::Compile

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 484 · prototype

```
UE_API void FBlueprintEditor::Compile()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043017)

Комментарий исходника

```
Called when Compile button is clicked
```

<a id="sym-1046504"></a>

## FBlueprintEditor::IsSaveOnCompileEnabled

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 487 · prototype

```
UE_API bool FBlueprintEditor::IsSaveOnCompileEnabled() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043018)

Комментарий исходника

```
Helper functions used to construct/operate-on the "Save on Compile" command
```

<a id="sym-1046505"></a>

## FBlueprintEditor::Compile_OnClickWithReply

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 490 · prototype

```
UE_API FReply FBlueprintEditor::Compile_OnClickWithReply()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043019)

Комментарий исходника

```
Calls the above function, but returns an FReply::Handled(). Used in SButtons
```

<a id="sym-1046506"></a>

## FBlueprintEditor::RefreshAllNodes_OnClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 493 · prototype

```
UE_API void FBlueprintEditor::RefreshAllNodes_OnClicked()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043020)

Комментарий исходника

```
Called when the refresh all nodes button is clicked
```

<a id="sym-1046507"></a>

## FBlueprintEditor::IsDebuggerVisible

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 495 · prototype

```
UE_API EVisibility FBlueprintEditor::IsDebuggerVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042898)

<a id="sym-1046508"></a>

## FBlueprintEditor::OnActiveTabChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 497 · prototype

```
UE_API void FBlueprintEditor::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043003)

<a id="sym-1046509"></a>

## FBlueprintEditor::LogToken_OnClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 500 · prototype

```
UE_API void FBlueprintEditor::LogToken_OnClicked(const class IMessageToken & Token)
```

Комментарий исходника

```
Called when a token in a log message is clicked
```

<a id="sym-1046510"></a>

## FBlueprintEditor::FocusInspectorOnGraphSelection

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 502 · prototype

```
UE_API void FBlueprintEditor::FocusInspectorOnGraphSelection(const TSet<class UObject * > & NewSelection,bool bForceRefresh=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1073](symbols-1043.md#sym-1042905) · [строка 4038](symbols-1044.md#sym-1043004)

<a id="sym-1046511"></a>

## FBlueprintEditor::VariableListWasUpdated

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 505 · prototype

```
UE_API void FBlueprintEditor::VariableListWasUpdated()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043258)

Комментарий исходника

```
Variable list window calls this after it is updated
```

<a id="sym-1046512"></a>

## FBlueprintEditor::StartEditingDefaults

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 508 · prototype

```
UE_API void FBlueprintEditor::StartEditingDefaults(bool bAutoFocus=true,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043230)

Комментарий исходника

```
Virtual override point for editing defaults; allowing more derived editors to edit something else
```

<a id="sym-1046513"></a>

## FBlueprintEditor::SetupViewForBlueprintEditingMode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 511 · prototype

```
UE_API void FBlueprintEditor::SetupViewForBlueprintEditingMode()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042963)

Комментарий исходника

```
Called by the blueprint editing app mode to focus the appropriate tabs, etc...
```

<a id="sym-1046514"></a>

## FBlueprintEditor::EnsureBlueprintIsUpToDate

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 514 · prototype

```
UE_API void FBlueprintEditor::EnsureBlueprintIsUpToDate(UBlueprint * BlueprintObj)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042927)

Комментарий исходника

```
Ensures the blueprint is up to date
```

<a id="sym-1046515"></a>

## FBlueprintEditor::CommonInitialization

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 517 · prototype

```
UE_API void FBlueprintEditor::CommonInitialization(const TArray<UBlueprint * > & InitBlueprints,bool bShouldOpenInDefaultsMode)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042929)

Комментарий исходника

```
Should be called when initializing any editor built off this foundation
```

<a id="sym-1046516"></a>

## FBlueprintEditor::ShouldLoadBPLibrariesFromAssetRegistry

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 520 · function

```
bool FBlueprintEditor::ShouldLoadBPLibrariesFromAssetRegistry()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 520–520

```
520 Возвращает true
```

<a id="sym-1046517"></a>

## FBlueprintEditor::PostLayoutBlueprintEditorInitialization

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 523 · prototype

```
UE_API void FBlueprintEditor::PostLayoutBlueprintEditorInitialization()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042962)

Комментарий исходника

```
Should be called when initializing an editor that has a blueprint, after layout (tab spawning) is done
```

<a id="sym-1046518"></a>

## FBlueprintEditor::OnGraphEditorFocused

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 526 · prototype

```
UE_API void FBlueprintEditor::OnGraphEditorFocused(const TSharedRef<class SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043004)

Комментарий исходника

```
Called when graph editor focus is changed
```

<a id="sym-1046519"></a>

## FBlueprintEditor::OnGraphEditorBackgrounded

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 529 · prototype

```
UE_API void FBlueprintEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043005)

Комментарий исходника

```
Called when the graph editor tab is backgrounded
```

<a id="sym-1046520"></a>

## FBlueprintEditor::EnableSubobjectPreview

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 532 · prototype

```
UE_API void FBlueprintEditor::EnableSubobjectPreview(bool bEnable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042913)

Комментарий исходника

```
Enable/disable the subobject editor preview viewport
```

<a id="sym-1046521"></a>

## FBlueprintEditor::UpdateSubobjectPreview

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 535 · prototype

```
UE_API void FBlueprintEditor::UpdateSubobjectPreview(bool bUpdateNow=false)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042914)

Комментарий исходника

```
Refresh the preview viewport to reflect changes in the subobject
```

<a id="sym-1046522"></a>

## FBlueprintEditor::GetSubobjectEditorObjectContext

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 540 · prototype

```
UE_API UObject * FBlueprintEditor::GetSubobjectEditorObjectContext() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042915)

Комментарий исходника

```
Delegate invoked when the Subobject editor needs to obtain the object context for editing
```

<a id="sym-1046523"></a>

## FBlueprintEditor::OnSelectionUpdated

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 543 · prototype

```
UE_API void FBlueprintEditor::OnSelectionUpdated(const TArray<TSharedPtr<class FSubobjectEditorTreeNode>> & SelectedNodes)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042916)

Комментарий исходника

```
Delegate invoked when the selection is changed in the subobject editor widget
```

<a id="sym-1046524"></a>

## FBlueprintEditor::OnComponentDoubleClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 546 · prototype

```
UE_API void FBlueprintEditor::OnComponentDoubleClicked(TSharedPtr<class FSubobjectEditorTreeNode> Node)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042918)

Комментарий исходника

```
Delegate invoked when an item is double clicked in the subobject editor widget
```

<a id="sym-1046525"></a>

## FBlueprintEditor::OnComponentAddedToBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 549 · prototype

```
UE_API void FBlueprintEditor::OnComponentAddedToBlueprint(const FSubobjectData & NewSubobjectData)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042919)

Комментарий исходника

```
Delegate invoked when a new subobject is added in the subobject editor widget
```

<a id="sym-1046526"></a>

## FBlueprintEditor::SetPinVisibility

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 552 · prototype

```
UE_API void FBlueprintEditor::SetPinVisibility(SGraphEditor::EPinVisibility Visibility)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043276)

Комментарий исходника

```
Pin visibility accessors
```

<a id="sym-1046527"></a>

## FBlueprintEditor::GetPinVisibility

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 553 · function

```
bool FBlueprintEditor::GetPinVisibility(SGraphEditor::EPinVisibility Visibility) const
```

Результат определяет оператор == для левого операнда PinVisibility и правого операнда Visibility.

AST · строки 553–553

```
553 Возвращает PinVisibility == Visibility
```

<a id="sym-1046528"></a>

## FBlueprintEditor::ReparentBlueprint_Clicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 556 · prototype

```
UE_API void FBlueprintEditor::ReparentBlueprint_Clicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042975)

Комментарий исходника

```
Reparent the current blueprint
```

<a id="sym-1046529"></a>

## FBlueprintEditor::ReparentBlueprint_IsVisible

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 557 · prototype

```
UE_API bool FBlueprintEditor::ReparentBlueprint_IsVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042977)

<a id="sym-1046530"></a>

## FBlueprintEditor::ReparentBlueprint_NewParentChosen

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 558 · prototype

```
UE_API void FBlueprintEditor::ReparentBlueprint_NewParentChosen(UClass * ChosenClass)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042976)

<a id="sym-1046531"></a>

## FBlueprintEditor::RenameNewlyAddedAction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 561 · prototype

```
UE_API void FBlueprintEditor::RenameNewlyAddedAction(FName InActionName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043232)

Комментарий исходника

```
Utility function to handle all steps required to rename a newly added action
```

<a id="sym-1046532"></a>

## FBlueprintEditor::OnAddNewVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 564 · prototype

```
UE_API void FBlueprintEditor::OnAddNewVariable()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043233)

Комментарий исходника

```
Adds a new variable to this blueprint
```

<a id="sym-1046533"></a>

## FBlueprintEditor::OnAddNewVariable_OnClick

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 565 · function

```
FReply FBlueprintEditor::OnAddNewVariable_OnClick()
```

AST · строки 565–565

```
565 Вызывает OnAddNewVariable()
565 Возвращает FReply::Handled()
```

<a id="sym-1046534"></a>

## FBlueprintEditor::CanAddNewLocalVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 568 · prototype

```
UE_API bool FBlueprintEditor::CanAddNewLocalVariable() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043234)

Комментарий исходника

```
Checks if adding a local variable is allowed in the focused graph
```

<a id="sym-1046535"></a>

## FBlueprintEditor::OnAddNewLocalVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 571 · prototype

```
UE_API void FBlueprintEditor::OnAddNewLocalVariable()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043235)

Комментарий исходника

```
Adds a new local variable to the focused function graph
```

<a id="sym-1046536"></a>

## FBlueprintEditor::OnPasteNewLocalVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 574 · prototype

```
UE_API void FBlueprintEditor::OnPasteNewLocalVariable(const FBPVariableDescription & VariableDescription)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043236)

Комментарий исходника

```
Pastes a new local variable to the focused function graph
```

<a id="sym-1046537"></a>

## FBlueprintEditor::AddNewFunctionVariant

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 577 · function

```
void FBlueprintEditor::AddNewFunctionVariant(const UEdGraph * InOriginalFunction)
```

AST · строки 577–577

```
577 Пустое тело функции.
```

<a id="sym-1046538"></a>

## FBlueprintEditor::NewDocument_OnClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 591 · prototype

```
UE_API void FBlueprintEditor::NewDocument_OnClicked(ECreatedDocumentType GraphType)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043238)

Комментарий исходника

```
Called when New Function button is clicked
```

<a id="sym-1046539"></a>

## FBlueprintEditor::NewDocument_OnClick

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 592 · function

```
FReply FBlueprintEditor::NewDocument_OnClick(ECreatedDocumentType GraphType)
```

AST · строки 592–592

```
592 Вызывает NewDocument_OnClicked(GraphType)
592 Возвращает FReply::Handled()
```

<a id="sym-1046540"></a>

## FBlueprintEditor::OnAddNewDelegate

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 595 · prototype

```
UE_API void FBlueprintEditor::OnAddNewDelegate()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043237)

Комментарий исходника

```
Called when New Delegate button is clicked
```

<a id="sym-1046541"></a>

## FBlueprintEditor::AddNewDelegateIsVisible

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 596 · prototype

```
UE_API bool FBlueprintEditor::AddNewDelegateIsVisible() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043241)

<a id="sym-1046542"></a>

## FBlueprintEditor::IsSectionVisible

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 599 · function

```
bool FBlueprintEditor::IsSectionVisible(NodeSectionID::Type InSectionID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 599–599

```
599 Возвращает true
```

<a id="sym-1046543"></a>

## FBlueprintEditor::NewDocument_IsVisibleForType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 600 · prototype

```
UE_API bool FBlueprintEditor::NewDocument_IsVisibleForType(ECreatedDocumentType GraphType) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043239)

<a id="sym-1046544"></a>

## FBlueprintEditor::NewDocument_GetVisibilityForType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 601 · function

```
EVisibility FBlueprintEditor::NewDocument_GetVisibilityForType(ECreatedDocumentType GraphType) const
```

AST · строки 601–604

```
603 Возвращает NewDocument_IsVisibleForType(GraphType) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1046545"></a>

## FBlueprintEditor::GetIsContextSensitive

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 613 · function

```
bool & FBlueprintEditor::GetIsContextSensitive()
```

Границы Ctags · строки 613–613

```
613 Возвращает bIsActionMenuContextSensitive
```

<a id="sym-1046546"></a>

## FBlueprintEditor::GetUISelectionState

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 616 · function

```
FName FBlueprintEditor::GetUISelectionState() const
```

AST · строки 616–616

```
616 Возвращает CurrentUISelection
```

<a id="sym-1046547"></a>

## FBlueprintEditor::SetUISelectionState

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 617 · prototype

```
UE_API void FBlueprintEditor::SetUISelectionState(FName SelectionOwner)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042908)

<a id="sym-1046548"></a>

## FBlueprintEditor::ClearSelectionStateFor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 619 · prototype

```
UE_API void FBlueprintEditor::ClearSelectionStateFor(FName SelectionOwner)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042910)

<a id="sym-1046549"></a>

## FBlueprintEditor::OnSpawnGraphNodeByShortcut

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 623 · prototype

```
UE_API FReply FBlueprintEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2D & InPosition,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043283)

Комментарий исходника

```
Handles spawning a graph node in the current graph using the passed in chord
```

<a id="sym-1046550"></a>

## FBlueprintEditor::OnSpawnGraphNodeByShortcut

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 624 · prototype

```
UE_API FReply FBlueprintEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043282)

<a id="sym-1046551"></a>

## FBlueprintEditor::DoPromoteToVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 635 · prototype

```
UE_API void FBlueprintEditor::DoPromoteToVariable(UBlueprint * InBlueprint,UEdGraphPin * InTargetPin,bool bInToMemberVariable,const FVector2D * InOptionalLocation=nullptr)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043051)

Комментарий исходника

```
Perform the actual promote to variable action on the given pin in the given blueprint.

@param	InBlueprint				The blueprint in which to create the variable.
@param	InTargetPin				The pin on which to base the variable.
@param	bInToMemberVariable		TRUE if attempting to create a member variable, FALSE if the variable should be local
@param   InOptionalLocation		Where the new node should be placed. If null, a fixed offset from the parent node will be used.
```

<a id="sym-1046552"></a>

## FBlueprintEditor::DoPromoteToVariable2f

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 636 · prototype

```
UE_API void FBlueprintEditor::DoPromoteToVariable2f(UBlueprint * InBlueprint,UEdGraphPin * InTargetPin,bool bInToMemberVariable,TOptional<FVector2f> InOptionalLocation=TOptional<FVector2f> ())
```

[Разбор связанной реализации](symbols-1044.md#sym-1043052)

<a id="sym-1046553"></a>

## FBlueprintEditor::OnNodeSpawnedByKeymap

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 639 · prototype

```
UE_API void FBlueprintEditor::OnNodeSpawnedByKeymap()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043284)

Комментарий исходника

```
Called when node is spawned by keymap
```

<a id="sym-1046554"></a>

## FBlueprintEditor::UpdateNodeCreationStats

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 642 · prototype

```
UE_API void FBlueprintEditor::UpdateNodeCreationStats(const ENodeCreateAction::Type CreateAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043285)

Комментарий исходника

```
Update Node Creation mechanisms for analytics
```

<a id="sym-1046555"></a>

## FBlueprintEditor::SetDetailsCustomization

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 645 · prototype

```
UE_API void FBlueprintEditor::SetDetailsCustomization(TSharedPtr<class FDetailsViewObjectFilter> DetailsObjectFilter,TSharedPtr<class IDetailRootObjectCustomization> DetailsRootCustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043165)

Комментарий исходника

```
Sets customizations for the BP editor details panel.
```

<a id="sym-1046556"></a>

## FBlueprintEditor::SetSubobjectEditorUICustomization

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 648 · prototype

```
UE_API void FBlueprintEditor::SetSubobjectEditorUICustomization(TSharedPtr<class ISCSEditorUICustomization> InSCSEditorUICustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043166)

Комментарий исходника

```
Sets subobject editor UI customization
```

<a id="sym-1046557"></a>

## FBlueprintEditor::RegisterSCSEditorCustomization

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 655 · prototype

```
UE_API void FBlueprintEditor::RegisterSCSEditorCustomization(const FName & InComponentName,TSharedPtr<class ISCSEditorCustomization> InCustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043167)

Комментарий исходника

```
Register a customization for interacting with the subobject editor
@param	InComponentName			The name of the component to customize behavior for
@param	InCustomization			The customization instance to use
```

<a id="sym-1046558"></a>

## FBlueprintEditor::UnregisterSCSEditorCustomization

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 661 · prototype

```
UE_API void FBlueprintEditor::UnregisterSCSEditorCustomization(const FName & InComponentName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043168)

Комментарий исходника

```
Unregister a previously registered customization for interacting with the subobject editor
@param	InComponentName			The name of the component to customize behavior for
```

<a id="sym-1046559"></a>

## FBlueprintEditor::CreateMergeToolTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 664 · prototype

```
UE_API void FBlueprintEditor::CreateMergeToolTab()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043169)

Комментарий исходника

```
Forces the merge tool to be shown
```

<a id="sym-1046560"></a>

## FBlueprintEditor::CreateMergeToolTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 665 · prototype

```
UE_API void FBlueprintEditor::CreateMergeToolTab(const UBlueprint * BaseBlueprint,const UBlueprint * RemoteBlueprint,const FOnMergeResolved & ResolutionCallback)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043170)

<a id="sym-1046561"></a>

## FBlueprintEditor::CloseMergeTool

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 668 · prototype

```
UE_API void FBlueprintEditor::CloseMergeTool()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043171)

Комментарий исходника

```
Closes the merge tool, rather than simply hiding it
```

<a id="sym-1046562"></a>

## FBlueprintEditor::OnGenerateSearchIndexForDebugging

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 671 · prototype

```
UE_API void FBlueprintEditor::OnGenerateSearchIndexForDebugging()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042972)

Комментарий исходника

```
Dumps the current blueprint search index to a JSON file for debugging purposes
```

<a id="sym-1046563"></a>

## FBlueprintEditor::OnDumpCachedIndexDataForBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 674 · prototype

```
UE_API void FBlueprintEditor::OnDumpCachedIndexDataForBlueprint()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042973)

Комментарий исходника

```
Dumps the currently-cached index data for the blueprint to a file for debugging
```

<a id="sym-1046564"></a>

## FBlueprintEditor::CustomizeSubobjectEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 681 · prototype

```
UE_API TSharedPtr<class ISCSEditorCustomization> FBlueprintEditor::CustomizeSubobjectEditor(const USceneComponent * InComponentToCustomize) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043286)

Комментарий исходника

```
Check to see if we can customize the subobject editor for the passed-in scene component
@param	InComponentToCustomize	The component to check to see if a customization exists
@return an subobject editor customization instance, if one exists.
```

<a id="sym-1046565"></a>

## FBlueprintEditor::GetCustomDebugObjects

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 684 · function

```
void FBlueprintEditor::GetCustomDebugObjects(TArray<FCustomDebugObject> & DebugList) const
```

AST · строки 684–684

```
684 Пустое тело функции.
```

<a id="sym-1046566"></a>

## FBlueprintEditor::OnlyShowCustomDebugObjects

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 687 · function

```
bool FBlueprintEditor::OnlyShowCustomDebugObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 687–687

```
687 Возвращает false
```

<a id="sym-1046567"></a>

## FBlueprintEditor::GetCustomDebugObjectLabel

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 690 · function

```
FString FBlueprintEditor::GetCustomDebugObjectLabel(UObject * ObjectBeingDebugged) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–690

```
690 Возвращает FString()
```

<a id="sym-1046568"></a>

## FBlueprintEditor::OnNodeTitleCommitted

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 693 · prototype

```
UE_API void FBlueprintEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043263)

Комментарий исходника

```
Called when a node's title is committed for a rename
```

<a id="sym-1046569"></a>

## FBlueprintEditor::GetGraphDecorationString

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 696 · prototype

```
UE_API FText FBlueprintEditor::GetGraphDecorationString(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043294)

Комментарий исходника

```
Called by a graph title bar to get any extra information the editor would like to display
```

<a id="sym-1046570"></a>

## FBlueprintEditor::GetGraphDisplayName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 699 · prototype

```
UE_API FText FBlueprintEditor::GetGraphDisplayName(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043293)

Комментарий исходника

```
Gets the display name of a graph
```

<a id="sym-1046571"></a>

## FBlueprintEditor::IsGraphInCurrentBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 702 · prototype

```
UE_API bool FBlueprintEditor::IsGraphInCurrentBlueprint(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043295)

Комментарий исходника

```
Checks to see if the provided graph is contained within the current blueprint
```

<a id="sym-1046572"></a>

## FBlueprintEditor::GetContextFromBlueprintType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 705 · prototype

```
UE_API FName FBlueprintEditor::GetContextFromBlueprintType(EBlueprintType InType)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043250)

Комментарий исходника

```
Get the context to use from the Blueprint type
```

<a id="sym-1046573"></a>

## FBlueprintEditor::SelectGraphActionItemByName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 708 · prototype

```
UE_API void FBlueprintEditor::SelectGraphActionItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo=ESelectInfo::Direct,int32 SectionId=INDEX_NONE,bool bIsCategory=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043298)

Комментарий исходника

```
Selects an item in "My Blueprint" by name.
```

<a id="sym-1046574"></a>

## FBlueprintEditor::HandleSetObjectBeingDebugged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 711 · function

```
void FBlueprintEditor::HandleSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 711–711

```
711 Пустое тело функции.
```

<a id="sym-1046575"></a>

## FBlueprintEditor::AddBookmark

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 714 · prototype

```
UE_API FBPEditorBookmarkNode * FBlueprintEditor::AddBookmark(const FText & DisplayName,const FEditedDocumentInfo & BookmarkInfo,bool bSharedBookmark=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043299)

Комментарий исходника

```
Adds a new bookmark node to the Blueprint that's being edited.
```

<a id="sym-1046576"></a>

## FBlueprintEditor::RenameBookmark

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 717 · prototype

```
UE_API void FBlueprintEditor::RenameBookmark(const FGuid & BookmarkNodeId,const FText & NewName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043300)

Комментарий исходника

```
Renames the bookmark node with the given ID.
```

<a id="sym-1046577"></a>

## FBlueprintEditor::RemoveBookmark

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 720 · prototype

```
UE_API void FBlueprintEditor::RemoveBookmark(const FGuid & BookmarkNodeId,bool bRefreshUI=true)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043301)

Комментарий исходника

```
Removes the bookmark node with the given ID.
```

<a id="sym-1046578"></a>

## FBlueprintEditor::GetDefaultSchema

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 723 · function

```
TSubclassOf<UEdGraphSchema> FBlueprintEditor::GetDefaultSchema() const
```

Возвращает результат GetDefaultSchemaClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–723

```
723 Возвращает GetDefaultSchemaClass()
```

<a id="sym-1046579"></a>

## FBlueprintEditor::ImportNamespace

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 726 · prototype

```
UE_API void FBlueprintEditor::ImportNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042934)

Комментарий исходника

```
Imports the given namespace into the editor. This may trigger a load event for additional macro and/or function library assets if not already loaded.
```

<a id="sym-1046580"></a>

## FBlueprintEditor::FImportNamespaceExParameters::FImportNamespaceExParameters

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 741 · function

```
FBlueprintEditor::FImportNamespaceExParameters::FImportNamespaceExParameters()
```

Выполняет присваивание bIsAutoImport из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 741–745

```
744 Записывает в bIsAutoImport значение true
```

<a id="sym-1046581"></a>

## FBlueprintEditor::ImportNamespaceEx

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 749 · prototype

```
UE_API void FBlueprintEditor::ImportNamespaceEx(const FImportNamespaceExParameters & InParams)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042935)

Комментарий исходника

```
Imports a set of namespace(s) into the editor. This may trigger a load event for additional macro and/or function library assets if not already loaded.
```

<a id="sym-1046582"></a>

## FBlueprintEditor::RemoveNamespace

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 752 · prototype

```
UE_API void FBlueprintEditor::RemoveNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042938)

Комментарий исходника

```
Removes the given namespace from the editor's current import context. However, this will NOT unload any associated macro and/or function library assets.
```

<a id="sym-1046583"></a>

## FBlueprintEditor::SelectLocalVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 755 · function

```
bool FBlueprintEditor::SelectLocalVariable(const UEdGraph * Graph,const FName & VariableName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 755–755

```
755 Возвращает false
```

<a id="sym-1046584"></a>

## FBlueprintEditor::SelectAndDuplicateNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 758 · prototype

```
UE_API void FBlueprintEditor::SelectAndDuplicateNode(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042939)

Комментарий исходника

```
Duplicates an EdGraphNode using selection and copy / paste functionality
```

<a id="sym-1046585"></a>

## FBlueprintEditor::InitalizeExtenders

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 763 · prototype

```
UE_API void FBlueprintEditor::InitalizeExtenders()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042944)

Комментарий исходника

```
Called during initialization of the blueprint editor to register commands and extenders.
```

<a id="sym-1046586"></a>

## FBlueprintEditor::RegisterApplicationModes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 766 · prototype

```
UE_API void FBlueprintEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,bool bNewlyCreated=false)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042946)

Комментарий исходника

```
Called during initialization of the blueprint editor to register any application modes.
```

<a id="sym-1046587"></a>

## FBlueprintEditor::RefreshStandAloneDefaultsEditor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 769 · prototype

```
UE_API void FBlueprintEditor::RefreshStandAloneDefaultsEditor()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043231)

Комментарий исходника

```
Updates the selected object used by the stand lone defaults editor widget.
```

<a id="sym-1046588"></a>

## FBlueprintEditor::ZoomToWindow_Clicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 772 · prototype

```
UE_API void FBlueprintEditor::ZoomToWindow_Clicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042982)

Комментарий исходника

```
Zooming to fit the entire graph
```

<a id="sym-1046589"></a>

## FBlueprintEditor::CanZoomToWindow

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 773 · prototype

```
UE_API bool FBlueprintEditor::CanZoomToWindow() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042983)

<a id="sym-1046590"></a>

## FBlueprintEditor::ZoomToSelection_Clicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 776 · prototype

```
UE_API void FBlueprintEditor::ZoomToSelection_Clicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042984)

Комментарий исходника

```
Zooming to fit the current selection
```

<a id="sym-1046591"></a>

## FBlueprintEditor::CanZoomToSelection

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 777 · prototype

```
UE_API bool FBlueprintEditor::CanZoomToSelection() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042985)

<a id="sym-1046592"></a>

## FBlueprintEditor::NavigateToParentGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 780 · prototype

```
UE_API void FBlueprintEditor::NavigateToParentGraph()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042987)

Комментарий исходника

```
Navigating into/out of graphs
```

<a id="sym-1046593"></a>

## FBlueprintEditor::NavigateToParentGraphByDoubleClick

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 781 · prototype

```
UE_API void FBlueprintEditor::NavigateToParentGraphByDoubleClick()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042986)

<a id="sym-1046594"></a>

## FBlueprintEditor::CanNavigateToParentGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 782 · prototype

```
UE_API bool FBlueprintEditor::CanNavigateToParentGraph() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042988)

<a id="sym-1046595"></a>

## FBlueprintEditor::NavigateToChildGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 783 · prototype

```
UE_API void FBlueprintEditor::NavigateToChildGraph()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042989)

<a id="sym-1046596"></a>

## FBlueprintEditor::CanNavigateToChildGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 784 · prototype

```
UE_API bool FBlueprintEditor::CanNavigateToChildGraph() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042992)

<a id="sym-1046597"></a>

## FBlueprintEditor::GetFindParentClassVisibility

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 787 · prototype

```
UE_API EVisibility FBlueprintEditor::GetFindParentClassVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042952)

Комментарий исходника

```
Determines visibility of the find parent class in content browser button on the menu bar overlay
```

<a id="sym-1046598"></a>

## FBlueprintEditor::GetEditParentClassVisibility

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 790 · prototype

```
UE_API EVisibility FBlueprintEditor::GetEditParentClassVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042953)

Комментарий исходника

```
Determines visibility of the edit parent class button on the menu bar overlay
```

<a id="sym-1046599"></a>

## FBlueprintEditor::PostRegenerateMenusAndToolbars

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 793 · prototype

```
UE_API void FBlueprintEditor::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042947)

Комментарий исходника

```
Recreates the overlay on the menu bar
```

<a id="sym-1046600"></a>

## FBlueprintEditor::GetParentClassNameText

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 796 · prototype

```
UE_API FText FBlueprintEditor::GetParentClassNameText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042948)

Комментарий исходника

```
Returns the name of the Blueprint's parent class
```

<a id="sym-1046601"></a>

## FBlueprintEditor::GetParentClassNativeNameText

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 799 · prototype

```
UE_API FText FBlueprintEditor::GetParentClassNativeNameText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042949)

Комментарий исходника

```
Returns the native name of the Blueprint's parent class
```

<a id="sym-1046602"></a>

## FBlueprintEditor::OnFindParentClassInContentBrowserClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 802 · prototype

```
UE_API FReply FBlueprintEditor::OnFindParentClassInContentBrowserClicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042960)

Комментарий исходника

```
Handler for "Find parent class in CB" button
```

<a id="sym-1046603"></a>

## FBlueprintEditor::OnEditParentClassClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 805 · prototype

```
UE_API FReply FBlueprintEditor::OnEditParentClassClicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042961)

Комментарий исходника

```
Handler for "Edit parent class" button
```

<a id="sym-1046604"></a>

## FBlueprintEditor::FindInBlueprint_Clicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 808 · prototype

```
UE_API void FBlueprintEditor::FindInBlueprint_Clicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042974)

Комментарий исходника

```
Called to start a quick find (focus the search box in the explorer tab)
```

<a id="sym-1046605"></a>

## FBlueprintEditor::IsDetailsPanelEditingGlobalOptions

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 811 · prototype

```
UE_API bool FBlueprintEditor::IsDetailsPanelEditingGlobalOptions() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042978)

Комментарий исходника

```
Is the main details panel currently showing 'Global options' (e.g., class metadata)?
```

<a id="sym-1046606"></a>

## FBlueprintEditor::EditGlobalOptions_Clicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 814 · prototype

```
UE_API void FBlueprintEditor::EditGlobalOptions_Clicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042979)

Комментарий исходника

```
Edit the class settings aka Blueprint global options
```

<a id="sym-1046607"></a>

## FBlueprintEditor::IsDetailsPanelEditingClassDefaults

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 817 · prototype

```
UE_API bool FBlueprintEditor::IsDetailsPanelEditingClassDefaults() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042980)

Комментарий исходника

```
Is the main details panel currently showing 'Class defaults' (Note: Has nothing to do with the standalone class defaults panel)?
```

<a id="sym-1046608"></a>

## FBlueprintEditor::EditClassDefaults_Clicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 820 · prototype

```
UE_API void FBlueprintEditor::EditClassDefaults_Clicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042981)

Комментарий исходника

```
Edit the class defaults
```

<a id="sym-1046609"></a>

## FBlueprintEditor::UndoGraphAction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 823 · prototype

```
UE_API void FBlueprintEditor::UndoGraphAction()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042999)

Комментарий исходника

```
Called to undo the last action
```

<a id="sym-1046610"></a>

## FBlueprintEditor::CanUndoGraphAction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 826 · prototype

```
UE_API bool FBlueprintEditor::CanUndoGraphAction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1043000)

Комментарий исходника

```
Whether or not we can perform an undo of the last transacted action
```

<a id="sym-1046611"></a>

## FBlueprintEditor::RedoGraphAction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 829 · prototype

```
UE_API void FBlueprintEditor::RedoGraphAction()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043001)

Комментарий исходника

```
Called to redo the last undone action
```

<a id="sym-1046612"></a>

## FBlueprintEditor::CanRedoGraphAction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 832 · prototype

```
UE_API bool FBlueprintEditor::CanRedoGraphAction() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043002)

Комментарий исходника

```
Whether or not we can redo an undone action
```

<a id="sym-1046613"></a>

## FBlueprintEditor::OnSelectedNodesChangedImpl

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 835 · prototype

```
UE_API void FBlueprintEditor::OnSelectedNodesChangedImpl(const TSet<class UObject * > & NewSelection)
```

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-1046614"></a>

## FBlueprintEditor::OnSelectedNodesChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 838 · function

```
void FBlueprintEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

Передаёт управление OnSelectedNodesChangedImpl с аргументами NewSelection. Сам вызов записан как отдельная инструкция.

AST · строки 838–838

```
838 Вызывает OnSelectedNodesChangedImpl(NewSelection)
```

<a id="sym-1046615"></a>

## FBlueprintEditor::OnGraphEditorDropActor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 841 · prototype

```
UE_API void FBlueprintEditor::OnGraphEditorDropActor(const TArray<TWeakObjectPtr<AActor>> & Actors,UEdGraph * Graph,const FVector2f & DropLocation)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043006)

Комментарий исходника

```
Called when an actor is dropped onto the graph editor
```

<a id="sym-1046616"></a>

## FBlueprintEditor::OnGraphEditorDropStreamingLevel

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 844 · prototype

```
UE_API void FBlueprintEditor::OnGraphEditorDropStreamingLevel(const TArray<TWeakObjectPtr<ULevelStreaming>> & Levels,UEdGraph * Graph,const FVector2f & DropLocation)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043008)

Комментарий исходника

```
Called when a streaming level is dropped onto the graph editor
```

<a id="sym-1046617"></a>

## FBlueprintEditor::OnCreateGraphActionMenu

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 848 · prototype

```
UE_API FActionMenuContent FBlueprintEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2D & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043010)

Комментарий исходника

```
Called to create context menu when right-clicking on graph
```

<a id="sym-1046618"></a>

## FBlueprintEditor::OnCreateGraphActionMenu

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 849 · prototype

```
UE_API FActionMenuContent FBlueprintEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043011)

<a id="sym-1046619"></a>

## FBlueprintEditor::OnGraphActionMenuClosed

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 852 · prototype

```
UE_API void FBlueprintEditor::OnGraphActionMenuClosed(bool bActionExecuted,bool bContextSensitiveChecked,bool bGraphPinContext)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043012)

Комментарий исходника

```
Called from graph context menus when they close to tell the editor why they closed
```

<a id="sym-1046620"></a>

## FBlueprintEditor::OnBlueprintChangedImpl

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 855 · prototype

```
UE_API void FBlueprintEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043014)

Комментарий исходника

```
Called when the Blueprint we are editing has changed
```

<a id="sym-1046621"></a>

## FBlueprintEditor::OnBlueprintChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 858 · function

```
void FBlueprintEditor::OnBlueprintChanged(UBlueprint * InBlueprint)
```

Возвращает результат OnBlueprintChangedImpl с аргументами InBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–858

```
858 Возвращает OnBlueprintChangedImpl(InBlueprint)
```

<a id="sym-1046622"></a>

## FBlueprintEditor::OnBlueprintCompiled

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 860 · prototype

```
UE_API void FBlueprintEditor::OnBlueprintCompiled(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043015)

<a id="sym-1046623"></a>

## FBlueprintEditor::OnBlueprintUnloaded

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 863 · prototype

```
UE_API void FBlueprintEditor::OnBlueprintUnloaded(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043016)

Комментарий исходника

```
Handles the unloading of Blueprints (by closing the editor, if it operating on the Blueprint being unloaded)
```

<a id="sym-1046624"></a>

## FBlueprintEditor::OnPreObjectPropertyChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 866 · prototype

```
UE_API void FBlueprintEditor::OnPreObjectPropertyChanged(UObject * InObject,const FEditPropertyChain & EditPropertyChain)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043246)

Комментарий исходника

```
Called when a property change is about to be propagated to instances of the Blueprint
```

<a id="sym-1046625"></a>

## FBlueprintEditor::OnPostObjectPropertyChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 869 · prototype

```
UE_API void FBlueprintEditor::OnPostObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043248)

Комментарий исходника

```
Called after a property change has been propagated to instances of the Blueprint
```

<a id="sym-1046626"></a>

## FBlueprintEditor::ClearAllBreakpoints

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 874 · prototype

```
UE_API void FBlueprintEditor::ClearAllBreakpoints()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043023)

Комментарий исходника

```
Deletes all breakpoints for the blueprint being edited
```

<a id="sym-1046627"></a>

## FBlueprintEditor::DisableAllBreakpoints

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 877 · prototype

```
UE_API void FBlueprintEditor::DisableAllBreakpoints()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043024)

Комментарий исходника

```
Disables all breakpoints for the blueprint being edited
```

<a id="sym-1046628"></a>

## FBlueprintEditor::EnableAllBreakpoints

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 880 · prototype

```
UE_API void FBlueprintEditor::EnableAllBreakpoints()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043026)

Комментарий исходника

```
Enables all breakpoints for the blueprint being edited
```

<a id="sym-1046629"></a>

## FBlueprintEditor::ClearAllWatches

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 883 · prototype

```
UE_API void FBlueprintEditor::ClearAllWatches()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043028)

Комментарий исходника

```
Clears all watches associated with the blueprint being edited
```

<a id="sym-1046630"></a>

## FBlueprintEditor::HasAnyBreakpoints

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 885 · prototype

```
UE_API bool FBlueprintEditor::HasAnyBreakpoints() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043031)

<a id="sym-1046631"></a>

## FBlueprintEditor::HasAnyEnabledBreakpoints

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 886 · prototype

```
UE_API bool FBlueprintEditor::HasAnyEnabledBreakpoints() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043032)

<a id="sym-1046632"></a>

## FBlueprintEditor::HasAnyDisabledBreakpoints

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 887 · prototype

```
UE_API bool FBlueprintEditor::HasAnyDisabledBreakpoints() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043034)

<a id="sym-1046633"></a>

## FBlueprintEditor::HasAnyWatches

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 888 · prototype

```
UE_API bool FBlueprintEditor::HasAnyWatches() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043036)

<a id="sym-1046634"></a>

## FBlueprintEditor::OpenBlueprintDebugger

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 891 · prototype

```
UE_API void FBlueprintEditor::OpenBlueprintDebugger()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043029)

Комментарий исходника

```
Spawns a new blueprint debugger tab
```

<a id="sym-1046635"></a>

## FBlueprintEditor::CanOpenBlueprintDebugger

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 892 · prototype

```
UE_API bool FBlueprintEditor::CanOpenBlueprintDebugger() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043030)

<a id="sym-1046636"></a>

## FBlueprintEditor::GetCurrentlySelectedPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 895 · prototype

```
UE_API UEdGraphPin * FBlueprintEditor::GetCurrentlySelectedPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043164)

Комментарий исходника

```
Utility helper to get the currently hovered pin in the currently visible graph, or nullptr if there isn't one
```

<a id="sym-1046637"></a>

## FBlueprintEditor::OnPromoteToVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 898 · prototype

```
UE_API void FBlueprintEditor::OnPromoteToVariable(bool bInToMemberVariable)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043053)

Комментарий исходника

```
UI Action functionality
```

<a id="sym-1046638"></a>

## FBlueprintEditor::CanPromoteToVariable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 899 · prototype

```
UE_API bool FBlueprintEditor::CanPromoteToVariable(bool bInToMemberVariable) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043054)

<a id="sym-1046639"></a>

## FBlueprintEditor::OnSplitStructPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 901 · prototype

```
UE_API void FBlueprintEditor::OnSplitStructPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043055)

<a id="sym-1046640"></a>

## FBlueprintEditor::CanSplitStructPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 902 · prototype

```
UE_API bool FBlueprintEditor::CanSplitStructPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043056)

<a id="sym-1046641"></a>

## FBlueprintEditor::OnRecombineStructPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 904 · prototype

```
UE_API void FBlueprintEditor::OnRecombineStructPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043057)

<a id="sym-1046642"></a>

## FBlueprintEditor::CanRecombineStructPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 905 · prototype

```
UE_API bool FBlueprintEditor::CanRecombineStructPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043058)

<a id="sym-1046643"></a>

## FBlueprintEditor::OnAddExecutionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 907 · prototype

```
UE_API void FBlueprintEditor::OnAddExecutionPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043059)

<a id="sym-1046644"></a>

## FBlueprintEditor::CanAddExecutionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 908 · prototype

```
UE_API bool FBlueprintEditor::CanAddExecutionPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043060)

<a id="sym-1046645"></a>

## FBlueprintEditor::OnInsertExecutionPinBefore

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 910 · prototype

```
UE_API void FBlueprintEditor::OnInsertExecutionPinBefore()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043061)

<a id="sym-1046646"></a>

## FBlueprintEditor::OnInsertExecutionPinAfter

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 911 · prototype

```
UE_API void FBlueprintEditor::OnInsertExecutionPinAfter()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043062)

<a id="sym-1046647"></a>

## FBlueprintEditor::OnInsertExecutionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 912 · prototype

```
UE_API void FBlueprintEditor::OnInsertExecutionPin(EPinInsertPosition Position)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043063)

<a id="sym-1046648"></a>

## FBlueprintEditor::CanInsertExecutionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 913 · prototype

```
UE_API bool FBlueprintEditor::CanInsertExecutionPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043064)

<a id="sym-1046649"></a>

## FBlueprintEditor::OnRemoveExecutionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 915 · prototype

```
UE_API void FBlueprintEditor::OnRemoveExecutionPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043065)

<a id="sym-1046650"></a>

## FBlueprintEditor::CanRemoveExecutionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 916 · prototype

```
UE_API bool FBlueprintEditor::CanRemoveExecutionPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043066)

<a id="sym-1046651"></a>

## FBlueprintEditor::OnRemoveThisStructVarPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 918 · prototype

```
UE_API void FBlueprintEditor::OnRemoveThisStructVarPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043067)

<a id="sym-1046652"></a>

## FBlueprintEditor::CanRemoveThisStructVarPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 919 · prototype

```
UE_API bool FBlueprintEditor::CanRemoveThisStructVarPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043068)

<a id="sym-1046653"></a>

## FBlueprintEditor::OnRemoveOtherStructVarPins

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 921 · prototype

```
UE_API void FBlueprintEditor::OnRemoveOtherStructVarPins()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043069)

<a id="sym-1046654"></a>

## FBlueprintEditor::CanRemoveOtherStructVarPins

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 922 · prototype

```
UE_API bool FBlueprintEditor::CanRemoveOtherStructVarPins() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043070)

<a id="sym-1046655"></a>

## FBlueprintEditor::OnRestoreAllStructVarPins

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 924 · prototype

```
UE_API void FBlueprintEditor::OnRestoreAllStructVarPins()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043071)

<a id="sym-1046656"></a>

## FBlueprintEditor::CanRestoreAllStructVarPins

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 925 · prototype

```
UE_API bool FBlueprintEditor::CanRestoreAllStructVarPins() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043072)

<a id="sym-1046657"></a>

## FBlueprintEditor::OnResetPinToDefaultValue

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 927 · prototype

```
UE_API void FBlueprintEditor::OnResetPinToDefaultValue()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043073)

<a id="sym-1046658"></a>

## FBlueprintEditor::CanResetPinToDefaultValue

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 928 · prototype

```
UE_API bool FBlueprintEditor::CanResetPinToDefaultValue() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043074)

<a id="sym-1046659"></a>

## FBlueprintEditor::OnAddOptionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 930 · prototype

```
UE_API void FBlueprintEditor::OnAddOptionPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043075)

<a id="sym-1046660"></a>

## FBlueprintEditor::CanAddOptionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 931 · prototype

```
UE_API bool FBlueprintEditor::CanAddOptionPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043076)

<a id="sym-1046661"></a>

## FBlueprintEditor::OnRemoveOptionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 933 · prototype

```
UE_API void FBlueprintEditor::OnRemoveOptionPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043077)

<a id="sym-1046662"></a>

## FBlueprintEditor::CanRemoveOptionPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 934 · prototype

```
UE_API bool FBlueprintEditor::CanRemoveOptionPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043078)

<a id="sym-1046663"></a>

## FBlueprintEditor::OnGetPinType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 937 · prototype

```
UE_API FEdGraphPinType FBlueprintEditor::OnGetPinType(UEdGraphPin * SelectedPin) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043080)

Комментарий исходника

```
Functions for handling the changing of the pin's type (PinCategory, PinSubCategory, etc)
```

<a id="sym-1046664"></a>

## FBlueprintEditor::OnChangePinType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 938 · prototype

```
UE_API void FBlueprintEditor::OnChangePinType()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043079)

<a id="sym-1046665"></a>

## FBlueprintEditor::OnChangePinTypeFinished

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 939 · prototype

```
UE_API void FBlueprintEditor::OnChangePinTypeFinished(const FEdGraphPinType & PinType,UEdGraphPin * SelectedPin)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043081)

<a id="sym-1046666"></a>

## FBlueprintEditor::CanChangePinType

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 940 · prototype

```
UE_API bool FBlueprintEditor::CanChangePinType() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043082)

<a id="sym-1046667"></a>

## FBlueprintEditor::OnAddParentNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 942 · prototype

```
UE_API void FBlueprintEditor::OnAddParentNode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043083)

<a id="sym-1046668"></a>

## FBlueprintEditor::CanAddParentNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 943 · prototype

```
UE_API bool FBlueprintEditor::CanAddParentNode() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043084)

<a id="sym-1046669"></a>

## FBlueprintEditor::OnCreateMatchingFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 945 · prototype

```
UE_API void FBlueprintEditor::OnCreateMatchingFunction()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043085)

<a id="sym-1046670"></a>

## FBlueprintEditor::CanCreateMatchingFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 946 · prototype

```
UE_API bool FBlueprintEditor::CanCreateMatchingFunction() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043086)

<a id="sym-1046671"></a>

## FBlueprintEditor::OnEnableBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 948 · prototype

```
UE_API void FBlueprintEditor::OnEnableBreakpoint()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043095)

<a id="sym-1046672"></a>

## FBlueprintEditor::CanEnableBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 949 · prototype

```
UE_API bool FBlueprintEditor::CanEnableBreakpoint() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043096)

<a id="sym-1046673"></a>

## FBlueprintEditor::OnToggleBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 951 · prototype

```
UE_API void FBlueprintEditor::OnToggleBreakpoint()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043087)

<a id="sym-1046674"></a>

## FBlueprintEditor::CanToggleBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 952 · prototype

```
UE_API bool FBlueprintEditor::CanToggleBreakpoint() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043088)

<a id="sym-1046675"></a>

## FBlueprintEditor::OnDisableBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 954 · prototype

```
UE_API void FBlueprintEditor::OnDisableBreakpoint()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043093)

<a id="sym-1046676"></a>

## FBlueprintEditor::CanDisableBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 955 · prototype

```
UE_API bool FBlueprintEditor::CanDisableBreakpoint() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043094)

<a id="sym-1046677"></a>

## FBlueprintEditor::OnAddBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 957 · prototype

```
UE_API void FBlueprintEditor::OnAddBreakpoint()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043089)

<a id="sym-1046678"></a>

## FBlueprintEditor::CanAddBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 958 · prototype

```
UE_API bool FBlueprintEditor::CanAddBreakpoint() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043090)

<a id="sym-1046679"></a>

## FBlueprintEditor::OnRemoveBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 960 · prototype

```
UE_API void FBlueprintEditor::OnRemoveBreakpoint()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043091)

<a id="sym-1046680"></a>

## FBlueprintEditor::CanRemoveBreakpoint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 961 · prototype

```
UE_API bool FBlueprintEditor::CanRemoveBreakpoint() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043092)

<a id="sym-1046681"></a>

## FBlueprintEditor::OnCollapseNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 963 · prototype

```
UE_API void FBlueprintEditor::OnCollapseNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043098)

<a id="sym-1046682"></a>

## FBlueprintEditor::CanCollapseNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 964 · prototype

```
UE_API bool FBlueprintEditor::CanCollapseNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043099)

<a id="sym-1046683"></a>

## FBlueprintEditor::OnCollapseSelectionToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 966 · prototype

```
UE_API void FBlueprintEditor::OnCollapseSelectionToFunction()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043100)

<a id="sym-1046684"></a>

## FBlueprintEditor::CanCollapseSelectionToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 967 · prototype

```
UE_API bool FBlueprintEditor::CanCollapseSelectionToFunction() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043102)

<a id="sym-1046685"></a>

## FBlueprintEditor::OnCollapseSelectionToMacro

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 969 · prototype

```
UE_API void FBlueprintEditor::OnCollapseSelectionToMacro()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043103)

<a id="sym-1046686"></a>

## FBlueprintEditor::CanCollapseSelectionToMacro

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 970 · prototype

```
UE_API bool FBlueprintEditor::CanCollapseSelectionToMacro() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043105)

<a id="sym-1046687"></a>

## FBlueprintEditor::OnPromoteSelectionToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 972 · prototype

```
UE_API void FBlueprintEditor::OnPromoteSelectionToFunction()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043106)

<a id="sym-1046688"></a>

## FBlueprintEditor::CanPromoteSelectionToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 973 · prototype

```
UE_API bool FBlueprintEditor::CanPromoteSelectionToFunction() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043107)

<a id="sym-1046689"></a>

## FBlueprintEditor::OnPromoteSelectionToMacro

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 975 · prototype

```
UE_API void FBlueprintEditor::OnPromoteSelectionToMacro()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043108)

<a id="sym-1046690"></a>

## FBlueprintEditor::CanPromoteSelectionToMacro

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 976 · prototype

```
UE_API bool FBlueprintEditor::CanPromoteSelectionToMacro() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043109)

<a id="sym-1046691"></a>

## FBlueprintEditor::OnExpandNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 978 · prototype

```
UE_API void FBlueprintEditor::OnExpandNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043110)

<a id="sym-1046692"></a>

## FBlueprintEditor::CanExpandNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 979 · prototype

```
UE_API bool FBlueprintEditor::CanExpandNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043111)

<a id="sym-1046693"></a>

## FBlueprintEditor::OnOpenSelectedNodesInNewTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 981 · prototype

```
UE_API void FBlueprintEditor::OnOpenSelectedNodesInNewTab()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043112)

<a id="sym-1046694"></a>

## FBlueprintEditor::CanOpenSelectedNodesInNewTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 982 · prototype

```
UE_API bool FBlueprintEditor::CanOpenSelectedNodesInNewTab() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043113)

<a id="sym-1046695"></a>

## FBlueprintEditor::MoveNodesToAveragePos

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 991 · prototype

```
UE_API void FBlueprintEditor::MoveNodesToAveragePos(TSet<UEdGraphNode * > & AverageNodes,FVector2D SourcePos,bool bExpandedNodesNeedUniqueGuid=false) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043114)

Комментарий исходника

```
Move the given set of nodes to an average spot near the Source position

@param AverageNodes					The nodes to move
@param SourcePos						The source position used to average the nodes around
@param bExpandedNodesNeedUniqueGuid	If true then a new Guid will be generated for each node in the set
```

<a id="sym-1046696"></a>

## FBlueprintEditor::OnConvertFunctionToEvent

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 993 · prototype

```
UE_API void FBlueprintEditor::OnConvertFunctionToEvent()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043116)

<a id="sym-1046697"></a>

## FBlueprintEditor::ConvertFunctionIfValid

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 997 · prototype

```
UE_API bool FBlueprintEditor::ConvertFunctionIfValid(UK2Node_FunctionEntry * FuncEntryNode)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043117)

Комментарий исходника

```
Converts the given function entry node to an event if it passes validation
```

<a id="sym-1046698"></a>

## FBlueprintEditor::ConvertEventIfValid

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1000 · prototype

```
UE_API bool FBlueprintEditor::ConvertEventIfValid(UK2Node_Event * EventToConv)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043121)

Комментарий исходника

```
Converts the given event node to a function graph on this blueprint if it passes validation
```

<a id="sym-1046699"></a>

## FBlueprintEditor::CanConvertFunctionToEvent

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1007 · prototype

```
UE_API bool FBlueprintEditor::CanConvertFunctionToEvent() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043115)

Комментарий исходника

```
Callback function for the context menu on a node to determine if a function 
could possibly be converted to an event
```

<a id="sym-1046700"></a>

## FBlueprintEditor::ConvertFunctionToEvent

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1015 · prototype

```
UE_API void FBlueprintEditor::ConvertFunctionToEvent(UK2Node_FunctionEntry * SelectedCallFunctionNode)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043118)

Комментарий исходника

```
Given a function node, move all nodes from the function out of the function graph,
create an event with the same function name, and connect nodes to that event. 

@param SelectedCallFunctionNode	The function node to convert to an event
```

<a id="sym-1046701"></a>

## FBlueprintEditor::OnConvertEventToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1017 · prototype

```
UE_API void FBlueprintEditor::OnConvertEventToFunction()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043122)

<a id="sym-1046702"></a>

## FBlueprintEditor::ConvertEventToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1018 · prototype

```
UE_API void FBlueprintEditor::ConvertEventToFunction(UK2Node_Event * SelectedEventNode)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043123)

<a id="sym-1046703"></a>

## FBlueprintEditor::CanConvertEventToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1019 · prototype

```
UE_API bool FBlueprintEditor::CanConvertEventToFunction() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043120)

<a id="sym-1046704"></a>

## FBlueprintEditor::GetAllConnectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1027 · prototype

```
UE_API TArray<UEdGraphNode * > FBlueprintEditor::GetAllConnectedNodes(UEdGraphNode * const Node) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043124)

Комментарий исходника

```
Get all connected nodes and add them to a set of out nodes

@param Node		The node to get all connects to 
@return	TArray of all connected nodes
```

<a id="sym-1046705"></a>

## FBlueprintEditor::OnAlignTop

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1029 · prototype

```
UE_API void FBlueprintEditor::OnAlignTop()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043125)

<a id="sym-1046706"></a>

## FBlueprintEditor::OnAlignMiddle

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1030 · prototype

```
UE_API void FBlueprintEditor::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043126)

<a id="sym-1046707"></a>

## FBlueprintEditor::OnAlignBottom

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1031 · prototype

```
UE_API void FBlueprintEditor::OnAlignBottom()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043127)

<a id="sym-1046708"></a>

## FBlueprintEditor::OnAlignLeft

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1032 · prototype

```
UE_API void FBlueprintEditor::OnAlignLeft()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043128)

<a id="sym-1046709"></a>

## FBlueprintEditor::OnAlignCenter

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1033 · prototype

```
UE_API void FBlueprintEditor::OnAlignCenter()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043129)

<a id="sym-1046710"></a>

## FBlueprintEditor::OnAlignRight

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1034 · prototype

```
UE_API void FBlueprintEditor::OnAlignRight()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043130)

<a id="sym-1046711"></a>

## FBlueprintEditor::OnStraightenConnections

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1036 · prototype

```
UE_API void FBlueprintEditor::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043131)

<a id="sym-1046712"></a>

## FBlueprintEditor::OnDistributeNodesH

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1038 · prototype

```
UE_API void FBlueprintEditor::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043132)

<a id="sym-1046713"></a>

## FBlueprintEditor::OnDistributeNodesV

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1039 · prototype

```
UE_API void FBlueprintEditor::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043133)

<a id="sym-1046714"></a>

## FBlueprintEditor::OnStackNodesH

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1041 · prototype

```
UE_API void FBlueprintEditor::OnStackNodesH()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043134)

<a id="sym-1046715"></a>

## FBlueprintEditor::OnStackNodesV

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1042 · prototype

```
UE_API void FBlueprintEditor::OnStackNodesV()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043135)

<a id="sym-1046716"></a>

## FBlueprintEditor::SelectAllNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1044 · prototype

```
UE_API void FBlueprintEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043136)

<a id="sym-1046717"></a>

## FBlueprintEditor::CanSelectAllNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1045 · prototype

```
UE_API bool FBlueprintEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043137)

<a id="sym-1046718"></a>

## FBlueprintEditor::DeleteSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1047 · prototype

```
UE_API void FBlueprintEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043138)

<a id="sym-1046719"></a>

## FBlueprintEditor::CanDeleteNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1048 · prototype

```
UE_API bool FBlueprintEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043141)

<a id="sym-1046720"></a>

## FBlueprintEditor::ReconnectExecPins

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1056 · prototype

```
UE_API void FBlueprintEditor::ReconnectExecPins(class UK2Node * Node)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043140)

Комментарий исходника

```
Given a node, make connections from anything connected to it's input pin to
anything connected to it's "then" pins. Only works on impure nodes with single exec/then pins.

@param Node	The node to reconnect
```

<a id="sym-1046721"></a>

## FBlueprintEditor::DeleteSelectedDuplicatableNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1058 · prototype

```
UE_API void FBlueprintEditor::DeleteSelectedDuplicatableNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043142)

<a id="sym-1046722"></a>

## FBlueprintEditor::CutSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1060 · prototype

```
UE_API void FBlueprintEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043143)

<a id="sym-1046723"></a>

## FBlueprintEditor::CanCutNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1061 · prototype

```
UE_API bool FBlueprintEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043144)

<a id="sym-1046724"></a>

## FBlueprintEditor::CopySelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1063 · prototype

```
UE_API void FBlueprintEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043145)

<a id="sym-1046725"></a>

## FBlueprintEditor::CanCopyNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1064 · prototype

```
UE_API bool FBlueprintEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043146)

<a id="sym-1046726"></a>

## FBlueprintEditor::PasteNodesHere

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1067 · prototype

```
UE_API void FBlueprintEditor::PasteNodesHere(class UEdGraph * DestinationGraph,const FVector2f & GraphLocation)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043154)

Комментарий исходника

```
Paste on graph at specific location
```

<a id="sym-1046727"></a>

## FBlueprintEditor::PasteGeneric

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1070 · prototype

```
UE_API void FBlueprintEditor::PasteGeneric()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043155)

Комментарий исходника

```
Paste Variable Definition or Nodes
```

<a id="sym-1046728"></a>

## FBlueprintEditor::CanPasteGeneric

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1071 · prototype

```
UE_API bool FBlueprintEditor::CanPasteGeneric() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043156)

<a id="sym-1046729"></a>

## FBlueprintEditor::PasteNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1073 · prototype

```
UE_API void FBlueprintEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043147)

<a id="sym-1046730"></a>

## FBlueprintEditor::CanPasteNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1074 · prototype

```
UE_API bool FBlueprintEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043157)

<a id="sym-1046731"></a>

## FBlueprintEditor::DuplicateNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1076 · prototype

```
UE_API void FBlueprintEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043158)

<a id="sym-1046732"></a>

## FBlueprintEditor::CanDuplicateNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1077 · prototype

```
UE_API bool FBlueprintEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043159)

<a id="sym-1046733"></a>

## FBlueprintEditor::OnSelectReferenceInLevel

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1079 · prototype

```
UE_API void FBlueprintEditor::OnSelectReferenceInLevel()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043162)

<a id="sym-1046734"></a>

## FBlueprintEditor::CanSelectReferenceInLevel

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1080 · prototype

```
UE_API bool FBlueprintEditor::CanSelectReferenceInLevel() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043163)

<a id="sym-1046735"></a>

## FBlueprintEditor::OnAssignReferencedActor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1082 · prototype

```
UE_API void FBlueprintEditor::OnAssignReferencedActor()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043160)

<a id="sym-1046736"></a>

## FBlueprintEditor::CanAssignReferencedActor

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1083 · prototype

```
UE_API bool FBlueprintEditor::CanAssignReferencedActor() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043161)

<a id="sym-1046737"></a>

## FBlueprintEditor::OnStartWatchingPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1085 · prototype

```
UE_API void FBlueprintEditor::OnStartWatchingPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043175)

<a id="sym-1046738"></a>

## FBlueprintEditor::CanStartWatchingPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1086 · prototype

```
UE_API bool FBlueprintEditor::CanStartWatchingPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043176)

<a id="sym-1046739"></a>

## FBlueprintEditor::OnStopWatchingPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1088 · prototype

```
UE_API void FBlueprintEditor::OnStopWatchingPin()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043177)

<a id="sym-1046740"></a>

## FBlueprintEditor::CanStopWatchingPin

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1089 · prototype

```
UE_API bool FBlueprintEditor::CanStopWatchingPin() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043178)

<a id="sym-1046741"></a>

## FBlueprintEditor::ToggleSaveIntermediateBuildProducts

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1091 · prototype

```
UE_API void FBlueprintEditor::ToggleSaveIntermediateBuildProducts()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043203)

<a id="sym-1046742"></a>

## FBlueprintEditor::GetSaveIntermediateBuildProducts

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1092 · prototype

```
UE_API bool FBlueprintEditor::GetSaveIntermediateBuildProducts() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043204)

<a id="sym-1046743"></a>

## FBlueprintEditor::OnListObjectsReferencedByClass

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1094 · prototype

```
UE_API void FBlueprintEditor::OnListObjectsReferencedByClass()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043227)

<a id="sym-1046744"></a>

## FBlueprintEditor::OnListObjectsReferencedByBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1095 · prototype

```
UE_API void FBlueprintEditor::OnListObjectsReferencedByBlueprint()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043228)

<a id="sym-1046745"></a>

## FBlueprintEditor::OnRepairCorruptedBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1096 · prototype

```
UE_API void FBlueprintEditor::OnRepairCorruptedBlueprint()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043229)

<a id="sym-1046746"></a>

## FBlueprintEditor::OnNodeDoubleClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1098 · prototype

```
UE_API void FBlueprintEditor::OnNodeDoubleClicked(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043205)

<a id="sym-1046747"></a>

## FBlueprintEditor::OnEditTabClosed

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1100 · prototype

```
UE_API void FBlueprintEditor::OnEditTabClosed(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043264)

<a id="sym-1046748"></a>

## FBlueprintEditor::GetBoundsForSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1102 · prototype

```
UE_API bool FBlueprintEditor::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043259)

<a id="sym-1046749"></a>

## FBlueprintEditor::ExtractEventTemplateForFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1113 · prototype

```
UE_API void FBlueprintEditor::ExtractEventTemplateForFunction(class UK2Node_CustomEvent * InCustomEvent,UEdGraphNode * InGatewayNode,class UK2Node_EditablePinBase * InEntryNode,class UK2Node_EditablePinBase * InResultNode,TSet<UEdGraphNode * > & InCollapsableNodes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043206)

Комментарий исходника

```
Pulls out the pins to use as a template when collapsing a selection to a function with a custom event involved.

@param InCustomEvent				The custom event used as a template
@param InGatewayNode				The node replacing the selection of nodes
@param InEntryNode				The entry node in the graph
@param InResultNode				The result node in the graph
@param InCollapsableNodes		The selection of nodes being collapsed
```

<a id="sym-1046750"></a>

## FBlueprintEditor::CollapseNodesIntoGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1125 · prototype

```
UE_API void FBlueprintEditor::CollapseNodesIntoGraph(UEdGraphNode * InGatewayNode,class UK2Node_EditablePinBase * InEntryNode,class UK2Node_EditablePinBase * InResultNode,UEdGraph * InSourceGraph,UEdGraph * InDestinationGraph,TSet<UEdGraphNode * > & InCollapsableNodes,bool bCanDiscardEmptyReturnNode,bool bCanHaveWeakObjPtrParam)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043211)

Комментарий исходника

```
Collapses a selection of nodes into a graph for composite, function, or macro nodes.

@param InGatewayNode				The node replacing the selection of nodes
@param InEntryNode				The entry node in the graph
@param InResultNode				The result node in the graph
@param InSourceGraph				The graph the selection is from
@param InDestinationGraph		The destination graph to move the selected nodes to
@param InCollapsableNodes		The selection of nodes being collapsed
```

<a id="sym-1046751"></a>

## FBlueprintEditor::CollapseNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1128 · prototype

```
UE_API void FBlueprintEditor::CollapseNodes(TSet<class UEdGraphNode * > & InCollapsableNodes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043212)

Комментарий исходника

```
Called when a selection of nodes are being collapsed into a sub-graph
```

<a id="sym-1046752"></a>

## FBlueprintEditor::CollapseSelectionToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1131 · prototype

```
UE_API UEdGraph * FBlueprintEditor::CollapseSelectionToFunction(TSharedPtr<SGraphEditor> InRootGraph,TSet<class UEdGraphNode * > & InCollapsableNodes,UEdGraphNode * & OutFunctionNode)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043213)

Комментарий исходника

```
Called when a selection of nodes are being collapsed into a function
```

<a id="sym-1046753"></a>

## FBlueprintEditor::CollapseSelectionToMacro

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1134 · prototype

```
UE_API UEdGraph * FBlueprintEditor::CollapseSelectionToMacro(TSharedPtr<SGraphEditor> InRootGraph,TSet<class UEdGraphNode * > & InCollapsableNodes,UEdGraphNode * & OutMacroNode)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043214)

Комментарий исходника

```
Called when a selection of nodes are being collapsed into a macro
```

<a id="sym-1046754"></a>

## FBlueprintEditor::CanCollapseSelectionToFunction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1143 · prototype

```
UE_API bool FBlueprintEditor::CanCollapseSelectionToFunction(TSet<class UEdGraphNode * > & InSelection) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043101)

Комментарий исходника

```
Called when a selection of nodes is being collapsed into a function

@param InSelection		The selection to check

@return					Returns TRUE if the selection can be promoted to a function
```

<a id="sym-1046755"></a>

## FBlueprintEditor::CanCollapseSelectionToMacro

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1152 · prototype

```
UE_API bool FBlueprintEditor::CanCollapseSelectionToMacro(TSet<class UEdGraphNode * > & InSelection) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043104)

Комментарий исходника

```
Called when a selection of nodes is being collapsed into a macro

@param InSelection		The selection to check

@return					Returns TRUE if the selection can be promoted to a macro
```

<a id="sym-1046756"></a>

## FBlueprintEditor::ExpandNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1156 · prototype

```
UE_API void FBlueprintEditor::ExpandNode(UEdGraphNode * InNodeToExpand,UEdGraph * InSourceGraph,TSet<UEdGraphNode * > & OutExpandedNodes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043216)

Комментарий исходника

```
Expands passed in node
```

<a id="sym-1046757"></a>

## FBlueprintEditor::MoveNodesToGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1169 · prototype

```
UE_API void FBlueprintEditor::MoveNodesToGraph(TArray<UEdGraphNode * > & SourceNodes,UEdGraph * DestinationGraph,TSet<UEdGraphNode * > & OutExpandedNodes,UEdGraphNode ** OutEntry,UEdGraphNode ** OutResult,const bool bIsCollapsedGraph=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043217)

Комментарий исходника

```
Move every node from the source graph to the destination graph. Add Each node that is moved to the OutExpandedNodes set.
If the source graph is a function graph, keep track of the entry and result nodes in the given Out Parameters. 

@param SourceNodes		Nodes to move
@param DestinationGraph	Graph to move nodes to
@param OutExpandedNodes	Set of each node that was moved from the source to destination graph
@param OutEntry			Pointer to the function entry node
@param OutResult			Pointer to the function result node
@param bIsCollapsedGraph	Whether or not the source graph is collapsed
```

<a id="sym-1046758"></a>

## FBlueprintEditor::OnStartEditingDefaultsClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1172 · prototype

```
UE_API void FBlueprintEditor::OnStartEditingDefaultsClicked()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043226)

Комментарий исходника

```
Start editing the defaults for this blueprint
```

<a id="sym-1046759"></a>

## FBlueprintEditor::CreateDefaultTabContents

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1175 · prototype

```
UE_API void FBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042966)

Комментарий исходника

```
Creates the widgets that go into the tabs (note: does not create the tabs themselves) *
```

<a id="sym-1046760"></a>

## FBlueprintEditor::CreateDefaultCommands

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1178 · prototype

```
UE_API void FBlueprintEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042969)

Комментарий исходника

```
Create Default Commands *
```

<a id="sym-1046761"></a>

## FBlueprintEditor::DeleteUnusedVariables_OnClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1181 · prototype

```
UE_API void FBlueprintEditor::DeleteUnusedVariables_OnClicked()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043021)

Комментарий исходника

```
Called when DeleteUnusedVariables button is clicked
```

<a id="sym-1046762"></a>

## FBlueprintEditor::FindInBlueprints_OnClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1184 · prototype

```
UE_API void FBlueprintEditor::FindInBlueprints_OnClicked()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043022)

Комментарий исходника

```
Called when Find In Blueprints menu is opened is clicked
```

<a id="sym-1046763"></a>

## FBlueprintEditor::NotifyPreChange

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1187 · prototype

```
UE_API void FBlueprintEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043242)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-1046764"></a>

## FBlueprintEditor::NotifyPostChange

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1188 · prototype

```
UE_API void FBlueprintEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043243)

<a id="sym-1046765"></a>

## FBlueprintEditor::ShouldShowPublicViewControl

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1192 · prototype

```
UE_API bool FBlueprintEditor::ShouldShowPublicViewControl() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043244)

Комментарий исходника

```
Callback to determine visibility of the public view checkbox in the Defaults editor
```

<a id="sym-1046766"></a>

## FBlueprintEditor::OnFinishedChangingProperties

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1195 · prototype

```
UE_API void FBlueprintEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043245)

Комментарий исходника

```
Callback when properties have finished being handled
```

<a id="sym-1046767"></a>

## FBlueprintEditor::OnRenameNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1198 · prototype

```
UE_API void FBlueprintEditor::OnRenameNode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043260)

Комментарий исходника

```
On starting to rename node
```

<a id="sym-1046768"></a>

## FBlueprintEditor::CanRenameNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1199 · prototype

```
UE_API bool FBlueprintEditor::CanRenameNodes() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043261)

<a id="sym-1046769"></a>

## FBlueprintEditor::OnNodeVerifyTitleCommit

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1202 · prototype

```
UE_API bool FBlueprintEditor::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043262)

Комментарий исходника

```
Called when a node's title is being committed for a rename so it can be verified
```

<a id="sym-1046770"></a>

## FBlueprintEditor::LoadLibrariesFromAssetRegistry

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1205 · prototype

```
UE_API void FBlueprintEditor::LoadLibrariesFromAssetRegistry()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042930)

Комментарий исходника

```
Load macro & function blueprint libraries from asset registry
```

<a id="sym-1046771"></a>

## FBlueprintEditor::PostUndo

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1208 · prototype

```
UE_API void FBlueprintEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042997)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1046772"></a>

## FBlueprintEditor::PostRedo

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1209 · prototype

```
UE_API void FBlueprintEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042998)

<a id="sym-1046773"></a>

## FBlueprintEditor::SetupGraphEditorEvents

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1213 · prototype

```
UE_API void FBlueprintEditor::SetupGraphEditorEvents(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042922)

Комментарий исходника

```
Setup all the events that the graph editor can handle
```

<a id="sym-1046774"></a>

## FBlueprintEditor::GetCurrentGraphAppearance

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1216 · prototype

```
UE_API FGraphAppearanceInfo FBlueprintEditor::GetCurrentGraphAppearance() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042923)

Комментарий исходника

```
Get the graph appearance of the currently focused graph
```

<a id="sym-1046775"></a>

## FBlueprintEditor::GetGraphAppearance

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1219 · prototype

```
UE_API FGraphAppearanceInfo FBlueprintEditor::GetGraphAppearance(class UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042924)

Комментарий исходника

```
Get the graph appearance of a specific graph, GetCurrentGraphAppearance() uses the currently focused graph.
```

<a id="sym-1046776"></a>

## FBlueprintEditor::GetDefaultSchemaClass

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1222 · prototype

```
UE_API TSubclassOf<UEdGraphSchema> FBlueprintEditor::GetDefaultSchemaClass() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043240)

Комментарий исходника

```
Whenever new graphs need to be created it will use this schema by default.
```

<a id="sym-1046777"></a>

## FBlueprintEditor::TryInvokingDetailsTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1225 · prototype

```
UE_API void FBlueprintEditor::TryInvokingDetailsTab(bool bFlash=true)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043297)

Комментарий исходника

```
Attempts to invoke the details tab if it's currently possible to.
```

<a id="sym-1046778"></a>

## FBlueprintEditor::OnGraphEditorQuickJump

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1228 · prototype

```
UE_API void FBlueprintEditor::OnGraphEditorQuickJump(int32 BookmarkIndex)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043304)

Комментарий исходника

```
Handles activation of a graph editor "quick jump" command
```

<a id="sym-1046779"></a>

## FBlueprintEditor::SetGraphEditorQuickJump

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1231 · prototype

```
UE_API void FBlueprintEditor::SetGraphEditorQuickJump(int32 BookmarkIndex)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043302)

Комментарий исходника

```
Binds a graph editor "quick jump" to the command at the given index
```

<a id="sym-1046780"></a>

## FBlueprintEditor::ClearGraphEditorQuickJump

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1234 · prototype

```
UE_API void FBlueprintEditor::ClearGraphEditorQuickJump(int32 BookmarkIndex)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043303)

Комментарий исходника

```
Unbinds a graph editor "quick jump" from the command at the given index
```

<a id="sym-1046781"></a>

## FBlueprintEditor::ClearAllGraphEditorQuickJumps

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1237 · prototype

```
UE_API void FBlueprintEditor::ClearAllGraphEditorQuickJumps()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043305)

Комментарий исходника

```
Unbinds all graph editor "quick jump" commands
```

<a id="sym-1046782"></a>

## FBlueprintEditor::CreateGraphTitleBarWidget

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1240 · prototype

```
UE_API TSharedRef<SWidget> FBlueprintEditor::CreateGraphTitleBarWidget(TSharedRef<FTabInfo> InTabInfo,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042920)

Комментарий исходника

```
Create a graph title bar widget
```

<a id="sym-1046783"></a>

## FBlueprintEditor::CanRecompileModules

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1245 · prototype

```
UE_API bool FBlueprintEditor::CanRecompileModules()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043273)

Комментарий исходника

```
Returns true if modules can be recompiled
```

<a id="sym-1046784"></a>

## FBlueprintEditor::OnEditTunnel

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1248 · prototype

```
UE_API void FBlueprintEditor::OnEditTunnel()
```

Комментарий исходника

```
User wants to edit tunnel via function editor
```

<a id="sym-1046785"></a>

## FBlueprintEditor::OnCreateComment

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1253 · prototype

```
UE_API void FBlueprintEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043274)

Комментарий исходника

```
Create comment node on graph
```

<a id="sym-1046786"></a>

## FBlueprintEditor::OnCreateCustomEvent

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1256 · prototype

```
UE_API void FBlueprintEditor::OnCreateCustomEvent()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043275)

Комментарий исходника

```
Create custom event node on graph
```

<a id="sym-1046787"></a>

## FBlueprintEditor::CreateGraphEditorWidget

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1259 · prototype

```
UE_API TSharedRef<SGraphEditor> FBlueprintEditor::CreateGraphEditorWidget(TSharedRef<class FTabInfo> InTabInfo,class UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042921)

Комментарий исходника

```
Create new graph editor widget for the supplied document container
```

<a id="sym-1046788"></a>

## FBlueprintEditor::OnChangeBreadCrumbGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1264 · prototype

```
UE_API void FBlueprintEditor::OnChangeBreadCrumbGraph(class UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042925)

Комментарий исходника

```
Helper to move focused graph when clicking on graph breadcrumb
```

<a id="sym-1046789"></a>

## FBlueprintEditor::IsASubGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1267 · prototype

```
UE_API bool FBlueprintEditor::IsASubGraph(const class UEdGraph * GraphPtr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042883)

Комментарий исходника

```
Function to check whether the give graph is a subgraph
```

<a id="sym-1046790"></a>

## FBlueprintEditor::CreateSubobjectEditors

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1270 · prototype

```
UE_API void FBlueprintEditor::CreateSubobjectEditors()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042967)

Комментарий исходника

```
Creates the Subobject Editor tree component view and the Subobject Viewport.
```

<a id="sym-1046791"></a>

## FBlueprintEditor::OnLogTokenClicked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1273 · prototype

```
UE_API void FBlueprintEditor::OnLogTokenClicked(const TSharedRef<class IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042968)

Комментарий исходника

```
Callback when a token is clicked on in the compiler results log
```

<a id="sym-1046792"></a>

## FBlueprintEditor::NavigateTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1276 · prototype

```
UE_API void FBlueprintEditor::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043267)

Комментарий исходника

```
Helper function to navigate the current tab
```

<a id="sym-1046793"></a>

## FBlueprintEditor::OnFindReferences

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1279 · prototype

```
UE_API void FBlueprintEditor::OnFindReferences(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043277)

Комментарий исходника

```
Find all references of the selected node.
```

<a id="sym-1046794"></a>

## FBlueprintEditor::CanFindReferences

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1282 · prototype

```
UE_API bool FBlueprintEditor::CanFindReferences()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043278)

Комментарий исходника

```
Checks if we can currently find all references of the node selection.
```

<a id="sym-1046795"></a>

## FBlueprintEditor::OnDisallowedPinConnection

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1285 · prototype

```
UE_API void FBlueprintEditor::OnDisallowedPinConnection(const class UEdGraphPin * PinA,const class UEdGraphPin * PinB)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043174)

Комментарий исходника

```
Called when the user generates a warning tooltip because a connection was invalid
```

<a id="sym-1046796"></a>

## FBlueprintEditor::IsEditingAnimGraph

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1292 · prototype

```
UE_API bool FBlueprintEditor::IsEditingAnimGraph() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043288)

Комментарий исходника

```
Checks to see if the focused Graph-Editor is focused on a animation graph or not.

@return True if GraphEdPtr's current graph is an animation graph, false if not.
```

<a id="sym-1046797"></a>

## FBlueprintEditor::IsFocusedGraphEditable

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1295 · prototype

```
UE_API bool FBlueprintEditor::IsFocusedGraphEditable() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043296)

Комментарий исходника

```
Returns whether the currently focused graph is editable or not
```

<a id="sym-1046798"></a>

## FBlueprintEditor::OnGoToDefinition

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1298 · prototype

```
UE_API void FBlueprintEditor::OnGoToDefinition()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043180)

Комментарий исходника

```
Called when the user wants to jump to a node's definition
```

<a id="sym-1046799"></a>

## FBlueprintEditor::CanGoToDefinition

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1301 · prototype

```
UE_API bool FBlueprintEditor::CanGoToDefinition() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043179)

Комментарий исходника

```
Checks to see if it is possible to jump to the selected node's definition.
```

<a id="sym-1046800"></a>

## FBlueprintEditor::OnGoToDocumentation

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1304 · prototype

```
UE_API void FBlueprintEditor::OnGoToDocumentation()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043183)

Комментарий исходника

```
Open documentation for the selected node class
```

<a id="sym-1046801"></a>

## FBlueprintEditor::CanGoToDocumentation

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1307 · prototype

```
UE_API bool FBlueprintEditor::CanGoToDocumentation()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043184)

Комментарий исходника

```
Can we open documentation for the selected node
```

<a id="sym-1046802"></a>

## FBlueprintEditor::GetDocLinkForSelectedNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1310 · prototype

```
UE_API FString FBlueprintEditor::GetDocLinkForSelectedNode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043181)

Комментарий исходника

```
Util to try and get doc link for the currently selected node
```

<a id="sym-1046803"></a>

## FBlueprintEditor::GetDocLinkBaseUrlForSelectedNode

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1313 · prototype

```
UE_API FString FBlueprintEditor::GetDocLinkBaseUrlForSelectedNode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043182)

Комментарий исходника

```
Util to try and get the base URL for the doc link for the currently selected node
```

<a id="sym-1046804"></a>

## FBlueprintEditor::OnSetEnabledStateForSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1316 · prototype

```
UE_API void FBlueprintEditor::OnSetEnabledStateForSelectedNodes(ENodeEnabledState NewState)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043185)

Комментарий исходника

```
Set the enabled state for currently-selected nodes
```

<a id="sym-1046805"></a>

## FBlueprintEditor::GetEnabledCheckBoxStateForSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1319 · prototype

```
UE_API ECheckBoxState FBlueprintEditor::GetEnabledCheckBoxStateForSelectedNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043186)

Комментарий исходника

```
Returns the appropriate check box state representing whether or not the selected nodes are enabled
```

<a id="sym-1046806"></a>

## FBlueprintEditor::LoadEditorSettings

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1324 · prototype

```
UE_API void FBlueprintEditor::LoadEditorSettings()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043200)

Комментарий исходника

```
Load editor settings from disk (docking state, window pos/size, option state, etc).
```

<a id="sym-1046807"></a>

## FBlueprintEditor::SaveEditorSettings

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1329 · prototype

```
UE_API void FBlueprintEditor::SaveEditorSettings()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043201)

Комментарий исходника

```
Saves editor settings to disk (docking state, window pos/size, option state, etc).
```

<a id="sym-1046808"></a>

## FBlueprintEditor::CheckEnabledStateForSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1332 · prototype

```
UE_API ECheckBoxState FBlueprintEditor::CheckEnabledStateForSelectedNodes(ENodeEnabledState CheckState)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043187)

Комментарий исходника

```
Attempt to match the given enabled state for currently-selected nodes
```

<a id="sym-1046809"></a>

## FBlueprintEditor::HandleUndoTransaction

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1335 · prototype

```
UE_API void FBlueprintEditor::HandleUndoTransaction(const class FTransaction * Transaction)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042996)

Комментарий исходника

```
Handle undo/redo
```

<a id="sym-1046810"></a>

## FBlueprintEditor::TransactionObjectAffectsBlueprint

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1339 · prototype

```
UE_API bool FBlueprintEditor::TransactionObjectAffectsBlueprint(UObject * InTransactedObject)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042995)

<a id="sym-1046811"></a>

## FBlueprintEditor::UpdateNodesUnrelatedStatesAfterGraphChange

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1344 · prototype

```
UE_API void FBlueprintEditor::UpdateNodesUnrelatedStatesAfterGraphChange()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043188)

Комментарий исходника

```
Update all nodes' unrelated states when the graph has changed
```

<a id="sym-1046812"></a>

## FBlueprintEditor::AreEventGraphsAllowed

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1347 · prototype

```
UE_API bool FBlueprintEditor::AreEventGraphsAllowed() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043310)

Комментарий исходника

```
Whether event graphs are allowed to be displayed/created in a blueprint
```

<a id="sym-1046813"></a>

## FBlueprintEditor::AreMacrosAllowed

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1350 · prototype

```
UE_API bool FBlueprintEditor::AreMacrosAllowed() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043311)

Комментарий исходника

```
Whether macros are allowed  to be displayed/created in a blueprint
```

<a id="sym-1046814"></a>

## FBlueprintEditor::AreDelegatesAllowed

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1353 · prototype

```
UE_API bool FBlueprintEditor::AreDelegatesAllowed() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043312)

Комментарий исходника

```
Whether delegates are allowed  to be displayed/created in a blueprint
```

<a id="sym-1046815"></a>

## FBlueprintEditor::GetViewportSelectabilityBridge

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1355 · prototype

```
UE_API FEditorViewportSelectabilityBridge * FBlueprintEditor::GetViewportSelectabilityBridge()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043313)

<a id="sym-1046816"></a>

## FBlueprintEditor::ResetAllNodesUnrelatedStates

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1492 · prototype

```
UE_API void FBlueprintEditor::ResetAllNodesUnrelatedStates()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043189)

Комментарий исходника

```
Focus nodes which are related to the selected nodes
```

<a id="sym-1046817"></a>

## FBlueprintEditor::CollectExecUpstreamNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1493 · prototype

```
UE_API void FBlueprintEditor::CollectExecUpstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043191)

<a id="sym-1046818"></a>

## FBlueprintEditor::CollectExecDownstreamNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1494 · prototype

```
UE_API void FBlueprintEditor::CollectExecDownstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043190)

<a id="sym-1046819"></a>

## FBlueprintEditor::CollectPureDownstreamNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1495 · prototype

```
UE_API void FBlueprintEditor::CollectPureDownstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043192)

<a id="sym-1046820"></a>

## FBlueprintEditor::CollectPureUpstreamNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1496 · prototype

```
UE_API void FBlueprintEditor::CollectPureUpstreamNodes(UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043193)

<a id="sym-1046821"></a>

## FBlueprintEditor::HideUnrelatedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1497 · prototype

```
UE_API void FBlueprintEditor::HideUnrelatedNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043194)

<a id="sym-1046822"></a>

## FBlueprintEditor::RegisterMenus

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1500 · prototype

```
UE_API void FBlueprintEditor::RegisterMenus()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042945)

Комментарий исходника

```
Register Menus
```

<a id="sym-1046823"></a>

## FBlueprintEditor::ToggleHideUnrelatedNodes

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1504 · prototype

```
UE_API void FBlueprintEditor::ToggleHideUnrelatedNodes()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043197)

Комментарий исходника

```
Make nodes which are unrelated to the selected nodes fade out
```

<a id="sym-1046824"></a>

## FBlueprintEditor::IsToggleHideUnrelatedNodesChecked

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1505 · prototype

```
UE_API bool FBlueprintEditor::IsToggleHideUnrelatedNodesChecked() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043198)

<a id="sym-1046825"></a>

## FBlueprintEditor::MakeHideUnrelatedNodesOptionsMenu

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1508 · prototype

```
UE_API TSharedRef<SWidget> FBlueprintEditor::MakeHideUnrelatedNodesOptionsMenu()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043199)

Комментарий исходника

```
Make a drop down menu to control the opacity of unrelated nodes
```

<a id="sym-1046826"></a>

## FBlueprintEditor::HandleUnrelatedNodesOpacityBoxValue

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1509 · prototype

```
UE_API TOptional<float> FBlueprintEditor::HandleUnrelatedNodesOpacityBoxValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1046827"></a>

## FBlueprintEditor::HandleUnrelatedNodesOpacityBoxChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1510 · prototype

```
UE_API void FBlueprintEditor::HandleUnrelatedNodesOpacityBoxChanged(float NewOpacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1046828"></a>

## FBlueprintEditor::OnLockNodeStateCheckStateChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1511 · prototype

```
UE_API void FBlueprintEditor::OnLockNodeStateCheckStateChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043202)

<a id="sym-1046829"></a>

## FBlueprintEditor::OpenDocument

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1516 · prototype

```
UE_API TSharedPtr<SDockTab> FBlueprintEditor::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043266)

Комментарий исходника

```
@TODO: To be moved/merged
```

<a id="sym-1046830"></a>

## FBlueprintEditor::CloseDocumentTab

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1519 · prototype

```
UE_API void FBlueprintEditor::CloseDocumentTab(const UObject * DocumentID)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043268)

Комментарий исходника

```
Finds the tab associated with the specified asset, and closes if it is open
```

<a id="sym-1046831"></a>

## FBlueprintEditor::FindOpenTabsContainingDocument

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1522 · prototype

```
UE_API bool FBlueprintEditor::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043269)

Комментарий исходника

```
Finds any open tabs containing the specified document and adds them to the specified array; returns true if at least one is found
```

<a id="sym-1046832"></a>

## FBlueprintEditor::DECLARE_EVENT

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1526 · prototype

```
FBlueprintEditor::DECLARE_EVENT(FBlueprintEditor,FOnRefreshEvent)
```

Явное объявление · строки 1526–1526

```
Объявляет событие. Аргументы объявления — (FBlueprintEditor,FOnRefreshEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1046833"></a>

## FBlueprintEditor::OnRefresh

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1527 · function

```
FOnRefreshEvent & FBlueprintEditor::OnRefresh()
```

Границы Ctags · строки 1527–1527

```
1527 Возвращает RefreshEvent
```

<a id="sym-1046834"></a>

## FBlueprintEditor::OnActionMatchesName

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1532 · function

```
bool FBlueprintEditor::OnActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1532–1532

```
1532 Возвращает false
```

<a id="sym-1046835"></a>

## FBlueprintEditor::BroadcastRefresh

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1539 · function

```
void FBlueprintEditor::BroadcastRefresh()
```

Передаёт управление RefreshEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1539–1539

```
1539 Вызывает RefreshEvent.Broadcast()
```

<a id="sym-1046836"></a>

## FBlueprintEditor::OnCreateGraphEditorCommands

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1608 · function

```
void FBlueprintEditor::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

AST · строки 1608–1608

```
1608 Пустое тело функции.
```

<a id="sym-1046837"></a>

## FBlueprintEditor::OnBlueprintProjectSettingsChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1610 · prototype

```
UE_API void FBlueprintEditor::OnBlueprintProjectSettingsChanged(UObject *,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043308)

<a id="sym-1046838"></a>

## FBlueprintEditor::OnBlueprintEditorPreferencesChanged

Source/Editor/Kismet/Public/BlueprintEditor.h, строка 1611 · prototype

```
UE_API void FBlueprintEditor::OnBlueprintEditorPreferencesChanged(UObject *,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043309)

<a id="sym-1046839"></a>

## UBlueprintEditorToolMenuContext::GetBlueprintObj

Source/Editor/Kismet/Public/BlueprintEditorContext.h, строка 21 · prototype

```
UE_API UBlueprint * UBlueprintEditorToolMenuContext::GetBlueprintObj() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043314)

<a id="sym-1046840"></a>

## FBlueprintEditorApplicationModes::GetLocalizedMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 34 · function

```
FText FBlueprintEditorApplicationModes::GetLocalizedMode(const FName InMode)
```

AST · строки 34–51

```
36 Объявляет — static TMap< FName, FText > LocModes;
38 Если (LocModes.Num() == 0)
40   Вызывает LocModes.Add( StandardBlueprintEditorMode, NSLOCTEXT("BlueprintEditor", "StandardBlueprintEditorMode", "Graph") )
41   Вызывает LocModes.Add( BlueprintDefaultsMode, NSLOCTEXT("BlueprintEditor", "BlueprintDefaultsMode", "Defaults") )
42   Вызывает LocModes.Add( BlueprintComponentsMode, NSLOCTEXT("BlueprintEditor", "BlueprintComponentsMode", "Components") )
43   Вызывает LocModes.Add( BlueprintInterfaceMode, NSLOCTEXT("BlueprintEditor", "BlueprintInterfaceMode", "Interface") )
44   Вызывает LocModes.Add( BlueprintMacroMode, NSLOCTEXT("BlueprintEditor", "BlueprintMacroMode", "Macro") )
47 Вызывает check( InMode != NAME_None )
48 Объявляет — const FText* OutDesc = LocModes.Find( InMode );
49 Вызывает check( OutDesc )
50 Возвращает *OutDesc
```

<a id="sym-1046841"></a>

## FBlueprintEditorApplicationModes::FBlueprintEditorApplicationModes

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 53 · function

```
FBlueprintEditorApplicationModes::FBlueprintEditorApplicationModes()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1046842"></a>

## FBlueprintEditorApplicationMode::FBlueprintEditorApplicationMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 61 · prototype

```
UE_API FBlueprintEditorApplicationMode::FBlueprintEditorApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FName InModeName,FText (* GetLocalizedMode)(const FName),const bool bRegisterViewport=true,const bool bRegisterDefaultsTab=true)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043344)

<a id="sym-1046843"></a>

## FBlueprintEditorApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 63 · prototype

```
UE_API void FBlueprintEditorApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043345)

<a id="sym-1046844"></a>

## FBlueprintEditorApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 64 · prototype

```
UE_API void FBlueprintEditorApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043346)

<a id="sym-1046845"></a>

## FBlueprintEditorApplicationMode::PostActivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 65 · prototype

```
UE_API void FBlueprintEditorApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043347)

<a id="sym-1046846"></a>

## FBlueprintDefaultsApplicationMode::FBlueprintDefaultsApplicationMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 85 · prototype

```
UE_API FBlueprintDefaultsApplicationMode::FBlueprintDefaultsApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043348)

<a id="sym-1046847"></a>

## FBlueprintDefaultsApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 87 · prototype

```
UE_API void FBlueprintDefaultsApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043349)

<a id="sym-1046848"></a>

## FBlueprintDefaultsApplicationMode::PostActivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 88 · prototype

```
UE_API void FBlueprintDefaultsApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043350)

<a id="sym-1046849"></a>

## FBlueprintComponentsApplicationMode::FBlueprintComponentsApplicationMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 102 · prototype

```
UE_API FBlueprintComponentsApplicationMode::FBlueprintComponentsApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043351)

<a id="sym-1046850"></a>

## FBlueprintComponentsApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 104 · prototype

```
UE_API void FBlueprintComponentsApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043352)

<a id="sym-1046851"></a>

## FBlueprintComponentsApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 105 · prototype

```
UE_API void FBlueprintComponentsApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043353)

<a id="sym-1046852"></a>

## FBlueprintComponentsApplicationMode::PostActivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 106 · prototype

```
UE_API void FBlueprintComponentsApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043354)

<a id="sym-1046853"></a>

## FBlueprintComponentsApplicationMode::GetBlueprintEditor

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 108 · function

```
TSharedPtr<FBlueprintEditor> FBlueprintComponentsApplicationMode::GetBlueprintEditor() const
```

Возвращает результат MyBlueprintEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает MyBlueprintEditor.Pin()
```

<a id="sym-1046854"></a>

## FBlueprintComponentsApplicationMode::GetPreviewActor

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 109 · prototype

```
UE_API AActor * FBlueprintComponentsApplicationMode::GetPreviewActor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1046855"></a>

## FBlueprintInterfaceApplicationMode::FBlueprintInterfaceApplicationMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 122 · prototype

```
UE_API FBlueprintInterfaceApplicationMode::FBlueprintInterfaceApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FName InModeName=FBlueprintEditorApplicationModes::BlueprintInterfaceMode,FText (* GetLocalizedMode)(const FName)=FBlueprintEditorApplicationModes::GetLocalizedMode)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043355)

<a id="sym-1046856"></a>

## FBlueprintInterfaceApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 124 · prototype

```
UE_API void FBlueprintInterfaceApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043356)

<a id="sym-1046857"></a>

## FBlueprintInterfaceApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 125 · prototype

```
UE_API void FBlueprintInterfaceApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043357)

<a id="sym-1046858"></a>

## FBlueprintInterfaceApplicationMode::PostActivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 126 · prototype

```
UE_API void FBlueprintInterfaceApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043358)

<a id="sym-1046859"></a>

## FBlueprintMacroApplicationMode::FBlueprintMacroApplicationMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 139 · prototype

```
UE_API FBlueprintMacroApplicationMode::FBlueprintMacroApplicationMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043359)

<a id="sym-1046860"></a>

## FBlueprintMacroApplicationMode::RegisterTabFactories

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 141 · prototype

```
UE_API void FBlueprintMacroApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043360)

<a id="sym-1046861"></a>

## FBlueprintMacroApplicationMode::PreDeactivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 142 · prototype

```
UE_API void FBlueprintMacroApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043361)

<a id="sym-1046862"></a>

## FBlueprintMacroApplicationMode::PostActivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 143 · prototype

```
UE_API void FBlueprintMacroApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043362)

<a id="sym-1046863"></a>

## FBlueprintEditorUnifiedMode::FBlueprintEditorUnifiedMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 156 · prototype

```
UE_API FBlueprintEditorUnifiedMode::FBlueprintEditorUnifiedMode(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FName InModeName,FText (* GetLocalizedMode)(const FName),const bool bRegisterViewport=true)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043363)

<a id="sym-1046864"></a>

## FBlueprintEditorUnifiedMode::RegisterTabFactories

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 158 · prototype

```
UE_API void FBlueprintEditorUnifiedMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043364)

<a id="sym-1046865"></a>

## FBlueprintEditorUnifiedMode::PreDeactivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 159 · prototype

```
UE_API void FBlueprintEditorUnifiedMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043365)

<a id="sym-1046866"></a>

## FBlueprintEditorUnifiedMode::PostActivateMode

Source/Editor/Kismet/Public/BlueprintEditorModes.h, строка 160 · prototype

```
UE_API void FBlueprintEditorUnifiedMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043366)

<a id="sym-1046867"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 93 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IDetailCustomization>,FOnGetVariableCustomizationInstance,TSharedPtr<IBlueprintEditor>)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IDetailCustomization>,FOnGetVariableCustomizationInstance,TSharedPtr<IBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1046868"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 96 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IDetailCustomization>,FOnGetLocalVariableCustomizationInstance,TSharedPtr<IBlueprintEditor>)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IDetailCustomization>,FOnGetLocalVariableCustomizationInstance,TSharedPtr<IBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1046869"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 99 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IDetailCustomization>,FOnGetFunctionCustomizationInstance,TSharedPtr<IBlueprintEditor>)
```

Явное объявление · строки 99–99

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IDetailCustomization>,FOnGetFunctionCustomizationInstance,TSharedPtr<IBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1046870"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 102 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IDetailCustomization>,FOnGetGraphCustomizationInstance,TSharedPtr<IBlueprintEditor>)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IDetailCustomization>,FOnGetGraphCustomizationInstance,TSharedPtr<IBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1046871"></a>

## IBlueprintEditor::JumpToHyperlink

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 135 · prototype

```
void IBlueprintEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046872"></a>

## IBlueprintEditor::JumpToPin

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 136 · prototype

```
void IBlueprintEditor::JumpToPin(const UEdGraphPin * PinToFocusOn)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046873"></a>

## IBlueprintEditor::SummonSearchUI

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 139 · prototype

```
void IBlueprintEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046874"></a>

## IBlueprintEditor::SummonFindAndReplaceUI

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 142 · prototype

```
void IBlueprintEditor::SummonFindAndReplaceUI()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046875"></a>

## IBlueprintEditor::GetFocusedGraph

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 145 · prototype

```
UEdGraph * IBlueprintEditor::GetFocusedGraph() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046876"></a>

## IBlueprintEditor::OpenGraphAndBringToFront

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 148 · prototype

```
TSharedPtr<class SGraphEditor> IBlueprintEditor::OpenGraphAndBringToFront(class UEdGraph * Graph,bool bSetFocus=true)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046877"></a>

## IBlueprintEditor::RefreshEditors

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 150 · prototype

```
void IBlueprintEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type Reason=ERefreshBlueprintEditorReason::UnknownReason)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046878"></a>

## IBlueprintEditor::RefreshMyBlueprint

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 152 · prototype

```
void IBlueprintEditor::RefreshMyBlueprint()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046879"></a>

## IBlueprintEditor::RefreshInspector

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 154 · prototype

```
void IBlueprintEditor::RefreshInspector()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046880"></a>

## IBlueprintEditor::AddToSelection

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 156 · prototype

```
void IBlueprintEditor::AddToSelection(UEdGraphNode * InNode)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046881"></a>

## IBlueprintEditor::CanPasteNodes

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 158 · prototype

```
bool IBlueprintEditor::CanPasteNodes() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046882"></a>

## IBlueprintEditor::PasteNodesHere

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 161 · function

```
UE_API void IBlueprintEditor::PasteNodesHere(class UEdGraph * Graph,const FVector2D & Location)
```

Границы Ctags · строки 161–161

```
161 Вызывает PasteNodesHere(Graph, UE::Slate::CastToVector2f(Location))
```

<a id="sym-1046883"></a>

## IBlueprintEditor::PasteNodesHere

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 162 · prototype

```
void IBlueprintEditor::PasteNodesHere(class UEdGraph * Graph,const FVector2f & Location)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046884"></a>

## IBlueprintEditor::GetBoundsForSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 164 · prototype

```
bool IBlueprintEditor::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046885"></a>

## IBlueprintEditor::GetSelectedSubobjectEditorTreeNodes

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 167 · prototype

```
TArray<TSharedPtr<FSubobjectEditorTreeNode>> IBlueprintEditor::GetSelectedSubobjectEditorTreeNodes() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046886"></a>

## IBlueprintEditor::GetNumberOfSelectedNodes

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 170 · prototype

```
int32 IBlueprintEditor::GetNumberOfSelectedNodes() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046887"></a>

## IBlueprintEditor::FindAndSelectSubobjectEditorTreeNode

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 173 · prototype

```
TSharedPtr<FSubobjectEditorTreeNode> IBlueprintEditor::FindAndSelectSubobjectEditorTreeNode(const class UActorComponent * InComponent,bool IsCntrlDown)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046888"></a>

## IBlueprintEditor::AnalyticsTrackNodeEvent

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 176 · prototype

```
void IBlueprintEditor::AnalyticsTrackNodeEvent(UBlueprint * Blueprint,UEdGraphNode * GraphNode,bool bNodeDelete=false) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1046889"></a>

## IBlueprintEditor::GetImportedClassViewerFilter

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 179 · function

```
TSharedPtr<class IClassViewerFilter> IBlueprintEditor::GetImportedClassViewerFilter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 179–179

```
179 Возвращает nullptr
```

<a id="sym-1046890"></a>

## IBlueprintEditor::GetPinTypeSelectorFilters

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 182 · function

```
void IBlueprintEditor::GetPinTypeSelectorFilters(TArray<TSharedPtr<class IPinTypeSelectorFilter>> & OutFilters) const
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1046891"></a>

## IBlueprintEditor::IsNonImportedObject

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 185 · function

```
bool IBlueprintEditor::IsNonImportedObject(const UObject * InObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 185–185

```
185 Возвращает false
```

<a id="sym-1046892"></a>

## IBlueprintEditor::IsNonImportedObject

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 188 · function

```
bool IBlueprintEditor::IsNonImportedObject(const FSoftObjectPath & InObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-1046893"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 191 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<class ISCSEditorCustomization>,FSCSEditorCustomizationBuilder,TSharedRef<IBlueprintEditor>)
```

Явное объявление · строки 191–191

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<class ISCSEditorCustomization>,FSCSEditorCustomizationBuilder,TSharedRef<IBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1046894"></a>

## FBlueprintEditorModule::StartupModule

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 201 · prototype

```
void FBlueprintEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043376)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-1046895"></a>

## FBlueprintEditorModule::ShutdownModule

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 202 · prototype

```
void FBlueprintEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043377)

<a id="sym-1046896"></a>

## FBlueprintEditorModule::CreateBlueprintEditor

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 219 · prototype

```
TSharedRef<IBlueprintEditor> FBlueprintEditorModule::CreateBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UBlueprint * Blueprint,bool bShouldOpenInDefaultsMode=false)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043385)

Комментарий исходника

```
Creates an instance of a Kismet editor object.  Only virtual so that it can be called across the DLL boundary.

Note: This function should not be called directly, use one of the following instead:
- FKismetEditorUtilities::BringKismetToFocusAttentionOnObject
 - GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	Blueprint				The blueprint object to start editing
@param	bShouldOpenInDefaultsMode	If true, the editor will open in defaults editing mode

@return	Interface to the new Blueprint editor
```

<a id="sym-1046897"></a>

## FBlueprintEditorModule::CreateBlueprintEditor

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 220 · prototype

```
TSharedRef<IBlueprintEditor> FBlueprintEditorModule::CreateBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & BlueprintsToEdit,bool bShouldOpenInDefaultsMode=true)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043386)

<a id="sym-1046898"></a>

## FBlueprintEditorModule::GetBlueprintEditors

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 223 · prototype

```
TArray<TSharedRef<IBlueprintEditor>> FBlueprintEditorModule::GetBlueprintEditors() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043387)

Комментарий исходника

```
Get all blueprint editor instances
```

<a id="sym-1046899"></a>

## FBlueprintEditorModule::CreateUserDefinedEnumEditor

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 234 · prototype

```
TSharedRef<IUserDefinedEnumEditor> FBlueprintEditorModule::CreateUserDefinedEnumEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUserDefinedEnum * UDEnum)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043388)

Комментарий исходника

```
Creates an instance of a Enum editor object.

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	UDEnum					The user-defined Enum to start editing

@return	Interface to the new Enum editor
```

<a id="sym-1046900"></a>

## FBlueprintEditorModule::CreateUserDefinedStructEditor

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 245 · prototype

```
TSharedRef<IUserDefinedStructureEditor> FBlueprintEditorModule::CreateUserDefinedStructEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUserDefinedStruct * UDStruct)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043389)

Комментарий исходника

```
Creates an instance of a Structure editor object.

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	UDEnum					The user-defined structure to start editing

@return	Interface to the new Struct editor
```

<a id="sym-1046901"></a>

## FBlueprintEditorModule::GetMenuExtensibilityManager

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 248 · function

```
TSharedPtr<FExtensibilityManager> FBlueprintEditorModule::GetMenuExtensibilityManager()
```

AST · строки 248–248

```
248 Возвращает MenuExtensibilityManager
```

<a id="sym-1046902"></a>

## FBlueprintEditorModule::DECLARE_EVENT_TwoParams

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 251 · prototype

```
FBlueprintEditorModule::DECLARE_EVENT_TwoParams(FBlueprintEditorModule,FBlueprintMenuExtensionEvent,TSharedPtr<FExtender>,UBlueprint *)
```

Явное объявление · строки 251–251

```
Объявляет событие. Аргументы объявления — (FBlueprintEditorModule,FBlueprintMenuExtensionEvent,TSharedPtr<FExtender>,UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1046903"></a>

## FBlueprintEditorModule::OnGatherBlueprintMenuExtensions

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 252 · function

```
FBlueprintMenuExtensionEvent & FBlueprintEditorModule::OnGatherBlueprintMenuExtensions()
```

Границы Ctags · строки 252–252

```
252 Возвращает GatherBlueprintMenuExtensions
```

<a id="sym-1046904"></a>

## FBlueprintEditorModule::DECLARE_EVENT_ThreeParams

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 254 · prototype

```
FBlueprintEditorModule::DECLARE_EVENT_ThreeParams(IBlueprintEditor,FOnRegisterTabs,FWorkflowAllowedTabSet &,FName,TSharedPtr<FBlueprintEditor>)
```

Явное объявление · строки 254–254

```
Объявляет событие. Аргументы объявления — (IBlueprintEditor,FOnRegisterTabs,FWorkflowAllowedTabSet &,FName,TSharedPtr<FBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1046905"></a>

## FBlueprintEditorModule::OnRegisterTabsForEditor

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 255 · function

```
FOnRegisterTabs & FBlueprintEditorModule::OnRegisterTabsForEditor()
```

Границы Ctags · строки 255–255

```
255 Возвращает RegisterTabsForEditor
```

<a id="sym-1046906"></a>

## FBlueprintEditorModule::DECLARE_EVENT_OneParam

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 257 · prototype

```
FBlueprintEditorModule::DECLARE_EVENT_OneParam(IBlueprintEditor,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 257–257

```
Объявляет событие. Аргументы объявления — (IBlueprintEditor,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1046907"></a>

## FBlueprintEditorModule::OnRegisterLayoutExtensions

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 258 · function

```
FOnRegisterLayoutExtensions & FBlueprintEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 258–258

```
258 Возвращает RegisterLayoutExtensions
```

<a id="sym-1046908"></a>

## FBlueprintEditorModule::SetDetailsCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 261 · prototype

```
void FBlueprintEditorModule::SetDetailsCustomization(TSharedPtr<class FDetailsViewObjectFilter> InDetailsObjectFilter,TSharedPtr<class IDetailRootObjectCustomization> InDetailsRootCustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043390)

Комментарий исходника

```
Sets customizations for the BP editor details panel.
```

<a id="sym-1046909"></a>

## FBlueprintEditorModule::SetSubobjectEditorUICustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 265 · prototype

```
void FBlueprintEditorModule::SetSubobjectEditorUICustomization(TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043391)

Комментарий исходника

```
Sets SCS editor UI customization
```

<a id="sym-1046910"></a>

## FBlueprintEditorModule::AddCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 268 · prototype

```
void FBlueprintEditorModule::AddCustomization(TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043392)

Комментарий исходника

```
Adds the SCS editor UI customization to the array of customizations to be invoked
```

<a id="sym-1046911"></a>

## FBlueprintEditorModule::RemoveCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 271 · prototype

```
void FBlueprintEditorModule::RemoveCustomization(TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043393)

Комментарий исходника

```
Removes the SCS editor UI customization from the array of customizations to be invoked
```

<a id="sym-1046912"></a>

## FBlueprintEditorModule::RegisterSCSEditorCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 278 · prototype

```
void FBlueprintEditorModule::RegisterSCSEditorCustomization(const FName & InComponentName,FSCSEditorCustomizationBuilder InCustomizationBuilder)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043394)

Комментарий исходника

```
Register a customization for interacting with the SCS editor 
@param	InComponentName			The name of the component to customize behavior for
@param	InCustomizationBuilder	The delegate used to create customization instances
```

<a id="sym-1046913"></a>

## FBlueprintEditorModule::UnregisterSCSEditorCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 284 · prototype

```
void FBlueprintEditorModule::UnregisterSCSEditorCustomization(const FName & InComponentName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043395)

Комментарий исходника

```
Unregister a previously registered customization for interacting with the SCS editor 
@param	InComponentName			The name of the component to customize behavior for
```

<a id="sym-1046914"></a>

## FBlueprintEditorModule::RegisterVariableCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 291 · prototype

```
FDelegateHandle FBlueprintEditorModule::RegisterVariableCustomization(FFieldClass * InFieldClass,FOnGetVariableCustomizationInstance InOnGetVariableCustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043396)

Комментарий исходника

```
Register a customization for for Blueprint variables
@param	InStruct				The type of the variable to create the customization for
@param	InOnGetDetailCustomization	The delegate used to create customization instances
```

<a id="sym-1046915"></a>

## FBlueprintEditorModule::UnregisterVariableCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 298 · prototype

```
void FBlueprintEditorModule::UnregisterVariableCustomization(FFieldClass * InFieldClass,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043397)

Комментарий исходника

```
Unregister a previously registered customization for BP variables
@param	InStruct				The type to create the customization for
@param	InHandle				The handle returned by RegisterVariableCustomization
```

<a id="sym-1046916"></a>

## FBlueprintEditorModule::RegisterLocalVariableCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 305 · prototype

```
FDelegateHandle FBlueprintEditorModule::RegisterLocalVariableCustomization(FFieldClass * InFieldClass,FOnGetLocalVariableCustomizationInstance InOnGetLocalVariableCustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043398)

Комментарий исходника

```
Register a customization for for Blueprint local variables
@param	InFieldClass				The type of the variable to create the customization for
@param	InOnGetLocalVariableCustomization	The delegate used to create customization instances
```

<a id="sym-1046917"></a>

## FBlueprintEditorModule::UnregisterLocalVariableCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 312 · prototype

```
void FBlueprintEditorModule::UnregisterLocalVariableCustomization(FFieldClass * InFieldClass,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043399)

Комментарий исходника

```
Unregister a previously registered customization for BP local variables
@param	InFieldClass				The type to create the customization for
@param	InHandle				The handle returned by RegisterLocalVariableCustomization
```

<a id="sym-1046918"></a>

## FBlueprintEditorModule::RegisterGraphCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 319 · prototype

```
void FBlueprintEditorModule::RegisterGraphCustomization(const UEdGraphSchema * InGraphSchema,FOnGetGraphCustomizationInstance InOnGetGraphCustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043400)

Комментарий исходника

```
Register a customization for for Blueprint graphs
@param	InGraphSchema				The schema of the graph to create the customization for
@param	InOnGetDetailCustomization	The delegate used to create customization instances
```

<a id="sym-1046919"></a>

## FBlueprintEditorModule::UnregisterGraphCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 325 · prototype

```
void FBlueprintEditorModule::UnregisterGraphCustomization(const UEdGraphSchema * InGraphSchema)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043401)

Комментарий исходника

```
Unregister a previously registered customization for BP graphs
@param	InGraphSchema				The schema of the graph to create the customization for
```

<a id="sym-1046920"></a>

## FBlueprintEditorModule::RegisterFunctionCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 332 · prototype

```
FDelegateHandle FBlueprintEditorModule::RegisterFunctionCustomization(TSubclassOf<UK2Node_EditablePinBase> InFieldClass,FOnGetFunctionCustomizationInstance InOnGetFunctionCustomization)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043402)

Комментарий исходника

```
Register a customization for for Blueprint functions
@param	InStruct				The type of the pin to create the customization for
@param	InOnGetFunctionCustomization	The delegate used to create customization instances
```

<a id="sym-1046921"></a>

## FBlueprintEditorModule::UnregisterFunctionCustomization

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 339 · prototype

```
void FBlueprintEditorModule::UnregisterFunctionCustomization(TSubclassOf<UK2Node_EditablePinBase> InFieldClass,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043403)

Комментарий исходника

```
Unregister a previously registered customization for BP functions
@param	InStruct				The type to create the customization for
@param	InHandle				The handle returned by UnregisterFunctionCustomization
```

<a id="sym-1046922"></a>

## FBlueprintEditorModule::CustomizeVariable

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 347 · prototype

```
TArray<TSharedPtr<IDetailCustomization>> FBlueprintEditorModule::CustomizeVariable(FFieldClass * InFieldClass,TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043404)

Комментарий исходника

```
Build a set of details customizations for the passed-in type, if possible.
@param	InStruct				The type to create the customization for
@param	InBlueprintEditor		The Blueprint Editor the customization will be created for
```

<a id="sym-1046923"></a>

## FBlueprintEditorModule::CustomizeGraph

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 354 · prototype

```
TArray<TSharedPtr<IDetailCustomization>> FBlueprintEditorModule::CustomizeGraph(const UEdGraphSchema * InGraphSchema,TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043405)

Комментарий исходника

```
Build a set of details customizations for graphs with the passed-in schema, if possible.
@param	InGraphSchema			The schema to create the customization for
@param	InBlueprintEditor		The Blueprint Editor the customization will be created for
```

<a id="sym-1046924"></a>

## FBlueprintEditorModule::CustomizeFunction

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 361 · prototype

```
TArray<TSharedPtr<IDetailCustomization>> FBlueprintEditorModule::CustomizeFunction(TSubclassOf<UK2Node_EditablePinBase> InFunctionClass,TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043406)

Комментарий исходника

```
Build a set of details customizations for function with the passed-in type, if possible.
@param	InFunctionClass		The type to create the customization for
@param	InBlueprintEditor		The Blueprint Editor the customization will be created for
```

<a id="sym-1046925"></a>

## FBlueprintEditorModule::DECLARE_EVENT_OneParam

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 364 · prototype

```
FBlueprintEditorModule::DECLARE_EVENT_OneParam(FBlueprintEditorModule,FBlueprintEditorOpenedEvent,EBlueprintType)
```

Явное объявление · строки 364–364

```
Объявляет событие. Аргументы объявления — (FBlueprintEditorModule,FBlueprintEditorOpenedEvent,EBlueprintType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1046926"></a>

## FBlueprintEditorModule::OnBlueprintEditorOpened

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 365 · function

```
FBlueprintEditorOpenedEvent & FBlueprintEditorModule::OnBlueprintEditorOpened()
```

Границы Ctags · строки 365–365

```
365 Возвращает BlueprintEditorOpened
```

<a id="sym-1046927"></a>

## FBlueprintEditorModule::GetsSharedBlueprintEditorCommands

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 372 · function

```
const TSharedRef<FUICommandList> FBlueprintEditorModule::GetsSharedBlueprintEditorCommands() const
```

Возвращает результат SharedBlueprintEditorCommands.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает SharedBlueprintEditorCommands.ToSharedRef()
```

<a id="sym-1046928"></a>

## FBlueprintEditorModule::GetBlueprintDebugger

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 375 · function

```
const TUniquePtr<FBlueprintDebugger> & FBlueprintEditorModule::GetBlueprintDebugger() const
```

Границы Ctags · строки 375–375

```
375 Возвращает BlueprintDebugger
```

<a id="sym-1046929"></a>

## FBlueprintEditorModule::FAdditionalCategoryHandle::FAdditionalCategoryHandle

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 380 · prototype

```
FBlueprintEditorModule::FAdditionalCategoryHandle::FAdditionalCategoryHandle()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1046930"></a>

## FBlueprintEditorModule::FAdditionalCategoryHandle::IsValid

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 382 · function

```
bool FBlueprintEditorModule::FAdditionalCategoryHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда InvalidValue.

AST · строки 382–385

```
384 Возвращает Value != InvalidValue
```

<a id="sym-1046931"></a>

## FBlueprintEditorModule::FAdditionalCategoryHandle::operator ==

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 387 · function

```
bool FBlueprintEditorModule::FAdditionalCategoryHandle::operator ==(const FAdditionalCategoryHandle & Other) const
```

Результат определяет оператор == для левого операнда Other.Value и правого операнда Value.

AST · строки 387–390

```
389 Возвращает Other.Value == Value
```

<a id="sym-1046932"></a>

## FBlueprintEditorModule::FAdditionalCategoryHandle::FAdditionalCategoryHandle

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 396 · function

```
FBlueprintEditorModule::FAdditionalCategoryHandle::FAdditionalCategoryHandle(uint32 InValue)
```

AST · строки 396–398

```
397 Инициализирует — : Value(InValue)
398 Пустое тело функции.
```

<a id="sym-1046933"></a>

## FBlueprintEditorModule::RegisterAdditionalBlueprintCategory

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 404 · prototype

```
UE_API FAdditionalCategoryHandle FBlueprintEditorModule::RegisterAdditionalBlueprintCategory(UE::BlueprintEditor::FAdditionalCategory InCategory)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043379)

Комментарий исходника

```
Register an additional category. Returns a handle for unregistration.
```

<a id="sym-1046934"></a>

## FBlueprintEditorModule::UnregisterAdditionalBlueprintCategory

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 407 · prototype

```
UE_API void FBlueprintEditorModule::UnregisterAdditionalBlueprintCategory(FAdditionalCategoryHandle Handle)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043380)

Комментарий исходника

```
Unregister a previously registered category by handle.
```

<a id="sym-1046935"></a>

## FBlueprintEditorModule::GetAdditionalBlueprintCategories

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 410 · prototype

```
UE_API TArray<UE::BlueprintEditor::FAdditionalCategory> FBlueprintEditorModule::GetAdditionalBlueprintCategories() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043382)

Комментарий исходника

```
Returns all additional categories.
```

<a id="sym-1046936"></a>

## FBlueprintEditorModule::GetAdditionalBlueprintCategories

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 413 · prototype

```
UE_API TArray<UE::BlueprintEditor::FAdditionalCategory> FBlueprintEditorModule::GetAdditionalBlueprintCategories(TNotNull<const UBlueprint * > Blueprint) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043383)

Комментарий исходника

```
Returns the additional categories for the Blueprint.
```

<a id="sym-1046937"></a>

## FBlueprintEditorModule::PrepareAutoGeneratedDefaultEvents

Source/Editor/Kismet/Public/BlueprintEditorModule.h, строка 417 · prototype

```
void FBlueprintEditorModule::PrepareAutoGeneratedDefaultEvents()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043407)

Комментарий исходника

```
Loads from ini a list of all events that should be auto created for Blueprints of a specific class
```

<a id="sym-1046938"></a>

## FCompilerResultsSummoner::FCompilerResultsSummoner

Source/Editor/Kismet/Public/BlueprintEditorSharedTabFactories.h, строка 20 · prototype

```
UE_API FCompilerResultsSummoner::FCompilerResultsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043473)

<a id="sym-1046939"></a>

## FCompilerResultsSummoner::CreateTabBody

Source/Editor/Kismet/Public/BlueprintEditorSharedTabFactories.h, строка 22 · prototype

```
UE_API TSharedRef<SWidget> FCompilerResultsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043474)

<a id="sym-1046940"></a>

## FCompilerResultsSummoner::GetTabToolTipText

Source/Editor/Kismet/Public/BlueprintEditorSharedTabFactories.h, строка 24 · function

```
FText FCompilerResultsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "CompilerResultsTooltip", "The compiler results tab shows any errors or warnings generated when compiling this Blueprint.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("CompilerResultsTooltip", "The compiler results tab shows any errors or warnings generated when compiling this Blueprint.")
```

<a id="sym-1046941"></a>

## FBlueprintEditorTabs::FBlueprintEditorTabs

Source/Editor/Kismet/Public/BlueprintEditorTabs.h, строка 33 · function

```
FBlueprintEditorTabs::FBlueprintEditorTabs()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1046942"></a>

## FBlueprintManagedListDetails::FManagedListItem::FManagedListItem

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 38 · function

```
FBlueprintManagedListDetails::FManagedListItem::FManagedListItem()
```

AST · строки 38–41

```
39 Инициализирует — :bIsRemovable(false)
40 Пустое тело функции.
```

<a id="sym-1046943"></a>

## FBlueprintManagedListDetails::GenerateHeaderRowContent

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 59 · prototype

```
UE_API void FBlueprintManagedListDetails::GenerateHeaderRowContent(FDetailWidgetRow & HeaderRow)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043538)

Комментарий исходника

```
IDetailCustomNodeBuilder interface
```

<a id="sym-1046944"></a>

## FBlueprintManagedListDetails::GenerateChildContent

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 60 · prototype

```
UE_API void FBlueprintManagedListDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1046945"></a>

## FBlueprintManagedListDetails::GetName

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 61 · function

```
FName FBlueprintManagedListDetails::GetName() const
```

AST · строки 61–61

```
61 Возвращает *DisplayOptions.TitleText.ToString()
```

<a id="sym-1046946"></a>

## FBlueprintManagedListDetails::InitiallyCollapsed

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 62 · function

```
bool FBlueprintManagedListDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-1046947"></a>

## FBlueprintManagedListDetails::Tick

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 63 · function

```
void FBlueprintManagedListDetails::Tick(float DeltaTime)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1046948"></a>

## FBlueprintManagedListDetails::RequiresTick

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 64 · function

```
bool FBlueprintManagedListDetails::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-1046949"></a>

## FBlueprintManagedListDetails::SetOnRebuildChildren

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 65 · function

```
void FBlueprintManagedListDetails::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание RegenerateChildrenDelegate из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в RegenerateChildrenDelegate значение InOnRebuildChildren
```

<a id="sym-1046950"></a>

## FBlueprintManagedListDetails::MakeAddItemWidget

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 69 · function

```
TSharedPtr<SWidget> FBlueprintManagedListDetails::MakeAddItemWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–69

```
69 Возвращает nullptr
```

<a id="sym-1046951"></a>

## FBlueprintManagedListDetails::GetManagedListItems

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 70 · function

```
void FBlueprintManagedListDetails::GetManagedListItems(TArray<FManagedListItem> & OutListItems) const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1046952"></a>

## FBlueprintManagedListDetails::OnRemoveItem

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 71 · function

```
void FBlueprintManagedListDetails::OnRemoveItem(const FManagedListItem & Item)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1046953"></a>

## FBlueprintManagedListDetails::RegenerateChildContent

Source/Editor/Kismet/Public/BlueprintManagedListDetails.h, строка 74 · prototype

```
UE_API void FBlueprintManagedListDetails::RegenerateChildContent()
```

Комментарий исходника

```
Helper function to regenerate the details customization
```

<a id="sym-1046954"></a>

## FBlueprintMemberReferenceDetails::MakeInstance

Source/Editor/Kismet/Public/BlueprintMemberReferenceCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FBlueprintMemberReferenceDetails::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FBlueprintMemberReferenceDetails(TWeakPtr<SMyBlueprint>()))
```

<a id="sym-1046955"></a>

## FBlueprintMemberReferenceDetails::MakeInstance

Source/Editor/Kismet/Public/BlueprintMemberReferenceCustomization.h, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> FBlueprintMemberReferenceDetails::MakeInstance(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FBlueprintMemberReferenceDetails(InMyBlueprint))
```

<a id="sym-1046956"></a>

## FBlueprintMemberReferenceDetails::FBlueprintMemberReferenceDetails

Source/Editor/Kismet/Public/BlueprintMemberReferenceCustomization.h, строка 31 · function

```
FBlueprintMemberReferenceDetails::FBlueprintMemberReferenceDetails(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 31–34

```
32 Инициализирует — : MyBlueprint(InMyBlueprint)
33 Пустое тело функции.
```

<a id="sym-1046957"></a>

## FBlueprintMemberReferenceDetails::CustomizeHeader

Source/Editor/Kismet/Public/BlueprintMemberReferenceCustomization.h, строка 37 · prototype

```
UE_API void FBlueprintMemberReferenceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043544)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1046958"></a>

## FBlueprintMemberReferenceDetails::CustomizeChildren

Source/Editor/Kismet/Public/BlueprintMemberReferenceCustomization.h, строка 38 · function

```
void FBlueprintMemberReferenceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1046959"></a>

## FBlueprintNamespaceHelper::FBlueprintNamespaceHelper

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 27 · prototype

```
UE_API FBlueprintNamespaceHelper::FBlueprintNamespaceHelper()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043565)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1046960"></a>

## FBlueprintNamespaceHelper::~FBlueprintNamespaceHelper

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 30 · prototype

```
UE_API FBlueprintNamespaceHelper::~FBlueprintNamespaceHelper()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043566)

Комментарий исходника

```
Note: We explicitly declare/implement the dtor so that forward-declared types can be destroyed.
```

<a id="sym-1046961"></a>

## FBlueprintNamespaceHelper::AddBlueprint

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 37 · prototype

```
UE_API void FBlueprintNamespaceHelper::AddBlueprint(const UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043567)

Комментарий исходника

```
Add a new Blueprint into the current helper context.

@param InBlueprint	A Blueprint object being edited.
```

<a id="sym-1046962"></a>

## FBlueprintNamespaceHelper::AddNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 44 · prototype

```
UE_API void FBlueprintNamespaceHelper::AddNamespace(const FString & Namespace)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043568)

Комментарий исходника

```
Add a namespace identifier into the Blueprint editor context that's managed by this instance.

@param Namespace		The namespace identifier string to add. Should resemble "X.Y.Z" as the format.
```

<a id="sym-1046963"></a>

## FBlueprintNamespaceHelper::AddNamespaces

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 52 · function

```
void FBlueprintNamespaceHelper::AddNamespaces(const ContainerType & NamespaceList)
```

AST · строки 52–58

```
54 Перебор — for (const FString& Namespace : NamespaceList)
56   Вызывает AddNamespace(Namespace)
```

<a id="sym-1046964"></a>

## FBlueprintNamespaceHelper::RemoveNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 65 · prototype

```
UE_API void FBlueprintNamespaceHelper::RemoveNamespace(const FString & Namespace)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043569)

Комментарий исходника

```
Remove a namespace identifier from the Blueprint editor context that's managed by this instance.

@param Namespace		The namespace identifier string to remove. Should resemble "X.Y.Z" as the format.
```

<a id="sym-1046965"></a>

## FBlueprintNamespaceHelper::IsIncludedInNamespaceList

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 73 · prototype

```
UE_API bool FBlueprintNamespaceHelper::IsIncludedInNamespaceList(const FString & TestNamespace) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043570)

Комментарий исходника

```
Tests a namespace identifier to see if it's been imported. 

@param TestNamespace	A namespace identifier string. Should resemble "X.Y.Z" as the format.
@return TRUE if the namespace identifier exists within the Blueprint editor context that's managed by this instance.
```

<a id="sym-1046966"></a>

## FBlueprintNamespaceHelper::IsImportedAsset

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 81 · prototype

```
UE_API bool FBlueprintNamespaceHelper::IsImportedAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043573)

Комментарий исходника

```
Tests an asset's namespace to see if it's been imported.

@param InAssetData	Asset data context.
@return TRUE if the asset's underlying namespace was imported into the Blueprint editor context that's managed by this instance.
```

<a id="sym-1046967"></a>

## FBlueprintNamespaceHelper::IsImportedObject

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 89 · prototype

```
UE_API bool FBlueprintNamespaceHelper::IsImportedObject(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043571)

Комментарий исходника

```
Tests an object's namespace to see if it's been imported.

@param InObject	Hard reference to a (loaded) object.
@return TRUE if the object's underlying namespace was imported into the Blueprint editor context that's managed by this instance.
```

<a id="sym-1046968"></a>

## FBlueprintNamespaceHelper::IsImportedObject

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 97 · prototype

```
UE_API bool FBlueprintNamespaceHelper::IsImportedObject(const FSoftObjectPath & InObjectPath) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043572)

Комментарий исходника

```
Tests an object's namespace to see if it's been imported.

@param InObjectPath	Soft reference to an object. May be loaded or unloaded.
@return TRUE if the object's underlying namespace was imported into the Blueprint editor context that's managed by this instance.
```

<a id="sym-1046969"></a>

## FBlueprintNamespaceHelper::GetClassViewerFilter

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 102 · function

```
TSharedPtr<IClassViewerFilter> FBlueprintNamespaceHelper::GetClassViewerFilter() const
```

AST · строки 102–105

```
104 Возвращает ClassViewerFilter
```

<a id="sym-1046970"></a>

## FBlueprintNamespaceHelper::GetPinTypeSelectorFilter

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 110 · function

```
TSharedPtr<IPinTypeSelectorFilter> FBlueprintNamespaceHelper::GetPinTypeSelectorFilter() const
```

AST · строки 110–113

```
112 Возвращает PinTypeSelectorFilter
```

<a id="sym-1046971"></a>

## FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags

Source/Editor/Kismet/Public/BlueprintNamespaceHelper.h, строка 118 · prototype

```
UE_API void FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043575)

Комментарий исходника

```
Utility method used to keep console flags in sync with the current Blueprint editor settings environment.
```

<a id="sym-1046972"></a>

## FBlueprintNamespaceRegistry::~FBlueprintNamespaceRegistry

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 27 · prototype

```
UE_API FBlueprintNamespaceRegistry::~FBlueprintNamespaceRegistry()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043588)

<a id="sym-1046973"></a>

## FBlueprintNamespaceRegistry::Get

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 32 · prototype

```
UE_API FBlueprintNamespaceRegistry & FBlueprintNamespaceRegistry::Get()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043609)

Комментарий исходника

```
Provides public singleton access.
```

<a id="sym-1046974"></a>

## FBlueprintNamespaceRegistry::Initialize

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 37 · prototype

```
UE_API void FBlueprintNamespaceRegistry::Initialize()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043589)

Комментарий исходника

```
One-time initialization method; separated from the ctor so it can be called explicitly.
```

<a id="sym-1046975"></a>

## FBlueprintNamespaceRegistry::Shutdown

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 42 · prototype

```
UE_API void FBlueprintNamespaceRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043590)

Комментарий исходника

```
One-time shutdown method; separated from the dtor so it can be called explicitly.
```

<a id="sym-1046976"></a>

## FBlueprintNamespaceRegistry::IsRegisteredPath

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 47 · prototype

```
UE_API bool FBlueprintNamespaceRegistry::IsRegisteredPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043597)

Комментарий исходника

```
@return TRUE if the given path identifier is currently registered.
```

<a id="sym-1046977"></a>

## FBlueprintNamespaceRegistry::IsInclusivePath

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 57 · prototype

```
UE_API bool FBlueprintNamespaceRegistry::IsInclusivePath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043596)

Комментарий исходника

```
@return TRUE if the given path identifier is inclusive of any registered paths.

Example: If "MyProject.MyNamespace" is a registered path, then both "MyProject" and "MyProject.MyNamespace" are inclusive paths.

Also note if a registered path is removed, inclusive paths may still be valid. For instance, if both "MyProject.MyNamespace" and
"MyProject.MyNamespace_2" are registered paths, and "MyProject.MyNamespace_2" is removed, "MyProject" is still an inclusive path.
```

<a id="sym-1046978"></a>

## FBlueprintNamespaceRegistry::GetNamesUnderPath

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 63 · prototype

```
UE_API void FBlueprintNamespaceRegistry::GetNamesUnderPath(const FString & InPath,TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043598)

Комментарий исходника

```
@param InPath	Path identifier string (e.g. "X.Y" or "X.Y.").
@param OutNames	On output, an array containing the set of names rooted to the given path (e.g. "Z" in "X.Y.Z").
```

<a id="sym-1046979"></a>

## FBlueprintNamespaceRegistry::GetAllRegisteredPaths

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 68 · prototype

```
UE_API void FBlueprintNamespaceRegistry::GetAllRegisteredPaths(TArray<FString> & OutPaths) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043599)

Комментарий исходника

```
@param OutPaths	On output, contains the full set of all currently-registered namespace identifier paths.
```

<a id="sym-1046980"></a>

## FBlueprintNamespaceRegistry::RegisterNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 75 · prototype

```
UE_API void FBlueprintNamespaceRegistry::RegisterNamespace(const FString & InPath)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043602)

Комментарий исходника

```
Adds an explicit namespace identifier to the registry if not already included.

@param InPath	Path identifier string (e.g. "X.Y").
```

<a id="sym-1046981"></a>

## FBlueprintNamespaceRegistry::Rebuild

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 80 · prototype

```
UE_API void FBlueprintNamespaceRegistry::Rebuild()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043608)

Комментарий исходника

```
Recreates the namespace registry.
```

<a id="sym-1046982"></a>

## FBlueprintNamespaceRegistry::FBlueprintNamespaceRegistry

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 83 · prototype

```
UE_API FBlueprintNamespaceRegistry::FBlueprintNamespaceRegistry()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043587)

<a id="sym-1046983"></a>

## FBlueprintNamespaceRegistry::OnAssetAdded

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 86 · prototype

```
UE_API void FBlueprintNamespaceRegistry::OnAssetAdded(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043591)

Комментарий исходника

```
Asset registry event handler methods.
```

<a id="sym-1046984"></a>

## FBlueprintNamespaceRegistry::OnAssetRemoved

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 87 · prototype

```
UE_API void FBlueprintNamespaceRegistry::OnAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043592)

<a id="sym-1046985"></a>

## FBlueprintNamespaceRegistry::OnAssetRenamed

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 88 · prototype

```
UE_API void FBlueprintNamespaceRegistry::OnAssetRenamed(const FAssetData & AssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043593)

<a id="sym-1046986"></a>

## FBlueprintNamespaceRegistry::OnAssetRegistryFilesLoaded

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 89 · prototype

```
UE_API void FBlueprintNamespaceRegistry::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043594)

<a id="sym-1046987"></a>

## FBlueprintNamespaceRegistry::FindAndRegisterAllNamespaces

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 92 · prototype

```
UE_API void FBlueprintNamespaceRegistry::FindAndRegisterAllNamespaces()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043601)

Комментарий исходника

```
Namespace identifier registration methods.
```

<a id="sym-1046988"></a>

## FBlueprintNamespaceRegistry::RegisterNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 93 · prototype

```
UE_API void FBlueprintNamespaceRegistry::RegisterNamespace(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043603)

<a id="sym-1046989"></a>

## FBlueprintNamespaceRegistry::RegisterNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 94 · prototype

```
UE_API void FBlueprintNamespaceRegistry::RegisterNamespace(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043604)

<a id="sym-1046990"></a>

## FBlueprintNamespaceRegistry::ToggleDefaultNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 97 · prototype

```
UE_API void FBlueprintNamespaceRegistry::ToggleDefaultNamespace()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043605)

Комментарий исходника

```
Console command implementations (debugging/testing).
```

<a id="sym-1046991"></a>

## FBlueprintNamespaceRegistry::DumpAllRegisteredPaths

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 98 · prototype

```
UE_API void FBlueprintNamespaceRegistry::DumpAllRegisteredPaths()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043606)

<a id="sym-1046992"></a>

## FBlueprintNamespaceRegistry::OnDefaultNamespaceTypeChanged

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 99 · prototype

```
UE_API void FBlueprintNamespaceRegistry::OnDefaultNamespaceTypeChanged()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043607)

<a id="sym-1046993"></a>

## FBlueprintNamespaceRegistry::OnReloadComplete

Source/Editor/Kismet/Public/BlueprintNamespaceRegistry.h, строка 102 · prototype

```
UE_API void FBlueprintNamespaceRegistry::OnReloadComplete(EReloadCompleteReason InReason)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043595)

Комментарий исходника

```
Handler for hot reload / live coding completion events.
```

<a id="sym-1046994"></a>

## FBlueprintNamespaceUtilities::GetAssetNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 40 · prototype

```
UE_API FString FBlueprintNamespaceUtilities::GetAssetNamespace(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043611)

Комментарий исходника

```
Analyzes the given asset to determine its explicitly-assigned namespace identifier, or otherwise returns its default namespace.

@param InAssetData	Input asset data.
@return The unique Blueprint namespace identifier associated with the given asset, or an empty string if the asset belongs to the global namespace (default).
```

<a id="sym-1046995"></a>

## FBlueprintNamespaceUtilities::GetObjectNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 48 · prototype

```
UE_API FString FBlueprintNamespaceUtilities::GetObjectNamespace(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043612)

Комментарий исходника

```
Analyzes the given object to determine its explicitly-assigned namespace identifier, or otherwise returns its default namespace.

@param InObject		A reference to the input object.
@return The unique Blueprint namespace identifier associated with the given object, or an empty string if the object belongs to the global namespace (default).
```

<a id="sym-1046996"></a>

## FBlueprintNamespaceUtilities::GetObjectNamespace

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 56 · prototype

```
UE_API FString FBlueprintNamespaceUtilities::GetObjectNamespace(const FSoftObjectPath & InObjectPath)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043613)

Комментарий исходника

```
Analyzes the given object path to determine its explicitly-assigned namespace identifier, or otherwise returns its default namespace.

@param InObjectPath	Path to the given object (may not be loaded yet).
@return The unique Blueprint namespace identifier associated with the given object (even if unloaded), or an empty string if the object belongs to the global namespace (default).
```

<a id="sym-1046997"></a>

## FBlueprintNamespaceUtilities::GetPropertyValueNamespaces

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 65 · prototype

```
UE_API void FBlueprintNamespaceUtilities::GetPropertyValueNamespaces(const FProperty * InProperty,const void * InContainer,TSet<FString> & OutNamespaces)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043614)

Комментарий исходника

```
Analyzes a property value to determine explicitly-assigned namespace identifiers from any object references, or otherwise returns the default namespace for each occurrence (default).

@param InProperty	The property for which we will analyze the value.
@param InContainer	The source address of the struct/object containing the property's value.
@param OutNamespaces	Zero or more unique namespace identifier(s) referenced by the property value. An entry with an empty string equates to the default global namespace.
```

<a id="sym-1046998"></a>

## FBlueprintNamespaceUtilities::GetSharedGlobalImports

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 72 · prototype

```
UE_API void FBlueprintNamespaceUtilities::GetSharedGlobalImports(TSet<FString> & OutNamespaces)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043615)

Комментарий исходника

```
Gathers the set of global namespaces that are implicitly imported by all Blueprint assets.

@param OutNamespaces	Zero or more unique namespace identifier(s) representing the shared global namespace set.
```

<a id="sym-1046999"></a>

## FBlueprintNamespaceUtilities::GetDefaultImportsForObject

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 80 · prototype

```
UE_API void FBlueprintNamespaceUtilities::GetDefaultImportsForObject(const UObject * InObject,TSet<FString> & OutNamespaces)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043616)

Комментарий исходника

```
Gathers the set of default namespaces that are implicitly imported by a given object's type.

@param InObject		A reference to a loaded object or type.
@param OutNamespaces	Zero or more unique namespace identifier(s) representing the type's default namespace set.
```

<a id="sym-1047000"></a>

## FBlueprintNamespaceUtilities::SetDefaultBlueprintNamespaceType

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 87 · prototype

```
UE_API void FBlueprintNamespaceUtilities::SetDefaultBlueprintNamespaceType(EDefaultBlueprintNamespaceType InType)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043617)

Комментарий исходника

```
Sets the default Blueprint namespace type that objects/assets should use when not explicitly assigned.

@param InType		Default namespace type to use.
```

