# Записи 1003001–1004000

[По модулям](README.md) · [Предыдущий том](symbols-1003.md) · [Следующий том](symbols-1005.md)

<a id="sym-1003001"></a>

## FSchematicGraphGroupNode::OnClicked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 183 · prototype

```
FReply FSchematicGraphGroupNode::OnClicked(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002556)

<a id="sym-1003002"></a>

## FSchematicGraphGroupNode::OnDragOver

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 184 · prototype

```
void FSchematicGraphGroupNode::OnDragOver()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002557)

<a id="sym-1003003"></a>

## FSchematicGraphGroupNode::OnDragLeave

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 185 · prototype

```
void FSchematicGraphGroupNode::OnDragLeave()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002558)

<a id="sym-1003004"></a>

## FSchematicGraphGroupNode::IsExpanded

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 187 · prototype

```
bool FSchematicGraphGroupNode::IsExpanded() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002547)

<a id="sym-1003005"></a>

## FSchematicGraphGroupNode::IsExpanding

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 188 · prototype

```
bool FSchematicGraphGroupNode::IsExpanding() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002548)

<a id="sym-1003006"></a>

## FSchematicGraphGroupNode::IsCollapsing

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 189 · prototype

```
bool FSchematicGraphGroupNode::IsCollapsing() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002549)

<a id="sym-1003007"></a>

## FSchematicGraphGroupNode::GetExpansionState

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 190 · prototype

```
float FSchematicGraphGroupNode::GetExpansionState() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002550)

<a id="sym-1003008"></a>

## FSchematicGraphGroupNode::SetExpanded

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 191 · prototype

```
void FSchematicGraphGroupNode::SetExpanded(bool InExpanded,bool bAutoCloseParentGroups=false)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002551)

<a id="sym-1003009"></a>

## FSchematicGraphGroupNode::GetExpansionColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 192 · function

```
FLinearColor FSchematicGraphGroupNode::GetExpansionColor() const
```

AST · строки 192–192

```
192 Возвращает ExpansionColor
```

<a id="sym-1003010"></a>

## FSchematicGraphGroupNode::SetExpansionColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 193 · function

```
void FSchematicGraphGroupNode::SetExpansionColor(FLinearColor InExpansionColor)
```

Выполняет присваивание ExpansionColor из InExpansionColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–193

```
193 Записывает в ExpansionColor значение InExpansionColor
```

<a id="sym-1003011"></a>

## FSchematicGraphGroupNode::GetExpansionRadius

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 194 · function

```
float FSchematicGraphGroupNode::GetExpansionRadius() const
```

AST · строки 194–194

```
194 Возвращает ExpansionRadius
```

<a id="sym-1003012"></a>

## FSchematicGraphGroupNode::SetExpansionRadius

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 195 · function

```
void FSchematicGraphGroupNode::SetExpansionRadius(float InExpansionRadius)
```

Выполняет присваивание ExpansionRadius из InExpansionRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–195

```
195 Записывает в ExpansionRadius значение InExpansionRadius
```

<a id="sym-1003013"></a>

## FSchematicGraphGroupNode::GetDelayDuration

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 196 · prototype

```
float FSchematicGraphGroupNode::GetDelayDuration(bool bEnter) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002559)

<a id="sym-1003014"></a>

## FSchematicGraphGroupNode::SetDelayDuration

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 197 · function

```
void FSchematicGraphGroupNode::SetDelayDuration(bool bEnter,float InDelayDuration)
```

AST · строки 197–197

```
197 Записывает в (bEnter ? EnterDelayDuration : LeaveDelayDuration) значение InDelayDuration
```

<a id="sym-1003015"></a>

## FSchematicGraphGroupNode::GetAnimationSettings

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 201 · function

```
const TEasingAttributeInterpolator<float>::FSettings & FSchematicGraphGroupNode::GetAnimationSettings() const
```

Границы Ctags · строки 201–201

```
201 Возвращает AnimationSettings
```

<a id="sym-1003016"></a>

## FSchematicGraphGroupNode::SetAnimationSettings

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 202 · prototype

```
void FSchematicGraphGroupNode::SetAnimationSettings(const TEasingAttributeInterpolator<float>::FSettings & InSettings)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002560)

<a id="sym-1003017"></a>

## FSchematicGraphAutoGroupNode::SCHEMATICGRAPHNODE_BODY

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 219 · prototype

```
FSchematicGraphAutoGroupNode::SCHEMATICGRAPHNODE_BODY(FSchematicGraphAutoGroupNode,FSchematicGraphGroupNode) const
```

[Одноимённые определения макроса](macros.md#macro-1763)

<a id="sym-1003018"></a>

## FSchematicGraphStyle::FSchematicGraphStyle

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphStyle.h, строка 18 · function

```
FSchematicGraphStyle::FSchematicGraphStyle()
```

AST · строки 18–46

```
19 Инициализирует — : FSlateStyleSet("SchematicGraphStyle")
21 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
22 Объявляет — const FVector2D Icon14x14(14.0f, 14.0f);
23 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
24 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
25 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
26 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
27 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
28 Объявляет — const FVector2D Icon128x128(128.0f, 128.0f);
29 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor/Slate");
30 Вызывает SetContentRoot(EngineEditorSlateDir)
31 Вызывает SetCoreContentRoot(EngineEditorSlateDir)
33 Вызывает Set("Schematic.Background", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Background", Icon128x128))
34 Вызывает Set("Schematic.Group", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Group", Icon128x128))
35 Вызывает Set("Schematic.Outline.Single", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Outline_Single", Icon128x128))
36 Вызывает Set("Schematic.Outline.Double", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Outline_Double", Icon128x128))
37 Вызывает Set("Schematic.Dot.Small", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Dot_Small", Icon128x128))
38 Вызывает Set("Schematic.Dot.Medium", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Dot_Medium", Icon128x128))
39 Вызывает Set("Schematic.Dot.Large", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Dot_Large", Icon128x128))
40 Вызывает Set("Schematic.Dot.Group", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Dot_Group", Icon128x128))
41 Вызывает Set("Schematic.Tag.Background", new IMAGE_BRUSH_SVG("SchematicGraph/Schematic_Tag_Background", Icon128x128))
43 Вызывает Set("Schematic.Label.Background", new FSlateRoundedBoxBrush(FStyleColors::White, 4.0f, FStyleColors::Transparent, 0.0f))
45 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1003019"></a>

## FSchematicGraphStyle::Get

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphStyle.h, строка 48 · prototype

```
UE_API FSchematicGraphStyle & FSchematicGraphStyle::Get()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002258)

<a id="sym-1003020"></a>

## FSchematicGraphStyle::~FSchematicGraphStyle

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphStyle.h, строка 50 · function

```
FSchematicGraphStyle::~FSchematicGraphStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1003021"></a>

## FSchematicGraphTag::FSchematicGraphTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 17 · prototype

```
FSchematicGraphTag FSchematicGraphTag::FSchematicGraphTag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1003022"></a>

## FSchematicGraphTag::GetNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 19 · prototype

```
const FSchematicGraphNode * FSchematicGraphTag::GetNode() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002563)

<a id="sym-1003023"></a>

## FSchematicGraphTag::GetGuid

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 20 · function

```
const FGuid & FSchematicGraphTag::GetGuid() const
```

Границы Ctags · строки 20–20

```
20 Возвращает Guid
```

<a id="sym-1003024"></a>

## FSchematicGraphTag::GetBackgroundColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 21 · function

```
FLinearColor FSchematicGraphTag::GetBackgroundColor() const
```

AST · строки 21–21

```
21 Возвращает BackgroundColor
```

<a id="sym-1003025"></a>

## FSchematicGraphTag::SetBackgroundColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 22 · function

```
void FSchematicGraphTag::SetBackgroundColor(const FLinearColor & InBackgroundColor)
```

Выполняет присваивание BackgroundColor из InBackgroundColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в BackgroundColor значение InBackgroundColor
```

<a id="sym-1003026"></a>

## FSchematicGraphTag::GetForegroundColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 23 · function

```
FLinearColor FSchematicGraphTag::GetForegroundColor() const
```

AST · строки 23–23

```
23 Возвращает ForegroundColor
```

<a id="sym-1003027"></a>

## FSchematicGraphTag::SetForegroundColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 24 · function

```
void FSchematicGraphTag::SetForegroundColor(const FLinearColor & InForegroundColor)
```

Выполняет присваивание ForegroundColor из InForegroundColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в ForegroundColor значение InForegroundColor
```

<a id="sym-1003028"></a>

## FSchematicGraphTag::GetLabelColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 25 · function

```
FLinearColor FSchematicGraphTag::GetLabelColor() const
```

AST · строки 25–25

```
25 Возвращает LabelColor
```

<a id="sym-1003029"></a>

## FSchematicGraphTag::SetLabelColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 26 · function

```
void FSchematicGraphTag::SetLabelColor(const FLinearColor & InLabelColor)
```

Выполняет присваивание LabelColor из InLabelColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в LabelColor значение InLabelColor
```

<a id="sym-1003030"></a>

## FSchematicGraphTag::GetBackgroundBrush

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 27 · function

```
const FSlateBrush * FSchematicGraphTag::GetBackgroundBrush() const
```

AST · строки 27–27

```
27 Возвращает BackgroundBrush
```

<a id="sym-1003031"></a>

## FSchematicGraphTag::SetBackgroundBrush

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 28 · function

```
void FSchematicGraphTag::SetBackgroundBrush(const FSlateBrush * InBackgroundBrush)
```

Выполняет присваивание BackgroundBrush из InBackgroundBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в BackgroundBrush значение InBackgroundBrush
```

<a id="sym-1003032"></a>

## FSchematicGraphTag::GetForegroundBrush

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 29 · function

```
const FSlateBrush * FSchematicGraphTag::GetForegroundBrush() const
```

AST · строки 29–29

```
29 Возвращает ForegroundBrush
```

<a id="sym-1003033"></a>

## FSchematicGraphTag::SetForegroundBrush

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 30 · function

```
void FSchematicGraphTag::SetForegroundBrush(const FSlateBrush * InForegroundBrush)
```

Выполняет присваивание ForegroundBrush из InForegroundBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в ForegroundBrush значение InForegroundBrush
```

<a id="sym-1003034"></a>

## FSchematicGraphTag::GetLabel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 31 · function

```
FText FSchematicGraphTag::GetLabel() const
```

AST · строки 31–31

```
31 Возвращает Label
```

<a id="sym-1003035"></a>

## FSchematicGraphTag::SetLabel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 32 · function

```
void FSchematicGraphTag::SetLabel(const FText & InLabel)
```

Выполняет присваивание Label из InLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в Label значение InLabel
```

<a id="sym-1003036"></a>

## FSchematicGraphTag::GetToolTip

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 33 · function

```
FText FSchematicGraphTag::GetToolTip() const
```

AST · строки 33–33

```
33 Возвращает ToolTip
```

<a id="sym-1003037"></a>

## FSchematicGraphTag::SetToolTip

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 34 · function

```
void FSchematicGraphTag::SetToolTip(const FText & InToolTip)
```

Выполняет присваивание ToolTip из InToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в ToolTip значение InToolTip
```

<a id="sym-1003038"></a>

## FSchematicGraphTag::GetPlacementAngle

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 35 · function

```
float FSchematicGraphTag::GetPlacementAngle() const
```

AST · строки 35–35

```
35 Возвращает PlacementAngle
```

<a id="sym-1003039"></a>

## FSchematicGraphTag::SetPlacementAngle

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 36 · function

```
void FSchematicGraphTag::SetPlacementAngle(float InPlacementAngle)
```

Выполняет присваивание PlacementAngle из InPlacementAngle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в PlacementAngle значение InPlacementAngle
```

<a id="sym-1003040"></a>

## FSchematicGraphTag::GetVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 37 · function

```
ESchematicGraphVisibility::Type FSchematicGraphTag::GetVisibility() const
```

AST · строки 37–37

```
37 Возвращает Visibility
```

<a id="sym-1003041"></a>

## FSchematicGraphTag::SetVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 38 · function

```
void FSchematicGraphTag::SetVisibility(ESchematicGraphVisibility::Type InVisibility)
```

Выполняет присваивание Visibility из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в Visibility значение InVisibility
```

<a id="sym-1003042"></a>

## FSchematicGraphGroupTag::SCHEMATICGRAPHTAG_BODY

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 62 · prototype

```
FSchematicGraphGroupTag::SCHEMATICGRAPHTAG_BODY(FSchematicGraphGroupTag,FSchematicGraphTag)
```

[Одноимённые определения макроса](macros.md#macro-1764)

<a id="sym-1003043"></a>

## FSchematicGraphGroupTag::GetVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 66 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphGroupTag::GetVisibility() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002564)

<a id="sym-1003044"></a>

## FSchematicGraphGroupTag::GetLabel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphTag.h, строка 67 · prototype

```
FText FSchematicGraphGroupTag::GetLabel() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002565)

<a id="sym-1003045"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicViewportTabSummoner.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSchematicViewportCreated,const TSharedRef<class SSchematicGraphPanel> &)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSchematicViewportCreated,const TSharedRef<class SSchematicGraphPanel> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1003046"></a>

## FSchematicViewportArgs::FSchematicViewportArgs

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicViewportTabSummoner.h, строка 16 · function

```
FSchematicViewportArgs::FSchematicViewportArgs()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-1003047"></a>

## FSchematicViewportTabSummoner::FSchematicViewportTabSummoner

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicViewportTabSummoner.h, строка 33 · prototype

```
FSchematicViewportTabSummoner::FSchematicViewportTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const FSchematicViewportArgs & InArgs)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002566)

<a id="sym-1003048"></a>

## FSchematicViewportTabSummoner::RegisterTabSpawner

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicViewportTabSummoner.h, строка 35 · prototype

```
FTabSpawnerEntry & FSchematicViewportTabSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002567)

<a id="sym-1003049"></a>

## FSchematicViewportTabSummoner::CreateTabBody

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicViewportTabSummoner.h, строка 36 · prototype

```
TSharedRef<SWidget> FSchematicViewportTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002569)

<a id="sym-1003050"></a>

## UAnimationModifier::UAnimationModifier

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 43 · function

```
UAnimationModifier::UAnimationModifier()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1003051"></a>

## UAnimationModifier::ApplyToAnimationSequence

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 47 · function

```
void UAnimationModifier::ApplyToAnimationSequence(UAnimSequence * AnimSequence) const
```

AST · строки 47–162

```
49 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
51 Вызывает checkf(AnimSequence, TEXT("Invalid Animation Sequence supplied"))
54 Вызывает AnimSequence->WaitOnExistingCompression()
56 Объявляет — USkeleton* Skeleton = AnimSequence->GetSkeleton();
57 Вызывает checkf(Skeleton, TEXT("Invalid Skeleton for supplied Animation Sequence"))
60 Объявляет — FCategoryLogOutputFilter OutputLog;
61 Вызывает OutputLog.SetAutoEmitLineTerminator(true)
62 Вызывает OutputLog.AddCategoryName("LogAnimationBlueprintLibrary")
63 Вызывает OutputLog.AddCategoryName("LogAnimation")
65 Вызывает GLog->AddOutputDevice(&OutputLog)
67 Объявляет — bool AppliedModifierOuterWasCreated = false;
68 Объявляет — UObject* AppliedModifierOuter = AnimSequence->GetAssetUserData<UAnimationModifiersAssetUserData>();
69 Если (!AppliedModifierOuter)
71   Записывает в AppliedModifierOuterWasCreated значение true
72   Записывает в AppliedModifierOuter значение FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(AnimSequence)
75 Объявляет — UAnimationModifier* AppliedModifier = DuplicateObject(this, AppliedModifierOuter);
77 Записывает в AppliedModifier->RevisionGuid значение GetLatestRevisionGuid()
79 Вызывает AnimSequence->Modify()
81 Объявляет — FTransaction AnimationDataTransaction;
82 Вызывает AnimationDataTransaction.SaveObject(AnimSequence)
83 Вызывает AnimationDataTransaction.SaveObject(Skeleton)
86 Объявляет — IAnimationDataModel::FEvaluationAndModificationLock EvaluationAndModificationLock(*AnimSequence->GetDataModelInterface());
88 Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(AnimSequence->GetController(), LOCTEXT("ApplyModifierBracket", "Applying Animation Modifier"));
91 Если (UAnimationModifier* PreviouslyAppliedModifier = GetAppliedModifier(AnimSequence))
94   Вызывает AnimationDataTransaction.SaveObject(PreviouslyAppliedModifier)
95   Вызывает PreviouslyAppliedModifier->ExecuteOnRevert(AnimSequence)
100 Вызывает AppliedModifier->ExecuteOnApply(AnimSequence)
104 Вызывает GLog->RemoveOutputDevice(&OutputLog)
107 Объявляет — const bool bWarnings = OutputLog.ContainsWarnings();
108 Объявляет — const bool bErrors = OutputLog.ContainsErrors();
109 Объявляет — bool bShouldRevert = bErrors;
112 Объявляет — static const FText MessageTitle = LOCTEXT("ModifierDialogTitle", "Modifier has generated errors.");
113 Если (bErrors)
115   Объявляет — const FText ErrorMessage = FText::FormatOrdered(LOCTEXT("ModifierErrorDescription", "Modifier: {0}\nAsset: {1}\n{2}\nResolve the errors before trying to apply again."), FText::FromString(GetClass()->GetPathName()), FText::FromString(CurrentAnimSequence->GetPathName()), FText::FromString(OutputLog));
119   Вызывает UE::Anim::FApplyModifiersScope::HandleError(this, ErrorMessage, MessageTitle)
123 Если (bWarnings && !bShouldRevert)
125   Объявляет — const FText WarningMessage = FText::FormatOrdered(LOCTEXT("ModifierWarningDescription", "Modifier: {0}\nAsset: {1}\n{2}\nAre you sure you want to apply it?"), FText::FromString(GetClass()->GetPathName()), FText::FromString(CurrentAnimSequence->GetPathName()), FText::FromString(OutputLog));
129   Записывает в bShouldRevert значение !UE::Anim::FApplyModifiersScope::HandleWarning(this, WarningMessage, MessageTitle)
133 Если (bShouldRevert)
135   Объявляет — IAnimationDataModel::FEvaluationAndModificationLock EvaluationAndModificationLock(*AnimSequence->GetDataModelInterface());
137   Вызывает AnimationDataTransaction.BeginOperation()
138   Вызывает AnimationDataTransaction.Apply()
139   Вызывает AnimationDataTransaction.EndOperation()
140   Вызывает AnimSequence->RefreshCacheData()
141   Вызывает AppliedModifier->MarkAsGarbage()
142   Если (AppliedModifierOuterWasCreated)
145     Вызывает AppliedModifierOuter->MarkAsGarbage()
148 Иначе
150   Вызывает SetAppliedModifier(AnimSequence, AppliedModifier)
152   Если (Skeleton->GetPackage()->IsDirty())
154     Вызывает Skeleton->PostEditChange()
156   Если (AnimSequence->GetPackage()->IsDirty())
158     Вызывает AnimSequence->PostEditChange()
159     Вызывает AnimSequence->RefreshCacheData()
```

<a id="sym-1003052"></a>

## UAnimationModifier::UpdateCompressedAnimationData

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 164 · function

```
void UAnimationModifier::UpdateCompressedAnimationData()
```

AST · строки 164–170

```
166 Если (CurrentAnimSequence->IsCompressedDataOutOfDate())
168   Вызывает CurrentAnimSequence->CacheDerivedDataForCurrentPlatform()
```

<a id="sym-1003053"></a>

## UAnimationModifier::RevertFromAnimationSequence

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 172 · function

```
void UAnimationModifier::RevertFromAnimationSequence(class UAnimSequence * AnimSequence) const
```

AST · строки 172–218

```
174 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
176 Вызывает checkf(AnimSequence, TEXT("Invalid Animation Sequence supplied"))
177 Объявляет — USkeleton* Skeleton = AnimSequence->GetSkeleton();
178 Вызывает checkf(Skeleton, TEXT("Invalid Skeleton for supplied Animation Sequence"))
180 Объявляет — UAnimationModifier* PreviouslyAppliedModifier = FindAndRemoveAppliedModifier(AnimSequence);
185 Объявляет — bool AppliedModifierOwnedByAnimation = true;
186 Если (!PreviouslyAppliedModifier)
188   Записывает в PreviouslyAppliedModifier значение GetLegacyPreviouslyAppliedModifierForModifierOnSkeleton()
189   Если (PreviouslyAppliedModifier)
191     Записывает в AppliedModifierOwnedByAnimation значение false
195 Если (PreviouslyAppliedModifier)
199   Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(AnimSequence->GetController(), LOCTEXT("ApplyModifierBracket", "Applying Animation Modifier"));
200   Вызывает PreviouslyAppliedModifier->ExecuteOnRevert(AnimSequence)
203   Если (AppliedModifierOwnedByAnimation)
205     Вызывает PreviouslyAppliedModifier->MarkAsGarbage()
208   Если (Skeleton->GetPackage()->IsDirty())
210     Вызывает Skeleton->PostEditChange()
212   Если (AnimSequence->GetPackage()->IsDirty())
214     Вызывает AnimSequence->PostEditChange()
215     Вызывает AnimSequence->RefreshCacheData()
```

<a id="sym-1003054"></a>

## UAnimationModifier::CanRevert

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 220 · function

```
bool UAnimationModifier::CanRevert(IInterface_AssetUserData * AssetUserDataInterface) const
```

AST · строки 220–223

```
222 Возвращает GetAppliedModifier(AssetUserDataInterface) != nullptr
```

<a id="sym-1003055"></a>

## UAnimationModifier::GetAppliedModifier

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 225 · function

```
UAnimationModifier * UAnimationModifier::GetAppliedModifier(IInterface_AssetUserData * AssetUserDataInterface) const
```

AST · строки 225–244

```
227 Если (UAnimationModifiersAssetUserData* AssetData = AssetUserDataInterface->GetAssetUserData<UAnimationModifiersAssetUserData>())
229   Объявляет — TObjectPtr<UAnimationModifier>* AppliedModifier = AssetData->AppliedModifiers.Find(this);
230   Если (AppliedModifier)
232     Возвращает AppliedModifier->Get()
238 Если (UAnimationModifier* LegacyAppliedModifierOnSkeleton = GetLegacyPreviouslyAppliedModifierForModifierOnSkeleton())
240   Возвращает LegacyAppliedModifierOnSkeleton
243 Возвращает nullptr
```

<a id="sym-1003056"></a>

## UAnimationModifier::FindAndRemoveAppliedModifier

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 246 · function

```
UAnimationModifier * UAnimationModifier::FindAndRemoveAppliedModifier(TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface) const
```

AST · строки 246–260

```
248 Если (UAnimationModifiersAssetUserData* AssetData = AssetUserDataInterface->GetAssetUserData<UAnimationModifiersAssetUserData>())
250   Объявляет — TObjectPtr<UAnimationModifier> AppliedModifier = nullptr;
251   Вызывает AssetData->AppliedModifiers.RemoveAndCopyValue(this, AppliedModifier)
252   Если (AppliedModifier)
254     Вызывает AssetData->Modify()
255     Вызывает AssetUserDataInterface.GetObject()->Modify()
257   Возвращает AppliedModifier.Get()
259 Возвращает nullptr
```

<a id="sym-1003057"></a>

## UAnimationModifier::SetAppliedModifier

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 262 · function

```
void UAnimationModifier::SetAppliedModifier(TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface,UAnimationModifier * AppliedModifier) const
```

AST · строки 262–276

```
264 Если (UAnimationModifiersAssetUserData* AssetData = FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(AssetUserDataInterface))
266   Объявляет — TObjectPtr<UAnimationModifier>& Modifier = AssetData->AppliedModifiers.FindOrAdd(this);
268   Если (Modifier)
270     Вызывает Modifier->MarkAsGarbage()
272   Записывает в Modifier значение AppliedModifier
273   Вызывает AssetData->Modify()
274   Вызывает AssetUserDataInterface.GetObject()->Modify()
```

<a id="sym-1003058"></a>

## UAnimationModifier::IsLatestRevisionApplied

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 278 · function

```
bool UAnimationModifier::IsLatestRevisionApplied(IInterface_AssetUserData * AssetUserDataInterface) const
```

AST · строки 278–285

```
280 Если (UAnimationModifier* AppliedModifier = GetAppliedModifier(AssetUserDataInterface))
282   Возвращает AppliedModifier->RevisionGuid == GetLatestRevisionGuid()
284 Возвращает false
```

<a id="sym-1003059"></a>

## UAnimationModifier::GetLegacyPreviouslyAppliedModifierForModifierOnSkeleton

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 287 · function

```
UAnimationModifier * UAnimationModifier::GetLegacyPreviouslyAppliedModifierForModifierOnSkeleton() const
```

AST · строки 287–307

```
291 Если (UAnimationModifiersAssetUserData* AssetData = Cast<UAnimationModifiersAssetUserData>(GetOuter()))
293   Если (USkeleton* Skeleton = Cast<USkeleton>(AssetData->GetOuter()))
295     Если (TObjectPtr<UAnimationModifier>* PtrToModifier = AssetData->AppliedModifiers.Find(this))
299       Если (PtrToModifier->GetClass() != UAnimationAsset::StaticClass())
301         Возвращает PtrToModifier->Get()
306 Возвращает nullptr
```

<a id="sym-1003060"></a>

## UAnimationModifier::GetLatestRevisionGuid

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 309 · function

```
FGuid UAnimationModifier::GetLatestRevisionGuid() const
```

AST · строки 309–312

```
311 Возвращает GetDefault<UAnimationModifier>(GetClass())->RevisionGuid
```

<a id="sym-1003061"></a>

## UAnimationModifier::GetAssetRegistryTagsForAppliedModifiersFromSkeleton

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 314 · function

```
void UAnimationModifier::GetAssetRegistryTagsForAppliedModifiersFromSkeleton(FAssetRegistryTagsContext Context)
```

AST · строки 314–341

```
316 Объявляет — const UObject* Object = Context.GetObject();
317 Объявляет — FString ModifiersList;
318 Если (UAnimSequence* AnimSequence = const_cast<UAnimSequence*>(Cast<UAnimSequence>(Object)))
320   Если (USkeleton* Skeleton = AnimSequence->GetSkeleton())
322     Если (UAnimationModifiersAssetUserData* SkeletonAssetData = Skeleton->GetAssetUserData<UAnimationModifiersAssetUserData>())
324       Перебор — for (const UAnimationModifier* Modifier : SkeletonAssetData->GetAnimationModifierInstances())
326         Если (const UAnimationModifier* AppliedModifier = Modifier->GetAppliedModifier(AnimSequence))
329           Объявляет — FString Revision;
330           Вызывает AppliedModifier->RevisionGuid.AppendString(Revision, EGuidFormats::Short)
331           Обновляет ModifiersList операцией += с FString::Printf(TEXT("%s%c%s%c"), *Modifier->GetName(), AnimationModifiersAssignment, *Revision, AnimationModifiersDelimiter)
334       Если (!ModifiersList.IsEmpty())
336         Вызывает Context.AddTag(FAssetRegistryTag(AnimationModifiersTag, ModifiersList, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1003062"></a>

## UAnimationModifier::RemoveLegacyPreviousAppliedModifierOnSkeleton

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 344 · function

```
void UAnimationModifier::RemoveLegacyPreviousAppliedModifierOnSkeleton(USkeleton * Skeleton)
```

AST · строки 344–350

```
346 Если (UAnimationModifier* AppliedModifier = FindAndRemoveAppliedModifier(Skeleton))
348   Вызывает AppliedModifier->MarkAsGarbage()
```

<a id="sym-1003063"></a>

## UAnimationModifier::PostInitProperties

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 352 · function

```
void UAnimationModifier::PostInitProperties()
```

AST · строки 352–356

```
354 Вызывает Super::PostInitProperties()
355 Вызывает UpdateNativeRevisionGuid()
```

<a id="sym-1003064"></a>

## UAnimationModifier::Serialize

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 358 · function

```
void UAnimationModifier::Serialize(FArchive & Ar)
```

AST · строки 358–374

```
360 Вызывает Super::Serialize(Ar)
361 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
364 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::SerializeAnimModifierState)
366   Объявляет — UObject* AssetData = GetOuter();
367   Объявляет — UObject* AnimationOrSkeleton = AssetData ? AssetData->GetOuter() : nullptr;
368   Если (AnimationOrSkeleton)
370     Вызывает SetAppliedModifier(AnimationOrSkeleton, DuplicateObject(this, GetOuter()))
372   Вызывает Modify()
```

<a id="sym-1003065"></a>

## UAnimationModifier::PostLoad

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 376 · function

```
void UAnimationModifier::PostLoad()
```

AST · строки 376–429

```
378 Вызывает Super::PostLoad()
380 Объявляет — UClass* Class = GetClass();
381 Объявляет — UObject* DefaultObject = Class->GetDefaultObject();
384 Если (DefaultObject == this)
387   Если (!RevisionGuid.IsValid())
389     Вызывает UpdateRevisionGuid(GetClass())
390     Вызывает MarkPackageDirty()
394 Если (PreviouslyAppliedModifier_DEPRECATED)
397   Записывает в PreviouslyAppliedModifier_DEPRECATED->RevisionGuid значение this->AppliedGuid_DEPRECATED
398   Если (UAnimationModifiersAssetUserData* AssetData = Cast<UAnimationModifiersAssetUserData>(GetOuter()))
400     Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(AssetData->GetOuter()))
402       Вызывает UE_LOGF(LogAnimation, Log, "Upgrading Applied Animation Modifier on Sequence %ls.", *AssetData->GetOuter()->GetName())
403       Объявляет — UAnimationModifier* AppliedModifier = PreviouslyAppliedModifier_DEPRECATED;
404       Записывает в PreviouslyAppliedModifier_DEPRECATED значение nullptr
405       Вызывает SetAppliedModifier(AnimSequence, AppliedModifier)
407     Иначе
407       Если (USkeleton* Skeleton = Cast<USkeleton>(AssetData->GetOuter()))
409         Вызывает UE_LOGF(LogAnimation, Warning, "Upgrading Applied Animation Modifier %ls on Skeleton %ls, please reapply the modifier.", *GetName(), *AssetData->GetOuter()->GetName())
410         Объявляет — UAnimationModifier* AppliedModifier = PreviouslyAppliedModifier_DEPRECATED;
411         Записывает в PreviouslyAppliedModifier_DEPRECATED значение nullptr
412         Вызывает SetAppliedModifier(Skeleton, AppliedModifier)
414       Иначе
416         Вызывает UE_LOGF(LogAnimation, Error, "Upgrading Applied Animation Modifier on Unknown type of asset %ls, Ignored.", *AssetData->GetOuter()->GetName())
417         Вызывает PreviouslyAppliedModifier_DEPRECATED->MarkAsGarbage()
418         Записывает в PreviouslyAppliedModifier_DEPRECATED значение nullptr
421   Иначе
423     Вызывает UE_LOGF(LogAnimation, Error, "Upgrading Applied Animation Modifier on Unknown asset, Ignored.")
424     Вызывает PreviouslyAppliedModifier_DEPRECATED->MarkAsGarbage()
425     Записывает в PreviouslyAppliedModifier_DEPRECATED значение nullptr
427   Вызывает this->Modify()
```

<a id="sym-1003066"></a>

## UAnimationModifier::GetSkeleton

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 431 · function

```
const USkeleton * UAnimationModifier::GetSkeleton()
```

AST · строки 431–434

```
433 Возвращает CurrentSkeleton
```

<a id="sym-1003067"></a>

## UAnimationModifier::UpdateRevisionGuid

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 436 · function

```
void UAnimationModifier::UpdateRevisionGuid(UClass * ModifierClass)
```

AST · строки 436–443

```
438 Если (ModifierClass)
440   Записывает в RevisionGuid значение FGuid::NewGuid()
```

<a id="sym-1003068"></a>

## UAnimationModifier::UpdateNativeRevisionGuid

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 445 · function

```
void UAnimationModifier::UpdateNativeRevisionGuid()
```

AST · строки 445–465

```
447 Объявляет — UClass* Class = GetClass();
449 Если (this == GetDefault<UAnimationModifier>(Class))
452   Если (StoredNativeRevision != GetNativeClassRevision())
455     Вызывает UpdateRevisionGuid(Class)
456     Записывает в StoredNativeRevision значение GetNativeClassRevision()
458     Вызывает MarkPackageDirty()
461     Вызывает SaveConfig()
462     Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-1003069"></a>

## UAnimationModifier::ExecuteOnRevert

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 467 · function

```
void UAnimationModifier::ExecuteOnRevert(UAnimSequence * InAnimSequence)
```

AST · строки 467–474

```
469 Записывает в CurrentAnimSequence значение InAnimSequence
470 Записывает в CurrentSkeleton значение InAnimSequence->GetSkeleton()
471 Вызывает OnRevert(InAnimSequence)
472 Записывает в CurrentAnimSequence значение nullptr
473 Записывает в CurrentSkeleton значение nullptr
```

<a id="sym-1003070"></a>

## UAnimationModifier::ExecuteOnApply

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 476 · function

```
void UAnimationModifier::ExecuteOnApply(UAnimSequence * InAnimSequence)
```

AST · строки 476–483

```
478 Записывает в CurrentAnimSequence значение InAnimSequence
479 Записывает в CurrentSkeleton значение InAnimSequence->GetSkeleton()
480 Вызывает OnApply(InAnimSequence)
481 Записывает в CurrentAnimSequence значение nullptr
482 Записывает в CurrentSkeleton значение nullptr
```

<a id="sym-1003071"></a>

## UAnimationModifier::ApplyToAll

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 485 · function

```
void UAnimationModifier::ApplyToAll(TSubclassOf<UAnimationModifier> ModifierSubClass,bool bForceApply)
```

AST · строки 485–527

```
487 Если (UClass* ModifierClass = ModifierSubClass.Get())
490   Вызывает LoadModifierReferencers(ModifierSubClass)
492   Перебор — for (UAnimationModifiersAssetUserData* AssetUserData : TObjectRange<UAnimationModifiersAssetUserData>{})
494     Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AssetUserData->GetOuter());
495     Объявляет — USkeleton* Skeleton = Cast<USkeleton>(AssetUserData->GetOuter());
496     Вызывает ensure(AnimSequence || Skeleton)
498     Объявляет — TUniquePtr<IAnimationDataController::FScopedBracket> ScopedBracket;
499     Если (AnimSequence)
501       Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
502       Записывает в ScopedBracket значение MakeUnique<IAnimationDataController::FScopedBracket>(Controller, LOCTEXT("ApplyingAnimationModifier", "Applying Animation Modifiers"))
505     Перебор — for (UAnimationModifier* Modifier : AssetUserData->AnimationModifierInstances)
507       Если (Modifier->GetClass() == ModifierClass && IsValidChecked(Modifier))
509         Если (AnimSequence)
511           Если (bForceApply || !Modifier->IsLatestRevisionApplied(AnimSequence))
513             Вызывает Modifier->ApplyToAnimationSequence(AnimSequence)
516         Иначе
516           Если (Skeleton)
521             Вызывает UE_LOGF(LogAnimation, Warning, "Animation Modifier %ls on Skeleton %ls was skipped, please manually apply it from Skeleton", *ModifierClass->GetName(), *Skeleton->GetName())
```

<a id="sym-1003072"></a>

## UAnimationModifier::LoadModifierReferencers

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 529 · function

```
void UAnimationModifier::LoadModifierReferencers(TSubclassOf<UAnimationModifier> ModifierSubClass)
```

AST · строки 529–541

```
531 Если (UClass* ModifierClass = ModifierSubClass.Get())
533   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
534   Объявляет — TArray<FName> PackageDependencies;
535   Вызывает AssetRegistryModule.GetRegistry().GetReferencers(ModifierClass->GetPackage()->GetFName(), PackageDependencies)
537   Объявляет — TArray<FString> PackageNames;
538   Вызывает Algo::Transform(PackageDependencies, PackageNames, [](FName Name) { return Name.ToString(); })
539   Объявляет — TArray<UPackage*> Packages = AssetViewUtils::LoadPackages(PackageNames);
```

<a id="sym-1003073"></a>

## UAnimationModifier::LoadModifierReferencers::__anonba3f6fd60102

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 538 · function

```
UAnimationModifier::LoadModifierReferencers::__anonba3f6fd60102(FName Name)
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — []
538 Возвращает Name.ToString()
```

<a id="sym-1003074"></a>

## UAnimationModifier::GetNativeClassRevision

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 543 · function

```
int32 UAnimationModifier::GetNativeClassRevision() const
```

AST · строки 543–547

```
546 Возвращает 0
```

<a id="sym-1003075"></a>

## UAnimationModifier::GetAnimationSequence

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 549 · function

```
const UAnimSequence * UAnimationModifier::GetAnimationSequence()
```

AST · строки 549–552

```
551 Возвращает CurrentAnimSequence
```

<a id="sym-1003076"></a>

## UE::Anim::FApplyModifiersScope::CurrentMode

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 560 · function

```
FApplyModifiersScope::ESuppressionMode UE::Anim::FApplyModifiersScope::CurrentMode()
```

AST · строки 560–564

```
563 Возвращает ScopeModeStack.IsEmpty() ? ForceDialog : ScopeModeStack.Top()
```

<a id="sym-1003077"></a>

## UE::Anim::FApplyModifiersScope::Open

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 566 · function

```
FApplyModifiersScope::ESuppressionMode UE::Anim::FApplyModifiersScope::Open(ESuppressionMode Mode)
```

AST · строки 566–581

```
568 Если (Mode == NoChange)
571   Записывает в Mode значение ScopeModeStack.IsEmpty() ? ShowDialog : ScopeModeStack.Top()
573 Если (ScopeModeStack.IsEmpty())
576   Вызывает WarningResponse.Empty()
577   Вызывает ErrorResponse.Empty()
579 Вызывает ScopeModeStack.Push(Mode)
580 Возвращает Mode
```

<a id="sym-1003078"></a>

## UE::Anim::FApplyModifiersScope::Close

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 583 · function

```
void UE::Anim::FApplyModifiersScope::Close()
```

AST · строки 583–597

```
585 Если (!ensureMsgf(!ScopeModeStack.IsEmpty(), TEXT("Unpaired FApplyModifiersScope::Open/Close call.")))
587   Завершает вызов без значения
590 Вызывает ScopeModeStack.Pop()
591 Если (ScopeModeStack.IsEmpty())
594   Вызывает WarningResponse.Empty()
595   Вызывает ErrorResponse.Empty()
```

<a id="sym-1003079"></a>

## UE::Anim::FApplyModifiersScope::HandleError

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 599 · function

```
void UE::Anim::FApplyModifiersScope::HandleError(const UAnimationModifier * Modifier,const FText & Message,const FText & Title)
```

AST · строки 599–612

```
601 Объявляет — ESuppressionMode Mode = CurrentMode();
602 Если (Mode > SuppressWarningAndError && Mode < RevertAtWarning)
605   Если (Mode == ForceDialog || !ErrorResponse.Contains(Modifier->GetClass()))
607     Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
611 Вызывает ErrorResponse.Add(Modifier->GetClass())
```

<a id="sym-1003080"></a>

## UE::Anim::FApplyModifiersScope::HandleWarning

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 614 · function

```
bool UE::Anim::FApplyModifiersScope::HandleWarning(const UAnimationModifier * Modifier,const FText & Message,const FText & Title)
```

AST · строки 614–650

```
616 Объявляет — auto IsYesAllNoAll = [](EAppReturnType::Type Value) { return Value == EAppReturnType::YesAll || Value == EAppReturnType::NoAll; };
617 Объявляет — auto PtrValueOr = [](auto* Ptr, auto Default) { return Ptr ? *Ptr : Default; };
619 Объявляет — EAppReturnType::Type Response = EAppReturnType::No;
620 Выбор ветви — switch (ESuppressionMode Mode = CurrentMode())
622   Ветка SuppressWarningAndError
623   Ветка SuppressWarning
624     Записывает в Response значение EAppReturnType::Yes
625     Выходит из ближайшего цикла или switch — break;
626   Ветка RevertAtWarning
627     Записывает в Response значение EAppReturnType::No
628     Выходит из ближайшего цикла или switch — break;
629   Ветка ForceDialog
630     Записывает в Response значение EAppReturnType::Retry
631     Выходит из ближайшего цикла или switch — break;
632   Ветка ShowDialog
633   Ветка default
634     Записывает в Response значение PtrValueOr(WarningResponse.Find(Modifier->GetClass()), EAppReturnType::Retry)
635     Выходит из ближайшего цикла или switch — break;
639 Если (Response == EAppReturnType::Retry)
641   Записывает в Response значение FMessageDialog::Open(EAppMsgType::YesNoYesAllNoAll, Message, Title)
643   Если (IsYesAllNoAll(Response))
645     Вызывает WarningResponse.Add(Modifier->GetClass(), Response)
649 Возвращает (Response == EAppReturnType::Yes) || (Response == EAppReturnType::YesAll)
```

<a id="sym-1003081"></a>

## UE::Anim::FApplyModifiersScope::HandleWarning::__anonba3f6fd60202

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 616 · function

```
UE::Anim::FApplyModifiersScope::HandleWarning::__anonba3f6fd60202(EAppReturnType::Type Value)
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — []
616 Возвращает Value == EAppReturnType::YesAll || Value == EAppReturnType::NoAll
```

<a id="sym-1003082"></a>

## UE::Anim::FApplyModifiersScope::HandleWarning::__anonba3f6fd60302

Source/Editor/AnimationModifiers/Private/AnimationModifier.cpp, строка 617 · function

```
UE::Anim::FApplyModifiersScope::HandleWarning::__anonba3f6fd60302(auto* Ptr, auto Default)
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — []
617 Возвращает Ptr ? *Ptr : Default
```

<a id="sym-1003083"></a>

## FAnimationModifierDetailCustomization::CustomizeDetails

Source/Editor/AnimationModifiers/Private/AnimationModifierDetailCustomization.cpp, строка 24 · function

```
void FAnimationModifierDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–76

```
26 Записывает в ModifierInstance значение nullptr
27 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
28 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
29 Вызывает ensure(Objects.Num() == 1)
31 Перебор — for (TWeakObjectPtr<UObject> Object : Objects)
33   Если (Object->IsA<UAnimationModifier>())
35     Записывает в ModifierInstance значение Cast<UAnimationModifier>(Object.Get())
40 Если (ModifierInstance)
42   Объявляет — IDetailCategoryBuilder& RevisionCategory = DetailBuilder.EditCategory("Modifier Instances");
43   Объявляет — FDetailWidgetRow& UpdateRevisionRow = RevisionCategory.AddCustomRow(LOCTEXT("ModifierActionsLabel", "Modifier Actions")) .WholeRowWidget [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .OnClicked(this, &FAnimationModifierDetailCustomization::OnApplyButtonClicked, true) .ToolTipText(LOCTEXT("ApplyToolTip", "Applies any instanced modifiers of this class to their owning Animation Sequences.")) .Text(LOCTEXT("ApplyText", "Apply to All")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .OnClicked(this, &FAnimationModifierDetailCustomization::OnApplyButtonClicked, false) .ToolTipText(LOCTEXT("ApplyOutOfDataToolTip", "Applies any instanced modifiers, if they are out-of-date, of this class to their owning Animation Sequences.")) .Text(LOCTEXT("ApplyToOutOfDateText", "Apply to All out-of-date")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SAssignNew(UpdateRevisionButton, SButton) .OnClicked(this, &FAnimationModifierDetailCustomization::OnUpdateRevisionButtonClicked) .ToolTipText(LOCTEXT("UpdateRevisionToolTip", "Updates the stored revision GUID on all instances of this Modifier class, marking them out-of-date.")) .Text(LOCTEXT("UpdateRevisionText", "Update Revision")) ] ];
```

<a id="sym-1003084"></a>

## FAnimationModifierDetailCustomization::OnUpdateRevisionButtonClicked

Source/Editor/AnimationModifiers/Private/AnimationModifierDetailCustomization.cpp, строка 78 · function

```
FReply FAnimationModifierDetailCustomization::OnUpdateRevisionButtonClicked()
```

AST · строки 78–85

```
80 Если (ModifierInstance)
82   Вызывает ModifierInstance->UpdateRevisionGuid(ModifierInstance->GetClass())
84 Возвращает FReply::Handled()
```

<a id="sym-1003085"></a>

## FAnimationModifierDetailCustomization::OnApplyButtonClicked

Source/Editor/AnimationModifiers/Private/AnimationModifierDetailCustomization.cpp, строка 87 · function

```
FReply FAnimationModifierDetailCustomization::OnApplyButtonClicked(bool bForceApply)
```

AST · строки 87–95

```
89 Если (ModifierInstance)
91   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_ApplyModifiers", "Applying Animation Modifier to Animation Sequence(s)"));
92   Вызывает UAnimationModifier::ApplyToAll(ModifierInstance->GetClass(), bForceApply)
94 Возвращает FReply::Handled()
```

<a id="sym-1003086"></a>

## FAnimationModifierDetailCustomization::MakeInstance

Source/Editor/AnimationModifiers/Private/AnimationModifierDetailCustomization.h, строка 17 · function

```
TSharedRef<IDetailCustomization> FAnimationModifierDetailCustomization::MakeInstance()
```

AST · строки 17–17

```
17 Возвращает MakeShareable(new FAnimationModifierDetailCustomization())
```

<a id="sym-1003087"></a>

## FAnimationModifierDetailCustomization::CustomizeDetails

Source/Editor/AnimationModifiers/Private/AnimationModifierDetailCustomization.h, строка 19 · prototype

```
void FAnimationModifierDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003083)

<a id="sym-1003088"></a>

## FAnimationModifierDetailCustomization::OnUpdateRevisionButtonClicked

Source/Editor/AnimationModifiers/Private/AnimationModifierDetailCustomization.h, строка 21 · prototype

```
FReply FAnimationModifierDetailCustomization::OnUpdateRevisionButtonClicked()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003084)

<a id="sym-1003089"></a>

## FAnimationModifierDetailCustomization::OnApplyButtonClicked

Source/Editor/AnimationModifiers/Private/AnimationModifierDetailCustomization.h, строка 22 · prototype

```
FReply FAnimationModifierDetailCustomization::OnApplyButtonClicked(bool bForceApply)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003085)

<a id="sym-1003090"></a>

## FAnimationModifierHelpers::FModifierClassFilter::IsClassAllowed

Source/Editor/AnimationModifiers/Private/AnimationModifierHelpers.h, строка 23 · function

```
bool FAnimationModifierHelpers::FModifierClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 23–26

```
25 Возвращает InClass->IsChildOf(UAnimationModifier::StaticClass())
```

<a id="sym-1003091"></a>

## FAnimationModifierHelpers::FModifierClassFilter::IsUnloadedClassAllowed

Source/Editor/AnimationModifiers/Private/AnimationModifierHelpers.h, строка 28 · function

```
bool FAnimationModifierHelpers::FModifierClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 28–31

```
30 Возвращает InClass->IsChildOf(UAnimationModifier::StaticClass())
```

<a id="sym-1003092"></a>

## FAnimationModifierHelpers::GetModifierPicker

Source/Editor/AnimationModifiers/Private/AnimationModifierHelpers.h, строка 34 · function

```
TSharedRef<SWidget> FAnimationModifierHelpers::GetModifierPicker(const FOnClassPicked & OnClassPicked)
```

AST · строки 34–53

```
36 Объявляет — FClassViewerInitializationOptions Options;
37 Записывает в Options.bShowUnloadedBlueprints значение true
38 Записывает в Options.bShowNoneOption значение false
39 Объявляет — TSharedRef<FModifierClassFilter> ClassFilter = MakeShared<FModifierClassFilter>();
40 Вызывает Options.ClassFilters.Add(ClassFilter)
42 Возвращает SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnClassPicked) ] ]
```

<a id="sym-1003093"></a>

## FAnimationModifierHelpers::CreateModifierInstance

Source/Editor/AnimationModifiers/Private/AnimationModifierHelpers.h, строка 56 · function

```
UAnimationModifier * FAnimationModifierHelpers::CreateModifierInstance(UObject * Outer,UClass * InClass,UObject * Template=nullptr)
```

AST · строки 56–63

```
58 Вызывает checkf(Outer, TEXT("Invalid outer value for modifier instantiation"))
59 Объявляет — UAnimationModifier* ProcessorInstance = NewObject<UAnimationModifier>(Outer, InClass, NAME_None, RF_NoFlags, Template);
60 Вызывает checkf(ProcessorInstance, TEXT("Unable to instantiate modifier class"))
61 Вызывает ProcessorInstance->SetFlags(RF_Transactional)
62 Возвращает ProcessorInstance
```

<a id="sym-1003094"></a>

## FAnimationModifierHelpers::RetrieveOrCreateModifierUserData

Source/Editor/AnimationModifiers/Private/AnimationModifierHelpers.h, строка 65 · function

```
UAnimationModifiersAssetUserData * FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface)
```

AST · строки 65–77

```
67 Объявляет — UAnimationModifiersAssetUserData* AssetUserData = AssetUserDataInterface->GetAssetUserData<UAnimationModifiersAssetUserData>();
68 Если (!AssetUserData)
70   Записывает в AssetUserData значение NewObject<UAnimationModifiersAssetUserData>(AssetUserDataInterface.GetObject(), UAnimationModifiersAssetUserData::StaticClass())
71   Вызывает checkf(AssetUserData, TEXT("Unable to instantiate AssetUserData class"))
72   Вызывает AssetUserData->SetFlags(RF_Transactional)
73   Вызывает AssetUserDataInterface->AddAssetUserData(AssetUserData)
76 Возвращает AssetUserData
```

<a id="sym-1003095"></a>

## FAnimationModifierHelpers::EnumerateAnimationModifierTags

Source/Editor/AnimationModifiers/Private/AnimationModifierHelpers.h, строка 83 · function

```
void FAnimationModifierHelpers::EnumerateAnimationModifierTags(FStringView Tag,Func && Callback)
```

AST · строки 83–116

```
85 Операция — static_assert(std::is_invocable_r_v<bool, Func, FStringView, FGuid>, "Func must be invocable (FStringView, FGuid) -> bool");
86 Объявляет — int Begin = 0;
87 Объявляет — int Mid = -1;
88 Объявляет — int End = -1;
89 Цикл — for (size_t I = 0; I <= Tag.Len(); I++)
91   Если (I == Tag.Len() || Tag[I] == UAnimationModifier::AnimationModifiersDelimiter)
93     Если (I <= Begin)
95       Переходит к следующей итерации — continue;
97     Записывает в End значение I
98     Вызывает ensure(Mid >= Begin && End > Mid)
99     Объявляет — FStringView Name = Tag.SubStr(Begin, Mid - Begin);
100     Объявляет — FStringView Revision = Tag.SubStr(Mid + 1, End - Mid - 1);
101     Объявляет — FGuid RevisionGuid;
102     Вызывает FGuid::Parse(FString{Revision}, RevisionGuid)
104     Объявляет — bool Break = !Invoke(Callback, Name, RevisionGuid);
105     Если (Break)
107       Выходит из ближайшего цикла или switch — break;
109     Записывает в Begin значение End + 1
111   Иначе
111     Если (Tag[I] == UAnimationModifier::AnimationModifiersAssignment)
113       Записывает в Mid значение I
```

<a id="sym-1003096"></a>

## UAnimationModifiersAssetUserData::UAnimationModifiersAssetUserData

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 15 · function

```
UAnimationModifiersAssetUserData::UAnimationModifiersAssetUserData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Если (!HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_Transactional))
19   Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1003097"></a>

## UAnimationModifiersAssetUserData::AddAnimationModifier

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 23 · function

```
void UAnimationModifiersAssetUserData::AddAnimationModifier(UAnimationModifier * Instance)
```

Передаёт управление AnimationModifierInstances.Add с аргументами Instance. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает AnimationModifierInstances.Add(Instance)
```

<a id="sym-1003098"></a>

## UAnimationModifiersAssetUserData::RemoveAnimationModifierInstance

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 28 · function

```
void UAnimationModifiersAssetUserData::RemoveAnimationModifierInstance(UAnimationModifier * Instance)
```

AST · строки 28–33

```
30 Вызывает checkf(AnimationModifierInstances.Contains(Instance), TEXT("Instance suppose to be removed is not found"))
31 Вызывает AnimationModifierInstances.Remove(Instance)
32 Вызывает AppliedModifiers.Remove(Instance)
```

<a id="sym-1003099"></a>

## UAnimationModifiersAssetUserData::GetAnimationModifierInstances

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 35 · function

```
const TArray<UAnimationModifier * > & UAnimationModifiersAssetUserData::GetAnimationModifierInstances() const
```

Границы Ctags · строки 35–38

```
37 Возвращает AnimationModifierInstances
```

<a id="sym-1003100"></a>

## UAnimationModifiersAssetUserData::AddAnimationModifierOfClass

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 40 · function

```
bool UAnimationModifiersAssetUserData::AddAnimationModifierOfClass(UAnimSequenceBase * AnimationSequenceBase,TSubclassOf<UAnimationModifier> InModifierClass)
```

AST · строки 40–76

```
42 Если (AnimationSequenceBase != nullptr)
44   Объявляет — UClass* ModifierClassToAdd = InModifierClass.Get();
45   Если (ModifierClassToAdd != nullptr)
47     Если (UAnimationModifiersAssetUserData* AssetUserData = FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(AnimationSequenceBase))
49       Если (UAnimationModifier* ModifierInstance = FAnimationModifierHelpers::CreateModifierInstance(AssetUserData, ModifierClassToAdd))
51         Вызывает AssetUserData->AddAnimationModifier(ModifierInstance)
52         Возвращает true
54       Иначе
56         Вызывает UE_LOGF(LogAnimation, Warning, "Failed to instantiate Animation Modifier class supplied for AddAnimationModifierOfClass")
59     Иначе
61       Вызывает UE_LOGF(LogAnimation, Warning, "Invalid Animation Modifier class supplied for AddAnimationModifierOfClass")
65   Иначе
67     Вызывает UE_LOGF(LogAnimation, Warning, "Invalid Animation Modifier class supplied for AddAnimationModifierOfClass")
70 Иначе
72   Вызывает UE_LOGF(LogAnimation, Warning, "Invalid Animation Sequence supplied for AddAnimationModifierOfClass")
75 Возвращает false
```

<a id="sym-1003101"></a>

## UAnimationModifiersAssetUserData::ChangeAnimationModifierIndex

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 78 · function

```
void UAnimationModifiersAssetUserData::ChangeAnimationModifierIndex(UAnimationModifier * Instance,int32 Direction)
```

AST · строки 78–87

```
80 Вызывает checkf(AnimationModifierInstances.Contains(Instance), TEXT("Instance suppose to be moved is not found"))
81 Объявляет — const int32 CurrentIndex = AnimationModifierInstances.IndexOfByKey(Instance);
82 Объявляет — const int32 NewIndex = FMath::Clamp(CurrentIndex + Direction, 0, AnimationModifierInstances.Num() - 1);
83 Если (CurrentIndex != NewIndex)
85   Вызывает AnimationModifierInstances.Swap(CurrentIndex, NewIndex)
```

<a id="sym-1003102"></a>

## UAnimationModifiersAssetUserData::PostEditChangeProperty

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 89 · function

```
void UAnimationModifiersAssetUserData::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 89–93

```
91 Вызывает RemoveInvalidModifiers()
92 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1003103"></a>

## UAnimationModifiersAssetUserData::PostEditChangeOwner

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 96 · function

```
void UAnimationModifiersAssetUserData::PostEditChangeOwner(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 96–145

```
98 Вызывает Super::PostEditChangeOwner(PropertyChangedEvent)
101 Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
103   Завершает вызов без значения
107 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
109   Завершает вызов без значения
113 Если (!UE::Anim::FApplyModifiersScope::IsScopePending())
115   Если (UAnimSequence* ModifiedAnimSequence = Cast<UAnimSequence>(GetOuter()))
117     Объявляет — UE::Anim::FApplyModifiersScope Scope;
118     Перебор — for (const UAnimationModifier* Modifier : AnimationModifierInstances)
120       Если (!Modifier->bReapplyPostOwnerChange)
122         Переходит к следующей итерации — continue;
124       Вызывает Modifier->ApplyToAnimationSequence(ModifiedAnimSequence)
128     Если (USkeleton* OuterSkeleton = ModifiedAnimSequence->GetSkeleton())
130       Если (UAnimationModifiersAssetUserData* SkeletonAssetUserData = OuterSkeleton->GetAssetUserData<UAnimationModifiersAssetUserData>())
132         Перебор — for (const UAnimationModifier* Modifier : SkeletonAssetUserData->GetAnimationModifierInstances())
134           Если (!Modifier->bReapplyPostOwnerChange)
136             Переходит к следующей итерации — continue;
139           Вызывает Modifier->ApplyToAnimationSequence(ModifiedAnimSequence)
```

<a id="sym-1003104"></a>

## UAnimationModifiersAssetUserData::Serialize

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 148 · function

```
void UAnimationModifiersAssetUserData::Serialize(FArchive & Ar)
```

Передаёт управление Super::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Super::Serialize(Ar)
```

<a id="sym-1003105"></a>

## UAnimationModifiersAssetUserData::PostLoad

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 153 · function

```
void UAnimationModifiersAssetUserData::PostLoad()
```

AST · строки 153–161

```
155 Вызывает Super::PostLoad()
156 Если (!HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_Transactional))
158   Вызывает SetFlags(RF_Transactional)
160 Вызывает RemoveInvalidModifiers()
```

<a id="sym-1003106"></a>

## UAnimationModifiersAssetUserData::RemoveInvalidModifiers

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 163 · function

```
void UAnimationModifiersAssetUserData::RemoveInvalidModifiers()
```

AST · строки 163–198

```
166 Вызывает AnimationModifierInstances.RemoveAll([](UAnimationModifier* Modifier) { return Modifier == nullptr; })
169 Объявляет — UAnimationModifiersAssetUserData* SkeletonAssetUserData = nullptr;
170 Если (const UObject* OwnerAsset = GetOuter())
172   Если (const UAnimSequence* Sequence = Cast<UAnimSequence>(OwnerAsset->GetOuter()))
174     Если (USkeleton* Skeleton = Sequence->GetSkeleton())
176       Записывает в SkeletonAssetUserData значение Skeleton->GetAssetUserData< UAnimationModifiersAssetUserData>()
181 Объявляет — auto IsAppliedModifierValid = [this, SkeletonAssetUserData](const decltype(AppliedModifiers)::ElementType& Pair) { // The key (template modifier) from both animation sequence or skeleton should be loaded before this object if (const UObject* TemplateModifier = Pair.Key.ResolveObject()) { if (const UObject* AssetData = TemplateModifier->GetOuter()) { // If the TemplateModifier is not owned by us or the skeleton // This asset user data must been re-parented // Remove those stale applied-modifier information return AssetData == this || AssetData == SkeletonAssetUserData; } } return false; };
197 Записывает в AppliedModifiers значение AppliedModifiers.FilterByPredicate([](const decltype(AppliedModifiers)::ElementType& Pair) { return Pair.Key.ResolveObject() != nullptr; })
```

<a id="sym-1003107"></a>

## UAnimationModifiersAssetUserData::RemoveInvalidModifiers::__anon669295020102

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 166 · function

```
UAnimationModifiersAssetUserData::RemoveInvalidModifiers::__anon669295020102(UAnimationModifier* Modifier)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает Modifier == nullptr
```

<a id="sym-1003108"></a>

## UAnimationModifiersAssetUserData::RemoveInvalidModifiers::__anon669295020202

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 182 · function

```
UAnimationModifiersAssetUserData::RemoveInvalidModifiers::__anon669295020202(const decltype(AppliedModifiers)::ElementType& Pair)
```

Лямбда AST · строки 182–195

```
181 Захват лямбды — [this, SkeletonAssetUserData]
184 Если (const UObject* TemplateModifier = Pair.Key.ResolveObject())
186   Если (const UObject* AssetData = TemplateModifier->GetOuter())
191     Возвращает AssetData == this || AssetData == SkeletonAssetUserData
194 Возвращает false
```

<a id="sym-1003109"></a>

## UAnimationModifiersAssetUserData::RemoveInvalidModifiers::__anon669295020302

Source/Editor/AnimationModifiers/Private/AnimationModifiersAssetUserData.cpp, строка 197 · function

```
UAnimationModifiersAssetUserData::RemoveInvalidModifiers::__anon669295020302(const decltype(AppliedModifiers)::ElementType& Pair)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Возвращает Pair.Key.ResolveObject() != nullptr
```

<a id="sym-1003110"></a>

## IMPLEMENT_MODULE

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 54 · prototype

```
IMPLEMENT_MODULE(FAnimationModifiersModule,AnimationModifiers)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1003111"></a>

## FAnimationModifiersModule::StartupModule

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 58 · function

```
void FAnimationModifiersModule::StartupModule()
```

AST · строки 58–89

```
61 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
62 Вызывает PropertyEditorModule.RegisterCustomClassLayout("AnimationModifier", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimationModifierDetailCustomization::MakeInstance))
65 Записывает в Extender значение FWorkflowApplicationModeExtender::CreateRaw(this, &FAnimationModifiersModule::ExtendApplicationMode)
66 Вызывает FWorkflowCentricApplication::GetModeExtenderList().Add(Extender)
69 Записывает в DelegateHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { if (GEditor) { IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get(); AssetAction = MakeShared<FAssetTypeActions_AnimationModifier>(); AssetTools.RegisterAssetTypeActions(AssetAction.ToSharedRef()); GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddRaw(this, &FAnimationModifiersModule::OnAssetPostImport); GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddRaw(this, &FAnimationModifiersModule::OnAssetPostReimport); RegisterMenus(); const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")); AssetRegistryModule.Get().OnInMemoryAssetCreated().AddRaw(this, &FAnimationModifiersModule::OnInMemoryAssetCreated); } })
88 Записывает в OnGetExtraObjectTagsHandle значение UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.AddStatic(&UAnimationModifier::GetAssetRegistryTagsForAppliedModifiersFromSkeleton)
```

<a id="sym-1003112"></a>

## FAnimationModifiersModule::StartupModule::__anon2abff9af0102

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 70 · function

```
FAnimationModifiersModule::StartupModule::__anon2abff9af0102()
```

Лямбда AST · строки 70–85

```
69 Захват лямбды — [this]
71 Если (GEditor)
73   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
75   Записывает в AssetAction значение MakeShared<FAssetTypeActions_AnimationModifier>()
76   Вызывает AssetTools.RegisterAssetTypeActions(AssetAction.ToSharedRef())
78   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddRaw(this, &FAnimationModifiersModule::OnAssetPostImport)
79   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddRaw(this, &FAnimationModifiersModule::OnAssetPostReimport)
80   Вызывает RegisterMenus()
82   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
83   Вызывает AssetRegistryModule.Get().OnInMemoryAssetCreated().AddRaw(this, &FAnimationModifiersModule::OnInMemoryAssetCreated)
```

<a id="sym-1003113"></a>

## FAnimationModifiersModule::ShutdownModule

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 91 · function

```
void FAnimationModifiersModule::ShutdownModule()
```

AST · строки 91–137

```
94 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
95 Если (PropertyEditorModule)
97   Вызывает PropertyEditorModule->UnregisterCustomClassLayout("AnimationModifier")
100 Вызывает UToolMenus::UnregisterOwner(this)
101 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(DelegateHandle)
103 Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.Remove(OnGetExtraObjectTagsHandle)
106 Вызывает FWorkflowCentricApplication::GetModeExtenderList().RemoveAll([this](FWorkflowApplicationModeExtender& StoredExtender) { return StoredExtender.GetHandle() == Extender.GetHandle(); })
109 Перебор — for (TWeakPtr<FApplicationMode> WeakMode : RegisteredApplicationModes)
111   Если (WeakMode.IsValid())
113     Объявляет — TSharedPtr<FApplicationMode> Mode = WeakMode.Pin();
114     Вызывает Mode->RemoveTabFactory(FAnimationModifiersTabSummoner::AnimationModifiersName)
118 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetTools")))
120   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
121   Вызывает AssetTools.UnregisterAssetTypeActions(AssetAction.ToSharedRef())
124 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
126   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
127   Вызывает AssetRegistryModule.Get().OnInMemoryAssetCreated().RemoveAll(this)
130 Вызывает RegisteredApplicationModes.Empty()
132 Если (GEditor)
134   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
135   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.RemoveAll(this)
```

<a id="sym-1003114"></a>

## FAnimationModifiersModule::ShutdownModule::__anon2abff9af0202

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 106 · function

```
FAnimationModifiersModule::ShutdownModule::__anon2abff9af0202(FWorkflowApplicationModeExtender& StoredExtender)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает StoredExtender.GetHandle() == Extender.GetHandle()
```

<a id="sym-1003115"></a>

## FAnimationModifiersModule::ExtendApplicationMode

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 139 · function

```
TSharedRef<FApplicationMode> FAnimationModifiersModule::ExtendApplicationMode(const FName ModeName,TSharedRef<FApplicationMode> InMode)
```

AST · строки 139–149

```
142 Если (ModeName == TEXT("SkeletonEditorMode") || ModeName == TEXT("AnimationEditorMode"))
144   Вызывает InMode->AddTabFactory(FCreateWorkflowTabFactory::CreateStatic(&FAnimationModifiersTabSummoner::CreateFactory))
145   Вызывает RegisteredApplicationModes.Add(InMode)
148 Возвращает InMode
```

<a id="sym-1003116"></a>

## FAnimationModifiersModule::RegisterMenus

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 151 · function

```
void FAnimationModifiersModule::RegisterMenus()
```

AST · строки 151–261

```
153 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
155 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
156 Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu("ContentBrowser.AssetContextMenu.AnimSequence");
157 Если (!Menu)
159   Завершает вызов без значения
162 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
164 Вызывает Section.AddDynamicEntry("AnimModifierActions", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (!Context) { return; } TArray<FAssetData> AnimSequenceAssets; Algo::CopyIf(Context->SelectedAssets, AnimSequenceAssets, [](const FAssetData& AssetData) { return AssetData.AssetClassPath == UAnimSequence::StaticClass()->GetClassPathName(); }); auto GetAnimSequences = [AnimSequenceAssets](TArray<UAnimSequence*>& OutSequences) { TArray<UObject*> Objects; AssetViewUtils::LoadAssetsIfNeeded(AnimSequenceAssets, Objects, AssetViewUtils::FLoadAssetsSettings{}); Algo::TransformIf(Objects, OutSequences, [](const UObject* Object) { return Cast<UAnimSequence>(Object) != nullptr; }, [](UObject* Object) { return Cast<UAnimSequence>(Object); }); }; const FNewMenuDelegate MenuDelegate = FNewMenuDelegate::CreateLambda([GetAnimSequences, this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_AddAnimationModifier", "Add Modifiers"), LOCTEXT("AnimSequence_AddAnimationModifierTooltip", "Add new animation modifier(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ShowAddAnimationModifierWindow(AnimSequences); })) ); MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_ApplyAnimationModifier", "Apply Modifiers"), LOCTEXT("AnimSequence_ApplyAnimationModifierTooltip", "Applies all contained animation modifier(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ApplyAnimationModifiers(AnimSequences); })) ); MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_ApplyOutOfDataAnimationModifier", "Apply out-of-date Modifiers"), LOCTEXT("AnimSequence_ApplyOutOfDataAnimationModifierTooltip", "Applies all contained animation modifier(s), if they are out of date."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ApplyAnimationModifiers(AnimSequences, false); })) ); MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_RemoveAnimationModifier", "Remove Modifiers"), LOCTEXT("AnimSequence_RemoveAnimationModifierTooltip", "Remove animation modifier(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ShowRemoveAnimationModifierWindow(AnimSequences); }))); }); IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get(); if (AssetTools.IsAssetClassSupported(UAnimationModifier::StaticClass())) { InSection.AddSubMenu("AnimSequence_AnimationModifiers", LOCTEXT("AnimSequence_AnimationModifiers", "Animation Modifier(s)"), LOCTEXT("AnimSequence_AnimationModifiersTooltip", "Animation Modifier actions"), FNewToolMenuChoice(MenuDelegate), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier") ); } }) )
```

<a id="sym-1003117"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 166 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 166–259

```
165 Захват лямбды — [this]
167 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
168 Если (!Context)
170   Завершает вызов без значения
173 Объявляет — TArray<FAssetData> AnimSequenceAssets;
174 Вызывает Algo::CopyIf(Context->SelectedAssets, AnimSequenceAssets, [](const FAssetData& AssetData) { return AssetData.AssetClassPath == UAnimSequence::StaticClass()->GetClassPathName(); })
179 Объявляет — auto GetAnimSequences = [AnimSequenceAssets](TArray<UAnimSequence*>& OutSequences) { TArray<UObject*> Objects; AssetViewUtils::LoadAssetsIfNeeded(AnimSequenceAssets, Objects, AssetViewUtils::FLoadAssetsSettings{}); Algo::TransformIf(Objects, OutSequences, [](const UObject* Object) { return Cast<UAnimSequence>(Object) != nullptr; }, [](UObject* Object) { return Cast<UAnimSequence>(Object); }); };
195 Объявляет — const FNewMenuDelegate MenuDelegate = FNewMenuDelegate::CreateLambda([GetAnimSequences, this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_AddAnimationModifier", "Add Modifiers"), LOCTEXT("AnimSequence_AddAnimationModifierTooltip", "Add new animation modifier(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ShowAddAnimationModifierWindow(AnimSequences); })) ); MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_ApplyAnimationModifier", "Apply Modifiers"), LOCTEXT("AnimSequence_ApplyAnimationModifierTooltip", "Applies all contained animation modifier(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ApplyAnimationModifiers(AnimSequences); })) ); MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_ApplyOutOfDataAnimationModifier", "Apply out-of-date Modifiers"), LOCTEXT("AnimSequence_ApplyOutOfDataAnimationModifierTooltip", "Applies all contained animation modifier(s), if they are out of date."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ApplyAnimationModifiers(AnimSequences, false); })) ); MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_RemoveAnimationModifier", "Remove Modifiers"), LOCTEXT("AnimSequence_RemoveAnimationModifierTooltip", "Remove animation modifier(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ShowRemoveAnimationModifierWindow(AnimSequences); }))); });
249 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
250 Если (AssetTools.IsAssetClassSupported(UAnimationModifier::StaticClass()))
252   Вызывает InSection.AddSubMenu("AnimSequence_AnimationModifiers", LOCTEXT("AnimSequence_AnimationModifiers", "Animation Modifier(s)"), LOCTEXT("AnimSequence_AnimationModifiersTooltip", "Animation Modifier actions"), FNewToolMenuChoice(MenuDelegate), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier") )
```

<a id="sym-1003118"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0402

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 175 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0402(const FAssetData& AssetData)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает AssetData.AssetClassPath == UAnimSequence::StaticClass()->GetClassPathName()
```

<a id="sym-1003119"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0502

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 180 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0502(TArray<UAnimSequence*>& OutSequences)
```

Лямбда AST · строки 180–193

```
179 Захват лямбды — [AnimSequenceAssets]
181 Объявляет — TArray<UObject*> Objects;
182 Вызывает AssetViewUtils::LoadAssetsIfNeeded(AnimSequenceAssets, Objects, AssetViewUtils::FLoadAssetsSettings{})
184 Вызывает Algo::TransformIf(Objects, OutSequences, [](const UObject* Object) { return Cast<UAnimSequence>(Object) != nullptr; }, [](UObject* Object) { return Cast<UAnimSequence>(Object); })
```

<a id="sym-1003120"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0502::__anon2abff9af0602

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 186 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0502::__anon2abff9af0602(const UObject* Object)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — []
187 Возвращает Cast<UAnimSequence>(Object) != nullptr
```

<a id="sym-1003121"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0502::__anon2abff9af0702

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 190 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0502::__anon2abff9af0702(UObject* Object)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — []
191 Возвращает Cast<UAnimSequence>(Object)
```

<a id="sym-1003122"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 196 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 196–247

```
195 Захват лямбды — [GetAnimSequences, this]
197 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_AddAnimationModifier", "Add Modifiers"), LOCTEXT("AnimSequence_AddAnimationModifierTooltip", "Add new animation modifier(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ShowAddAnimationModifierWindow(AnimSequences); })) )
210 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_ApplyAnimationModifier", "Apply Modifiers"), LOCTEXT("AnimSequence_ApplyAnimationModifierTooltip", "Applies all contained animation modifier(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ApplyAnimationModifiers(AnimSequences); })) )
223 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_ApplyOutOfDataAnimationModifier", "Apply out-of-date Modifiers"), LOCTEXT("AnimSequence_ApplyOutOfDataAnimationModifierTooltip", "Applies all contained animation modifier(s), if they are out of date."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ApplyAnimationModifiers(AnimSequences, false); })) )
236 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AnimSequence_RemoveAnimationModifier", "Remove Modifiers"), LOCTEXT("AnimSequence_RemoveAnimationModifierTooltip", "Remove animation modifier(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier"), FUIAction(FExecuteAction::CreateLambda([GetAnimSequences, this]() { TArray<UAnimSequence*> AnimSequences; GetAnimSequences(AnimSequences); ShowRemoveAnimationModifierWindow(AnimSequences); })))
```

<a id="sym-1003123"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0902

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 202 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0902()
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — [GetAnimSequences, this]
203 Объявляет — TArray<UAnimSequence*> AnimSequences;
204 Вызывает GetAnimSequences(AnimSequences)
206 Вызывает ShowAddAnimationModifierWindow(AnimSequences)
```

<a id="sym-1003124"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0a02

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 215 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0a02()
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — [GetAnimSequences, this]
216 Объявляет — TArray<UAnimSequence*> AnimSequences;
217 Вызывает GetAnimSequences(AnimSequences)
219 Вызывает ApplyAnimationModifiers(AnimSequences)
```

<a id="sym-1003125"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0b02

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 228 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0b02()
```

Лямбда AST · строки 228–233

```
227 Захват лямбды — [GetAnimSequences, this]
229 Объявляет — TArray<UAnimSequence*> AnimSequences;
230 Вызывает GetAnimSequences(AnimSequences)
232 Вызывает ApplyAnimationModifiers(AnimSequences, false)
```

<a id="sym-1003126"></a>

## FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0c02

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 241 · function

```
FAnimationModifiersModule::RegisterMenus::__anon2abff9af0302::__anon2abff9af0802::__anon2abff9af0c02()
```

Лямбда AST · строки 241–246

```
240 Захват лямбды — [GetAnimSequences, this]
242 Объявляет — TArray<UAnimSequence*> AnimSequences;
243 Вызывает GetAnimSequences(AnimSequences)
245 Вызывает ShowRemoveAnimationModifierWindow(AnimSequences)
```

<a id="sym-1003127"></a>

## FAnimationModifiersModule::OnAssetPostImport

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 263 · function

```
void FAnimationModifiersModule::OnAssetPostImport(UFactory * ImportFactory,UObject * ImportedObject)
```

AST · строки 263–290

```
266 Если (UAnimSequence* AnimationSequence = Cast<UAnimSequence>(ImportedObject))
269   Объявляет — const TArray<TSubclassOf<UAnimationModifier>>& DefaultModifiers = GetDefault<UAnimationModifierSettings>()->DefaultAnimationModifiers;
270   Если (DefaultModifiers.Num())
272     Объявляет — UAnimationModifiersAssetUserData* AssetUserData = FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(AnimationSequence);
273     Перебор — for (TSubclassOf<UAnimationModifier> ModifierClass : DefaultModifiers)
275       Если (ModifierClass.Get())
277         Объявляет — UObject* Outer = AssetUserData;
278         Объявляет — UAnimationModifier* Processor = FAnimationModifierHelpers::CreateModifierInstance(Outer, *ModifierClass);
279         Вызывает AssetUserData->Modify()
280         Вызывает AssetUserData->AddAnimationModifier(Processor)
284     Если (GetDefault<UAnimationModifierSettings>()->bApplyAnimationModifiersOnImport)
286       Вызывает ApplyAnimationModifiers({AnimationSequence})
```

<a id="sym-1003128"></a>

## FAnimationModifiersModule::OnAssetPostReimport

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 292 · function

```
void FAnimationModifiersModule::OnAssetPostReimport(UObject * ReimportedObject)
```

AST · строки 292–303

```
295 Если (UAnimSequence* AnimationSequence = Cast<UAnimSequence>(ReimportedObject))
298   Если (GetDefault<UAnimationModifierSettings>()->bApplyAnimationModifiersOnImport)
300     Вызывает ApplyAnimationModifiers({AnimationSequence})
```

<a id="sym-1003129"></a>

## FAnimationModifiersModule::OnInMemoryAssetCreated

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 305 · function

```
void FAnimationModifiersModule::OnInMemoryAssetCreated(UObject * Object)
```

AST · строки 305–311

```
307 Если (Object->GetClass() == UAnimSequence::StaticClass())
309   Вызывает FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(Cast<UAnimSequence>(Object))
```

<a id="sym-1003130"></a>

## FAnimationModifiersModule::ShowAddAnimationModifierWindow

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 313 · function

```
void FAnimationModifiersModule::ShowAddAnimationModifierWindow(const TArray<UAnimSequence * > & InSequences)
```

AST · строки 313–338

```
315 Объявляет — TSharedPtr<SAnimationModifierContentBrowserWindow> WindowContent;
317 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "Add Animation Modifier(s)")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(500, 500));
322 Вызывает Window->SetContent ( SAssignNew(WindowContent, SAnimationModifierContentBrowserWindow) .WidgetWindow(Window) .AnimSequences(InSequences) )
329 Объявляет — TSharedPtr<SWindow> ParentWindow;
331 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
333   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
334   Записывает в ParentWindow значение MainFrame.GetParentWindow()
337 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
```

<a id="sym-1003131"></a>

## FAnimationModifiersModule::ShowRemoveAnimationModifierWindow

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 340 · function

```
void FAnimationModifiersModule::ShowRemoveAnimationModifierWindow(const TArray<UAnimSequence * > & InSequences)
```

AST · строки 340–365

```
342 Объявляет — TSharedPtr<SRemoveAnimationModifierContentBrowserWindow> WindowContent;
344 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("RemoveModifiersWindowTitle", "Remove Animation Modifier(s)")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(500, 500));
349 Вызывает Window->SetContent ( SAssignNew(WindowContent, SRemoveAnimationModifierContentBrowserWindow) .WidgetWindow(Window) .AnimSequences(InSequences) )
356 Объявляет — TSharedPtr<SWindow> ParentWindow;
358 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
360   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
361   Записывает в ParentWindow значение MainFrame.GetParentWindow()
364 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
```

<a id="sym-1003132"></a>

## FAnimationModifiersModule::ApplyAnimationModifiers

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.cpp, строка 367 · function

```
void FAnimationModifiersModule::ApplyAnimationModifiers(const TArray<UAnimSequence * > & InSequences,bool bForceApply)
```

AST · строки 367–399

```
369 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_ApplyModifiers", "Applying Animation Modifier(s) to Animation Sequence(s)"));
372 Объявляет — UE::Anim::FApplyModifiersScope Scope;
373 Объявляет — TArray<UAnimationModifiersAssetUserData*> AssetUserData;
374 Объявляет — FScopedSlowTask SlowTaskSequences(InSequences.Num(), LOCTEXT("SlowTaskApplyingModifier_Sequence_Start", "Applying Animation Modifier(s) to Animation Sequence(s)..."));
375 Вызывает SlowTaskSequences.MakeDialog()
376 Перебор — for (UAnimSequence* AnimationSequence : InSequences)
378   Объявляет — FText AnimSequenceName = FText::FromString(IsValid(AnimationSequence) ? AnimationSequence->GetName() : TEXT(""));
379   Вызывает SlowTaskSequences.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("SlowTaskApplyingModifier_Sequence_Update", "Applying Animation Modifier(s) to Animation Sequence {0}..."), AnimSequenceName))
380   Если (AnimationSequence)
382     Объявляет — UAnimationModifiersAssetUserData* UserData = AnimationSequence->GetAssetUserData<UAnimationModifiersAssetUserData>();
383     Если (UserData)
385       Объявляет — const TArray<UAnimationModifier*>& ModifierInstances = UserData->GetAnimationModifierInstances();
386       Объявляет — FScopedSlowTask SlowTaskModifiers(ModifierInstances.Num(), LOCTEXT("SlowTaskApplyingModifier_Modifier_Start", "Applying Animation Modifiers..."));
387       Вызывает SlowTaskModifiers.MakeDialog()
388       Перебор — for (UAnimationModifier* Modifier : ModifierInstances)
390         Вызывает SlowTaskModifiers.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("SlowTaskApplyingModifier_Modifier_Update", "Applying Animation Modifier {0}..."), Modifier->GetClass()->GetDisplayNameText()))
391         Если (bForceApply || !Modifier->IsLatestRevisionApplied(AnimationSequence))
393           Вызывает Modifier->ApplyToAnimationSequence(AnimationSequence)
```

<a id="sym-1003133"></a>

## FAssetTypeActions_AnimationModifier::GetName

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 26 · function

```
FText FAssetTypeActions_AnimationModifier::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimationModifer", "Animation Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimationModifer", "Animation Modifier")
```

<a id="sym-1003134"></a>

## FAssetTypeActions_AnimationModifier::GetTypeColor

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 27 · function

```
FColor FAssetTypeActions_AnimationModifier::GetTypeColor() const
```

Возвращает результат FColor с аргументами 50,162,232. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FColor(50,162,232)
```

<a id="sym-1003135"></a>

## FAssetTypeActions_AnimationModifier::GetSupportedClass

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 28 · function

```
UClass * FAssetTypeActions_AnimationModifier::GetSupportedClass() const
```

Возвращает результат UAnimationModifier::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает UAnimationModifier::StaticClass()
```

<a id="sym-1003136"></a>

## FAssetTypeActions_AnimationModifier::HasActions

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 29 · function

```
bool FAssetTypeActions_AnimationModifier::HasActions(const TArray<UObject * > & InObjects) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1003137"></a>

## FAssetTypeActions_AnimationModifier::GetCategories

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 30 · function

```
uint32 FAssetTypeActions_AnimationModifier::GetCategories()
```

AST · строки 30–30

```
30 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-1003138"></a>

## FAnimationModifiersModule::StartupModule

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 38 · prototype

```
void FAnimationModifiersModule::StartupModule()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003111)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1003139"></a>

## FAnimationModifiersModule::ShutdownModule

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 41 · prototype

```
void FAnimationModifiersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003113)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed
```

<a id="sym-1003140"></a>

## FAnimationModifiersModule::ShowAddAnimationModifierWindow

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 44 · prototype

```
void FAnimationModifiersModule::ShowAddAnimationModifierWindow(const TArray<UAnimSequence * > & InSequences)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003130)

Комментарий исходника

```
Begin IAnimationModifiersModule overrides
```

<a id="sym-1003141"></a>

## FAnimationModifiersModule::ShowRemoveAnimationModifierWindow

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 45 · prototype

```
void FAnimationModifiersModule::ShowRemoveAnimationModifierWindow(const TArray<UAnimSequence * > & InSequences)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003131)

<a id="sym-1003142"></a>

## FAnimationModifiersModule::ApplyAnimationModifiers

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 46 · prototype

```
void FAnimationModifiersModule::ApplyAnimationModifiers(const TArray<UAnimSequence * > & InSequences,bool bForceApply=true)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003132)

<a id="sym-1003143"></a>

## FAnimationModifiersModule::ExtendApplicationMode

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 51 · prototype

```
TSharedRef<FApplicationMode> FAnimationModifiersModule::ExtendApplicationMode(const FName ModeName,TSharedRef<FApplicationMode> InMode)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003115)

Комментарий исходника

```
Callback for extending an application mode
```

<a id="sym-1003144"></a>

## FAnimationModifiersModule::RegisterMenus

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 53 · prototype

```
void FAnimationModifiersModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003116)

<a id="sym-1003145"></a>

## FAnimationModifiersModule::OnAssetPostImport

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 63 · prototype

```
void FAnimationModifiersModule::OnAssetPostImport(UFactory * ImportFactory,UObject * ImportedObject)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003127)

Комментарий исходника

```
Callbacks used to add and apply default animation modifier classes
```

<a id="sym-1003146"></a>

## FAnimationModifiersModule::OnAssetPostReimport

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 64 · prototype

```
void FAnimationModifiersModule::OnAssetPostReimport(UObject * ReimportedObject)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003128)

<a id="sym-1003147"></a>

## FAnimationModifiersModule::OnInMemoryAssetCreated

Source/Editor/AnimationModifiers/Private/AnimationModifiersModule.h, строка 65 · prototype

```
void FAnimationModifiersModule::OnInMemoryAssetCreated(UObject * Object)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003129)

<a id="sym-1003148"></a>

## FAnimationModifiersTabSummoner::FAnimationModifiersTabSummoner

Source/Editor/AnimationModifiers/Private/AnimationModifiersTabSummoner.h, строка 18 · function

```
FAnimationModifiersTabSummoner::FAnimationModifiersTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 18–23

```
19 Инициализирует — : FWorkflowTabFactory(AnimationModifiersName, InHostingApp)
21 Записывает в TabLabel значение LOCTEXT("AnimationModifiersTabLabel", "Animation Data Modifiers")
22 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimationModifier")
```

<a id="sym-1003149"></a>

## FAnimationModifiersTabSummoner::CreateTabBody

Source/Editor/AnimationModifiers/Private/AnimationModifiersTabSummoner.h, строка 25 · function

```
TSharedRef<SWidget> FAnimationModifiersTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 25–28

```
27 Возвращает SNew(SAnimationModifiersTab).InHostingApp(HostingApp)
```

<a id="sym-1003150"></a>

## FAnimationModifiersTabSummoner::GetTabToolTipText

Source/Editor/AnimationModifiers/Private/AnimationModifiersTabSummoner.h, строка 30 · function

```
FText FAnimationModifiersTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "AnimationModifiersTabToolTip", "Tab for Managing Animation Modifier Blueprints". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("AnimationModifiersTabToolTip", "Tab for Managing Animation Modifier Blueprints")
```

<a id="sym-1003151"></a>

## FAnimationModifiersTabSummoner::CreateFactory

Source/Editor/AnimationModifiers/Private/AnimationModifiersTabSummoner.h, строка 35 · function

```
TSharedPtr<FWorkflowTabFactory> FAnimationModifiersTabSummoner::CreateFactory(TSharedPtr<FAssetEditorToolkit> InAssetEditor)
```

AST · строки 35–38

```
37 Возвращает MakeShareable(new FAnimationModifiersTabSummoner(InAssetEditor))
```

<a id="sym-1003152"></a>

## FCategoryLogOutputFilter::FCategoryLogOutputFilter

Source/Editor/AnimationModifiers/Private/ModifierOutputFilter.h, строка 18 · function

```
FCategoryLogOutputFilter::FCategoryLogOutputFilter(const TCHAR * OutputDeviceName=TEXT (""))
```

AST · строки 18–20

```
19 Инициализирует — : Super(OutputDeviceName), bError(false), bWarning(false)
20 Пустое тело функции.
```

<a id="sym-1003153"></a>

## FCategoryLogOutputFilter::AddCategoryName

Source/Editor/AnimationModifiers/Private/ModifierOutputFilter.h, строка 22 · function

```
void FCategoryLogOutputFilter::AddCategoryName(const FName & CategoryName)
```

Передаёт управление CategoryNames.AddUnique с аргументами CategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает CategoryNames.AddUnique(CategoryName)
```

<a id="sym-1003154"></a>

## FCategoryLogOutputFilter::RemoveCategoryName

Source/Editor/AnimationModifiers/Private/ModifierOutputFilter.h, строка 27 · function

```
void FCategoryLogOutputFilter::RemoveCategoryName(const FName & CategoryName)
```

Передаёт управление CategoryNames.Remove с аргументами CategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает CategoryNames.Remove(CategoryName)
```

<a id="sym-1003155"></a>

## FCategoryLogOutputFilter::ContainsErrors

Source/Editor/AnimationModifiers/Private/ModifierOutputFilter.h, строка 32 · function

```
bool FCategoryLogOutputFilter::ContainsErrors()
```

AST · строки 32–35

```
34 Возвращает bError
```

<a id="sym-1003156"></a>

## FCategoryLogOutputFilter::ContainsWarnings

Source/Editor/AnimationModifiers/Private/ModifierOutputFilter.h, строка 37 · function

```
bool FCategoryLogOutputFilter::ContainsWarnings()
```

AST · строки 37–40

```
39 Возвращает bWarning
```

<a id="sym-1003157"></a>

## FCategoryLogOutputFilter::Serialize

Source/Editor/AnimationModifiers/Private/ModifierOutputFilter.h, строка 42 · function

```
void FCategoryLogOutputFilter::Serialize(const TCHAR * InData,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 42–53

```
44 Если (CategoryNames.Contains(Category))
46   Вызывает FString::operator+=(ToString(Verbosity))
47   Вызывает FString::operator+=((TCHAR*)TEXT(": "))
48   Вызывает Super::Serialize(InData, Verbosity, Category)
50   Обновляет bError операцией |= с (Verbosity == ELogVerbosity::Error)
51   Обновляет bWarning операцией |= с (Verbosity == ELogVerbosity::Warning)
```

<a id="sym-1003158"></a>

## SAnimationModifierContentBrowserWindow::Construct

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 61 · function

```
void SAnimationModifierContentBrowserWindow::Construct(const FArguments & InArgs)
```

AST · строки 61–164

```
63 Вызывает CreateInstanceDetailsView()
65 Записывает в WidgetWindow значение InArgs._WidgetWindow
66 Записывает в AnimSequences значение InArgs._AnimSequences
68 Объявляет — FOnGetContent GetContent = FOnGetContent::CreateLambda( [this]() { return FAnimationModifierHelpers::GetModifierPicker(FOnClassPicked::CreateRaw(this, &SAnimationModifierContentBrowserWindow::OnModifierPicked)); });
74 Операция — this->ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(3.0f, 3.0f) .AutoWidth() [ SAssignNew(AddModifierCombobox, SComboButton) .OnGetMenuContent(GetContent) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("AnimationModifierWindow_AddModifier", "Add Modifier")) ] ] ] ] + SVerticalBox::Slot() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() .Value(.5f) [ SNew(SBox) .Padding(2.0f) [ SAssignNew(ModifierListView, SModifierListView) .Items(&ModifierItems) .InstanceDetailsView(ModifierInstanceDetailsView) .OnRemoveModifier(FOnModifierArray::CreateSP(this, &SAnimationModifierContentBrowserWindow::RemoveModifiersCallback)) ] ] + SSplitter::Slot() .Value(.5f) [ SNew(SBox) .Padding(2.0f) [ ModifierInstanceDetailsView->AsShared() ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AnimationModifierWindow_Import", "Apply")) .ToolTipText(LOCTEXT("AnimationModifierWindow_Import_ToolTip", "Apply adding modifiers(s).")) .IsEnabled(this, &SAnimationModifierContentBrowserWindow::CanApply) .OnClicked(this, &SAnimationModifierContentBrowserWindow::OnApply) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AnimationModifierWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("AnimationModifierWindow_Cancel_ToolTip", "Cancels adding modifiers(s).")) .OnClicked(this, &SAnimationModifierContentBrowserWindow::OnCancel) ] ] ] ]
```

<a id="sym-1003159"></a>

## SAnimationModifierContentBrowserWindow::Construct::__anon255bd1c00102

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 70 · function

```
SAnimationModifierContentBrowserWindow::Construct::__anon255bd1c00102()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Возвращает FAnimationModifierHelpers::GetModifierPicker(FOnClassPicked::CreateRaw(this, &SAnimationModifierContentBrowserWindow::OnModifierPicked))
```

<a id="sym-1003160"></a>

## SAnimationModifierContentBrowserWindow::OnKeyDown

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 166 · function

```
FReply SAnimationModifierContentBrowserWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 166–174

```
168 Если (InKeyEvent.GetKey() == EKeys::Escape)
170   Возвращает OnCancel()
173 Возвращает FReply::Unhandled()
```

<a id="sym-1003161"></a>

## SAnimationModifierContentBrowserWindow::RemoveModifiersCallback

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 176 · function

```
void SAnimationModifierContentBrowserWindow::RemoveModifiersCallback(const TArray<TWeakObjectPtr<UAnimationModifier>> & ModifiersToRemove)
```

AST · строки 176–181

```
178 Вызывает Modifiers.RemoveAll([&ModifiersToRemove](UAnimationModifier* Modifier) { return ModifiersToRemove.Contains(Modifier); })
179 Вызывает ModifierItems.RemoveAll([&ModifiersToRemove](TSharedPtr<FModifierListviewItem> ModifierItem) { return ModifiersToRemove.Contains(ModifierItem->Instance); })
180 Вызывает ModifierListView->Refresh()
```

<a id="sym-1003162"></a>

## SAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00202

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 178 · function

```
SAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00202(UAnimationModifier* Modifier)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [&ModifiersToRemove]
178 Возвращает ModifiersToRemove.Contains(Modifier)
```

<a id="sym-1003163"></a>

## SAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00302

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 179 · function

```
SAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00302(TSharedPtr<FModifierListviewItem> ModifierItem)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&ModifiersToRemove]
179 Возвращает ModifiersToRemove.Contains(ModifierItem->Instance)
```

<a id="sym-1003164"></a>

## SAnimationModifierContentBrowserWindow::OnModifierPicked

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 183 · function

```
void SAnimationModifierContentBrowserWindow::OnModifierPicked(UClass * PickedClass)
```

AST · строки 183–200

```
185 Объявляет — UAnimationModifier* Processor = FAnimationModifierHelpers::CreateModifierInstance(GetTransientPackage(), PickedClass);
187 Вызывает Modifiers.Add(Processor)
189 Объявляет — FModifierListviewItem* Item = new FModifierListviewItem();
190 Записывает в Item->Instance значение Processor
191 Записывает в Item->Class значение Processor->GetClass()
192 Записывает в Item->Index значение Modifiers.Num() - 1
193 Записывает в Item->OuterClass значение nullptr
194 Вызывает ModifierItems.Add(ModifierListviewItem(Item))
197 Вызывает AddModifierCombobox->SetIsOpen(false)
199 Вызывает ModifierListView->Refresh()
```

<a id="sym-1003165"></a>

## SAnimationModifierContentBrowserWindow::CreateInstanceDetailsView

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 202 · function

```
void SAnimationModifierContentBrowserWindow::CreateInstanceDetailsView()
```

AST · строки 202–216

```
205 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
207 Объявляет — FDetailsViewArgs DetailsViewArgs;
208 Записывает в DetailsViewArgs.bAllowSearch значение false
209 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
210 Записывает в DetailsViewArgs.bHideSelectionTip значение true
211 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
212 Записывает в DetailsViewArgs.bShowOptions значение false
214 Записывает в ModifierInstanceDetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
215 Вызывает ModifierInstanceDetailsView->SetDisableCustomDetailLayouts(true)
```

<a id="sym-1003166"></a>

## SAnimationModifierContentBrowserWindow::OnApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 218 · function

```
FReply SAnimationModifierContentBrowserWindow::OnApply()
```

AST · строки 218–292

```
220 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_ApplyModifiers", "Applying Animation Modifier(s) to Animation Sequence(s)"));
222 Объявляет — TArray<UAnimationModifiersAssetUserData*> AssetUserData;
224 Объявляет — bool bCloseWindow = true;
227 Перебор — for (UAnimSequence* AnimationSequence : AnimSequences)
229   Объявляет — UAnimationModifiersAssetUserData* UserData = AnimationSequence->GetAssetUserData<UAnimationModifiersAssetUserData>();
230   Если (!UserData)
232     Записывает в UserData значение NewObject<UAnimationModifiersAssetUserData>(AnimationSequence, UAnimationModifiersAssetUserData::StaticClass())
233     Вызывает checkf(UserData, TEXT("Unable to instantiate AssetUserData class"))
234     Вызывает UserData->SetFlags(RF_Transactional)
235     Вызывает AnimationSequence->AddAssetUserData(UserData)
238   Вызывает AssetUserData.Add(UserData)
241 Объявляет — UE::Anim::FApplyModifiersScope Scope;
244 Перебор — for (UAnimationModifier* Modifier : Modifiers)
246   Перебор — for (UAnimationModifiersAssetUserData* UserData : AssetUserData)
248     Объявляет — const bool bAlreadyContainsModifier = UserData->GetAnimationModifierInstances().ContainsByPredicate([Modifier](UAnimationModifier* TestModifier) { return Modifier->GetClass() == TestModifier->GetClass(); });
250     Объявляет — bool bUserInputResult = true;
251     Если (bAlreadyContainsModifier)
253       Объявляет — FText MessageFormat = LOCTEXT("AnimationModifierWindow_AlreadyContainsModifierDialogText", "{0} already contains Animation Modifier {1}, are you sure you want to add another instance?");
254       Объявляет — FText MessageTitle = LOCTEXT("AnimationModifierWindow_AlreadyContainsModifierTitle", "Already contains Animation Modifier!");
255       Записывает в bUserInputResult значение FMessageDialog::Open(EAppMsgType::YesNo, FText::FormatOrdered(MessageFormat, FText::FromString(UserData->GetOuter()->GetName()), FText::FromString(Modifier->GetClass()->GetName())), MessageTitle) == EAppReturnType::Yes
258     Записывает в bCloseWindow значение bUserInputResult
259     Если (!bAlreadyContainsModifier || bUserInputResult)
261       Объявляет — UObject* Outer = UserData;
262       Объявляет — UAnimationModifier* Processor = FAnimationModifierHelpers::CreateModifierInstance(Outer, Modifier->GetClass(), Modifier);
263       Вызывает UserData->Modify()
264       Вызывает UserData->AddAnimationModifier(Processor)
270 Цикл — for (int32 Index = 0; Index < AssetUserData.Num(); ++Index)
272   Объявляет — UAnimationModifiersAssetUserData* UserData = AssetUserData[Index];
273   Если (UserData)
275     Объявляет — UAnimSequence* AnimSequence = AnimSequences[Index];
276     Вызывает AnimSequence->Modify()
278     Объявляет — const TArray<UAnimationModifier*>& ModifierInstances = UserData->GetAnimationModifierInstances();
279     Перебор — for (UAnimationModifier* Modifier : ModifierInstances)
281       Вызывает Modifier->ApplyToAnimationSequence(AnimSequence)
286 Если (bCloseWindow && WidgetWindow.IsValid())
288   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
291 Возвращает FReply::Handled()
```

<a id="sym-1003167"></a>

## SAnimationModifierContentBrowserWindow::OnApply::__anon255bd1c00402

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 248 · function

```
SAnimationModifierContentBrowserWindow::OnApply::__anon255bd1c00402(UAnimationModifier* TestModifier)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [Modifier]
248 Возвращает Modifier->GetClass() == TestModifier->GetClass()
```

<a id="sym-1003168"></a>

## SAnimationModifierContentBrowserWindow::OnCancel

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 294 · function

```
FReply SAnimationModifierContentBrowserWindow::OnCancel()
```

AST · строки 294–301

```
296 Если (WidgetWindow.IsValid())
298   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
300 Возвращает FReply::Handled()
```

<a id="sym-1003169"></a>

## SAnimationModifierContentBrowserWindow::CanApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 303 · function

```
bool SAnimationModifierContentBrowserWindow::CanApply() const
```

AST · строки 303–306

```
305 Возвращает Modifiers.Num() > 0
```

<a id="sym-1003170"></a>

## SAnimSequencesToBeModifiedViewer::SLATE_BEGIN_ARGS

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 315 · function

```
SAnimSequencesToBeModifiedViewer::SLATE_BEGIN_ARGS(SAnimSequencesToBeModifiedViewer)
```

AST · строки 315–317

```
316 Пустое тело функции.
```

<a id="sym-1003171"></a>

## SAnimSequencesToBeModifiedViewer::SLATE_END_ARGS

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 319 · function

```
SAnimSequencesToBeModifiedViewer::SLATE_END_ARGS()
```

Границы Ctags · строки 319–336

```
323 Записывает в AnimSequencesToBeModifiedListView значение SNew(SListView<UAnimSequence*>) .ListItemsSource(&AnimSequencesToBeModifiedList) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SAnimSequencesToBeModifiedViewer::OnGenerateWidgetForRow)
328 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ AnimSequencesToBeModifiedListView.ToSharedRef() ] ]
```

<a id="sym-1003172"></a>

## SAnimSequencesToBeModifiedViewer::UpdateToBeModifiedAnimSequencesList

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 338 · function

```
void SAnimSequencesToBeModifiedViewer::UpdateToBeModifiedAnimSequencesList(const TArray<UAnimSequence * > & InAnimSequences,const UAnimationModifier * InModifier)
```

AST · строки 338–362

```
340 Вызывает AnimSequencesToBeModifiedList.Empty()
342 Если (InModifier != nullptr)
344   Перебор — for (UAnimSequence* AnimationSequence : InAnimSequences)
346     Если (const UAnimationModifiersAssetUserData* UserData = AnimationSequence->GetAssetUserData<UAnimationModifiersAssetUserData>())
348       Объявляет — const bool bIsModifierFoundInAnimSequence = UserData->GetAnimationModifierInstances().ContainsByPredicate(([InModifier](const UAnimationModifier* TestModifier) { return InModifier->GetClass() == TestModifier->GetClass(); }));
353       Если (bIsModifierFoundInAnimSequence)
355         Вызывает AnimSequencesToBeModifiedList.Push(AnimationSequence)
361 Вызывает AnimSequencesToBeModifiedListView->RequestListRefresh()
```

<a id="sym-1003173"></a>

## SAnimSequencesToBeModifiedViewer::UpdateToBeModifiedAnimSequencesList::__anon255bd1c00502

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 349 · function

```
SAnimSequencesToBeModifiedViewer::UpdateToBeModifiedAnimSequencesList::__anon255bd1c00502(const UAnimationModifier* TestModifier)
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [InModifier]
350 Возвращает InModifier->GetClass() == TestModifier->GetClass()
```

<a id="sym-1003174"></a>

## SAnimSequencesToBeModifiedViewer::OnGenerateWidgetForRow

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 366 · function

```
TSharedRef<ITableRow> SAnimSequencesToBeModifiedViewer::OnGenerateWidgetForRow(UAnimSequence * InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 366–395

```
368 Объявляет — const FSlateBrush* ClassIcon = FSlateIconFinder::FindIconBrushForClass(UAnimSequence::StaticClass());
370 Возвращает SNew(STableRow<UAnimSequence*>, OwnerTable) [ SNew(SHorizontalBox) // Logo +SHorizontalBox::Slot() .AutoWidth() .Padding( 6.0f, 2.0f, 6.0f, 2.0f ) [ SNew( SImage ) .Image( ClassIcon ) .Visibility( ClassIcon != FAppStyle::GetDefaultBrush()? EVisibility::Visible : EVisibility::Collapsed ) ] // Display name +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( 0.0f, 3.0f, 6.0f, 3.0f ) .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( FText::FromString(InItem->GetName()) ) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-1003175"></a>

## SRemoveAnimationModifierContentBrowserWindow::Construct

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 401 · function

```
void SRemoveAnimationModifierContentBrowserWindow::Construct(const FArguments & InArgs)
```

AST · строки 401–524

```
403 Записывает в WidgetWindow значение InArgs._WidgetWindow
404 Записывает в AnimSequences значение InArgs._AnimSequences
406 Операция — this->ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(3.0f, 3.0f) .AutoWidth() [ SAssignNew(AddModifierCombobox, SComboButton) .MenuContent() [ SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ GenerateAnimationModifierPicker() ] ] ] .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("AnimationModifierWindow_RemoveModifier", "Remove Modifier")) ] ] ] ] + SVerticalBox::Slot() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() .Value(.5f) [ SNew(SBox) .Padding(2.0f) [ SAssignNew(ModifierListView, SModifierListView) .Items(&ModifierItems) .InstanceDetailsView(ModifierInstanceDetailsView) .OnRemoveModifier(FOnModifierArray::CreateSP(this, &SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback)) .OnSelectedModifierChanged_Lambda([this](const TWeakObjectPtr<UAnimationModifier>& InSelectedModifier) { AnimSequencesToBeModifiedListViewer->UpdateToBeModifiedAnimSequencesList(AnimSequences, InSelectedModifier.Get()); }) ] ] // Show sequences that this modifier is affecting. + SSplitter::Slot() .Value(.5f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(6.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("AnimationModifierWindow_AffectedTitle", "Sequence(s) affected by the selected Animation Modifier")) ] +SVerticalBox::Slot() .Padding(2.0f) [ SAssignNew(AnimSequencesToBeModifiedListViewer, SAnimSequencesToBeModifiedViewer) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AnimationModifierWindow_ApplyRemove", "Apply")) .ToolTipText(LOCTEXT("AnimationModifierWindow_ApplyRemove_ToolTip", "Apply remove modifiers(s).")) .IsEnabled(this, &SRemoveAnimationModifierContentBrowserWindow::CanApply) .OnClicked(this, &SRemoveAnimationModifierContentBrowserWindow::OnApply) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AnimationModifierWindow_CancelRemove", "Cancel")) .ToolTipText(LOCTEXT("AnimationModifierWindow_CancelRemove_ToolTip", "Cancels removing modifiers(s).")) .OnClicked(this, &SRemoveAnimationModifierContentBrowserWindow::OnCancel) ] ] ] ]
```

<a id="sym-1003176"></a>

## SRemoveAnimationModifierContentBrowserWindow::Construct::__anon255bd1c00602

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 468 · function

```
SRemoveAnimationModifierContentBrowserWindow::Construct::__anon255bd1c00602(const TWeakObjectPtr<UAnimationModifier>& InSelectedModifier)
```

Лямбда AST · строки 468–470

```
467 Захват лямбды — [this]
469 Вызывает AnimSequencesToBeModifiedListViewer->UpdateToBeModifiedAnimSequencesList(AnimSequences, InSelectedModifier.Get())
```

<a id="sym-1003177"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnKeyDown

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 526 · function

```
FReply SRemoveAnimationModifierContentBrowserWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 526–534

```
528 Если (InKeyEvent.GetKey() == EKeys::Escape)
530   Возвращает OnCancel()
533 Возвращает FReply::Unhandled()
```

<a id="sym-1003178"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnModifierPicked

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 536 · function

```
void SRemoveAnimationModifierContentBrowserWindow::OnModifierPicked(UClass * PickedClass)
```

AST · строки 536–553

```
538 Объявляет — UAnimationModifier* Processor = FAnimationModifierHelpers::CreateModifierInstance(GetTransientPackage(), PickedClass);
540 Вызывает Modifiers.Add(Processor)
542 Объявляет — FModifierListviewItem* Item = new FModifierListviewItem();
543 Записывает в Item->Instance значение Processor
544 Записывает в Item->Class значение Processor->GetClass()
545 Записывает в Item->Index значение Modifiers.Num() - 1
546 Записывает в Item->OuterClass значение nullptr
547 Вызывает ModifierItems.Add(ModifierListviewItem(Item))
550 Вызывает AddModifierCombobox->SetIsOpen(false)
552 Вызывает ModifierListView->Refresh()
```

<a id="sym-1003179"></a>

## SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 555 · function

```
void SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback(const TArray<TWeakObjectPtr<UAnimationModifier>> & ModifiersToRemove)
```

AST · строки 555–560

```
557 Вызывает Modifiers.RemoveAll([&ModifiersToRemove](UAnimationModifier* Modifier) { return ModifiersToRemove.Contains(Modifier); })
558 Вызывает ModifierItems.RemoveAll([&ModifiersToRemove](TSharedPtr<FModifierListviewItem> ModifierItem) { return ModifiersToRemove.Contains(ModifierItem->Instance); })
559 Вызывает ModifierListView->Refresh()
```

<a id="sym-1003180"></a>

## SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00702

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 557 · function

```
SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00702(UAnimationModifier* Modifier)
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — [&ModifiersToRemove]
557 Возвращает ModifiersToRemove.Contains(Modifier)
```

<a id="sym-1003181"></a>

## SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00802

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 558 · function

```
SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback::__anon255bd1c00802(TSharedPtr<FModifierListviewItem> ModifierItem)
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — [&ModifiersToRemove]
558 Возвращает ModifiersToRemove.Contains(ModifierItem->Instance)
```

<a id="sym-1003182"></a>

## SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 562 · function

```
TSharedRef<SWidget> SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker()
```

AST · строки 562–601

```
565 Операция — class FRemoveModifierClassFilter : public IClassViewerFilter { public: virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { return InClass->IsChildOf(UAnimationModifier::StaticClass()) && AllowList.Contains(InClass); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const IUnloadedBlueprintData > InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { return false; } TSet<UClass*> AllowList; }
582 Объявляет — FClassViewerInitializationOptions Options;
583 Записывает в Options.bShowUnloadedBlueprints значение true
584 Записывает в Options.bShowNoneOption значение false
585 Объявляет — const TSharedRef<FRemoveModifierClassFilter> ClassFilter = MakeShared<FRemoveModifierClassFilter>();
588 Перебор — for (UAnimSequence* AnimationSequence : AnimSequences)
590   Если (UAnimationModifiersAssetUserData* UserData = AnimationSequence->GetAssetUserData<UAnimationModifiersAssetUserData>())
592     Перебор — for (UAnimationModifier* const& Modifier : UserData->GetAnimationModifierInstances())
594       Вызывает ClassFilter->AllowList.Add(Modifier->GetClass())
598 Вызывает Options.ClassFilters.Add(ClassFilter)
600 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &SRemoveAnimationModifierContentBrowserWindow::OnModifierPicked))
```

<a id="sym-1003183"></a>

## SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker::FRemoveModifierClassFilter::IsClassAllowed

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 568 · function

```
bool SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker::FRemoveModifierClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 568–571

```
570 Возвращает InClass->IsChildOf(UAnimationModifier::StaticClass()) && AllowList.Contains(InClass)
```

<a id="sym-1003184"></a>

## SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker::FRemoveModifierClassFilter::IsUnloadedClassAllowed

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 573 · function

```
bool SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker::FRemoveModifierClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 573–576

```
575 Возвращает false
```

<a id="sym-1003185"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 603 · function

```
FReply SRemoveAnimationModifierContentBrowserWindow::OnApply()
```

AST · строки 603–659

```
606 Объявляет — const bool bShouldRevert = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveAndRevertPopupText", "Should the Animation Modifiers be reverted before removing them?"), LOCTEXT("RemoveAndRevertPopupTitle", "Revert before Removing?")) == EAppReturnType::Yes;
607 Объявляет — const bool bShouldRemove = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveAnimModifiers", "Are you sure you want to remove the anim modifiers from all the selected animation sequences?"), LOCTEXT("RemoveAnimModifiersPopupTitle", "Are you sure?")) == EAppReturnType::Yes;
609 Если (!bShouldRemove)
611   Возвращает FReply::Handled()
614 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveModifiersTransaction", "Removing Animation Modifier(s)"));
616 Перебор — for (UAnimSequence* AnimationSequence : AnimSequences)
618   Если (UAnimationModifiersAssetUserData* UserData = AnimationSequence->GetAssetUserData<UAnimationModifiersAssetUserData>())
620     Объявляет — const TArray<UAnimationModifier*>& AnimModifierInstancesInUserData = UserData->GetAnimationModifierInstances();
621     Перебор — for (const UAnimationModifier* Modifier : Modifiers)
623       Вызывает checkf(Modifier, TEXT("Invalid selected modifier"))
625       Объявляет — UAnimationModifier* const* ModifierInstanceInUserData = AnimModifierInstancesInUserData.FindByPredicate([Modifier](const UAnimationModifier* TestModifier) { return Modifier->GetClass() == TestModifier->GetClass(); });
630       Если (ModifierInstanceInUserData == nullptr)
632         Переходит к следующей итерации — continue;
635       Если (bShouldRevert)
637         Вызывает (*ModifierInstanceInUserData)->RevertFromAnimationSequence(AnimationSequence)
640         Если ((*ModifierInstanceInUserData)->HasLegacyPreviousAppliedModifierOnSkeleton())
642           Вызывает checkf(AnimationSequence->GetSkeleton() != nullptr, TEXT("Invalid skeleton for anim sequence"))
643           Вызывает (*ModifierInstanceInUserData)->RemoveLegacyPreviousAppliedModifierOnSkeleton(AnimationSequence->GetSkeleton())
647       Вызывает UserData->Modify()
648       Вызывает UserData->RemoveAnimationModifierInstance(*ModifierInstanceInUserData)
653 Если (WidgetWindow.IsValid())
655   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
658 Возвращает FReply::Handled()
```

<a id="sym-1003186"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnApply::__anon255bd1c00902

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 626 · function

```
SRemoveAnimationModifierContentBrowserWindow::OnApply::__anon255bd1c00902(const UAnimationModifier* TestModifier)
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [Modifier]
627 Возвращает Modifier->GetClass() == TestModifier->GetClass()
```

<a id="sym-1003187"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnCancel

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 661 · function

```
FReply SRemoveAnimationModifierContentBrowserWindow::OnCancel() const
```

AST · строки 661–668

```
663 Если (WidgetWindow.IsValid())
665   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
667 Возвращает FReply::Handled()
```

<a id="sym-1003188"></a>

## SRemoveAnimationModifierContentBrowserWindow::CanApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.cpp, строка 670 · function

```
bool SRemoveAnimationModifierContentBrowserWindow::CanApply() const
```

AST · строки 670–673

```
672 Возвращает Modifiers.Num() > 0
```

<a id="sym-1003189"></a>

## SAnimationModifierContentBrowserWindow::SLATE_BEGIN_ARGS

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 27 · function

```
SAnimationModifierContentBrowserWindow::SLATE_BEGIN_ARGS(SAnimationModifierContentBrowserWindow)
```

AST · строки 27–29

```
28 Инициализирует — : _WidgetWindow()
29 Пустое тело функции.
```

<a id="sym-1003190"></a>

## SAnimationModifierContentBrowserWindow::SAnimationModifierContentBrowserWindow

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 35 · function

```
SAnimationModifierContentBrowserWindow::SAnimationModifierContentBrowserWindow()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1003191"></a>

## SAnimationModifierContentBrowserWindow::Construct

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 36 · prototype

```
void SAnimationModifierContentBrowserWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003158)

<a id="sym-1003192"></a>

## SAnimationModifierContentBrowserWindow::SupportsKeyboardFocus

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 37 · function

```
bool SAnimationModifierContentBrowserWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1003193"></a>

## SAnimationModifierContentBrowserWindow::OnKeyDown

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 38 · prototype

```
FReply SAnimationModifierContentBrowserWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003160)

<a id="sym-1003194"></a>

## SAnimationModifierContentBrowserWindow::OnModifierPicked

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 41 · prototype

```
void SAnimationModifierContentBrowserWindow::OnModifierPicked(UClass * PickedClass)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003164)

Комментарий исходника

```
Callback for when the user picks a specific animation modifier class
```

<a id="sym-1003195"></a>

## SAnimationModifierContentBrowserWindow::RemoveModifiersCallback

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 43 · prototype

```
void SAnimationModifierContentBrowserWindow::RemoveModifiersCallback(const TArray<TWeakObjectPtr<UAnimationModifier>> & ModifiersToRemove)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003161)

Комментарий исходника

```
Callback for when the user wants to remove modifier(s) from the listview
```

<a id="sym-1003196"></a>

## SAnimationModifierContentBrowserWindow::CreateInstanceDetailsView

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 46 · prototype

```
void SAnimationModifierContentBrowserWindow::CreateInstanceDetailsView()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003165)

Комментарий исходника

```
Creates the details view widget used to show Animation Modifier object details
```

<a id="sym-1003197"></a>

## SAnimationModifierContentBrowserWindow::OnApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 49 · prototype

```
FReply SAnimationModifierContentBrowserWindow::OnApply()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003166)

Комментарий исходника

```
Button callback, this applies all currently set up Animation Modifiers to the previously selected Animation Sequences
```

<a id="sym-1003198"></a>

## SAnimationModifierContentBrowserWindow::OnCancel

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 51 · prototype

```
FReply SAnimationModifierContentBrowserWindow::OnCancel()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003168)

Комментарий исходника

```
Button callback, closes the dialog/window
```

<a id="sym-1003199"></a>

## SAnimationModifierContentBrowserWindow::CanApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 53 · prototype

```
bool SAnimationModifierContentBrowserWindow::CanApply() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003169)

Комментарий исходника

```
Check to see whether or not the user can apply the modifiers in the current state
```

<a id="sym-1003200"></a>

## SRemoveAnimationModifierContentBrowserWindow::SLATE_BEGIN_ARGS

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 76 · function

```
SRemoveAnimationModifierContentBrowserWindow::SLATE_BEGIN_ARGS(SRemoveAnimationModifierContentBrowserWindow)
```

AST · строки 76–78

```
77 Инициализирует — : _WidgetWindow()
78 Пустое тело функции.
```

<a id="sym-1003201"></a>

## SRemoveAnimationModifierContentBrowserWindow::SRemoveAnimationModifierContentBrowserWindow

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 84 · function

```
SRemoveAnimationModifierContentBrowserWindow::SRemoveAnimationModifierContentBrowserWindow()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1003202"></a>

## SRemoveAnimationModifierContentBrowserWindow::Construct

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 85 · prototype

```
void SRemoveAnimationModifierContentBrowserWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003175)

<a id="sym-1003203"></a>

## SRemoveAnimationModifierContentBrowserWindow::SupportsKeyboardFocus

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 86 · function

```
bool SRemoveAnimationModifierContentBrowserWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1003204"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnKeyDown

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 87 · prototype

```
FReply SRemoveAnimationModifierContentBrowserWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003177)

<a id="sym-1003205"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnModifierPicked

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 91 · prototype

```
void SRemoveAnimationModifierContentBrowserWindow::OnModifierPicked(UClass * PickedClass)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003178)

Комментарий исходника

```
Callback for when the user picks a specific animation modifier class
```

<a id="sym-1003206"></a>

## SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 94 · prototype

```
void SRemoveAnimationModifierContentBrowserWindow::RemoveModifiersCallback(const TArray<TWeakObjectPtr<UAnimationModifier>> & ModifiersToRemove)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003179)

Комментарий исходника

```
Callback for when the user wants to remove modifier(s) from the listview
```

<a id="sym-1003207"></a>

## SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 97 · prototype

```
TSharedRef<SWidget> SRemoveAnimationModifierContentBrowserWindow::GenerateAnimationModifierPicker()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003182)

Комментарий исходника

```
Creates a picker that only displays Animation Modifier(s) currently applied to the selected Animation Sequences
```

<a id="sym-1003208"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 100 · prototype

```
FReply SRemoveAnimationModifierContentBrowserWindow::OnApply()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003185)

Комментарий исходника

```
Button callback, this applies all currently set up Animation Modifiers to the previously selected Animation Sequences
```

<a id="sym-1003209"></a>

## SRemoveAnimationModifierContentBrowserWindow::OnCancel

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 102 · prototype

```
FReply SRemoveAnimationModifierContentBrowserWindow::OnCancel() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003187)

Комментарий исходника

```
Button callback, closes the dialog/window
```

<a id="sym-1003210"></a>

## SRemoveAnimationModifierContentBrowserWindow::CanApply

Source/Editor/AnimationModifiers/Private/SAnimationModifierContentBrowserWindow.h, строка 104 · prototype

```
bool SRemoveAnimationModifierContentBrowserWindow::CanApply() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003188)

Комментарий исходника

```
Check to see whether or not the user can apply the modifiers in the current state
```

<a id="sym-1003211"></a>

## SAnimationModifiersTab::SAnimationModifiersTab

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 64 · function

```
SAnimationModifiersTab::SAnimationModifiersTab()
```

AST · строки 64–67

```
65 Инициализирует — : Skeleton(nullptr), AnimationSequence(nullptr), AssetUserData(nullptr), bDirty(false)
66 Пустое тело функции.
```

<a id="sym-1003212"></a>

## SAnimationModifiersTab::~SAnimationModifiersTab

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 69 · function

```
SAnimationModifiersTab::~SAnimationModifiersTab()
```

AST · строки 69–76

```
71 Если (GEditor)
73   Вызывает GEditor->UnregisterForUndo(this)
74   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetOpenedInEditor().RemoveAll(this)
```

<a id="sym-1003213"></a>

## SAnimationModifiersTab::Tick

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 78 · function

```
void SAnimationModifiersTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 78–86

```
80 Если (bDirty)
82   Вызывает RetrieveModifierData()
83   Вызывает ModifierListView->Refresh()
84   Записывает в bDirty значение false
```

<a id="sym-1003214"></a>

## SAnimationModifiersTab::PostUndo

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 88 · function

```
void SAnimationModifiersTab::PostUndo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Refresh()
```

<a id="sym-1003215"></a>

## SAnimationModifiersTab::PostRedo

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 93 · function

```
void SAnimationModifiersTab::PostRedo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает Refresh()
```

<a id="sym-1003216"></a>

## SAnimationModifiersTab::Construct

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 98 · function

```
void SAnimationModifiersTab::Construct(const FArguments & InArgs)
```

AST · строки 98–208

```
100 Записывает в HostingApp значение InArgs._InHostingApp
103 Вызывает RetrieveAnimationAsset()
104 Вызывает RetrieveModifierData()
106 Вызывает CreateInstanceDetailsView()
108 Объявляет — FOnGetContent GetContent = FOnGetContent::CreateLambda( [this]() { return FAnimationModifierHelpers::GetModifierPicker(FOnClassPicked::CreateRaw(this, &SAnimationModifiersTab::OnModifierPicked)); });
114 Операция — this->ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(3.0f, 3.0f) .AutoWidth() [ SAssignNew(AddModifierCombobox, SComboButton) .OnGetMenuContent(GetContent) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("AddModifier", "Add Modifier")) ] ] + SHorizontalBox::Slot() .Padding(3.0f, 3.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SAnimationModifiersTab::OnApplyAllModifiersClicked) .ContentPadding(FMargin(5)) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ApplyAllModifiers", "Apply All Modifiers")) ] ] ] ] + SVerticalBox::Slot() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() .Value(.5f) [ SNew(SBox) .Padding(2.0f) [ SAssignNew(ModifierListView, SModifierListView) .Items(&ModifierItems) .InstanceDetailsView(ModifierInstanceDetailsView) .OnApplyModifier(FOnModifierArray::CreateSP(this, &SAnimationModifiersTab::OnApplyModifier)) .OnCanRevertModifier(FOnCanModifierArray::CreateSP(this, &SAnimationModifiersTab::OnCanRevertModifier)) .OnRevertModifier(FOnModifierArray::CreateSP(this, &SAnimationModifiersTab::OnRevertModifier)) .OnRemoveModifier(FOnModifierArray::CreateSP(this, &SAnimationModifiersTab::OnRemoveModifier)) .OnOpenModifier(FOnSingleModifier::CreateSP(this, &SAnimationModifiersTab::OnOpenModifier)) .OnMoveUpModifier(FOnSingleModifier::CreateSP(this, &SAnimationModifiersTab::OnMoveModifierUp)) .OnMoveDownModifier(FOnSingleModifier::CreateSP(this, &SAnimationModifiersTab::OnMoveModifierDown)) ] ] + SSplitter::Slot() .Value(.5f) [ SNew(SBox) .Padding(2.0f) [ ModifierInstanceDetailsView->AsShared() ] ] ] ] ] ]
200 Вызывает this->ChildSlot.GetWidget()->SetEnabled(TAttribute<bool>::Create([this]() { return AssetUserData != nullptr; }))
203 Если (GEditor)
205   Вызывает GEditor->RegisterForUndo(this)
207 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetOpenedInEditor().AddSP(this, &SAnimationModifiersTab::OnAssetOpened)
```

<a id="sym-1003217"></a>

## SAnimationModifiersTab::Construct::__anon52ef07930102

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 110 · function

```
SAnimationModifiersTab::Construct::__anon52ef07930102()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Возвращает FAnimationModifierHelpers::GetModifierPicker(FOnClassPicked::CreateRaw(this, &SAnimationModifiersTab::OnModifierPicked))
```

<a id="sym-1003218"></a>

## SAnimationModifiersTab::Construct::__anon52ef07930202

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 200 · function

```
SAnimationModifiersTab::Construct::__anon52ef07930202()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Возвращает AssetUserData != nullptr
```

<a id="sym-1003219"></a>

## SAnimationModifiersTab::OnModifierPicked

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 210 · function

```
void SAnimationModifiersTab::OnModifierPicked(UClass * PickedClass)
```

AST · строки 210–224

```
212 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddModifierTransaction", "Adding Animation Modifier"));
214 Объявляет — UObject* Outer = AssetUserData;
215 Объявляет — UAnimationModifier* Processor = FAnimationModifierHelpers::CreateModifierInstance(Outer, PickedClass);
216 Вызывает AssetUserData->Modify()
217 Вызывает AssetUserData->AddAnimationModifier(Processor)
220 Вызывает AddModifierCombobox->SetIsOpen(false)
223 Вызывает Refresh()
```

<a id="sym-1003220"></a>

## SAnimationModifiersTab::RetrieveAnimationAsset

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 226 · function

```
void SAnimationModifiersTab::RetrieveAnimationAsset()
```

AST · строки 226–252

```
228 Объявляет — TSharedPtr<FAssetEditorToolkit> AssetEditor = HostingApp.Pin();
229 Объявляет — const TArray<UObject*>* EditedObjects = AssetEditor->GetObjectsCurrentlyBeingEdited();
230 Записывает в AssetUserData значение nullptr
232 Если (EditedObjects)
235   Перебор — for (UObject* Object : (*EditedObjects))
237     Если (Object->IsA<UAnimSequence>())
239       Записывает в AnimationSequence значение Cast<UAnimSequence>(Object)
240       Записывает в AssetUserData значение FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(AnimationSequence)
242       Выходит из ближайшего цикла или switch — break;
244     Иначе
244       Если (Object->IsA<USkeleton>())
246         Записывает в Skeleton значение Cast<USkeleton>(Object)
247         Записывает в AssetUserData значение FAnimationModifierHelpers::RetrieveOrCreateModifierUserData(Skeleton)
248         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1003221"></a>

## SAnimationModifiersTab::CreateInstanceDetailsView

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 254 · function

```
void SAnimationModifiersTab::CreateInstanceDetailsView()
```

AST · строки 254–268

```
257 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
259 Объявляет — FDetailsViewArgs DetailsViewArgs;
260 Записывает в DetailsViewArgs.bAllowSearch значение false
261 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
262 Записывает в DetailsViewArgs.bHideSelectionTip значение true
263 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
264 Записывает в DetailsViewArgs.bShowOptions значение false
266 Записывает в ModifierInstanceDetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
267 Вызывает ModifierInstanceDetailsView->SetDisableCustomDetailLayouts(true)
```

<a id="sym-1003222"></a>

## SAnimationModifiersTab::OnApplyAllModifiersClicked

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 270 · function

```
FReply SAnimationModifiersTab::OnApplyAllModifiersClicked()
```

AST · строки 270–276

```
272 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyAllModifiersTransaction", "Applying All Animation Modifier(s)"));
273 Объявляет — const TArray<UAnimationModifier*>& ModifierInstances = AssetUserData->GetAnimationModifierInstances();
274 Вызывает ApplyModifiers(ModifierInstances)
275 Возвращает FReply::Handled()
```

<a id="sym-1003223"></a>

## SAnimationModifiersTab::OnApplyModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 278 · function

```
void SAnimationModifiersTab::OnApplyModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

AST · строки 278–291

```
280 Объявляет — TArray<UAnimationModifier*> ModifierInstances;
281 Перебор — for (TWeakObjectPtr<UAnimationModifier> InstancePtr : Instances)
283   Вызывает checkf(InstancePtr.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
284   Объявляет — UAnimationModifier* Instance = InstancePtr.Get();
285   Вызывает ModifierInstances.Add(Instance)
288 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyModifiersTransaction", "Applying Animation Modifier(s)"));
289 Вызывает ApplyModifiers(ModifierInstances)
290 Вызывает Refresh()
```

<a id="sym-1003224"></a>

## SAnimationModifiersTab::FindAnimSequencesForSkeleton

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 293 · function

```
void SAnimationModifiersTab::FindAnimSequencesForSkeleton(TArray<UAnimSequence * > & ReferencedAnimSequences)
```

AST · строки 293–315

```
295 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
296 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
299 Объявляет — TArray<FAssetIdentifier> Referencers;
300 Вызывает AssetRegistry.GetReferencers(Skeleton->GetOuter()->GetFName(), Referencers)
301 Перебор — for (const FAssetIdentifier& Identifier : Referencers)
303   Объявляет — TArray<FAssetData> Assets;
304   Вызывает AssetRegistry.GetAssetsByPackageName(Identifier.PackageName, Assets)
306   Перебор — for (const FAssetData& Asset : Assets)
309     Если (Asset.IsInstanceOf(UAnimSequence::StaticClass()))
311       Вызывает ReferencedAnimSequences.Add(CastChecked<UAnimSequence>(Asset.GetAsset()))
```

<a id="sym-1003225"></a>

## SAnimationModifiersTab::OnRevertModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 317 · function

```
void SAnimationModifiersTab::OnRevertModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

AST · строки 317–332

```
319 Объявляет — TArray<UAnimationModifier*> ModifierInstances;
320 Перебор — for (TWeakObjectPtr<UAnimationModifier> InstancePtr : Instances)
322   Вызывает checkf(InstancePtr.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
323   Объявляет — UAnimationModifier* Instance = InstancePtr.Get();
324   Вызывает ModifierInstances.Add(Instance)
328 Объявляет — UE::Anim::FApplyModifiersScope Scope;
329 Объявляет — FScopedTransaction Transaction(LOCTEXT("RevertModifiersTransaction", "Reverting Animation Modifier(s)"));
330 Вызывает RevertModifiers(ModifierInstances)
331 Вызывает Refresh()
```

<a id="sym-1003226"></a>

## SAnimationModifiersTab::OnCanRevertModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 334 · function

```
bool SAnimationModifiersTab::OnCanRevertModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

AST · строки 334–394

```
336 Объявляет — bool bCanRevert = false;
338 Если (AnimationSequence)
340   Перебор — for (const TWeakObjectPtr<UAnimationModifier>& InstancePtr : Instances)
342     Вызывает checkf(InstancePtr.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
343     Объявляет — const UAnimationModifier* Modifier = InstancePtr.Get();
346     Если (Modifier->CanRevert(AnimationSequence))
348       Записывает в bCanRevert значение true
349       Выходит из ближайшего цикла или switch — break;
353 Иначе
353   Если (Skeleton)
357     Перебор — for (const TWeakObjectPtr<UAnimationModifier>& Modifier : Instances)
359       Если (Modifier->HasLegacyPreviousAppliedModifierOnSkeleton())
361         Записывает в bCanRevert значение true
362         Возвращает true
366     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
367     Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
369     Объявляет — TSet<FString> Modifiers;
370     Вызывает Algo::Transform(Instances, Modifiers, [](const TWeakObjectPtr<UAnimationModifier>& Ptr) { return Ptr.Get()->GetName(); })
375     Объявляет — FARFilter Filter;
376     Вызывает Filter.ClassPaths.Add(UAnimSequence::StaticClass()->GetClassPathName())
377     Записывает в Filter.TagsAndValues.Add(FName{"Skeleton"}) значение FAssetData(Skeleton).GetExportTextName()
379     Вызывает AssetRegistry.EnumerateAssets(Filter, [&](const FAssetData& Asset) { FString Tag = Asset.GetTagValueRef<FString>(UAnimationModifier::AnimationModifiersTag); FAnimationModifierHelpers::EnumerateAnimationModifierTags(Tag, [&](FStringView Name, FGuid Revision) { bCanRevert = Modifiers.ContainsByHash(GetTypeHash(Name), Name); return !bCanRevert; // Break if bCanRevert is already true }); return !bCanRevert; // Break if bCanRevert is already true })
393 Возвращает bCanRevert
```

<a id="sym-1003227"></a>

## SAnimationModifiersTab::OnCanRevertModifier::__anon52ef07930302

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 371 · function

```
SAnimationModifiersTab::OnCanRevertModifier::__anon52ef07930302(const TWeakObjectPtr<UAnimationModifier>& Ptr)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — []
372 Возвращает Ptr.Get()->GetName()
```

<a id="sym-1003228"></a>

## SAnimationModifiersTab::OnCanRevertModifier::__anon52ef07930402

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 380 · function

```
SAnimationModifiersTab::OnCanRevertModifier::__anon52ef07930402(const FAssetData& Asset)
```

Лямбда AST · строки 380–390

```
379 Захват лямбды — [&]
381 Объявляет — FString Tag = Asset.GetTagValueRef<FString>(UAnimationModifier::AnimationModifiersTag);
383 Вызывает FAnimationModifierHelpers::EnumerateAnimationModifierTags(Tag, [&](FStringView Name, FGuid Revision) { bCanRevert = Modifiers.ContainsByHash(GetTypeHash(Name), Name); return !bCanRevert; // Break if bCanRevert is already true })
389 Возвращает !bCanRevert
```

<a id="sym-1003229"></a>

## SAnimationModifiersTab::OnCanRevertModifier::__anon52ef07930402::__anon52ef07930502

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 384 · function

```
SAnimationModifiersTab::OnCanRevertModifier::__anon52ef07930402::__anon52ef07930502(FStringView Name, FGuid Revision)
```

Лямбда AST · строки 384–387

```
383 Захват лямбды — [&]
385 Записывает в bCanRevert значение Modifiers.ContainsByHash(GetTypeHash(Name), Name)
386 Возвращает !bCanRevert
```

<a id="sym-1003230"></a>

## SAnimationModifiersTab::OnRemoveModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 396 · function

```
void SAnimationModifiersTab::OnRemoveModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

AST · строки 396–428

```
398 Объявляет — const bool bShouldRevert = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveAndRevertPopupText", "Should the Modifiers be reverted before removing them?"), LOCTEXT("RemoveAndRevertPopupTitle", "Revert before Removing")) == EAppReturnType::Yes;
400 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveModifiersTransaction", "Removing Animation Modifier(s)"));
401 Вызывает AssetUserData->Modify()
403 Если (bShouldRevert)
406   Объявляет — UE::Anim::FApplyModifiersScope Scope;
407   Объявляет — TArray<UAnimationModifier*> ModifierInstances;
408   Перебор — for (TWeakObjectPtr<UAnimationModifier> InstancePtr : Instances)
410     Вызывает checkf(InstancePtr.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
411     Объявляет — UAnimationModifier* Instance = InstancePtr.Get();
412     Вызывает ModifierInstances.Add(Instance)
415   Вызывает RevertModifiers(ModifierInstances)
418 Перебор — for (TWeakObjectPtr<UAnimationModifier> InstancePtr : Instances)
420   Вызывает checkf(InstancePtr.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
422   Объявляет — UAnimationModifier* Instance = InstancePtr.Get();
423   Вызывает AssetUserData->Modify()
424   Вызывает AssetUserData->RemoveAnimationModifierInstance(Instance)
427 Вызывает Refresh()
```

<a id="sym-1003231"></a>

## SAnimationModifiersTab::OnOpenModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 430 · function

```
void SAnimationModifiersTab::OnOpenModifier(const TWeakObjectPtr<UAnimationModifier> & Instance)
```

AST · строки 430–444

```
432 Вызывает checkf(Instance.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
433 Объявляет — const UAnimationModifier* ModifierInstance = Instance.Get();
434 Объявляет — const UBlueprintGeneratedClass* BPGeneratedClass = Cast<UBlueprintGeneratedClass>(ModifierInstance->GetClass());
436 Если (BPGeneratedClass && BPGeneratedClass->ClassGeneratedBy)
438   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(BPGeneratedClass->ClassGeneratedBy);
439   Если (Blueprint)
441     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
```

<a id="sym-1003232"></a>

## SAnimationModifiersTab::OnMoveModifierUp

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 446 · function

```
void SAnimationModifiersTab::OnMoveModifierUp(const TWeakObjectPtr<UAnimationModifier> & Instance)
```

AST · строки 446–454

```
448 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveModifierUpTransaction", "Moving Animation Modifier Up"));
449 Вызывает checkf(Instance.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
450 Вызывает AssetUserData->Modify()
452 Вызывает AssetUserData->ChangeAnimationModifierIndex(Instance.Get(), -1)
453 Вызывает Refresh()
```

<a id="sym-1003233"></a>

## SAnimationModifiersTab::OnMoveModifierDown

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 456 · function

```
void SAnimationModifiersTab::OnMoveModifierDown(const TWeakObjectPtr<UAnimationModifier> & Instance)
```

AST · строки 456–464

```
458 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveModifierDownTransaction", "Moving Animation Modifier Down"));
459 Вызывает checkf(Instance.IsValid(), TEXT("Invalid weak object ptr to modifier instance"))
460 Вызывает AssetUserData->Modify()
462 Вызывает AssetUserData->ChangeAnimationModifierIndex(Instance.Get(), 1)
463 Вызывает Refresh()
```

<a id="sym-1003234"></a>

## SAnimationModifiersTab::Refresh

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 466 · function

```
void SAnimationModifiersTab::Refresh()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–469

```
468 Записывает в bDirty значение true
```

<a id="sym-1003235"></a>

## SAnimationModifiersTab::OnBlueprintCompiled

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 471 · function

```
void SAnimationModifiersTab::OnBlueprintCompiled(UBlueprint * Blueprint)
```

AST · строки 471–477

```
473 Если (Blueprint)
475   Вызывает Refresh()
```

<a id="sym-1003236"></a>

## SAnimationModifiersTab::OnAssetOpened

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 479 · function

```
void SAnimationModifiersTab::OnAssetOpened(UObject * Object,IAssetEditorInstance * Instance)
```

AST · строки 479–484

```
481 Вызывает RetrieveAnimationAsset()
482 Вызывает RetrieveModifierData()
483 Вызывает ModifierListView->Refresh()
```

<a id="sym-1003237"></a>

## SAnimationModifiersTab::ApplyModifiers

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 486 · function

```
void SAnimationModifiersTab::ApplyModifiers(const TArray<UAnimationModifier * > & Modifiers)
```

AST · строки 486–532

```
488 Объявляет — bool bApply = true;
490 Объявляет — TArray<UAnimSequence*> AnimSequences;
491 Если (AnimationSequence != nullptr)
493   Вызывает AnimSequences.Add(AnimationSequence)
495 Иначе
495   Если (Skeleton != nullptr)
498     Записывает в bApply значение FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("ApplyingSkeletonModifierPopupText", "Are you sure you want to apply the modifiers to all animation sequences referenced by the current skeleton?"), LOCTEXT("ApplyingSkeletonModifierPopupTitle", "Are you sure?")) == EAppReturnType::Yes
500     Если (bApply)
502       Вызывает FindAnimSequencesForSkeleton(AnimSequences)
506 Если (bApply)
508   Объявляет — UE::Anim::FApplyModifiersScope Scope;
509   Объявляет — FScopedSlowTask SlowTaskModifier(Modifiers.Num(), LOCTEXT("SlowTaskApplyingModifier_Modifier_Start", "Applying Animation Modifier(s) to Animation Sequence(s)...") );
510   Вызывает SlowTaskModifier.MakeDialog()
511   Перебор — for (UAnimationModifier* Instance : Modifiers)
513     Вызывает checkf(Instance, TEXT("Invalid modifier instance"))
514     Вызывает SlowTaskModifier.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("SlowTaskApplyingModifier_Modifier_Update", "Applying Animation Modifier {0}..."), Instance->GetClass()->GetDisplayNameText()))
515     Объявляет — bool AppliedOnAny = false;
516     Объявляет — FScopedSlowTask SlowTaskSequences(AnimSequences.Num(), LOCTEXT("SlowTaskApplyingModifier_Sequence_Start", "Applying Animation Modifier to Animation Sequence(s)..."));
517     Вызывает SlowTaskSequences.MakeDialog()
518     Перебор — for (UAnimSequence* AnimSequence : AnimSequences)
520       Объявляет — FText AnimSequenceName = FText::FromString(IsValid(AnimSequence) ? AnimSequence->GetName() : TEXT(""));
521       Вызывает SlowTaskSequences.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("SlowTaskApplyingModifier_Sequence_Update", "Applying Animation Modifier to Animation Sequence {0}..."), AnimSequenceName))
522       Вызывает ensure(!(Skeleton != nullptr) || AnimSequence->GetSkeleton() == Skeleton)
523       Вызывает Instance->ApplyToAnimationSequence(AnimSequence)
524       Записывает в AppliedOnAny значение AppliedOnAny || Instance->CanRevert(AnimSequence)
526     Если (AppliedOnAny && Skeleton)
528       Вызывает Instance->RemoveLegacyPreviousAppliedModifierOnSkeleton(Skeleton)
```

<a id="sym-1003238"></a>

## SAnimationModifiersTab::RevertModifiers

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 534 · function

```
void SAnimationModifiersTab::RevertModifiers(const TArray<UAnimationModifier * > & Modifiers)
```

AST · строки 534–571

```
536 Объявляет — bool bRevert = true;
537 Объявляет — TArray<UAnimSequence*> AnimSequences;
538 Если (AnimationSequence != nullptr)
540   Вызывает AnimSequences.Add(AnimationSequence)
542 Иначе
542   Если (Skeleton != nullptr)
545     Записывает в bRevert значение FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RevertingSkeletonModifierPopupText", "Are you sure you want to revert the modifiers from all animation sequences referenced by the current skeleton?"), LOCTEXT("RevertingSkeletonModifierPopupTitle", "Are you sure?")) == EAppReturnType::Yes
547     Если ( bRevert)
549       Вызывает FindAnimSequencesForSkeleton(AnimSequences)
553 Если (bRevert)
555   Перебор — for (UAnimationModifier* Instance : Modifiers)
557     Вызывает checkf(Instance, TEXT("Invalid modifier instance"))
558     Перебор — for (UAnimSequence* AnimSequence : AnimSequences)
560       Вызывает ensure(!(Skeleton != nullptr) || AnimSequence->GetSkeleton() == Skeleton)
561       Вызывает Instance->RevertFromAnimationSequence(AnimSequence)
564     Если (Skeleton)
567       Вызывает Instance->RemoveLegacyPreviousAppliedModifierOnSkeleton(Skeleton)
```

<a id="sym-1003239"></a>

## SAnimationModifiersTab::RetrieveModifierData

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 573 · function

```
void SAnimationModifiersTab::RetrieveModifierData()
```

AST · строки 573–678

```
575 Вызывает ResetModifierData()
577 Если (AssetUserData)
579   Объявляет — const TArray<UAnimationModifier*>& ModifierInstances = AssetUserData->GetAnimationModifierInstances();
580   Цикл — for (int32 ModifierIndex = 0; ModifierIndex < ModifierInstances.Num(); ++ModifierIndex)
582     Объявляет — UAnimationModifier* Modifier = ModifierInstances[ModifierIndex];
583     Вызывает checkf(Modifier != nullptr, TEXT("Invalid modifier ptr entry"))
584     Объявляет — FModifierListviewItem* Item = new FModifierListviewItem();
585     Записывает в Item->Instance значение Modifier
586     Записывает в Item->Class значение Modifier->GetClass()
587     Записывает в Item->Index значение ModifierIndex
588     Записывает в Item->OuterClass значение AssetUserData->GetOuter()->GetClass()
589     Записывает в Item->OutOfDate значение AnimationSequence && !Modifier->IsLatestRevisionApplied(AnimationSequence)
590     Вызывает ModifierItems.Add(ModifierListviewItem(Item))
593     Если (Item->Class->ClassGeneratedBy)
595       Вызывает checkf(Item->Class->ClassGeneratedBy != nullptr, TEXT("Invalid ClassGeneratedBy value"))
596       Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(Item->Class->ClassGeneratedBy);
597       Вызывает Blueprint->OnCompiled().AddSP(this, &SAnimationModifiersTab::OnBlueprintCompiled)
598       Вызывает DelegateRegisteredBlueprints.Add(Blueprint)
603   Если (Skeleton)
605     Объявляет — TArray<FModifierListviewItem*> ModifiersToCheck;
606     Объявляет — TArray<FModifierListviewItem*> NextModifiersToCheck;
607     Вызывает ModifiersToCheck.Reserve(ModifierItems.Num())
612     Перебор — for (TSharedPtr<FModifierListviewItem>& Item : ModifierItems)
614       Вызывает ensure(!Item->OutOfDate)
615       Если (Item->Instance->HasLegacyPreviousAppliedModifierOnSkeleton())
617         Записывает в Item->OutOfDate значение !Item->Instance->IsLatestRevisionApplied(Skeleton)
619       Иначе
621         Вызывает ModifiersToCheck.Add(Item.Get())
625     Если (ModifiersToCheck.IsEmpty())
627       Завершает вызов без значения
630     Вызывает NextModifiersToCheck.Reserve(ModifiersToCheck.Num())
633     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
634     Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
636     Объявляет — FARFilter Filter;
637     Вызывает Filter.ClassPaths.Add(UAnimSequence::StaticClass()->GetClassPathName())
638     Записывает в Filter.TagsAndValues.Add(FName{"Skeleton"}) значение FAssetData(Skeleton).GetExportTextName()
640     Вызывает AssetRegistry.EnumerateAssets(Filter, [&](const FAssetData& Asset) { FString Tag = Asset.GetTagValueRef<FString>(UAnimationModifier::AnimationModifiersTag); // First mark all modifiers to check as out of date // Since modifiers omitted from the tag were not applied and thus out of date for (FModifierListviewItem* Item : ModifiersToCheck) { Item->OutOfDate = true; } // Enumerate the current asset's tag // To check the revision of each applied modifier // UpToDate modifiers will be add to NextModifiersToCheck to continue the search in next Asset NextModifiersToCheck.Empty(); FAnimationModifierHelpers::EnumerateAnimationModifierTags(Tag, [&](FStringView Name, FGuid Revision) { FName ModifierName {Name}; auto CompareModifierListViewItemName = [ModifierName](const FModifierListviewItem* Item) { return Item->Instance->GetFName() == ModifierName; }; if (FModifierListviewItem** PtrItem = ModifiersToCheck.FindByPredicate(CompareModifierListViewItemName)) { FModifierListviewItem* Item = *PtrItem; Item->OutOfDate = Item->Instance->GetLatestRevisionGuid() != Revision; if (!Item->OutOfDate) { NextModifiersToCheck.Add(Item); // Only need to continue check modifiers that is update to date } } return true; }); // Swap the double buffer Swap(ModifiersToCheck, NextModifiersToCheck); // Break if all modifiers are out of date return !ModifiersToCheck.IsEmpty(); })
```

<a id="sym-1003240"></a>

## SAnimationModifiersTab::RetrieveModifierData::__anon52ef07930602

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 640 · function

```
SAnimationModifiersTab::RetrieveModifierData::__anon52ef07930602(const FAssetData& Asset)
```

Лямбда AST · строки 640–675

```
640 Захват лямбды — [&]
641 Объявляет — FString Tag = Asset.GetTagValueRef<FString>(UAnimationModifier::AnimationModifiersTag);
645 Перебор — for (FModifierListviewItem* Item : ModifiersToCheck)
647   Записывает в Item->OutOfDate значение true
653 Вызывает NextModifiersToCheck.Empty()
654 Вызывает FAnimationModifierHelpers::EnumerateAnimationModifierTags(Tag, [&](FStringView Name, FGuid Revision) { FName ModifierName {Name}; auto CompareModifierListViewItemName = [ModifierName](const FModifierListviewItem* Item) { return Item->Instance->GetFName() == ModifierName; }; if (FModifierListviewItem** PtrItem = ModifiersToCheck.FindByPredicate(CompareModifierListViewItemName)) { FModifierListviewItem* Item = *PtrItem; Item->OutOfDate = Item->Instance->GetLatestRevisionGuid() != Revision; if (!Item->OutOfDate) { NextModifiersToCheck.Add(Item); // Only need to continue check modifiers that is update to date } } return true; })
671 Вызывает Swap(ModifiersToCheck, NextModifiersToCheck)
674 Возвращает !ModifiersToCheck.IsEmpty()
```

<a id="sym-1003241"></a>

## SAnimationModifiersTab::RetrieveModifierData::__anon52ef07930602::__anon52ef07930702

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 654 · function

```
SAnimationModifiersTab::RetrieveModifierData::__anon52ef07930602::__anon52ef07930702(FStringView Name, FGuid Revision)
```

Лямбда AST · строки 654–669

```
654 Захват лямбды — [&]
655 Объявляет — FName ModifierName {Name};
656 Объявляет — auto CompareModifierListViewItemName = [ModifierName](const FModifierListviewItem* Item) { return Item->Instance->GetFName() == ModifierName; };
659 Если (FModifierListviewItem** PtrItem = ModifiersToCheck.FindByPredicate(CompareModifierListViewItemName))
661   Объявляет — FModifierListviewItem* Item = *PtrItem;
662   Записывает в Item->OutOfDate значение Item->Instance->GetLatestRevisionGuid() != Revision
663   Если (!Item->OutOfDate)
665     Вызывает NextModifiersToCheck.Add(Item)
668 Возвращает true
```

<a id="sym-1003242"></a>

## SAnimationModifiersTab::RetrieveModifierData::__anon52ef07930602::__anon52ef07930702::__anon52ef07930802

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 656 · function

```
SAnimationModifiersTab::RetrieveModifierData::__anon52ef07930602::__anon52ef07930702::__anon52ef07930802(const FModifierListviewItem* Item)
```

Лямбда AST · строки 656–658

```
656 Захват лямбды — [ModifierName]
657 Возвращает Item->Instance->GetFName() == ModifierName
```

<a id="sym-1003243"></a>

## SAnimationModifiersTab::ResetModifierData

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.cpp, строка 680 · function

```
void SAnimationModifiersTab::ResetModifierData()
```

AST · строки 680–690

```
682 Объявляет — const int32 NumProcessors = (AssetUserData != nullptr) ? AssetUserData->GetAnimationModifierInstances().Num() : 0;
683 Вызывает DelegateRegisteredBlueprints.Empty(NumProcessors)
684 Вызывает ModifierItems.Empty(NumProcessors)
686 Перебор — for (UBlueprint* Blueprint : DelegateRegisteredBlueprints)
688   Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-1003244"></a>

## SAnimationModifiersTab::SLATE_BEGIN_ARGS

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 31 · function

```
SAnimationModifiersTab::SLATE_BEGIN_ARGS(SAnimationModifiersTab)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-1003245"></a>

## SAnimationModifiersTab::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 33 · prototype

```
SAnimationModifiersTab::SLATE_ARGUMENT(TWeakPtr<class FAssetEditorToolkit>,InHostingApp)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003246"></a>

## SAnimationModifiersTab::~SAnimationModifiersTab

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 37 · prototype

```
UE_API SAnimationModifiersTab::~SAnimationModifiersTab()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003212)

<a id="sym-1003247"></a>

## SAnimationModifiersTab::Construct

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 40 · prototype

```
UE_API void SAnimationModifiersTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003216)

Комментарий исходника

```
SWidget functions
```

<a id="sym-1003248"></a>

## SAnimationModifiersTab::Tick

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 43 · prototype

```
UE_API void SAnimationModifiersTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003213)

Комментарий исходника

```
Begin SCompoundWidget
```

<a id="sym-1003249"></a>

## SAnimationModifiersTab::PostUndo

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 47 · prototype

```
UE_API void SAnimationModifiersTab::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003214)

Комментарий исходника

```
Begin FEditorUndoClient
```

<a id="sym-1003250"></a>

## SAnimationModifiersTab::PostRedo

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 48 · prototype

```
UE_API void SAnimationModifiersTab::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003215)

<a id="sym-1003251"></a>

## SAnimationModifiersTab::OnModifierPicked

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 52 · prototype

```
UE_API void SAnimationModifiersTab::OnModifierPicked(UClass * PickedClass)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003219)

Комментарий исходника

```
Callback for when user has picked a modifier to add
```

<a id="sym-1003252"></a>

## SAnimationModifiersTab::CreateInstanceDetailsView

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 54 · prototype

```
UE_API void SAnimationModifiersTab::CreateInstanceDetailsView()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003221)

<a id="sym-1003253"></a>

## SAnimationModifiersTab::OnApplyAllModifiersClicked

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 57 · prototype

```
UE_API FReply SAnimationModifiersTab::OnApplyAllModifiersClicked()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003222)

Комментарий исходника

```
UI apply all modifiers button callback
```

<a id="sym-1003254"></a>

## SAnimationModifiersTab::OnApplyModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 60 · prototype

```
UE_API void SAnimationModifiersTab::OnApplyModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003223)

Комментарий исходника

```
Callbacks for available modifier actions
```

<a id="sym-1003255"></a>

## SAnimationModifiersTab::OnRevertModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 61 · prototype

```
UE_API void SAnimationModifiersTab::OnRevertModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003225)

<a id="sym-1003256"></a>

## SAnimationModifiersTab::OnCanRevertModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 62 · prototype

```
UE_API bool SAnimationModifiersTab::OnCanRevertModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003226)

<a id="sym-1003257"></a>

## SAnimationModifiersTab::OnRemoveModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 63 · prototype

```
UE_API void SAnimationModifiersTab::OnRemoveModifier(const TArray<TWeakObjectPtr<UAnimationModifier>> & Instances)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003230)

<a id="sym-1003258"></a>

## SAnimationModifiersTab::OnOpenModifier

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 64 · prototype

```
UE_API void SAnimationModifiersTab::OnOpenModifier(const TWeakObjectPtr<UAnimationModifier> & Instance)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003231)

<a id="sym-1003259"></a>

## SAnimationModifiersTab::OnMoveModifierUp

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 66 · prototype

```
UE_API void SAnimationModifiersTab::OnMoveModifierUp(const TWeakObjectPtr<UAnimationModifier> & Instance)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003232)

<a id="sym-1003260"></a>

## SAnimationModifiersTab::OnMoveModifierDown

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 67 · prototype

```
UE_API void SAnimationModifiersTab::OnMoveModifierDown(const TWeakObjectPtr<UAnimationModifier> & Instance)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003233)

<a id="sym-1003261"></a>

## SAnimationModifiersTab::Refresh

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 70 · prototype

```
UE_API void SAnimationModifiersTab::Refresh()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003234)

Комментарий исходника

```
Flags UI dirty and will refresh during the next Tick
```

<a id="sym-1003262"></a>

## SAnimationModifiersTab::OnBlueprintCompiled

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 73 · prototype

```
UE_API void SAnimationModifiersTab::OnBlueprintCompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003235)

Комментарий исходника

```
Callback for compiled blueprints, this ensures to refresh the UI
```

<a id="sym-1003263"></a>

## SAnimationModifiersTab::OnAssetOpened

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 75 · prototype

```
UE_API void SAnimationModifiersTab::OnAssetOpened(UObject * Object,IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003236)

Комментарий исходника

```
Callback to keep track of when an asset is opened, this is necessary for when an editor document tab is reused and this tab isn't recreated
```

<a id="sym-1003264"></a>

## SAnimationModifiersTab::ApplyModifiers

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 78 · prototype

```
UE_API void SAnimationModifiersTab::ApplyModifiers(const TArray<UAnimationModifier * > & Modifiers)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003237)

Комментарий исходника

```
Applying and reverting of modifiers
```

<a id="sym-1003265"></a>

## SAnimationModifiersTab::RevertModifiers

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 79 · prototype

```
UE_API void SAnimationModifiersTab::RevertModifiers(const TArray<UAnimationModifier * > & Modifiers)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003238)

<a id="sym-1003266"></a>

## SAnimationModifiersTab::RetrieveAnimationAsset

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 82 · prototype

```
UE_API void SAnimationModifiersTab::RetrieveAnimationAsset()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003220)

Комментарий исходника

```
Retrieves the currently opened animation asset type and modifier user data
```

<a id="sym-1003267"></a>

## SAnimationModifiersTab::FindAnimSequencesForSkeleton

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 85 · prototype

```
UE_API void SAnimationModifiersTab::FindAnimSequencesForSkeleton(TArray<UAnimSequence * > & ReferencedAnimSequences)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003224)

Комментарий исходника

```
Retrieves all animation sequences which are dependent on the current opened skeleton
```

<a id="sym-1003268"></a>

## SAnimationModifiersTab::RetrieveModifierData

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 105 · prototype

```
UE_API void SAnimationModifiersTab::RetrieveModifierData()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003239)

<a id="sym-1003269"></a>

## SAnimationModifiersTab::ResetModifierData

Source/Editor/AnimationModifiers/Private/SAnimationModifiersTab.h, строка 106 · prototype

```
UE_API void SAnimationModifiersTab::ResetModifierData()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003243)

<a id="sym-1003270"></a>

## SModifierItemRow::Construct

Source/Editor/AnimationModifiers/Private/SModifierItemRow.cpp, строка 24 · function

```
void SModifierItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const ModifierListviewItem & Item)
```

AST · строки 24–50

```
26 Вызывает STableRow<ModifierListviewItem>::ConstructInternal(STableRow::FArguments(), InOwnerTableView)
28 Записывает в OnOpenModifier значение InArgs._OnOpenModifier
29 Записывает в InternalItem значение Item
30 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 2.0f, 0.0f, 2.0f) [ SNew(SImage) .Image(InternalItem->OuterClass == USkeleton::StaticClass() ? FAppStyle::GetBrush("ClassIcon.Skeleton") : FAppStyle::GetBrush("ClassIcon.AnimSequence")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 3.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SModifierItemRow::GetInstanceText) .OnDoubleClicked(this, &SModifierItemRow::OnDoubleClicked) ] ]
```

<a id="sym-1003271"></a>

## SModifierItemRow::OnDoubleClicked

Source/Editor/AnimationModifiers/Private/SModifierItemRow.cpp, строка 52 · function

```
FReply SModifierItemRow::OnDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 52–56

```
54 Вызывает OnOpenModifier.ExecuteIfBound(InternalItem->Instance)
55 Возвращает FReply::Handled()
```

<a id="sym-1003272"></a>

## SModifierItemRow::GetInstanceText

Source/Editor/AnimationModifiers/Private/SModifierItemRow.cpp, строка 58 · function

```
FText SModifierItemRow::GetInstanceText() const
```

AST · строки 58–71

```
60 Объявляет — FString LabelString = InternalItem->Class->GetName();
61 Объявляет — static const FString Postfix("_C");
63 Вызывает LabelString.RemoveFromEnd(Postfix)
65 Если (InternalItem->OutOfDate)
67   Вызывает LabelString.Append(" (Out of Date)")
70 Возвращает FText::FromString(LabelString)
```

<a id="sym-1003273"></a>

## SModifierItemRow::SLATE_BEGIN_ARGS

Source/Editor/AnimationModifiers/Private/SModifierItemRow.h, строка 21 · function

```
SModifierItemRow::SLATE_BEGIN_ARGS(SModifierItemRow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1003274"></a>

## SModifierItemRow::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SModifierItemRow.h, строка 22 · prototype

```
SModifierItemRow::SLATE_ARGUMENT(FOnSingleModifier,OnOpenModifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003275"></a>

## SModifierItemRow::SLATE_END_ARGS

Source/Editor/AnimationModifiers/Private/SModifierItemRow.h, строка 23 · prototype

```
SModifierItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1003276"></a>

## SModifierItemRow::OnDoubleClicked

Source/Editor/AnimationModifiers/Private/SModifierItemRow.h, строка 26 · prototype

```
FReply SModifierItemRow::OnDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003271)

<a id="sym-1003277"></a>

## SModifierItemRow::GetInstanceText

Source/Editor/AnimationModifiers/Private/SModifierItemRow.h, строка 29 · prototype

```
FText SModifierItemRow::GetInstanceText() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003272)

<a id="sym-1003278"></a>

## SModifierListView::Construct

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 26 · function

```
void SModifierListView::Construct(const FArguments & InArgs)
```

AST · строки 26–51

```
28 Вызывает SAssignNew(Listview, SListView<ModifierListviewItem>) .ListItemsSource(InArgs._Items) .OnGenerateRow(this, &SModifierListView::OnGenerateWidgetForList) .OnSelectionChanged(this, &SModifierListView::OnSelectionChanged) .OnContextMenuOpening(this, &SModifierListView::OnContextMenuOpening)
34 Записывает в ListviewItems значение InArgs._Items
36 Записывает в InstanceDetailsView значение InArgs._InstanceDetailsView
38 Записывает в OnApplyModifierDelegate значение InArgs._OnApplyModifier
39 Записывает в OnRevertModifierDelegate значение InArgs._OnRevertModifier
40 Записывает в OnCanRevertModifierDelegate значение InArgs._OnCanRevertModifier
41 Записывает в OnOpenModifierDelegate значение InArgs._OnOpenModifier
42 Записывает в OnRemoveModifierDelegate значение InArgs._OnRemoveModifier
43 Записывает в OnMoveUpModifierDelegate значение InArgs._OnMoveUpModifier
44 Записывает в OnMoveDownModifierDelegate значение InArgs._OnMoveDownModifier
45 Записывает в OnSelectedModifierChangedDelegate значение InArgs._OnSelectedModifierChanged
47 Операция — this->ChildSlot [ Listview->AsShared() ]
```

<a id="sym-1003279"></a>

## SModifierListView::OnGenerateWidgetForList

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 53 · function

```
TSharedRef<ITableRow> SModifierListView::OnGenerateWidgetForList(ModifierListviewItem Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 53–56

```
55 Возвращает SNew(SModifierItemRow, OwnerTable, Item).OnOpenModifier(OnOpenModifierDelegate)
```

<a id="sym-1003280"></a>

## SModifierListView::OnSelectionChanged

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 58 · function

```
void SModifierListView::OnSelectionChanged(ModifierListviewItem SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 58–77

```
60 Объявляет — UObject* SelectedObject = nullptr;
61 Объявляет — TWeakObjectPtr<UAnimationModifier> SelectedModifierInstance = nullptr;
64 Если (SelectedItem.IsValid())
66   Записывает в SelectedObject значение SelectedItem->Instance.Get()
67   Записывает в SelectedModifierInstance значение SelectedItem->Instance
71 Если (InstanceDetailsView.IsValid())
73   Вызывает InstanceDetailsView->SetObject(SelectedObject)
76 Вызывает OnSelectedModifierChangedDelegate.ExecuteIfBound(SelectedModifierInstance)
```

<a id="sym-1003281"></a>

## SModifierListView::OnApplyModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 79 · function

```
void SModifierListView::OnApplyModifier()
```

AST · строки 79–86

```
81 Если (OnApplyModifierDelegate.IsBound() && Listview->GetNumItemsSelected())
83   Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances = GetSelectedModifierInstances();
84   Вызывает OnApplyModifierDelegate.Execute(Instances)
```

<a id="sym-1003282"></a>

## SModifierListView::OnRemoveModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 88 · function

```
void SModifierListView::OnRemoveModifier()
```

AST · строки 88–95

```
90 Если (OnRemoveModifierDelegate.IsBound() && Listview->GetNumItemsSelected())
92   Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances = GetSelectedModifierInstances();
93   Вызывает OnRemoveModifierDelegate.Execute(Instances)
```

<a id="sym-1003283"></a>

## SModifierListView::OnOpenModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 97 · function

```
void SModifierListView::OnOpenModifier()
```

AST · строки 97–104

```
99 Если (OnOpenModifierDelegate.IsBound() && ( Listview->GetNumItemsSelected() == 1))
101   Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances = GetSelectedModifierInstances();
102   Вызывает OnOpenModifierDelegate.Execute(Instances[0])
```

<a id="sym-1003284"></a>

## SModifierListView::OnRevertModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 106 · function

```
void SModifierListView::OnRevertModifier()
```

AST · строки 106–113

```
108 Если (OnRevertModifierDelegate.IsBound() && Listview->GetNumItemsSelected())
110   Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances = GetSelectedModifierInstances();
111   Вызывает OnRevertModifierDelegate.Execute(Instances)
```

<a id="sym-1003285"></a>

## SModifierListView::OnCanRevertModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 115 · function

```
bool SModifierListView::OnCanRevertModifier()
```

AST · строки 115–124

```
117 Если (OnCanRevertModifierDelegate.IsBound() && Listview->GetNumItemsSelected())
119   Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances = GetSelectedModifierInstances();
120   Возвращает OnCanRevertModifierDelegate.Execute(Instances)
123 Возвращает false
```

<a id="sym-1003286"></a>

## SModifierListView::OnMoveUpModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 126 · function

```
void SModifierListView::OnMoveUpModifier()
```

AST · строки 126–133

```
128 Если (OnOpenModifierDelegate.IsBound() && (Listview->GetNumItemsSelected() == 1))
130   Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances = GetSelectedModifierInstances();
131   Вызывает OnMoveUpModifierDelegate.Execute(Instances[0])
```

<a id="sym-1003287"></a>

## SModifierListView::OnMoveDownModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 135 · function

```
void SModifierListView::OnMoveDownModifier()
```

AST · строки 135–142

```
137 Если (OnOpenModifierDelegate.IsBound() && (Listview->GetNumItemsSelected() == 1))
139   Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances = GetSelectedModifierInstances();
140   Вызывает OnMoveDownModifierDelegate.Execute(Instances[0])
```

<a id="sym-1003288"></a>

## SModifierListView::GetSelectedModifierInstances

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 144 · function

```
const TArray<TWeakObjectPtr<UAnimationModifier>> SModifierListView::GetSelectedModifierInstances()
```

AST · строки 144–156

```
146 Объявляет — TArray<ModifierListviewItem> Items;
147 Вызывает Listview->GetSelectedItems(Items)
149 Объявляет — TArray<TWeakObjectPtr<UAnimationModifier>> Instances;
150 Перебор — for (ModifierListviewItem& SelectedItem : Items)
152   Вызывает Instances.Add(SelectedItem->Instance)
155 Возвращает Instances
```

<a id="sym-1003289"></a>

## SModifierListView::Refresh

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 158 · function

```
void SModifierListView::Refresh()
```

Передаёт управление Listview->RebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает Listview->RebuildList()
```

<a id="sym-1003290"></a>

## SModifierListView::OnContextMenuOpening

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 163 · function

```
TSharedPtr<SWidget> SModifierListView::OnContextMenuOpening()
```

AST · строки 163–223

```
165 Объявляет — const int32 NumItems = Listview->GetNumItemsSelected();
166 Если (NumItems >= 1)
168   Объявляет — const bool bCloseAfterSelection = true;
170   Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, TSharedPtr<FUICommandList>());
172   Вызывает MenuBuilder.BeginSection(NAME_None)
174   Если (Listview->GetNumItemsSelected() == 1 && OnOpenModifierDelegate.IsBound())
176     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OpenModifierLabel", "Open Blueprint"), LOCTEXT("OpenModifierToolTip", "Open selected Modifier Blueprint"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint"), FUIAction(FExecuteAction::CreateSP(this, &SModifierListView::OnOpenModifier)))
179   Объявляет — const FText ApplyLabel = FText::FormatOrdered(LOCTEXT("ApplyModifierLabel", "Apply {0}|plural(one=Modifier,other=Modifiers)"), NumItems);
180   Объявляет — const FText ApplyTooltip = FText::FormatOrdered(LOCTEXT("ApplyModifierToolTip", "Apply selected {0}|plural(one=Modifier,other=Modifiers)"), NumItems);
181   Если (OnApplyModifierDelegate.IsBound())
183     Вызывает MenuBuilder.AddMenuEntry(ApplyLabel, ApplyTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Redo"), FUIAction(FExecuteAction::CreateSP(this, &SModifierListView::OnApplyModifier)))
186   Объявляет — const FText RevertLabel = FText::FormatOrdered(LOCTEXT("ApplyRevertLabel", "Revert {0}|plural(one=Modifier,other=Modifiers)"), NumItems);
187   Объявляет — const FText RevertTooltip = FText::FormatOrdered(LOCTEXT("ApplyRevertToolTip", "Revert selected {0}|plural(one=Modifier,other=Modifiers)"), NumItems);
188   Если (OnRevertModifierDelegate.IsBound())
190     Вызывает MenuBuilder.AddMenuEntry(RevertLabel, RevertTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Undo"), FUIAction(FExecuteAction::CreateSP(this, &SModifierListView::OnRevertModifier), FCanExecuteAction::CreateSP(this, &SModifierListView::OnCanRevertModifier)))
193   Объявляет — const FText RemoveLabel = FText::FormatOrdered(LOCTEXT("RemoveModifierLabel", "Remove {0}|plural(one=Modifier,other=Modifiers)"), NumItems);
194   Объявляет — const FText RemoveTooltip = FText::FormatOrdered(LOCTEXT("RemoveModifierToolTip", "Remove selected {0}|plural(one=Modifier,other=Modifiers)"), NumItems);
195   Если (OnRemoveModifierDelegate.IsBound())
197     Вызывает MenuBuilder.AddMenuEntry(RemoveLabel, RemoveTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SModifierListView::OnRemoveModifier)))
200   Вызывает MenuBuilder.EndSection()
202   Если (Listview->GetNumItemsSelected() == 1)
204     Вызывает MenuBuilder.BeginSection(NAME_None)
206     Если (OnMoveUpModifierDelegate.IsBound())
208       Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MoveUpModifierLabel", "Move Up"), LOCTEXT("MoveUpModifierToolTip", "Move selected Modifier Up in list"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SModifierListView::OnMoveUpModifier), FCanExecuteAction::CreateSP(this, &SModifierListView::CanMoveSelectedItemUp)))
211     Если (OnMoveDownModifierDelegate.IsBound())
213       Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MoveDownModifierLabel", "Move Down"), LOCTEXT("MoveDownModifierToolTip", "Move selected Modifier Down in list"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SModifierListView::OnMoveDownModifier), FCanExecuteAction::CreateSP(this, &SModifierListView::CanMoveSelectedItemDown)))
216     Вызывает MenuBuilder.EndSection()
219   Возвращает MenuBuilder.MakeWidget()
222 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1003291"></a>

## SModifierListView::CanMoveSelectedItemUp

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 225 · function

```
bool SModifierListView::CanMoveSelectedItemUp()
```

AST · строки 225–236

```
227 Объявляет — bool bCanMove = false;
228 Если (Listview->GetNumItemsSelected() == 1)
230   Объявляет — TArray<ModifierListviewItem> Items;
231   Вызывает Listview->GetSelectedItems(Items)
232   Записывает в bCanMove значение (Items[0]->Index > 0)
235 Возвращает bCanMove
```

<a id="sym-1003292"></a>

## SModifierListView::CanMoveSelectedItemDown

Source/Editor/AnimationModifiers/Private/SModifierListview.cpp, строка 238 · function

```
bool SModifierListView::CanMoveSelectedItemDown()
```

AST · строки 238–249

```
240 Объявляет — bool bCanMove = false;
241 Если (Listview->GetNumItemsSelected() == 1)
243   Объявляет — TArray<ModifierListviewItem> Items;
244   Вызывает Listview->GetSelectedItems(Items)
245   Записывает в bCanMove значение (Items[0]->Index < (ListviewItems->Num() - 1))
248 Возвращает bCanMove
```

<a id="sym-1003293"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnModifierArray,const TArray<TWeakObjectPtr<UAnimationModifier>> &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModifierArray,const TArray<TWeakObjectPtr<UAnimationModifier>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1003294"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 32 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanModifierArray,const TArray<TWeakObjectPtr<UAnimationModifier>> &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanModifierArray,const TArray<TWeakObjectPtr<UAnimationModifier>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1003295"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 33 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSingleModifier,const TWeakObjectPtr<UAnimationModifier> &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSingleModifier,const TWeakObjectPtr<UAnimationModifier> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1003296"></a>

## SModifierListView::SLATE_BEGIN_ARGS

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 49 · function

```
SModifierListView::SLATE_BEGIN_ARGS(SModifierListView)
```

AST · строки 49–50

```
50 Инициализирует — : _Items(nullptr)
50 Пустое тело функции.
```

<a id="sym-1003297"></a>

## SModifierListView::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 51 · prototype

```
SModifierListView::SLATE_ARGUMENT(TArray<ModifierListviewItem> *,Items)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003298"></a>

## SModifierListView::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 54 · prototype

```
SModifierListView::SLATE_ARGUMENT(FOnCanModifierArray,OnCanRevertModifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003299"></a>

## SModifierListView::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 56 · prototype

```
SModifierListView::SLATE_ARGUMENT(FOnModifierArray,OnRemoveModifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003300"></a>

## SModifierListView::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 57 · prototype

```
SModifierListView::SLATE_ARGUMENT(FOnSingleModifier,OnOpenModifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003301"></a>

## SModifierListView::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 58 · prototype

```
SModifierListView::SLATE_ARGUMENT(FOnSingleModifier,OnMoveUpModifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003302"></a>

## SModifierListView::SLATE_ARGUMENT

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 59 · prototype

```
SModifierListView::SLATE_ARGUMENT(FOnSingleModifier,OnMoveDownModifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003303"></a>

## SModifierListView::SLATE_EVENT

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 60 · prototype

```
SModifierListView::SLATE_EVENT(FOnSingleModifier,OnSelectedModifierChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1003304"></a>

## SModifierListView::SLATE_END_ARGS

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 61 · prototype

```
SModifierListView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1003305"></a>

## SModifierListView::OnGenerateWidgetForList

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 65 · prototype

```
TSharedRef<ITableRow> SModifierListView::OnGenerateWidgetForList(ModifierListviewItem Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003279)

<a id="sym-1003306"></a>

## SModifierListView::OnSelectionChanged

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 66 · prototype

```
void SModifierListView::OnSelectionChanged(ModifierListviewItem SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003280)

<a id="sym-1003307"></a>

## SModifierListView::OnApplyModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 69 · prototype

```
void SModifierListView::OnApplyModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003281)

Комментарий исходника

```
Context menu callbacks for modifier actions
```

<a id="sym-1003308"></a>

## SModifierListView::OnRemoveModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 70 · prototype

```
void SModifierListView::OnRemoveModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003282)

<a id="sym-1003309"></a>

## SModifierListView::OnOpenModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 71 · prototype

```
void SModifierListView::OnOpenModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003283)

<a id="sym-1003310"></a>

## SModifierListView::OnRevertModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 72 · prototype

```
void SModifierListView::OnRevertModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003284)

<a id="sym-1003311"></a>

## SModifierListView::OnCanRevertModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 73 · prototype

```
bool SModifierListView::OnCanRevertModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003285)

<a id="sym-1003312"></a>

## SModifierListView::OnMoveUpModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 74 · prototype

```
void SModifierListView::OnMoveUpModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003286)

<a id="sym-1003313"></a>

## SModifierListView::OnMoveDownModifier

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 75 · prototype

```
void SModifierListView::OnMoveDownModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003287)

<a id="sym-1003314"></a>

## SModifierListView::GetSelectedModifierInstances

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 78 · prototype

```
const TArray<TWeakObjectPtr<UAnimationModifier>> SModifierListView::GetSelectedModifierInstances()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003288)

Комментарий исходника

```
Retrieve currently select Modifier instances
```

<a id="sym-1003315"></a>

## SModifierListView::Refresh

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 81 · prototype

```
void SModifierListView::Refresh()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003289)

Комментарий исходника

```
Refreshes the listview panel
```

<a id="sym-1003316"></a>

## SModifierListView::OnContextMenuOpening

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 84 · prototype

```
TSharedPtr<SWidget> SModifierListView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003290)

Комментарий исходника

```
Generate the context menu widget when requested
```

<a id="sym-1003317"></a>

## SModifierListView::CanMoveSelectedItemUp

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 103 · prototype

```
bool SModifierListView::CanMoveSelectedItemUp()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003291)

Комментарий исходника

```
Check whether or not selected modifier can moved in either direction
```

<a id="sym-1003318"></a>

## SModifierListView::CanMoveSelectedItemDown

Source/Editor/AnimationModifiers/Private/SModifierListview.h, строка 104 · prototype

```
bool SModifierListView::CanMoveSelectedItemDown()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003292)

<a id="sym-1003319"></a>

## UAnimationModifier::UAnimationModifier

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 40 · prototype

```
UE_API UAnimationModifier::UAnimationModifier()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003050)

<a id="sym-1003320"></a>

## UAnimationModifier::ApplyToAnimationSequence

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 43 · prototype

```
UE_API void UAnimationModifier::ApplyToAnimationSequence(UAnimSequence * AnimSequence) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003051)

Комментарий исходника

```
Applying and reverting the modifier for the given Animation Sequence
```

<a id="sym-1003321"></a>

## UAnimationModifier::RevertFromAnimationSequence

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 44 · prototype

```
UE_API void UAnimationModifier::RevertFromAnimationSequence(UAnimSequence * AnimSequence) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003053)

<a id="sym-1003322"></a>

## UAnimationModifier::OnApply

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 48 · prototype

```
UE_API void UAnimationModifier::OnApply(UAnimSequence * AnimationSequence)
```

Явное объявление · строки 48–48

```
48 Событие UAnimationModifier::OnApply допускает переопределение в Blueprint. Нативная точка реализации — OnApply_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1004.md#sym-1003323)

<a id="sym-1003323"></a>

## UAnimationModifier::OnApply_Implementation

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 49 · function

```
void UAnimationModifier::OnApply_Implementation(UAnimSequence * AnimationSequence)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1003324"></a>

## UAnimationModifier::OnRevert

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 52 · prototype

```
UE_API void UAnimationModifier::OnRevert(UAnimSequence * AnimationSequence)
```

Явное объявление · строки 52–52

```
52 Событие UAnimationModifier::OnRevert допускает переопределение в Blueprint. Нативная точка реализации — OnRevert_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1004.md#sym-1003325)

<a id="sym-1003325"></a>

## UAnimationModifier::OnRevert_Implementation

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 53 · function

```
void UAnimationModifier::OnRevert_Implementation(UAnimSequence * AnimationSequence)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1003326"></a>

## UAnimationModifier::CanRevert

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 56 · prototype

```
UE_API bool UAnimationModifier::CanRevert(IInterface_AssetUserData * AssetUserDataInterface) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003054)

Комментарий исходника

```
Returns whether or not this modifier can be reverted, which means it will have to been applied to the given AnimationSequence
```

<a id="sym-1003327"></a>

## UAnimationModifier::IsLatestRevisionApplied

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 59 · prototype

```
UE_API bool UAnimationModifier::IsLatestRevisionApplied(IInterface_AssetUserData * AssetUserDataInterface) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003058)

Комментарий исходника

```
Whether or not the latest compiled version of the blueprint is applied for this instance
```

<a id="sym-1003328"></a>

## UAnimationModifier::GetLatestRevisionGuid

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 62 · prototype

```
UE_API FGuid UAnimationModifier::GetLatestRevisionGuid() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003060)

Комментарий исходника

```
! @brief Get the latest revision GUID of this modifier class
```

<a id="sym-1003329"></a>

## UAnimationModifier::GetAssetRegistryTagsForAppliedModifiersFromSkeleton

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 66 · prototype

```
UE_API void UAnimationModifier::GetAssetRegistryTagsForAppliedModifiersFromSkeleton(FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003061)

Комментарий исходника

```
! @brief Get Asset Registry tags for applied modifiers from _skeleton_
! @param[out] OutTags AnimationModifiers = %PATH%=%REVISION%;...
```

<a id="sym-1003330"></a>

## UAnimationModifier::HasLegacyPreviousAppliedModifierOnSkeleton

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 73 · function

```
bool UAnimationModifier::HasLegacyPreviousAppliedModifierOnSkeleton() const
```

AST · строки 73–73

```
73 Возвращает GetLegacyPreviouslyAppliedModifierForModifierOnSkeleton() != nullptr
```

<a id="sym-1003331"></a>

## UAnimationModifier::RemoveLegacyPreviousAppliedModifierOnSkeleton

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 75 · prototype

```
UE_API void UAnimationModifier::RemoveLegacyPreviousAppliedModifierOnSkeleton(USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003062)

Комментарий исходника

```
! @brief Mark this modifier on skeleton as reverted (affect CanRevert, IsLatestRevisionApplied)
```

<a id="sym-1003332"></a>

## UAnimationModifier::PostInitProperties

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 78 · prototype

```
UE_API void UAnimationModifier::PostInitProperties()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003063)

Комментарий исходника

```
Begin UObject Overrides
```

<a id="sym-1003333"></a>

## UAnimationModifier::Serialize

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 79 · prototype

```
UE_API void UAnimationModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003064)

<a id="sym-1003334"></a>

## UAnimationModifier::PostLoad

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 80 · prototype

```
UE_API void UAnimationModifier::PostLoad()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003065)

<a id="sym-1003335"></a>

## UAnimationModifier::GetAnimationSequence

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 89 · prototype

```
UE_API const UAnimSequence * UAnimationModifier::GetAnimationSequence()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003075)

Комментарий исходника

```
Derived class accessors to skeleton and anim sequence
```

<a id="sym-1003336"></a>

## UAnimationModifier::GetSkeleton

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 90 · prototype

```
UE_API const USkeleton * UAnimationModifier::GetSkeleton()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003066)

<a id="sym-1003337"></a>

## UAnimationModifier::GetNativeClassRevision

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 93 · prototype

```
UE_API int32 UAnimationModifier::GetNativeClassRevision() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003074)

Комментарий исходника

```
Used for natively updating the revision GUID, fairly basic and relies on config files currently
```

<a id="sym-1003338"></a>

## UAnimationModifier::UpdateCompressedAnimationData

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 96 · prototype

```
UE_API void UAnimationModifier::UpdateCompressedAnimationData()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003052)

Комментарий исходника

```
Checks if the animation data has to be re-baked / compressed and does so
```

<a id="sym-1003339"></a>

## UAnimationModifier::UpdateRevisionGuid

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 99 · prototype

```
UE_API void UAnimationModifier::UpdateRevisionGuid(UClass * ModifierClass)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003067)

Комментарий исходника

```
Updating of blueprint and native GUIDs
```

<a id="sym-1003340"></a>

## UAnimationModifier::UpdateNativeRevisionGuid

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 100 · prototype

```
UE_API void UAnimationModifier::UpdateNativeRevisionGuid()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003068)

<a id="sym-1003341"></a>

## UAnimationModifier::ExecuteOnRevert

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 102 · prototype

```
UE_API void UAnimationModifier::ExecuteOnRevert(UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003069)

<a id="sym-1003342"></a>

## UAnimationModifier::ExecuteOnApply

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 103 · prototype

```
UE_API void UAnimationModifier::ExecuteOnApply(UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003070)

<a id="sym-1003343"></a>

## UAnimationModifier::ApplyToAll

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 106 · prototype

```
UE_API void UAnimationModifier::ApplyToAll(TSubclassOf<UAnimationModifier> ModifierSubClass,bool bForceApply=true)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003071)

Комментарий исходника

```
Applies all instances of the provided Modifier class to its outer Animation Sequence
```

<a id="sym-1003344"></a>

## UAnimationModifier::LoadModifierReferencers

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 107 · prototype

```
UE_API void UAnimationModifier::LoadModifierReferencers(TSubclassOf<UAnimationModifier> ModifierSubClass)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003072)

<a id="sym-1003345"></a>

## UAnimationModifier::GetAppliedModifier

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 114 · prototype

```
UE_API UAnimationModifier * UAnimationModifier::GetAppliedModifier(IInterface_AssetUserData * AssetUserDataInterface) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003055)

Комментарий исходника

```
! @brief Try get the applied modifier instance (associated with this modifier) on the animation sequence, null if not applied on the sequence
```

<a id="sym-1003346"></a>

## UAnimationModifier::SetAppliedModifier

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 117 · prototype

```
UE_API void UAnimationModifier::SetAppliedModifier(TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface,UAnimationModifier * AppliedModifier) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003057)

Комментарий исходника

```
! @brief Set the applied modifier instance on the Animation Sequence
```

<a id="sym-1003347"></a>

## UAnimationModifier::FindAndRemoveAppliedModifier

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 120 · prototype

```
UE_API UAnimationModifier * UAnimationModifier::FindAndRemoveAppliedModifier(TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003056)

Комментарий исходника

```
! @brief Remove the applied modifier instance (associated with this modifier) from the Animation Sequence
! @return The modifier instance removed
```

<a id="sym-1003348"></a>

## UAnimationModifier::GetLegacyPreviouslyAppliedModifierForModifierOnSkeleton

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 124 · prototype

```
UE_API UAnimationModifier * UAnimationModifier::GetLegacyPreviouslyAppliedModifierForModifierOnSkeleton() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003059)

Комментарий исходника

```
! @brief Get the applied modifier instance for modifier on skeleton read from _legacy_ version
! @note This function is only intended for backward compatibility with existing asset
!	@return PreviouslyAppliedModifier_DEPRECATED on Modifier on Skeleton, _before_ upgrade
```

<a id="sym-1003349"></a>

## UE::Anim::FApplyModifiersScope::FApplyModifiersScope

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 179 · prototype

```
UE::Anim::FApplyModifiersScope::FApplyModifiersScope(const FApplyModifiersScope &)
```

Явное объявление · строки 179–179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1003350"></a>

## UE::Anim::FApplyModifiersScope::FApplyModifiersScope

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 180 · function

```
UE::Anim::FApplyModifiersScope::FApplyModifiersScope(ESuppressionMode Mode=NoChange)
```

Передаёт управление Open с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Open(Mode)
```

<a id="sym-1003351"></a>

## UE::Anim::FApplyModifiersScope::~FApplyModifiersScope

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 185 · function

```
UE::Anim::FApplyModifiersScope::~FApplyModifiersScope()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Close()
```

<a id="sym-1003352"></a>

## UE::Anim::FApplyModifiersScope::IsScopePending

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 190 · function

```
bool UE::Anim::FApplyModifiersScope::IsScopePending()
```

AST · строки 190–190

```
190 Возвращает !ScopeModeStack.IsEmpty()
```

<a id="sym-1003353"></a>

## UE::Anim::FApplyModifiersScope::HandleError

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 193 · prototype

```
UE_API void UE::Anim::FApplyModifiersScope::HandleError(const UAnimationModifier * Modifier,const FText & Message,const FText & Title)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003079)

Комментарий исходника

```
Determine how to handle an Animation Modifier error, and execute accordingly
```

<a id="sym-1003354"></a>

## UE::Anim::FApplyModifiersScope::HandleWarning

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 196 · prototype

```
UE_API bool UE::Anim::FApplyModifiersScope::HandleWarning(const UAnimationModifier * Modifier,const FText & Message,const FText & Title)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003080)

Комментарий исходника

```
Determine how to handle an Animation Modifier warning, and execute accordingly. Returns whether or not the warning was handled (true) or warrants reverting the applied Animation Modifier (false)
```

<a id="sym-1003355"></a>

## UE::Anim::FApplyModifiersScope::Open

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 200 · prototype

```
UE_API ESuppressionMode UE::Anim::FApplyModifiersScope::Open(ESuppressionMode Mode=NoChange)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003077)

Комментарий исходника

```
Open a scope to control error handling when batch applying animation modifiers
```

<a id="sym-1003356"></a>

## UE::Anim::FApplyModifiersScope::Close

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 202 · prototype

```
UE_API void UE::Anim::FApplyModifiersScope::Close()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003078)

Комментарий исходника

```
Close the most recent scope
```

<a id="sym-1003357"></a>

## UE::Anim::FApplyModifiersScope::CurrentMode

Source/Editor/AnimationModifiers/Public/AnimationModifier.h, строка 204 · prototype

```
UE_API ESuppressionMode UE::Anim::FApplyModifiersScope::CurrentMode()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003076)

<a id="sym-1003358"></a>

## UAnimationModifiersAssetUserData::UAnimationModifiersAssetUserData

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 33 · prototype

```
UE_API UAnimationModifiersAssetUserData::UAnimationModifiersAssetUserData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003096)

<a id="sym-1003359"></a>

## UAnimationModifiersAssetUserData::GetAnimationModifierInstances

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 34 · prototype

```
UE_API const TArray<UAnimationModifier * > & UAnimationModifiersAssetUserData::GetAnimationModifierInstances() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003099)

<a id="sym-1003360"></a>

## UAnimationModifiersAssetUserData::AddAnimationModifierOfClass

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 37 · prototype

```
UE_API bool UAnimationModifiersAssetUserData::AddAnimationModifierOfClass(UAnimSequenceBase * AnimationSequenceBase,TSubclassOf<UAnimationModifier> InModifierClass)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003100)

<a id="sym-1003361"></a>

## UAnimationModifiersAssetUserData::PostLoad

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 40 · prototype

```
UE_API void UAnimationModifiersAssetUserData::PostLoad()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003105)

Комментарий исходника

```
Begin UAssetUserData overrides
```

<a id="sym-1003362"></a>

## UAnimationModifiersAssetUserData::PostEditChangeProperty

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 41 · prototype

```
UE_API void UAnimationModifiersAssetUserData::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003102)

<a id="sym-1003363"></a>

## UAnimationModifiersAssetUserData::Serialize

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 42 · prototype

```
UE_API void UAnimationModifiersAssetUserData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003104)

<a id="sym-1003364"></a>

## UAnimationModifiersAssetUserData::PostEditChangeOwner

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 44 · prototype

```
UE_API void UAnimationModifiersAssetUserData::PostEditChangeOwner(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003103)

<a id="sym-1003365"></a>

## UAnimationModifiersAssetUserData::AddAnimationModifier

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 48 · prototype

```
UE_API void UAnimationModifiersAssetUserData::AddAnimationModifier(UAnimationModifier * Instance)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003097)

<a id="sym-1003366"></a>

## UAnimationModifiersAssetUserData::RemoveAnimationModifierInstance

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 49 · prototype

```
UE_API void UAnimationModifiersAssetUserData::RemoveAnimationModifierInstance(UAnimationModifier * Instance)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003098)

<a id="sym-1003367"></a>

## UAnimationModifiersAssetUserData::ChangeAnimationModifierIndex

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 50 · prototype

```
UE_API void UAnimationModifiersAssetUserData::ChangeAnimationModifierIndex(UAnimationModifier * Instance,int32 Direction)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003101)

<a id="sym-1003368"></a>

## UAnimationModifiersAssetUserData::RemoveInvalidModifiers

Source/Editor/AnimationModifiers/Public/AnimationModifiersAssetUserData.h, строка 52 · prototype

```
UE_API void UAnimationModifiersAssetUserData::RemoveInvalidModifiers()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003106)

<a id="sym-1003369"></a>

## IAnimationModifiersModule::ShowAddAnimationModifierWindow

Source/Editor/AnimationModifiers/Public/IAnimationModifiersModule.h, строка 14 · prototype

```
void IAnimationModifiersModule::ShowAddAnimationModifierWindow(const TArray<UAnimSequence * > & InSequences)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1003370"></a>

## IAnimationModifiersModule::ShowRemoveAnimationModifierWindow

Source/Editor/AnimationModifiers/Public/IAnimationModifiersModule.h, строка 17 · prototype

```
void IAnimationModifiersModule::ShowRemoveAnimationModifierWindow(const TArray<UAnimSequence * > & InSequences)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1003371"></a>

## IAnimationModifiersModule::ApplyAnimationModifiers

Source/Editor/AnimationModifiers/Public/IAnimationModifiersModule.h, строка 20 · prototype

```
void IAnimationModifiersModule::ApplyAnimationModifiers(const TArray<UAnimSequence * > & InSequences,bool bForceApply=true)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1003372"></a>

## IMPLEMENT_MODULE

Source/Editor/AnimationSettings/Private/AnimationSettingsModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FAnimationSettingsModule,AnimationSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1003373"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/AnimationSettings/Private/AnimationSettingsModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimationSettings)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1003374"></a>

## FAnimationSettingsModule::OnAssetRenamed

Source/Editor/AnimationSettings/Private/AnimationSettingsModule.cpp, строка 20 · function

```
void FAnimationSettingsModule::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

AST · строки 20–75

```
22 Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InAssetData.GetAsset()))
24   Если (UAnimationSettings* Settings = UAnimationSettings::Get())
26     Объявляет — TArray<int32> Indices;
27     Цикл — for (int32 Index = 0; Index < Settings->UserDefinedStructAttributes.Num(); Index++)
29       Объявляет — const TSoftObjectPtr<UUserDefinedStruct>& StructPtr = Settings->UserDefinedStructAttributes[Index];
30       Объявляет — UUserDefinedStruct* Struct = StructPtr.Get();
31       Если (Struct == UserDefinedStruct)
33         Вызывает Indices.Add(Index)
37     Если (Indices.Num() > 0)
39       Перебор — for (int32 Index : Indices)
41         Записывает в Settings->UserDefinedStructAttributes[Index] значение UserDefinedStruct
45       Объявляет — FString RelativePath;
46       Объявляет — bool bIsSourceControlled = false;
47       Объявляет — bool bIsNewFile = false;
49       Вызывает check(Settings->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
52       Записывает в RelativePath значение Settings->GetDefaultConfigFilename()
53       Записывает в bIsSourceControlled значение true
54       Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(RelativePath);
56       Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*FullPath))
58         Записывает в bIsNewFile значение true
61       Если (!bIsSourceControlled || !SettingsHelpers::CheckOutOrAddFile(FullPath))
63         Вызывает SettingsHelpers::MakeWritable(FullPath)
66       Вызывает Settings->TryUpdateDefaultConfigFile()
68       Если (bIsNewFile && bIsSourceControlled)
70         Вызывает SettingsHelpers::CheckOutOrAddFile(FullPath)
```

<a id="sym-1003375"></a>

## FAnimationSettingsModule::StartupModule

Source/Editor/AnimationSettings/Private/AnimationSettingsModule.cpp, строка 77 · function

```
void FAnimationSettingsModule::StartupModule()
```

AST · строки 77–82

```
79 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
81 Записывает в OnAssetRenamedHandle значение AssetRegistryModule.Get().OnAssetRenamed().AddStatic(&FAnimationSettingsModule::OnAssetRenamed)
```

<a id="sym-1003376"></a>

## FAnimationSettingsModule::ShutdownModule

Source/Editor/AnimationSettings/Private/AnimationSettingsModule.cpp, строка 84 · function

```
void FAnimationSettingsModule::ShutdownModule()
```

AST · строки 84–93

```
86 Если (const FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
88   Если (IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet())
90     Вызывает AssetRegistry->OnAssetRenamed().Remove(OnAssetRenamedHandle)
```

<a id="sym-1003377"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/AnimationSettings/Public/AnimationSettingsModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimationSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1003378"></a>

## FAnimationSettingsModule::StartupModule

Source/Editor/AnimationSettings/Public/AnimationSettingsModule.h, строка 15 · prototype

```
void FAnimationSettingsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003375)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-1003379"></a>

## FAnimationSettingsModule::ShutdownModule

Source/Editor/AnimationSettings/Public/AnimationSettingsModule.h, строка 16 · prototype

```
void FAnimationSettingsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003376)

<a id="sym-1003380"></a>

## FAnimationSettingsModule::OnAssetRenamed

Source/Editor/AnimationSettings/Public/AnimationSettingsModule.h, строка 19 · prototype

```
void FAnimationSettingsModule::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003374)

<a id="sym-1003381"></a>

## UE::AssetDefinition::Status::GetDirtyStatusVisibility

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 39 · function

```
EVisibility UE::AssetDefinition::Status::GetDirtyStatusVisibility(const TSharedPtr<IAssetStatusInfoProvider> InAssetStatusInfoProvider)
```

AST · строки 39–52

```
41 Объявляет — EVisibility DirtyStatusVisibility = EVisibility::Collapsed;
42 Если (!InAssetStatusInfoProvider.IsValid())
44   Возвращает DirtyStatusVisibility
47 Если (const UPackage* Package = InAssetStatusInfoProvider->FindPackage())
49   Записывает в DirtyStatusVisibility значение Package->IsDirty() ? EVisibility::Visible : EVisibility::Collapsed
51 Возвращает DirtyStatusVisibility
```

<a id="sym-1003382"></a>

## UE::AssetDefinition::Status::GetSourceControlStatusBrush

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 54 · function

```
const FSlateBrush * UE::AssetDefinition::Status::GetSourceControlStatusBrush(const TSharedPtr<IAssetStatusInfoProvider> InAssetStatusInfoProvider)
```

AST · строки 54–75

```
56 Объявляет — const FSlateBrush* SourceControlBrush = FAppStyle::GetNoBrush();
57 Если (!InAssetStatusInfoProvider.IsValid())
59   Возвращает SourceControlBrush
62 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
64   Объявляет — const FString FileName = InAssetStatusInfoProvider->TryGetFilename();
65   Если (FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(FileName, EStateCacheUsage::Use))
67     Объявляет — FSlateIcon SCCIcon = SourceControlState->GetIcon();
68     Если (SCCIcon.IsSet())
70       Записывает в SourceControlBrush значение SCCIcon.GetIcon()
74 Возвращает SourceControlBrush
```

<a id="sym-1003383"></a>

## UE::AssetDefinition::Status::GetSourceControlStatusOverlayBrush

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 77 · function

```
const FSlateBrush * UE::AssetDefinition::Status::GetSourceControlStatusOverlayBrush(const TSharedPtr<IAssetStatusInfoProvider> InAssetStatusInfoProvider)
```

AST · строки 77–98

```
79 Объявляет — const FSlateBrush* SourceControlStatusOverlay = FAppStyle::GetNoBrush();
80 Если (!InAssetStatusInfoProvider.IsValid())
82   Возвращает SourceControlStatusOverlay
85 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
87   Объявляет — const FString FileName = InAssetStatusInfoProvider->TryGetFilename();
88   Если (FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(FileName, EStateCacheUsage::Use))
90     Объявляет — FSlateIcon SCCIcon = SourceControlState->GetIcon();
91     Если (SCCIcon.IsSet())
93       Записывает в SourceControlStatusOverlay значение SCCIcon.GetOverlayIcon()
97 Возвращает SourceControlStatusOverlay
```

<a id="sym-1003384"></a>

## UE::AssetDefinition::Status::GetSourceControlStatusVisibility

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 100 · function

```
EVisibility UE::AssetDefinition::Status::GetSourceControlStatusVisibility(const TSharedPtr<IAssetStatusInfoProvider> InAssetStatusInfoProvider)
```

AST · строки 100–121

```
102 Объявляет — EVisibility SourceControlStatusVisibility = EVisibility::Collapsed;
103 Если (!InAssetStatusInfoProvider.IsValid())
105   Возвращает SourceControlStatusVisibility
108 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
110   Объявляет — const FString FileName = InAssetStatusInfoProvider->TryGetFilename();
111   Если (FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(FileName, EStateCacheUsage::Use))
113     Объявляет — FSlateIcon SCCIcon = SourceControlState->GetIcon();
114     Если (SCCIcon.IsSet())
116       Записывает в SourceControlStatusVisibility значение EVisibility::Visible
120 Возвращает SourceControlStatusVisibility
```

<a id="sym-1003385"></a>

## UE::AssetDefinition::Status::GetSourceControlStatusDescription

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 123 · function

```
FText UE::AssetDefinition::Status::GetSourceControlStatusDescription(const TSharedPtr<IAssetStatusInfoProvider> InAssetStatusInfoProvider)
```

AST · строки 123–142

```
125 Объявляет — const FText SourceControlDescriptionEmpty = LOCTEXT("NoStatus", "Couldn't retrieve source control status");
126 Объявляет — FText SourceControlDescription = FText::GetEmpty();
127 Если (!InAssetStatusInfoProvider.IsValid())
129   Возвращает SourceControlDescriptionEmpty
132 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
134   Объявляет — const FString FileName = InAssetStatusInfoProvider->TryGetFilename();
135   Если (FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(FileName, EStateCacheUsage::Use))
138     Записывает в SourceControlDescription значение SourceControlState->GetDisplayTooltip()
141 Возвращает SourceControlDescription.IsEmpty() ? SourceControlDescriptionEmpty : SourceControlDescription
```

<a id="sym-1003386"></a>

## FAssetCategoryPath::FAssetCategoryPath

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 145 · function

```
FAssetCategoryPath::FAssetCategoryPath(const FText & InCategory)
```

AST · строки 145–148

```
147 Записывает в CategoryPath значение { TPair<FName, FCategoryPath>(FName(*FTextInspector::GetSourceString(InCategory)), FCategoryPath(InCategory)) }
```

<a id="sym-1003387"></a>

## FAssetCategoryPath::AppendSubMenu

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 150 · function

```
void FAssetCategoryPath::AppendSubMenu(const FCategoryPath & InSubMenu)
```

AST · строки 150–153

```
152 Вызывает CategoryPath.Add(TPair<FName, FCategoryPath>(FName(*FTextInspector::GetSourceString(InSubMenu.GetSubMenuName())), InSubMenu))
```

<a id="sym-1003388"></a>

## FAssetCategoryPath::FAssetCategoryPath

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 155 · function

```
FAssetCategoryPath::FAssetCategoryPath(TConstArrayView<FText> InCategoryPath)
```

AST · строки 155–163

```
157 Вызывает check(InCategoryPath.Num() > 0)
159 Перебор — for (const FText& CategoryChunk : InCategoryPath)
161   Вызывает CategoryPath.Add(TPair<FName, FCategoryPath>(FName(*FTextInspector::GetSourceString(CategoryChunk)), FCategoryPath(CategoryChunk)))
```

<a id="sym-1003389"></a>

## FAssetCategoryPath::GetSubCategories

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 165 · function

```
void FAssetCategoryPath::GetSubCategories(TArray<FName> & SubCategories) const
```

AST · строки 165–175

```
167 Если (HasSubCategory())
169   Вызывает SubCategories.Reserve(SubCategories.Num() + NumSubCategories())
170   Цикл — for (int32 i = 1; i < CategoryPath.Num(); i++)
172     Вызывает SubCategories.Add(CategoryPath[i].Key)
```

<a id="sym-1003390"></a>

## FAssetCategoryPath::GetSubCategoriesText

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 177 · function

```
void FAssetCategoryPath::GetSubCategoriesText(TArray<FText> & SubCategories) const
```

AST · строки 177–187

```
179 Если (HasSubCategory())
181   Вызывает SubCategories.Reserve(SubCategories.Num() + NumSubCategories())
182   Цикл — for (int32 i = 1; i < CategoryPath.Num(); i++)
184     Вызывает SubCategories.Add(CategoryPath[i].Value.GetSubMenuName())
```

<a id="sym-1003391"></a>

## FAssetCategoryPath::GetSubCategoriesInfo

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 189 · function

```
void FAssetCategoryPath::GetSubCategoriesInfo(TArray<FCategoryPath> & SubCategories) const
```

AST · строки 189–199

```
191 Если (HasSubCategory())
193   Вызывает SubCategories.Reserve(SubCategories.Num() + NumSubCategories())
194   Цикл — for (int32 i = 1; i < CategoryPath.Num(); i++)
196     Вызывает SubCategories.Add(CategoryPath[i].Value)
```

<a id="sym-1003392"></a>

## UAssetDefinition::UAssetDefinition

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 204 · function

```
UAssetDefinition::UAssetDefinition()
```

AST · строки 204–206

```
205 Пустое тело функции.
```

<a id="sym-1003393"></a>

## UAssetDefinition::PostCDOContruct

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 208 · function

```
void UAssetDefinition::PostCDOContruct()
```

AST · строки 208–220

```
210 Вызывает Super::PostCDOContruct()
212 Если (CanRegisterStatically())
215   Если (UAssetDefinitionRegistry* AssetDefinitionRegistry = UAssetDefinitionRegistry::Get())
217     Вызывает AssetDefinitionRegistry->RegisterAssetDefinition(this)
```

<a id="sym-1003394"></a>

## UAssetDefinition::GetAssetCategories

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 222 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition::GetAssetCategories() const
```

AST · строки 222–226

```
224 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
225 Возвращает Categories
```

<a id="sym-1003395"></a>

## UAssetDefinition::GetSourceFiles

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 228 · function

```
EAssetCommandResult UAssetDefinition::GetSourceFiles(const FAssetSourceFilesArgs & InArgs,TFunctionRef<bool (const FAssetSourceFilesResult & InSourceFile)> SourceFileFunc) const
```

AST · строки 228–266

```
230 Объявляет — bool bFoundSomeData = false;
232 Объявляет — FString SourceFileTagData;
233 Объявляет — FAssetSourceFilesResult Result;
234 Перебор — for (const FAssetData& Asset : InArgs.Assets)
236   Если (Asset.GetTagValue(UObject::SourceFileTagName(), SourceFileTagData))
238     Объявляет — TOptional<FAssetImportInfo> ImportInfoOptional = FAssetImportInfo::FromJson(SourceFileTagData);
239     Если (ImportInfoOptional.IsSet())
241       Записывает в bFoundSomeData значение true
242       Объявляет — FAssetImportInfo& ImportInfo = ImportInfoOptional.GetValue();
244       Перебор — for (FAssetImportInfo::FSourceFile& SourceFiles : ImportInfo.SourceFiles)
246         Записывает в Result.FilePath значение MoveTemp(SourceFiles.RelativeFilename)
247         Записывает в Result.DisplayLabel значение MoveTemp(SourceFiles.DisplayLabelName)
248         Записывает в Result.Timestamp значение MoveTemp(SourceFiles.Timestamp)
249         Записывает в Result.FileHash значение MoveTemp(SourceFiles.FileHash)
251         Если (InArgs.FilePathFormat == EPathUse::AbsolutePath)
253           Записывает в Result.FilePath значение UAssetImportData::ResolveImportFilename(FStringView(Result.FilePath), Asset.PackageName.ToString())
256         Если (!SourceFileFunc(Result))
258           Возвращает EAssetCommandResult::Handled
265 Возвращает bFoundSomeData ? EAssetCommandResult::Handled : EAssetCommandResult::Unhandled
```

<a id="sym-1003396"></a>

## UAssetDefinition::GetSourceFiles

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 268 · function

```
EAssetCommandResult UAssetDefinition::GetSourceFiles(const FAssetData & InAsset,TFunctionRef<void (const FAssetImportInfo & AssetImportData)> SourceFileFunc) const
```

AST · строки 268–283

```
270 Объявляет — FString SourceFileTagData;
271 Если (InAsset.GetTagValue(UObject::SourceFileTagName(), SourceFileTagData))
273   Объявляет — TOptional<FAssetImportInfo> ImportInfo = FAssetImportInfo::FromJson(SourceFileTagData);
274   Если (ImportInfo.IsSet())
276     Вызывает SourceFileFunc(ImportInfo.GetValue())
278     Возвращает EAssetCommandResult::Handled
282 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1003397"></a>

## UAssetDefinition::GetAssetStatusInfo

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 285 · function

```
void UAssetDefinition::GetAssetStatusInfo(const TSharedPtr<IAssetStatusInfoProvider> & InAssetStatusInfoProvider,TArray<FAssetDisplayInfo> & OutStatusInfo) const
```

AST · строки 285–301

```
287 Объявляет — FAssetDisplayInfo DirtyStatus;
288 Записывает в DirtyStatus.StatusIcon значение FAppStyle::GetBrush("ContentBrowser.ContentDirty")
289 Записывает в DirtyStatus.Priority значение FAssetStatusPriority(EStatusSeverity::Info, 5)
290 Записывает в DirtyStatus.StatusDescription значение LOCTEXT("DirtyAssetTooltip", "Asset has unsaved changes")
291 Записывает в DirtyStatus.IsVisible значение TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UE::AssetDefinition::Status::GetDirtyStatusVisibility, InAssetStatusInfoProvider))
292 Вызывает OutStatusInfo.Add(DirtyStatus)
294 Объявляет — FAssetDisplayInfo SCCStatus;
295 Записывает в SCCStatus.Priority значение FAssetStatusPriority(EStatusSeverity::Info, 0)
296 Записывает в SCCStatus.StatusIcon значение TAttribute<const FSlateBrush*>::Create(TAttribute<const FSlateBrush*>::FGetter::CreateStatic(&UE::AssetDefinition::Status::GetSourceControlStatusBrush, InAssetStatusInfoProvider))
297 Записывает в SCCStatus.StatusIconOverlay значение TAttribute<const FSlateBrush*>::Create(TAttribute<const FSlateBrush*>::FGetter::CreateStatic(&UE::AssetDefinition::Status::GetSourceControlStatusOverlayBrush, InAssetStatusInfoProvider))
298 Записывает в SCCStatus.IsVisible значение TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UE::AssetDefinition::Status::GetSourceControlStatusVisibility, InAssetStatusInfoProvider))
299 Записывает в SCCStatus.StatusDescription значение TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&UE::AssetDefinition::Status::GetSourceControlStatusDescription, InAssetStatusInfoProvider))
300 Вызывает OutStatusInfo.Add(SCCStatus)
```

<a id="sym-1003398"></a>

## UAssetDefinition::CanRegisterStatically

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 303 · function

```
bool UAssetDefinition::CanRegisterStatically() const
```

AST · строки 303–306

```
305 Возвращает !GetClass()->HasAnyClassFlags(CLASS_Abstract)
```

<a id="sym-1003399"></a>

## UAssetDefinition::BuildFilters

Source/Editor/AssetDefinition/Private/AssetDefinition.cpp, строка 308 · function

```
void UAssetDefinition::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

AST · строки 308–334

```
310 Объявляет — const TSoftClassPtr<UObject> AssetClassPtr = GetAssetClass();
312 Если (const UClass* AssetClass = AssetClassPtr.Get())
316   Если (GetAssetCategories().Num() == 0)
318     Завершает вызов без значения
323   Если (IncludeClassInFilter == EIncludeClassInFilter::Always || (IncludeClassInFilter == EIncludeClassInFilter::IfClassIsNotAbstract && !AssetClass->HasAnyClassFlags(CLASS_Abstract)))
325     Объявляет — FAssetFilterData DefaultFilter;
326     Записывает в DefaultFilter.Name значение AssetClassPtr.ToSoftObjectPath().ToString()
327     Записывает в DefaultFilter.DisplayText значение GetAssetDisplayName()
328     Записывает в DefaultFilter.FilterCategories значение GetAssetCategories()
329     Вызывает DefaultFilter.Filter.ClassPaths.Add(AssetClassPtr.ToSoftObjectPath().GetAssetPath())
330     Записывает в DefaultFilter.Filter.bRecursiveClasses значение true
331     Вызывает OutFilters.Add(MoveTemp(DefaultFilter))
```

<a id="sym-1003400"></a>

## FAssetDefinitionModule::StartupModule

Source/Editor/AssetDefinition/Private/AssetDefinitionModule.cpp, строка 12 · function

```
void FAssetDefinitionModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1003401"></a>

## FAssetDefinitionModule::ShutdownModule

Source/Editor/AssetDefinition/Private/AssetDefinitionModule.cpp, строка 16 · function

```
void FAssetDefinitionModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1003402"></a>

## IMPLEMENT_MODULE

Source/Editor/AssetDefinition/Private/AssetDefinitionModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FAssetDefinitionModule,AssetDefinition)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1003403"></a>

## UAssetDefinitionRegistry::Get

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 14 · function

```
UAssetDefinitionRegistry * UAssetDefinitionRegistry::Get()
```

AST · строки 14–27

```
16 Если (!Singleton && !bHasShutDown)
19   Вызывает FModuleManager::Get().LoadModuleChecked("AssetDefinition")
21   Записывает в Singleton значение NewObject<UAssetDefinitionRegistry>()
22   Вызывает Singleton->AddToRoot()
23   Вызывает check(Singleton)
26 Возвращает Singleton
```

<a id="sym-1003404"></a>

## UAssetDefinitionRegistry::UAssetDefinitionRegistry

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 29 · function

```
UAssetDefinitionRegistry::UAssetDefinitionRegistry()
```

AST · строки 29–32

```
31 Записывает в TickerDelegate значение FTickerDelegate::CreateUObject(this, &UAssetDefinitionRegistry::TickVersionNotification)
```

<a id="sym-1003405"></a>

## UAssetDefinitionRegistry::BeginDestroy

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 34 · function

```
void UAssetDefinitionRegistry::BeginDestroy()
```

AST · строки 34–43

```
36 Если (Singleton == this)
38   Записывает в bHasShutDown значение true
39   Записывает в Singleton значение nullptr
42 Вызывает Super::BeginDestroy()
```

<a id="sym-1003406"></a>

## UAssetDefinitionRegistry::GetAssetDefinitionForAsset

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 45 · function

```
const UAssetDefinition * UAssetDefinitionRegistry::GetAssetDefinitionForAsset(const FAssetData & Asset) const
```

AST · строки 45–49

```
47 Объявляет — const UClass* AssetClass = UAssetRegistryHelpers::FindAssetNativeClass(Asset);
48 Возвращает GetAssetDefinitionForClass(AssetClass)
```

<a id="sym-1003407"></a>

## UAssetDefinitionRegistry::GetAssetDefinitionForClass

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 51 · function

```
const UAssetDefinition * UAssetDefinitionRegistry::GetAssetDefinitionForClass(const UClass * Class) const
```

AST · строки 51–64

```
53 Цикл с условием — while(Class)
55   Если (const UAssetDefinition* AssetDefinition = AssetDefinitions.FindRef(Class))
57     Возвращает AssetDefinition
60   Записывает в Class значение Class->GetSuperClass()
63 Возвращает nullptr
```

<a id="sym-1003408"></a>

## UAssetDefinitionRegistry::GetAllAssetDefinitions

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 66 · function

```
TArray<TObjectPtr<UAssetDefinition>> UAssetDefinitionRegistry::GetAllAssetDefinitions() const
```

AST · строки 66–71

```
68 Объявляет — TArray<TObjectPtr<UAssetDefinition>> AllAssetDefinitions;
69 Вызывает AssetDefinitions.GenerateValueArray(AllAssetDefinitions)
70 Возвращает AllAssetDefinitions
```

<a id="sym-1003409"></a>

## UAssetDefinitionRegistry::GetAllRegisteredAssetClasses

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 73 · function

```
TArray<TSoftClassPtr<UObject>> UAssetDefinitionRegistry::GetAllRegisteredAssetClasses() const
```

AST · строки 73–78

```
75 Объявляет — TArray<TSoftClassPtr<UObject>> AllRegisteredClasses;
76 Вызывает AssetDefinitions.GenerateKeyArray(AllRegisteredClasses)
77 Возвращает AllRegisteredClasses
```

<a id="sym-1003410"></a>

## UAssetDefinitionRegistry::GetAssetDefinitionVersion

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 80 · function

```
uint64 UAssetDefinitionRegistry::GetAssetDefinitionVersion() const
```

AST · строки 80–83

```
82 Возвращает Version
```

<a id="sym-1003411"></a>

## UAssetDefinitionRegistry::RegisterAssetDefinition

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 85 · function

```
void UAssetDefinitionRegistry::RegisterAssetDefinition(UAssetDefinition * AssetDefinition)
```

AST · строки 85–111

```
87 Вызывает check(AssetDefinition)
89 Если (TSoftClassPtr<UObject> SupportedClass = AssetDefinition->GetAssetClass())
91   Объявляет — const bool CanAddDefinition = !AssetDefinitions.Contains(SupportedClass) || // This hack is basically to ensure that the statically created AssetDefinitions for things like blueprints // will work alongside the AssetTypeActions for blueprints until that class can be completely subsumbed. (AssetDefinition->CanRegisterStatically() && !AssetDefinitions[SupportedClass]->CanRegisterStatically());
98   Если (CanAddDefinition)
100     Вызывает AssetDefinitions.Add(SupportedClass, AssetDefinition)
102     Операция — Version++
103     Вызывает RegisterTickerForVersionNotification()
105   Иначе
107     Объявляет — UAssetDefinition* ExistingDefinition = AssetDefinitions[SupportedClass];
```

<a id="sym-1003412"></a>

## UAssetDefinitionRegistry::UnregisterAssetDefinition

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 113 · function

```
void UAssetDefinitionRegistry::UnregisterAssetDefinition(UAssetDefinition * AssetDefinition)
```

AST · строки 113–124

```
115 Вызывает check(AssetDefinition)
117 Если (TSoftClassPtr<UObject> SupportedClass = AssetDefinition->GetAssetClass())
119   Вызывает AssetDefinitions.Remove(SupportedClass)
121   Операция — Version++
122   Вызывает RegisterTickerForVersionNotification()
```

<a id="sym-1003413"></a>

## UAssetDefinitionRegistry::OnAssetDefinitionRegistryVersionChange

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 126 · function

```
FOnAssetDefinitionRegistryVersionChange & UAssetDefinitionRegistry::OnAssetDefinitionRegistryVersionChange()
```

Границы Ctags · строки 126–129

```
128 Возвращает OnAssetDefinitionRegistryVersionChangeDelegate
```

<a id="sym-1003414"></a>

## UAssetDefinitionRegistry::RegisterTickerForVersionNotification

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 131 · function

```
void UAssetDefinitionRegistry::RegisterTickerForVersionNotification()
```

AST · строки 131–137

```
133 Если (!TickerDelegateHandle.IsValid())
135   Записывает в TickerDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickerDelegate)
```

<a id="sym-1003415"></a>

## UAssetDefinitionRegistry::TickVersionNotification

Source/Editor/AssetDefinition/Private/AssetDefinitionRegistry.cpp, строка 139 · function

```
bool UAssetDefinitionRegistry::TickVersionNotification(float)
```

AST · строки 139–144

```
141 Вызывает OnAssetDefinitionRegistryVersionChangeDelegate.Broadcast(this)
142 Вызывает TickerDelegateHandle.Reset()
143 Возвращает false
```

<a id="sym-1003416"></a>

## FAssetStatusAssetDataInfoProvider::FindPackage

Source/Editor/AssetDefinition/Private/AssetStatusAssetDataInfoProvider.cpp, строка 9 · function

```
UPackage * FAssetStatusAssetDataInfoProvider::FindPackage() const
```

AST · строки 9–12

```
11 Возвращает FindObjectSafe<UPackage>(NULL, *FNameBuilder(AssetData.PackageName), EFindObjectFlags::ExactClass)
```

<a id="sym-1003417"></a>

## FAssetStatusAssetDataInfoProvider::TryGetFilename

Source/Editor/AssetDefinition/Private/AssetStatusAssetDataInfoProvider.cpp, строка 14 · function

```
FString FAssetStatusAssetDataInfoProvider::TryGetFilename() const
```

AST · строки 14–20

```
16 Объявляет — FString OutFileName;
17 Объявляет — const FString* PackageExtension = AssetData.HasAnyPackageFlags(PKG_ContainsMap) ? &FPackageName::GetMapPackageExtension() : &FPackageName::GetAssetPackageExtension();
18 Вызывает FPackageName::TryConvertLongPackageNameToFilename(AssetData.PackageName.ToString(), OutFileName, *PackageExtension)
19 Возвращает OutFileName
```

<a id="sym-1003418"></a>

## FAssetStatusAssetDataInfoProvider::TryGetAssetData

Source/Editor/AssetDefinition/Private/AssetStatusAssetDataInfoProvider.cpp, строка 22 · function

```
FAssetData FAssetStatusAssetDataInfoProvider::TryGetAssetData() const
```

AST · строки 22–25

```
24 Возвращает AssetData.IsValid() ? AssetData : FAssetData()
```

<a id="sym-1003419"></a>

## FAssetArgs::FAssetArgs

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 74 · function

```
FAssetArgs::FAssetArgs()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1003420"></a>

## FAssetArgs::FAssetArgs

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 75 · function

```
FAssetArgs::FAssetArgs(TConstArrayView<FAssetData> InAssets)
```

AST · строки 75–75

```
75 Инициализирует — : Assets(InAssets)
75 Пустое тело функции.
```

<a id="sym-1003421"></a>

## FAssetArgs::LoadObjects

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 80 · function

```
TArray<ExpectedObjectType * > FAssetArgs::LoadObjects(const TSet<FName> & LoadTags={},TArray<FAssetData> * OutAssetsThatFailedToLoad=nullptr) const
```

AST · строки 80–108

```
82 Объявляет — FScopedSlowTask SlowTask((float)Assets.Num());
84 Объявляет — TArray<ExpectedObjectType*> LoadedObjects;
85 Вызывает LoadedObjects.Reserve(Assets.Num())
87 Перебор — for (const FAssetData& Asset : Assets)
89   Вызывает SlowTask.EnterProgressFrame(1, FText::FromString(Asset.GetObjectPathString()))
91   Если (Asset.IsInstanceOf(ExpectedObjectType::StaticClass()))
93     Если (ExpectedObjectType* ExpectedType = Cast<ExpectedObjectType>(Asset.GetAsset(LoadTags)))
95       Вызывает LoadedObjects.Add(ExpectedType)
96       Переходит к следующей итерации — continue;
101   Если (OutAssetsThatFailedToLoad)
103     Вызывает OutAssetsThatFailedToLoad->Add(Asset)
107 Возвращает LoadedObjects
```

<a id="sym-1003422"></a>

## FAssetArgs::LoadFirstValid

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 111 · function

```
ExpectedObjectType * FAssetArgs::LoadFirstValid(const TSet<FName> & LoadTags={}) const
```

AST · строки 111–125

```
113 Перебор — for (const FAssetData& Asset : Assets)
115   Если (Asset.IsInstanceOf(ExpectedObjectType::StaticClass()))
117     Если (ExpectedObjectType* ExpectedType = Cast<ExpectedObjectType>(Asset.GetAsset(LoadTags)))
119       Возвращает ExpectedType
124 Возвращает nullptr
```

<a id="sym-1003423"></a>

## FAssetOpenArgs::GetToolkitMode

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 133 · function

```
EToolkitMode::Type FAssetOpenArgs::GetToolkitMode() const
```

AST · строки 133–133

```
133 Возвращает ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone
```

<a id="sym-1003424"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 167 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetMergeResolved,const FAssetMergeResults & Results)
```

Явное объявление · строки 167–167

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetMergeResolved,const FAssetMergeResults & Results). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1003425"></a>

## FAssetSupportResponse::Supported

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 195 · function

```
FAssetSupportResponse FAssetSupportResponse::Supported()
```

AST · строки 195–198

```
197 Возвращает FAssetSupportResponse(true, FText::GetEmpty())
```

<a id="sym-1003426"></a>

## FAssetSupportResponse::NotSupported

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 200 · function

```
FAssetSupportResponse FAssetSupportResponse::NotSupported()
```

AST · строки 200–203

```
202 Возвращает FAssetSupportResponse(false, FText::GetEmpty())
```

<a id="sym-1003427"></a>

## FAssetSupportResponse::Error

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 205 · function

```
FAssetSupportResponse FAssetSupportResponse::Error(const FText & ErrorText)
```

Возвращает результат FAssetSupportResponse с аргументами false, ErrorText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает FAssetSupportResponse(false, ErrorText)
```

<a id="sym-1003428"></a>

## FAssetSupportResponse::IsSupported

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 210 · function

```
bool FAssetSupportResponse::IsSupported() const
```

AST · строки 210–210

```
210 Возвращает bSupported
```

<a id="sym-1003429"></a>

## FAssetSupportResponse::GetErrorText

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 211 · function

```
const FText & FAssetSupportResponse::GetErrorText() const
```

Границы Ctags · строки 211–211

```
211 Возвращает ErrorText
```

<a id="sym-1003430"></a>

## FAssetSupportResponse::FAssetSupportResponse

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 214 · function

```
FAssetSupportResponse::FAssetSupportResponse(bool InSupported,const FText InError)
```

AST · строки 214–218

```
215 Инициализирует — : bSupported(InSupported) , ErrorText(InError)
217 Пустое тело функции.
```

<a id="sym-1003431"></a>

## FRevisionInfo::InvalidRevision

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 240 · function

```
FRevisionInfo FRevisionInfo::InvalidRevision()
```

AST · строки 240–244

```
242 Объявляет — static const FRevisionInfo Ret = { TEXT(""), -1, FDateTime() };
243 Возвращает Ret
```

<a id="sym-1003432"></a>

## FAssetOpenSupportArgs::FAssetOpenSupportArgs

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 258 · function

```
FAssetOpenSupportArgs::FAssetOpenSupportArgs(EAssetOpenMethod InOpenMethod=EAssetOpenMethod::Edit)
```

AST · строки 258–262

```
259 Инициализирует — : OpenMethod(InOpenMethod)
260 Пустое тело функции.
```

<a id="sym-1003433"></a>

## FAssetOpenSupport::FAssetOpenSupport

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 301 · function

```
FAssetOpenSupport::FAssetOpenSupport(EAssetOpenMethod InOpenMethod,bool bInSupported)
```

AST · строки 301–305

```
302 Инициализирует — : OpenMethod(InOpenMethod) , IsSupported(bInSupported)
304 Пустое тело функции.
```

<a id="sym-1003434"></a>

## FAssetOpenSupport::FAssetOpenSupport

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 307 · function

```
FAssetOpenSupport::FAssetOpenSupport(EAssetOpenMethod InOpenMethod,bool bInSupported,EToolkitMode::Type InRequiredToolkitMode)
```

AST · строки 307–312

```
308 Инициализирует — : OpenMethod(InOpenMethod) , IsSupported(bInSupported) , RequiredToolkitMode(InRequiredToolkitMode)
311 Пустое тело функции.
```

<a id="sym-1003435"></a>

## UAssetDefinition::UAssetDefinition

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 460 · prototype

```
UE_API UAssetDefinition::UAssetDefinition()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003392)

<a id="sym-1003436"></a>

## UAssetDefinition::PostCDOContruct

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 463 · prototype

```
UE_API void UAssetDefinition::PostCDOContruct()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003393)

Комментарий исходника

```
Begin UObject
```

<a id="sym-1003437"></a>

## UAssetDefinition::GetAssetDisplayName

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 469 · prototype

```
FText UAssetDefinition::GetAssetDisplayName() const
```

Явное объявление · строки 469–469

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1003438"></a>

## UAssetDefinition::GetAssetDisplayName

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 477 · function

```
FText UAssetDefinition::GetAssetDisplayName(const FAssetData & AssetData) const
```

Возвращает результат GetAssetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает GetAssetDisplayName()
```

<a id="sym-1003439"></a>

## UAssetDefinition::GetAssetClass

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 480 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition::GetAssetClass() const
```

Явное объявление · строки 480–480

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1003440"></a>

## UAssetDefinition::GetAssetColor

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 483 · prototype

```
FLinearColor UAssetDefinition::GetAssetColor() const
```

Явное объявление · строки 483–483

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1003441"></a>

## UAssetDefinition::GetAssetDescription

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 486 · function

```
FText UAssetDefinition::GetAssetDescription(const FAssetData & AssetData) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–486

```
486 Возвращает FText::GetEmpty()
```

<a id="sym-1003442"></a>

## UAssetDefinition::GetAssetCategories

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 489 · prototype

```
UE_API TConstArrayView<FAssetCategoryPath> UAssetDefinition::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003394)

Комментарий исходника

```
Gets a list of categories this asset is in, these categories are used to help organize
```

<a id="sym-1003443"></a>

## UAssetDefinition::PrepareToActivateAssets

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 493 · function

```
TArray<FAssetData> UAssetDefinition::PrepareToActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 493–496

```
495 Возвращает TArray<FAssetData>(ActivateArgs.Assets)
```

<a id="sym-1003444"></a>

## UAssetDefinition::ShouldFindEditorForAsset

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 498 · function

```
bool UAssetDefinition::ShouldFindEditorForAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 498–501

```
500 Возвращает true
```

<a id="sym-1003445"></a>

## UAssetDefinition::GetAssetOpenSupport

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 504 · function

```
FAssetOpenSupport UAssetDefinition::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit)
```

<a id="sym-1003446"></a>

## UAssetDefinition::OpenAssets

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 509 · prototype

```
EAssetCommandResult UAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

Явное объявление · строки 509–509

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1003447"></a>

## UAssetDefinition::ActivateAssets

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 511 · function

```
EAssetCommandResult UAssetDefinition::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 511–514

```
513 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1003448"></a>

## UAssetDefinition::CanRename

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 518 · function

```
FAssetSupportResponse UAssetDefinition::CanRename(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::Supported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает FAssetSupportResponse::Supported()
```

<a id="sym-1003449"></a>

## UAssetDefinition::CanDuplicate

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 523 · function

```
FAssetSupportResponse UAssetDefinition::CanDuplicate(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::Supported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает FAssetSupportResponse::Supported()
```

<a id="sym-1003450"></a>

## UAssetDefinition::CanLocalize

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 528 · function

```
FAssetSupportResponse UAssetDefinition::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::Supported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает FAssetSupportResponse::Supported()
```

<a id="sym-1003451"></a>

## UAssetDefinition::CanImport

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 535 · function

```
bool UAssetDefinition::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 535–535

```
535 Возвращает false
```

<a id="sym-1003452"></a>

## UAssetDefinition::CanMerge

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 539 · function

```
bool UAssetDefinition::CanMerge() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–539

```
539 Возвращает false
```

<a id="sym-1003453"></a>

## UAssetDefinition::Merge

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 540 · function

```
EAssetCommandResult UAssetDefinition::Merge(const FAssetAutomaticMergeArgs & MergeArgs) const
```

AST · строки 540–540

```
540 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1003454"></a>

## UAssetDefinition::Merge

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 541 · function

```
EAssetCommandResult UAssetDefinition::Merge(const FAssetManualMergeArgs & MergeArgs) const
```

AST · строки 541–541

```
541 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1003455"></a>

## UAssetDefinition::GetFilters

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 545 · function

```
TSharedRef<FAssetFilterDataCache> UAssetDefinition::GetFilters() const
```

AST · строки 545–554

```
547 Если (!FilterCache.IsValid())
549   Записывает в FilterCache значение MakeShared<FAssetFilterDataCache>()
550   Вызывает BuildFilters(FilterCache->Filters)
553 Возвращает FilterCache.ToSharedRef()
```

<a id="sym-1003456"></a>

## UAssetDefinition::BuildFilters

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 557 · prototype

```
UE_API void UAssetDefinition::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003399)

<a id="sym-1003457"></a>

## UAssetDefinition::GetObjectDisplayNameText

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 561 · function

```
FText UAssetDefinition::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 561–564

```
563 Возвращает FText::FromString(Object->GetName())
```

<a id="sym-1003458"></a>

## UAssetDefinition::GetSourceFiles

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 573 · prototype

```
UE_API EAssetCommandResult UAssetDefinition::GetSourceFiles(const FAssetSourceFilesArgs & InArgs,TFunctionRef<bool (const FAssetSourceFilesResult & InSourceFile)> SourceFileFunc) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003395)

Комментарий исходника

```
Return the source files that was used to generate/import the asset
@param InArgs The asset data of the assets we want the source files from and in which format we want the file path to be.
@param SourceFileFunc A function that is called for each source file found. The call back must return true to continue the enumeration.
```

<a id="sym-1003459"></a>

## UAssetDefinition::GetSourceFiles

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 576 · prototype

```
UE_API EAssetCommandResult UAssetDefinition::GetSourceFiles(const FAssetData & InAsset,TFunctionRef<void (const FAssetImportInfo & AssetImportData)> SourceFileFunc) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003396)

<a id="sym-1003460"></a>

## UAssetDefinition::PerformAssetDiff

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 579 · function

```
EAssetCommandResult UAssetDefinition::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 579–582

```
581 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1003461"></a>

## UAssetDefinition::LoadThumbnailInfo

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 587 · function

```
UThumbnailInfo * UAssetDefinition::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 587–590

```
589 Возвращает nullptr
```

<a id="sym-1003462"></a>

## UAssetDefinition::GetThumbnailBrush

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 593 · function

```
const FSlateBrush * UAssetDefinition::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 593–596

```
595 Возвращает nullptr
```

<a id="sym-1003463"></a>

## UAssetDefinition::GetIconBrush

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 599 · function

```
const FSlateBrush * UAssetDefinition::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 599–602

```
601 Возвращает nullptr
```

<a id="sym-1003464"></a>

## UAssetDefinition::GetThumbnailOverlay

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 606 · function

```
TSharedPtr<SWidget> UAssetDefinition::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

AST · строки 606–609

```
608 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1003465"></a>

## UAssetDefinition::GetThumbnailActionOverlay

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 611 · function

```
bool UAssetDefinition::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 611–614

```
613 Возвращает false
```

<a id="sym-1003466"></a>

## UAssetDefinition::GetAssetStatusInfo

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 617 · prototype

```
UE_API void UAssetDefinition::GetAssetStatusInfo(const TSharedPtr<IAssetStatusInfoProvider> & InAssetStatusInfoProvider,TArray<FAssetDisplayInfo> & OutStatusInfo) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003397)

Комментарий исходника

```
Get the basic status info on assets like the Dirty and SourceControl one
```

<a id="sym-1003467"></a>

## UAssetDefinition::GetAssetActionButtonExtensions

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 620 · function

```
void UAssetDefinition::GetAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions) const
```

Границы Ctags · строки 620–620

```
620 Пустое тело функции.
```

<a id="sym-1003468"></a>

## UAssetDefinition::ShouldSaveExternalPackages

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 623 · function

```
bool UAssetDefinition::ShouldSaveExternalPackages() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 623–626

```
625 Возвращает false
```

<a id="sym-1003469"></a>

## UAssetDefinition::CanRegisterStatically

Source/Editor/AssetDefinition/Public/AssetDefinition.h, строка 648 · prototype

```
UE_API bool UAssetDefinition::CanRegisterStatically() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003398)

<a id="sym-1003470"></a>

## FAssetStatusPriority::FAssetStatusPriority

Source/Editor/AssetDefinition/Public/AssetDefinitionAssetInfo.h, строка 21 · function

```
FAssetStatusPriority::FAssetStatusPriority()
```

AST · строки 21–24

```
22 Инициализирует — : Severity(EStatusSeverity::Info) , SeverityPriority(0)
24 Пустое тело функции.
```

<a id="sym-1003471"></a>

## FAssetStatusPriority::FAssetStatusPriority

Source/Editor/AssetDefinition/Public/AssetDefinitionAssetInfo.h, строка 26 · function

```
FAssetStatusPriority::FAssetStatusPriority(const TAttribute<EStatusSeverity> & InSeverity)
```

AST · строки 26–29

```
27 Инициализирует — : Severity(InSeverity) , SeverityPriority(0)
29 Пустое тело функции.
```

<a id="sym-1003472"></a>

## FAssetStatusPriority::FAssetStatusPriority

Source/Editor/AssetDefinition/Public/AssetDefinitionAssetInfo.h, строка 31 · function

```
FAssetStatusPriority::FAssetStatusPriority(const TAttribute<EStatusSeverity> & InSeverity,int32 InSeverityPriority)
```

AST · строки 31–34

```
32 Инициализирует — : Severity(InSeverity) , SeverityPriority(InSeverityPriority)
34 Пустое тело функции.
```

<a id="sym-1003473"></a>

## FAssetStatusPriority::operator ==

Source/Editor/AssetDefinition/Public/AssetDefinitionAssetInfo.h, строка 37 · function

```
bool FAssetStatusPriority::operator ==(const FAssetStatusPriority & InOtherStatusPriority) const
```

AST · строки 37–45

```
39 Если (!Severity.IsSet() || !InOtherStatusPriority.Severity.IsSet())
41   Возвращает false
44 Возвращает Severity.Get() == InOtherStatusPriority.Severity.Get() && SeverityPriority == InOtherStatusPriority.SeverityPriority
```

<a id="sym-1003474"></a>

## FAssetStatusPriority::operator <

Source/Editor/AssetDefinition/Public/AssetDefinitionAssetInfo.h, строка 47 · function

```
bool FAssetStatusPriority::operator <(const FAssetStatusPriority & InOtherStatusPriority) const
```

AST · строки 47–65

```
49 Если (!Severity.IsSet())
51   Возвращает true
54 Если (!InOtherStatusPriority.Severity.IsSet())
56   Возвращает false
59 Если (Severity.Get() == InOtherStatusPriority.Severity.Get())
61   Возвращает SeverityPriority < InOtherStatusPriority.SeverityPriority
64 Возвращает Severity.Get() < InOtherStatusPriority.Severity.Get()
```

<a id="sym-1003475"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetDefinitionRegistryVersionChange,UAssetDefinitionRegistry *)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetDefinitionRegistryVersionChange,UAssetDefinitionRegistry *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1003476"></a>

## UAssetDefinitionRegistry::Get

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 23 · prototype

```
UE_API UAssetDefinitionRegistry * UAssetDefinitionRegistry::Get()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003403)

<a id="sym-1003477"></a>

## UAssetDefinitionRegistry::UAssetDefinitionRegistry

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 25 · prototype

```
UE_API UAssetDefinitionRegistry::UAssetDefinitionRegistry()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003404)

<a id="sym-1003478"></a>

## UAssetDefinitionRegistry::BeginDestroy

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 27 · prototype

```
UE_API void UAssetDefinitionRegistry::BeginDestroy()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003405)

<a id="sym-1003479"></a>

## UAssetDefinitionRegistry::GetAssetDefinitionForAsset

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 29 · prototype

```
UE_API const UAssetDefinition * UAssetDefinitionRegistry::GetAssetDefinitionForAsset(const FAssetData & Asset) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003406)

<a id="sym-1003480"></a>

## UAssetDefinitionRegistry::GetAssetDefinitionForClass

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 30 · prototype

```
UE_API const UAssetDefinition * UAssetDefinitionRegistry::GetAssetDefinitionForClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003407)

<a id="sym-1003481"></a>

## UAssetDefinitionRegistry::GetAssetDefinitionVersion

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 33 · prototype

```
UE_API uint64 UAssetDefinitionRegistry::GetAssetDefinitionVersion() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003410)

Комментарий исходника

```
Gets the current version of the AssetDefinitions.   Version is updated whenever an AssetDefinition is Registered/Unregistered
```

<a id="sym-1003482"></a>

## UAssetDefinitionRegistry::GetAllAssetDefinitions

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 34 · prototype

```
UE_API TArray<TObjectPtr<UAssetDefinition>> UAssetDefinitionRegistry::GetAllAssetDefinitions() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003408)

<a id="sym-1003483"></a>

## UAssetDefinitionRegistry::GetAllRegisteredAssetClasses

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 35 · prototype

```
UE_API TArray<TSoftClassPtr<UObject>> UAssetDefinitionRegistry::GetAllRegisteredAssetClasses() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003409)

<a id="sym-1003484"></a>

## UAssetDefinitionRegistry::RegisterAssetDefinition

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 43 · prototype

```
UE_API void UAssetDefinitionRegistry::RegisterAssetDefinition(UAssetDefinition * AssetDefinition)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003411)

Комментарий исходника

```
Normally UAssetDefinitionRegistry are registered automatically by their CDO.  The only reason you need to do this is if
you're forced to dynamically create the UAssetDefinition at runtime.  The original reason for this function was
to be able to create wrappers for the to be replaced IAssetTypeActions, that you can access AssetDefinition
versions of any IAssetType making the upgrade easier.
```

<a id="sym-1003485"></a>

## UAssetDefinitionRegistry::UnregisterAssetDefinition

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 45 · prototype

```
UE_API void UAssetDefinitionRegistry::UnregisterAssetDefinition(UAssetDefinition * AssetDefinition)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003412)

<a id="sym-1003486"></a>

## UAssetDefinitionRegistry::OnAssetDefinitionRegistryVersionChange

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 50 · prototype

```
UE_API FOnAssetDefinitionRegistryVersionChange & UAssetDefinitionRegistry::OnAssetDefinitionRegistryVersionChange()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003413)

Комментарий исходника

```
Called when the AssetDefinitionRegistry's version has changed.
```

<a id="sym-1003487"></a>

## UAssetDefinitionRegistry::RegisterTickerForVersionNotification

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 53 · prototype

```
UE_API void UAssetDefinitionRegistry::RegisterTickerForVersionNotification()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003414)

<a id="sym-1003488"></a>

## UAssetDefinitionRegistry::TickVersionNotification

Source/Editor/AssetDefinition/Public/AssetDefinitionRegistry.h, строка 54 · prototype

```
UE_API bool UAssetDefinitionRegistry::TickVersionNotification(float)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003415)

<a id="sym-1003489"></a>

## FAssetStatusAssetDataInfoProvider::FAssetStatusAssetDataInfoProvider

Source/Editor/AssetDefinition/Public/AssetStatusAssetDataInfoProvider.h, строка 13 · function

```
FAssetStatusAssetDataInfoProvider::FAssetStatusAssetDataInfoProvider(FAssetData InAssetData)
```

AST · строки 13–15

```
14 Инициализирует — : AssetData(InAssetData)
15 Пустое тело функции.
```

<a id="sym-1003490"></a>

## FAssetStatusAssetDataInfoProvider::FindPackage

Source/Editor/AssetDefinition/Public/AssetStatusAssetDataInfoProvider.h, строка 17 · prototype

```
UE_API UPackage * FAssetStatusAssetDataInfoProvider::FindPackage() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003416)

<a id="sym-1003491"></a>

## FAssetStatusAssetDataInfoProvider::TryGetFilename

Source/Editor/AssetDefinition/Public/AssetStatusAssetDataInfoProvider.h, строка 19 · prototype

```
UE_API FString FAssetStatusAssetDataInfoProvider::TryGetFilename() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003417)

<a id="sym-1003492"></a>

## FAssetStatusAssetDataInfoProvider::TryGetAssetData

Source/Editor/AssetDefinition/Public/AssetStatusAssetDataInfoProvider.h, строка 21 · prototype

```
UE_API FAssetData FAssetStatusAssetDataInfoProvider::TryGetAssetData() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003418)

<a id="sym-1003493"></a>

## IAssetStatusInfoProvider::~IAssetStatusInfoProvider

Source/Editor/AssetDefinition/Public/IAssetStatusInfoProvider.h, строка 13 · prototype

```
IAssetStatusInfoProvider::~IAssetStatusInfoProvider()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1003494"></a>

## IAssetStatusInfoProvider::FindPackage

Source/Editor/AssetDefinition/Public/IAssetStatusInfoProvider.h, строка 16 · prototype

```
UPackage * IAssetStatusInfoProvider::FindPackage() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1003495"></a>

## IAssetStatusInfoProvider::TryGetFilename

Source/Editor/AssetDefinition/Public/IAssetStatusInfoProvider.h, строка 19 · prototype

```
FString IAssetStatusInfoProvider::TryGetFilename() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1003496"></a>

## IAssetStatusInfoProvider::TryGetAssetData

Source/Editor/AssetDefinition/Public/IAssetStatusInfoProvider.h, строка 22 · prototype

```
FAssetData IAssetStatusInfoProvider::TryGetAssetData() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1003497"></a>

## IAssetSystemInfoProvider::~IAssetSystemInfoProvider

Source/Editor/AssetDefinition/Public/IAssetSystemInfoProvider.h, строка 12 · prototype

```
IAssetSystemInfoProvider::~IAssetSystemInfoProvider()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1003498"></a>

## IAssetSystemInfoProvider::PopulateAssetInfo

Source/Editor/AssetDefinition/Public/IAssetSystemInfoProvider.h, строка 15 · prototype

```
void IAssetSystemInfoProvider::PopulateAssetInfo(TArray<FAssetDisplayInfo> & OutAssetDisplayInfo) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1003499"></a>

## FCategoryPath::FCategoryPath

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 23 · function

```
FCategoryPath::FCategoryPath(const FText & InSubMenuName,const ECategoryMenuType InCategoryMenuType=ECategoryMenuType::Menu)
```

AST · строки 23–26

```
24 Инициализирует — : SubMenuName(InSubMenuName) , CategoryMenuType(InCategoryMenuType)
26 Пустое тело функции.
```

<a id="sym-1003500"></a>

## FCategoryPath::GetSubMenuName

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 29 · function

```
FText FCategoryPath::GetSubMenuName() const
```

AST · строки 29–29

```
29 Возвращает SubMenuName
```

<a id="sym-1003501"></a>

## FCategoryPath::GetCategoryMenuType

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 32 · function

```
ECategoryMenuType FCategoryPath::GetCategoryMenuType() const
```

AST · строки 32–32

```
32 Возвращает CategoryMenuType
```

<a id="sym-1003502"></a>

## FAssetCategoryPath::FAssetCategoryPath

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 48 · prototype

```
UE_API FAssetCategoryPath::FAssetCategoryPath(const FText & InCategory)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003386)

<a id="sym-1003503"></a>

## FAssetCategoryPath::FAssetCategoryPath

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 49 · prototype

```
UE_API FAssetCategoryPath::FAssetCategoryPath(TConstArrayView<FText> InCategoryPath)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003388)

<a id="sym-1003504"></a>

## FAssetCategoryPath::FAssetCategoryPath

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 59 · function

```
requires (std::is_constructible_v<FCategoryPath,TInSubMenus> &&...) FAssetCategoryPath::FAssetCategoryPath(const FAssetCategoryPath & InCategory,TInSubMenus &&...InSubMenus)
```

AST · строки 59–66

```
62 Вызывает CategoryPath.Append(InCategory.CategoryPath)
65 Операция — (AppendSubMenu(FCategoryPath(Forward<TInSubMenus>(InSubMenus))), ...)
```

<a id="sym-1003505"></a>

## FAssetCategoryPath::FAssetCategoryPath

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 69 · function

```
FAssetCategoryPath::FAssetCategoryPath(const FAssetCategoryPath & InCategory,const FText & InSubMenuName,ECategoryMenuType InMenuType=ECategoryMenuType::Menu)
```

AST · строки 69–71

```
70 Инициализирует — : FAssetCategoryPath(InCategory, FCategoryPath(InSubMenuName, InMenuType))
71 Пустое тело функции.
```

<a id="sym-1003506"></a>

## FAssetCategoryPath::GetCategory

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 73 · function

```
FName FAssetCategoryPath::GetCategory() const
```

AST · строки 73–73

```
73 Возвращает CategoryPath[0].Key
```

<a id="sym-1003507"></a>

## FAssetCategoryPath::GetCategoryText

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 74 · function

```
FText FAssetCategoryPath::GetCategoryText() const
```

AST · строки 74–74

```
74 Возвращает CategoryPath[0].Value.GetSubMenuName()
```

<a id="sym-1003508"></a>

## FAssetCategoryPath::HasSubCategory

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 76 · function

```
bool FAssetCategoryPath::HasSubCategory() const
```

AST · строки 76–76

```
76 Возвращает CategoryPath.Num() > 1
```

<a id="sym-1003509"></a>

## FAssetCategoryPath::NumSubCategories

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 77 · function

```
int32 FAssetCategoryPath::NumSubCategories() const
```

AST · строки 77–77

```
77 Возвращает HasSubCategory() ? (CategoryPath.Num() - 1) : 0
```

<a id="sym-1003510"></a>

## FAssetCategoryPath::GetSubCategory

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 78 · function

```
FName FAssetCategoryPath::GetSubCategory() const
```

AST · строки 78–78

```
78 Возвращает HasSubCategory() ? CategoryPath[1].Key : NAME_None
```

<a id="sym-1003511"></a>

## FAssetCategoryPath::GetSubCategoryText

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 79 · function

```
FText FAssetCategoryPath::GetSubCategoryText() const
```

AST · строки 79–79

```
79 Возвращает HasSubCategory() ? CategoryPath[1].Value.GetSubMenuName() : FText::GetEmpty()
```

<a id="sym-1003512"></a>

## FAssetCategoryPath::GetSubCategories

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 81 · prototype

```
UE_API void FAssetCategoryPath::GetSubCategories(TArray<FName> & SubCategories) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003389)

<a id="sym-1003513"></a>

## FAssetCategoryPath::GetSubCategoriesText

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 82 · prototype

```
UE_API void FAssetCategoryPath::GetSubCategoriesText(TArray<FText> & SubCategories) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003390)

<a id="sym-1003514"></a>

## FAssetCategoryPath::GetSubCategoriesInfo

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 83 · prototype

```
UE_API void FAssetCategoryPath::GetSubCategoriesInfo(TArray<FCategoryPath> & SubCategories) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003391)

<a id="sym-1003515"></a>

## FAssetCategoryPath::operator /

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 85 · function

```
FAssetCategoryPath FAssetCategoryPath::operator /(const FText & SubCategory) const
```

Возвращает результат FAssetCategoryPath с аргументами *this, SubCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает FAssetCategoryPath(*this, SubCategory)
```

<a id="sym-1003516"></a>

## FAssetCategoryPath::AppendSubMenu

Source/Editor/AssetDefinition/Public/Misc/AssetCategoryPath.h, строка 88 · prototype

```
UE_API void FAssetCategoryPath::AppendSubMenu(const FCategoryPath & InSubMenu)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003387)

<a id="sym-1003517"></a>

## IMPLEMENT_MODULE

Source/Editor/AssetTagsEditor/Private/AssetTagsEditorModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AssetTagsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1003518"></a>

## SAssetTagItemToolTip::SLATE_BEGIN_ARGS

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 28 · function

```
SAssetTagItemToolTip::SLATE_BEGIN_ARGS(SAssetTagItemToolTip)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-1003519"></a>

## SAssetTagItemToolTip::SLATE_ATTRIBUTE

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 32 · function

```
SAssetTagItemToolTip::SLATE_ATTRIBUTE(FText,DisplayName)
```

Границы Ctags · строки 32–50

```
42 Записывает в DisplayName значение InArgs._DisplayName
43 Записывает в OnBuildToolTipInfo значение InArgs._OnBuildToolTipInfo
45 Вызывает SToolTip::Construct( SToolTip::FArguments() .TextMargin(1.0f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ToolTipBorder")) )
```

<a id="sym-1003520"></a>

## SAssetTagItemToolTip::IsEmpty

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 52 · function

```
bool SAssetTagItemToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-1003521"></a>

## SAssetTagItemToolTip::OnOpening

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 57 · function

```
void SAssetTagItemToolTip::OnOpening()
```

AST · строки 57–60

```
59 Вызывает SetContentWidget(CreateToolTipWidget())
```

<a id="sym-1003522"></a>

## SAssetTagItemToolTip::CreateToolTipWidget

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 63 · function

```
TSharedRef<SWidget> SAssetTagItemToolTip::CreateToolTipWidget()
```

AST · строки 63–114

```
65 Объявляет — TSharedRef<SVerticalBox> OverallTooltipVBox = SNew(SVerticalBox);
68 Объявляет — TSharedRef<SVerticalBox> InfoBox = SNew(SVerticalBox);
69 Если (OnBuildToolTipInfo.IsBound())
71   Вызывает OnBuildToolTipInfo.Execute([&InfoBox](const FText& Key, const FText& Value) { AddToToolTipInfoBox(InfoBox, Key, Value); })
78 Операция — OverallTooltipVBox->AddSlot() .AutoHeight() .Padding(0) [ SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(STextBlock) .Text(DisplayName) .Font(FAppStyle::GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) ] ]
93 Если (InfoBox->NumSlots() > 0)
95   Операция — OverallTooltipVBox->AddSlot() .AutoHeight() .Padding(0, 4, 0, 0) [ SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ InfoBox ] ]
108 Возвращает SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ OverallTooltipVBox ]
```

<a id="sym-1003523"></a>

## SAssetTagItemToolTip::CreateToolTipWidget::__anon91ed2e190102

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 72 · function

```
SAssetTagItemToolTip::CreateToolTipWidget::__anon91ed2e190102(const FText& Key, const FText& Value)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [&InfoBox]
73 Вызывает AddToToolTipInfoBox(InfoBox, Key, Value)
```

<a id="sym-1003524"></a>

## SAssetTagItemToolTip::AddToToolTipInfoBox

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 116 · function

```
void SAssetTagItemToolTip::AddToToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const FText & Key,const FText & Value)
```

AST · строки 116–142

```
118 Операция — InfoBox->AddSlot() .AutoHeight() .Padding(0, 1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AssetTagTooltipKeyFormat", "{0}:"), Key)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(Value) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt(700.0f) ] ]
```

<a id="sym-1003525"></a>

## SAssetTagItem::Construct

Source/Editor/AssetTagsEditor/Private/SAssetTagItem.cpp, строка 151 · function

```
void SAssetTagItem::Construct(const FArguments & InArgs)
```

AST · строки 151–255

```
153 Записывает в BaseColor значение InArgs._BaseColor
154 Записывает в WarningText значение InArgs._WarningText
155 Записывает в IsSelectedCallback значение InArgs._IsSelected
157 Вызывает checkf(InArgs._DisplayName.IsSet(), TEXT("SAssetTagItem DisplayName must be set!"))
159 Объявляет — TSharedRef<SAssetTagItemToolTip> AssetTagToolTip = SNew(SAssetTagItemToolTip) .DisplayName(InArgs._DisplayName) .OnBuildToolTipInfo(InArgs._OnBuildToolTipInfo);
163 Объявляет — const ANSICHAR* StyleSpecifier = nullptr;
164 Если (InArgs._ViewMode == EAssetTagItemViewMode::Compact)
166   Записывает в StyleSpecifier значение ".Compact"
169 Объявляет — TAttribute<bool> IsCheckBoxEnabled = InArgs._IsCheckBoxEnabled;
170 Если (!InArgs._IsChecked.IsSet() || !InArgs._OnCheckStateChanged.IsBound())
172   Записывает в IsCheckBoxEnabled значение false
175 Объявляет — TSharedPtr<SWidget> NameWidget;
176 Если (InArgs._OnNameCommitted.IsBound())
178   Записывает в NameWidget значение SAssignNew(InlineRenameWidget, SInlineEditableTextBlock) .Text(InArgs._DisplayName) .HighlightText(InArgs._HighlightText) .OnBeginTextEdit(InArgs._OnBeginNameEdit) .OnTextCommitted(InArgs._OnNameCommitted) .OnVerifyTextChanged(InArgs._OnVerifyName) .IsSelected(IsSelectedCallback) .IsReadOnly(InArgs._IsNameReadOnly)
187 Иначе
189   Записывает в NameWidget значение SNew(STextBlock) .Text(InArgs._DisplayName) .HighlightText(InArgs._HighlightText)
194 Объявляет — TSharedPtr<SHorizontalBox> HBox;
196 Операция — ChildSlot [ SAssignNew(HBox, SHorizontalBox) .ToolTip(AssetTagToolTip) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(CheckBox, SCheckBox) .IsEnabled(IsCheckBoxEnabled) .IsChecked(InArgs._IsChecked) .OnCheckStateChanged(InArgs._OnCheckStateChanged) .ToolTipText(this, &SAssetTagItem::GetCheckBoxTooltipText) ] +SHorizontalBox::Slot() .Padding(FAppStyle::GetMargin("ContentBrowser.AssetTagNamePadding", StyleSpecifier)) .VAlign(VAlign_Center) [ NameWidget.ToSharedRef() ] ]
218 Если (WarningText.IsSet())
220   Операция — HBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Visibility(this, &SAssetTagItem::GetWarningIconVisibility) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.AccentYellow")) .ToolTipText(WarningText) ]
232 Если (InArgs._CountText.IsSet())
234   Операция — HBox->AddSlot() .AutoWidth() .Padding(FAppStyle::GetMargin("ContentBrowser.AssetTagCountPadding", StyleSpecifier)) [ SNew(SBorder) .Padding(0.0f) .VAlign(VAlign_Center) .BorderBackgroundColor(this, &SAssetTagItem::GetCountBackgroundColor) .BorderImage(FAppStyle::GetBrush("ContentBrowser.AssetTagBackground")) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredWidth(30.0f) [ SNew(STextBlock) .Text(InArgs._CountText) .Justification(ETextJustify::Center) ] ] ]
```

<a id="sym-1003526"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/AssetTagsEditor/Public/AssetTagItemTypes.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBuildAssetTagItemToolTipInfo,const FOnBuildAssetTagItemToolTipInfoEntry &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBuildAssetTagItemToolTipInfo,const FOnBuildAssetTagItemToolTipInfoEntry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1003527"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 38 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1003528"></a>

## SAssetTagItemTableRow::Construct

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 46 · function

```
void SAssetTagItemTableRow::Construct(const typename STableRow<ItemType>::FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 46–55

```
48 Вызывает this->ConstructInternal(InArgs, InOwnerTableView)
50 Вызывает this->ConstructChildren( InOwnerTableView->TableViewMode, ApplySelectionBorderOuterPadding(InArgs._Padding), WrapContentInSelectionBorder(InArgs._Content.Widget) )
```

<a id="sym-1003529"></a>

## SAssetTagItemTableRow::SetIsDropTarget

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 57 · function

```
void SAssetTagItemTableRow::SetIsDropTarget(const TAttribute<bool> & InIsDropTarget)
```

Выполняет присваивание IsDropTarget из InIsDropTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в IsDropTarget значение InIsDropTarget
```

<a id="sym-1003530"></a>

## SAssetTagItemTableRow::SetContent

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 62 · function

```
void SAssetTagItemTableRow::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 62–65

```
64 Вызывает STableRow<ItemType>::SetContent(WrapContentInSelectionBorder(InContent))
```

<a id="sym-1003531"></a>

## SAssetTagItemTableRow::GetBorder

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 67 · function

```
const FSlateBrush * SAssetTagItemTableRow::GetBorder() const
```

AST · строки 67–75

```
69 Если (IsDropTarget.Get(false))
71   Возвращает &this->Style->InactiveHoveredBrush
74 Возвращает STableRow<ItemType>::GetBorder()
```

<a id="sym-1003532"></a>

## SAssetTagItemTableRow::WrapContentInSelectionBorder

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 78 · function

```
TSharedRef<SWidget> SAssetTagItemTableRow::WrapContentInSelectionBorder(const TSharedRef<SWidget> InContent) const
```

AST · строки 78–87

```
80 Возвращает SNew(SBorder) .Padding(0) .BorderImage(this, &SAssetTagItemTableRow::GetBorder) [ InContent ]
```

<a id="sym-1003533"></a>

## SAssetTagItemTableRow::ApplySelectionBorderOuterPadding

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 89 · function

```
TAttribute<FMargin> SAssetTagItemTableRow::ApplySelectionBorderOuterPadding(const TAttribute<FMargin> & InPadding) const
```

AST · строки 89–106

```
91 Объявляет — const FMargin ExtraPadding = FMargin(0.0f, 0.0f, 0.0f, 1.0f);
93 Если (InPadding.IsBound())
95   Возвращает MakeAttributeLambda([InPadding, ExtraPadding]() { return InPadding.Get() + ExtraPadding; })
100 Иначе
100   Если (InPadding.IsSet())
102     Возвращает InPadding.Get() + ExtraPadding
105 Возвращает ExtraPadding
```

<a id="sym-1003534"></a>

## SAssetTagItemTableRow::ApplySelectionBorderOuterPadding::__anon2e23ab220102

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 96 · function

```
SAssetTagItemTableRow::ApplySelectionBorderOuterPadding::__anon2e23ab220102()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [InPadding, ExtraPadding]
97 Возвращает InPadding.Get() + ExtraPadding
```

<a id="sym-1003535"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 114 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-1003536"></a>

## SAssetTagItem::SLATE_BEGIN_ARGS

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 121 · function

```
SAssetTagItem::SLATE_BEGIN_ARGS(SAssetTagItem)
```

AST · строки 121–124

```
122 Инициализирует — : _ViewMode(EAssetTagItemViewMode::Standard) , _BaseColor(FLinearColor::White)
124 Пустое тело функции.
```

<a id="sym-1003537"></a>

## SAssetTagItem::SLATE_ARGUMENT

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 127 · prototype

```
SAssetTagItem::SLATE_ARGUMENT(EAssetTagItemViewMode,ViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Should this asset tag item use the standard or compact view?
```

<a id="sym-1003538"></a>

## SAssetTagItem::RequestRename

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 176 · function

```
void SAssetTagItem::RequestRename()
```

AST · строки 176–182

```
178 Если (InlineRenameWidget)
180   Вызывает InlineRenameWidget->EnterEditingMode()
```

<a id="sym-1003539"></a>

## SAssetTagItem::GetAssetTagBrightColor

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 185 · function

```
FLinearColor SAssetTagItem::GetAssetTagBrightColor() const
```

AST · строки 185–188

```
187 Возвращает BaseColor.Get(FLinearColor::White).CopyWithNewOpacity(0.3f)
```

<a id="sym-1003540"></a>

## SAssetTagItem::GetAssetTagDullColor

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 190 · function

```
FLinearColor SAssetTagItem::GetAssetTagDullColor() const
```

AST · строки 190–193

```
192 Возвращает BaseColor.Get(FLinearColor::White).CopyWithNewOpacity(0.1f)
```

<a id="sym-1003541"></a>

## SAssetTagItem::GetAssetTagDisabledColor

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 195 · function

```
FLinearColor SAssetTagItem::GetAssetTagDisabledColor() const
```

AST · строки 195–198

```
197 Возвращает BaseColor.Get(FLinearColor::White).CopyWithNewOpacity(0.04f)
```

<a id="sym-1003542"></a>

## SAssetTagItem::GetCheckBoxTooltipText

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 200 · function

```
FText SAssetTagItem::GetCheckBoxTooltipText() const
```

AST · строки 200–207

```
202 Возвращает CheckBox && CheckBox->IsEnabled() ? CheckBox->IsChecked() ? NSLOCTEXT("AssetTagsEditor", "RemoveAssetSelectionFromAssetTagItem", "Untag the current asset selection") : NSLOCTEXT("AssetTagsEditor", "AddAssetSelectionToAssetTagItem", "Tag the current asset selection") : FText::GetEmpty()
```

<a id="sym-1003543"></a>

## SAssetTagItem::GetCountBackgroundColor

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 209 · function

```
FSlateColor SAssetTagItem::GetCountBackgroundColor() const
```

Возвращает результат GetAssetTagBrightColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает GetAssetTagBrightColor()
```

<a id="sym-1003544"></a>

## SAssetTagItem::GetWarningIconVisibility

Source/Editor/AssetTagsEditor/Public/SAssetTagItem.h, строка 214 · function

```
EVisibility SAssetTagItem::GetWarningIconVisibility() const
```

AST · строки 214–220

```
216 Объявляет — FText WarningTextValue = WarningText.Get(FText::GetEmpty());
217 Возвращает WarningTextValue.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1003545"></a>

## UAudioEditorPerProjectUserSettings::GetCategoryName

Source/Editor/AudioEditor/Classes/AudioEditorPerProjectUserSettings.h, строка 28 · function

```
FName UAudioEditorPerProjectUserSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "General". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("General")
```

<a id="sym-1003546"></a>

## FAudioPlatform::FAudioPlatform

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 40 · prototype

```
FAudioPlatform::FAudioPlatform()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1003547"></a>

## FAudioPlatform::FAudioPlatform

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 42 · function

```
FAudioPlatform::FAudioPlatform(const FString & InDisplayName,const FString & InModuleName)
```

AST · строки 42–45

```
43 Инициализирует — : DisplayName(InDisplayName) , ModuleName(InModuleName)
45 Пустое тело функции.
```

<a id="sym-1003548"></a>

## FAudioPlatform::operator <

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 47 · function

```
bool FAudioPlatform::operator <(const FAudioPlatform & Other) const
```

Результат определяет оператор < для левого операнда DisplayName и правого операнда Other.DisplayName.

AST · строки 47–50

```
49 Возвращает DisplayName < Other.DisplayName
```

<a id="sym-1003549"></a>

## UAudioEditorSettings::SetUseAudioAttenuation

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 106 · prototype

```
UE_API void UAudioEditorSettings::SetUseAudioAttenuation(bool bInUseAudioAttenuation)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004050)

Комментарий исходника

```
Set and apply, whether audio attenuation is used for non-game worlds
```

<a id="sym-1003550"></a>

## UAudioEditorSettings::IsUsingAudioAttenuation

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 109 · function

```
bool UAudioEditorSettings::IsUsingAudioAttenuation() const
```

AST · строки 109–109

```
109 Возвращает bUseAudioAttenuation
```

<a id="sym-1003551"></a>

## UAudioEditorSettings::GetCategoryName

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 112 · function

```
FName UAudioEditorSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "General". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает TEXT("General")
```

<a id="sym-1003552"></a>

## UAudioEditorSettings::PostEditChangeProperty

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 116 · prototype

```
UE_API void UAudioEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004048)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-1003553"></a>

## UAudioEditorSettings::PostInitProperties

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 117 · prototype

```
UE_API void UAudioEditorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004047)

<a id="sym-1003554"></a>

## UAudioEditorSettings::RebuildSoundContextMenuSections

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 120 · prototype

```
UE_API void UAudioEditorSettings::RebuildSoundContextMenuSections() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004049)

<a id="sym-1003555"></a>

## UAudioEditorSettings::GetAllowedMenuPositions

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 123 · prototype

```
TArray<FName> UAudioEditorSettings::GetAllowedMenuPositions()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004045)

<a id="sym-1003556"></a>

## UAudioEditorSettings::ApplyAttenuationForAllAudioDevices

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 128 · prototype

```
UE_API void UAudioEditorSettings::ApplyAttenuationForAllAudioDevices()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004051)

Комментарий исходника

```
Apply non-game world attenuation setting for all AudioDevices.
```

<a id="sym-1003557"></a>

## UAudioEditorSettings::ApplyAttenuationForAudioDevice

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 131 · prototype

```
UE_API void UAudioEditorSettings::ApplyAttenuationForAudioDevice(Audio::FDeviceId InDeviceID)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004052)

Комментарий исходника

```
Apply non-game world attenuation setting for AudioDevice with given ID.
```

<a id="sym-1003558"></a>

## FAudioOutputDeviceCustomization::MakeInstance

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 137 · prototype

```
TSharedRef<IDetailCustomization> FAudioOutputDeviceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004053)

<a id="sym-1003559"></a>

## FAudioOutputDeviceCustomization::FAudioOutputDeviceCustomization

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 139 · prototype

```
FAudioOutputDeviceCustomization::FAudioOutputDeviceCustomization()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004054)

<a id="sym-1003560"></a>

## FAudioOutputDeviceCustomization::CustomizeDetails

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 143 · prototype

```
void FAudioOutputDeviceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004057)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-1003561"></a>

## FAudioOutputDeviceCustomization::IsDeviceSettingsEnabled

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 146 · prototype

```
bool FAudioOutputDeviceCustomization::IsDeviceSettingsEnabled()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004066)

<a id="sym-1003562"></a>

## FAudioOutputDeviceCustomization::GetAvailableAudioOutputDevices

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 161 · prototype

```
TArray<Audio::FAudioPlatformDeviceInfo> FAudioOutputDeviceCustomization::GetAvailableAudioOutputDevices()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004067)

<a id="sym-1003563"></a>

## FAudioOutputDeviceCustomization::GetDeviceInfo

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 162 · prototype

```
Audio::FAudioPlatformDeviceInfo FAudioOutputDeviceCustomization::GetDeviceInfo(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004069)

<a id="sym-1003564"></a>

## FAudioOutputDeviceCustomization::FindDefaultOutputDevice

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 163 · prototype

```
TOptional<Audio::FAudioPlatformDeviceInfo> FAudioOutputDeviceCustomization::FindDefaultOutputDevice()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004068)

<a id="sym-1003565"></a>

## FAudioOutputDeviceCustomization::GetDeviceNameForDeviceId

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 164 · prototype

```
FString FAudioOutputDeviceCustomization::GetDeviceNameForDeviceId(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004070)

<a id="sym-1003566"></a>

## FAudioOutputDeviceCustomization::GetCurrentAudioMixerDeviceName

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 165 · prototype

```
FString FAudioOutputDeviceCustomization::GetCurrentAudioMixerDeviceName()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004071)

<a id="sym-1003567"></a>

## FAudioOutputDeviceCustomization::SetIsListeningForDeviceEvents

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 166 · prototype

```
void FAudioOutputDeviceCustomization::SetIsListeningForDeviceEvents(bool bInListeningForDeviceEvents)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004072)

<a id="sym-1003568"></a>

## FAudioOutputDeviceCustomization::RequestDeviceSwap

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 167 · prototype

```
void FAudioOutputDeviceCustomization::RequestDeviceSwap(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004073)

<a id="sym-1003569"></a>

## FAudioOutputDeviceCustomization::IsAggregateHardwareDeviceId

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 168 · prototype

```
bool FAudioOutputDeviceCustomization::IsAggregateHardwareDeviceId(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004074)

<a id="sym-1003570"></a>

## FAudioOutputDeviceCustomization::AddPlatformRow

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 170 · prototype

```
void FAudioOutputDeviceCustomization::AddPlatformRow(IDetailCategoryBuilder & Category,const IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004062)

<a id="sym-1003571"></a>

## FAudioOutputDeviceCustomization::OnGenerateDeviceMenu

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 171 · prototype

```
TSharedRef<SWidget> FAudioOutputDeviceCustomization::OnGenerateDeviceMenu()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004075)

<a id="sym-1003572"></a>

## FAudioOutputDeviceCustomization::MenuItemDeviceSelected

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 172 · prototype

```
void FAudioOutputDeviceCustomization::MenuItemDeviceSelected(Audio::FAudioPlatformDeviceInfo InDeviceInfo)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004076)

<a id="sym-1003573"></a>

## FAudioOutputDeviceCustomization::Tick

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 173 · prototype

```
bool FAudioOutputDeviceCustomization::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004056)

<a id="sym-1003574"></a>

## FAudioOutputDeviceCustomization::GetCurrentBackendName

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 174 · prototype

```
TSharedPtr<FString> FAudioOutputDeviceCustomization::GetCurrentBackendName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004077)

<a id="sym-1003575"></a>

## FAudioOutputDeviceCustomization::SetCurrentBackendName

Source/Editor/AudioEditor/Classes/AudioEditorSettings.h, строка 175 · prototype

```
void FAudioOutputDeviceCustomization::SetCurrentBackendName(const FString & InBackendName)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004079)

<a id="sym-1003576"></a>

## UAudioBusFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/AudioBusFactory.h, строка 25 · prototype

```
UObject * UAudioBusFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004120)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003577"></a>

## UAudioBusFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/AudioBusFactory.h, строка 26 · prototype

```
bool UAudioBusFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004121)

<a id="sym-1003578"></a>

## UDialogueVoiceFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/DialogueVoiceFactory.h, строка 27 · prototype

```
UObject * UDialogueVoiceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004123)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003579"></a>

## UDialogueWaveFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/DialogueWaveFactory.h, строка 30 · prototype

```
UObject * UDialogueWaveFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004125)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003580"></a>

## UReimportSoundFactory::CanReimport

Source/Editor/AudioEditor/Classes/Factories/ReimportSoundFactory.h, строка 28 · prototype

```
bool UReimportSoundFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004127)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1003581"></a>

## UReimportSoundFactory::SetReimportPaths

Source/Editor/AudioEditor/Classes/Factories/ReimportSoundFactory.h, строка 29 · prototype

```
void UReimportSoundFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004128)

<a id="sym-1003582"></a>

## UReimportSoundFactory::Reimport

Source/Editor/AudioEditor/Classes/Factories/ReimportSoundFactory.h, строка 30 · prototype

```
EReimportResult::Type UReimportSoundFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004129)

<a id="sym-1003583"></a>

## UReimportSoundFactory::GetPriority

Source/Editor/AudioEditor/Classes/Factories/ReimportSoundFactory.h, строка 31 · prototype

```
int32 UReimportSoundFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004130)

<a id="sym-1003584"></a>

## UReimportSoundFactory::CleanUp

Source/Editor/AudioEditor/Classes/Factories/ReimportSoundFactory.h, строка 35 · prototype

```
void UReimportSoundFactory::CleanUp()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004131)

Комментарий исходника

```
~ Being UFactory Interface
```

<a id="sym-1003585"></a>

## UReverbEffectFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/ReverbEffectFactory.h, строка 27 · prototype

```
UObject * UReverbEffectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004133)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003586"></a>

## USoundAttenuationFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundAttenuationFactory.h, строка 27 · prototype

```
UObject * USoundAttenuationFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004135)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003587"></a>

## USoundClassFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundClassFactory.h, строка 28 · prototype

```
UObject * USoundClassFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004137)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003588"></a>

## USoundConcurrencyFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundConcurrencyFactory.h, строка 27 · prototype

```
UObject * USoundConcurrencyFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004139)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-1003589"></a>

## USoundCueFactoryNew::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundCueFactoryNew.h, строка 36 · prototype

```
UObject * USoundCueFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004141)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003590"></a>

## USoundCueFactoryNew::InsertRandomNode

Source/Editor/AudioEditor/Classes/Factories/SoundCueFactoryNew.h, строка 57 · prototype

```
USoundNodeRandom * USoundCueFactoryNew::InsertRandomNode(USoundCue * SoundCue,int32 NodePosX,int32 NodePosY)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004142)

<a id="sym-1003591"></a>

## USoundCueFactoryNew::CreateSoundPlayerNode

Source/Editor/AudioEditor/Classes/Factories/SoundCueFactoryNew.h, строка 58 · prototype

```
USoundNode * USoundCueFactoryNew::CreateSoundPlayerNode(USoundCue * SoundCue,UObject * SoundObject,int32 NodePosX,int32 NodePosY)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004143)

<a id="sym-1003592"></a>

## USoundFactory::FactoryCreateBinary

Source/Editor/AudioEditor/Classes/Factories/SoundFactory.h, строка 55 · prototype

```
UObject * USoundFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * FileType,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004148)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003593"></a>

## USoundFactory::SuppressImportDialogs

Source/Editor/AudioEditor/Classes/Factories/SoundFactory.h, строка 62 · prototype

```
void USoundFactory::SuppressImportDialogs()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004153)

Комментарий исходника

```
Suppresses all dialogs pertaining to importing using factory
```

<a id="sym-1003594"></a>

## USoundFactory::CleanUp

Source/Editor/AudioEditor/Classes/Factories/SoundFactory.h, строка 64 · prototype

```
void USoundFactory::CleanUp()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004155)

<a id="sym-1003595"></a>

## USoundFactory::UpdateTemplate

Source/Editor/AudioEditor/Classes/Factories/SoundFactory.h, строка 75 · prototype

```
void USoundFactory::UpdateTemplate()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004154)

<a id="sym-1003596"></a>

## USoundFactory::CreateObject

Source/Editor/AudioEditor/Classes/Factories/SoundFactory.h, строка 80 · prototype

```
UObject * USoundFactory::CreateObject(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * FileType,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004149)

<a id="sym-1003597"></a>

## USoundMixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundMixFactory.h, строка 24 · prototype

```
UObject * USoundMixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004159)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003598"></a>

## USoundSourceBusFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSourceBusFactory.h, строка 25 · prototype

```
UObject * USoundSourceBusFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004161)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003599"></a>

## USoundSourceBusFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSourceBusFactory.h, строка 26 · prototype

```
bool USoundSourceBusFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004162)

<a id="sym-1003600"></a>

## USoundSourceEffectFactory::ConfigureProperties

Source/Editor/AudioEditor/Classes/Factories/SoundSourceEffectFactory.h, строка 29 · prototype

```
bool USoundSourceEffectFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004164)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003601"></a>

## USoundSourceEffectFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSourceEffectFactory.h, строка 30 · prototype

```
UObject * USoundSourceEffectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004165)

<a id="sym-1003602"></a>

## USoundSourceEffectFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSourceEffectFactory.h, строка 31 · prototype

```
bool USoundSourceEffectFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004166)

<a id="sym-1003603"></a>

## USoundSourceEffectChainFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSourceEffectFactory.h, строка 41 · prototype

```
UObject * USoundSourceEffectChainFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004168)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003604"></a>

## USoundSourceEffectChainFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSourceEffectFactory.h, строка 42 · prototype

```
bool USoundSourceEffectChainFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004169)

<a id="sym-1003605"></a>

## USoundSubmixEffectFactory::ConfigureProperties

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixEffectFactory.h, строка 29 · prototype

```
bool USoundSubmixEffectFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004171)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003606"></a>

## USoundSubmixEffectFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixEffectFactory.h, строка 30 · prototype

```
UObject * USoundSubmixEffectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004172)

<a id="sym-1003607"></a>

## USoundSubmixEffectFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixEffectFactory.h, строка 31 · prototype

```
bool USoundSubmixEffectFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004173)

<a id="sym-1003608"></a>

## USoundSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 27 · prototype

```
UE_API UObject * USoundSubmixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004175)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003609"></a>

## USoundSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 28 · prototype

```
UE_API bool USoundSubmixFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004176)

<a id="sym-1003610"></a>

## USoundfieldSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 38 · prototype

```
UE_API UObject * USoundfieldSubmixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004178)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003611"></a>

## USoundfieldSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 39 · prototype

```
UE_API bool USoundfieldSubmixFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004179)

<a id="sym-1003612"></a>

## UEndpointSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 49 · prototype

```
UE_API UObject * UEndpointSubmixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004181)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003613"></a>

## UEndpointSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 50 · prototype

```
UE_API bool UEndpointSubmixFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004182)

<a id="sym-1003614"></a>

## USoundfieldEndpointSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 60 · prototype

```
UE_API UObject * USoundfieldEndpointSubmixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004184)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1003615"></a>

## USoundfieldEndpointSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Classes/Factories/SoundSubmixFactory.h, строка 61 · prototype

```
UE_API bool USoundfieldEndpointSubmixFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004185)

<a id="sym-1003616"></a>

## USoundClassGraph::SetRootSoundClass

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 27 · prototype

```
void USoundClassGraph::SetRootSoundClass(class USoundClass * InSoundClass)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004361)

Комментарий исходника

```
Set the SoundClass which forms the root of this graph
```

<a id="sym-1003617"></a>

## USoundClassGraph::GetRootSoundClass

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 31 · prototype

```
class:USoundClass * USoundClassGraph::GetRootSoundClass() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004362)

Комментарий исходника

```
Get the SoundClass which forms the root of this graph
```

<a id="sym-1003618"></a>

## USoundClassGraph::RebuildGraph

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 35 · prototype

```
void USoundClassGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004363)

Комментарий исходника

```
Completely rebuild the graph from the root, removing all old nodes
```

<a id="sym-1003619"></a>

## USoundClassGraph::AddDroppedSoundClasses

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 43 · prototype

```
void USoundClassGraph::AddDroppedSoundClasses(const TArray<class USoundClass * > & SoundClasses,int32 NodePosX,int32 NodePosY)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004364)

Комментарий исходника

```
Display SoundClasses (and all of their children) that have been dragged onto the editor

@param	SoundClasses	SoundClasses not already represented on the graph
@param	NodePosX		X coordinate classes were dropped at
@param	NodePosY		Y coordinate classes were dropped at
```

<a id="sym-1003620"></a>

## USoundClassGraph::AddNewSoundClass

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 54 · prototype

```
void USoundClassGraph::AddNewSoundClass(UEdGraphPin * FromPin,class USoundClass * SoundClass,int32 NodePosX,int32 NodePosY,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004365)

Комментарий исходника

```
Display a new SoundClass that has just been created using the editor

@param	FromPin		The Pin that was dragged from to create the SoundClass (may be NULL)
@param	SoundClass	The newly created SoundClass
@param	NodePosX	X coordinate new class was created at
@param	NodePosY	Y coordinate new class was created at
@param bSelectNewNode	Whether or not to select the new node being created
```

<a id="sym-1003621"></a>

## USoundClassGraph::IsClassDisplayed

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 58 · prototype

```
bool USoundClassGraph::IsClassDisplayed(class USoundClass * SoundClass) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004366)

Комментарий исходника

```
Checks whether a SoundClass is already represented on this graph
```

<a id="sym-1003622"></a>

## USoundClassGraph::LinkSoundClasses

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 62 · prototype

```
void USoundClassGraph::LinkSoundClasses()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004367)

Комментарий исходника

```
Use this graph to re-link all of the SoundClasses it represents after a change in linkage
```

<a id="sym-1003623"></a>

## USoundClassGraph::RefreshGraphLinks

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 66 · prototype

```
void USoundClassGraph::RefreshGraphLinks()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004368)

Комментарий исходника

```
Re-link all of the nodes in this graph after a change to SoundClass linkage
```

<a id="sym-1003624"></a>

## USoundClassGraph::RecursivelyRemoveNodes

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 70 · prototype

```
void USoundClassGraph::RecursivelyRemoveNodes(const TSet<class UObject * > NodesToRemove)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004369)

Комментарий исходника

```
Recursively remove a set of nodes from this graph and re-link SoundClasses afterwards
```

<a id="sym-1003625"></a>

## USoundClassGraph::ConstructNodes

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 82 · prototype

```
int32 USoundClassGraph::ConstructNodes(class USoundClass * SoundClass,int32 NodePosX,int32 NodePosY,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004370)

Комментарий исходника

```
Construct Nodes to represent a SoundClass and all of its children

@param	SoundClass	The SoundClass to represent
@param	NodePosX	X coordinate to place first node at
@param	NodePosY	Y coordinate to place first node at
@param bSelectNewNode	Whether or not to select the new node being created
@return	Total height of all constructed nodes (used to arrange multiple new nodes)
```

<a id="sym-1003626"></a>

## USoundClassGraph::RecursivelyGatherChildCounts

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 90 · prototype

```
int32 USoundClassGraph::RecursivelyGatherChildCounts(class USoundClass * ParentClass,TMap<class USoundClass *,int32> & OutChildCounts)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004371)

Комментарий исходника

```
Recursively build a map of child counts for each SoundClass to arrange them correctly

@param	ParentClass		The class we are getting child counts for
@param	OutChildCounts	Map of child counts
@return	Total child count for ParentClass
```

<a id="sym-1003627"></a>

## USoundClassGraph::RecursivelyConstructChildNodes

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 99 · prototype

```
int32 USoundClassGraph::RecursivelyConstructChildNodes(class USoundClassGraphNode * ParentNode,const TMap<class USoundClass *,int32> & InChildCounts,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004372)

Комментарий исходника

```
Recursively Construct Nodes to represent the children of a SoundClass

@param	ParentNode		The Node we are constructing children for
@param	InChildCounts	Map of child counts
@param bSelectNewNode	Whether or not to select the new node being created
@return	Total height of constructed nodes (used to arrange next new node)
```

<a id="sym-1003628"></a>

## USoundClassGraph::RecursivelyRemoveNode

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 103 · prototype

```
void USoundClassGraph::RecursivelyRemoveNode(class USoundClassGraphNode * ParentNode)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004373)

Комментарий исходника

```
Recursively remove a node and its children from the graph
```

<a id="sym-1003629"></a>

## USoundClassGraph::RemoveAllNodes

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 107 · prototype

```
void USoundClassGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004374)

Комментарий исходника

```
Remove all Nodes from the graph
```

<a id="sym-1003630"></a>

## USoundClassGraph::CreateNode

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 117 · prototype

```
class:USoundClassGraphNode * USoundClassGraph::CreateNode(class USoundClass * SoundClass,int32 NodePosX,int32 NodePosY,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004375)

Комментарий исходника

```
Create a new node to represent a SoundClass

@param	SoundClass	The SoundClass to represent
@param	NodePosX	X coordinate to place node at
@param	NodePosY	Y coordinate to place node at
@param bSelectNewNode	Whether or not to select the new node being created
@return	Either a new node or an existing node representing the class
```

<a id="sym-1003631"></a>

## USoundClassGraph::FindExistingNode

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraph.h, строка 121 · prototype

```
class:USoundClassGraphNode * USoundClassGraph::FindExistingNode(class USoundClass * SoundClass) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004376)

Комментарий исходника

```
Find an existing node that represents a given SoundClass
```

<a id="sym-1003632"></a>

## USoundClassGraphNode::GetChildPin

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 30 · function

```
UEdGraphPin * USoundClassGraphNode::GetChildPin() const
```

AST · строки 30–30

```
30 Возвращает ChildPin
```

<a id="sym-1003633"></a>

## USoundClassGraphNode::GetParentPin

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 32 · function

```
UEdGraphPin * USoundClassGraphNode::GetParentPin() const
```

AST · строки 32–32

```
32 Возвращает ParentPin
```

<a id="sym-1003634"></a>

## USoundClassGraphNode::CheckRepresentsSoundClass

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 34 · prototype

```
bool USoundClassGraphNode::CheckRepresentsSoundClass()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004378)

Комментарий исходника

```
Check whether the children of this node match the SoundClass it is representing
```

<a id="sym-1003635"></a>

## USoundClassGraphNode::GetNodeTitleColor

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 37 · prototype

```
FLinearColor USoundClassGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004379)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1003636"></a>

## USoundClassGraphNode::AllocateDefaultPins

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 38 · prototype

```
void USoundClassGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004380)

<a id="sym-1003637"></a>

## USoundClassGraphNode::AutowireNewNode

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 39 · prototype

```
void USoundClassGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004381)

<a id="sym-1003638"></a>

## USoundClassGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 40 · prototype

```
bool USoundClassGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004382)

<a id="sym-1003639"></a>

## USoundClassGraphNode::GetNodeTitle

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 41 · prototype

```
FText USoundClassGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004383)

<a id="sym-1003640"></a>

## USoundClassGraphNode::CanUserDeleteNode

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphNode.h, строка 42 · prototype

```
bool USoundClassGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004384)

<a id="sym-1003641"></a>

## FSoundClassGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 33 · prototype

```
FSoundClassGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1003642"></a>

## FSoundClassGraphSchemaAction_NewNode::StaticGetTypeId

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 36 · function

```
FName FSoundClassGraphSchemaAction_NewNode::StaticGetTypeId()
```

AST · строки 36–36

```
36 Объявляет — static FName Type("FSoundClassGraphSchemaAction_NewNode");
36 Возвращает Type
```

<a id="sym-1003643"></a>

## FSoundClassGraphSchemaAction_NewNode::FSoundClassGraphSchemaAction_NewNode

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 38 · function

```
FSoundClassGraphSchemaAction_NewNode::FSoundClassGraphSchemaAction_NewNode()
```

AST · строки 38–41

```
39 Инициализирует — : FEdGraphSchemaAction() , NewSoundClassName(TEXT("ClassName"))
41 Пустое тело функции.
```

<a id="sym-1003644"></a>

## FSoundClassGraphSchemaAction_NewNode::FSoundClassGraphSchemaAction_NewNode

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 43 · function

```
FSoundClassGraphSchemaAction_NewNode::FSoundClassGraphSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 43–46

```
44 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , NewSoundClassName(TEXT("ClassName"))
46 Пустое тело функции.
```

<a id="sym-1003645"></a>

## FSoundClassGraphSchemaAction_NewNode::GetTypeId

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 49 · function

```
FName FSoundClassGraphSchemaAction_NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает StaticGetTypeId()
```

<a id="sym-1003646"></a>

## FSoundClassGraphSchemaAction_NewNode::PerformAction

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 50 · prototype

```
UE_API UEdGraphNode * FSoundClassGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004385)

<a id="sym-1003647"></a>

## USoundClassGraphSchema::ConnectionCausesLoop

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 63 · prototype

```
bool USoundClassGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004387)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-1003648"></a>

## USoundClassGraphSchema::GetGraphContextActions

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 66 · prototype

```
void USoundClassGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004388)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-1003649"></a>

## USoundClassGraphSchema::GetContextMenuActions

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 67 · prototype

```
void USoundClassGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004389)

<a id="sym-1003650"></a>

## USoundClassGraphSchema::GetParentContextMenuName

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 68 · function

```
FName USoundClassGraphSchema::GetParentContextMenuName() const
```

AST · строки 68–68

```
68 Возвращает NAME_None
```

<a id="sym-1003651"></a>

## USoundClassGraphSchema::CanCreateConnection

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 69 · prototype

```
const FPinConnectionResponse USoundClassGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004390)

<a id="sym-1003652"></a>

## USoundClassGraphSchema::TryCreateConnection

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 70 · prototype

```
bool USoundClassGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004391)

<a id="sym-1003653"></a>

## USoundClassGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 71 · prototype

```
bool USoundClassGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004392)

<a id="sym-1003654"></a>

## USoundClassGraphSchema::GetPinTypeColor

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 72 · prototype

```
FLinearColor USoundClassGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004393)

<a id="sym-1003655"></a>

## USoundClassGraphSchema::BreakNodeLinks

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 73 · prototype

```
void USoundClassGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004394)

<a id="sym-1003656"></a>

## USoundClassGraphSchema::BreakPinLinks

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 74 · prototype

```
void USoundClassGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004395)

<a id="sym-1003657"></a>

## USoundClassGraphSchema::BreakSinglePinLink

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 75 · prototype

```
void USoundClassGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004396)

<a id="sym-1003658"></a>

## USoundClassGraphSchema::DroppedAssetsOnGraph

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 76 · prototype

```
void USoundClassGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004397)

<a id="sym-1003659"></a>

## USoundClassGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/AudioEditor/Classes/SoundClassGraph/SoundClassGraphSchema.h, строка 77 · prototype

```
void USoundClassGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004398)

<a id="sym-1003660"></a>

## USoundCueGraph::GetSoundCue

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraph.h, строка 20 · prototype

```
class:USoundCue * USoundCueGraph::GetSoundCue() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004569)

Комментарий исходника

```
Returns the SoundCue that contains this graph
```

<a id="sym-1003661"></a>

## USoundCueGraphNode::SetSoundNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 31 · prototype

```
void USoundCueGraphNode::SetSoundNode(USoundNode * InSoundNode)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004585)

Комментарий исходника

```
Set the SoundNode this represents (also assigns this to the SoundNode in Editor)
```

<a id="sym-1003662"></a>

## USoundCueGraphNode::PostCopyNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 33 · prototype

```
void USoundCueGraphNode::PostCopyNode()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004593)

Комментарий исходника

```
Fix up the node's owner after being copied
```

<a id="sym-1003663"></a>

## USoundCueGraphNode::CreateInputPin

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 35 · prototype

```
void USoundCueGraphNode::CreateInputPin()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004586)

Комментарий исходника

```
Create a new input pin for this node
```

<a id="sym-1003664"></a>

## USoundCueGraphNode::AddInputPin

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 37 · prototype

```
void USoundCueGraphNode::AddInputPin()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004587)

Комментарий исходника

```
Add an input pin to this node and recompile the SoundCue
```

<a id="sym-1003665"></a>

## USoundCueGraphNode::RemoveInputPin

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 39 · prototype

```
void USoundCueGraphNode::RemoveInputPin(UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004588)

Комментарий исходника

```
Remove a specific input pin from this node and recompile the SoundCue
```

<a id="sym-1003666"></a>

## USoundCueGraphNode::EstimateNodeWidth

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 41 · prototype

```
int32 USoundCueGraphNode::EstimateNodeWidth() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004589)

Комментарий исходника

```
Estimate the width of this Node from the length of its title
```

<a id="sym-1003667"></a>

## USoundCueGraphNode::CanAddInputPin

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 43 · prototype

```
bool USoundCueGraphNode::CanAddInputPin() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004590)

Комментарий исходника

```
Checks whether an input can be added to this node
```

<a id="sym-1003668"></a>

## USoundCueGraphNode::CreateInputPins

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 47 · prototype

```
void USoundCueGraphNode::CreateInputPins()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004597)

Комментарий исходника

```
USoundCueGraphNode_Base interface
```

<a id="sym-1003669"></a>

## USoundCueGraphNode::GetNodeTitle

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 51 · prototype

```
FText USoundCueGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004591)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1003670"></a>

## USoundCueGraphNode::PrepareForCopying

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 52 · prototype

```
void USoundCueGraphNode::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004592)

<a id="sym-1003671"></a>

## USoundCueGraphNode::GetNodeContextMenuActions

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 53 · prototype

```
void USoundCueGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004598)

<a id="sym-1003672"></a>

## USoundCueGraphNode::GetTooltipText

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 54 · prototype

```
FText USoundCueGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004600)

<a id="sym-1003673"></a>

## USoundCueGraphNode::GetDocumentationExcerptName

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 55 · prototype

```
FString USoundCueGraphNode::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004601)

<a id="sym-1003674"></a>

## USoundCueGraphNode::PostLoad

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 59 · prototype

```
void USoundCueGraphNode::PostLoad()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004584)

Комментарий исходника

```
UObject interface
```

<a id="sym-1003675"></a>

## USoundCueGraphNode::PostEditImport

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 60 · prototype

```
void USoundCueGraphNode::PostEditImport()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004594)

<a id="sym-1003676"></a>

## USoundCueGraphNode::PostDuplicate

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 61 · prototype

```
void USoundCueGraphNode::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004595)

<a id="sym-1003677"></a>

## USoundCueGraphNode::ResetSoundNodeOwner

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode.h, строка 66 · prototype

```
void USoundCueGraphNode::ResetSoundNodeOwner()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004596)

Комментарий исходника

```
Make sure the soundnode is owned by the SoundCue
```

<a id="sym-1003678"></a>

## USoundCueGraphNode_Base::CreateInputPins

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 26 · function

```
void USoundCueGraphNode_Base::CreateInputPins()
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1003679"></a>

## USoundCueGraphNode_Base::IsRootNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 28 · function

```
bool USoundCueGraphNode_Base::IsRootNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1003680"></a>

## USoundCueGraphNode_Base::GetOutputPin

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 31 · prototype

```
class:UEdGraphPin * USoundCueGraphNode_Base::GetOutputPin()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004604)

Комментарий исходника

```
Get the Output Pin (should only ever be one)
```

<a id="sym-1003681"></a>

## USoundCueGraphNode_Base::GetInputPins

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 33 · prototype

```
void USoundCueGraphNode_Base::GetInputPins(TArray<class UEdGraphPin * > & OutInputPins)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004605)

Комментарий исходника

```
Get all of the Input Pins
```

<a id="sym-1003682"></a>

## USoundCueGraphNode_Base::GetInputPin

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 35 · prototype

```
class:UEdGraphPin * USoundCueGraphNode_Base::GetInputPin(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004606)

Комментарий исходника

```
Get a single Input Pin via its index
```

<a id="sym-1003683"></a>

## USoundCueGraphNode_Base::GetInputCount

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 37 · prototype

```
int32 USoundCueGraphNode_Base::GetInputCount() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004607)

Комментарий исходника

```
Get the current Input Pin count
```

<a id="sym-1003684"></a>

## USoundCueGraphNode_Base::InsertNewNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 46 · prototype

```
void USoundCueGraphNode_Base::InsertNewNode(UEdGraphPin * FromPin,UEdGraphPin * NewLinkPin,TSet<UEdGraphNode * > & OutNodeList)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004608)

Комментарий исходника

```
Handles inserting the node between the FromPin and what the FromPin was original connected to

@param FromPin			The pin this node is being spawned from
@param NewLinkPin		The new pin the FromPin will connect to
@param OutNodeList		Any nodes that are modified will get added to this list for notification purposes
```

<a id="sym-1003685"></a>

## USoundCueGraphNode_Base::AllocateDefaultPins

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 49 · prototype

```
void USoundCueGraphNode_Base::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004609)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-1003686"></a>

## USoundCueGraphNode_Base::ReconstructNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 50 · prototype

```
void USoundCueGraphNode_Base::ReconstructNode()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004610)

<a id="sym-1003687"></a>

## USoundCueGraphNode_Base::AutowireNewNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 51 · prototype

```
void USoundCueGraphNode_Base::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004611)

<a id="sym-1003688"></a>

## USoundCueGraphNode_Base::CanCreateUnderSpecifiedSchema

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 52 · prototype

```
bool USoundCueGraphNode_Base::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004612)

<a id="sym-1003689"></a>

## USoundCueGraphNode_Base::GetDocumentationLink

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Base.h, строка 53 · prototype

```
FString USoundCueGraphNode_Base::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004613)

<a id="sym-1003690"></a>

## USoundCueGraphNode_Root::GetNodeTitleColor

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 23 · prototype

```
FLinearColor USoundCueGraphNode_Root::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004615)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1003691"></a>

## USoundCueGraphNode_Root::GetTooltipText

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 24 · prototype

```
FText USoundCueGraphNode_Root::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004617)

<a id="sym-1003692"></a>

## USoundCueGraphNode_Root::GetNodeTitle

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 25 · prototype

```
FText USoundCueGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004616)

<a id="sym-1003693"></a>

## USoundCueGraphNode_Root::CanUserDeleteNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 26 · function

```
bool USoundCueGraphNode_Root::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1003694"></a>

## USoundCueGraphNode_Root::CanDuplicateNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 27 · function

```
bool USoundCueGraphNode_Root::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1003695"></a>

## USoundCueGraphNode_Root::GetNodeContextMenuActions

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 28 · prototype

```
void USoundCueGraphNode_Root::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004619)

<a id="sym-1003696"></a>

## USoundCueGraphNode_Root::CreateInputPins

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 32 · prototype

```
void USoundCueGraphNode_Root::CreateInputPins()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004618)

Комментарий исходника

```
USoundCueGraphNode_Base interface
```

<a id="sym-1003697"></a>

## USoundCueGraphNode_Root::IsRootNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphNode_Root.h, строка 33 · function

```
bool USoundCueGraphNode_Root::IsRootNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1003698"></a>

## FSoundCueGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 35 · prototype

```
FSoundCueGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1003699"></a>

## FSoundCueGraphSchemaAction_NewNode::FSoundCueGraphSchemaAction_NewNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 42 · function

```
FSoundCueGraphSchemaAction_NewNode::FSoundCueGraphSchemaAction_NewNode()
```

AST · строки 42–45

```
43 Инициализирует — : FEdGraphSchemaAction() , SoundNodeClass(NULL)
45 Пустое тело функции.
```

<a id="sym-1003700"></a>

## FSoundCueGraphSchemaAction_NewNode::FSoundCueGraphSchemaAction_NewNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 47 · function

```
FSoundCueGraphSchemaAction_NewNode::FSoundCueGraphSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 47–50

```
48 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , SoundNodeClass(NULL)
50 Пустое тело функции.
```

<a id="sym-1003701"></a>

## FSoundCueGraphSchemaAction_NewNode::PerformAction

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 54 · prototype

```
UE_API UEdGraphNode * FSoundCueGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004620)

<a id="sym-1003702"></a>

## FSoundCueGraphSchemaAction_NewNode::ConnectToSelectedNodes

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 59 · prototype

```
UE_API void FSoundCueGraphSchemaAction_NewNode::ConnectToSelectedNodes(USoundNode * NewNodeclass,UEdGraph * ParentGraph) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004621)

Комментарий исходника

```
Connects new node to output of selected nodes
```

<a id="sym-1003703"></a>

## FSoundCueGraphSchemaAction_NewFromSelected::GENERATED_USTRUCT_BODY

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 66 · prototype

```
FSoundCueGraphSchemaAction_NewFromSelected::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1003704"></a>

## FSoundCueGraphSchemaAction_NewFromSelected::FSoundCueGraphSchemaAction_NewFromSelected

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 68 · function

```
FSoundCueGraphSchemaAction_NewFromSelected::FSoundCueGraphSchemaAction_NewFromSelected()
```

AST · строки 68–70

```
69 Инициализирует — : FSoundCueGraphSchemaAction_NewNode()
70 Пустое тело функции.
```

<a id="sym-1003705"></a>

## FSoundCueGraphSchemaAction_NewFromSelected::FSoundCueGraphSchemaAction_NewFromSelected

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 72 · function

```
FSoundCueGraphSchemaAction_NewFromSelected::FSoundCueGraphSchemaAction_NewFromSelected(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 72–74

```
73 Инициализирует — : FSoundCueGraphSchemaAction_NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
74 Пустое тело функции.
```

<a id="sym-1003706"></a>

## FSoundCueGraphSchemaAction_NewFromSelected::PerformAction

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 78 · prototype

```
UE_API UEdGraphNode * FSoundCueGraphSchemaAction_NewFromSelected::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004622)

<a id="sym-1003707"></a>

## FSoundCueGraphSchemaAction_NewComment::GENERATED_USTRUCT_BODY

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 86 · prototype

```
FSoundCueGraphSchemaAction_NewComment::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1003708"></a>

## FSoundCueGraphSchemaAction_NewComment::FSoundCueGraphSchemaAction_NewComment

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 88 · function

```
FSoundCueGraphSchemaAction_NewComment::FSoundCueGraphSchemaAction_NewComment()
```

AST · строки 88–90

```
89 Инициализирует — : FEdGraphSchemaAction()
90 Пустое тело функции.
```

<a id="sym-1003709"></a>

## FSoundCueGraphSchemaAction_NewComment::FSoundCueGraphSchemaAction_NewComment

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 92 · function

```
FSoundCueGraphSchemaAction_NewComment::FSoundCueGraphSchemaAction_NewComment(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 92–94

```
93 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
94 Пустое тело функции.
```

<a id="sym-1003710"></a>

## FSoundCueGraphSchemaAction_NewComment::PerformAction

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 98 · prototype

```
UE_API UEdGraphNode * FSoundCueGraphSchemaAction_NewComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004623)

<a id="sym-1003711"></a>

## FSoundCueGraphSchemaAction_Paste::GENERATED_USTRUCT_BODY

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 106 · prototype

```
FSoundCueGraphSchemaAction_Paste::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1003712"></a>

## FSoundCueGraphSchemaAction_Paste::FSoundCueGraphSchemaAction_Paste

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 108 · function

```
FSoundCueGraphSchemaAction_Paste::FSoundCueGraphSchemaAction_Paste()
```

AST · строки 108–110

```
109 Инициализирует — : FEdGraphSchemaAction()
110 Пустое тело функции.
```

<a id="sym-1003713"></a>

## FSoundCueGraphSchemaAction_Paste::FSoundCueGraphSchemaAction_Paste

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 112 · function

```
FSoundCueGraphSchemaAction_Paste::FSoundCueGraphSchemaAction_Paste(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 112–114

```
113 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
114 Пустое тело функции.
```

<a id="sym-1003714"></a>

## FSoundCueGraphSchemaAction_Paste::PerformAction

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 118 · prototype

```
UE_API UEdGraphNode * FSoundCueGraphSchemaAction_Paste::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004624)

<a id="sym-1003715"></a>

## USoundCueGraphSchema::ConnectionCausesLoop

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 128 · prototype

```
bool USoundCueGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004627)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-1003716"></a>

## USoundCueGraphSchema::GetPaletteActions

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 131 · prototype

```
void USoundCueGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004628)

Комментарий исходника

```
Helper method to add items valid to the palette list
```

<a id="sym-1003717"></a>

## USoundCueGraphSchema::TryConnectNodes

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 134 · prototype

```
void USoundCueGraphSchema::TryConnectNodes(const TArray<USoundNode * > & OutputNodes,USoundNode * InputNode) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004629)

Комментарий исходника

```
Attempts to connect the output of multiple nodes to the inputs of a single one
```

<a id="sym-1003718"></a>

## USoundCueGraphSchema::GetGraphContextActions

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 137 · prototype

```
void USoundCueGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004630)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-1003719"></a>

## USoundCueGraphSchema::GetContextMenuActions

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 138 · prototype

```
void USoundCueGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004631)

<a id="sym-1003720"></a>

## USoundCueGraphSchema::CreateDefaultNodesForGraph

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 139 · prototype

```
void USoundCueGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004632)

<a id="sym-1003721"></a>

## USoundCueGraphSchema::CanCreateConnection

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 140 · prototype

```
const FPinConnectionResponse USoundCueGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004633)

<a id="sym-1003722"></a>

## USoundCueGraphSchema::TryCreateConnection

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 141 · prototype

```
bool USoundCueGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004634)

<a id="sym-1003723"></a>

## USoundCueGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 142 · prototype

```
bool USoundCueGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004635)

<a id="sym-1003724"></a>

## USoundCueGraphSchema::GetPinTypeColor

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 143 · prototype

```
FLinearColor USoundCueGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004636)

<a id="sym-1003725"></a>

## USoundCueGraphSchema::BreakNodeLinks

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 144 · prototype

```
void USoundCueGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004637)

<a id="sym-1003726"></a>

## USoundCueGraphSchema::BreakPinLinks

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 145 · prototype

```
void USoundCueGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004638)

<a id="sym-1003727"></a>

## USoundCueGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 146 · prototype

```
void USoundCueGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004639)

<a id="sym-1003728"></a>

## USoundCueGraphSchema::DroppedAssetsOnGraph

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 147 · prototype

```
void USoundCueGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004640)

<a id="sym-1003729"></a>

## USoundCueGraphSchema::DroppedAssetsOnNode

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 148 · prototype

```
void USoundCueGraphSchema::DroppedAssetsOnNode(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004641)

<a id="sym-1003730"></a>

## USoundCueGraphSchema::GetNodeSelectionCount

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 149 · prototype

```
int32 USoundCueGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004644)

<a id="sym-1003731"></a>

## USoundCueGraphSchema::GetCreateCommentAction

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 150 · prototype

```
TSharedPtr<FEdGraphSchemaAction> USoundCueGraphSchema::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004645)

<a id="sym-1003732"></a>

## USoundCueGraphSchema::UpdateSoundNodeList

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 154 · prototype

```
void USoundCueGraphSchema::UpdateSoundNodeList(const SSoundCuePalette::FSoundNodeFilterData &)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004626)

Комментарий исходника

```
Update list of component classes
```

<a id="sym-1003733"></a>

## USoundCueGraphSchema::GetAllSoundNodeActions

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 158 · prototype

```
void USoundCueGraphSchema::GetAllSoundNodeActions(FGraphActionMenuBuilder & ActionMenuBuilder,bool bShowSelectedActions) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004642)

Комментарий исходника

```
Adds actions for creating every type of SoundNode
```

<a id="sym-1003734"></a>

## USoundCueGraphSchema::GetCommentAction

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 160 · prototype

```
void USoundCueGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph=NULL) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004643)

Комментарий исходника

```
Adds action for creating a comment
```

<a id="sym-1003735"></a>

## USoundCueGraphSchema::MakeAssetReferenceFilter

Source/Editor/AudioEditor/Classes/SoundCueGraph/SoundCueGraphSchema.h, строка 162 · prototype

```
TSharedPtr<IAssetReferenceFilter> USoundCueGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004646)

<a id="sym-1003736"></a>

## USoundSubmixGraph::SetRootSoundSubmix

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 31 · prototype

```
void USoundSubmixGraph::SetRootSoundSubmix(USoundSubmixBase * InSoundSubmix)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004768)

Комментарий исходника

```
Set the SoundSubmix which forms the root of this graph
```

<a id="sym-1003737"></a>

## USoundSubmixGraph::GetRootSoundSubmix

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 36 · prototype

```
USoundSubmixBase * USoundSubmixGraph::GetRootSoundSubmix() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004770)

Комментарий исходника

```
Get the SoundSubmix which forms the root of this graph
```

<a id="sym-1003738"></a>

## USoundSubmixGraph::RebuildGraph

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 41 · prototype

```
void USoundSubmixGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004771)

Комментарий исходника

```
Completely rebuild the graph from the root, removing all old nodes
```

<a id="sym-1003739"></a>

## USoundSubmixGraph::AddDroppedSoundSubmixes

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 50 · prototype

```
void USoundSubmixGraph::AddDroppedSoundSubmixes(const TSet<USoundSubmixBase * > & SoundSubmixes,int32 NodePosX,int32 NodePosY)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004772)

Комментарий исходника

```
Display SoundSubmixes (and all of their children) that have been dragged onto the editor

@param	SoundSubmixes	SoundSubmixes not already represented on the graph
@param	NodePosX		X coordinate submix(es) were dropped at
@param	NodePosY		Y coordinate submix(es) were dropped at
```

<a id="sym-1003740"></a>

## USoundSubmixGraph::AddNewSoundSubmix

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 61 · prototype

```
void USoundSubmixGraph::AddNewSoundSubmix(UEdGraphPin * FromPin,USoundSubmixBase * SoundSubmix,int32 NodePosX,int32 NodePosY,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004773)

Комментарий исходника

```
Display a new SoundSubmix that has just been created using the editor

@param	FromPin		The Pin that was dragged from to create the SoundSubmix (may be NULL)
@param	SoundClass	The newly created SoundSubmix
@param	NodePosX	X coordinate new submix was created at
@param	NodePosY	Y coordinate new submix was created at
@param bSelectNewNode	Whether or not to select the new node being created
```

<a id="sym-1003741"></a>

## USoundSubmixGraph::IsSubmixDisplayed

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 66 · prototype

```
bool USoundSubmixGraph::IsSubmixDisplayed(USoundSubmixBase * SoundSubmix) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004774)

Комментарий исходника

```
Checks whether a SoundSubmix is already represented on this graph
```

<a id="sym-1003742"></a>

## USoundSubmixGraph::LinkSoundSubmixes

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 71 · prototype

```
void USoundSubmixGraph::LinkSoundSubmixes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004775)

Комментарий исходника

```
Use this graph to re-link all of the SoundSubmixes it represents after a change in linkage
```

<a id="sym-1003743"></a>

## USoundSubmixGraph::RefreshGraphLinks

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 76 · prototype

```
void USoundSubmixGraph::RefreshGraphLinks()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004776)

Комментарий исходника

```
Re-link all of the nodes in this graph after a change to SoundSubmix linkage
```

<a id="sym-1003744"></a>

## USoundSubmixGraph::RecursivelyRemoveNodes

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 81 · prototype

```
void USoundSubmixGraph::RecursivelyRemoveNodes(const TSet<UObject * > NodesToRemove)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004777)

Комментарий исходника

```
Recursively remove a set of nodes from this graph and re-link SoundSubmixes afterwards
```

<a id="sym-1003745"></a>

## USoundSubmixGraph::FindExistingNode

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 86 · prototype

```
USoundSubmixGraphNode * USoundSubmixGraph::FindExistingNode(USoundSubmixBase * SoundSubmix) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004784)

Комментарий исходника

```
Find an existing node that represents a given SoundSubmix
```

<a id="sym-1003746"></a>

## USoundSubmixGraph::ConstructNodes

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 98 · prototype

```
int32 USoundSubmixGraph::ConstructNodes(USoundSubmixBase * SoundSubmix,int32 NodePosX,int32 NodePosY,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004778)

Комментарий исходника

```
Construct Nodes to represent a SoundSubmix and all of its children

@param	SoundSubmix	The SoundSubmix to represent
@param	NodePosX	X coordinate to place first node at
@param	NodePosY	Y coordinate to place first node at
@param bSelectNewNode	Whether or not to select the new node being created
@return	Total height of all constructed nodes (used to arrange multiple new nodes)
```

<a id="sym-1003747"></a>

## USoundSubmixGraph::RecursivelyGatherChildCounts

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 106 · prototype

```
int32 USoundSubmixGraph::RecursivelyGatherChildCounts(USoundSubmixBase * ParentSubmix,TMap<USoundSubmixBase *,int32> & OutChildCounts)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004779)

Комментарий исходника

```
Recursively build a map of child counts for each SoundSubmix to arrange them correctly

@param	ParentClass		The class we are getting child counts for
@param	OutChildCounts	Map of child counts
@return	Total child count for ParentClass
```

<a id="sym-1003748"></a>

## USoundSubmixGraph::RecursivelyConstructChildNodes

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 115 · prototype

```
int32 USoundSubmixGraph::RecursivelyConstructChildNodes(USoundSubmixGraphNode * ParentNode,const TMap<USoundSubmixBase *,int32> & InChildCounts,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004780)

Комментарий исходника

```
Recursively Construct Nodes to represent the children of a SoundSubmix

@param	ParentNode		The Node we are constructing children for
@param	InChildCounts	Map of child counts
@param bSelectNewNode	Whether or not to select the new node being created
@return	Total height of constructed nodes (used to arrange next new node)
```

<a id="sym-1003749"></a>

## USoundSubmixGraph::RecursivelyRemoveNode

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 119 · prototype

```
void USoundSubmixGraph::RecursivelyRemoveNode(USoundSubmixGraphNode * ParentNode)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004781)

Комментарий исходника

```
Recursively remove a node and its children from the graph
```

<a id="sym-1003750"></a>

## USoundSubmixGraph::RemoveAllNodes

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 123 · prototype

```
void USoundSubmixGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004782)

Комментарий исходника

```
Remove all Nodes from the graph
```

<a id="sym-1003751"></a>

## USoundSubmixGraph::CreateNode

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraph.h, строка 133 · prototype

```
USoundSubmixGraphNode * USoundSubmixGraph::CreateNode(USoundSubmixBase * SoundSubmix,int32 NodePosX,int32 NodePosY,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004783)

Комментарий исходника

```
Create a new node to represent a SoundSubmix

@param	SoundSubmix	The SoundSubmix to represent
@param	NodePosX	X coordinate to place node at
@param	NodePosY	Y coordinate to place node at
@param bSelectNewNode	Whether or not to select the new node being created
@return	Either a new node or an existing node representing the class
```

<a id="sym-1003752"></a>

## SSubmixGraphNode::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 40 · function

```
SSubmixGraphNode::SLATE_BEGIN_ARGS(SSubmixGraphNode)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1003753"></a>

## SSubmixGraphNode::SLATE_ARGUMENT

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 42 · prototype

```
SSubmixGraphNode::SLATE_ARGUMENT(TWeakObjectPtr<USoundSubmixBase>,SubmixBase)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1003754"></a>

## SSubmixGraphNode::Construct

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 47 · prototype

```
void SSubmixGraphNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004785)

<a id="sym-1003755"></a>

## SSubmixGraphNode::CreateNodeContentArea

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 49 · prototype

```
TSharedRef<SWidget> SSubmixGraphNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004786)

<a id="sym-1003756"></a>

## USoundSubmixGraphNode::GetChildPin

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 70 · function

```
UEdGraphPin * USoundSubmixGraphNode::GetChildPin() const
```

AST · строки 70–70

```
70 Возвращает ChildPin
```

<a id="sym-1003757"></a>

## USoundSubmixGraphNode::GetParentPin

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 73 · function

```
UEdGraphPin * USoundSubmixGraphNode::GetParentPin() const
```

AST · строки 73–73

```
73 Возвращает ParentPin
```

<a id="sym-1003758"></a>

## USoundSubmixGraphNode::CheckRepresentsSoundSubmix

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 76 · prototype

```
bool USoundSubmixGraphNode::CheckRepresentsSoundSubmix()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004788)

Комментарий исходника

```
Check whether the children of this node match the SoundSubmix it is representing
```

<a id="sym-1003759"></a>

## USoundSubmixGraphNode::GetNodeTitleColor

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 79 · prototype

```
FLinearColor USoundSubmixGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004789)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1003760"></a>

## USoundSubmixGraphNode::AllocateDefaultPins

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 80 · prototype

```
void USoundSubmixGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004790)

<a id="sym-1003761"></a>

## USoundSubmixGraphNode::AutowireNewNode

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 81 · prototype

```
void USoundSubmixGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004791)

<a id="sym-1003762"></a>

## USoundSubmixGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 82 · prototype

```
bool USoundSubmixGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004792)

<a id="sym-1003763"></a>

## USoundSubmixGraphNode::CanUserDeleteNode

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 83 · prototype

```
bool USoundSubmixGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004793)

<a id="sym-1003764"></a>

## USoundSubmixGraphNode::GetNodeTitle

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 84 · prototype

```
FText USoundSubmixGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004794)

<a id="sym-1003765"></a>

## USoundSubmixGraphNode::CreateVisualWidget

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphNode.h, строка 85 · prototype

```
TSharedPtr<SGraphNode> USoundSubmixGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004795)

<a id="sym-1003766"></a>

## FSoundSubmixGraphConnectionDrawingPolicyFactory::~FSoundSubmixGraphConnectionDrawingPolicyFactory

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 40 · prototype

```
FSoundSubmixGraphConnectionDrawingPolicyFactory::~FSoundSubmixGraphConnectionDrawingPolicyFactory()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1003767"></a>

## FSoundSubmixGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 43 · prototype

```
class:FConnectionDrawingPolicy * FSoundSubmixGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004796)

Комментарий исходника

```
FGraphPanelPinConnectionFactory
```

<a id="sym-1003768"></a>

## FSoundSubmixGraphConnectionDrawingPolicy::FTimePair::FTimePair

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 65 · function

```
FSoundSubmixGraphConnectionDrawingPolicy::FTimePair::FTimePair()
```

AST · строки 65–69

```
66 Инициализирует — : PredExecTime(0.0) , ThisExecTime(0.0)
68 Пустое тело функции.
```

<a id="sym-1003769"></a>

## FSoundSubmixGraphConnectionDrawingPolicy::FSoundSubmixGraphConnectionDrawingPolicy

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 84 · prototype

```
FSoundSubmixGraphConnectionDrawingPolicy::FSoundSubmixGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004797)

<a id="sym-1003770"></a>

## FSoundSubmixGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 87 · prototype

```
void FSoundSubmixGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004798)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-1003771"></a>

## FSoundSubmixGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 96 · prototype

```
FSoundSubmixGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1003772"></a>

## FSoundSubmixGraphSchemaAction_NewNode::StaticGetTypeId

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 99 · function

```
FName FSoundSubmixGraphSchemaAction_NewNode::StaticGetTypeId()
```

AST · строки 99–99

```
99 Объявляет — static FName Type("FSoundSubmixGraphSchemaAction_NewNode");
99 Возвращает Type
```

<a id="sym-1003773"></a>

## FSoundSubmixGraphSchemaAction_NewNode::FSoundSubmixGraphSchemaAction_NewNode

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 101 · function

```
FSoundSubmixGraphSchemaAction_NewNode::FSoundSubmixGraphSchemaAction_NewNode()
```

AST · строки 101–104

```
102 Инициализирует — : FEdGraphSchemaAction() , NewSoundSubmixName(TEXT("SubmixName"))
104 Пустое тело функции.
```

<a id="sym-1003774"></a>

## FSoundSubmixGraphSchemaAction_NewNode::FSoundSubmixGraphSchemaAction_NewNode

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 106 · function

```
FSoundSubmixGraphSchemaAction_NewNode::FSoundSubmixGraphSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 106–109

```
107 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , NewSoundSubmixName(TEXT("SubmixName"))
109 Пустое тело функции.
```

<a id="sym-1003775"></a>

## FSoundSubmixGraphSchemaAction_NewNode::GetTypeId

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 112 · function

```
FName FSoundSubmixGraphSchemaAction_NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает StaticGetTypeId()
```

<a id="sym-1003776"></a>

## FSoundSubmixGraphSchemaAction_NewNode::PerformAction

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 113 · prototype

```
UE_API UEdGraphNode * FSoundSubmixGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004799)

<a id="sym-1003777"></a>

## USoundSubmixGraphSchema::ConnectionCausesLoop

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 126 · prototype

```
bool USoundSubmixGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004801)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-1003778"></a>

## USoundSubmixGraphSchema::GetGraphContextActions

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 129 · prototype

```
void USoundSubmixGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004804)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-1003779"></a>

## USoundSubmixGraphSchema::GetContextMenuActions

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 130 · prototype

```
void USoundSubmixGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004805)

<a id="sym-1003780"></a>

## USoundSubmixGraphSchema::GetParentContextMenuName

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 131 · function

```
FName USoundSubmixGraphSchema::GetParentContextMenuName() const
```

AST · строки 131–131

```
131 Возвращает NAME_None
```

<a id="sym-1003781"></a>

## USoundSubmixGraphSchema::CanCreateConnection

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 132 · prototype

```
const FPinConnectionResponse USoundSubmixGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004806)

<a id="sym-1003782"></a>

## USoundSubmixGraphSchema::TryCreateConnection

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 133 · prototype

```
bool USoundSubmixGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004807)

<a id="sym-1003783"></a>

## USoundSubmixGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 134 · prototype

```
bool USoundSubmixGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004808)

<a id="sym-1003784"></a>

## USoundSubmixGraphSchema::GetPinTypeColor

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 135 · prototype

```
FLinearColor USoundSubmixGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004809)

<a id="sym-1003785"></a>

## USoundSubmixGraphSchema::BreakNodeLinks

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 136 · prototype

```
void USoundSubmixGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004810)

<a id="sym-1003786"></a>

## USoundSubmixGraphSchema::BreakPinLinks

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 137 · prototype

```
void USoundSubmixGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004811)

<a id="sym-1003787"></a>

## USoundSubmixGraphSchema::BreakSinglePinLink

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 138 · prototype

```
void USoundSubmixGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004812)

<a id="sym-1003788"></a>

## USoundSubmixGraphSchema::DroppedAssetsOnGraph

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 139 · prototype

```
void USoundSubmixGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004813)

<a id="sym-1003789"></a>

## USoundSubmixGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/AudioEditor/Classes/SoundSubmixGraph/SoundSubmixGraphSchema.h, строка 140 · prototype

```
void USoundSubmixGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004802)

<a id="sym-1003790"></a>

## UAssetDefinitionDefault_AudioDiffable::PerformAssetDiff

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinitionDefault_AudioDiffable.cpp, строка 9 · function

```
EAssetCommandResult UAssetDefinitionDefault_AudioDiffable::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 9–23

```
11 Если (DiffArgs.OldAsset == nullptr && DiffArgs.NewAsset == nullptr)
13   Возвращает EAssetCommandResult::Unhandled
16 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SDetailsDiff::CreateDiffWindow(DiffArgs.OldAsset, DiffArgs.NewAsset, DiffArgs.OldRevision, DiffArgs.NewRevision, GetAssetClass().Get());
18 Если (DiffArgs.NewAsset != nullptr && !FPackageName::IsTempPackage(DiffArgs.NewAsset->GetPackage()->GetName()))
20   Вызывает DetailsDiff->SetOutputObject(DiffArgs.NewAsset)
22 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1003791"></a>

## UAssetDefinition_AudioBus::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_AudioBus.h, строка 18 · function

```
FText UAssetDefinition_AudioBus::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AudioBus", "Audio Bus". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AudioBus", "Audio Bus")
```

<a id="sym-1003792"></a>

## UAssetDefinition_AudioBus::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_AudioBus.h, строка 19 · function

```
FLinearColor UAssetDefinition_AudioBus::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(97, 97, 85))
```

<a id="sym-1003793"></a>

## UAssetDefinition_AudioBus::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_AudioBus.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioBus::GetAssetClass() const
```

Возвращает результат UAudioBus::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UAudioBus::StaticClass()
```

<a id="sym-1003794"></a>

## UAssetDefinition_AudioBus::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_AudioBus.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioBus::GetAssetCategories() const
```

AST · строки 21–30

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetTypeActions", "AssetAudioBusMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetTypeActions", "AssetAudioBusSubMenuSection", "Routing"), ECategoryMenuType::Section)) };
29 Возвращает Categories
```

<a id="sym-1003795"></a>

## UAssetDefinition_DialogueVoice::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueVoice.h, строка 18 · function

```
FText UAssetDefinition_DialogueVoice::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DialogueVoice", "Dialogue Voice". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DialogueVoice", "Dialogue Voice")
```

<a id="sym-1003796"></a>

## UAssetDefinition_DialogueVoice::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueVoice.h, строка 19 · function

```
FLinearColor UAssetDefinition_DialogueVoice::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(97, 85, 212))
```

<a id="sym-1003797"></a>

## UAssetDefinition_DialogueVoice::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueVoice.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DialogueVoice::GetAssetClass() const
```

Возвращает результат UDialogueVoice::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UDialogueVoice::StaticClass()
```

<a id="sym-1003798"></a>

## UAssetDefinition_DialogueVoice::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueVoice.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DialogueVoice::GetAssetCategories() const
```

AST · строки 21–31

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_DialogueVoiceSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_DialogueVoiceSubMenuSection", "Dialogue"), ECategoryMenuType::Section)) };
30 Возвращает Categories
```

<a id="sym-1003799"></a>

## UAssetDefinition_DialogueWave::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 14 · function

```
EAssetCommandResult UAssetDefinition_DialogueWave::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 14–23

```
16 Объявляет — EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
18 Перебор — for (UDialogueWave* DialogueWave : OpenArgs.LoadObjects<UDialogueWave>())
20   Вызывает FSimpleAssetEditor::CreateEditor(Mode, Mode == EToolkitMode::WorldCentric ? OpenArgs.ToolkitHost : TSharedPtr<IToolkitHost>(), DialogueWave)
22 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1003800"></a>

## MenuExtension::DialogueWave::CanExecutePlayCommand

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 27 · function

```
bool MenuExtension::DialogueWave::CanExecutePlayCommand(const FToolMenuContext & InContext)
```

AST · строки 27–61

```
29 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
30 Если (CBContext == nullptr)
32   Возвращает false
35 Объявляет — TArray<FAssetData> AssetData = CBContext->SelectedAssets;
36 Если (AssetData.Num() != 1)
38   Возвращает false
41 Объявляет — USoundBase* Sound = nullptr;
42 Объявляет — UDialogueWave* DialogueWave = CBContext->LoadFirstSelectedObject<UDialogueWave>();
44 Если (DialogueWave == nullptr)
46   Возвращает false
49 Цикл — for (int32 i = 0; i < DialogueWave->ContextMappings.Num(); ++i)
51   Объявляет — const FDialogueContextMapping& ContextMapping = DialogueWave->ContextMappings[i];
53   Записывает в Sound значение DialogueWave->GetWaveFromContext(ContextMapping.Context)
54   Если (Sound != nullptr)
56     Выходит из ближайшего цикла или switch — break;
60 Возвращает Sound != nullptr
```

<a id="sym-1003801"></a>

## MenuExtension::DialogueWave::StopSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 63 · function

```
void MenuExtension::DialogueWave::StopSound()
```

Передаёт управление GEditor->ResetPreviewAudioComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает GEditor->ResetPreviewAudioComponent()
```

<a id="sym-1003802"></a>

## MenuExtension::DialogueWave::PlaySound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 68 · function

```
void MenuExtension::DialogueWave::PlaySound(UDialogueWave * DialogueWave)
```

AST · строки 68–91

```
70 Объявляет — USoundBase* Sound = nullptr;
72 Цикл — for (int32 i = 0; i < DialogueWave->ContextMappings.Num(); ++i)
74   Объявляет — const FDialogueContextMapping& ContextMapping = DialogueWave->ContextMappings[i];
76   Записывает в Sound значение DialogueWave->GetWaveFromContext(ContextMapping.Context)
77   Если (Sound != nullptr)
79     Выходит из ближайшего цикла или switch — break;
83 Если (Sound)
85   Вызывает GEditor->PlayPreviewSound(Sound)
87 Иначе
89   Вызывает StopSound()
```

<a id="sym-1003803"></a>

## MenuExtension::DialogueWave::ExecutePlaySound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 93 · function

```
void MenuExtension::DialogueWave::ExecutePlaySound(const FToolMenuContext & InContext)
```

AST · строки 93–100

```
95 Если (UDialogueWave* DialogueWave = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UDialogueWave>(InContext))
98   Вызывает PlaySound(DialogueWave)
```

<a id="sym-1003804"></a>

## MenuExtension::DialogueWave::ExecuteStopSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 102 · function

```
void MenuExtension::DialogueWave::ExecuteStopSound(const FToolMenuContext & InContext)
```

Передаёт управление StopSound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает StopSound()
```

<a id="sym-1003805"></a>

## MenuExtension::DialogueWave::IsCreateSoundCueActionVisible

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 107 · function

```
bool MenuExtension::DialogueWave::IsCreateSoundCueActionVisible(const FToolMenuContext & InContext,bool bInAcceptMultipleEntries)
```

AST · строки 107–122

```
109 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
111   Объявляет — TArray<FAssetData> AssetData = CBContext->SelectedAssets;
112   Если (AssetData.IsEmpty())
114     Возвращает false
118   Возвращает bInAcceptMultipleEntries ? AssetData.Num() > 1 : AssetData.Num() == 1
121 Возвращает false
```

<a id="sym-1003806"></a>

## MenuExtension::DialogueWave::ExecuteCreateSoundCue

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 124 · function

```
void MenuExtension::DialogueWave::ExecuteCreateSoundCue(const FToolMenuContext & InContext,bool bCreateCueForEachDialogueWave)
```

AST · строки 124–190

```
126 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
128   Объявляет — TArray<UDialogueWave*> Objects = CBContext->LoadSelectedObjects<UDialogueWave>();
130   Если (Objects.IsEmpty())
132     Завершает вызов без значения
135   Объявляет — const FString DefaultSuffix = TEXT("_Cue");
137   Если (Objects.Num() == 1 || !bCreateCueForEachDialogueWave)
139     Объявляет — UDialogueWave* Object = Objects[0];
141     Если (Object)
144       Объявляет — FString Name;
145       Объявляет — FString PackagePath;
146       Вызывает AnimationEditorUtils::CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
149       Объявляет — USoundCueFactoryNew* Factory = NewObject<USoundCueFactoryNew>();
150       Записывает в Factory->InitialDialogueWaves значение { TWeakObjectPtr<UDialogueWave>(Object) }
152       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
153       Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), USoundCue::StaticClass(), Factory)
156   Иначе
158     Объявляет — TArray<UObject*> ObjectsToSync;
160     Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
162       Объявляет — UDialogueWave* Object = (*ObjIt);
163       Если (Object)
165         Объявляет — FString Name;
166         Объявляет — FString PackageName;
167         Вызывает AnimationEditorUtils::CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
170         Объявляет — USoundCueFactoryNew* Factory = NewObject<USoundCueFactoryNew>();
171         Вызывает Factory->InitialDialogueWaves.Add(Object)
173         Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
174         Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), USoundCue::StaticClass(), Factory);
176         Если (NewAsset)
178           Вызывает ObjectsToSync.Add(NewAsset)
183     Если (ObjectsToSync.Num() > 0)
185       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
186       Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-1003807"></a>

## MenuExtension::DialogueWave::__anon34f5c8e50102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 193 · function

```
MenuExtension::DialogueWave::__anon34f5c8e50102
```

Лямбда AST · строки 193–282

```
192 Захват лямбды — []
194 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Dialogue Wave Action Registration { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDialogueWave::StaticClass()); FToolMenuSection& PlaybackSection = Menu->FindOrAddSection("GetAssetActions"); PlaybackSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UDialogueWave::StaticClass()->GetClassPathName()) { // Play { const TAttribute<FText> Label = LOCTEXT("DialogWave_PlaySound", "Play"); const TAttribute<FText> ToolTip = LOCTEXT("DialogWave_PlaySoundTooltip", "Plays the selected dialog wave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlayCommand); InSection.AddMenuEntry("DialogWave_PlaySound", Label, ToolTip, Icon, UIAction); } // Stop { const TAttribute<FText> Label = LOCTEXT("DialogWave_Stop", "Stop"); const TAttribute<FText> ToolTip = LOCTEXT("DialogWave_StopTooltip", "Stops the selected dialog wave(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteStopSound); InSection.AddMenuEntry("DialogWave_StopSound", Label, ToolTip, Icon, UIAction); } // Create Cue { constexpr bool bAcceptMultipleEntries = false; constexpr bool bCreateCueForEachDialogueWave = true; const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateCue", "Create Cue"); const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateCueTooltip", "Creates a sound cue using this dialogue wave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries); InSection.AddMenuEntry("DialogueWave_CreateCue", Label, ToolTip, Icon, UIAction); } // Create Single Cue { constexpr bool bAcceptMultipleEntries = true; constexpr bool bCreateCueForEachDialogueWave = false; const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateSingleCue", "Create Single Cue"); const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateSingleCueTooltip", "Creates a single sound cue using these dialogue waves."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries); InSection.AddMenuEntry("DialogueWave_CreateSingleCue", Label, ToolTip, Icon, UIAction); } // Create Multiple Cue { constexpr bool bAcceptMultipleEntries = true; constexpr bool bCreateCueForEachDialogueWave = true; const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateMultipleCue", "Create Multiple Cues"); const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateMultipleCueTooltip", "Creates multiple sound cues, one from each dialogue wave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries); InSection.AddMenuEntry("DialogueWave_CreateMultipleCue", Label, ToolTip, Icon, UIAction); } } } } })); } }))
```

<a id="sym-1003808"></a>

## MenuExtension::DialogueWave::__anon34f5c8e50102::__anon34f5c8e50202

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 195 · function

```
MenuExtension::DialogueWave::__anon34f5c8e50102::__anon34f5c8e50202()
```

Лямбда AST · строки 195–281

```
194 Захват лямбды — []
196 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
200 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDialogueWave::StaticClass());
202 Объявляет — FToolMenuSection& PlaybackSection = Menu->FindOrAddSection("GetAssetActions");
203 Вызывает PlaybackSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UDialogueWave::StaticClass()->GetClassPathName()) { // Play { const TAttribute<FText> Label = LOCTEXT("DialogWave_PlaySound", "Play"); const TAttribute<FText> ToolTip = LOCTEXT("DialogWave_PlaySoundTooltip", "Plays the selected dialog wave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlayCommand); InSection.AddMenuEntry("DialogWave_PlaySound", Label, ToolTip, Icon, UIAction); } // Stop { const TAttribute<FText> Label = LOCTEXT("DialogWave_Stop", "Stop"); const TAttribute<FText> ToolTip = LOCTEXT("DialogWave_StopTooltip", "Stops the selected dialog wave(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteStopSound); InSection.AddMenuEntry("DialogWave_StopSound", Label, ToolTip, Icon, UIAction); } // Create Cue { constexpr bool bAcceptMultipleEntries = false; constexpr bool bCreateCueForEachDialogueWave = true; const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateCue", "Create Cue"); const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateCueTooltip", "Creates a sound cue using this dialogue wave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries); InSection.AddMenuEntry("DialogueWave_CreateCue", Label, ToolTip, Icon, UIAction); } // Create Single Cue { constexpr bool bAcceptMultipleEntries = true; constexpr bool bCreateCueForEachDialogueWave = false; const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateSingleCue", "Create Single Cue"); const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateSingleCueTooltip", "Creates a single sound cue using these dialogue waves."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries); InSection.AddMenuEntry("DialogueWave_CreateSingleCue", Label, ToolTip, Icon, UIAction); } // Create Multiple Cue { constexpr bool bAcceptMultipleEntries = true; constexpr bool bCreateCueForEachDialogueWave = true; const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateMultipleCue", "Create Multiple Cues"); const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateMultipleCueTooltip", "Creates multiple sound cues, one from each dialogue wave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries); InSection.AddMenuEntry("DialogueWave_CreateMultipleCue", Label, ToolTip, Icon, UIAction); } } } } }))
```

<a id="sym-1003809"></a>

## MenuExtension::DialogueWave::__anon34f5c8e50102::__anon34f5c8e50202::__anon34f5c8e50302

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.cpp, строка 204 · function

```
MenuExtension::DialogueWave::__anon34f5c8e50102::__anon34f5c8e50202::__anon34f5c8e50302(FToolMenuSection& InSection)
```

Лямбда AST · строки 204–279

```
203 Захват лямбды — []
205 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
207   Если (Context->SelectedAssets.Num() > 0)
209     Объявляет — const FAssetData& AssetData = Context->SelectedAssets[0];
210     Если (AssetData.AssetClassPath == UDialogueWave::StaticClass()->GetClassPathName())
214       Объявляет — const TAttribute<FText> Label = LOCTEXT("DialogWave_PlaySound", "Play");
215       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DialogWave_PlaySoundTooltip", "Plays the selected dialog wave.");
216       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small");
218       Объявляет — FToolUIAction UIAction;
219       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecutePlaySound)
220       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlayCommand)
221       Вызывает InSection.AddMenuEntry("DialogWave_PlaySound", Label, ToolTip, Icon, UIAction)
226       Объявляет — const TAttribute<FText> Label = LOCTEXT("DialogWave_Stop", "Stop");
227       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DialogWave_StopTooltip", "Stops the selected dialog wave(s).");
228       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small");
230       Объявляет — FToolUIAction UIAction;
231       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteStopSound)
232       Вызывает InSection.AddMenuEntry("DialogWave_StopSound", Label, ToolTip, Icon, UIAction)
237       Объявляет — constexpr bool bAcceptMultipleEntries = false;
238       Объявляет — constexpr bool bCreateCueForEachDialogueWave = true;
239       Объявляет — const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateCue", "Create Cue");
240       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateCueTooltip", "Creates a sound cue using this dialogue wave.");
241       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
243       Объявляет — FToolUIAction UIAction;
244       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave)
245       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries)
246       Вызывает InSection.AddMenuEntry("DialogueWave_CreateCue", Label, ToolTip, Icon, UIAction)
251       Объявляет — constexpr bool bAcceptMultipleEntries = true;
252       Объявляет — constexpr bool bCreateCueForEachDialogueWave = false;
253       Объявляет — const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateSingleCue", "Create Single Cue");
254       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateSingleCueTooltip", "Creates a single sound cue using these dialogue waves.");
255       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
257       Объявляет — FToolUIAction UIAction;
258       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave)
259       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries)
260       Вызывает InSection.AddMenuEntry("DialogueWave_CreateSingleCue", Label, ToolTip, Icon, UIAction)
265       Объявляет — constexpr bool bAcceptMultipleEntries = true;
266       Объявляет — constexpr bool bCreateCueForEachDialogueWave = true;
267       Объявляет — const TAttribute<FText> Label = LOCTEXT("DialogueWave_CreateMultipleCue", "Create Multiple Cues");
268       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DialogueWave_CreateMultipleCueTooltip", "Creates multiple sound cues, one from each dialogue wave.");
269       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
271       Объявляет — FToolUIAction UIAction;
272       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, bCreateCueForEachDialogueWave)
273       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&IsCreateSoundCueActionVisible, bAcceptMultipleEntries)
274       Вызывает InSection.AddMenuEntry("DialogueWave_CreateMultipleCue", Label, ToolTip, Icon, UIAction)
```

<a id="sym-1003810"></a>

## UAssetDefinition_DialogueWave::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.h, строка 14 · function

```
FText UAssetDefinition_DialogueWave::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_DialogueWave", "Dialogue Wave". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_DialogueWave", "Dialogue Wave")
```

<a id="sym-1003811"></a>

## UAssetDefinition_DialogueWave::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.h, строка 15 · function

```
FLinearColor UAssetDefinition_DialogueWave::GetAssetColor() const
```

Возвращает результат FColor с аргументами 97, 85, 212. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(97, 85, 212)
```

<a id="sym-1003812"></a>

## UAssetDefinition_DialogueWave::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DialogueWave::GetAssetClass() const
```

Возвращает результат UDialogueWave::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UDialogueWave::StaticClass()
```

<a id="sym-1003813"></a>

## UAssetDefinition_DialogueWave::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DialogueWave::GetAssetCategories() const
```

AST · строки 17–27

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_DialogueWaveSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_DialogueWaveSubMenuSection", "Dialogue"), ECategoryMenuType::Section)) };
26 Возвращает Categories
```

<a id="sym-1003814"></a>

## UAssetDefinition_DialogueWave::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_DialogueWave.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_DialogueWave::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003799)

<a id="sym-1003815"></a>

## UAssetDefinition_ReverbEffect::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_ReverbEffect.h, строка 18 · function

```
FText UAssetDefinition_ReverbEffect::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ReverbEffect", "Reverb Effect". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ReverbEffect", "Reverb Effect")
```

<a id="sym-1003816"></a>

## UAssetDefinition_ReverbEffect::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_ReverbEffect.h, строка 19 · function

```
FLinearColor UAssetDefinition_ReverbEffect::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(175, 0, 0))
```

<a id="sym-1003817"></a>

## UAssetDefinition_ReverbEffect::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_ReverbEffect.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ReverbEffect::GetAssetClass() const
```

Возвращает результат UReverbEffect::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UReverbEffect::StaticClass()
```

<a id="sym-1003818"></a>

## UAssetDefinition_ReverbEffect::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_ReverbEffect.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ReverbEffect::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetTypeActions", "AssetEffectSubMenu", "Legacy")) };
24 Возвращает Categories
```

<a id="sym-1003819"></a>

## UAssetDefinition_SoundAttenuation::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundAttenuation.h, строка 19 · function

```
FText UAssetDefinition_SoundAttenuation::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundAttenuation", "Attenuation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundAttenuation", "Attenuation")
```

<a id="sym-1003820"></a>

## UAssetDefinition_SoundAttenuation::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundAttenuation.h, строка 20 · function

```
FLinearColor UAssetDefinition_SoundAttenuation::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(77, 120, 239))
```

<a id="sym-1003821"></a>

## UAssetDefinition_SoundAttenuation::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundAttenuation.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundAttenuation::GetAssetClass() const
```

Возвращает результат USoundAttenuation::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает USoundAttenuation::StaticClass()
```

<a id="sym-1003822"></a>

## UAssetDefinition_SoundAttenuation::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundAttenuation.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundAttenuation::GetAssetCategories() const
```

AST · строки 22–32

```
24 Объявляет — static const auto PinnedCategories = { EAssetCategoryPaths::Audio };
25 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetTypeActions", "AssetSoundAttenuationSubMenu", "Property Settings")) };
27 Если (GetDefault<UAudioEditorSettings>()->bPinSoundAttenuationInAssetMenu)
29   Возвращает PinnedCategories
31 Возвращает Categories
```

<a id="sym-1003823"></a>

## UE::AudioEditor::StopSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 29 · function

```
void UE::AudioEditor::StopSound()
```

Передаёт управление GEditor->ResetPreviewAudioComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает GEditor->ResetPreviewAudioComponent()
```

<a id="sym-1003824"></a>

## UE::AudioEditor::PlaySound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 34 · function

```
void UE::AudioEditor::PlaySound(USoundBase * Sound)
```

AST · строки 34–44

```
36 Если ( Sound )
38   Вызывает GEditor->PlayPreviewSound(Sound)
40 Иначе
42   Вызывает StopSound()
```

<a id="sym-1003825"></a>

## UE::AudioEditor::IsSoundPlaying

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 46 · function

```
bool UE::AudioEditor::IsSoundPlaying(USoundBase * Sound)
```

AST · строки 46–50

```
48 Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
49 Возвращает PreviewComp && PreviewComp->Sound == Sound && PreviewComp->IsPlaying()
```

<a id="sym-1003826"></a>

## UE::AudioEditor::IsSoundPlaying

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 52 · function

```
bool UE::AudioEditor::IsSoundPlaying(const FAssetData & AssetData)
```

AST · строки 52–67

```
54 Объявляет — const UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
55 Если (PreviewComp && PreviewComp->Sound && PreviewComp->IsPlaying())
57   Если (PreviewComp->Sound->GetFName() == AssetData.AssetName)
59     Если (PreviewComp->Sound->GetOutermost()->GetFName() == AssetData.PackageName)
61       Возвращает true
66 Возвращает false
```

<a id="sym-1003827"></a>

## UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 70 · function

```
TArray<FToolMenuSection * > UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections() const
```

AST · строки 70–135

```
72 Объявляет — const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>();
73 Если (!EdSettings)
75   Возвращает { }
78 Объявляет — const UEnum* EnumClass = StaticEnum<EToolMenuInsertType>();
79 Вызывает check(EnumClass)
80 Объявляет — const EToolMenuInsertType InsertType = static_cast<EToolMenuInsertType>(EnumClass->GetValueByName(EdSettings->MenuPosition));
82 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(GetAssetClass());
83 Вызывает check(Menu)
85 Объявляет — FToolMenuSection& SoundSection = Menu->FindOrAddSection("Sound");
86 Записывает в SoundSection.Label значение LOCTEXT("SoundActions_Label", "Sound")
88 Объявляет — const FToolMenuEntry* PositionEntry = SoundSection.FindEntry("PositionActions");
89 Если (!PositionEntry)
91   Вызывает SoundSection.AddDynamicEntry("PositionActions", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([]() { if (const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>()) { if (EdSettings->MenuPosition == "Last") { return LOCTEXT("Sound_MenuPositionSendToTop", "Move To Top"); } } return LOCTEXT("Sound_MenuPositionSendToBottom", "Move To Bottom"); }); const TAttribute<FSlateIcon> Icon = TAttribute<FSlateIcon>::CreateLambda([]() { if (const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>()) { if (EdSettings->MenuPosition == "Last") { return FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowUp"); } } return FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowDown"); }); const TAttribute<FText> ToolTip = LOCTEXT("Sound_MoveActionsTooltip", "Sets where in this right-click menu to place sound-related actions (includes playback, etc.)."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext&) { if (UAudioEditorSettings* EdSettings = GetMutableDefault<UAudioEditorSettings>()) { EdSettings->MenuPosition = EdSettings->MenuPosition == "Last" ? "First" : "Last"; EdSettings->RebuildSoundContextMenuSections(); } }); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext&) { return FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift); }); InSection.AddMenuEntry("Sound_SortLocation", Label, ToolTip, Icon, UIAction); }))
134 Возвращает TArray<FToolMenuSection*> { &SoundSection }
```

<a id="sym-1003828"></a>

## UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 92 · function

```
UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 92–131

```
91 Захват лямбды — []
93 Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([]() { if (const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>()) { if (EdSettings->MenuPosition == "Last") { return LOCTEXT("Sound_MenuPositionSendToTop", "Move To Top"); } } return LOCTEXT("Sound_MenuPositionSendToBottom", "Move To Bottom"); });
104 Объявляет — const TAttribute<FSlateIcon> Icon = TAttribute<FSlateIcon>::CreateLambda([]() { if (const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>()) { if (EdSettings->MenuPosition == "Last") { return FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowUp"); } } return FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowDown"); });
116 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_MoveActionsTooltip", "Sets where in this right-click menu to place sound-related actions (includes playback, etc.).");
117 Объявляет — FToolUIAction UIAction;
118 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext&) { if (UAudioEditorSettings* EdSettings = GetMutableDefault<UAudioEditorSettings>()) { EdSettings->MenuPosition = EdSettings->MenuPosition == "Last" ? "First" : "Last"; EdSettings->RebuildSoundContextMenuSections(); } })
126 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext&) { return FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift); })
130 Вызывает InSection.AddMenuEntry("Sound_SortLocation", Label, ToolTip, Icon, UIAction)
```

<a id="sym-1003829"></a>

## UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0202

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 94 · function

```
UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0202()
```

Лямбда AST · строки 94–103

```
93 Захват лямбды — []
95 Если (const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>())
97   Если (EdSettings->MenuPosition == "Last")
99     Возвращает LOCTEXT("Sound_MenuPositionSendToTop", "Move To Top")
102 Возвращает LOCTEXT("Sound_MenuPositionSendToBottom", "Move To Bottom")
```

<a id="sym-1003830"></a>

## UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0302

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 105 · function

```
UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0302()
```

Лямбда AST · строки 105–114

```
104 Захват лямбды — []
106 Если (const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>())
108   Если (EdSettings->MenuPosition == "Last")
110     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowUp")
113 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowDown")
```

<a id="sym-1003831"></a>

## UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0402

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 119 · function

```
UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0402(const FToolMenuContext&)
```

Лямбда AST · строки 119–125

```
118 Захват лямбды — []
120 Если (UAudioEditorSettings* EdSettings = GetMutableDefault<UAudioEditorSettings>())
122   Записывает в EdSettings->MenuPosition значение EdSettings->MenuPosition == "Last" ? "First" : "Last"
123   Вызывает EdSettings->RebuildSoundContextMenuSections()
```

<a id="sym-1003832"></a>

## UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0502

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 127 · function

```
UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections::__anon8990650c0102::__anon8990650c0502(const FToolMenuContext&)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — []
128 Возвращает FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift)
```

<a id="sym-1003833"></a>

## UAssetDefinition_SoundAssetBase::FindSoundContextMenuSection

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 137 · function

```
FToolMenuSection * UAssetDefinition_SoundAssetBase::FindSoundContextMenuSection(FName SectionName) const
```

AST · строки 137–149

```
139 Объявляет — TArray<FToolMenuSection*> Sections = RebuildSoundContextMenuSections();
140 Перебор — for (FToolMenuSection* Section : Sections)
142   Если (Section->Name == SectionName)
144     Возвращает Section
148 Возвращает nullptr
```

<a id="sym-1003834"></a>

## UAssetDefinition_SoundBase::ActivateSoundBase

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 151 · function

```
EAssetCommandResult UAssetDefinition_SoundBase::ActivateSoundBase(const FAssetActivateArgs & ActivateArgs)
```

AST · строки 151–180

```
153 Если (ActivateArgs.ActivationMethod == EAssetActivationMethod::Previewed)
155   Если (USoundBase* TargetSound = ActivateArgs.LoadFirstValid<USoundBase>())
157     Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
158     Если (PreviewComp && PreviewComp->IsPlaying())
161       Если (!TargetSound || PreviewComp->Sound == TargetSound)
163         Вызывает UE::AudioEditor::StopSound()
165       Иначе
167         Вызывает UE::AudioEditor::PlaySound(TargetSound)
170     Иначе
173       Вызывает UE::AudioEditor::PlaySound(TargetSound)
176     Возвращает EAssetCommandResult::Handled
179 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1003835"></a>

## UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 182 · function

```
TSharedPtr<SWidget> UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay(const FAssetData & InAssetData,TFunction<FReply ()> && OnClicked)
```

AST · строки 182–256

```
184 Объявляет — auto OnGetDisplayBrushLambda = [InAssetData]() -> const FSlateBrush* { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { return FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Large"); } return FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Large"); };
194 Объявляет — auto OnClickedLambda = MoveTemp(OnClicked);
195 Если (!OnClickedLambda)
197   Записывает в OnClickedLambda значение [InAssetData]() -> FReply { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { UE::AudioEditor::StopSound(); } else { // Load and play sound UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset())); } return FReply::Handled(); }
212 Объявляет — auto OnToolTipTextLambda = [InAssetData]() -> FText { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { return LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound"); } return LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound"); };
222 Объявляет — TSharedPtr<SBox> Box;
223 Вызывает SAssignNew(Box, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2))
228 Объявляет — auto OnGetVisibilityLambda = [Box, InAssetData]() -> EVisibility { if (Box.IsValid() && (Box->IsHovered() || UE::AudioEditor::IsSoundPlaying(InAssetData))) { return EVisibility::Visible; } return EVisibility::Hidden; };
238 Объявляет — TSharedPtr<SButton> Widget;
239 Операция — SAssignNew(Widget, SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText_Lambda(OnToolTipTextLambda) .Cursor(EMouseCursor::Default) // The outer widget can specify a DragHand cursor, so we need to override that here .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .OnClicked_Lambda(OnClickedLambda) .Visibility_Lambda(OnGetVisibilityLambda) [ SNew(SImage) .Image_Lambda(OnGetDisplayBrushLambda) ]
252 Вызывает Box->SetContent(Widget.ToSharedRef())
253 Вызывает Box->SetVisibility(EVisibility::Visible)
255 Возвращает Box
```

<a id="sym-1003836"></a>

## UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0602

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 185 · function

```
const FSlateBrush * UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0602()
```

Лямбда AST · строки 185–192

```
184 Захват лямбды — [InAssetData]
186 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
188   Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Large")
191 Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Large")
```

<a id="sym-1003837"></a>

## UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0702

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 198 · function

```
FReply UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0702()
```

Лямбда AST · строки 198–209

```
197 Захват лямбды — [InAssetData]
199 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
201   Вызывает UE::AudioEditor::StopSound()
203 Иначе
206   Вызывает UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset()))
208 Возвращает FReply::Handled()
```

<a id="sym-1003838"></a>

## UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0802

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 213 · function

```
FText UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0802()
```

Лямбда AST · строки 213–220

```
212 Захват лямбды — [InAssetData]
214 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
216   Возвращает LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound")
219 Возвращает LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound")
```

<a id="sym-1003839"></a>

## UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0902

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 229 · function

```
EVisibility UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay::__anon8990650c0902()
```

Лямбда AST · строки 229–236

```
228 Захват лямбды — [Box, InAssetData]
230 Если (Box.IsValid() && (Box->IsHovered() || UE::AudioEditor::IsSoundPlaying(InAssetData)))
232   Возвращает EVisibility::Visible
235 Возвращает EVisibility::Hidden
```

<a id="sym-1003840"></a>

## UAssetDefinition_SoundBase::ActivateAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 259 · function

```
EAssetCommandResult UAssetDefinition_SoundBase::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 259–266

```
261 Если (ActivateSoundBase(ActivateArgs) == EAssetCommandResult::Handled)
263   Возвращает EAssetCommandResult::Handled
265 Возвращает Super::ActivateAssets(ActivateArgs)
```

<a id="sym-1003841"></a>

## UAssetDefinition_SoundBase::GetAssetActionButtonExtensions

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 268 · function

```
void UAssetDefinition_SoundBase::GetAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions) const
```

Передаёт управление UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions с аргументами InAssetData, OutExtensions. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions(InAssetData, OutExtensions)
```

<a id="sym-1003842"></a>

## UAssetDefinition_SoundBase::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 273 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundBase::GetAssetClass() const
```

Возвращает результат USoundBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает USoundBase::StaticClass()
```

<a id="sym-1003843"></a>

## UAssetDefinition_SoundBase::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 278 · function

```
FText UAssetDefinition_SoundBase::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_SoundBase", "Sound Base". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает LOCTEXT("AssetTypeActions_SoundBase", "Sound Base")
```

<a id="sym-1003844"></a>

## UAssetDefinition_SoundBase::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 283 · function

```
FLinearColor UAssetDefinition_SoundBase::GetAssetColor() const
```

AST · строки 283–286

```
285 Возвращает FLinearColor(FColor(97, 85, 212))
```

<a id="sym-1003845"></a>

## UAssetDefinition_SoundBase::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 288 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundBase::GetAssetCategories() const
```

AST · строки 288–292

```
290 Объявляет — static const auto Categories = { EAssetCategoryPaths::Audio };
291 Возвращает Categories
```

<a id="sym-1003846"></a>

## UAssetDefinition_SoundBase::GetThumbnailOverlay

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 294 · function

```
TSharedPtr<SWidget> UAssetDefinition_SoundBase::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

AST · строки 294–310

```
296 Объявляет — auto OnClickedLambda = [InAssetData]() -> FReply { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { UE::AudioEditor::StopSound(); } else { // Load and play sound UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset())); } return FReply::Handled(); };
309 Возвращает GetSoundBaseThumbnailOverlay(InAssetData, MoveTemp(OnClickedLambda))
```

<a id="sym-1003847"></a>

## UAssetDefinition_SoundBase::GetThumbnailOverlay::__anon8990650c0a02

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 297 · function

```
FReply UAssetDefinition_SoundBase::GetThumbnailOverlay::__anon8990650c0a02()
```

Лямбда AST · строки 297–308

```
296 Захват лямбды — [InAssetData]
298 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
300   Вызывает UE::AudioEditor::StopSound()
302 Иначе
305   Вызывает UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset()))
307 Возвращает FReply::Handled()
```

<a id="sym-1003848"></a>

## UAssetDefinition_SoundBase::GetThumbnailActionOverlay

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 312 · function

```
bool UAssetDefinition_SoundBase::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

AST · строки 312–348

```
314 Записывает в OutActionOverlayInfo.IsActionPlayingDelegate значение FIsActionPlaying::CreateLambda([InAssetData] () { return UE::AudioEditor::IsSoundPlaying(InAssetData); })
319 Объявляет — auto OnToolTipTextLambda = [InAssetData]() -> FText { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { return LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound"); } return LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound"); };
329 Объявляет — auto OnClickedLambda = [InAssetData]() -> FReply { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { UE::AudioEditor::StopSound(); } else { // Load and play sound UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset())); } return FReply::Handled(); };
343 Записывает в OutActionOverlayInfo.ActionButtonArgs значение SButton::FArguments() .ToolTipText_Lambda(OnToolTipTextLambda) .OnClicked_Lambda(OnClickedLambda)
347 Возвращает true
```

<a id="sym-1003849"></a>

## UAssetDefinition_SoundBase::GetThumbnailActionOverlay::__anon8990650c0b02

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 315 · function

```
UAssetDefinition_SoundBase::GetThumbnailActionOverlay::__anon8990650c0b02()
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [InAssetData]
316 Возвращает UE::AudioEditor::IsSoundPlaying(InAssetData)
```

<a id="sym-1003850"></a>

## UAssetDefinition_SoundBase::GetThumbnailActionOverlay::__anon8990650c0c02

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 320 · function

```
FText UAssetDefinition_SoundBase::GetThumbnailActionOverlay::__anon8990650c0c02()
```

Лямбда AST · строки 320–327

```
319 Захват лямбды — [InAssetData]
321 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
323   Возвращает LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound")
326 Возвращает LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound")
```

<a id="sym-1003851"></a>

## UAssetDefinition_SoundBase::GetThumbnailActionOverlay::__anon8990650c0d02

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 330 · function

```
FReply UAssetDefinition_SoundBase::GetThumbnailActionOverlay::__anon8990650c0d02()
```

Лямбда AST · строки 330–341

```
329 Захват лямбды — [InAssetData]
331 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
333   Вызывает UE::AudioEditor::StopSound()
335 Иначе
338   Вызывает UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset()))
340 Возвращает FReply::Handled()
```

<a id="sym-1003852"></a>

## UAssetDefinition_SoundBase::ExecutePlaySound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 350 · function

```
void UAssetDefinition_SoundBase::ExecutePlaySound(const FToolMenuContext & InContext)
```

AST · строки 350–357

```
352 Если (USoundBase* Sound = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<USoundBase>(InContext))
355   Вызывает UE::AudioEditor::PlaySound(Sound)
```

<a id="sym-1003853"></a>

## UAssetDefinition_SoundBase::ExecuteStopSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 359 · function

```
void UAssetDefinition_SoundBase::ExecuteStopSound(const FToolMenuContext & InContext)
```

Передаёт управление UE::AudioEditor::StopSound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает UE::AudioEditor::StopSound()
```

<a id="sym-1003854"></a>

## UAssetDefinition_SoundBase::CanExecutePlayCommand

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 364 · function

```
bool UAssetDefinition_SoundBase::CanExecutePlayCommand(const FToolMenuContext & InContext)
```

AST · строки 364–372

```
366 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
368   Возвращает CBContext->SelectedAssets.Num() == 1
371 Возвращает false
```

<a id="sym-1003855"></a>

## UAssetDefinition_SoundBase::IsActionCheckedMute

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 374 · function

```
ECheckBoxState UAssetDefinition_SoundBase::IsActionCheckedMute(const FToolMenuContext & InContext)
```

AST · строки 374–403

```
376 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
377   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
379     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
382       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
384       Перебор — for (const FAssetData& SoundCueAsset : CBContext->GetSelectedAssetsOfType(USoundCue::StaticClass()))
386         Если (Debugger.IsMuteSoundCue(SoundCueAsset.AssetName))
388           Возвращает ECheckBoxState::Checked
392       Перебор — for (const FAssetData& SoundWaveAsset : CBContext->GetSelectedAssetsOfType(USoundWave::StaticClass()))
394         Если (Debugger.IsMuteSoundWave(SoundWaveAsset.AssetName))
396           Возвращает ECheckBoxState::Checked
402 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1003856"></a>

## UAssetDefinition_SoundBase::IsActionCheckedSolo

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 405 · function

```
ECheckBoxState UAssetDefinition_SoundBase::IsActionCheckedSolo(const FToolMenuContext & InContext)
```

AST · строки 405–434

```
407 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
409   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
411     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
413       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
415       Перебор — for (const FAssetData& SoundCueAsset : CBContext->GetSelectedAssetsOfType(USoundCue::StaticClass()))
417         Если (Debugger.IsSoloSoundCue(SoundCueAsset.AssetName))
419           Возвращает ECheckBoxState::Checked
423       Перебор — for (const FAssetData& SoundWaveAsset : CBContext->GetSelectedAssetsOfType(USoundWave::StaticClass()))
425         Если (Debugger.IsSoloSoundWave(SoundWaveAsset.AssetName))
427           Возвращает ECheckBoxState::Checked
433 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1003857"></a>

## UAssetDefinition_SoundBase::ExecuteMuteSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 436 · function

```
void UAssetDefinition_SoundBase::ExecuteMuteSound(const FToolMenuContext & InContext)
```

AST · строки 436–461

```
438 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
439   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
441     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
443       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
447       Объявляет — const bool bAnyMuted = IsActionCheckedMute(InContext) == ECheckBoxState::Checked;
449       Перебор — for (const FAssetData& SoundCueAsset : CBContext->GetSelectedAssetsOfType(USoundCue::StaticClass()))
451         Вызывает Debugger.SetMuteSoundCue(SoundCueAsset.AssetName, !bAnyMuted)
454       Перебор — for (const FAssetData& SoundWaveAsset : CBContext->GetSelectedAssetsOfType(USoundWave::StaticClass()))
456         Вызывает Debugger.SetMuteSoundWave(SoundWaveAsset.AssetName, !bAnyMuted)
```

<a id="sym-1003858"></a>

## UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 463 · function

```
bool UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos(const FToolMenuContext & InContext)
```

AST · строки 463–477

```
465 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
466   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
468     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
470       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
471       Возвращает Debugger.IsMuteOrSoloActive()
476 Возвращает false
```

<a id="sym-1003859"></a>

## UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 479 · function

```
void UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos(const FToolMenuContext & InContext)
```

AST · строки 479–491

```
481 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
482   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
484     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
486       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
487       Вызывает Debugger.ClearMutesAndSolos()
```

<a id="sym-1003860"></a>

## UAssetDefinition_SoundBase::ExecuteSoloSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 493 · function

```
void UAssetDefinition_SoundBase::ExecuteSoloSound(const FToolMenuContext & InContext)
```

AST · строки 493–519

```
495 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
496   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
498     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
500       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
505       Объявляет — const bool bAnySoloed = IsActionCheckedSolo(InContext) == ECheckBoxState::Checked;
507       Перебор — for (const FAssetData& SoundCueAsset : CBContext->GetSelectedAssetsOfType(USoundCue::StaticClass()))
509         Вызывает Debugger.SetSoloSoundCue(SoundCueAsset.AssetName, !bAnySoloed)
512       Перебор — for (const FAssetData& SoundWaveAsset : CBContext->GetSelectedAssetsOfType(USoundWave::StaticClass()))
514         Вызывает Debugger.SetSoloSoundWave(SoundWaveAsset.AssetName, !bAnySoloed)
```

<a id="sym-1003861"></a>

## UAssetDefinition_SoundBase::CanExecuteMuteCommand

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 521 · function

```
bool UAssetDefinition_SoundBase::CanExecuteMuteCommand(const FToolMenuContext & InContext)
```

AST · строки 521–553

```
523 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
524   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
526     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
529       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
531       Перебор — for (const FAssetData& SoundCueAsset : CBContext->GetSelectedAssetsOfType(USoundCue::StaticClass()))
533         Если (Debugger.IsSoloSoundCue(SoundCueAsset.AssetName))
535           Возвращает false
539       Перебор — for (const FAssetData& SoundWaveAsset : CBContext->GetSelectedAssetsOfType(USoundWave::StaticClass()))
541         Если (Debugger.IsSoloSoundWave(SoundWaveAsset.AssetName))
543           Возвращает false
548       Возвращает true
552 Возвращает false
```

<a id="sym-1003862"></a>

## UAssetDefinition_SoundBase::CanExecuteSoloCommand

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 555 · function

```
bool UAssetDefinition_SoundBase::CanExecuteSoloCommand(const FToolMenuContext & InContext)
```

AST · строки 555–586

```
557 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
558   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
560     Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
563       Объявляет — Audio::FAudioDebugger& Debugger = ADM->GetDebugger();
565       Перебор — for (const FAssetData& SoundCueAsset : CBContext->GetSelectedAssetsOfType(USoundCue::StaticClass()))
567         Если (Debugger.IsMuteSoundCue(SoundCueAsset.AssetName))
569           Возвращает false
573       Перебор — for (const FAssetData& SoundWaveAsset : CBContext->GetSelectedAssetsOfType(USoundWave::StaticClass()))
575         Если (Debugger.IsMuteSoundWave(SoundWaveAsset.AssetName))
577           Возвращает false
581       Возвращает true
585 Возвращает false
```

<a id="sym-1003863"></a>

## UAssetDefinition_SoundBase::IsPlayingContextAsset

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 588 · function

```
bool UAssetDefinition_SoundBase::IsPlayingContextAsset(const FToolMenuContext & InContext,bool bMustMatchContext)
```

AST · строки 588–620

```
590 Объявляет — const UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent();
591 Если (!PreviewComponent || !PreviewComponent->IsPlaying())
593   Возвращает false
596 Если (!bMustMatchContext)
598   Возвращает true
601 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
603   Если (CBContext->SelectedAssets.Num() == 1)
605     Если (const USoundBase* PreviewSound = PreviewComponent->Sound)
607       Объявляет — const FAssetData AssetData = CBContext->SelectedAssets.Last();
608       Если (AssetData.IsAssetLoaded())
610         Если (UObject* ContextObject = AssetData.GetAsset())
612           Возвращает PreviewSound->GetUniqueID() == ContextObject->GetUniqueID()
619 Возвращает false
```

<a id="sym-1003864"></a>

## UAssetDefinition_SoundBase::GetPlayingSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 622 · function

```
const USoundBase * UAssetDefinition_SoundBase::GetPlayingSound()
```

AST · строки 622–631

```
624 Объявляет — const UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent();
625 Если (!PreviewComponent || !PreviewComponent->IsPlaying())
627   Возвращает nullptr
630 Возвращает PreviewComponent->Sound.Get()
```

<a id="sym-1003865"></a>

## UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 633 · function

```
void UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions)
```

AST · строки 633–672

```
635 Объявляет — FAssetButtonActionExtension AssetButtonActionExtension { .PickTooltipAttribute = TAttribute<FText>::CreateLambda([InAssetData]() -> const FText { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { return LOCTEXT("SoundAudition_PlaySoundToolTip", "Stop selected sound"); } return LOCTEXT("SoundAudition_StopSoundToolTip", "Play selected sound"); }), .PickBrushAttribute = TAttribute<const FSlateBrush*>::CreateLambda([InAssetData]() -> const FSlateBrush* { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { return FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Small"); } return FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Small"); }), .OnClicked = FOnClicked::CreateLambda([InAssetData]() -> FReply { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { UE::AudioEditor::StopSound(); } else { // Load and play sound UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset())); } return FReply::Handled(); }) };
671 Вызывает OutExtensions.Add(AssetButtonActionExtension)
```

<a id="sym-1003866"></a>

## UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions::__anon8990650c0e02

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 638 · function

```
const FText UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions::__anon8990650c0e02()
```

Лямбда AST · строки 638–645

```
637 Захват лямбды — [InAssetData]
639 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
641   Возвращает LOCTEXT("SoundAudition_PlaySoundToolTip", "Stop selected sound")
644 Возвращает LOCTEXT("SoundAudition_StopSoundToolTip", "Play selected sound")
```

<a id="sym-1003867"></a>

## UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions::__anon8990650c0f02

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 646 · function

```
const FSlateBrush * UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions::__anon8990650c0f02()
```

Лямбда AST · строки 646–654

```
646 Захват лямбды — [InAssetData]
648 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
650   Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Small")
653 Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Small")
```

<a id="sym-1003868"></a>

## UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions::__anon8990650c1002

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 656 · function

```
FReply UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions::__anon8990650c1002()
```

Лямбда AST · строки 656–668

```
655 Захват лямбды — [InAssetData]
657 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
659   Вызывает UE::AudioEditor::StopSound()
661 Иначе
664   Вызывает UE::AudioEditor::PlaySound(Cast<USoundBase>(InAssetData.GetAsset()))
667 Возвращает FReply::Handled()
```

<a id="sym-1003869"></a>

## UAssetDefinition_SoundBase::RebuildSoundContextMenuSections

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 674 · function

```
TArray<FToolMenuSection * > UAssetDefinition_SoundBase::RebuildSoundContextMenuSections() const
```

AST · строки 674–707

```
676 Объявляет — const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>();
677 Если (!EdSettings)
679   Возвращает { }
682 Объявляет — TArray<FToolMenuSection*> AssetSections = Super::RebuildSoundContextMenuSections();
684 Объявляет — const UEnum* EnumClass = StaticEnum<EToolMenuInsertType>();
685 Вызывает check(EnumClass)
686 Объявляет — const EToolMenuInsertType InsertType = static_cast<EToolMenuInsertType>(EnumClass->GetValueByName(EdSettings->MenuPosition));
688 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(GetAssetClass());
689 Вызывает check(Menu)
691 Объявляет — FToolMenuSection& PlaySection = Menu->FindOrAddSection("Playback");
692 Записывает в PlaySection.Label значение LOCTEXT("PlaybackActions_Label", "Playback")
694 Если (InsertType == EToolMenuInsertType::Last)
696   Записывает в AssetSections.Last()->InsertPosition значение FToolMenuInsert("Playback", EToolMenuInsertType::Before)
697   Записывает в PlaySection.InsertPosition значение FToolMenuInsert(FName(), EToolMenuInsertType::Last)
699 Иначе
701   Записывает в PlaySection.InsertPosition значение FToolMenuInsert(FName(), EToolMenuInsertType::First)
702   Записывает в AssetSections.Last()->InsertPosition значение FToolMenuInsert("Playback", EToolMenuInsertType::After)
705 Вызывает AssetSections.Add(&PlaySection)
706 Возвращает AssetSections
```

<a id="sym-1003870"></a>

## MenuExtension_SoundBase::RegisterAssetActions

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 711 · function

```
void MenuExtension_SoundBase::RegisterAssetActions(UClass * InClass)
```

AST · строки 711–821

```
713 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(InClass);
715 Объявляет — FToolMenuSection* PlaySection = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Playback");
716 Вызывает check(PlaySection)
718 Вызывает PlaySection->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == USoundWave::StaticClass()->GetClassPathName() || AssetData.AssetClassPath == USoundCue::StaticClass()->GetClassPathName()) { auto IsPlayingThis = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; auto IsNotPlayingThis = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; auto IsNotPlayingAny = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); }; auto IsPlayingAny = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); }; auto IsPlayingOther = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */) && !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; { const TAttribute<FText> Label = LOCTEXT("Sound_PlaySound", "Play"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_PlaySoundTooltip", "Plays the selected sound."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecutePlayCommand); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsNotPlayingThis); InSection.AddMenuEntry("Sound_PlaySound", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Sound_RestartSound", "Restart"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_RestartSoundTooltip", "Restarts the selected sound."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cascade.RestartInLevel.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecutePlayCommand); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingThis); InSection.AddMenuEntry("Sound_RestartSound", Label, ToolTip, Icon, UIAction); } { // Stop const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small"); { // Selected const TAttribute<FText> StopSelectedToolTip = LOCTEXT("Sound_StopSoundTooltip", "Stops the selected sound."); { const TAttribute<FText> Label = LOCTEXT("Sound_StopSoundDisabled", "Stop"); FToolUIAction UIAction; UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda(IsPlayingThis); UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteStopSound); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda([IsNotPlayingAny, IsPlayingThis](const FToolMenuContext& Context) { return IsNotPlayingAny(Context) || IsPlayingThis(Context); }); InSection.AddMenuEntry("Sound_StopSound", Label, StopSelectedToolTip, Icon, UIAction); } } { // Other const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([]() { if (const USoundBase* OtherSound = UAssetDefinition_SoundBase::GetPlayingSound()) { return FText::Format(LOCTEXT("Sound_StopSoundOtherFormat", "Stop ({0})"), FText::FromName(OtherSound->GetFName())); } return LOCTEXT("Sound_StopSoundOther", "Stop (Other)"); }); const TAttribute<FText> ToolTip = LOCTEXT("Sound_StopOtherSoundTooltip", "Stops the currently previewing (other) sound."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteStopSound); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingOther); InSection.AddMenuEntry("Sound_StopOtherSound", Label, ToolTip, Icon, UIAction); } } { const TAttribute<FText> Label = LOCTEXT("Sound_MuteSound", "Mute"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundTooltip", "Mutes the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteMuteSound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteMuteCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_SoundBase::IsActionCheckedMute); InSection.AddMenuEntry("Sound_SoundMute", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton); } { const TAttribute<FText> Label = LOCTEXT("Sound_SoloSound", "Solo"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundTooltip", "Solos the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteSoloSound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteSoloCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_SoundBase::IsActionCheckedSolo); InSection.AddMenuEntry("Sound_StopSolo", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton); } { const TAttribute<FText> Label = LOCTEXT("Sound_ClearMutedSoloed", "Clear Muted/Soloed"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_ClearMutedSoloedTooltip", "Clear all flags to mute/solo specific assets."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.DiffersFromDefault"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos); UIAction.IsActionVisibleDelegate = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos); InSection.AddMenuEntry("Sound_ClearMuteSoloSettings", Label, ToolTip, Icon, UIAction); } } } } }))
```

<a id="sym-1003871"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 719 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102(FToolMenuSection& InSection)
```

Лямбда AST · строки 719–820

```
718 Захват лямбды — []
720 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
722   Если (Context->SelectedAssets.Num() > 0)
724     Объявляет — const FAssetData& AssetData = Context->SelectedAssets[0];
725     Если (AssetData.AssetClassPath == USoundWave::StaticClass()->GetClassPathName() || AssetData.AssetClassPath == USoundCue::StaticClass()->GetClassPathName())
727       Объявляет — auto IsPlayingThis = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); };
728       Объявляет — auto IsNotPlayingThis = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); };
729       Объявляет — auto IsNotPlayingAny = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); };
730       Объявляет — auto IsPlayingAny = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); };
731       Объявляет — auto IsPlayingOther = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */) && !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); };
734       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_PlaySound", "Play");
735       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_PlaySoundTooltip", "Plays the selected sound.");
736       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small");
738       Объявляет — FToolUIAction UIAction;
739       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecutePlaySound)
740       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecutePlayCommand)
741       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda(IsNotPlayingThis)
742       Вызывает InSection.AddMenuEntry("Sound_PlaySound", Label, ToolTip, Icon, UIAction)
745       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_RestartSound", "Restart");
746       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_RestartSoundTooltip", "Restarts the selected sound.");
747       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cascade.RestartInLevel.Small");
749       Объявляет — FToolUIAction UIAction;
750       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecutePlaySound)
751       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecutePlayCommand)
752       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingThis)
753       Вызывает InSection.AddMenuEntry("Sound_RestartSound", Label, ToolTip, Icon, UIAction)
756       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small");
758       Объявляет — const TAttribute<FText> StopSelectedToolTip = LOCTEXT("Sound_StopSoundTooltip", "Stops the selected sound.");
760       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_StopSoundDisabled", "Stop");
762       Объявляет — FToolUIAction UIAction;
763       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda(IsPlayingThis)
764       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteStopSound)
765       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda([IsNotPlayingAny, IsPlayingThis](const FToolMenuContext& Context) { return IsNotPlayingAny(Context) || IsPlayingThis(Context); })
766       Вызывает InSection.AddMenuEntry("Sound_StopSound", Label, StopSelectedToolTip, Icon, UIAction)
770       Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([]() { if (const USoundBase* OtherSound = UAssetDefinition_SoundBase::GetPlayingSound()) { return FText::Format(LOCTEXT("Sound_StopSoundOtherFormat", "Stop ({0})"), FText::FromName(OtherSound->GetFName())); } return LOCTEXT("Sound_StopSoundOther", "Stop (Other)"); });
778       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_StopOtherSoundTooltip", "Stops the currently previewing (other) sound.");
779       Объявляет — FToolUIAction UIAction;
780       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteStopSound)
781       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingOther)
782       Вызывает InSection.AddMenuEntry("Sound_StopOtherSound", Label, ToolTip, Icon, UIAction)
786       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_MuteSound", "Mute");
787       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundTooltip", "Mutes the selected sounds.");
788       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small");
790       Объявляет — FToolUIAction UIAction;
791       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteMuteSound)
792       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteMuteCommand)
793       Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_SoundBase::IsActionCheckedMute)
794       Вызывает InSection.AddMenuEntry("Sound_SoundMute", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton)
797       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_SoloSound", "Solo");
798       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundTooltip", "Solos the selected sounds.");
799       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small");
801       Объявляет — FToolUIAction UIAction;
802       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteSoloSound)
803       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteSoloCommand)
804       Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_SoundBase::IsActionCheckedSolo)
805       Вызывает InSection.AddMenuEntry("Sound_StopSolo", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton)
808       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_ClearMutedSoloed", "Clear Muted/Soloed");
809       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_ClearMutedSoloedTooltip", "Clear all flags to mute/solo specific assets.");
810       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.DiffersFromDefault");
812       Объявляет — FToolUIAction UIAction;
813       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos)
814       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos)
815       Вызывает InSection.AddMenuEntry("Sound_ClearMuteSoloSettings", Label, ToolTip, Icon, UIAction)
```

<a id="sym-1003872"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1202

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 727 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 727–727

```
727 Захват лямбды — []
727 Возвращает UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */)
```

<a id="sym-1003873"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1302

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 728 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1302(const FToolMenuContext& InContext)
```

Лямбда AST · строки 728–728

```
728 Захват лямбды — []
728 Возвращает !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */)
```

<a id="sym-1003874"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1402

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 729 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1402(const FToolMenuContext& InContext)
```

Лямбда AST · строки 729–729

```
729 Захват лямбды — []
729 Возвращает !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */)
```

<a id="sym-1003875"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1502

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 730 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1502(const FToolMenuContext& InContext)
```

Лямбда AST · строки 730–730

```
730 Захват лямбды — []
730 Возвращает UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */)
```

<a id="sym-1003876"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1602

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 731 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1602(const FToolMenuContext& InContext)
```

Лямбда AST · строки 731–731

```
731 Захват лямбды — []
731 Возвращает UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */) && !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */)
```

<a id="sym-1003877"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1702

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 765 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1702(const FToolMenuContext& Context)
```

Лямбда AST · строки 765–765

```
765 Захват лямбды — [IsNotPlayingAny, IsPlayingThis]
765 Возвращает IsNotPlayingAny(Context) || IsPlayingThis(Context)
```

<a id="sym-1003878"></a>

## MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1802

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 771 · function

```
MenuExtension_SoundBase::RegisterAssetActions::__anon8990650c1102::__anon8990650c1802()
```

Лямбда AST · строки 771–777

```
770 Захват лямбды — []
772 Если (const USoundBase* OtherSound = UAssetDefinition_SoundBase::GetPlayingSound())
774   Возвращает FText::Format(LOCTEXT("Sound_StopSoundOtherFormat", "Stop ({0})"), FText::FromName(OtherSound->GetFName()))
776 Возвращает LOCTEXT("Sound_StopSoundOther", "Stop (Other)")
```

<a id="sym-1003879"></a>

## MenuExtension_SoundBase::__anon8990650c1902

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 824 · function

```
MenuExtension_SoundBase::__anon8990650c1902
```

Лямбда AST · строки 824–834

```
823 Захват лямбды — []
825 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Note: we can't do this with USoundBase because UMetaSoundSource and others may need to do special actions on these actions.
			// Since these actions are registered via delayed static callbacks, there's not a clean why to do this with inheritance. RegisterAssetActions(USoundCue::StaticClass()); RegisterAssetActions(USoundWave::StaticClass()); }))
```

<a id="sym-1003880"></a>

## MenuExtension_SoundBase::__anon8990650c1902::__anon8990650c1a02

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundBase.cpp, строка 826 · function

```
MenuExtension_SoundBase::__anon8990650c1902::__anon8990650c1a02()
```

Лямбда AST · строки 826–833

```
825 Захват лямбды — []
827 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
831 Вызывает RegisterAssetActions(USoundCue::StaticClass())
832 Вызывает RegisterAssetActions(USoundWave::StaticClass())
```

<a id="sym-1003881"></a>

## UAssetDefinition_SoundClass::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 13 · function

```
EAssetCommandResult UAssetDefinition_SoundClass::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 13–23

```
15 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
17 Перебор — for (USoundClass* SoundClass : OpenArgs.LoadObjects<USoundClass>())
19   Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>( "AudioEditor" );
20   Вызывает AudioEditorModule->CreateSoundClassEditor(Mode, OpenArgs.ToolkitHost, SoundClass)
22 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1003882"></a>

## MenuExtension::SoundClass::ExecuteMute

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 27 · function

```
void MenuExtension::SoundClass::ExecuteMute(const FToolMenuContext & InContext)
```

AST · строки 27–44

```
29 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
30   Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
31   Если (CBContext == nullptr)
33     Завершает вызов без значения
36   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
38     Перебор — for (USoundClass* SoundClass : CBContext->LoadSelectedObjects<USoundClass>())
40       Вызывает ADM->GetDebugger().ToggleMuteSoundClass(SoundClass->GetFName())
```

<a id="sym-1003883"></a>

## MenuExtension::SoundClass::ExecuteSolo

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 46 · function

```
void MenuExtension::SoundClass::ExecuteSolo(const FToolMenuContext & InContext)
```

AST · строки 46–63

```
48 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
49   Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
50   Если (CBContext == nullptr)
52     Завершает вызов без значения
55   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
57     Перебор — for (USoundClass* SoundClass : CBContext->LoadSelectedObjects<USoundClass>())
59       Вызывает ADM->GetDebugger().ToggleSoloSoundClass(SoundClass->GetFName())
```

<a id="sym-1003884"></a>

## MenuExtension::SoundClass::IsActionCheckedMute

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 65 · function

```
ECheckBoxState MenuExtension::SoundClass::IsActionCheckedMute(const FToolMenuContext & InContext)
```

AST · строки 65–86

```
67 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
68   Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
69   Если (CBContext == nullptr)
71     Возвращает ECheckBoxState::Undetermined
74   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
76     Перебор — for (USoundClass* SoundClass : CBContext->LoadSelectedObjects<USoundClass>())
78       Если (ADM->GetDebugger().IsMuteSoundClass(SoundClass->GetFName()))
80         Возвращает ECheckBoxState::Checked
85 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1003885"></a>

## MenuExtension::SoundClass::IsActionCheckedSolo

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 88 · function

```
ECheckBoxState MenuExtension::SoundClass::IsActionCheckedSolo(const FToolMenuContext & InContext)
```

AST · строки 88–109

```
90 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
91   Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
92   Если (CBContext == nullptr)
94     Возвращает ECheckBoxState::Undetermined
97   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
99     Перебор — for (USoundClass* SoundClass : CBContext->LoadSelectedObjects<USoundClass>())
101       Если (ADM->GetDebugger().IsSoloSoundClass(SoundClass->GetFName()))
103         Возвращает ECheckBoxState::Checked
108 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1003886"></a>

## MenuExtension::SoundClass::CanExecuteMuteCommand

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 111 · function

```
bool MenuExtension::SoundClass::CanExecuteMuteCommand(const FToolMenuContext & InContext)
```

AST · строки 111–135

```
113 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
114   Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
115   Если (CBContext == nullptr)
117     Возвращает false
120   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
123     Перебор — for (USoundClass* SoundClass : CBContext->LoadSelectedObjects<USoundClass>())
125       Если (ADM->GetDebugger().IsSoloSoundClass(SoundClass->GetFName()))
127         Возвращает false
131     Возвращает true
134 Возвращает false
```

<a id="sym-1003887"></a>

## MenuExtension::SoundClass::CanExecuteSoloCommand

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 137 · function

```
bool MenuExtension::SoundClass::CanExecuteSoloCommand(const FToolMenuContext & InContext)
```

AST · строки 137–161

```
139 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
140   Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
141   Если (CBContext == nullptr)
143     Возвращает false
146   Если (FAudioDeviceManager* ADM = GEditor->GetAudioDeviceManager())
149     Перебор — for (USoundClass* SoundClass : CBContext->LoadSelectedObjects<USoundClass>())
151       Если (ADM->GetDebugger().IsMuteSoundClass(SoundClass->GetFName()))
153         Возвращает false
157     Возвращает true
160 Возвращает false
```

<a id="sym-1003888"></a>

## MenuExtension::SoundClass::__anon12c0e4470102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 164 · function

```
MenuExtension::SoundClass::__anon12c0e4470102
```

Лямбда AST · строки 164–216

```
163 Захват лямбды — []
165 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Sound Class Action Registration { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USoundClass::StaticClass()); FToolMenuSection& PlaybackSection = Menu->FindOrAddSection("GetAssetActions"); PlaybackSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == USoundClass::StaticClass()->GetClassPathName()) { // Mute { const TAttribute<FText> Label = LOCTEXT("Sound_MuteSoundClass", "Mute"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundClassTooltip", "Mutes anything using this SoundClass"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small"); constexpr EUserInterfaceActionType ActionType = EUserInterfaceActionType::ToggleButton; FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMute); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteMuteCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&IsActionCheckedMute); InSection.AddMenuEntry("SoundClass_Mute", Label, ToolTip, Icon, UIAction, ActionType); } // Solo { const TAttribute<FText> Label = LOCTEXT("Sound_SoloSoundClass", "Solo"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundClassTooltip", "Solos the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small"); constexpr EUserInterfaceActionType ActionType = EUserInterfaceActionType::ToggleButton; FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteSolo); UIAction.CanExecuteAction = FToolMenuIsActionButtonVisible::CreateStatic(&CanExecuteSoloCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&IsActionCheckedSolo); InSection.AddMenuEntry("SoundClass_Solo", Label, ToolTip, Icon, UIAction, ActionType); } } } } })); } }))
```

<a id="sym-1003889"></a>

## MenuExtension::SoundClass::__anon12c0e4470102::__anon12c0e4470202

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 166 · function

```
MenuExtension::SoundClass::__anon12c0e4470102::__anon12c0e4470202()
```

Лямбда AST · строки 166–215

```
165 Захват лямбды — []
167 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
171 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USoundClass::StaticClass());
173 Объявляет — FToolMenuSection& PlaybackSection = Menu->FindOrAddSection("GetAssetActions");
174 Вызывает PlaybackSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == USoundClass::StaticClass()->GetClassPathName()) { // Mute { const TAttribute<FText> Label = LOCTEXT("Sound_MuteSoundClass", "Mute"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundClassTooltip", "Mutes anything using this SoundClass"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small"); constexpr EUserInterfaceActionType ActionType = EUserInterfaceActionType::ToggleButton; FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMute); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteMuteCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&IsActionCheckedMute); InSection.AddMenuEntry("SoundClass_Mute", Label, ToolTip, Icon, UIAction, ActionType); } // Solo { const TAttribute<FText> Label = LOCTEXT("Sound_SoloSoundClass", "Solo"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundClassTooltip", "Solos the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small"); constexpr EUserInterfaceActionType ActionType = EUserInterfaceActionType::ToggleButton; FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteSolo); UIAction.CanExecuteAction = FToolMenuIsActionButtonVisible::CreateStatic(&CanExecuteSoloCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&IsActionCheckedSolo); InSection.AddMenuEntry("SoundClass_Solo", Label, ToolTip, Icon, UIAction, ActionType); } } } } }))
```

<a id="sym-1003890"></a>

## MenuExtension::SoundClass::__anon12c0e4470102::__anon12c0e4470202::__anon12c0e4470302

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.cpp, строка 175 · function

```
MenuExtension::SoundClass::__anon12c0e4470102::__anon12c0e4470202::__anon12c0e4470302(FToolMenuSection& InSection)
```

Лямбда AST · строки 175–213

```
174 Захват лямбды — []
176 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
178   Если (Context->SelectedAssets.Num() > 0)
180     Объявляет — const FAssetData& AssetData = Context->SelectedAssets[0];
181     Если (AssetData.AssetClassPath == USoundClass::StaticClass()->GetClassPathName())
185       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_MuteSoundClass", "Mute");
186       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundClassTooltip", "Mutes anything using this SoundClass");
187       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small");
188       Объявляет — constexpr EUserInterfaceActionType ActionType = EUserInterfaceActionType::ToggleButton;
190       Объявляет — FToolUIAction UIAction;
191       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteMute)
192       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteMuteCommand)
193       Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&IsActionCheckedMute)
194       Вызывает InSection.AddMenuEntry("SoundClass_Mute", Label, ToolTip, Icon, UIAction, ActionType)
199       Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_SoloSoundClass", "Solo");
200       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundClassTooltip", "Solos the selected sounds.");
201       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small");
202       Объявляет — constexpr EUserInterfaceActionType ActionType = EUserInterfaceActionType::ToggleButton;
204       Объявляет — FToolUIAction UIAction;
205       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteSolo)
206       Записывает в UIAction.CanExecuteAction значение FToolMenuIsActionButtonVisible::CreateStatic(&CanExecuteSoloCommand)
207       Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&IsActionCheckedSolo)
208       Вызывает InSection.AddMenuEntry("SoundClass_Solo", Label, ToolTip, Icon, UIAction, ActionType)
```

<a id="sym-1003891"></a>

## UAssetDefinition_SoundClass::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.h, строка 14 · function

```
FText UAssetDefinition_SoundClass::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundClass", "Sound Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundClass", "Sound Class")
```

<a id="sym-1003892"></a>

## UAssetDefinition_SoundClass::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.h, строка 15 · function

```
FLinearColor UAssetDefinition_SoundClass::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 175, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(255, 175, 0)
```

<a id="sym-1003893"></a>

## UAssetDefinition_SoundClass::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundClass::GetAssetClass() const
```

Возвращает результат USoundClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает USoundClass::StaticClass()
```

<a id="sym-1003894"></a>

## UAssetDefinition_SoundClass::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundClass::GetAssetCategories() const
```

AST · строки 17–27

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundClassSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundClassSubMenuSection", "Properties"), ECategoryMenuType::Section)) };
26 Возвращает Categories
```

<a id="sym-1003895"></a>

## UAssetDefinition_SoundClass::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundClass.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_SoundClass::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003881)

<a id="sym-1003896"></a>

## UAssetDefinition_SoundConcurrency::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundConcurrency.h, строка 19 · function

```
FText UAssetDefinition_SoundConcurrency::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundConcurrency", "Concurrency". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundConcurrency", "Concurrency")
```

<a id="sym-1003897"></a>

## UAssetDefinition_SoundConcurrency::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundConcurrency.h, строка 20 · function

```
FLinearColor UAssetDefinition_SoundConcurrency::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(77, 100, 139))
```

<a id="sym-1003898"></a>

## UAssetDefinition_SoundConcurrency::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundConcurrency.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundConcurrency::GetAssetClass() const
```

Возвращает результат USoundConcurrency::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает USoundConcurrency::StaticClass()
```

<a id="sym-1003899"></a>

## UAssetDefinition_SoundConcurrency::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundConcurrency.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundConcurrency::GetAssetCategories() const
```

AST · строки 22–32

```
24 Объявляет — static const auto PinnedCategories = { EAssetCategoryPaths::Audio };
25 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetTypeActions", "AssetSoundConcurrencySubMenu", "Property Settings")) };
27 Если (GetDefault<UAudioEditorSettings>()->bPinSoundConcurrencyInAssetMenu)
29   Возвращает PinnedCategories
31 Возвращает Categories
```

<a id="sym-1003900"></a>

## UAssetDefinition_SoundCue::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.cpp, строка 42 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundCue::GetAssetCategories() const
```

AST · строки 42–53

```
44 Объявляет — static const auto Pinned_Categories = { EAssetCategoryPaths::Audio };
45 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, LOCTEXT("SoundCue_SubMenu", "Sources")) };
47 Если (GetDefault<UAudioEditorSettings>()->bPinSoundCueInAssetMenu)
49   Возвращает Pinned_Categories
52 Возвращает Categories
```

<a id="sym-1003901"></a>

## UAssetDefinition_SoundCue::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.cpp, строка 55 · function

```
EAssetCommandResult UAssetDefinition_SoundCue::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 55–65

```
57 Объявляет — IAudioEditorModule& AudioEditorModule = FModuleManager::LoadModuleChecked<IAudioEditorModule>( "AudioEditor" );
59 Перебор — for (USoundCue* SoundCue : OpenArgs.LoadObjects<USoundCue>())
61   Вызывает AudioEditorModule.CreateSoundCueEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, SoundCue)
64 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1003902"></a>

## MenuExtension_SoundCue::CanExecuteConsolidateAttenuation

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.cpp, строка 72 · function

```
bool MenuExtension_SoundCue::CanExecuteConsolidateAttenuation(const FToolMenuContext & MenuContext)
```

AST · строки 72–75

```
74 Возвращает UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(MenuContext) > 1
```

<a id="sym-1003903"></a>

## MenuExtension_SoundCue::ExecuteConsolidateAttenuation

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.cpp, строка 77 · function

```
void MenuExtension_SoundCue::ExecuteConsolidateAttenuation(const FToolMenuContext & MenuContext)
```

AST · строки 77–144

```
79 Объявляет — TMap<FSoundAttenuationSettings*, TArray<USoundCue*>> UnmatchedAttenuations;
81 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
83   Перебор — for (USoundCue* SoundCue : Context->LoadSelectedObjects<USoundCue>())
85     Объявляет — bool bFound = false;
86     Если ( SoundCue && SoundCue->bOverrideAttenuation )
88       Цикл — for (auto UnmatchedIt = UnmatchedAttenuations.CreateIterator(); UnmatchedIt; ++UnmatchedIt)
91         Если (SoundCue->AttenuationOverrides == *UnmatchedIt.Key())
93           Вызывает UnmatchedIt.Value().Add(SoundCue)
94           Записывает в bFound значение true
95           Выходит из ближайшего цикла или switch — break;
98       Если (!bFound)
100         Вызывает UnmatchedAttenuations.FindOrAdd(&SoundCue->AttenuationOverrides).Add(SoundCue)
106 Если (UnmatchedAttenuations.Num() > 0)
108   Объявляет — FString DefaultSuffix;
109   Объявляет — TArray<UObject*> ObjectsToSync;
111   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
112   Объявляет — USoundAttenuationFactory* Factory = NewObject<USoundAttenuationFactory>();
114   Цикл — for (auto UnmatchedIt = UnmatchedAttenuations.CreateConstIterator(); UnmatchedIt; ++UnmatchedIt)
116     Если (UnmatchedIt.Value().Num() > 1)
118       Объявляет — FString Name;
119       Объявляет — FString PackageName;
120       Вызывает AssetToolsModule.Get().CreateUniqueAssetName("/Game/Sounds/SoundAttenuations/SharedAttenuation", DefaultSuffix, PackageName, Name)
122       Объявляет — USoundAttenuation* SoundAttenuation = Cast<USoundAttenuation>(AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), USoundAttenuation::StaticClass(), Factory));
123       Если (SoundAttenuation)
125         Записывает в SoundAttenuation->Attenuation значение *UnmatchedIt.Key()
127         Цикл — for (int32 SoundCueIndex = 0; SoundCueIndex < UnmatchedIt.Value().Num(); ++SoundCueIndex)
129           Объявляет — USoundCue* SoundCue = UnmatchedIt.Value()[SoundCueIndex];
130           Записывает в SoundCue->bOverrideAttenuation значение false
131           Записывает в SoundCue->AttenuationSettings значение SoundAttenuation
132           Вызывает SoundCue->MarkPackageDirty()
138   Если ( ObjectsToSync.Num() > 0 )
140     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
141     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-1003904"></a>

## MenuExtension_SoundCue::__anonf30f0dae0102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.cpp, строка 146 · function

```
MenuExtension_SoundCue::__anonf30f0dae0102
```

Лямбда AST · строки 146–167

```
146 Захват лямбды — []
147 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); { const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundCue::StaticClass()); FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound"); Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("SoundCue_ConsolidateAttenuation", "Consolidate Attenuation"); const TAttribute<FText> ToolTip = LOCTEXT("SoundCue_ConsolidateAttenuationTooltip", "Creates shared attenuation packages for sound cues with identical override attenuation settings."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.SoundConsolidation.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConsolidateAttenuation); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteConsolidateAttenuation); InSection.AddMenuEntry("SoundCue_ConsolidateAttenuation", Label, ToolTip, Icon, UIAction); })); } }))
```

<a id="sym-1003905"></a>

## MenuExtension_SoundCue::__anonf30f0dae0102::__anonf30f0dae0202

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.cpp, строка 148 · function

```
MenuExtension_SoundCue::__anonf30f0dae0102::__anonf30f0dae0202()
```

Лямбда AST · строки 148–166

```
147 Захват лямбды — []
149 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
152 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundCue::StaticClass());
153 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
154 Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("SoundCue_ConsolidateAttenuation", "Consolidate Attenuation"); const TAttribute<FText> ToolTip = LOCTEXT("SoundCue_ConsolidateAttenuationTooltip", "Creates shared attenuation packages for sound cues with identical override attenuation settings."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.SoundConsolidation.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConsolidateAttenuation); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteConsolidateAttenuation); InSection.AddMenuEntry("SoundCue_ConsolidateAttenuation", Label, ToolTip, Icon, UIAction); }))
```

<a id="sym-1003906"></a>

## MenuExtension_SoundCue::__anonf30f0dae0102::__anonf30f0dae0202::__anonf30f0dae0302

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.cpp, строка 155 · function

```
MenuExtension_SoundCue::__anonf30f0dae0102::__anonf30f0dae0202::__anonf30f0dae0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 155–164

```
154 Захват лямбды — []
156 Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundCue_ConsolidateAttenuation", "Consolidate Attenuation");
157 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundCue_ConsolidateAttenuationTooltip", "Creates shared attenuation packages for sound cues with identical override attenuation settings.");
158 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.SoundConsolidation.Small");
160 Объявляет — FToolUIAction UIAction;
161 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteConsolidateAttenuation)
162 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteConsolidateAttenuation)
163 Вызывает InSection.AddMenuEntry("SoundCue_ConsolidateAttenuation", Label, ToolTip, Icon, UIAction)
```

<a id="sym-1003907"></a>

## UAssetDefinition_SoundCue::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.h, строка 17 · function

```
FText UAssetDefinition_SoundCue::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundCue", "Sound Cue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundCue", "Sound Cue")
```

<a id="sym-1003908"></a>

## UAssetDefinition_SoundCue::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.h, строка 18 · function

```
FLinearColor UAssetDefinition_SoundCue::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(0, 175, 255))
```

<a id="sym-1003909"></a>

## UAssetDefinition_SoundCue::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundCue::GetAssetClass() const
```

Возвращает результат USoundCue::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает USoundCue::StaticClass()
```

<a id="sym-1003910"></a>

## UAssetDefinition_SoundCue::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundCue::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003900)

<a id="sym-1003911"></a>

## UAssetDefinition_SoundCue::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundCue.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_SoundCue::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003901)

<a id="sym-1003912"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.cpp, строка 15 · function

```
FText UAssetDefinition_SoundEffectPresetDynamic::GetAssetDisplayName() const
```

AST · строки 15–33

```
17 Если (!EffectPresetCDO.IsValid())
19   Возвращает LOCTEXT("AssetDefinition_SoundEffectPresetDynamic", "Sound Effect Preset Base (Invalid)")
22 Объявляет — const FText AssetActionName = EffectPresetCDO->GetAssetActionName();
23 Если (AssetActionName.IsEmpty())
25   Объявляет — FString ClassName;
26   Вызывает EffectPresetCDO->GetClass()->GetName(ClassName)
27   Вызывает ensureMsgf(false, TEXT("U%sGetAssetActionName not implemented. Please check that EFFECT_PRESET_METHODS(EffectClassName) is at the top of the declaration of %s."), *ClassName, *ClassName)
28   Объявляет — const FString DefaultName = ClassName + FString(TEXT(" (Error: EFFECT_PRESET_METHODS() Not Used in Class Declaration)"));
29   Возвращает FText::FromString(DefaultName)
32 Возвращает EffectPresetCDO->GetAssetActionName()
```

<a id="sym-1003913"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.cpp, строка 35 · function

```
FLinearColor UAssetDefinition_SoundEffectPresetDynamic::GetAssetColor() const
```

AST · строки 35–43

```
37 Если (!EffectPresetCDO.IsValid())
39   Возвращает FColor::White
42 Возвращает EffectPresetCDO->GetPresetColor()
```

<a id="sym-1003914"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.cpp, строка 45 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundEffectPresetDynamic::GetAssetClass() const
```

AST · строки 45–62

```
47 Если (!EffectPresetCDO.IsValid())
49   Возвращает USoundEffectPreset::StaticClass()
52 Объявляет — const UClass* SupportedClass = EffectPresetCDO->GetSupportedClass();
53 Если (SupportedClass == nullptr)
55   Объявляет — FString ClassName;
56   Вызывает EffectPresetCDO->GetClass()->GetName(ClassName)
57   Вызывает ensureMsgf(false, TEXT("U%s::GetSupportedClass not implemented. Please check that EFFECT_PRESET_METHODS(EffectClassName) is at the top of the declaration of %s."), *ClassName, *ClassName)
58   Возвращает EffectPresetCDO->GetClass()
61 Возвращает SupportedClass
```

<a id="sym-1003915"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.cpp, строка 64 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundEffectPresetDynamic::GetAssetCategories() const
```

AST · строки 64–80

```
66 Если (!EffectPresetCDO.IsValid() || !EffectPresetCDO->CanFilter())
68   Объявляет — static const TArray<FAssetCategoryPath> EmptyCategory = TArray<FAssetCategoryPath>();
69   Возвращает EmptyCategory
72 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectPresetSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectPresetSubMenuSection", "DSP Effects and Synthesis"), ECategoryMenuType::Section)) };
79 Возвращает Categories
```

<a id="sym-1003916"></a>

## UAssetDefinition_SoundEffectPresetDynamic::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.cpp, строка 82 · function

```
EAssetCommandResult UAssetDefinition_SoundEffectPresetDynamic::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 82–136

```
84 Объявляет — EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
86 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
87 Если (UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr)
89   Если (UAudioWidgetSubsystem* WidgetSubsystem = GEngine ? GEngine->GetEngineSubsystem<UAudioWidgetSubsystem>() : nullptr)
91     Цикл — for (int32 Index = Objects.Num() - 1; Index >= 0; --Index)
93       Объявляет — USoundEffectPreset* Preset = Cast<USoundEffectPreset>(Objects[Index]);
94       Если (!Preset)
96         Переходит к следующей итерации — continue;
99       Объявляет — auto FilterFunction = [InPresetClass = Preset->GetClass()](UUserWidget* UserWidget) { TSubclassOf<USoundEffectPreset> PresetClass = ISoundEffectPresetWidgetInterface::Execute_GetClass(UserWidget); while (PresetClass) { if (PresetClass == InPresetClass) { return true; } PresetClass = PresetClass->GetSuperClass(); } return false; };
115       Объявляет — TArray<UUserWidget*> UserWidgets = WidgetSubsystem->CreateUserWidgets(*World, USoundEffectPresetWidgetInterface::StaticClass(), FilterFunction);
116       Если (!UserWidgets.IsEmpty())
118         Объявляет — TSharedRef<FSoundEffectPresetEditor> PresetEditor = MakeShared<FSoundEffectPresetEditor>();
119         Вызывает PresetEditor->Init(Mode, OpenArgs.ToolkitHost, Preset, UserWidgets)
120         Вызывает Objects.RemoveAt(Index)
127 Перебор — for (UObject* Object : Objects)
129   Если (USoundEffectPreset* Preset = Cast<USoundEffectPreset>(Object))
131     Вызывает FSimpleAssetEditor::CreateEditor(Mode, OpenArgs.ToolkitHost, Preset)
135 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1003917"></a>

## UAssetDefinition_SoundEffectPresetDynamic::OpenAssets::__anon1e36cd710102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.cpp, строка 100 · function

```
UAssetDefinition_SoundEffectPresetDynamic::OpenAssets::__anon1e36cd710102(UUserWidget* UserWidget)
```

Лямбда AST · строки 100–113

```
99 Захват лямбды — [InPresetClass = Preset->GetClass()]
101 Объявляет — TSubclassOf<USoundEffectPreset> PresetClass = ISoundEffectPresetWidgetInterface::Execute_GetClass(UserWidget);
102 Цикл с условием — while (PresetClass)
104   Если (PresetClass == InPresetClass)
106     Возвращает true
109   Записывает в PresetClass значение PresetClass->GetSuperClass()
112 Возвращает false
```

<a id="sym-1003918"></a>

## UAssetDefinition_SoundEffectPresetDynamic::Initialize

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.cpp, строка 138 · function

```
void UAssetDefinition_SoundEffectPresetDynamic::Initialize(TSubclassOf<USoundEffectPreset> InClass)
```

AST · строки 138–141

```
140 Записывает в EffectPresetCDO значение TStrongObjectPtr(InClass->GetDefaultObject<USoundEffectPreset>())
```

<a id="sym-1003919"></a>

## UAssetDefinition_SoundEffectSubmixPreset::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 15 · function

```
FText UAssetDefinition_SoundEffectSubmixPreset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundEffectSubmixPreset", "Submix Effect Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSubmixPreset", "Submix Effect Preset")
```

<a id="sym-1003920"></a>

## UAssetDefinition_SoundEffectSubmixPreset::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 16 · function

```
FLinearColor UAssetDefinition_SoundEffectSubmixPreset::GetAssetColor() const
```

Возвращает результат FColor с аргументами 99, 63, 56. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(99, 63, 56)
```

<a id="sym-1003921"></a>

## UAssetDefinition_SoundEffectSubmixPreset::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundEffectSubmixPreset::GetAssetClass() const
```

Возвращает результат USoundEffectSubmixPreset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает USoundEffectSubmixPreset::StaticClass()
```

<a id="sym-1003922"></a>

## UAssetDefinition_SoundEffectSubmixPreset::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 18 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundEffectSubmixPreset::GetAssetCategories() const
```

AST · строки 18–28

```
20 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSubmixPresetSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSubmixPresetSubMenuSection", "DSP Effects and Synthesis"), ECategoryMenuType::Section)) };
27 Возвращает Categories
```

<a id="sym-1003923"></a>

## UAssetDefinition_SoundEffectSourcePreset::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 38 · function

```
FText UAssetDefinition_SoundEffectSourcePreset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundEffectSourcePreset", "Source Effect Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSourcePreset", "Source Effect Preset")
```

<a id="sym-1003924"></a>

## UAssetDefinition_SoundEffectSourcePreset::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 39 · function

```
FLinearColor UAssetDefinition_SoundEffectSourcePreset::GetAssetColor() const
```

Возвращает результат FColor с аргументами 72, 185, 187. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FColor(72, 185, 187)
```

<a id="sym-1003925"></a>

## UAssetDefinition_SoundEffectSourcePreset::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 40 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundEffectSourcePreset::GetAssetClass() const
```

Возвращает результат USoundEffectSourcePreset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает USoundEffectSourcePreset::StaticClass()
```

<a id="sym-1003926"></a>

## UAssetDefinition_SoundEffectSourcePreset::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 41 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundEffectSourcePreset::GetAssetCategories() const
```

AST · строки 41–51

```
43 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSourcePresetSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSourcePresetSubMenuSection", "DSP Effects and Synthesis"), ECategoryMenuType::Section)) };
50 Возвращает Categories
```

<a id="sym-1003927"></a>

## UAssetDefinition_SoundEffectSourcePresetChain::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 61 · function

```
FText UAssetDefinition_SoundEffectSourcePresetChain::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundEffectSourcePresetChain", "Source Effect Preset Chain". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSourcePresetChain", "Source Effect Preset Chain")
```

<a id="sym-1003928"></a>

## UAssetDefinition_SoundEffectSourcePresetChain::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 62 · function

```
FLinearColor UAssetDefinition_SoundEffectSourcePresetChain::GetAssetColor() const
```

Возвращает результат FColor с аргументами 51, 107, 142. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FColor(51, 107, 142)
```

<a id="sym-1003929"></a>

## UAssetDefinition_SoundEffectSourcePresetChain::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 63 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundEffectSourcePresetChain::GetAssetClass() const
```

Возвращает результат USoundEffectSourcePresetChain::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает USoundEffectSourcePresetChain::StaticClass()
```

<a id="sym-1003930"></a>

## UAssetDefinition_SoundEffectSourcePresetChain::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 64 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundEffectSourcePresetChain::GetAssetCategories() const
```

AST · строки 64–74

```
66 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSourcePresetChainSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundEffectSourcePresetChainSubMenuSection", "DSP Effects and Synthesis"), ECategoryMenuType::Section)) };
73 Возвращает Categories
```

<a id="sym-1003931"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 84 · prototype

```
FText UAssetDefinition_SoundEffectPresetDynamic::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003912)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1003932"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 85 · prototype

```
FLinearColor UAssetDefinition_SoundEffectPresetDynamic::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003913)

<a id="sym-1003933"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 86 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_SoundEffectPresetDynamic::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003914)

<a id="sym-1003934"></a>

## UAssetDefinition_SoundEffectPresetDynamic::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 87 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundEffectPresetDynamic::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003915)

<a id="sym-1003935"></a>

## UAssetDefinition_SoundEffectPresetDynamic::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 88 · prototype

```
EAssetCommandResult UAssetDefinition_SoundEffectPresetDynamic::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003916)

<a id="sym-1003936"></a>

## UAssetDefinition_SoundEffectPresetDynamic::CanRegisterStatically

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 89 · function

```
bool UAssetDefinition_SoundEffectPresetDynamic::CanRegisterStatically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-1003937"></a>

## UAssetDefinition_SoundEffectPresetDynamic::Initialize

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundEffectPreset.h, строка 92 · prototype

```
void UAssetDefinition_SoundEffectPresetDynamic::Initialize(TSubclassOf<USoundEffectPreset> InClass)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003918)

<a id="sym-1003938"></a>

## UAssetDefinition_SoundMix::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundMix.h, строка 18 · function

```
FText UAssetDefinition_SoundMix::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundMix", "Sound Class Mix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundMix", "Sound Class Mix")
```

<a id="sym-1003939"></a>

## UAssetDefinition_SoundMix::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundMix.h, строка 19 · function

```
FLinearColor UAssetDefinition_SoundMix::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(175, 0, 255))
```

<a id="sym-1003940"></a>

## UAssetDefinition_SoundMix::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundMix.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundMix::GetAssetClass() const
```

Возвращает результат USoundMix::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает USoundMix::StaticClass()
```

<a id="sym-1003941"></a>

## UAssetDefinition_SoundMix::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundMix.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundMix::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "SoundMix_SubMenu", "Legacy")) };
24 Возвращает Categories
```

<a id="sym-1003942"></a>

## UAssetDefinition_SoundSourceBus::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSourceBus.h, строка 18 · function

```
FText UAssetDefinition_SoundSourceBus::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundSourceBus", "Source Bus". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundSourceBus", "Source Bus")
```

<a id="sym-1003943"></a>

## UAssetDefinition_SoundSourceBus::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSourceBus.h, строка 19 · function

```
FLinearColor UAssetDefinition_SoundSourceBus::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(212, 97, 85))
```

<a id="sym-1003944"></a>

## UAssetDefinition_SoundSourceBus::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSourceBus.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundSourceBus::GetAssetClass() const
```

Возвращает результат USoundSourceBus::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает USoundSourceBus::StaticClass()
```

<a id="sym-1003945"></a>

## UAssetDefinition_SoundSourceBus::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSourceBus.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundSourceBus::GetAssetCategories() const
```

AST · строки 21–30

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinitionSoundSourceSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundSourceSubMenuSection", "Routing"), ECategoryMenuType::Section)) };
29 Возвращает Categories
```

<a id="sym-1003946"></a>

## UAssetDefinition_SoundSourceBus::GetThumbnailOverlay

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSourceBus.h, строка 31 · function

```
TSharedPtr<SWidget> UAssetDefinition_SoundSourceBus::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-1003947"></a>

## UAssetDefinition_SoundSourceBus::GetThumbnailActionOverlay

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSourceBus.h, строка 32 · function

```
bool UAssetDefinition_SoundSourceBus::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1003948"></a>

## UAssetDefinition_SoundSubmix::ActivateAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.cpp, строка 10 · function

```
EAssetCommandResult UAssetDefinition_SoundSubmix::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 10–34

```
12 Объявляет — TArray<UObject*> Objects = ActivateArgs.LoadObjects<UObject>();
13 Объявляет — TSet<USoundSubmixBase*> SubmixesToSelect;
14 Объявляет — IAssetEditorInstance* Editor = nullptr;
15 Перебор — for (UObject* Obj : Objects)
17   Если (USoundSubmixBase* SubmixToSelect = Cast<USoundSubmixBase>(Obj))
19     Если (!Editor)
21       Записывает в Editor значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Obj, true)
23     Вызывает SubmixesToSelect.Add(SubmixToSelect)
27 Если (Editor)
29   Вызывает static_cast<FSoundSubmixEditor*>(Editor)->SelectSubmixes(SubmixesToSelect)
30   Возвращает EAssetCommandResult::Handled
33 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1003949"></a>

## UAssetDefinition_SoundSubmix::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.cpp, строка 36 · function

```
EAssetCommandResult UAssetDefinition_SoundSubmix::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 36–51

```
38 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
39 Объявляет — EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
41 Перебор — for (UObject* Obj : Objects)
43   Если (USoundSubmixBase* SoundSubmix = Cast<USoundSubmixBase>(Obj))
45     Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>("AudioEditor");
46     Вызывает AudioEditorModule->CreateSoundSubmixEditor(Mode, OpenArgs.ToolkitHost, SoundSubmix)
50 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1003950"></a>

## UAssetDefinition_SoundSubmix::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 15 · function

```
FText UAssetDefinition_SoundSubmix::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundSubmix", "Sound Submix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundSubmix", "Sound Submix")
```

<a id="sym-1003951"></a>

## UAssetDefinition_SoundSubmix::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 16 · function

```
FLinearColor UAssetDefinition_SoundSubmix::GetAssetColor() const
```

AST · строки 16–16

```
16 Возвращает Audio::DefaultSubmixColor
```

<a id="sym-1003952"></a>

## UAssetDefinition_SoundSubmix::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundSubmix::GetAssetClass() const
```

Возвращает результат USoundSubmix::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает USoundSubmix::StaticClass()
```

<a id="sym-1003953"></a>

## UAssetDefinition_SoundSubmix::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 18 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundSubmix::GetAssetCategories() const
```

AST · строки 18–27

```
20 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundSubmixSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundSubmixSubMenuSection", "Routing"), ECategoryMenuType::Section)) };
26 Возвращает Categories
```

<a id="sym-1003954"></a>

## UAssetDefinition_SoundSubmix::ActivateAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_SoundSubmix::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003948)

<a id="sym-1003955"></a>

## UAssetDefinition_SoundSubmix::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 29 · prototype

```
EAssetCommandResult UAssetDefinition_SoundSubmix::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003949)

<a id="sym-1003956"></a>

## UAssetDefinition_SoundfieldSubmix::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 39 · function

```
FText UAssetDefinition_SoundfieldSubmix::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundfieldSubmix", "Soundfield Submix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldSubmix", "Soundfield Submix")
```

<a id="sym-1003957"></a>

## UAssetDefinition_SoundfieldSubmix::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 40 · function

```
FLinearColor UAssetDefinition_SoundfieldSubmix::GetAssetColor() const
```

AST · строки 40–40

```
40 Возвращает Audio::SoundfieldDefaultSubmixColor
```

<a id="sym-1003958"></a>

## UAssetDefinition_SoundfieldSubmix::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 41 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundfieldSubmix::GetAssetClass() const
```

Возвращает результат USoundfieldSubmix::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает USoundfieldSubmix::StaticClass()
```

<a id="sym-1003959"></a>

## UAssetDefinition_SoundfieldSubmix::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 42 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundfieldSubmix::GetAssetCategories() const
```

AST · строки 42–46

```
44 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldSubmixSubMenu", "Legacy")) };
45 Возвращает Categories
```

<a id="sym-1003960"></a>

## UAssetDefinition_EndpointSubmix::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 56 · function

```
FText UAssetDefinition_EndpointSubmix::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_EndpointSubmix", "Endpoint Submix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_EndpointSubmix", "Endpoint Submix")
```

<a id="sym-1003961"></a>

## UAssetDefinition_EndpointSubmix::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 57 · function

```
FLinearColor UAssetDefinition_EndpointSubmix::GetAssetColor() const
```

AST · строки 57–57

```
57 Возвращает Audio::EndpointDefaultSubmixColor
```

<a id="sym-1003962"></a>

## UAssetDefinition_EndpointSubmix::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 58 · function

```
TSoftClassPtr<UObject> UAssetDefinition_EndpointSubmix::GetAssetClass() const
```

Возвращает результат UEndpointSubmix::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает UEndpointSubmix::StaticClass()
```

<a id="sym-1003963"></a>

## UAssetDefinition_EndpointSubmix::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 59 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EndpointSubmix::GetAssetCategories() const
```

AST · строки 59–63

```
61 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_EndpointSubmixSubMenu", "Legacy")) };
62 Возвращает Categories
```

<a id="sym-1003964"></a>

## UAssetDefinition_SoundfieldEndpointSubmix::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 73 · function

```
FText UAssetDefinition_SoundfieldEndpointSubmix::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundfieldEndpointSubmix", "Soundfield Endpoint Submix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEndpointSubmix", "Soundfield Endpoint Submix")
```

<a id="sym-1003965"></a>

## UAssetDefinition_SoundfieldEndpointSubmix::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 74 · function

```
FLinearColor UAssetDefinition_SoundfieldEndpointSubmix::GetAssetColor() const
```

AST · строки 74–74

```
74 Возвращает Audio::SoundfieldEndpointDefaultSubmixColor
```

<a id="sym-1003966"></a>

## UAssetDefinition_SoundfieldEndpointSubmix::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 75 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundfieldEndpointSubmix::GetAssetClass() const
```

Возвращает результат USoundfieldEndpointSubmix::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает USoundfieldEndpointSubmix::StaticClass()
```

<a id="sym-1003967"></a>

## UAssetDefinition_SoundfieldEndpointSubmix::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 76 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundfieldEndpointSubmix::GetAssetCategories() const
```

AST · строки 76–80

```
78 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEndpointSubmixSubMenu", "Legacy")) };
79 Возвращает Categories
```

<a id="sym-1003968"></a>

## UAssetDefinition_SoundfieldEncodingSettings::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 90 · function

```
FText UAssetDefinition_SoundfieldEncodingSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundfieldEncodingSettings", "Soundfield Encoding Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEncodingSettings", "Soundfield Encoding Settings")
```

<a id="sym-1003969"></a>

## UAssetDefinition_SoundfieldEncodingSettings::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 91 · function

```
FLinearColor UAssetDefinition_SoundfieldEncodingSettings::GetAssetColor() const
```

AST · строки 91–91

```
91 Возвращает Audio::SoundfieldDefaultSubmixColor
```

<a id="sym-1003970"></a>

## UAssetDefinition_SoundfieldEncodingSettings::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 92 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundfieldEncodingSettings::GetAssetClass() const
```

Возвращает результат USoundfieldEncodingSettingsBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает USoundfieldEncodingSettingsBase::StaticClass()
```

<a id="sym-1003971"></a>

## UAssetDefinition_SoundfieldEncodingSettings::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 93 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundfieldEncodingSettings::GetAssetCategories() const
```

AST · строки 93–97

```
95 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEncodingSettingsSubMenu", "Legacy")) };
96 Возвращает Categories
```

<a id="sym-1003972"></a>

## UAssetDefinition_SoundfieldEffectSettings::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 107 · function

```
FText UAssetDefinition_SoundfieldEffectSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundfieldEffectSettings", "Soundfield Effect Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEffectSettings", "Soundfield Effect Settings")
```

<a id="sym-1003973"></a>

## UAssetDefinition_SoundfieldEffectSettings::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 108 · function

```
FLinearColor UAssetDefinition_SoundfieldEffectSettings::GetAssetColor() const
```

AST · строки 108–108

```
108 Возвращает Audio::SoundfieldDefaultSubmixColor
```

<a id="sym-1003974"></a>

## UAssetDefinition_SoundfieldEffectSettings::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 109 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundfieldEffectSettings::GetAssetClass() const
```

Возвращает результат USoundfieldEffectSettingsBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает USoundfieldEffectSettingsBase::StaticClass()
```

<a id="sym-1003975"></a>

## UAssetDefinition_SoundfieldEffectSettings::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 110 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundfieldEffectSettings::GetAssetCategories() const
```

AST · строки 110–114

```
112 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEffectSettingsSubMenu", "Legacy")) };
113 Возвращает Categories
```

<a id="sym-1003976"></a>

## UAssetDefinition_SoundfieldEffect::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 124 · function

```
FText UAssetDefinition_SoundfieldEffect::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundfieldEffect", "Soundfield Effect". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEffect", "Soundfield Effect")
```

<a id="sym-1003977"></a>

## UAssetDefinition_SoundfieldEffect::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 125 · function

```
FLinearColor UAssetDefinition_SoundfieldEffect::GetAssetColor() const
```

AST · строки 125–125

```
125 Возвращает Audio::SoundfieldDefaultSubmixColor
```

<a id="sym-1003978"></a>

## UAssetDefinition_SoundfieldEffect::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 126 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundfieldEffect::GetAssetClass() const
```

Возвращает результат USoundfieldEffectBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает USoundfieldEffectBase::StaticClass()
```

<a id="sym-1003979"></a>

## UAssetDefinition_SoundfieldEffect::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 127 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundfieldEffect::GetAssetCategories() const
```

AST · строки 127–131

```
129 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEffectSubMenu", "Legacy")) };
130 Возвращает Categories
```

<a id="sym-1003980"></a>

## UAssetDefinition_AudioEndpointSettings::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 141 · function

```
FText UAssetDefinition_AudioEndpointSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AudioEndpointSettings", "Audio Endpoint Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioEndpointSettings", "Audio Endpoint Settings")
```

<a id="sym-1003981"></a>

## UAssetDefinition_AudioEndpointSettings::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 142 · function

```
FLinearColor UAssetDefinition_AudioEndpointSettings::GetAssetColor() const
```

AST · строки 142–142

```
142 Возвращает Audio::EndpointDefaultSubmixColor
```

<a id="sym-1003982"></a>

## UAssetDefinition_AudioEndpointSettings::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 143 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioEndpointSettings::GetAssetClass() const
```

Возвращает результат UAudioEndpointSettingsBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает UAudioEndpointSettingsBase::StaticClass()
```

<a id="sym-1003983"></a>

## UAssetDefinition_AudioEndpointSettings::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 144 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioEndpointSettings::GetAssetCategories() const
```

AST · строки 144–148

```
146 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioEndpointSettingsSubMenu", "Legacy")) };
147 Возвращает Categories
```

<a id="sym-1003984"></a>

## UAssetDefinition_SoundfieldEndpointSettings::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 158 · function

```
FText UAssetDefinition_SoundfieldEndpointSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundfieldEndpointSettings", "Soundfield Endpoint Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEndpointSettings", "Soundfield Endpoint Settings")
```

<a id="sym-1003985"></a>

## UAssetDefinition_SoundfieldEndpointSettings::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 159 · function

```
FLinearColor UAssetDefinition_SoundfieldEndpointSettings::GetAssetColor() const
```

AST · строки 159–159

```
159 Возвращает Audio::EndpointDefaultSubmixColor
```

<a id="sym-1003986"></a>

## UAssetDefinition_SoundfieldEndpointSettings::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 160 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundfieldEndpointSettings::GetAssetClass() const
```

Возвращает результат USoundfieldEndpointSettingsBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает USoundfieldEndpointSettingsBase::StaticClass()
```

<a id="sym-1003987"></a>

## UAssetDefinition_SoundfieldEndpointSettings::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundSubmix.h, строка 161 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundfieldEndpointSettings::GetAssetCategories() const
```

AST · строки 161–165

```
163 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundfieldEndpointSettingsSubMenu", "Legacy")) };
164 Возвращает Categories
```

<a id="sym-1003988"></a>

## UAssetDefinition_SoundWave::GetAssetCategories

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 43 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundWave::GetAssetCategories() const
```

AST · строки 43–48

```
45 Объявляет — static const auto Categories = { EAssetCategoryPaths::Audio / LOCTEXT("AssetSoundWaveSubMenu", "Source") };
47 Возвращает Categories
```

<a id="sym-1003989"></a>

## UAssetDefinition_SoundWave::GetAssetDisplayName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 50 · function

```
FText UAssetDefinition_SoundWave::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_SoundWave", "Sound Wave". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("AssetTypeActions_SoundWave", "Sound Wave")
```

<a id="sym-1003990"></a>

## UAssetDefinition_SoundWave::GetAssetColor

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 55 · function

```
FLinearColor UAssetDefinition_SoundWave::GetAssetColor() const
```

AST · строки 55–58

```
57 Возвращает FLinearColor(FColor(97, 85, 212))
```

<a id="sym-1003991"></a>

## UAssetDefinition_SoundWave::GetAssetClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 60 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundWave::GetAssetClass() const
```

Возвращает результат USoundWave::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает USoundWave::StaticClass()
```

<a id="sym-1003992"></a>

## UAssetDefinition_SoundWave::CanImport

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 65 · function

```
bool UAssetDefinition_SoundWave::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–68

```
67 Возвращает true
```

<a id="sym-1003993"></a>

## UAssetDefinition_SoundWave::OpenAssets

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 70 · function

```
EAssetCommandResult UAssetDefinition_SoundWave::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 70–89

```
72 Объявляет — IAudioEditorModule& AudioEditorModule = FModuleManager::LoadModuleChecked<IAudioEditorModule>( "AudioEditor" );
76 Если (AudioEditorModule.SoundWaveEditorOpen.IsBound() && !AudioEditorModule.IsRestrictedMode())
78   Вызывает AudioEditorModule.SoundWaveEditorOpen.Execute(OpenArgs.LoadObjects<USoundWave>())
80 Иначе
82   Перебор — for (USoundWave* SoundWave : OpenArgs.LoadObjects<USoundWave>())
84     Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, SoundWave)
88 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1003994"></a>

## MenuExtension_SoundWave::CreateUniqueAssetName

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 96 · function

```
void MenuExtension_SoundWave::CreateUniqueAssetName(const FString & InBasePackageName,const FString & InSuffix,FString & OutPackageName,FString & OutAssetName)
```

AST · строки 96–100

```
98 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
99 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(InBasePackageName, InSuffix, OutPackageName, OutAssetName)
```

<a id="sym-1003995"></a>

## MenuExtension_SoundWave::ExecuteCreateDialogueWave

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 102 · function

```
void MenuExtension_SoundWave::ExecuteCreateDialogueWave(const struct FAssetData & InAssetData,TArray<TSoftObjectPtr<USoundWave>> InSoftObjects)
```

AST · строки 102–175

```
104 Объявляет — const FString DefaultSuffix = TEXT("_Dialogue");
106 Объявляет — UDialogueVoice* DialogueVoice = Cast<UDialogueVoice>(InAssetData.GetAsset());
108 Объявляет — TArray<TWeakObjectPtr<USoundWave>> Objects;
111 Перебор — for (TSoftObjectPtr<USoundWave>& SoundWave : InSoftObjects)
113   Если (USoundWave* SoundWaveObject = SoundWave.LoadSynchronous())
115     Вызывает Objects.Add(SoundWaveObject)
119 Если (Objects.Num() == 1)
121   Объявляет — USoundWave* Object = Objects.Last().Get();
123   Если (Object)
126     Объявляет — FString Name;
127     Объявляет — FString PackagePath;
128     Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
131     Объявляет — UDialogueWaveFactory* Factory = NewObject<UDialogueWaveFactory>();
132     Записывает в Factory->InitialSoundWave значение Object
133     Записывает в Factory->InitialSpeakerVoice значение DialogueVoice
134     Записывает в Factory->HasSetInitialTargetVoice значение true
136     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
137     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), UDialogueWave::StaticClass(), Factory)
140 Иначе
142   Объявляет — TArray<UObject*> ObjectsToSync;
144   Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
146     Объявляет — USoundWave* Object = (*ObjIt).Get();
147     Если (Object)
149       Объявляет — FString Name;
150       Объявляет — FString PackageName;
151       Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
154       Объявляет — UDialogueWaveFactory* Factory = NewObject<UDialogueWaveFactory>();
155       Записывает в Factory->InitialSoundWave значение Object
156       Записывает в Factory->InitialSpeakerVoice значение DialogueVoice
157       Записывает в Factory->HasSetInitialTargetVoice значение true
159       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
160       Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), UDialogueWave::StaticClass(), Factory);
162       Если (NewAsset)
164         Вызывает ObjectsToSync.Add(NewAsset)
169   Если (ObjectsToSync.Num() > 0)
171     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
172     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-1003996"></a>

## MenuExtension_SoundWave::FillVoiceMenu

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 177 · function

```
void MenuExtension_SoundWave::FillVoiceMenu(UToolMenu * InMenu,TArray<TSoftObjectPtr<USoundWave>> InSoftObjects)
```

AST · строки 177–193

```
179 Объявляет — TArray<const UClass*> AllowedClasses;
180 Вызывает AllowedClasses.Add(UDialogueVoice::StaticClass())
182 Объявляет — TSharedRef<SWidget> VoicePicker = PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), false, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), FOnShouldFilterAsset(), FOnAssetSelected::CreateStatic(&ExecuteCreateDialogueWave, InSoftObjects), FSimpleDelegate());
191 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Voice");
192 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("VoicePickerWidget", VoicePicker, FText::GetEmpty(), false))
```

<a id="sym-1003997"></a>

## MenuExtension_SoundWave::ExecuteCreateSoundCue

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 195 · function

```
void MenuExtension_SoundWave::ExecuteCreateSoundCue(const FToolMenuContext & InContext,TArray<TSoftObjectPtr<USoundWave>> InSoftObjects,bool bCreateCueForEachSoundWave)
```

AST · строки 195–262

```
197 Объявляет — const FString DefaultSuffix = TEXT("_Cue");
199 Объявляет — TArray<TWeakObjectPtr<USoundWave>> Objects;
202 Перебор — for (TSoftObjectPtr<USoundWave>& SoundWave : InSoftObjects)
204   Если (USoundWave* SoundWaveObject = SoundWave.LoadSynchronous())
206     Вызывает Objects.Add(SoundWaveObject)
210 Если (Objects.Num() == 1 || !bCreateCueForEachSoundWave)
212   Объявляет — USoundWave* Object = Objects.Last().Get();
214   Если (Object)
217     Объявляет — FString Name;
218     Объявляет — FString PackagePath;
219     Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
222     Объявляет — USoundCueFactoryNew* Factory = NewObject<USoundCueFactoryNew>();
223     Записывает в Factory->InitialSoundWaves значение Objects
225     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
226     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), USoundCue::StaticClass(), Factory)
229 Иначе
229   Если (bCreateCueForEachSoundWave)
231     Объявляет — TArray<UObject*> ObjectsToSync;
233     Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
235       Объявляет — USoundWave* Object = (*ObjIt).Get();
236       Если (Object)
238         Объявляет — FString Name;
239         Объявляет — FString PackageName;
240         Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
243         Объявляет — USoundCueFactoryNew* Factory = NewObject<USoundCueFactoryNew>();
244         Вызывает Factory->InitialSoundWaves.Add(Object)
246         Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
247         Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), USoundCue::StaticClass(), Factory);
249         Если (NewAsset)
251           Вызывает ObjectsToSync.Add(NewAsset)
256     Если (ObjectsToSync.Num() > 0)
258       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
259       Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-1003998"></a>

## MenuExtension_SoundWave::__anonf1f655640102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 265 · function

```
MenuExtension_SoundWave::__anonf1f655640102
```

Лямбда AST · строки 265–333

```
264 Захват лямбды — []
266 Если (!UToolMenus::IsToolMenuUIEnabled())
268   Завершает вызов без значения
271 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass()); FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound"); check(Section); Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<TSoftObjectPtr<USoundWave>> SoundNodes = Context->GetSelectedAssetSoftObjects<USoundWave>(); bool bCreateCueForEachSoundWave = true; if (Context->SelectedAssets.Num() == 1) { const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSoundCue", "Create SoundCue"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateCueTooltip", "Creates a SoundCue referencing the selected SoundWave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave); InSection.AddMenuEntry("SoundWave_CreateCue", Label, ToolTip, Icon, UIAction); } else { bCreateCueForEachSoundWave = false; const TAttribute<FText> Label_Single = LOCTEXT("SoundWave_CreateSingleSoundCue", "Create SoundCue (Single)"); const TAttribute<FText> ToolTip_Single = LOCTEXT("SoundWave_CreateSingleCueTooltip", "Creates a single SoundCue Referencing the selected SoundWaves."); const FSlateIcon Icon_Single = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction_Single; UIAction_Single.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave); InSection.AddMenuEntry("SoundWave_CreateSingleCue", Label_Single, ToolTip_Single, Icon_Single, UIAction_Single); bCreateCueForEachSoundWave = true; const TAttribute<FText> Label_Multi = LOCTEXT("SoundWave_CreateMultiCue", "Create SoundCues (Multiple)"); const TAttribute<FText> ToolTip_Multi = LOCTEXT("SoundWave_CreateMultiCueTooltip", "Creates multiple SoundCues, one referencing each selected SoundWave."); const FSlateIcon Icon_Multi = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction_Multi; UIAction_Multi.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave); InSection.AddMenuEntry("SoundWave_CreateMultiCue", Label_Multi, ToolTip_Multi, Icon_Multi, UIAction_Multi); } const TAttribute<FText> Label_Dialogue = LOCTEXT("SoundWave_CreateDialogue", "Create Dialogue"); const TAttribute<FText> ToolTip_Dialogue = LOCTEXT("SoundWave_CreateDialogueTooltip", "Creates a DialogueWave referencing the selected SoundWave."); InSection.AddSubMenu( "SoundWave_CreateDialogue", Label_Dialogue, ToolTip_Dialogue, FNewToolMenuDelegate::CreateStatic(&FillVoiceMenu, SoundNodes), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.DialogueWave") ); } })); }))
```

<a id="sym-1003999"></a>

## MenuExtension_SoundWave::__anonf1f655640102::__anonf1f655640202

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 272 · function

```
MenuExtension_SoundWave::__anonf1f655640102::__anonf1f655640202()
```

Лямбда AST · строки 272–332

```
271 Захват лямбды — []
273 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
275 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass());
276 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
277 Вызывает check(Section)
279 Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<TSoftObjectPtr<USoundWave>> SoundNodes = Context->GetSelectedAssetSoftObjects<USoundWave>(); bool bCreateCueForEachSoundWave = true; if (Context->SelectedAssets.Num() == 1) { const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSoundCue", "Create SoundCue"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateCueTooltip", "Creates a SoundCue referencing the selected SoundWave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave); InSection.AddMenuEntry("SoundWave_CreateCue", Label, ToolTip, Icon, UIAction); } else { bCreateCueForEachSoundWave = false; const TAttribute<FText> Label_Single = LOCTEXT("SoundWave_CreateSingleSoundCue", "Create SoundCue (Single)"); const TAttribute<FText> ToolTip_Single = LOCTEXT("SoundWave_CreateSingleCueTooltip", "Creates a single SoundCue Referencing the selected SoundWaves."); const FSlateIcon Icon_Single = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction_Single; UIAction_Single.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave); InSection.AddMenuEntry("SoundWave_CreateSingleCue", Label_Single, ToolTip_Single, Icon_Single, UIAction_Single); bCreateCueForEachSoundWave = true; const TAttribute<FText> Label_Multi = LOCTEXT("SoundWave_CreateMultiCue", "Create SoundCues (Multiple)"); const TAttribute<FText> ToolTip_Multi = LOCTEXT("SoundWave_CreateMultiCueTooltip", "Creates multiple SoundCues, one referencing each selected SoundWave."); const FSlateIcon Icon_Multi = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction_Multi; UIAction_Multi.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave); InSection.AddMenuEntry("SoundWave_CreateMultiCue", Label_Multi, ToolTip_Multi, Icon_Multi, UIAction_Multi); } const TAttribute<FText> Label_Dialogue = LOCTEXT("SoundWave_CreateDialogue", "Create Dialogue"); const TAttribute<FText> ToolTip_Dialogue = LOCTEXT("SoundWave_CreateDialogueTooltip", "Creates a DialogueWave referencing the selected SoundWave."); InSection.AddSubMenu( "SoundWave_CreateDialogue", Label_Dialogue, ToolTip_Dialogue, FNewToolMenuDelegate::CreateStatic(&FillVoiceMenu, SoundNodes), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.DialogueWave") ); } }))
```

<a id="sym-1004000"></a>

## MenuExtension_SoundWave::__anonf1f655640102::__anonf1f655640202::__anonf1f655640302

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetDefinition_SoundWave.cpp, строка 280 · function

```
MenuExtension_SoundWave::__anonf1f655640102::__anonf1f655640202::__anonf1f655640302(FToolMenuSection& InSection)
```

Лямбда AST · строки 280–331

```
279 Захват лямбды — []
281 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
283   Объявляет — TArray<TSoftObjectPtr<USoundWave>> SoundNodes = Context->GetSelectedAssetSoftObjects<USoundWave>();
284   Объявляет — bool bCreateCueForEachSoundWave = true;
286   Если (Context->SelectedAssets.Num() == 1)
288     Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSoundCue", "Create SoundCue");
289     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateCueTooltip", "Creates a SoundCue referencing the selected SoundWave.");
290     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
292     Объявляет — FToolUIAction UIAction;
293     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave)
294     Вызывает InSection.AddMenuEntry("SoundWave_CreateCue", Label, ToolTip, Icon, UIAction)
296   Иначе
298     Записывает в bCreateCueForEachSoundWave значение false
300     Объявляет — const TAttribute<FText> Label_Single = LOCTEXT("SoundWave_CreateSingleSoundCue", "Create SoundCue (Single)");
301     Объявляет — const TAttribute<FText> ToolTip_Single = LOCTEXT("SoundWave_CreateSingleCueTooltip", "Creates a single SoundCue Referencing the selected SoundWaves.");
302     Объявляет — const FSlateIcon Icon_Single = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
304     Объявляет — FToolUIAction UIAction_Single;
305     Записывает в UIAction_Single.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave)
306     Вызывает InSection.AddMenuEntry("SoundWave_CreateSingleCue", Label_Single, ToolTip_Single, Icon_Single, UIAction_Single)
308     Записывает в bCreateCueForEachSoundWave значение true
310     Объявляет — const TAttribute<FText> Label_Multi = LOCTEXT("SoundWave_CreateMultiCue", "Create SoundCues (Multiple)");
311     Объявляет — const TAttribute<FText> ToolTip_Multi = LOCTEXT("SoundWave_CreateMultiCueTooltip", "Creates multiple SoundCues, one referencing each selected SoundWave.");
312     Объявляет — const FSlateIcon Icon_Multi = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
314     Объявляет — FToolUIAction UIAction_Multi;
315     Записывает в UIAction_Multi.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCue, SoundNodes, bCreateCueForEachSoundWave)
316     Вызывает InSection.AddMenuEntry("SoundWave_CreateMultiCue", Label_Multi, ToolTip_Multi, Icon_Multi, UIAction_Multi)
319   Объявляет — const TAttribute<FText> Label_Dialogue = LOCTEXT("SoundWave_CreateDialogue", "Create Dialogue");
320   Объявляет — const TAttribute<FText> ToolTip_Dialogue = LOCTEXT("SoundWave_CreateDialogueTooltip", "Creates a DialogueWave referencing the selected SoundWave.");
322   Вызывает InSection.AddSubMenu( "SoundWave_CreateDialogue", Label_Dialogue, ToolTip_Dialogue, FNewToolMenuDelegate::CreateStatic(&FillVoiceMenu, SoundNodes), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.DialogueWave") )
```

